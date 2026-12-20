# Записи 1740001–1741000

[По модулям](README.md) · [Предыдущий том](symbols-1740.md) · [Следующий том](symbols-1742.md)

<a id="sym-1740001"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 52 · function

```
type boost::range_return::pack(type found,SinglePassRange &)
```

AST · строки 52–55

```
54 Возвращает found
```

<a id="sym-1740002"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 63 · function

```
type boost::range_return::pack(type found,SinglePassRange & rng)
```

AST · строки 63–68

```
65 Возвращает found == boost::end(rng) ? found : boost::next(found)
```

<a id="sym-1740003"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 76 · function

```
type boost::range_return::pack(type found,BidirectionalRange & rng)
```

AST · строки 76–81

```
78 Возвращает found == boost::begin(rng) ? found : boost::prior(found)
```

<a id="sym-1740004"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 90 · function

```
type boost::range_return::pack(BOOST_DEDUCED_TYPENAME range_iterator<SinglePassRange>::type found,SinglePassRange & rng)
```

AST · строки 90–94

```
93 Возвращает type(boost::begin(rng), found)
```

<a id="sym-1740005"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 103 · function

```
type boost::range_return::pack(BOOST_DEDUCED_TYPENAME range_iterator<SinglePassRange>::type found,SinglePassRange & rng)
```

AST · строки 103–108

```
106 Возвращает type( boost::begin(rng), found == boost::end(rng) ? found : boost::next(found) )
```

<a id="sym-1740006"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 117 · function

```
type boost::range_return::pack(BOOST_DEDUCED_TYPENAME range_iterator<BidirectionalRange>::type found,BidirectionalRange & rng)
```

AST · строки 117–122

```
120 Возвращает type( boost::begin(rng), found == boost::begin(rng) ? found : boost::prior(found) )
```

<a id="sym-1740007"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 131 · function

```
type boost::range_return::pack(BOOST_DEDUCED_TYPENAME range_iterator<SinglePassRange>::type found,SinglePassRange & rng)
```

AST · строки 131–135

```
134 Возвращает type(found, boost::end(rng))
```

<a id="sym-1740008"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 144 · function

```
type boost::range_return::pack(BOOST_DEDUCED_TYPENAME range_iterator<SinglePassRange>::type found,SinglePassRange & rng)
```

AST · строки 144–149

```
147 Возвращает type( found == boost::end(rng) ? found : boost::next(found), boost::end(rng) )
```

<a id="sym-1740009"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 158 · function

```
type boost::range_return::pack(BOOST_DEDUCED_TYPENAME range_iterator<BidirectionalRange>::type found,BidirectionalRange & rng)
```

AST · строки 158–163

```
161 Возвращает type( found == boost::begin(rng) ? found : boost::prior(found), boost::end(rng) )
```

<a id="sym-1740010"></a>

## boost::range_return::pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/range_return.hpp, строка 172 · function

```
type boost::range_return::pack(BOOST_DEDUCED_TYPENAME range_iterator<SinglePassRange>::type,SinglePassRange & rng)
```

AST · строки 172–176

```
175 Возвращает type(boost::begin(rng), boost::end(rng))
```

<a id="sym-1740011"></a>

## boost::range_detail::safe_bool::to_unspecified_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 29 · function

```
unspecified_bool_type boost::range_detail::safe_bool::to_unspecified_bool(const bool x,DataMemberPtr)
```

AST · строки 29–32

```
31 Возвращает x
```

<a id="sym-1740012"></a>

## boost::range_detail::safe_bool::unspecified_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 34 · function

```
void boost::range_detail::safe_bool::unspecified_bool(this_type ***)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1740013"></a>

## boost::range_detail::safe_bool::to_unspecified_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 38 · function

```
unspecified_bool_type boost::range_detail::safe_bool::to_unspecified_bool(const bool x,DataMemberPtr)
```

Выбирает возвращаемое выражение по условию x. При истинном условии вычисляется unspecified_bool, при ложном — 0.

AST · строки 38–41

```
40 Возвращает x ? unspecified_bool : 0
```

<a id="sym-1740014"></a>

## boost::range_detail::safe_bool::to_unspecified_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 49 · function

```
unspecified_bool_type boost::range_detail::safe_bool::to_unspecified_bool(const bool x,DataMemberPtr)
```

AST · строки 49–52

```
51 Возвращает x ? &this_type::detail_safe_bool_member_fn : 0
```

<a id="sym-1740015"></a>

## boost::range_detail::safe_bool::detail_safe_bool_member_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 54 · function

```
bool boost::range_detail::safe_bool::detail_safe_bool_member_fn() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-1740016"></a>

## boost::range_detail::safe_bool::to_unspecified_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 57 · function

```
unspecified_bool_type boost::range_detail::safe_bool::to_unspecified_bool(const bool x,DataMemberPtr p)
```

Выбирает возвращаемое выражение по условию x. При истинном условии вычисляется p, при ложном — 0.

AST · строки 57–60

```
59 Возвращает x ? p : 0
```

<a id="sym-1740017"></a>

## boost::range_detail::safe_bool::safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 63 · prototype

```
boost::range_detail::safe_bool::safe_bool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740018"></a>

## boost::range_detail::safe_bool::safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 64 · prototype

```
boost::range_detail::safe_bool::safe_bool(const safe_bool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740019"></a>

## boost::range_detail::safe_bool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 65 · prototype

```
void boost::range_detail::safe_bool::operator =(const safe_bool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740020"></a>

## boost::range_detail::safe_bool::~safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/safe_bool.hpp, строка 66 · prototype

```
boost::range_detail::safe_bool::~safe_bool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740021"></a>

## boost::range_detail::is_string_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 31 · prototype

```
yes_type boost::range_detail::is_string_impl(const char * const)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740022"></a>

## boost::range_detail::is_string_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 32 · prototype

```
yes_type boost::range_detail::is_string_impl(const wchar_t * const)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740023"></a>

## boost::range_detail::is_string_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 33 · prototype

```
no_type boost::range_detail::is_string_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740024"></a>

## boost::range_detail::is_char_array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 36 · prototype

```
yes_type boost::range_detail::is_char_array_impl(char BOOST_RANGE_ARRAY_REF ()[sz])
```

Реализация для этой записи пока не установлена.

<a id="sym-1740025"></a>

## boost::range_detail::is_char_array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 38 · prototype

```
yes_type boost::range_detail::is_char_array_impl(const char BOOST_RANGE_ARRAY_REF ()[sz])
```

Реализация для этой записи пока не установлена.

<a id="sym-1740026"></a>

## boost::range_detail::is_char_array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 39 · prototype

```
no_type boost::range_detail::is_char_array_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740027"></a>

## boost::range_detail::is_wchar_t_array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 42 · prototype

```
yes_type boost::range_detail::is_wchar_t_array_impl(wchar_t BOOST_RANGE_ARRAY_REF ()[sz])
```

Реализация для этой записи пока не установлена.

<a id="sym-1740028"></a>

## boost::range_detail::is_wchar_t_array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 44 · prototype

```
yes_type boost::range_detail::is_wchar_t_array_impl(const wchar_t BOOST_RANGE_ARRAY_REF ()[sz])
```

Реализация для этой записи пока не установлена.

<a id="sym-1740029"></a>

## boost::range_detail::is_wchar_t_array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 45 · prototype

```
no_type boost::range_detail::is_wchar_t_array_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740030"></a>

## boost::range_detail::is_char_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 47 · prototype

```
yes_type boost::range_detail::is_char_ptr_impl(char * const)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740031"></a>

## boost::range_detail::is_char_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 48 · prototype

```
no_type boost::range_detail::is_char_ptr_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740032"></a>

## boost::range_detail::is_const_char_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 50 · prototype

```
yes_type boost::range_detail::is_const_char_ptr_impl(const char * const)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740033"></a>

## boost::range_detail::is_const_char_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 51 · prototype

```
no_type boost::range_detail::is_const_char_ptr_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740034"></a>

## boost::range_detail::is_wchar_t_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 53 · prototype

```
yes_type boost::range_detail::is_wchar_t_ptr_impl(wchar_t * const)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740035"></a>

## boost::range_detail::is_wchar_t_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 54 · prototype

```
no_type boost::range_detail::is_wchar_t_ptr_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740036"></a>

## boost::range_detail::is_const_wchar_t_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 56 · prototype

```
yes_type boost::range_detail::is_const_wchar_t_ptr_impl(const wchar_t * const)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740037"></a>

## boost::range_detail::is_const_wchar_t_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 57 · prototype

```
no_type boost::range_detail::is_const_wchar_t_ptr_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740038"></a>

## boost::range_detail::is_pair_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 64 · prototype

```
yes_type boost::range_detail::is_pair_impl(const std::pair<Iterator,Iterator> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740039"></a>

## boost::range_detail::is_pair_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sfinae.hpp, строка 65 · prototype

```
no_type boost::range_detail::is_pair_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740040"></a>

## boost::sizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sizer.hpp, строка 28 · prototype

```
char (&)[sz] boost::sizer(const T BOOST_RANGE_ARRAY_REF ()[sz])
```

Реализация для этой записи пока не установлена.

<a id="sym-1740041"></a>

## boost::sizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/detail/sizer.hpp, строка 31 · prototype

```
char (&)[sz] boost::sizer(T BOOST_RANGE_ARRAY_REF ()[sz])
```

Реализация для этой записи пока не установлена.

<a id="sym-1740042"></a>

## boost::range_distance_adl_barrier::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/distance.hpp, строка 30 · function

```
BOOST_CXX14_CONSTEXPR BOOST_DEDUCED_TYPENAME range_difference<T>::type boost::range_distance_adl_barrier::distance(const T & r)
```

AST · строки 30–33

```
32 Возвращает boost::iterators::distance( boost::begin( r ), boost::end( r ) )
```

<a id="sym-1740043"></a>

## boost::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/empty.hpp, строка 26 · function

```
bool boost::empty(const T & r)
```

AST · строки 26–29

```
28 Возвращает boost::begin( r ) == boost::end( r )
```

<a id="sym-1740044"></a>

## boost::range_detail::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/end.hpp, строка 39 · function

```
BOOST_CONSTEXPR BOOST_DEDUCED_TYPENAME range_iterator<C>::type boost::range_detail::range_end(C & c)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–47

```
46 Возвращает c.end()
```

<a id="sym-1740045"></a>

## boost::range_detail::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/end.hpp, строка 54 · function

```
BOOST_CONSTEXPR Iterator boost::range_detail::range_end(const std::pair<Iterator,Iterator> & p)
```

AST · строки 54–57

```
56 Возвращает p.second
```

<a id="sym-1740046"></a>

## boost::range_detail::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/end.hpp, строка 60 · function

```
BOOST_CONSTEXPR Iterator boost::range_detail::range_end(std::pair<Iterator,Iterator> & p)
```

AST · строки 60–63

```
62 Возвращает p.second
```

<a id="sym-1740047"></a>

## boost::range_detail::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/end.hpp, строка 70 · function

```
BOOST_CONSTEXPR const T * boost::range_detail::range_end(const T (& a)[sz])
```

AST · строки 70–73

```
72 Возвращает range_detail::array_end<T,sz>( a )
```

<a id="sym-1740048"></a>

## boost::range_detail::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/end.hpp, строка 76 · function

```
BOOST_CONSTEXPR T * boost::range_detail::range_end(T (& a)[sz])
```

AST · строки 76–79

```
78 Возвращает range_detail::array_end<T,sz>( a )
```

<a id="sym-1740049"></a>

## boost::range_adl_barrier::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/end.hpp, строка 92 · function

```
BOOST_CONSTEXPR BOOST_DEDUCED_TYPENAME range_iterator<T>::type boost::range_adl_barrier::end(T & r)
```

Границы Ctags · строки 92–98

```
94 Ветка препроцессора — #if !BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x564))
95   Объявляет — using namespace range_detail;
97 Возвращает range_end( r )
```

<a id="sym-1740050"></a>

## boost::range_adl_barrier::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/end.hpp, строка 104 · function

```
BOOST_CONSTEXPR BOOST_DEDUCED_TYPENAME range_iterator<const T>::type boost::range_adl_barrier::end(const T & r)
```

Границы Ctags · строки 104–110

```
106 Ветка препроцессора — #if !BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x564))
107   Объявляет — using namespace range_detail;
109 Возвращает range_end( r )
```

<a id="sym-1740051"></a>

## boost::range_adl_barrier::const_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/end.hpp, строка 121 · function

```
BOOST_CONSTEXPR BOOST_DEDUCED_TYPENAME range_iterator<const T>::type boost::range_adl_barrier::const_end(const T & r)
```

Возвращает результат boost::range_adl_barrier::end с аргументами  r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает boost::range_adl_barrier::end( r )
```

<a id="sym-1740052"></a>

## boost::range_detail::integer_iterator::integer_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 56 · function

```
boost::range_detail::integer_iterator::integer_iterator()
```

AST · строки 56–56

```
56 Инициализирует — : m_value()
56 Пустое тело функции.
```

<a id="sym-1740053"></a>

## boost::range_detail::integer_iterator::integer_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 57 · function

```
boost::range_detail::integer_iterator::integer_iterator(value_type x)
```

AST · строки 57–57

```
57 Инициализирует — : m_value(x)
57 Пустое тело функции.
```

<a id="sym-1740054"></a>

## boost::range_detail::integer_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 60 · function

```
void boost::range_detail::integer_iterator::increment()
```

AST · строки 60–63

```
62 Операция — ++m_value
```

<a id="sym-1740055"></a>

## boost::range_detail::integer_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 65 · function

```
void boost::range_detail::integer_iterator::decrement()
```

AST · строки 65–68

```
67 Операция — --m_value
```

<a id="sym-1740056"></a>

## boost::range_detail::integer_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 70 · function

```
void boost::range_detail::integer_iterator::advance(difference_type offset)
```

AST · строки 70–73

```
72 Обновляет m_value операцией += с offset
```

<a id="sym-1740057"></a>

## boost::range_detail::integer_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 75 · function

```
difference_type boost::range_detail::integer_iterator::distance_to(const integer_iterator & other) const
```

AST · строки 75–82

```
77 Возвращает is_signed<value_type>::value ? (other.m_value - m_value) : (other.m_value >= m_value) ? static_cast<difference_type>(other.m_value - m_value) : -static_cast<difference_type>(m_value - other.m_value)
```

<a id="sym-1740058"></a>

## boost::range_detail::integer_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 84 · function

```
bool boost::range_detail::integer_iterator::equal(const integer_iterator & other) const
```

Результат определяет оператор == для левого операнда m_value и правого операнда other.m_value.

AST · строки 84–87

```
86 Возвращает m_value == other.m_value
```

<a id="sym-1740059"></a>

## boost::range_detail::integer_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 89 · function

```
reference boost::range_detail::integer_iterator::dereference() const
```

AST · строки 89–92

```
91 Возвращает m_value
```

<a id="sym-1740060"></a>

## boost::range_detail::integer_iterator_with_step::integer_iterator_with_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 133 · function

```
boost::range_detail::integer_iterator_with_step::integer_iterator_with_step(value_type first,difference_type step,value_type step_size)
```

AST · строки 133–138

```
134 Инициализирует — : m_first(first) , m_step(step) , m_step_size(step_size)
137 Пустое тело функции.
```

<a id="sym-1740061"></a>

## boost::range_detail::integer_iterator_with_step::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 141 · function

```
void boost::range_detail::integer_iterator_with_step::increment()
```

AST · строки 141–144

```
143 Операция — ++m_step
```

<a id="sym-1740062"></a>

## boost::range_detail::integer_iterator_with_step::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 146 · function

```
void boost::range_detail::integer_iterator_with_step::decrement()
```

AST · строки 146–149

```
148 Операция — --m_step
```

<a id="sym-1740063"></a>

## boost::range_detail::integer_iterator_with_step::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 151 · function

```
void boost::range_detail::integer_iterator_with_step::advance(difference_type offset)
```

AST · строки 151–154

```
153 Обновляет m_step операцией += с offset
```

<a id="sym-1740064"></a>

## boost::range_detail::integer_iterator_with_step::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 156 · function

```
difference_type boost::range_detail::integer_iterator_with_step::distance_to(const integer_iterator_with_step & other) const
```

AST · строки 156–159

```
158 Возвращает other.m_step - m_step
```

<a id="sym-1740065"></a>

## boost::range_detail::integer_iterator_with_step::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 161 · function

```
bool boost::range_detail::integer_iterator_with_step::equal(const integer_iterator_with_step & other) const
```

Результат определяет оператор == для левого операнда m_step и правого операнда other.m_step.

AST · строки 161–164

```
163 Возвращает m_step == other.m_step
```

<a id="sym-1740066"></a>

## boost::range_detail::integer_iterator_with_step::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 166 · function

```
reference boost::range_detail::integer_iterator_with_step::dereference() const
```

AST · строки 166–169

```
168 Возвращает m_first + (m_step * m_step_size)
```

<a id="sym-1740067"></a>

## boost::integer_range::integer_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 186 · function

```
boost::integer_range::integer_range(Integer first,Integer last)
```

AST · строки 186–189

```
187 Инициализирует — : base_t(iterator_t(first), iterator_t(last))
188 Пустое тело функции.
```

<a id="sym-1740068"></a>

## boost::strided_integer_range::strided_integer_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 200 · function

```
boost::strided_integer_range::strided_integer_range(Iterator first,Iterator last)
```

AST · строки 200–203

```
201 Инициализирует — : base_t(first, last)
202 Пустое тело функции.
```

<a id="sym-1740069"></a>

## boost::irange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 208 · function

```
integer_range<Integer> boost::irange(Integer first,Integer last)
```

AST · строки 208–212

```
210 Вызывает BOOST_ASSERT( first <= last )
211 Возвращает integer_range<Integer>(first, last)
```

<a id="sym-1740070"></a>

## boost::irange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 216 · function

```
strided_integer_range<Integer> boost::irange(Integer first,Integer last,StepSize step_size)
```

AST · строки 216–232

```
218 Вызывает BOOST_ASSERT( step_size != 0 )
219 Вызывает BOOST_ASSERT( (step_size > 0) ? (last >= first) : (last <= first) )
221 Операция — typedef typename range_detail::integer_iterator_with_step<Integer> iterator_t;
223 Объявляет — const std::ptrdiff_t sz = static_cast<std::ptrdiff_t>(step_size >= 0 ? step_size : -step_size);
224 Объявляет — const Integer l = step_size >= 0 ? last : first;
225 Объявляет — const Integer f = step_size >= 0 ? first : last;
226 Объявляет — const std::ptrdiff_t num_steps = (l - f) / sz + ((l - f) % sz ? 1 : 0);
227 Вызывает BOOST_ASSERT(num_steps >= 0)
229 Возвращает strided_integer_range<Integer>( iterator_t(first, 0, step_size), iterator_t(first, num_steps, step_size))
```

<a id="sym-1740071"></a>

## boost::irange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/irange.hpp, строка 236 · function

```
integer_range<Integer> boost::irange(Integer last)
```

AST · строки 236–239

```
238 Возвращает integer_range<Integer>(static_cast<Integer>(0), last)
```

<a id="sym-1740072"></a>

## boost::range::istream_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/istream_range.hpp, строка 27 · function

```
iterator_range<std::istream_iterator<Type,Elem,Traits>> boost::range::istream_range(std::basic_istream<Elem,Traits> & in)
```

AST · строки 27–32

```
29 Возвращает iterator_range<std::istream_iterator<Type, Elem, Traits> >( std::istream_iterator<Type, Elem, Traits>(in), std::istream_iterator<Type, Elem, Traits>())
```

<a id="sym-1740073"></a>

## boost::iterator_range_detail::iterator_range_impl::adl_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 71 · function

```
IteratorT boost::iterator_range_detail::iterator_range_impl::adl_begin(ForwardRange & r)
```

AST · строки 71–74

```
73 Возвращает IteratorT( boost::begin( r ) )
```

<a id="sym-1740074"></a>

## boost::iterator_range_detail::iterator_range_impl::adl_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 77 · function

```
IteratorT boost::iterator_range_detail::iterator_range_impl::adl_end(ForwardRange & r)
```

AST · строки 77–80

```
79 Возвращает IteratorT( boost::end( r ) )
```

<a id="sym-1740075"></a>

## boost::iterator_range_detail::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 84 · function

```
bool boost::iterator_range_detail::less_than(const Left & l,const Right & r)
```

AST · строки 84–90

```
86 Возвращает std::lexicographical_compare( boost::begin(l), boost::end(l), boost::begin(r), boost::end(r) )
```

<a id="sym-1740076"></a>

## boost::iterator_range_detail::greater_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 93 · function

```
bool boost::iterator_range_detail::greater_than(const Left & l,const Right & r)
```

Возвращает результат iterator_range_detail::less_than с аргументами r,l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает iterator_range_detail::less_than(r,l)
```

<a id="sym-1740077"></a>

## boost::iterator_range_detail::less_or_equal_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 99 · function

```
bool boost::iterator_range_detail::less_or_equal_than(const Left & l,const Right & r)
```

AST · строки 99–102

```
101 Возвращает !iterator_range_detail::less_than(r,l)
```

<a id="sym-1740078"></a>

## boost::iterator_range_detail::greater_or_equal_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 105 · function

```
bool boost::iterator_range_detail::greater_or_equal_than(const Left & l,const Right & r)
```

AST · строки 105–108

```
107 Возвращает !iterator_range_detail::less_than(l,r)
```

<a id="sym-1740079"></a>

## boost::iterator_range_detail::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 113 · function

```
bool boost::iterator_range_detail::equal(const Left & l,const Right & r)
```

Возвращает результат boost::equal с аргументами l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает boost::equal(l, r)
```

<a id="sym-1740080"></a>

## boost::iterator_range_detail::test_traversal_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 134 · prototype

```
incrementable_t boost::iterator_range_detail::test_traversal_tag(boost::incrementable_traversal_tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740081"></a>

## boost::iterator_range_detail::test_traversal_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 135 · prototype

```
bidirectional_t boost::iterator_range_detail::test_traversal_tag(boost::bidirectional_traversal_tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740082"></a>

## boost::iterator_range_detail::test_traversal_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 136 · prototype

```
random_access_t boost::iterator_range_detail::test_traversal_tag(boost::random_access_traversal_tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740083"></a>

## boost::iterator_range_detail::pure_iterator_traversal::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 162 · prototype

```
boost::iterator_range_detail::pure_iterator_traversal::BOOST_STATIC_CONSTANT(std::size_t,traversal_i=sizeof (iterator_range_detail::test_traversal_tag ((traversal_t ()))))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1740084"></a>

## boost::iterator_range_detail::iterator_range_base::iterator_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 211 · function

```
boost::iterator_range_detail::iterator_range_base::iterator_range_base()
```

AST · строки 211–215

```
212 Инициализирует — : m_Begin() , m_End()
214 Пустое тело функции.
```

<a id="sym-1740085"></a>

## boost::iterator_range_detail::iterator_range_base::iterator_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 218 · function

```
boost::iterator_range_detail::iterator_range_base::iterator_range_base(Iterator Begin,Iterator End)
```

AST · строки 218–222

```
219 Инициализирует — : m_Begin(Begin) , m_End(End)
221 Пустое тело функции.
```

<a id="sym-1740086"></a>

## boost::iterator_range_detail::iterator_range_base::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 225 · function

```
IteratorT boost::iterator_range_detail::iterator_range_base::begin() const
```

AST · строки 225–228

```
227 Возвращает m_Begin
```

<a id="sym-1740087"></a>

## boost::iterator_range_detail::iterator_range_base::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 230 · function

```
IteratorT boost::iterator_range_detail::iterator_range_base::end() const
```

AST · строки 230–233

```
232 Возвращает m_End
```

<a id="sym-1740088"></a>

## boost::iterator_range_detail::iterator_range_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 235 · function

```
bool boost::iterator_range_detail::iterator_range_base::empty() const
```

Результат определяет оператор == для левого операнда m_Begin и правого операнда m_End.

AST · строки 235–238

```
237 Возвращает m_Begin == m_End
```

<a id="sym-1740089"></a>

## boost::iterator_range_detail::iterator_range_base::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 240 · function

```
boost::iterator_range_detail::iterator_range_base::operator unspecified_bool_type() const
```

Возвращает результат safe_bool_t::to_unspecified_bool с аргументами  m_Begin != m_End, &iterator_range_base::m_Begin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 240–244

```
242 Возвращает safe_bool_t::to_unspecified_bool( m_Begin != m_End, &iterator_range_base::m_Begin)
```

<a id="sym-1740090"></a>

## boost::iterator_range_detail::iterator_range_base::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 246 · function

```
bool boost::iterator_range_detail::iterator_range_base::operator !() const
```

Возвращает результат empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает empty()
```

<a id="sym-1740091"></a>

## boost::iterator_range_detail::iterator_range_base::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 251 · function

```
bool boost::iterator_range_detail::iterator_range_base::equal(const iterator_range_base & r) const
```

AST · строки 251–254

```
253 Возвращает m_Begin == r.m_Begin && m_End == r.m_End
```

<a id="sym-1740092"></a>

## boost::iterator_range_detail::iterator_range_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 256 · function

```
reference boost::iterator_range_detail::iterator_range_base::front() const
```

AST · строки 256–260

```
258 Вызывает BOOST_ASSERT(!empty())
259 Возвращает *m_Begin
```

<a id="sym-1740093"></a>

## boost::iterator_range_detail::iterator_range_base::drop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 262 · function

```
void boost::iterator_range_detail::iterator_range_base::drop_front()
```

AST · строки 262–266

```
264 Вызывает BOOST_ASSERT(!empty())
265 Операция — ++m_Begin
```

<a id="sym-1740094"></a>

## boost::iterator_range_detail::iterator_range_base::drop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 268 · function

```
void boost::iterator_range_detail::iterator_range_base::drop_front(difference_type n)
```

AST · строки 268–272

```
270 Вызывает BOOST_ASSERT(n >= difference_type())
271 Вызывает std::advance(this->m_Begin, n)
```

<a id="sym-1740095"></a>

## boost::iterator_range_detail::iterator_range_base::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 275 · function

```
void boost::iterator_range_detail::iterator_range_base::pop_front()
```

Передаёт управление drop_front без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–275

```
275 Вызывает drop_front()
```

<a id="sym-1740096"></a>

## boost::iterator_range_detail::iterator_range_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 279 · function

```
void boost::iterator_range_detail::iterator_range_base::assign(Iterator first,Iterator last)
```

AST · строки 279–283

```
281 Записывает в m_Begin значение first
282 Записывает в m_End значение last
```

<a id="sym-1740097"></a>

## boost::iterator_range_detail::iterator_range_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 286 · function

```
void boost::iterator_range_detail::iterator_range_base::assign(const SinglePassRange & r)
```

AST · строки 286–290

```
288 Записывает в m_Begin значение impl::adl_begin(r)
289 Записывает в m_End значение impl::adl_end(r)
```

<a id="sym-1740098"></a>

## boost::iterator_range_detail::iterator_range_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 293 · function

```
void boost::iterator_range_detail::iterator_range_base::assign(SinglePassRange & r)
```

AST · строки 293–297

```
295 Записывает в m_Begin значение impl::adl_begin(r)
296 Записывает в m_End значение impl::adl_end(r)
```

<a id="sym-1740099"></a>

## boost::iterator_range_detail::iterator_range_base::iterator_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 310 · function

```
boost::iterator_range_detail::iterator_range_base::iterator_range_base()
```

AST · строки 310–312

```
311 Пустое тело функции.
```

<a id="sym-1740100"></a>

## boost::iterator_range_detail::iterator_range_base::iterator_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 315 · function

```
boost::iterator_range_detail::iterator_range_base::iterator_range_base(Iterator first,Iterator last)
```

AST · строки 315–318

```
316 Инициализирует — : base_type(first, last)
317 Пустое тело функции.
```

<a id="sym-1740101"></a>

## boost::iterator_range_detail::iterator_range_base::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 324 · function

```
reference boost::iterator_range_detail::iterator_range_base::back() const
```

AST · строки 324–328

```
326 Вызывает BOOST_ASSERT(!this->empty())
327 Возвращает *boost::prior(this->m_End)
```

<a id="sym-1740102"></a>

## boost::iterator_range_detail::iterator_range_base::drop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 330 · function

```
void boost::iterator_range_detail::iterator_range_base::drop_back()
```

AST · строки 330–334

```
332 Вызывает BOOST_ASSERT(!this->empty())
333 Операция — --this->m_End
```

<a id="sym-1740103"></a>

## boost::iterator_range_detail::iterator_range_base::drop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 336 · function

```
void boost::iterator_range_detail::iterator_range_base::drop_back(difference_type n)
```

AST · строки 336–340

```
338 Вызывает BOOST_ASSERT(n >= difference_type())
339 Вызывает std::advance(this->m_End, -n)
```

<a id="sym-1740104"></a>

## boost::iterator_range_detail::iterator_range_base::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 343 · function

```
void boost::iterator_range_detail::iterator_range_base::pop_back()
```

Передаёт управление drop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 343–343

```
343 Вызывает drop_back()
```

<a id="sym-1740105"></a>

## boost::iterator_range_detail::iterator_range_base::iterator_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 379 · function

```
boost::iterator_range_detail::iterator_range_base::iterator_range_base()
```

AST · строки 379–381

```
380 Пустое тело функции.
```

<a id="sym-1740106"></a>

## boost::iterator_range_detail::iterator_range_base::iterator_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 384 · function

```
boost::iterator_range_detail::iterator_range_base::iterator_range_base(Iterator first,Iterator last)
```

AST · строки 384–387

```
385 Инициализирует — : base_type(first, last)
386 Пустое тело функции.
```

<a id="sym-1740107"></a>

## boost::iterator_range_detail::iterator_range_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 390 · function

```
reference boost::iterator_range_detail::iterator_range_base::operator [](difference_type at) const
```

AST · строки 390–395

```
392 Вызывает BOOST_ASSERT(at >= 0)
393 Вызывает BOOST_ASSERT(static_cast<typename base_type::size_type>(at) < size())
394 Возвращает this->m_Begin[at]
```

<a id="sym-1740108"></a>

## boost::iterator_range_detail::iterator_range_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 402 · function

```
abstract_value_type boost::iterator_range_detail::iterator_range_base::operator ()(difference_type at) const
```

AST · строки 402–407

```
404 Вызывает BOOST_ASSERT(at >= 0)
405 Вызывает BOOST_ASSERT(static_cast<typename base_type::size_type>(at) < size())
406 Возвращает this->m_Begin[at]
```

<a id="sym-1740109"></a>

## boost::iterator_range_detail::iterator_range_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 409 · function

```
BOOST_DEDUCED_TYPENAME base_type::size_type boost::iterator_range_detail::iterator_range_base::size() const
```

Границы Ctags · строки 409–412

```
411 Возвращает this->m_End - this->m_Begin
```

<a id="sym-1740110"></a>

## boost::iterator_range::iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 481 · function

```
boost::iterator_range::iterator_range()
```

AST · строки 481–483

```
482 Пустое тело функции.
```

<a id="sym-1740111"></a>

## boost::iterator_range::iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 486 · function

```
boost::iterator_range::iterator_range(Iterator first,Iterator last)
```

AST · строки 486–489

```
487 Инициализирует — : base_type(first, last)
488 Пустое тело функции.
```

<a id="sym-1740112"></a>

## boost::iterator_range::iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 492 · function

```
boost::iterator_range::iterator_range(const SinglePassRange & r,BOOST_DEDUCED_TYPENAME::boost::enable_if<is_compatible_range<const SinglePassRange>>::type * =0)
```

AST · строки 492–500

```
498 Инициализирует — : base_type(impl::adl_begin(r), impl::adl_end(r))
499 Пустое тело функции.
```

<a id="sym-1740113"></a>

## boost::iterator_range::iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 503 · function

```
boost::iterator_range::iterator_range(SinglePassRange & r,BOOST_DEDUCED_TYPENAME::boost::enable_if<is_compatible_range<SinglePassRange>>::type * =0)
```

AST · строки 503–511

```
509 Инициализирует — : base_type(impl::adl_begin(r), impl::adl_end(r))
510 Пустое тело функции.
```

<a id="sym-1740114"></a>

## boost::iterator_range::iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 514 · function

```
boost::iterator_range::iterator_range(const SinglePassRange & r,iterator_range_detail::const_range_tag)
```

AST · строки 514–518

```
516 Инициализирует — : base_type(impl::adl_begin(r), impl::adl_end(r))
517 Пустое тело функции.
```

<a id="sym-1740115"></a>

## boost::iterator_range::iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 521 · function

```
boost::iterator_range::iterator_range(SinglePassRange & r,iterator_range_detail::range_tag)
```

AST · строки 521–525

```
523 Инициализирует — : base_type(impl::adl_begin(r), impl::adl_end(r))
524 Пустое тело функции.
```

<a id="sym-1740116"></a>

## boost::iterator_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 528 · function

```
iterator_range & boost::iterator_range::operator =(const iterator_range<Iterator> & other)
```

Границы Ctags · строки 528–532

```
530 Вызывает this->assign(other.begin(), other.end())
531 Возвращает *this
```

<a id="sym-1740117"></a>

## boost::iterator_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 535 · function

```
iterator_range & boost::iterator_range::operator =(iterator_range<Iterator> & other)
```

Границы Ctags · строки 535–539

```
537 Вызывает this->assign(other.begin(), other.end())
538 Возвращает *this
```

<a id="sym-1740118"></a>

## boost::iterator_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 542 · function

```
iterator_range & boost::iterator_range::operator =(SinglePassRange & r)
```

Границы Ctags · строки 542–546

```
544 Вызывает this->assign(r)
545 Возвращает *this
```

<a id="sym-1740119"></a>

## boost::iterator_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 549 · function

```
iterator_range & boost::iterator_range::operator =(const SinglePassRange & r)
```

Границы Ctags · строки 549–553

```
551 Вызывает this->assign(r)
552 Возвращает *this
```

<a id="sym-1740120"></a>

## boost::iterator_range::advance_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 555 · function

```
iterator_range & boost::iterator_range::advance_begin(BOOST_DEDUCED_TYPENAME base_type::difference_type n)
```

Границы Ctags · строки 555–560

```
558 Вызывает std::advance(this->m_Begin, n)
559 Возвращает *this
```

<a id="sym-1740121"></a>

## boost::iterator_range::advance_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 562 · function

```
iterator_range & boost::iterator_range::advance_end(BOOST_DEDUCED_TYPENAME base_type::difference_type n)
```

Границы Ctags · строки 562–567

```
565 Вызывает std::advance(this->m_End, n)
566 Возвращает *this
```

<a id="sym-1740122"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 588 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator ==(const ForwardRange & l,const iterator_range<IteratorT> & r)
```

Возвращает результат boost::equal с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает boost::equal( l, r )
```

<a id="sym-1740123"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 598 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator !=(const ForwardRange & l,const iterator_range<IteratorT> & r)
```

AST · строки 598–601

```
600 Возвращает !boost::equal( l, r )
```

<a id="sym-1740124"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 608 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator <(const ForwardRange & l,const iterator_range<IteratorT> & r)
```

Возвращает результат iterator_range_detail::less_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает iterator_range_detail::less_than( l, r )
```

<a id="sym-1740125"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 618 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator <=(const ForwardRange & l,const iterator_range<IteratorT> & r)
```

Возвращает результат iterator_range_detail::less_or_equal_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает iterator_range_detail::less_or_equal_than( l, r )
```

<a id="sym-1740126"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 628 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator >(const ForwardRange & l,const iterator_range<IteratorT> & r)
```

Возвращает результат iterator_range_detail::greater_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает iterator_range_detail::greater_than( l, r )
```

<a id="sym-1740127"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 638 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator >=(const ForwardRange & l,const iterator_range<IteratorT> & r)
```

Возвращает результат iterator_range_detail::greater_or_equal_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–641

```
640 Возвращает iterator_range_detail::greater_or_equal_than( l, r )
```

<a id="sym-1740128"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 645 · function

```
bool boost::operator ==(const iterator_range<Iterator1T> & l,const iterator_range<Iterator2T> & r)
```

Возвращает результат boost::equal с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает boost::equal( l, r )
```

<a id="sym-1740129"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 655 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator ==(const iterator_range<IteratorT> & l,const ForwardRange & r)
```

Возвращает результат boost::equal с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает boost::equal( l, r )
```

<a id="sym-1740130"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 663 · function

```
bool boost::operator !=(const iterator_range<Iterator1T> & l,const iterator_range<Iterator2T> & r)
```

AST · строки 663–666

```
665 Возвращает !boost::equal( l, r )
```

<a id="sym-1740131"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 673 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator !=(const iterator_range<IteratorT> & l,const ForwardRange & r)
```

AST · строки 673–676

```
675 Возвращает !boost::equal( l, r )
```

<a id="sym-1740132"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 681 · function

```
bool boost::operator <(const iterator_range<Iterator1T> & l,const iterator_range<Iterator2T> & r)
```

Возвращает результат iterator_range_detail::less_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–684

```
683 Возвращает iterator_range_detail::less_than( l, r )
```

<a id="sym-1740133"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 691 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator <(const iterator_range<IteratorT> & l,const ForwardRange & r)
```

Возвращает результат iterator_range_detail::less_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает iterator_range_detail::less_than( l, r )
```

<a id="sym-1740134"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 698 · function

```
bool boost::operator <=(const iterator_range<Iterator1T> & l,const iterator_range<Iterator2T> & r)
```

Возвращает результат iterator_range_detail::less_or_equal_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает iterator_range_detail::less_or_equal_than( l, r )
```

<a id="sym-1740135"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 708 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator <=(const iterator_range<IteratorT> & l,const ForwardRange & r)
```

Возвращает результат iterator_range_detail::less_or_equal_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–711

```
710 Возвращает iterator_range_detail::less_or_equal_than( l, r )
```

<a id="sym-1740136"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 715 · function

```
bool boost::operator >(const iterator_range<Iterator1T> & l,const iterator_range<Iterator2T> & r)
```

Возвращает результат iterator_range_detail::greater_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–718

```
717 Возвращает iterator_range_detail::greater_than( l, r )
```

<a id="sym-1740137"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 725 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator >(const iterator_range<IteratorT> & l,const ForwardRange & r)
```

Возвращает результат iterator_range_detail::greater_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает iterator_range_detail::greater_than( l, r )
```

<a id="sym-1740138"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 732 · function

```
bool boost::operator >=(const iterator_range<Iterator1T> & l,const iterator_range<Iterator2T> & r)
```

Возвращает результат iterator_range_detail::greater_or_equal_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает iterator_range_detail::greater_or_equal_than( l, r )
```

<a id="sym-1740139"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 742 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<mpl::not_<boost::is_base_and_derived<iterator_range_detail::iterator_range_tag,ForwardRange>>,bool>::type boost::operator >=(const iterator_range<IteratorT> & l,const ForwardRange & r)
```

Возвращает результат iterator_range_detail::greater_or_equal_than с аргументами  l, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–745

```
744 Возвращает iterator_range_detail::greater_or_equal_than( l, r )
```

<a id="sym-1740140"></a>

## boost::make_iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 759 · function

```
iterator_range<IteratorT> boost::make_iterator_range(IteratorT Begin,IteratorT End)
```

AST · строки 759–762

```
761 Возвращает iterator_range<IteratorT>( Begin, End )
```

<a id="sym-1740141"></a>

## boost::make_iterator_range_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 766 · function

```
iterator_range<IteratorT> boost::make_iterator_range_n(IteratorT first,IntegerT n)
```

AST · строки 766–769

```
768 Возвращает iterator_range<IteratorT>(first, boost::next(first, n))
```

<a id="sym-1740142"></a>

## boost::make_iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 778 · function

```
iterator_range<BOOST_DEDUCED_TYPENAME range_iterator<ForwardRange>::type> boost::make_iterator_range(ForwardRange & r)
```

AST с фрагментами · строки 778–782

```
780 Возвращает iterator_range< BOOST_DEDUCED_TYPENAME range_iterator<ForwardRange>::type > ( r, iterator_range_detail::range_tag() )
```

<a id="sym-1740143"></a>

## boost::make_iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 786 · function

```
iterator_range<BOOST_DEDUCED_TYPENAME range_iterator<const ForwardRange>::type> boost::make_iterator_range(const ForwardRange & r)
```

AST с фрагментами · строки 786–790

```
788 Возвращает iterator_range< BOOST_DEDUCED_TYPENAME range_iterator<const ForwardRange>::type > ( r, iterator_range_detail::const_range_tag() )
```

<a id="sym-1740144"></a>

## boost::iterator_range_detail::make_range_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 796 · function

```
iterator_range<BOOST_DEDUCED_TYPENAME range_iterator<Range>::type> boost::iterator_range_detail::make_range_impl(Range & r,BOOST_DEDUCED_TYPENAME range_difference<Range>::type advance_begin,BOOST_DEDUCED_TYPENAME range_difference<Range>::type advance_end)
```

AST с фрагментами · строки 796–813

```
807 Объявляет — BOOST_DEDUCED_TYPENAME range_iterator<Range>::type new_begin = boost::begin( r ), new_end = boost::end( r );
810 Вызывает std::advance( new_begin, advance_begin )
811 Вызывает std::advance( new_end, advance_end )
812 Возвращает make_iterator_range( new_begin, new_end )
```

<a id="sym-1740145"></a>

## boost::make_iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 818 · function

```
iterator_range<BOOST_DEDUCED_TYPENAME range_iterator<Range>::type> boost::make_iterator_range(Range & r,BOOST_DEDUCED_TYPENAME range_difference<Range>::type advance_begin,BOOST_DEDUCED_TYPENAME range_difference<Range>::type advance_end)
```

Возвращает результат iterator_range_detail::make_range_impl с аргументами  r, advance_begin, advance_end . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–823

```
822 Возвращает iterator_range_detail::make_range_impl( r, advance_begin, advance_end )
```

<a id="sym-1740146"></a>

## boost::make_iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 827 · function

```
iterator_range<BOOST_DEDUCED_TYPENAME range_iterator<const Range>::type> boost::make_iterator_range(const Range & r,BOOST_DEDUCED_TYPENAME range_difference<Range>::type advance_begin,BOOST_DEDUCED_TYPENAME range_difference<Range>::type advance_end)
```

Возвращает результат iterator_range_detail::make_range_impl с аргументами  r, advance_begin, advance_end . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–832

```
831 Возвращает iterator_range_detail::make_range_impl( r, advance_begin, advance_end )
```

<a id="sym-1740147"></a>

## boost::copy_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_core.hpp, строка 843 · function

```
SeqT boost::copy_range(const Range & r)
```

AST · строки 843–846

```
845 Возвращает SeqT( boost::begin( r ), boost::end( r ) )
```

<a id="sym-1740148"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_hash.hpp, строка 17 · function

```
std::size_t boost::hash_value(const iterator_range<T> & rng)
```

AST · строки 17–20

```
19 Возвращает boost::hash_range(rng.begin(), rng.end())
```

<a id="sym-1740149"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/iterator_range_io.hpp, строка 55 · function

```
std::basic_ostream<Elem,Traits> & boost::operator <<(std::basic_ostream<Elem,Traits> & Os,const iterator_range<IteratorT> & r)
```

Границы Ctags с фрагментами · строки 55–64

```
59 Вызывает std::copy( r.begin(), r.end(), std::ostream_iterator< BOOST_DEDUCED_TYPENAME iterator_value<IteratorT>::type, Elem, Traits>(Os) )
63 Возвращает Os
```

<a id="sym-1740150"></a>

## boost::range::joined_range::joined_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/join.hpp, строка 55 · function

```
boost::range::joined_range::joined_range(SinglePassRange1 & rng1,SinglePassRange2 & rng2)
```

AST · строки 55–61

```
56 Инициализирует — : base_t( iterator_t(rng1, rng2, range_detail::join_iterator_begin_tag()), iterator_t(rng1, rng2, range_detail::join_iterator_end_tag()) )
60 Пустое тело функции.
```

<a id="sym-1740151"></a>

## boost::range::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/join.hpp, строка 66 · function

```
joined_range<const SinglePassRange1,const SinglePassRange2> boost::range::join(const SinglePassRange1 & r1,const SinglePassRange2 & r2)
```

AST · строки 66–72

```
68 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<SinglePassRange1> ))
69 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<SinglePassRange2> ))
71 Возвращает joined_range<const SinglePassRange1, const SinglePassRange2>(r1, r2)
```

<a id="sym-1740152"></a>

## boost::range::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/join.hpp, строка 76 · function

```
joined_range<SinglePassRange1,SinglePassRange2> boost::range::join(SinglePassRange1 & r1,SinglePassRange2 & r2)
```

AST · строки 76–82

```
78 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<SinglePassRange1> ))
79 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<SinglePassRange2> ))
81 Возвращает joined_range<SinglePassRange1, SinglePassRange2>(r1, r2)
```

<a id="sym-1740153"></a>

## boost::range_detail_microsoft::mfc_ptr_array_iterator::mfc_ptr_array_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 134 · function

```
boost::range_detail_microsoft::mfc_ptr_array_iterator::mfc_ptr_array_iterator()
```

AST · строки 134–135

```
135 Пустое тело функции.
```

<a id="sym-1740154"></a>

## boost::range_detail_microsoft::mfc_ptr_array_iterator::mfc_ptr_array_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 137 · function

```
boost::range_detail_microsoft::mfc_ptr_array_iterator::mfc_ptr_array_iterator(ArrayT & arr,INT_PTR index)
```

AST · строки 137–139

```
137 Инициализирует — : super_t(index), m_parr(boost::addressof(arr))
139 Пустое тело функции.
```

<a id="sym-1740155"></a>

## boost::range_detail_microsoft::mfc_ptr_array_iterator::mfc_ptr_array_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 143 · function

```
boost::range_detail_microsoft::mfc_ptr_array_iterator::mfc_ptr_array_iterator(mfc_ptr_array_iterator<ArrayT_,PtrType_> const & other)
```

AST · строки 143–145

```
143 Инициализирует — : super_t(other.base()), m_parr(other.m_parr)
145 Пустое тело функции.
```

<a id="sym-1740156"></a>

## boost::range_detail_microsoft::mfc_ptr_array_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 151 · function

```
ref_t boost::range_detail_microsoft::mfc_ptr_array_iterator::dereference() const
```

AST · строки 151–155

```
153 Вызывает BOOST_ASSERT(0 <= this->base() && this->base() < m_parr->GetSize() && "out of range")
154 Возвращает *( m_parr->GetData() + this->base() )
```

<a id="sym-1740157"></a>

## boost::range_detail_microsoft::mfc_ptr_array_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 157 · function

```
bool boost::range_detail_microsoft::mfc_ptr_array_iterator::equal(self_t const & other) const
```

AST · строки 157–161

```
159 Вызывает BOOST_ASSERT(m_parr == other.m_parr && "iterators incompatible")
160 Возвращает this->base() == other.base()
```

<a id="sym-1740158"></a>

## boost::range_detail_microsoft::mfc_ptr_array_functions::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 167 · function

```
Iterator boost::range_detail_microsoft::mfc_ptr_array_functions::begin(X & x)
```

Возвращает результат Iterator с аргументами x, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает Iterator(x, 0)
```

<a id="sym-1740159"></a>

## boost::range_detail_microsoft::mfc_ptr_array_functions::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 173 · function

```
Iterator boost::range_detail_microsoft::mfc_ptr_array_functions::end(X & x)
```

AST · строки 173–176

```
175 Возвращает Iterator(x, x.GetSize())
```

<a id="sym-1740160"></a>

## boost::range_detail_microsoft::mfc_map_iterator::mfc_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 361 · function

```
boost::range_detail_microsoft::mfc_map_iterator::mfc_map_iterator()
```

AST · строки 361–362

```
362 Пустое тело функции.
```

<a id="sym-1740161"></a>

## boost::range_detail_microsoft::mfc_map_iterator::mfc_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 364 · function

```
boost::range_detail_microsoft::mfc_map_iterator::mfc_map_iterator(MapT const & map,POSITION pos)
```

AST · строки 364–368

```
364 Инициализирует — : m_pmap(boost::addressof(map)), m_posNext(pos)
367 Вызывает increment()
```

<a id="sym-1740162"></a>

## boost::range_detail_microsoft::mfc_map_iterator::mfc_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 370 · function

```
boost::range_detail_microsoft::mfc_map_iterator::mfc_map_iterator(MapT const & map)
```

AST · строки 370–372

```
370 Инициализирует — : m_pmap(&map), m_pos(0)
372 Пустое тело функции.
```

<a id="sym-1740163"></a>

## boost::range_detail_microsoft::mfc_map_iterator::mfc_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 376 · function

```
boost::range_detail_microsoft::mfc_map_iterator::mfc_map_iterator(mfc_map_iterator<MapT_,KeyT_,MappedT_> const & other)
```

AST · строки 376–380

```
376 Инициализирует — : m_pmap(other.m_pmap), m_pos(other.m_pos), m_posNext(other.m_posNext), m_key(other.m_key), m_mapped(other.m_mapped)
380 Пустое тело функции.
```

<a id="sym-1740164"></a>

## boost::range_detail_microsoft::mfc_map_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 388 · function

```
ref_t boost::range_detail_microsoft::mfc_map_iterator::dereference() const
```

AST · строки 388–392

```
390 Вызывает BOOST_ASSERT(m_pos != 0 && "out of range")
391 Возвращает std::make_pair(m_key, m_mapped)
```

<a id="sym-1740165"></a>

## boost::range_detail_microsoft::mfc_map_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 394 · function

```
void boost::range_detail_microsoft::mfc_map_iterator::increment()
```

AST · строки 394–405

```
396 Вызывает BOOST_ASSERT(m_pos != 0 && "out of range")
398 Если (m_posNext == 0)
399   Записывает в m_pos значение 0
400   Завершает вызов без значения
403 Записывает в m_pos значение m_posNext
404 Вызывает m_pmap->GetNextAssoc(m_posNext, m_key, m_mapped)
```

<a id="sym-1740166"></a>

## boost::range_detail_microsoft::mfc_map_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 407 · function

```
bool boost::range_detail_microsoft::mfc_map_iterator::equal(self_t const & other) const
```

AST · строки 407–411

```
409 Вызывает BOOST_ASSERT(m_pmap == other.m_pmap && "iterators incompatible")
410 Возвращает m_pos == other.m_pos
```

<a id="sym-1740167"></a>

## boost::range_detail_microsoft::mfc_map_functions::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 417 · function

```
Iterator boost::range_detail_microsoft::mfc_map_functions::begin(X & x)
```

AST · строки 417–420

```
419 Возвращает Iterator(x, x.GetStartPosition())
```

<a id="sym-1740168"></a>

## boost::range_detail_microsoft::mfc_map_functions::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 423 · function

```
Iterator boost::range_detail_microsoft::mfc_map_functions::end(X & x)
```

Возвращает результат Iterator с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает Iterator(x)
```

<a id="sym-1740169"></a>

## boost::range_detail_microsoft::mfc_cpair_map_iterator::mfc_cpair_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 461 · function

```
boost::range_detail_microsoft::mfc_cpair_map_iterator::mfc_cpair_map_iterator()
```

AST · строки 461–462

```
462 Пустое тело функции.
```

<a id="sym-1740170"></a>

## boost::range_detail_microsoft::mfc_cpair_map_iterator::mfc_cpair_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 464 · function

```
boost::range_detail_microsoft::mfc_cpair_map_iterator::mfc_cpair_map_iterator(MapT & map,PairT * pp)
```

AST · строки 464–466

```
464 Инициализирует — : m_pmap(boost::addressof(map)), m_pp(pp)
466 Пустое тело функции.
```

<a id="sym-1740171"></a>

## boost::range_detail_microsoft::mfc_cpair_map_iterator::mfc_cpair_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 470 · function

```
boost::range_detail_microsoft::mfc_cpair_map_iterator::mfc_cpair_map_iterator(mfc_cpair_map_iterator<MapT_,PairT_> const & other)
```

AST · строки 470–472

```
470 Инициализирует — : m_pmap(other.m_pmap), m_pp(other.m_pp)
472 Пустое тело функции.
```

<a id="sym-1740172"></a>

## boost::range_detail_microsoft::mfc_cpair_map_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 479 · function

```
ref_t boost::range_detail_microsoft::mfc_cpair_map_iterator::dereference() const
```

AST · строки 479–483

```
481 Вызывает BOOST_ASSERT(m_pp != 0 && "out of range")
482 Возвращает *m_pp
```

<a id="sym-1740173"></a>

## boost::range_detail_microsoft::mfc_cpair_map_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 485 · function

```
void boost::range_detail_microsoft::mfc_cpair_map_iterator::increment()
```

AST · строки 485–489

```
487 Вызывает BOOST_ASSERT(m_pp != 0 && "out of range")
488 Записывает в m_pp значение m_pmap->PGetNextAssoc(m_pp)
```

<a id="sym-1740174"></a>

## boost::range_detail_microsoft::mfc_cpair_map_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 491 · function

```
bool boost::range_detail_microsoft::mfc_cpair_map_iterator::equal(self_t const & other) const
```

AST · строки 491–495

```
493 Вызывает BOOST_ASSERT(m_pmap == other.m_pmap && "iterators incompatible")
494 Возвращает m_pp == other.m_pp
```

<a id="sym-1740175"></a>

## boost::range_detail_microsoft::mfc_cpair_map_functions::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 501 · function

```
Iterator boost::range_detail_microsoft::mfc_cpair_map_functions::begin(X & x)
```

AST · строки 501–512

```
506 Ветка препроцессора — #if !defined(NDEBUG)
507   Если (x.GetCount() == 0)
508     Возвращает Iterator(x, 0)
511 Возвращает Iterator(x, x.PGetFirstAssoc())
```

<a id="sym-1740176"></a>

## boost::range_detail_microsoft::mfc_cpair_map_functions::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 515 · function

```
Iterator boost::range_detail_microsoft::mfc_cpair_map_functions::end(X & x)
```

Возвращает результат Iterator с аргументами x, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает Iterator(x, 0)
```

<a id="sym-1740177"></a>

## boost::range_detail_microsoft::customization::fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 731 · function

```
result_type boost::range_detail_microsoft::customization::fun::operator ()(PtrType_ p) const
```

AST · строки 731–734

```
733 Возвращает static_cast<result_type>(p)
```

<a id="sym-1740178"></a>

## boost::range_detail_microsoft::customization::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 748 · function

```
Iterator boost::range_detail_microsoft::customization::begin(X & x)
```

AST · строки 748–751

```
750 Возвращает Iterator(boost::begin<BaseClass>(x), fun<X>())
```

<a id="sym-1740179"></a>

## boost::range_detail_microsoft::customization::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 754 · function

```
Iterator boost::range_detail_microsoft::customization::end(X & x)
```

AST · строки 754–757

```
756 Возвращает Iterator(boost::end<BaseClass>(x), fun<X>())
```

<a id="sym-1740180"></a>

## boost::range_detail_microsoft::customization::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 807 · function

```
mutable_<Iterator,X>::type boost::range_detail_microsoft::customization::begin(X & x)
```

Возвращает результат x.GetBuffer с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–810

```
809 Возвращает x.GetBuffer(0)
```

<a id="sym-1740181"></a>

## boost::range_detail_microsoft::customization::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 813 · function

```
Iterator boost::range_detail_microsoft::customization::begin(X const & x)
```

AST · строки 813–816

```
815 Возвращает x
```

<a id="sym-1740182"></a>

## boost::range_detail_microsoft::customization::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc.hpp, строка 819 · function

```
Iterator boost::range_detail_microsoft::customization::end(X & x)
```

AST · строки 819–822

```
821 Возвращает begin<Iterator>(x) + x.GetLength()
```

<a id="sym-1740183"></a>

## boost::range_detail::select_first::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc_map.hpp, строка 40 · function

```
result_type boost::range_detail::select_first::operator ()(argument_type r) const
```

AST · строки 40–43

```
42 Возвращает r.key
```

<a id="sym-1740184"></a>

## boost::range_detail::select_second_mutable::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc_map.hpp, строка 53 · function

```
result_type boost::range_detail::select_second_mutable::operator ()(argument_type r) const
```

AST · строки 53–56

```
55 Возвращает r.value
```

<a id="sym-1740185"></a>

## boost::range_detail::select_second_const::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc_map.hpp, строка 66 · function

```
result_type boost::range_detail::select_second_const::operator ()(argument_type r) const
```

AST · строки 66–69

```
68 Возвращает r.value
```

<a id="sym-1740186"></a>

## boost::range_detail::select_first::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc_map.hpp, строка 80 · function

```
result_type boost::range_detail::select_first::operator ()(argument_type r) const
```

AST · строки 80–83

```
82 Возвращает r.key
```

<a id="sym-1740187"></a>

## boost::range_detail::select_second_mutable::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc_map.hpp, строка 92 · function

```
result_type boost::range_detail::select_second_mutable::operator ()(argument_type r) const
```

AST · строки 92–95

```
94 Возвращает r.value
```

<a id="sym-1740188"></a>

## boost::range_detail::select_second_const::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/mfc_map.hpp, строка 104 · function

```
result_type boost::range_detail::select_second_const::operator ()(argument_type r) const
```

AST · строки 104–107

```
106 Возвращает r.value
```

<a id="sym-1740189"></a>

## boost::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 39 · function

```
Value boost::accumulate(const SinglePassRange & rng,Value init)
```

AST · строки 39–45

```
41 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange>))
44 Возвращает std::accumulate(boost::begin(rng), boost::end(rng), init)
```

<a id="sym-1740190"></a>

## boost::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 48 · function

```
Value boost::accumulate(const SinglePassRange & rng,Value init,BinaryOperation op)
```

AST · строки 48–55

```
51 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange> ))
54 Возвращает std::accumulate(boost::begin(rng), boost::end(rng), init, op)
```

<a id="sym-1740191"></a>

## boost::range_detail::inner_product_precondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 60 · function

```
bool boost::range_detail::inner_product_precondition(const SinglePassRange1 &,const SinglePassRange2 &,std::input_iterator_tag,std::input_iterator_tag)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–67

```
66 Возвращает true
```

<a id="sym-1740192"></a>

## boost::range_detail::inner_product_precondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 70 · function

```
bool boost::range_detail::inner_product_precondition(const SinglePassRange1 & rng1,const SinglePassRange2 & rng2,std::forward_iterator_tag,std::forward_iterator_tag)
```

AST · строки 70–77

```
76 Возвращает boost::size(rng2) >= boost::size(rng1)
```

<a id="sym-1740193"></a>

## boost::inner_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 86 · function

```
Value boost::inner_product(const SinglePassRange1 & rng1,const SinglePassRange2 & rng2,Value init)
```

AST · строки 86–106

```
91 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange1>))
94 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange2>))
97 Объявляет — BOOST_ASSERT( range_detail::inner_product_precondition( rng1, rng2, typename range_category<const SinglePassRange1>::type(), typename range_category<const SinglePassRange2>::type()));
103 Возвращает std::inner_product( boost::begin(rng1), boost::end(rng1), boost::begin(rng2), init)
```

<a id="sym-1740194"></a>

## boost::inner_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 115 · function

```
Value boost::inner_product(const SinglePassRange1 & rng1,const SinglePassRange2 & rng2,Value init,BinaryOperation1 op1,BinaryOperation2 op2)
```

AST · строки 115–137

```
122 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange1>))
125 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange2>))
128 Объявляет — BOOST_ASSERT( range_detail::inner_product_precondition( rng1, rng2, typename range_category<const SinglePassRange1>::type(), typename range_category<const SinglePassRange2>::type()));
134 Возвращает std::inner_product( boost::begin(rng1), boost::end(rng1), boost::begin(rng2), init, op1, op2)
```

<a id="sym-1740195"></a>

## boost::partial_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 140 · function

```
OutputIterator boost::partial_sum(const SinglePassRange & rng,OutputIterator result)
```

AST · строки 140–147

```
143 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange>))
146 Возвращает std::partial_sum(boost::begin(rng), boost::end(rng), result)
```

<a id="sym-1740196"></a>

## boost::partial_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 150 · function

```
OutputIterator boost::partial_sum(const SinglePassRange & rng,OutputIterator result,BinaryOperation op)
```

AST · строки 150–159

```
155 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange>))
158 Возвращает std::partial_sum(boost::begin(rng), boost::end(rng), result, op)
```

<a id="sym-1740197"></a>

## boost::adjacent_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 162 · function

```
OutputIterator boost::adjacent_difference(const SinglePassRange & rng,OutputIterator result)
```

AST · строки 162–171

```
166 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange>))
169 Возвращает std::adjacent_difference(boost::begin(rng), boost::end(rng), result)
```

<a id="sym-1740198"></a>

## boost::adjacent_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/numeric.hpp, строка 174 · function

```
OutputIterator boost::adjacent_difference(const SinglePassRange & rng,OutputIterator result,BinaryOperation op)
```

AST · строки 174–184

```
179 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( SinglePassRangeConcept<const SinglePassRange>))
182 Возвращает std::adjacent_difference(boost::begin(rng), boost::end(rng), result, op)
```

<a id="sym-1740199"></a>

## boost::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/rbegin.hpp, строка 26 · function

```
BOOST_DEDUCED_TYPENAME range_reverse_iterator<C>::type boost::rbegin(C & c)
```

AST с фрагментами · строки 26–31

```
28 Операция — typedef BOOST_DEDUCED_TYPENAME range_reverse_iterator<C>::type iter_type;
30 Возвращает iter_type( boost::end( c ) )
```

<a id="sym-1740200"></a>

## boost::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/rbegin.hpp, строка 35 · function

```
BOOST_DEDUCED_TYPENAME range_reverse_iterator<const C>::type boost::rbegin(const C & c)
```

AST с фрагментами · строки 35–40

```
37 Операция — typedef BOOST_DEDUCED_TYPENAME range_reverse_iterator<const C>::type iter_type;
39 Возвращает iter_type( boost::end( c ) )
```

<a id="sym-1740201"></a>

## boost::const_rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/rbegin.hpp, строка 44 · function

```
BOOST_DEDUCED_TYPENAME range_reverse_iterator<const T>::type boost::const_rbegin(const T & r)
```

Возвращает результат boost::rbegin с аргументами  r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает boost::rbegin( r )
```

<a id="sym-1740202"></a>

## boost::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/rend.hpp, строка 26 · function

```
BOOST_DEDUCED_TYPENAME range_reverse_iterator<C>::type boost::rend(C & c)
```

AST с фрагментами · строки 26–31

```
28 Операция — typedef BOOST_DEDUCED_TYPENAME range_reverse_iterator<C>::type iter_type;
30 Возвращает iter_type( boost::begin( c ) )
```

<a id="sym-1740203"></a>

## boost::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/rend.hpp, строка 35 · function

```
BOOST_DEDUCED_TYPENAME range_reverse_iterator<const C>::type boost::rend(const C & c)
```

AST с фрагментами · строки 35–40

```
37 Операция — typedef BOOST_DEDUCED_TYPENAME range_reverse_iterator<const C>::type iter_type;
39 Возвращает iter_type( boost::begin( c ) )
```

<a id="sym-1740204"></a>

## boost::const_rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/rend.hpp, строка 44 · function

```
BOOST_DEDUCED_TYPENAME range_reverse_iterator<const T>::type boost::const_rend(const T & r)
```

Возвращает результат boost::rend с аргументами  r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает boost::rend( r )
```

<a id="sym-1740205"></a>

## boost::range_detail::range_calculate_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/size.hpp, строка 37 · function

```
::boost::enable_if<has_member_size<SinglePassRange>,typename range_size<const SinglePassRange>::type>::type boost::range_detail::range_calculate_size(const SinglePassRange & rng)
```

Возвращает результат rng.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает rng.size()
```

<a id="sym-1740206"></a>

## boost::range_detail::range_calculate_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/size.hpp, строка 47 · function

```
disable_if<has_member_size<SinglePassRange>,typename range_size<const SinglePassRange>::type>::type boost::range_detail::range_calculate_size(const SinglePassRange & rng)
```

AST · строки 47–50

```
49 Возвращает std::distance(boost::begin(rng), boost::end(rng))
```

<a id="sym-1740207"></a>

## boost::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/size.hpp, строка 55 · function

```
range_size<const SinglePassRange>::type boost::size(const SinglePassRange & rng)
```

AST с фрагментами · строки 55–72

```
61 Ветка препроцессора — #if BOOST_RANGE_ENABLE_CONCEPT_ASSERT == 1
62   Вызывает BOOST_RANGE_CONCEPT_ASSERT((boost::SinglePassRangeConcept<SinglePassRange>))
65 Ветка препроцессора — #if !BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x564)) && \
68   Объявляет — using namespace range_detail;
71 Возвращает range_calculate_size(rng)
```

<a id="sym-1740208"></a>

## boost::detail::has_size_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/size_type.hpp, строка 45 · prototype

```
yes_type boost::detail::has_size_type::test(BOOST_DEDUCED_TYPENAME C::size_type x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740209"></a>

## boost::detail::has_size_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/size_type.hpp, строка 48 · prototype

```
no_type boost::detail::has_size_type::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740210"></a>

## boost::range_detail::sub_range_base::sub_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 62 · function

```
boost::range_detail::sub_range_base::sub_range_base()
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1740211"></a>

## boost::range_detail::sub_range_base::sub_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 67 · function

```
boost::range_detail::sub_range_base::sub_range_base(Iterator first,Iterator last)
```

AST · строки 67–70

```
68 Инициализирует — : base(first, last)
69 Пустое тело функции.
```

<a id="sym-1740212"></a>

## boost::range_detail::sub_range_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 72 · function

```
reference boost::range_detail::sub_range_base::front()
```

Возвращает результат base::front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает base::front()
```

<a id="sym-1740213"></a>

## boost::range_detail::sub_range_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 77 · function

```
const_reference boost::range_detail::sub_range_base::front() const
```

Возвращает результат base::front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает base::front()
```

<a id="sym-1740214"></a>

## boost::range_detail::sub_range_base::sub_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 89 · function

```
boost::range_detail::sub_range_base::sub_range_base()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1740215"></a>

## boost::range_detail::sub_range_base::sub_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 94 · function

```
boost::range_detail::sub_range_base::sub_range_base(Iterator first,Iterator last)
```

AST · строки 94–97

```
95 Инициализирует — : base(first, last)
96 Пустое тело функции.
```

<a id="sym-1740216"></a>

## boost::range_detail::sub_range_base::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 99 · function

```
BOOST_DEDUCED_TYPENAME base::reference boost::range_detail::sub_range_base::back()
```

Возвращает результат base::back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–102

```
101 Возвращает base::back()
```

<a id="sym-1740217"></a>

## boost::range_detail::sub_range_base::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 104 · function

```
BOOST_DEDUCED_TYPENAME base::const_reference boost::range_detail::sub_range_base::back() const
```

Возвращает результат base::back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 104–107

```
106 Возвращает base::back()
```

<a id="sym-1740218"></a>

## boost::range_detail::sub_range_base::sub_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 117 · function

```
boost::range_detail::sub_range_base::sub_range_base()
```

AST · строки 117–119

```
118 Пустое тело функции.
```

<a id="sym-1740219"></a>

## boost::range_detail::sub_range_base::sub_range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 122 · function

```
boost::range_detail::sub_range_base::sub_range_base(Iterator first,Iterator last)
```

AST · строки 122–125

```
123 Инициализирует — : base(first, last)
124 Пустое тело функции.
```

<a id="sym-1740220"></a>

## boost::range_detail::sub_range_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 128 · function

```
BOOST_DEDUCED_TYPENAME base::reference boost::range_detail::sub_range_base::operator [](BOOST_DEDUCED_TYPENAME base::difference_type n)
```

AST · строки 128–131

```
130 Возвращает this->begin()[n]
```

<a id="sym-1740221"></a>

## boost::range_detail::sub_range_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 134 · function

```
BOOST_DEDUCED_TYPENAME base::const_reference boost::range_detail::sub_range_base::operator [](BOOST_DEDUCED_TYPENAME base::difference_type n) const
```

AST · строки 134–137

```
136 Возвращает this->begin()[n]
```

<a id="sym-1740222"></a>

## boost::sub_range::sub_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 182 · function

```
boost::sub_range::sub_range()
```

AST · строки 182–183

```
183 Пустое тело функции.
```

<a id="sym-1740223"></a>

## boost::sub_range::sub_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 186 · function

```
boost::sub_range::sub_range(const sub_range & r)
```

AST · строки 186–189

```
187 Инициализирует — : base(impl::adl_begin(const_cast<base&>(static_cast<const base&>(r))), impl::adl_end(const_cast<base&>(static_cast<const base&>(r))))
189 Пустое тело функции.
```

<a id="sym-1740224"></a>

## boost::sub_range::sub_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 193 · function

```
boost::sub_range::sub_range(ForwardRange2 & r,BOOST_DEDUCED_TYPENAME::boost::enable_if<is_compatible_range<ForwardRange2>>::type * =0)
```

AST · строки 193–201

```
199 Инициализирует — : base(impl::adl_begin(r), impl::adl_end(r))
200 Пустое тело функции.
```

<a id="sym-1740225"></a>

## boost::sub_range::sub_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 204 · function

```
boost::sub_range::sub_range(const ForwardRange2 & r,BOOST_DEDUCED_TYPENAME::boost::enable_if<is_compatible_range<const ForwardRange2>>::type * =0)
```

AST · строки 204–212

```
210 Инициализирует — : base(impl::adl_begin(r), impl::adl_end(r))
211 Пустое тело функции.
```

<a id="sym-1740226"></a>

## boost::sub_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 214 · function

```
BOOST_DEDUCED_TYPENAME base::const_iterator boost::sub_range::begin() const
```

Возвращает результат base::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 214–217

```
216 Возвращает base::begin()
```

<a id="sym-1740227"></a>

## boost::sub_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 219 · function

```
BOOST_DEDUCED_TYPENAME base::iterator boost::sub_range::begin()
```

Возвращает результат base::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 219–222

```
221 Возвращает base::begin()
```

<a id="sym-1740228"></a>

## boost::sub_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 224 · function

```
BOOST_DEDUCED_TYPENAME base::const_iterator boost::sub_range::end() const
```

Возвращает результат base::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 224–227

```
226 Возвращает base::end()
```

<a id="sym-1740229"></a>

## boost::sub_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 229 · function

```
BOOST_DEDUCED_TYPENAME base::iterator boost::sub_range::end()
```

Возвращает результат base::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 229–232

```
231 Возвращает base::end()
```

<a id="sym-1740230"></a>

## boost::sub_range::sub_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 235 · function

```
boost::sub_range::sub_range(Iter first,Iter last)
```

AST · строки 235–237

```
235 Инициализирует — : base( first, last )
237 Пустое тело функции.
```

<a id="sym-1740231"></a>

## boost::sub_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 244 · function

```
BOOST_DEDUCED_TYPENAME::boost::enable_if<is_compatible_range<ForwardRange2>,sub_range &>::type boost::sub_range::operator =(ForwardRange2 & r)
```

AST · строки 244–248

```
246 Вызывает iterator_range_::operator=( r )
247 Возвращает *this
```

<a id="sym-1740232"></a>

## boost::sub_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 255 · function

```
BOOST_DEDUCED_TYPENAME::boost::enable_if<is_compatible_range<const ForwardRange2>,sub_range &>::type boost::sub_range::operator =(const ForwardRange2 & r)
```

AST · строки 255–259

```
257 Вызывает iterator_range_::operator=( r )
258 Возвращает *this
```

<a id="sym-1740233"></a>

## boost::sub_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 261 · function

```
sub_range & boost::sub_range::operator =(const sub_range & r)
```

Границы Ctags · строки 261–265

```
263 Вызывает iterator_range_::operator=( static_cast<const iterator_range_&>(r) )
264 Возвращает *this
```

<a id="sym-1740234"></a>

## boost::sub_range::advance_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 267 · function

```
sub_range & boost::sub_range::advance_begin(BOOST_DEDUCED_TYPENAME base::difference_type n)
```

Границы Ctags · строки 267–272

```
270 Вызывает std::advance(this->m_Begin, n)
271 Возвращает *this
```

<a id="sym-1740235"></a>

## boost::sub_range::advance_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/range/sub_range.hpp, строка 274 · function

```
sub_range & boost::sub_range::advance_end(BOOST_DEDUCED_TYPENAME base::difference_type n)
```

Границы Ctags · строки 274–279

```
277 Вызывает std::advance(this->m_End, n)
278 Возвращает *this
```

<a id="sym-1740236"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 45 · function

```
std::basic_string<CharT> boost::ratio_string::symbol()
```

Возвращает результат prefix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает prefix()
```

<a id="sym-1740237"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 46 · prototype

```
std::basic_string<CharT> boost::ratio_string::prefix()
```

[Разбор связанной реализации](symbols-1741.md#sym-1740238)

<a id="sym-1740238"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 51 · function

```
std::basic_string<CharT> boost::ratio_string::prefix()
```

AST · строки 51–57

```
53 Объявляет — std::basic_ostringstream<CharT> os;
54 Операция — os << CharT('[') << Ratio::num << CharT('/') << Ratio::den << CharT(']')
56 Возвращает os.str()
```

<a id="sym-1740239"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 64 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'a'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает std::string(1, 'a')
```

<a id="sym-1740240"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 65 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "atto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает std::string("atto")
```

<a id="sym-1740241"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 71 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'a'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает std::u16string(1, u'a')
```

<a id="sym-1740242"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 72 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"atto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает std::u16string(u"atto")
```

<a id="sym-1740243"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 78 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'a'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает std::u32string(1, U'a')
```

<a id="sym-1740244"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 79 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"atto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает std::u32string(U"atto")
```

<a id="sym-1740245"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 85 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'a'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает std::wstring(1, L'a')
```

<a id="sym-1740246"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 86 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"atto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает std::wstring(L"atto")
```

<a id="sym-1740247"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 94 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'f'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает std::string(1, 'f')
```

<a id="sym-1740248"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 95 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "femto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает std::string("femto")
```

<a id="sym-1740249"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 101 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'f'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает std::u16string(1, u'f')
```

<a id="sym-1740250"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 102 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"femto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает std::u16string(u"femto")
```

<a id="sym-1740251"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 108 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'f'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает std::u32string(1, U'f')
```

<a id="sym-1740252"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 109 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"femto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает std::u32string(U"femto")
```

<a id="sym-1740253"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 115 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'f'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает std::wstring(1, L'f')
```

<a id="sym-1740254"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 116 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"femto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает std::wstring(L"femto")
```

<a id="sym-1740255"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 124 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'p'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает std::string(1, 'p')
```

<a id="sym-1740256"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 125 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "pico". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает std::string("pico")
```

<a id="sym-1740257"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 131 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'p'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает std::u16string(1, u'p')
```

<a id="sym-1740258"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 132 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"pico". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает std::u16string(u"pico")
```

<a id="sym-1740259"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 138 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'p'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает std::u32string(1, U'p')
```

<a id="sym-1740260"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 139 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"pico". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает std::u32string(U"pico")
```

<a id="sym-1740261"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 145 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'p'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает std::wstring(1, L'p')
```

<a id="sym-1740262"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 146 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"pico". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает std::wstring(L"pico")
```

<a id="sym-1740263"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 154 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'n'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает std::string(1, 'n')
```

<a id="sym-1740264"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 155 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "nano". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает std::string("nano")
```

<a id="sym-1740265"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 161 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'n'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает std::u16string(1, u'n')
```

<a id="sym-1740266"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 162 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"nano". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает std::u16string(u"nano")
```

<a id="sym-1740267"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 168 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'n'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает std::u32string(1, U'n')
```

<a id="sym-1740268"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 169 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"nano". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает std::u32string(U"nano")
```

<a id="sym-1740269"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 175 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'n'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает std::wstring(1, L'n')
```

<a id="sym-1740270"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 176 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"nano". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает std::wstring(L"nano")
```

<a id="sym-1740271"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 184 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами "\xC2\xB5". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает std::string("\xC2\xB5")
```

<a id="sym-1740272"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 185 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "micro". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает std::string("micro")
```

<a id="sym-1740273"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 191 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'\xB5'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает std::u16string(1, u'\xB5')
```

<a id="sym-1740274"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 192 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"micro". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает std::u16string(u"micro")
```

<a id="sym-1740275"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 198 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'\xB5'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает std::u32string(1, U'\xB5')
```

<a id="sym-1740276"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 199 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"micro". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает std::u32string(U"micro")
```

<a id="sym-1740277"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 205 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'\xB5'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает std::wstring(1, L'\xB5')
```

<a id="sym-1740278"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 206 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"micro". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает std::wstring(L"micro")
```

<a id="sym-1740279"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 214 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'm'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает std::string(1, 'm')
```

<a id="sym-1740280"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 215 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "milli". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает std::string("milli")
```

<a id="sym-1740281"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 221 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'm'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает std::u16string(1, u'm')
```

<a id="sym-1740282"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 222 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"milli". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает std::u16string(u"milli")
```

<a id="sym-1740283"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 228 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'm'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает std::u32string(1, U'm')
```

<a id="sym-1740284"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 229 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"milli". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает std::u32string(U"milli")
```

<a id="sym-1740285"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 235 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'm'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает std::wstring(1, L'm')
```

<a id="sym-1740286"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 236 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"milli". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает std::wstring(L"milli")
```

<a id="sym-1740287"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 244 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'c'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает std::string(1, 'c')
```

<a id="sym-1740288"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 245 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "centi". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает std::string("centi")
```

<a id="sym-1740289"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 251 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'c'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает std::u16string(1, u'c')
```

<a id="sym-1740290"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 252 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"centi". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает std::u16string(u"centi")
```

<a id="sym-1740291"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 258 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'c'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает std::u32string(1, U'c')
```

<a id="sym-1740292"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 259 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"centi". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–259

```
259 Возвращает std::u32string(U"centi")
```

<a id="sym-1740293"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 265 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'c'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает std::wstring(1, L'c')
```

<a id="sym-1740294"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 266 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"centi". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает std::wstring(L"centi")
```

<a id="sym-1740295"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 274 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'd'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает std::string(1, 'd')
```

<a id="sym-1740296"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 275 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "deci". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает std::string("deci")
```

<a id="sym-1740297"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 281 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'd'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает std::u16string(1, u'd')
```

<a id="sym-1740298"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 282 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"deci". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает std::u16string(u"deci")
```

<a id="sym-1740299"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 288 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'd'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает std::u32string(1, U'd')
```

<a id="sym-1740300"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 289 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"deci". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает std::u32string(U"deci")
```

<a id="sym-1740301"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 295 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'd'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает std::wstring(1, L'd')
```

<a id="sym-1740302"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 296 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"deci". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает std::wstring(L"deci")
```

<a id="sym-1740303"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 306 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами "da". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает std::string("da")
```

<a id="sym-1740304"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 307 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "deca". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает std::string("deca")
```

<a id="sym-1740305"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 313 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами u"da". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает std::u16string(u"da")
```

<a id="sym-1740306"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 314 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"deca". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–314

```
314 Возвращает std::u16string(u"deca")
```

<a id="sym-1740307"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 320 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами U"da". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает std::u32string(U"da")
```

<a id="sym-1740308"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 321 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"deca". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает std::u32string(U"deca")
```

<a id="sym-1740309"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 327 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами L"da". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает std::wstring(L"da")
```

<a id="sym-1740310"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 328 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"deca". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает std::wstring(L"deca")
```

<a id="sym-1740311"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 336 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'h'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает std::string(1, 'h')
```

<a id="sym-1740312"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 337 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "hecto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает std::string("hecto")
```

<a id="sym-1740313"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 343 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'h'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–343

```
343 Возвращает std::u16string(1, u'h')
```

<a id="sym-1740314"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 344 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"hecto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает std::u16string(u"hecto")
```

<a id="sym-1740315"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 350 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'h'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–350

```
350 Возвращает std::u32string(1, U'h')
```

<a id="sym-1740316"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 351 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"hecto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает std::u32string(U"hecto")
```

<a id="sym-1740317"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 357 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'h'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает std::wstring(1, L'h')
```

<a id="sym-1740318"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 358 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"hecto". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–358

```
358 Возвращает std::wstring(L"hecto")
```

<a id="sym-1740319"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 366 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'k'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает std::string(1, 'k')
```

<a id="sym-1740320"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 367 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "kilo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает std::string("kilo")
```

<a id="sym-1740321"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 373 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'k'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает std::u16string(1, u'k')
```

<a id="sym-1740322"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 374 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"kilo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–374

```
374 Возвращает std::u16string(u"kilo")
```

<a id="sym-1740323"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 380 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'k'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает std::u32string(1, U'k')
```

<a id="sym-1740324"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 381 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"kilo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–381

```
381 Возвращает std::u32string(U"kilo")
```

<a id="sym-1740325"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 387 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'k'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает std::wstring(1, L'k')
```

<a id="sym-1740326"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 388 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"kilo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–388

```
388 Возвращает std::wstring(L"kilo")
```

<a id="sym-1740327"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 396 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'M'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает std::string(1, 'M')
```

<a id="sym-1740328"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 397 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "mega". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает std::string("mega")
```

<a id="sym-1740329"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 403 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'M'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает std::u16string(1, u'M')
```

<a id="sym-1740330"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 404 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"mega". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–404

```
404 Возвращает std::u16string(u"mega")
```

<a id="sym-1740331"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 410 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'M'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает std::u32string(1, U'M')
```

<a id="sym-1740332"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 411 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"mega". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает std::u32string(U"mega")
```

<a id="sym-1740333"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 417 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'M'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–417

```
417 Возвращает std::wstring(1, L'M')
```

<a id="sym-1740334"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 418 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"mega". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–418

```
418 Возвращает std::wstring(L"mega")
```

<a id="sym-1740335"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 426 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'G'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–426

```
426 Возвращает std::string(1, 'G')
```

<a id="sym-1740336"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 427 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "giga". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–427

```
427 Возвращает std::string("giga")
```

<a id="sym-1740337"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 433 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'G'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–433

```
433 Возвращает std::u16string(1, u'G')
```

<a id="sym-1740338"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 434 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"giga". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает std::u16string(u"giga")
```

<a id="sym-1740339"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 440 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'G'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–440

```
440 Возвращает std::u32string(1, U'G')
```

<a id="sym-1740340"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 441 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"giga". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–441

```
441 Возвращает std::u32string(U"giga")
```

<a id="sym-1740341"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 447 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'G'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–447

```
447 Возвращает std::wstring(1, L'G')
```

<a id="sym-1740342"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 448 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"giga". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает std::wstring(L"giga")
```

<a id="sym-1740343"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 456 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'T'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–456

```
456 Возвращает std::string(1, 'T')
```

<a id="sym-1740344"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 457 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "tera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–457

```
457 Возвращает std::string("tera")
```

<a id="sym-1740345"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 463 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'T'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–463

```
463 Возвращает std::u16string(1, u'T')
```

<a id="sym-1740346"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 464 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"tera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает std::u16string(u"tera")
```

<a id="sym-1740347"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 470 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'T'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает std::u32string(1, U'T')
```

<a id="sym-1740348"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 471 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"tera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает std::u32string(U"tera")
```

<a id="sym-1740349"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 477 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'T'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–477

```
477 Возвращает std::wstring(1, L'T')
```

<a id="sym-1740350"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 478 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"tera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает std::wstring(L"tera")
```

<a id="sym-1740351"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 486 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'P'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–486

```
486 Возвращает std::string(1, 'P')
```

<a id="sym-1740352"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 487 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "peta". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает std::string("peta")
```

<a id="sym-1740353"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 493 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'P'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–493

```
493 Возвращает std::u16string(1, u'P')
```

<a id="sym-1740354"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 494 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"peta". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–494

```
494 Возвращает std::u16string(u"peta")
```

<a id="sym-1740355"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 500 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'P'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–500

```
500 Возвращает std::u32string(1, U'P')
```

<a id="sym-1740356"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 501 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"peta". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает std::u32string(U"peta")
```

<a id="sym-1740357"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 507 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'P'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–507

```
507 Возвращает std::wstring(1, L'P')
```

<a id="sym-1740358"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 508 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"peta". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–508

```
508 Возвращает std::wstring(L"peta")
```

<a id="sym-1740359"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 516 · function

```
std::string boost::ratio_string::symbol()
```

Возвращает результат std::string с аргументами 1, 'E'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–516

```
516 Возвращает std::string(1, 'E')
```

<a id="sym-1740360"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 517 · function

```
std::string boost::ratio_string::prefix()
```

Возвращает результат std::string с аргументами "exa". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–517

```
517 Возвращает std::string("exa")
```

<a id="sym-1740361"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 523 · function

```
std::u16string boost::ratio_string::symbol()
```

Возвращает результат std::u16string с аргументами 1, u'E'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–523

```
523 Возвращает std::u16string(1, u'E')
```

<a id="sym-1740362"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 524 · function

```
std::u16string boost::ratio_string::prefix()
```

Возвращает результат std::u16string с аргументами u"exa". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–524

```
524 Возвращает std::u16string(u"exa")
```

<a id="sym-1740363"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 530 · function

```
std::u32string boost::ratio_string::symbol()
```

Возвращает результат std::u32string с аргументами 1, U'E'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–530

```
530 Возвращает std::u32string(1, U'E')
```

<a id="sym-1740364"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 531 · function

```
std::u32string boost::ratio_string::prefix()
```

Возвращает результат std::u32string с аргументами U"exa". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–531

```
531 Возвращает std::u32string(U"exa")
```

<a id="sym-1740365"></a>

## boost::ratio_string::symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 537 · function

```
std::wstring boost::ratio_string::symbol()
```

Возвращает результат std::wstring с аргументами 1, L'E'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–537

```
537 Возвращает std::wstring(1, L'E')
```

<a id="sym-1740366"></a>

## boost::ratio_string::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ratio/ratio_io.hpp, строка 538 · function

```
std::wstring boost::ratio_string::prefix()
```

Возвращает результат std::wstring с аргументами L"exa". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–538

```
538 Возвращает std::wstring(L"exa")
```

<a id="sym-1740367"></a>

## boost::gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 101 · function

```
IntType boost::gcd(IntType n,IntType m)
```

Возвращает результат integer::gcd с аргументами  n, m . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–105

```
104 Возвращает integer::gcd( n, m )
```

<a id="sym-1740368"></a>

## boost::lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 108 · function

```
IntType boost::lcm(IntType n,IntType m)
```

Возвращает результат integer::lcm с аргументами  n, m . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–112

```
111 Возвращает integer::lcm( n, m )
```

<a id="sym-1740369"></a>

## boost::rational_detail::is_compatible_integer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 123 · prototype

```
boost::rational_detail::is_compatible_integer::BOOST_STATIC_CONSTANT(bool,value=((std::numeric_limits<FromInt>::is_specialized && std::numeric_limits<FromInt>::is_integer && (std::numeric_limits<FromInt>::digits<=std::numeric_limits<ToInt>::digits)&& (std::numeric_limits<FromInt>::radix==std::numeric_limits<ToInt>::radix)&& ((std::numeric_limits<FromInt>::is_signed==false)||(std::numeric_limits<ToInt>::is_signed==true))&& is_convertible<FromInt,ToInt>::value)||is_same<FromInt,ToInt>::value)||(is_class<ToInt>::value && is_class<FromInt>::value && is_convertible<FromInt,ToInt>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1740370"></a>

## boost::rational_detail::is_compatible_integer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 135 · prototype

```
boost::rational_detail::is_compatible_integer::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1740371"></a>

## boost::rational_detail::is_backward_compatible_integer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 144 · prototype

```
boost::rational_detail::is_backward_compatible_integer::BOOST_STATIC_CONSTANT(bool,value=(std::numeric_limits<FromInt>::is_specialized && std::numeric_limits<FromInt>::is_integer &&!is_compatible_integer<FromInt,ToInt>::value && (std::numeric_limits<FromInt>::radix==std::numeric_limits<ToInt>::radix)&& is_convertible<FromInt,ToInt>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1740372"></a>

## boost::rational_detail::is_backward_compatible_integer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 153 · prototype

```
boost::rational_detail::is_backward_compatible_integer::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1740373"></a>

## boost::bad_rational::bad_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 160 · function

```
boost::bad_rational::bad_rational()
```

AST · строки 160–160

```
160 Инициализирует — : std::domain_error("bad rational: zero denominator")
160 Пустое тело функции.
```

<a id="sym-1740374"></a>

## boost::bad_rational::bad_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 161 · function

```
boost::bad_rational::bad_rational(char const * what)
```

AST · строки 161–161

```
161 Инициализирует — : std::domain_error( what )
161 Пустое тело функции.
```

<a id="sym-1740375"></a>

## boost::rational::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 168 · prototype

```
boost::rational::BOOST_STATIC_ASSERT(::std::numeric_limits<IntType>::is_specialized)
```

[Одноимённые определения макроса](macros.md#macro-143)

Комментарий исходника

```
Class-wide pre-conditions
```

<a id="sym-1740376"></a>

## boost::rational::rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 181 · function

```
BOOST_CONSTEXPR boost::rational::rational()
```

AST · строки 181–181

```
181 Инициализирует — : num(0), den(1)
181 Пустое тело функции.
```

<a id="sym-1740377"></a>

## boost::rational::rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 184 · function

```
BOOST_CONSTEXPR boost::rational::rational(const T & n,typename enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value>::type const * =0)
```

Границы Ctags · строки 184–186

```
186 Пустое тело функции.
```

<a id="sym-1740378"></a>

## boost::rational::rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 189 · function

```
BOOST_CXX14_CONSTEXPR boost::rational::rational(const T & n,const U & d,typename enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value && rational_detail::is_compatible_integer<U,IntType>::value>::type const * =0)
```

Передаёт управление normalize без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 189–193

```
192 Вызывает normalize()
```

<a id="sym-1740379"></a>

## boost::rational::rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 197 · function

```
BOOST_CONSTEXPR boost::rational::rational(rational<NewType> const & r,typename enable_if_c<rational_detail::is_compatible_integer<NewType,IntType>::value>::type const * =0)
```

AST · строки 197–200

```
198 Инициализирует — : num(r.numerator()), den(is_normalized(int_type(r.numerator()), int_type(r.denominator())) ? r.denominator() : (BOOST_THROW_EXCEPTION(bad_rational("bad rational: denormalized conversion")), 0))
200 Пустое тело функции.
```

<a id="sym-1740380"></a>

## boost::rational::rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 204 · function

```
BOOST_CONSTEXPR boost::rational::rational(rational<NewType> const & r,typename disable_if_c<rational_detail::is_compatible_integer<NewType,IntType>::value>::type const * =0)
```

AST · строки 204–207

```
205 Инициализирует — : num(r.numerator()), den(is_normalized(int_type(r.numerator()), int_type(r.denominator())) && is_safe_narrowing_conversion(r.denominator()) && is_safe_narrowing_conversion(r.numerator()) ? r.denominator() : (BOOST_THROW_EXCEPTION(bad_rational("bad rational: denormalized conversion")), 0))
207 Пустое тело функции.
```

<a id="sym-1740381"></a>

## boost::rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 214 · function

```
BOOST_CXX14_CONSTEXPR typename enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value,rational &>::type boost::rational::operator =(const T & n)
```

AST · строки 214–214

```
214 Возвращает assign(static_cast<IntType>(n), static_cast<IntType>(1))
```

<a id="sym-1740382"></a>

## boost::rational::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 220 · function

```
boost::rational::assign(const T & n,const U & d)
```

AST · строки 220–223

```
222 Возвращает *this = rational<IntType>(static_cast<IntType>(n), static_cast<IntType>(d))
```

<a id="sym-1740383"></a>

## boost::rational::rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 233 · function

```
BOOST_CXX14_CONSTEXPR boost::rational::rational(const T & n,typename enable_if_c<rational_detail::is_backward_compatible_integer<T,IntType>::value>::type const * =0)
```

AST · строки 233–238

```
237 Вызывает assign(n, static_cast<T>(1))
```

<a id="sym-1740384"></a>

## boost::rational::rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 240 · function

```
BOOST_CXX14_CONSTEXPR boost::rational::rational(const T & n,const U & d,typename enable_if_c<(!rational_detail::is_compatible_integer<T,IntType>::value||!rational_detail::is_compatible_integer<U,IntType>::value)&& std::numeric_limits<T>::is_specialized && std::numeric_limits<T>::is_integer && (std::numeric_limits<T>::radix==std::numeric_limits<IntType>::radix)&& is_convertible<T,IntType>::value && std::numeric_limits<U>::is_specialized && std::numeric_limits<U>::is_integer && (std::numeric_limits<U>::radix==std::numeric_limits<IntType>::radix)&& is_convertible<U,IntType>::value>::type const * =0)
```

Передаёт управление assign с аргументами n, d. Сам вызов записан как отдельная инструкция.

AST · строки 240–252

```
251 Вызывает assign(n, d)
```

<a id="sym-1740385"></a>

## boost::rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 260 · function

```
boost::rational::operator =(const T & n)
```

AST · строки 260–260

```
260 Возвращает assign(n, static_cast<T>(1))
```

<a id="sym-1740386"></a>

## boost::rational::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 273 · function

```
boost::rational::assign(const T & n,const U & d)
```

AST · строки 273–278

```
275 Если (!is_safe_narrowing_conversion(n) || !is_safe_narrowing_conversion(d))
276   Вызывает BOOST_THROW_EXCEPTION(bad_rational())
277 Возвращает *this = rational<IntType>(static_cast<IntType>(n), static_cast<IntType>(d))
```

<a id="sym-1740387"></a>

## boost::rational::numerator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 282 · function

```
BOOST_CONSTEXPR const IntType & boost::rational::numerator() const
```

Границы Ctags · строки 282–282

```
282 Возвращает num
```

<a id="sym-1740388"></a>

## boost::rational::denominator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 284 · function

```
BOOST_CONSTEXPR const IntType & boost::rational::denominator() const
```

Границы Ctags · строки 284–284

```
284 Возвращает den
```

<a id="sym-1740389"></a>

## boost::rational::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 287 · prototype

```
BOOST_CXX14_CONSTEXPR rational & boost::rational::operator +=(const rational & r)
```

Комментарий исходника

```
Arithmetic assignment operators
```

<a id="sym-1740390"></a>

## boost::rational::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 288 · prototype

```
BOOST_CXX14_CONSTEXPR rational & boost::rational::operator -=(const rational & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740391"></a>

## boost::rational::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 289 · prototype

```
BOOST_CXX14_CONSTEXPR rational & boost::rational::operator *=(const rational & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740392"></a>

## boost::rational::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 290 · prototype

```
BOOST_CXX14_CONSTEXPR rational & boost::rational::operator /=(const rational & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740393"></a>

## boost::rational::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 293 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value,rational &>::type boost::rational::operator +=(const T & i)
```

Границы Ctags · строки 293–297

```
295 Обновляет num операцией += с i * den
296 Возвращает *this
```

<a id="sym-1740394"></a>

## boost::rational::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 299 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value,rational &>::type boost::rational::operator -=(const T & i)
```

Границы Ctags · строки 299–303

```
301 Обновляет num операцией -= с i * den
302 Возвращает *this
```

<a id="sym-1740395"></a>

## boost::rational::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 305 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value,rational &>::type boost::rational::operator *=(const T & i)
```

Границы Ctags · строки 305–312

```
308 Объявляет — IntType gcd = integer::gcd(static_cast<IntType>(i), den);
309 Обновляет num операцией *= с i / gcd
310 Обновляет den операцией /= с gcd
311 Возвращает *this
```

<a id="sym-1740396"></a>

## boost::rational::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 314 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value,rational &>::type boost::rational::operator /=(const T & i)
```

Границы Ctags · строки 314–333

```
317 Объявляет — IntType const zero(0);
319 Если (i == zero)
319   Вызывает BOOST_THROW_EXCEPTION(bad_rational())
320 Если (num == zero)
320   Возвращает *this
323 Объявляет — IntType const gcd = integer::gcd(num, static_cast<IntType>(i));
324 Обновляет num операцией /= с gcd
325 Обновляет den операцией *= с i / gcd
327 Если (den < zero)
328   Записывает в num значение -num
329   Записывает в den значение -den
332 Возвращает *this
```

<a id="sym-1740397"></a>

## boost::rational::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 336 · function

```
BOOST_CXX14_CONSTEXPR const rational & boost::rational::operator ++()
```

Границы Ctags · строки 336–336

```
336 Обновляет num операцией += с den
336 Возвращает *this
```

<a id="sym-1740398"></a>

## boost::rational::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 337 · function

```
BOOST_CXX14_CONSTEXPR const rational & boost::rational::operator --()
```

Границы Ctags · строки 337–337

```
337 Обновляет num операцией -= с den
337 Возвращает *this
```

<a id="sym-1740399"></a>

## boost::rational::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 339 · function

```
BOOST_CXX14_CONSTEXPR rational boost::rational::operator ++(int)
```

AST · строки 339–344

```
341 Объявляет — rational t(*this);
342 Операция — ++(*this)
343 Возвращает t
```

<a id="sym-1740400"></a>

## boost::rational::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 345 · function

```
BOOST_CXX14_CONSTEXPR rational boost::rational::operator --(int)
```

AST · строки 345–350

```
347 Объявляет — rational t(*this);
348 Операция — --(*this)
349 Возвращает t
```

<a id="sym-1740401"></a>

## boost::rational::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 354 · function

```
BOOST_CONSTEXPR bool boost::rational::operator !() const
```

Возвращает результат применения оператора ! к num.

AST · строки 354–354

```
354 Возвращает !num
```

<a id="sym-1740402"></a>

## boost::rational::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 366 · function

```
BOOST_CONSTEXPR boost::rational::operator bool_type() const
```

Границы Ctags с фрагментами · строки 366–366

```
366 Возвращает operator !() ? 0 : &helper::parts
```

<a id="sym-1740403"></a>

## boost::rational::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 373 · prototype

```
BOOST_CXX14_CONSTEXPR bool boost::rational::operator <(const rational & r) const
```

Комментарий исходника

```
Comparison operators
```

<a id="sym-1740404"></a>

## boost::rational::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 374 · function

```
BOOST_CXX14_CONSTEXPR bool boost::rational::operator >(const rational & r) const
```

AST · строки 374–374

```
374 Возвращает r < *this
```

<a id="sym-1740405"></a>

## boost::rational::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 376 · prototype

```
BOOST_CONSTEXPR bool boost::rational::operator ==(const rational & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1740406"></a>

## boost::rational::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 379 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value,bool>::type boost::rational::operator <(const T & i) const
```

Границы Ctags · строки 379–394

```
382 Объявляет — int_type const zero(0);
385 Вызывает BOOST_ASSERT(this->den > zero)
386 Объявляет — int_type q = this->num / this->den, r = this->num % this->den;
387 Цикл с условием — while(r < zero)
387   Обновляет r операцией += с this->den
387   Операция — --q
393 Возвращает q < i
```

<a id="sym-1740407"></a>

## boost::rational::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 396 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value,bool>::type boost::rational::operator >(const T & i) const
```

Границы Ctags · строки 396–399

```
398 Возвращает operator==(i) ? false : !operator<(i)
```

<a id="sym-1740408"></a>

## boost::rational::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 401 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<T,IntType>::value,bool>::type boost::rational::operator ==(const T & i) const
```

Границы Ctags · строки 401–404

```
403 Возвращает ((den == IntType(1)) && (num == i))
```

<a id="sym-1740409"></a>

## boost::rational::inner_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 414 · function

```
BOOST_CONSTEXPR int_type boost::rational::inner_gcd(param_type a,param_type b,int_type const & zero=int_type (0))
```

AST · строки 414–416

```
416 Возвращает b == zero ? a : inner_gcd(b, a % b, zero)
```

<a id="sym-1740410"></a>

## boost::rational::inner_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 419 · function

```
BOOST_CONSTEXPR int_type boost::rational::inner_abs(param_type x,int_type const & zero=int_type (0))
```

AST · строки 419–420

```
420 Возвращает x < zero ? -x : +x
```

<a id="sym-1740411"></a>

## boost::rational::test_invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 426 · prototype

```
BOOST_CXX14_CONSTEXPR bool boost::rational::test_invariant() const
```

[Разбор связанной реализации](symbols-1741.md#sym-1740446)

Комментарий исходника

```
Representation note: Fractions are kept in normalized form at all
times. normalized form is defined as gcd(num,den) == 1 and den > 0.
In particular, note that the implementation of abs() below relies
on den always being positive.
```

<a id="sym-1740412"></a>

## boost::rational::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 427 · prototype

```
BOOST_CXX14_CONSTEXPR void boost::rational::normalize()
```

[Разбор связанной реализации](symbols-1741.md#sym-1740447)

<a id="sym-1740413"></a>

## boost::rational::is_normalized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 430 · function

```
BOOST_CONSTEXPR bool boost::rational::is_normalized(param_type n,param_type d,int_type const & zero=int_type (0),int_type const & one=int_type (1))
```

AST · строки 430–435

```
433 Возвращает d > zero && ( n != zero || d == one ) && inner_abs( inner_gcd(n, d, zero), zero ) == one
```

<a id="sym-1740414"></a>

## boost::rational::is_safe_narrowing_conversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 442 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<(std::numeric_limits<T>::digits> std::numeric_limits<IntType>::digits)&& (std::numeric_limits<T>::is_signed==false),bool>::type boost::rational::is_safe_narrowing_conversion(const T & val)
```

Границы Ctags · строки 442–445

```
444 Возвращает val < (T(1) << std::numeric_limits<IntType>::digits)
```

<a id="sym-1740415"></a>

## boost::rational::is_safe_narrowing_conversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 450 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<(std::numeric_limits<T>::digits> std::numeric_limits<IntType>::digits)&& (std::numeric_limits<T>::is_signed==true)&& (std::numeric_limits<IntType>::is_signed==true),bool>::type boost::rational::is_safe_narrowing_conversion(const T & val)
```

Границы Ctags · строки 450–457

```
456 Возвращает (val < (T(1) << std::numeric_limits<IntType>::digits)) && (val >= -(T(1) << std::numeric_limits<IntType>::digits))
```

<a id="sym-1740416"></a>

## boost::rational::is_safe_narrowing_conversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 462 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<(std::numeric_limits<T>::digits> std::numeric_limits<IntType>::digits)&& (std::numeric_limits<T>::is_signed==true)&& (std::numeric_limits<IntType>::is_signed==false),bool>::type boost::rational::is_safe_narrowing_conversion(const T & val)
```

Границы Ctags · строки 462–465

```
464 Возвращает (val < (T(1) << std::numeric_limits<IntType>::digits)) && (val >= 0)
```

<a id="sym-1740417"></a>

## boost::rational::is_safe_narrowing_conversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 470 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<(std::numeric_limits<T>::digits<=std::numeric_limits<IntType>::digits)&& (std::numeric_limits<T>::is_signed==true)&& (std::numeric_limits<IntType>::is_signed==false),bool>::type boost::rational::is_safe_narrowing_conversion(const T & val)
```

Результат определяет оператор >= для левого операнда val и правого операнда 0.

Границы Ctags · строки 470–473

```
472 Возвращает val >= 0
```

<a id="sym-1740418"></a>

## boost::rational::is_safe_narrowing_conversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 478 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<(std::numeric_limits<T>::digits<=std::numeric_limits<IntType>::digits)&& (std::numeric_limits<T>::is_signed==false)&& (std::numeric_limits<IntType>::is_signed==true),bool>::type boost::rational::is_safe_narrowing_conversion(const T &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 478–481

```
480 Возвращает true
```

<a id="sym-1740419"></a>

## boost::rational::is_safe_narrowing_conversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 486 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<(std::numeric_limits<T>::digits<=std::numeric_limits<IntType>::digits)&& (std::numeric_limits<T>::is_signed==false)&& (std::numeric_limits<IntType>::is_signed==false),bool>::type boost::rational::is_safe_narrowing_conversion(const T &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 486–489

```
488 Возвращает true
```

<a id="sym-1740420"></a>

## boost::rational::is_safe_narrowing_conversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 494 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<(std::numeric_limits<T>::digits<=std::numeric_limits<IntType>::digits)&& (std::numeric_limits<T>::is_signed==true)&& (std::numeric_limits<IntType>::is_signed==true),bool>::type boost::rational::is_safe_narrowing_conversion(const T &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 494–497

```
496 Возвращает true
```

<a id="sym-1740421"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 503 · function

```
BOOST_CONSTEXPR rational<IntType> boost::operator +(const rational<IntType> & r)
```

AST · строки 503–506

```
505 Возвращает r
```

<a id="sym-1740422"></a>

## boost::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 510 · function

```
BOOST_CXX14_CONSTEXPR rational<IntType> boost::operator -(const rational<IntType> & r)
```

AST · строки 510–513

```
512 Возвращает rational<IntType>(static_cast<IntType>(-r.numerator()), r.denominator())
```

<a id="sym-1740423"></a>

## boost::rational::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 517 · function

```
BOOST_CXX14_CONSTEXPR rational<IntType> & boost::rational::operator +=(const rational<IntType> & r)
```

Границы Ctags · строки 517–549

```
538 Объявляет — IntType r_num = r.num;
539 Объявляет — IntType r_den = r.den;
541 Объявляет — IntType g = integer::gcd(den, r_den);
542 Обновляет den операцией /= с g
543 Записывает в num значение num * (r_den / g) + r_num * den
544 Записывает в g значение integer::gcd(num, g)
545 Обновляет num операцией /= с g
546 Обновляет den операцией *= с r_den/g
548 Возвращает *this
```

<a id="sym-1740424"></a>

## boost::rational::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 552 · function

```
BOOST_CXX14_CONSTEXPR rational<IntType> & boost::rational::operator -=(const rational<IntType> & r)
```

Границы Ctags · строки 552–568

```
555 Объявляет — IntType r_num = r.num;
556 Объявляет — IntType r_den = r.den;
560 Объявляет — IntType g = integer::gcd(den, r_den);
561 Обновляет den операцией /= с g
562 Записывает в num значение num * (r_den / g) - r_num * den
563 Записывает в g значение integer::gcd(num, g)
564 Обновляет num операцией /= с g
565 Обновляет den операцией *= с r_den/g
567 Возвращает *this
```

<a id="sym-1740425"></a>

## boost::rational::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 571 · function

```
BOOST_CXX14_CONSTEXPR rational<IntType> & boost::rational::operator *=(const rational<IntType> & r)
```

Границы Ctags · строки 571–583

```
574 Объявляет — IntType r_num = r.num;
575 Объявляет — IntType r_den = r.den;
578 Объявляет — IntType gcd1 = integer::gcd(num, r_den);
579 Объявляет — IntType gcd2 = integer::gcd(r_num, den);
580 Записывает в num значение (num/gcd1) * (r_num/gcd2)
581 Записывает в den значение (den/gcd2) * (r_den/gcd1)
582 Возвращает *this
```

<a id="sym-1740426"></a>

## boost::rational::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 586 · function

```
BOOST_CXX14_CONSTEXPR rational<IntType> & boost::rational::operator /=(const rational<IntType> & r)
```

Границы Ctags · строки 586–612

```
589 Объявляет — IntType r_num = r.num;
590 Объявляет — IntType r_den = r.den;
593 Объявляет — IntType zero(0);
596 Если (r_num == zero)
597   Вызывает BOOST_THROW_EXCEPTION(bad_rational())
598 Если (num == zero)
599   Возвращает *this
602 Объявляет — IntType gcd1 = integer::gcd(num, r_num);
603 Объявляет — IntType gcd2 = integer::gcd(r_den, den);
604 Записывает в num значение (num/gcd1) * (r_den/gcd2)
605 Записывает в den значение (den/gcd2) * (r_num/gcd1)
607 Если (den < zero)
608   Записывает в num значение -num
609   Записывает в den значение -den
611 Возвращает *this
```

<a id="sym-1740427"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 634 · function

```
boost::operator +(const rational<IntType> & a,const Arg & b)
```

AST · строки 634–638

```
636 Объявляет — rational<IntType> t(a);
637 Возвращает t += b
```

<a id="sym-1740428"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 643 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,rational<IntType>>::type boost::operator +(const Arg & b,const rational<IntType> & a)
```

AST · строки 643–647

```
645 Объявляет — rational<IntType> t(a);
646 Возвращает t += b
```

<a id="sym-1740429"></a>

## boost::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 653 · function

```
boost::operator -(const rational<IntType> & a,const Arg & b)
```

AST · строки 653–657

```
655 Объявляет — rational<IntType> t(a);
656 Возвращает t -= b
```

<a id="sym-1740430"></a>

## boost::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 662 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,rational<IntType>>::type boost::operator -(const Arg & b,const rational<IntType> & a)
```

AST · строки 662–666

```
664 Объявляет — rational<IntType> t(a);
665 Возвращает -(t -= b)
```

<a id="sym-1740431"></a>

## boost::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 672 · function

```
boost::operator *(const rational<IntType> & a,const Arg & b)
```

AST · строки 672–676

```
674 Объявляет — rational<IntType> t(a);
675 Возвращает t *= b
```

<a id="sym-1740432"></a>

## boost::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 681 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,rational<IntType>>::type boost::operator *(const Arg & b,const rational<IntType> & a)
```

AST · строки 681–685

```
683 Объявляет — rational<IntType> t(a);
684 Возвращает t *= b
```

<a id="sym-1740433"></a>

## boost::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 691 · function

```
boost::operator /(const rational<IntType> & a,const Arg & b)
```

AST · строки 691–695

```
693 Объявляет — rational<IntType> t(a);
694 Возвращает t /= b
```

<a id="sym-1740434"></a>

## boost::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 700 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,rational<IntType>>::type boost::operator /(const Arg & b,const rational<IntType> & a)
```

AST · строки 700–704

```
702 Объявляет — rational<IntType> t(b);
703 Возвращает t /= a
```

<a id="sym-1740435"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 710 · function

```
boost::operator <=(const rational<IntType> & a,const Arg & b)
```

AST с фрагментами · строки 710–713

```
712 Возвращает !a.operator>(b)
```

<a id="sym-1740436"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 718 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,bool>::type boost::operator <=(const Arg & b,const rational<IntType> & a)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 718–721

```
720 Возвращает a >= b
```

<a id="sym-1740437"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 727 · function

```
boost::operator >=(const rational<IntType> & a,const Arg & b)
```

AST с фрагментами · строки 727–730

```
729 Возвращает !a.operator<(b)
```

<a id="sym-1740438"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 735 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,bool>::type boost::operator >=(const Arg & b,const rational<IntType> & a)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 735–738

```
737 Возвращает a <= b
```

<a id="sym-1740439"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 744 · function

```
boost::operator !=(const rational<IntType> & a,const Arg & b)
```

AST с фрагментами · строки 744–747

```
746 Возвращает !a.operator==(b)
```

<a id="sym-1740440"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 752 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,bool>::type boost::operator !=(const Arg & b,const rational<IntType> & a)
```

AST · строки 752–755

```
754 Возвращает !(b == a)
```

<a id="sym-1740441"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 761 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,bool>::type boost::operator <(const Arg & b,const rational<IntType> & a)
```

AST с фрагментами · строки 761–764

```
763 Возвращает a.operator>(b)
```

<a id="sym-1740442"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 769 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,bool>::type boost::operator >(const Arg & b,const rational<IntType> & a)
```

AST с фрагментами · строки 769–772

```
771 Возвращает a.operator<(b)
```

<a id="sym-1740443"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 777 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<rational_detail::is_compatible_integer<Arg,IntType>::value,bool>::type boost::operator ==(const Arg & b,const rational<IntType> & a)
```

AST с фрагментами · строки 777–780

```
779 Возвращает a.operator==(b)
```

<a id="sym-1740444"></a>

## boost::rational::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 785 · function

```
BOOST_CXX14_CONSTEXPR bool boost::rational::operator <(const rational<IntType> & r) const
```

AST · строки 785–866

```
788 Объявляет — int_type const zero( 0 );
794 Вызывает BOOST_ASSERT( this->den > zero )
795 Вызывает BOOST_ASSERT( r.den > zero )
799 Объявляет — struct { int_type n, d, q, r; } ts = { this->num, this->den, static_cast<int_type>(this->num / this->den), static_cast<int_type>(this->num % this->den) }, rs = { r.num, r.den, static_cast<int_type>(r.num / r.den), static_cast<int_type>(r.num % r.den) };
804 Объявляет — unsigned reverse = 0u;
811 Цикл с условием — while ( ts.r < zero )
811   Обновляет ts.r операцией += с ts.d
811   Операция — --ts.q
812 Цикл с условием — while ( rs.r < zero )
812   Обновляет rs.r операцией += с rs.d
812   Операция — --rs.q
815 Цикл — for ( ;; )
820   Если ( ts.q != rs.q )
825     Возвращает reverse ? ts.q > rs.q : ts.q < rs.q
829   Обновляет reverse операцией ^= с 1u
831   Если ( (ts.r == zero) || (rs.r == zero) )
834     Выходит из ближайшего цикла или switch — break;
837   Записывает в ts.n значение ts.d
837   Записывает в ts.d значение ts.r
838   Записывает в ts.q значение ts.n / ts.d
838   Записывает в ts.r значение ts.n % ts.d
839   Записывает в rs.n значение rs.d
839   Записывает в rs.d значение rs.r
840   Записывает в rs.q значение rs.n / rs.d
840   Записывает в rs.r значение rs.n % rs.d
844 Если ( ts.r == rs.r )
849   Возвращает false
851 Иначе
853   Ветка препроцессора — #ifdef BOOST_MSVC
854     Операция — #pragma warning(push)
855     Операция — #pragma warning(disable:4800)
861   Возвращает ( ts.r != zero ) != static_cast<bool>( reverse )
862   Ветка препроцессора — #ifdef BOOST_MSVC
863     Операция — #pragma warning(pop)
```

<a id="sym-1740445"></a>

## boost::rational::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 870 · function

```
BOOST_CONSTEXPR bool boost::rational::operator ==(const rational<IntType> & r) const
```

AST · строки 870–873

```
872 Возвращает ((num == r.num) && (den == r.den))
```

<a id="sym-1740446"></a>

## boost::rational::test_invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 878 · function

```
BOOST_CXX14_CONSTEXPR bool boost::rational::test_invariant() const
```

AST · строки 878–882

```
880 Возвращает ( this->den > int_type(0) ) && ( integer::gcd(this->num, this->den) == int_type(1) )
```

<a id="sym-1740447"></a>

## boost::rational::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 886 · function

```
BOOST_CXX14_CONSTEXPR void boost::rational::normalize()
```

AST · строки 886–916

```
889 Объявляет — IntType zero(0);
891 Если (den == zero)
892   Вызывает BOOST_THROW_EXCEPTION(bad_rational())
895 Если (num == zero)
896   Записывает в den значение IntType(1)
897   Завершает вызов без значения
900 Объявляет — IntType g = integer::gcd(num, den);
902 Обновляет num операцией /= с g
903 Обновляет den операцией /= с g
905 Если (den < -(std::numeric_limits<IntType>::max)())
906   Вызывает BOOST_THROW_EXCEPTION(bad_rational("bad rational: non-zero singular denominator"))
910 Если (den < zero)
911   Записывает в num значение -num
912   Записывает в den значение -den
915 Вызывает BOOST_ASSERT( this->test_invariant() )
```

<a id="sym-1740448"></a>

## boost::detail::resetter::resetter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 924 · function

```
boost::detail::resetter::resetter(std::istream & is)
```

AST · строки 924–924

```
924 Инициализирует — : is_(is), f_(is.flags())
924 Пустое тело функции.
```

<a id="sym-1740449"></a>

## boost::detail::resetter::~resetter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 925 · function

```
boost::detail::resetter::~resetter()
```

Передаёт управление is_.flags с аргументами f_. Сам вызов записан как отдельная инструкция.

AST · строки 925–925

```
925 Вызывает is_.flags(f_)
```

<a id="sym-1740450"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 934 · function

```
std::istream & boost::operator >>(std::istream & is,rational<IntType> & r)
```

Границы Ctags · строки 934–965

```
936 Объявляет — using std::ios;
938 Объявляет — IntType n = IntType(0), d = IntType(1);
939 Объявляет — char c = 0;
940 Объявляет — detail::resetter sentry(is);
942 Если ( is >> n )
944   Если ( is.get(c) )
946     Если ( c == '/' )
948       Если ( is >> std::noskipws >> d )
949         Защищённый блок — try
950           Вызывает r.assign( n, d )
951           Обработчик исключения — catch ( bad_rational & )
952             Защищённый блок — try
952               Вызывает is.setstate(ios::failbit)
953               Обработчик исключения — catch ( ... )
954             Если ( is.exceptions() & ios::failbit )
955               Выбрасывает исключение — throw;
959     Иначе
960       Вызывает is.setstate( ios::failbit )
964 Возвращает is
```

<a id="sym-1740451"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 969 · function

```
std::ostream & boost::operator <<(std::ostream & os,const rational<IntType> & r)
```

Границы Ctags · строки 969–991

```
972 Объявляет — std::ostringstream ss;
974 Вызывает ss.copyfmt( os )
975 Вызывает ss.tie( NULL )
976 Вызывает ss.exceptions( std::ios::goodbit )
977 Вызывает ss.width( 0 )
978 Операция — ss << std::noshowpos << std::noshowbase << '/' << r.denominator()
981 Объявляет — std::string const tail = ss.str();
982 Объявляет — std::streamsize const w = os.width() - static_cast<std::streamsize>( tail.size() );
985 Вызывает ss.clear()
986 Вызывает ss.str( "" )
987 Вызывает ss.flags( os.flags() )
988 Операция — ss << std::setw( w < 0 || (os.flags() & std::ios::adjustfield) != std::ios::internal ? 0 : w ) << r.numerator()
990 Возвращает os << ss.str() + tail
```

<a id="sym-1740452"></a>

## boost::rational_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 997 · function

```
BOOST_CONSTEXPR T boost::rational_cast(const rational<IntType> & src)
```

AST · строки 997–1000

```
999 Возвращает static_cast<T>(src.numerator())/static_cast<T>(src.denominator())
```

<a id="sym-1740453"></a>

## boost::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 1007 · function

```
BOOST_CXX14_CONSTEXPR rational<IntType> boost::abs(const rational<IntType> & r)
```

AST · строки 1007–1010

```
1009 Возвращает r.numerator() >= IntType(0)? r: -r
```

<a id="sym-1740454"></a>

## boost::integer::gcd_evaluator::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 1019 · function

```
result_type boost::integer::gcd_evaluator::operator () (first_argument_type const & a,second_argument_type const & b) const
```

AST · строки 1019–1025

```
1023 Возвращает result_type(integer::gcd(a.numerator(), b.numerator()), integer::lcm(a.denominator(), b.denominator()))
```

<a id="sym-1740455"></a>

## boost::integer::lcm_evaluator::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/rational.hpp, строка 1033 · function

```
result_type boost::integer::lcm_evaluator::operator () (first_argument_type const & a,second_argument_type const & b) const
```

AST · строки 1033–1039

```
1037 Возвращает result_type(integer::lcm(a.numerator(), b.numerator()), integer::gcd(a.denominator(), b.denominator()))
```

<a id="sym-1740456"></a>

## boost::redis::adapter::boost_redis_adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/adapt.hpp, строка 38 · function

```
auto boost::redis::adapter::boost_redis_adapt(T & t)
```

AST · строки 38–41

```
40 Возвращает detail::response_traits<T>::adapt(t)
```

<a id="sym-1740457"></a>

## boost::redis::adapter::adapt2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/adapt.hpp, строка 75 · function

```
auto boost::redis::adapter::adapt2(T & t=redis::ignore)
```

AST · строки 75–76

```
76 Возвращает detail::result_traits<T>::adapt(t)
```

<a id="sym-1740458"></a>

## boost::redis::any_adapter::create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/any_adapter.hpp, строка 52 · function

```
impl_t boost::redis::any_adapter::create_impl(T & resp)
```

AST · строки 52–58

```
54 Объявляет — using namespace boost::redis::adapter;
55 Объявляет — auto adapter = boost_redis_adapt(resp);
56 Объявляет — std::size_t size = adapter.get_supported_response_size();
57 Возвращает { std::move(adapter), size }
```

<a id="sym-1740459"></a>

## boost::redis::any_adapter::any_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/any_adapter.hpp, строка 75 · function

```
boost::redis::any_adapter::any_adapter(T & resp)
```

AST · строки 75–75

```
75 Инициализирует — : impl_(create_impl(resp))
75 Пустое тело функции.
```

<a id="sym-1740460"></a>

## boost::redis::adapter::detail::converter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 53 · function

```
void boost::redis::adapter::detail::converter::apply(T & i,resp3::basic_node<String> const & node,system::error_code & ec)
```

AST · строки 53–62

```
58 Объявляет — auto const res = std::from_chars(node.value.data(), node.value.data() + node.value.size(), i);
60 Если (res.ec != std::errc())
61   Записывает в ec значение redis::error::not_a_number
```

<a id="sym-1740461"></a>

## boost::redis::adapter::detail::converter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 69 · function

```
void boost::redis::adapter::detail::converter::apply(bool & t,resp3::basic_node<String> const & node,system::error_code & ec)
```

AST · строки 69–75

```
74 Записывает в t значение *node.value.data() == 't'
```

<a id="sym-1740462"></a>

## boost::redis::adapter::detail::converter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 82 · function

```
void boost::redis::adapter::detail::converter::apply(double & d,resp3::basic_node<String> const & node,system::error_code & ec)
```

AST · строки 82–101

```
87 Ветка препроцессора — #ifdef _LIBCPP_VERSION
91   Объявляет — std::string const tmp{node.value.data(), node.value.data() + node.value.size()};
92   Объявляет — char* end{};
93   Записывает в d значение std::strtod(tmp.data(), &end)
94   Если (d == HUGE_VAL || d == 0)
95     Записывает в ec значение redis::error::not_a_double
96   Ветка препроцессора — #else
97     Объявляет — auto const res = std::from_chars(node.value.data(), node.value.data() + node.value.size(), d);
98     Если (res.ec != std::errc())
99       Записывает в ec значение redis::error::not_a_double
```

<a id="sym-1740463"></a>

## boost::redis::adapter::detail::converter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 108 · function

```
void boost::redis::adapter::detail::converter::apply(std::basic_string<CharT,Traits,Allocator> & s,resp3::basic_node<String> const & node,system::error_code &)
```

AST · строки 108–114

```
113 Вызывает s.append(node.value.data(), node.value.size())
```

<a id="sym-1740464"></a>

## boost::redis::adapter::detail::from_bulk_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 121 · function

```
void boost::redis::adapter::detail::from_bulk_impl::apply(T & t,resp3::basic_node<String> const & node,system::error_code & ec)
```

AST · строки 121–127

```
126 Вызывает converter<T>::apply(t, node, ec)
```

<a id="sym-1740465"></a>

## boost::redis::adapter::detail::from_bulk_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 134 · function

```
void boost::redis::adapter::detail::from_bulk_impl::apply(std::optional<T> & op,resp3::basic_node<String> const & node,system::error_code & ec)
```

AST · строки 134–143

```
139 Если (node.data_type != resp3::type::null)
140   Вызывает op.emplace(T{})
141   Вызывает converter<T>::apply(op.value(), node, ec)
```

<a id="sym-1740466"></a>

## boost::redis::adapter::detail::boost_redis_from_bulk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 148 · function

```
void boost::redis::adapter::detail::boost_redis_from_bulk(T & t,resp3::basic_node<String> const & node,system::error_code & ec)
```

AST · строки 148–154

```
153 Вызывает from_bulk_impl<T>::apply(t, node, ec)
```

<a id="sym-1740467"></a>

## boost::redis::adapter::detail::general_aggregate::general_aggregate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 164 · function

```
boost::redis::adapter::detail::general_aggregate::general_aggregate(Result * c=nullptr)
```

AST · строки 164–164

```
164 Инициализирует — : result_(c)
164 Пустое тело функции.
```

<a id="sym-1740468"></a>

## boost::redis::adapter::detail::general_aggregate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 166 · function

```
void boost::redis::adapter::detail::general_aggregate::operator ()(resp3::basic_node<String> const & nd,system::error_code &)
```

AST · строки 166–177

```
168 Вызывает BOOST_ASSERT_MSG(!!result_, "Unexpected null pointer")
169 Выбор ветви — switch (nd.data_type)
170   Ветка resp3::type::blob_error
171   Ветка resp3::type::simple_error
172     Записывает в *result_ значение error{nd.data_type, std::string{std::cbegin(nd.value), std::cend(nd.value)}}
173     Выходит из ближайшего цикла или switch — break;
174   Ветка default
175     Вызывает result_->value().push_back({nd.data_type, nd.aggregate_size, nd.depth, std::string{std::cbegin(nd.value), std::cend(nd.value)}})
```

<a id="sym-1740469"></a>

## boost::redis::adapter::detail::general_simple::general_simple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 186 · function

```
boost::redis::adapter::detail::general_simple::general_simple(Node * t=nullptr)
```

AST · строки 186–186

```
186 Инициализирует — : result_(t)
186 Пустое тело функции.
```

<a id="sym-1740470"></a>

## boost::redis::adapter::detail::general_simple::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 189 · function

```
void boost::redis::adapter::detail::general_simple::operator ()(resp3::basic_node<String> const & nd,system::error_code &)
```

AST · строки 189–203

```
191 Вызывает BOOST_ASSERT_MSG(!!result_, "Unexpected null pointer")
192 Выбор ветви — switch (nd.data_type)
193   Ветка resp3::type::blob_error
194   Ветка resp3::type::simple_error
195     Записывает в *result_ значение error{nd.data_type, std::string{std::cbegin(nd.value), std::cend(nd.value)}}
196     Выходит из ближайшего цикла или switch — break;
197   Ветка default
198     Записывает в result_->value().data_type значение nd.data_type
199     Записывает в result_->value().aggregate_size значение nd.aggregate_size
200     Записывает в result_->value().depth значение nd.depth
201     Вызывает result_->value().value.assign(nd.value.data(), nd.value.size())
```

<a id="sym-1740471"></a>

## boost::redis::adapter::detail::simple_impl::on_value_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 209 · function

```
void boost::redis::adapter::detail::simple_impl::on_value_available(Result &)
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1740472"></a>

## boost::redis::adapter::detail::simple_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 212 · function

```
void boost::redis::adapter::detail::simple_impl::operator ()(Result & result,resp3::basic_node<String> const & node,system::error_code & ec)
```

AST · строки 212–220

```
214 Если (is_aggregate(node.data_type))
215   Записывает в ec значение redis::error::expects_resp3_simple_type
216   Завершает вызов без значения
219 Вызывает boost_redis_from_bulk(result, node, ec)
```

<a id="sym-1740473"></a>

## boost::redis::adapter::detail::set_impl::on_value_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 229 · function

```
void boost::redis::adapter::detail::set_impl::on_value_available(Result & result)
```

AST · строки 229–230

```
230 Записывает в hint_ значение std::end(result)
```

<a id="sym-1740474"></a>

## boost::redis::adapter::detail::set_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 233 · function

```
void boost::redis::adapter::detail::set_impl::operator ()(Result & result,resp3::basic_node<String> const & nd,system::error_code & ec)
```

AST · строки 233–251

```
235 Если (is_aggregate(nd.data_type))
236   Если (nd.data_type != resp3::type::set)
237     Записывает в ec значение redis::error::expects_resp3_set
238   Завершает вызов без значения
241 Вызывает BOOST_ASSERT(nd.aggregate_size == 1)
243 Если (nd.depth < 1)
244   Записывает в ec значение redis::error::expects_resp3_set
245   Завершает вызов без значения
248 Объявляет — typename Result::key_type obj;
249 Вызывает boost_redis_from_bulk(obj, nd, ec)
250 Записывает в hint_ значение result.insert(hint_, std::move(obj))
```

<a id="sym-1740475"></a>

## boost::redis::adapter::detail::map_impl::on_value_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 261 · function

```
void boost::redis::adapter::detail::map_impl::on_value_available(Result & result)
```

AST · строки 261–262

```
262 Записывает в current_ значение std::end(result)
```

<a id="sym-1740476"></a>

## boost::redis::adapter::detail::map_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 265 · function

```
void boost::redis::adapter::detail::map_impl::operator ()(Result & result,resp3::basic_node<String> const & nd,system::error_code & ec)
```

AST · строки 265–291

```
267 Если (is_aggregate(nd.data_type))
268   Если (element_multiplicity(nd.data_type) != 2)
269     Записывает в ec значение redis::error::expects_resp3_map
270   Завершает вызов без значения
273 Вызывает BOOST_ASSERT(nd.aggregate_size == 1)
275 Если (nd.depth < 1)
276   Записывает в ec значение redis::error::expects_resp3_map
277   Завершает вызов без значения
280 Если (on_key_)
281   Объявляет — typename Result::key_type obj;
282   Вызывает boost_redis_from_bulk(obj, nd, ec)
283   Записывает в current_ значение result.insert(current_, {std::move(obj), {}})
284 Иначе
285   Объявляет — typename Result::mapped_type obj;
286   Вызывает boost_redis_from_bulk(obj, nd, ec)
287   Записывает в current_->second значение std::move(obj)
290 Записывает в on_key_ значение !on_key_
```

<a id="sym-1740477"></a>

## boost::redis::adapter::detail::vector_impl::on_value_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 297 · function

```
void boost::redis::adapter::detail::vector_impl::on_value_available(Result &)
```

AST · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-1740478"></a>

## boost::redis::adapter::detail::vector_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 300 · function

```
void boost::redis::adapter::detail::vector_impl::operator ()(Result & result,resp3::basic_node<String> const & nd,system::error_code & ec)
```

AST · строки 300–309

```
302 Если (is_aggregate(nd.data_type))
303   Объявляет — auto const m = element_multiplicity(nd.data_type);
304   Вызывает result.reserve(result.size() + m * nd.aggregate_size)
305 Иначе
306   Вызывает result.push_back({})
307   Вызывает boost_redis_from_bulk(result.back(), nd, ec)
```

<a id="sym-1740479"></a>

## boost::redis::adapter::detail::array_impl::on_value_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 318 · function

```
void boost::redis::adapter::detail::array_impl::on_value_available(Result &)
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1740480"></a>

## boost::redis::adapter::detail::array_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 321 · function

```
void boost::redis::adapter::detail::array_impl::operator ()(Result & result,resp3::basic_node<String> const & nd,system::error_code & ec)
```

AST · строки 321–344

```
323 Если (is_aggregate(nd.data_type))
324   Если (i_ != -1)
325     Записывает в ec значение redis::error::nested_aggregate_not_supported
326     Завершает вызов без значения
329   Если (result.size() != nd.aggregate_size * element_multiplicity(nd.data_type))
330     Записывает в ec значение redis::error::incompatible_size
331     Завершает вызов без значения
333 Иначе
334   Если (i_ == -1)
335     Записывает в ec значение redis::error::expects_resp3_aggregate
336     Завершает вызов без значения
339   Вызывает BOOST_ASSERT(nd.aggregate_size == 1)
340   Вызывает boost_redis_from_bulk(result.at(i_), nd, ec)
343 Операция — ++i_
```

<a id="sym-1740481"></a>

## boost::redis::adapter::detail::list_impl::on_value_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 350 · function

```
void boost::redis::adapter::detail::list_impl::on_value_available(Result &)
```

AST · строки 350–350

```
350 Пустое тело функции.
```

<a id="sym-1740482"></a>

## boost::redis::adapter::detail::list_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 353 · function

```
void boost::redis::adapter::detail::list_impl::operator ()(Result & result,resp3::basic_node<String> const & nd,system::error_code & ec)
```

AST · строки 353–365

```
355 Если (!is_aggregate(nd.data_type))
356   Вызывает BOOST_ASSERT(nd.aggregate_size == 1)
357   Если (nd.depth < 1)
358     Записывает в ec значение redis::error::expects_resp3_aggregate
359     Завершает вызов без значения
362   Вызывает result.push_back({})
363   Вызывает boost_redis_from_bulk(result.back(), nd, ec)
```

<a id="sym-1740483"></a>

## boost::redis::adapter::detail::wrapper::set_if_resp3_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 424 · function

```
bool boost::redis::adapter::detail::wrapper::set_if_resp3_error(resp3::basic_node<String> const & nd)
```

AST · строки 424–435

```
426 Выбор ветви — switch (nd.data_type)
427   Ветка resp3::type::null
428   Ветка resp3::type::simple_error
429   Ветка resp3::type::blob_error
430     Записывает в *result_ значение error{nd.data_type, {std::cbegin(nd.value), std::cend(nd.value)}}
431     Возвращает true
432   Ветка default
433     Возвращает false
```

<a id="sym-1740484"></a>

## boost::redis::adapter::detail::wrapper::wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 438 · function

```
boost::redis::adapter::detail::wrapper::wrapper(response_type * t=nullptr)
```

AST · строки 438–444

```
438 Инициализирует — : result_(t)
440 Если (result_)
441   Записывает в result_->value() значение T{}
442   Вызывает impl_.on_value_available(result_->value())
```

<a id="sym-1740485"></a>

## boost::redis::adapter::detail::wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 447 · function

```
void boost::redis::adapter::detail::wrapper::operator ()(resp3::basic_node<String> const & nd,system::error_code & ec)
```

AST · строки 447–459

```
449 Вызывает BOOST_ASSERT_MSG(!!result_, "Unexpected null pointer")
451 Если (result_->has_error())
452   Завершает вызов без значения
454 Если (!std::exchange(called_once_, true) && set_if_resp3_error(nd))
455   Завершает вызов без значения
457 Вызывает BOOST_ASSERT(result_)
458 Вызывает impl_(result_->value(), nd, ec)
```

<a id="sym-1740486"></a>

## boost::redis::adapter::detail::wrapper::set_if_resp3_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 473 · function

```
bool boost::redis::adapter::detail::wrapper::set_if_resp3_error(resp3::basic_node<String> const & nd)
```

AST · строки 473–483

```
475 Выбор ветви — switch (nd.data_type)
476   Ветка resp3::type::blob_error
477   Ветка resp3::type::simple_error
478     Записывает в *result_ значение error{nd.data_type, {std::cbegin(nd.value), std::cend(nd.value)}}
479     Возвращает true
480   Ветка default
481     Возвращает false
```

<a id="sym-1740487"></a>

## boost::redis::adapter::detail::wrapper::wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 486 · function

```
boost::redis::adapter::detail::wrapper::wrapper(response_type * o=nullptr)
```

AST · строки 486–486

```
486 Инициализирует — : result_(o)
486 Пустое тело функции.
```

<a id="sym-1740488"></a>

## boost::redis::adapter::detail::wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/adapters.hpp, строка 490 · function

```
void boost::redis::adapter::detail::wrapper::operator ()(resp3::basic_node<String> const & nd,system::error_code & ec)
```

AST · строки 490–511

```
494 Вызывает BOOST_ASSERT_MSG(!!result_, "Unexpected null pointer")
496 Если (result_->has_error())
497   Завершает вызов без значения
499 Если (set_if_resp3_error(nd))
500   Завершает вызов без значения
502 Если (!std::exchange(called_once_, true) && nd.data_type == resp3::type::null)
503   Завершает вызов без значения
505 Если (!result_->value().has_value())
506   Записывает в result_->value() значение T{}
507   Вызывает impl_.on_value_available(result_->value().value())
510 Вызывает impl_(result_->value().value(), nd, ec)
```

<a id="sym-1740489"></a>

## boost::redis::adapter::detail::ignore_adapter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 27 · function

```
void boost::redis::adapter::detail::ignore_adapter::operator ()(std::size_t,resp3::basic_node<String> const & nd,system::error_code & ec)
```

AST · строки 27–35

```
29 Выбор ветви — switch (nd.data_type)
30   Ветка resp3::type::simple_error
30     Записывает в ec значение redis::error::resp3_simple_error
30     Выходит из ближайшего цикла или switch — break;
31   Ветка resp3::type::blob_error
31     Записывает в ec значение redis::error::resp3_blob_error
31     Выходит из ближайшего цикла или switch — break;
32   Ветка resp3::type::null
32     Записывает в ec значение redis::error::resp3_null
32     Выходит из ближайшего цикла или switch — break;
33   Ветка default
33     Операция — ;
```

<a id="sym-1740490"></a>

## boost::redis::adapter::detail::ignore_adapter::get_supported_response_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 38 · function

```
auto boost::redis::adapter::detail::ignore_adapter::get_supported_response_size() const
```

AST · строки 38–39

```
39 Возвращает static_cast<std::size_t>(-1)
```

<a id="sym-1740491"></a>

## boost::redis::adapter::detail::static_adapter::static_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 53 · function

```
boost::redis::adapter::detail::static_adapter::static_adapter(Response & r)
```

AST · строки 53–56

```
55 Вызывает assigner<size - 1>::assign(adapters_, r)
```

<a id="sym-1740492"></a>

## boost::redis::adapter::detail::static_adapter::get_supported_response_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 59 · function

```
auto boost::redis::adapter::detail::static_adapter::get_supported_response_size() const
```

AST · строки 59–60

```
60 Возвращает size
```

<a id="sym-1740493"></a>

## boost::redis::adapter::detail::static_adapter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 63 · function

```
void boost::redis::adapter::detail::static_adapter::operator ()(std::size_t i,resp3::basic_node<String> const & nd,system::error_code & ec)
```

AST · строки 63–69

```
65 Объявляет — using std::visit;
67 Вызывает BOOST_ASSERT(i < adapters_.size())
68 Вызывает visit([&](auto& arg){arg(nd, ec);}, adapters_.at(i))
```

<a id="sym-1740494"></a>

## boost::redis::adapter::detail::static_adapter::operator ()::__anon8379209d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 68 · function

```
boost::redis::adapter::detail::static_adapter::operator ()::__anon8379209d0102(auto& arg)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [&]
68 Вызывает arg(nd, ec)
```

<a id="sym-1740495"></a>

## boost::redis::adapter::detail::vector_adapter::vector_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 79 · function

```
boost::redis::adapter::detail::vector_adapter::vector_adapter(Vector & v)
```

AST · строки 79–81

```
80 Инициализирует — : adapter_{internal_adapt(v)}
81 Пустое тело функции.
```

<a id="sym-1740496"></a>

## boost::redis::adapter::detail::vector_adapter::get_supported_response_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 85 · function

```
auto boost::redis::adapter::detail::vector_adapter::get_supported_response_size() const
```

AST · строки 85–86

```
86 Возвращает static_cast<std::size_t>(-1)
```

<a id="sym-1740497"></a>

## boost::redis::adapter::detail::vector_adapter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 89 · function

```
void boost::redis::adapter::detail::vector_adapter::operator ()(std::size_t,resp3::basic_node<String> const & nd,system::error_code & ec)
```

Передаёт управление adapter_ с аргументами nd, ec. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает adapter_(nd, ec)
```

<a id="sym-1740498"></a>

## boost::redis::adapter::detail::response_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 103 · function

```
auto boost::redis::adapter::detail::response_traits::adapt(response_type &)
```

AST · строки 103–104

```
104 Возвращает detail::ignore_adapter{}
```

<a id="sym-1740499"></a>

## boost::redis::adapter::detail::response_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 112 · function

```
auto boost::redis::adapter::detail::response_traits::adapt(response_type &)
```

AST · строки 112–113

```
113 Возвращает detail::ignore_adapter{}
```

<a id="sym-1740500"></a>

## boost::redis::adapter::detail::response_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 121 · function

```
auto boost::redis::adapter::detail::response_traits::adapt(response_type & v)
```

AST · строки 121–122

```
122 Возвращает adapter_type{v}
```

<a id="sym-1740501"></a>

## boost::redis::adapter::detail::response_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 130 · function

```
auto boost::redis::adapter::detail::response_traits::adapt(response_type & r)
```

AST · строки 130–131

```
131 Возвращает adapter_type{r}
```

<a id="sym-1740502"></a>

## boost::redis::adapter::detail::wrapper::wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 137 · function

```
boost::redis::adapter::detail::wrapper::wrapper(Adapter adapter)
```

AST · строки 137–137

```
137 Инициализирует — : adapter_{adapter}
137 Пустое тело функции.
```

<a id="sym-1740503"></a>

## boost::redis::adapter::detail::wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 140 · function

```
void boost::redis::adapter::detail::wrapper::operator ()(resp3::basic_node<String> const & nd,system::error_code & ec)
```

Возвращает результат adapter_ с аргументами 0, nd, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–141

```
141 Возвращает adapter_(0, nd, ec)
```

<a id="sym-1740504"></a>

## boost::redis::adapter::detail::wrapper::get_supported_response_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 144 · function

```
auto boost::redis::adapter::detail::wrapper::get_supported_response_size() const
```

Возвращает результат adapter_.get_supported_response_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–145

```
145 Возвращает adapter_.get_supported_response_size()
```

<a id="sym-1740505"></a>

## boost::redis::adapter::detail::make_adapter_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/response_traits.hpp, строка 152 · function

```
auto boost::redis::adapter::detail::make_adapter_wrapper(Adapter adapter)
```

AST · строки 152–155

```
154 Возвращает wrapper{adapter}
```

<a id="sym-1740506"></a>

## boost::redis::adapter::detail::result_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 34 · function

```
auto boost::redis::adapter::detail::result_traits::adapt(Result & r)
```

AST · строки 34–34

```
34 Возвращает adapter_type{&r}
```

<a id="sym-1740507"></a>

## boost::redis::adapter::detail::result_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 41 · function

```
auto boost::redis::adapter::detail::result_traits::adapt(response_type)
```

AST · строки 41–41

```
41 Возвращает adapter_type{}
```

<a id="sym-1740508"></a>

## boost::redis::adapter::detail::result_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 48 · function

```
auto boost::redis::adapter::detail::result_traits::adapt(response_type)
```

AST · строки 48–48

```
48 Возвращает adapter_type{}
```

<a id="sym-1740509"></a>

## boost::redis::adapter::detail::result_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 55 · function

```
auto boost::redis::adapter::detail::result_traits::adapt(response_type & v)
```

AST · строки 55–55

```
55 Возвращает adapter_type{&v}
```

<a id="sym-1740510"></a>

## boost::redis::adapter::detail::result_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 62 · function

```
auto boost::redis::adapter::detail::result_traits::adapt(response_type & v)
```

AST · строки 62–62

```
62 Возвращает adapter_type{&v}
```

<a id="sym-1740511"></a>

## boost::redis::adapter::detail::internal_adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 69 · function

```
auto boost::redis::adapter::detail::internal_adapt(T & t)
```

AST · строки 69–70

```
70 Возвращает result_traits<std::decay_t<T>>::adapt(t)
```

<a id="sym-1740512"></a>

## boost::redis::adapter::detail::assigner::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 75 · function

```
void boost::redis::adapter::detail::assigner::assign(T1 & dest,T2 & from)
```

AST · строки 75–79

```
77 Вызывает dest[N].template emplace<N>(internal_adapt(std::get<N>(from)))
78 Вызывает assigner<N - 1>::assign(dest, from)
```

<a id="sym-1740513"></a>

## boost::redis::adapter::detail::assigner::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 85 · function

```
void boost::redis::adapter::detail::assigner::assign(T1 & dest,T2 & from)
```

AST · строки 85–88

```
87 Вызывает dest[0].template emplace<0>(internal_adapt(std::get<0>(from)))
```

<a id="sym-1740514"></a>

## boost::redis::adapter::detail::static_aggregate_adapter::static_aggregate_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 115 · function

```
boost::redis::adapter::detail::static_aggregate_adapter::static_aggregate_adapter(result<Tuple> * r=nullptr)
```

AST · строки 115–121

```
117 Если (r)
118   Записывает в res_ значение r
119   Вызывает detail::assigner<std::tuple_size<Tuple>::value - 1>::assign(adapters_, r->value())
```

<a id="sym-1740515"></a>

## boost::redis::adapter::detail::static_aggregate_adapter::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 124 · function

```
void boost::redis::adapter::detail::static_aggregate_adapter::count(resp3::basic_node<String> const & elem)
```

AST · строки 124–135

```
126 Если (elem.depth == 1 && is_aggregate(elem.data_type))
127   Записывает в aggregate_size_ значение element_multiplicity(elem.data_type) * elem.aggregate_size
130 Если (aggregate_size_ == 0)
131   Обновляет i_ операцией += с 1
132 Иначе
133   Обновляет aggregate_size_ операцией -= с 1
```

<a id="sym-1740516"></a>

## boost::redis::adapter::detail::static_aggregate_adapter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 138 · function

```
void boost::redis::adapter::detail::static_aggregate_adapter::operator ()(resp3::basic_node<String> const & elem,system::error_code & ec)
```

AST · строки 138–153

```
140 Объявляет — using std::visit;
142 Если (elem.depth == 0)
143   Объявляет — auto const multiplicity = element_multiplicity(elem.data_type);
144   Объявляет — auto const real_aggr_size = elem.aggregate_size * multiplicity;
145   Если (real_aggr_size != std::tuple_size<Tuple>::value)
146     Записывает в ec значение redis::error::incompatible_size
148   Завершает вызов без значения
151 Вызывает visit([&](auto& arg){arg(elem, ec);}, adapters_[i_])
152 Вызывает count(elem)
```

<a id="sym-1740517"></a>

## boost::redis::adapter::detail::static_aggregate_adapter::operator ()::__anon6345ee0d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 151 · function

```
boost::redis::adapter::detail::static_aggregate_adapter::operator ()::__anon6345ee0d0102(auto& arg)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [&]
151 Вызывает arg(elem, ec)
```

<a id="sym-1740518"></a>

## boost::redis::adapter::detail::result_traits::adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/detail/result_traits.hpp, строка 161 · function

```
auto boost::redis::adapter::detail::result_traits::adapt(response_type & r)
```

AST · строки 161–161

```
161 Возвращает adapter_type{&r}
```

<a id="sym-1740519"></a>

## boost::redis::adapter::ignore::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/ignore.hpp, строка 24 · function

```
void boost::redis::adapter::ignore::operator ()(resp3::basic_node<std::string_view> const & nd,system::error_code & ec)
```

AST · строки 24–32

```
26 Выбор ветви — switch (nd.data_type)
27   Ветка resp3::type::simple_error
27     Записывает в ec значение redis::error::resp3_simple_error
27     Выходит из ближайшего цикла или switch — break;
28   Ветка resp3::type::blob_error
28     Записывает в ec значение redis::error::resp3_blob_error
28     Выходит из ближайшего цикла или switch — break;
29   Ветка resp3::type::null
29     Записывает в ec значение redis::error::resp3_null
29     Выходит из ближайшего цикла или switch — break;
30   Ветка default
30     Операция — ;
```

<a id="sym-1740520"></a>

## boost::redis::adapter::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/result.hpp, строка 36 · function

```
bool boost::redis::adapter::operator ==(error const & a,error const & b)
```

AST · строки 36–39

```
38 Возвращает a.data_type == b.data_type && a.diagnostic == b.diagnostic
```

<a id="sym-1740521"></a>

## boost::redis::adapter::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/result.hpp, строка 47 · function

```
bool boost::redis::adapter::operator !=(error const & a,error const & b)
```

AST · строки 47–50

```
49 Возвращает !(a == b)
```

<a id="sym-1740522"></a>

## boost::redis::adapter::throw_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/adapter/result.hpp, строка 59 · function

```
BOOST_NORETURN void boost::redis::adapter::throw_exception_from_error(error const & e,boost::source_location const &)
```

AST · строки 59–77

```
61 Объявляет — system::error_code ec;
62 Выбор ветви — switch (e.data_type)
63   Ветка resp3::type::simple_error
64     Записывает в ec значение redis::error::resp3_simple_error
65     Выходит из ближайшего цикла или switch — break;
66   Ветка resp3::type::blob_error
67     Записывает в ec значение redis::error::resp3_blob_error
68     Выходит из ближайшего цикла или switch — break;
69   Ветка resp3::type::null
70     Записывает в ec значение redis::error::resp3_null
71     Выходит из ближайшего цикла или switch — break;
72   Ветка default
73     Вызывает BOOST_ASSERT_MSG(false, "Unexpected data type.")
76 Выбрасывает исключение — throw system::system_error(ec, e.diagnostic);
```

<a id="sym-1740523"></a>

## boost::redis::detail::buffer_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 63 · function

```
std::string_view boost::redis::detail::buffer_view(DynamicBuffer buf)
```

AST · строки 63–67

```
65 Объявляет — char const* start = static_cast<char const*>(buf.data(0, buf.size()).data());
66 Возвращает std::string_view{start, std::size(buf)}
```

<a id="sym-1740524"></a>

## boost::redis::detail::append_some_op::append_some_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 79 · function

```
boost::redis::detail::append_some_op::append_some_op(AsyncReadStream & stream,DynamicBuffer buf,std::size_t size)
```

AST · строки 79–83

```
80 Инициализирует — : stream_ {stream} , buf_ {std::move(buf)} , size_{size}
83 Пустое тело функции.
```

<a id="sym-1740525"></a>

## boost::redis::detail::append_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 86 · function

```
void boost::redis::detail::append_some_op::operator ()(Self & self,system::error_code ec={} ,std::size_t n=0)
```

AST с фрагментами · строки 86–105

```
90 Вложенное определение — BOOST_ASIO_CORO_REENTER (coro_)
```

<a id="sym-1740526"></a>

## boost::redis::detail::async_append_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 110 · function

```
auto boost::redis::detail::async_append_some(AsyncReadStream & stream,DynamicBuffer buffer,std::size_t size,CompletionToken && token)
```

AST · строки 110–120

```
116 Возвращает asio::async_compose < CompletionToken , void(system::error_code, std::size_t) >(append_some_op<AsyncReadStream, DynamicBuffer> {stream, buffer, size}, token, stream)
```

<a id="sym-1740527"></a>

## boost::redis::detail::exec_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 132 · function

```
void boost::redis::detail::exec_op::operator ()(Self & self,system::error_code={},std::size_t=0)
```

Границы Ctags с фрагментами · строки 132–190

```
134 Вложенное определение — BOOST_ASIO_CORO_REENTER (coro)
```

<a id="sym-1740528"></a>

## boost::redis::detail::writer_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 200 · function

```
void boost::redis::detail::writer_op::operator ()(Self & self,system::error_code ec={} ,std::size_t n=0)
```

AST с фрагментами · строки 200–246

```
204 Вызывает ignore_unused(n)
206 Вызывает BOOST_ASIO_CORO_REENTER (coro)
206 Цикл — for (;;)
208   Цикл с условием — while (conn_->coalesce_requests())
209     Если (conn_->use_ssl())
210       Вызывает BOOST_ASIO_CORO_YIELD asio::async_write(conn_->next_layer(), asio::buffer(conn_->write_buffer_), std::move(self))
211     Иначе
212       Вызывает BOOST_ASIO_CORO_YIELD asio::async_write(conn_->next_layer().next_layer(), asio::buffer(conn_->write_buffer_), std::move(self))
214     Вызывает logger_.on_write(ec, conn_->write_buffer_)
216     Если (ec)
217       Вызывает logger_.trace("writer_op (1)", ec)
218       Вызывает conn_->cancel(operation::run)
219       Вызывает self.complete(ec)
220       Завершает вызов без значения
223     Вызывает conn_->on_write()
228     Если (!conn_->is_open())
229       Вызывает logger_.trace("writer_op (2): connection is closed.")
230       Вызывает self.complete({})
231       Завершает вызов без значения
235   Объявляет — BOOST_ASIO_CORO_YIELD conn_->writer_timer_.async_wait(std::move(self));
237   Если (!conn_->is_open())
238     Вызывает logger_.trace("writer_op (3): connection is closed.")
242     Вызывает self.complete({})
243     Завершает вызов без значения
```

<a id="sym-1740529"></a>

## boost::redis::detail::reader_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 259 · function

```
void boost::redis::detail::reader_op::operator ()(Self & self,system::error_code ec={} ,std::size_t n=0)
```

AST с фрагментами · строки 259–334

```
263 Вызывает ignore_unused(n)
265 Вызывает BOOST_ASIO_CORO_REENTER (coro)
265 Цикл — for (;;)
268   Если ((res_.first == parse_result::needs_more) || std::empty(conn_->read_buffer_))
269     Если (conn_->use_ssl())
270       Объявляет — BOOST_ASIO_CORO_YIELD async_append_some( conn_->next_layer(), conn_->dbuf_, conn_->get_suggested_buffer_growth(), std::move(self));
276     Иначе
277       Объявляет — BOOST_ASIO_CORO_YIELD async_append_some( conn_->next_layer().next_layer(), conn_->dbuf_, conn_->get_suggested_buffer_growth(), std::move(self));
285     Вызывает logger_.on_read(ec, n)
288     Если (ec)
289       Вызывает logger_.trace("reader_op (1)", ec)
290       Вызывает conn_->cancel(operation::run)
291       Вызывает self.complete(ec)
292       Завершает вызов без значения
298     Если (!conn_->is_open())
299       Вызывает logger_.trace("reader_op (2): connection is closed.")
300       Вызывает self.complete(ec)
301       Завершает вызов без значения
305   Записывает в res_ значение conn_->on_read(buffer_view(conn_->dbuf_), ec)
306   Если (ec)
307     Вызывает logger_.trace("reader_op (3)", ec)
308     Вызывает conn_->cancel(operation::run)
309     Вызывает self.complete(ec)
310     Завершает вызов без значения
313   Если (res_.first == parse_result::push)
314     Если (!conn_->receive_channel_.try_send(ec, res_.second))
315       Объявляет — BOOST_ASIO_CORO_YIELD conn_->receive_channel_.async_send(ec, res_.second, std::move(self));
319     Если (ec)
320       Вызывает logger_.trace("reader_op (4)", ec)
321       Вызывает conn_->cancel(operation::run)
322       Вызывает self.complete(ec)
323       Завершает вызов без значения
326     Если (!conn_->is_open())
327       Вызывает logger_.trace("reader_op (5): connection is closed.")
328       Вызывает self.complete(asio::error::operation_aborted)
329       Завершает вызов без значения
```

<a id="sym-1740530"></a>

## boost::redis::detail::run_op::run_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 347 · function

```
boost::redis::detail::run_op::run_op(Conn * conn,Logger l)
```

AST · строки 347–350

```
348 Инициализирует — : conn_{conn} , logger_{l}
350 Пустое тело функции.
```

<a id="sym-1740531"></a>

## boost::redis::detail::run_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 353 · function

```
void boost::redis::detail::run_op::operator ()(Self & self,order_t order={} ,system::error_code ec0={} ,system::error_code ec1={} ,system::error_code ec2={} ,system::error_code ec3={} ,system::error_code ec4={})
```

AST с фрагментами · строки 353–462

```
361 Вызывает BOOST_ASIO_CORO_REENTER (coro_)
361 Цикл — for (;;)
363   Объявляет — BOOST_ASIO_CORO_YIELD conn_->resv_.async_resolve(asio::prepend(std::move(self), order_t {}));
366   Вызывает logger_.on_resolve(ec0, conn_->resv_.results())
368   Если (ec0)
369     Вызывает self.complete(ec0)
370     Завершает вызов без значения
373   Объявляет — BOOST_ASIO_CORO_YIELD conn_->ctor_.async_connect( conn_->next_layer().next_layer(), conn_->resv_.results(), asio::prepend(std::move(self), order_t {}));
379   Вызывает logger_.on_connect(ec0, conn_->ctor_.endpoint())
381   Если (ec0)
382     Вызывает self.complete(ec0)
383     Завершает вызов без значения
386   Если (conn_->use_ssl())
387     Объявляет — BOOST_ASIO_CORO_YIELD conn_->next_layer().async_handshake( asio::ssl::stream_base::client, asio::prepend( asio::cancel_after( conn_->cfg_.ssl_handshake_timeout, std::move(self) ), order_t {} ) );
399     Вызывает logger_.on_ssl_handshake(ec0)
401     Если (ec0)
402       Вызывает self.complete(ec0)
403       Завершает вызов без значения
407   Вызывает conn_->reset()
412   Объявляет — BOOST_ASIO_CORO_YIELD asio::experimental::make_parallel_group( [this](auto token) { return conn_->handshaker_.async_hello(*conn_, logger_, token); }, [this](auto token) { return conn_->health_checker_.async_ping(*conn_, logger_, token); }, [this](auto token) { return conn_->health_checker_.async_check_timeout(*conn_, logger_, token);}, [this](auto token) { return conn_->reader(logger_, token);}, [this](auto token) { return conn_->writer(logger_, token);} ).async_wait( asio::experimental::wait_for_one_error(), std::move(self));
423   Если (order[0] == 0 && !!ec0)
424     Вызывает self.complete(ec0)
425     Завершает вызов без значения
428   Если (order[0] == 2 && ec2 == error::pong_timeout)
429     Вызывает self.complete(ec1)
430     Завершает вызов без значения
436   Вызывает conn_->cancel(operation::receive)
438   Если (!conn_->will_reconnect())
439     Вызывает conn_->cancel(operation::reconnection)
440     Вызывает self.complete(ec3)
441     Завершает вызов без значения
446   Вызывает conn_->writer_timer_.expires_after(conn_->cfg_.reconnect_wait_interval)
448   Объявляет — BOOST_ASIO_CORO_YIELD conn_->writer_timer_.async_wait(asio::prepend(std::move(self), order_t {}));
450   Если (ec0)
451     Вызывает self.complete(ec0)
452     Завершает вызов без значения
455   Если (!conn_->will_reconnect())
456     Вызывает self.complete(asio::error::operation_aborted)
457     Завершает вызов без значения
460   Вызывает conn_->reset_stream()
```

<a id="sym-1740532"></a>

## boost::redis::detail::run_op::operator ()::__anonc92e4d360102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 414 · function

```
boost::redis::detail::run_op::operator ()::__anonc92e4d360102(auto token)
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — [this]
414 Возвращает conn_->handshaker_.async_hello(*conn_, logger_, token)
```

<a id="sym-1740533"></a>

## boost::redis::detail::run_op::operator ()::__anonc92e4d360202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 415 · function

```
boost::redis::detail::run_op::operator ()::__anonc92e4d360202(auto token)
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — [this]
415 Возвращает conn_->health_checker_.async_ping(*conn_, logger_, token)
```

<a id="sym-1740534"></a>

## boost::redis::detail::run_op::operator ()::__anonc92e4d360302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 416 · function

```
boost::redis::detail::run_op::operator ()::__anonc92e4d360302(auto token)
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — [this]
416 Возвращает conn_->health_checker_.async_check_timeout(*conn_, logger_, token)
```

<a id="sym-1740535"></a>

## boost::redis::detail::run_op::operator ()::__anonc92e4d360402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 417 · function

```
boost::redis::detail::run_op::operator ()::__anonc92e4d360402(auto token)
```

Лямбда AST · строки 417–417

```
417 Захват лямбды — [this]
417 Возвращает conn_->reader(logger_, token)
```

<a id="sym-1740536"></a>

## boost::redis::detail::run_op::operator ()::__anonc92e4d360502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 418 · function

```
boost::redis::detail::run_op::operator ()::__anonc92e4d360502(auto token)
```

Лямбда AST · строки 418–418

```
418 Захват лямбды — [this]
418 Возвращает conn_->writer(logger_, token)
```

<a id="sym-1740537"></a>

## boost::redis::basic_connection::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 489 · function

```
executor_type boost::redis::basic_connection::get_executor()
```

Возвращает результат writer_timer_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–490

```
490 Возвращает writer_timer_.get_executor()
```

<a id="sym-1740538"></a>

## boost::redis::basic_connection::basic_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 508 · function

```
boost::redis::basic_connection::basic_connection(executor_type ex,asio::ssl::context ctx=asio::ssl::context{asio::ssl::context::tlsv12_client},std::size_t max_read_size=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 508–522

```
512 Инициализирует — : ctx_{std::move(ctx)} , stream_{std::make_unique<next_layer_type>(ex, ctx_)} , writer_timer_{ex} , receive_channel_{ex, 256} , resv_{ex} , health_checker_{ex} , dbuf_{read_buffer_, max_read_size}
520 Вызывает set_receive_response(ignore)
521 Вызывает writer_timer_.expires_at((std::chrono::steady_clock::time_point::max)())
```

<a id="sym-1740539"></a>

## boost::redis::basic_connection::basic_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 526 · function

```
boost::redis::basic_connection::basic_connection(asio::io_context & ioc,asio::ssl::context ctx=asio::ssl::context{asio::ssl::context::tlsv12_client},std::size_t max_read_size=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 526–531

```
530 Инициализирует — : basic_connection(ioc.get_executor(), std::move(ctx), max_read_size)
531 Пустое тело функции.
```

<a id="sym-1740540"></a>

## boost::redis::basic_connection::async_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 574 · function

```
auto boost::redis::basic_connection::async_run(config const & cfg={},Logger l=Logger{},CompletionToken && token={})
```

AST · строки 574–590

```
579 Записывает в cfg_ значение cfg
580 Вызывает resv_.set_config(cfg)
581 Вызывает ctor_.set_config(cfg)
582 Вызывает health_checker_.set_config(cfg)
583 Вызывает handshaker_.set_config(cfg)
584 Вызывает l.set_prefix(cfg.log_prefix)
586 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(detail::run_op<this_type, Logger>{this, l}, token, writer_timer_)
```

<a id="sym-1740541"></a>

## boost::redis::basic_connection::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 615 · function

```
auto boost::redis::basic_connection::async_receive(CompletionToken && token={})
```

Границы Ctags · строки 615–616

```
616 Возвращает receive_channel_.async_receive(std::forward<CompletionToken>(token))
```

<a id="sym-1740542"></a>

## boost::redis::basic_connection::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 629 · function

```
std::size_t boost::redis::basic_connection::receive(system::error_code & ec)
```

AST · строки 629–647

```
631 Объявляет — std::size_t size = 0;
633 Объявляет — auto f = [&](system::error_code const& ec2, std::size_t n) { ec = ec2; size = n; };
639 Объявляет — auto const res = receive_channel_.try_receive(f);
640 Если (ec)
641   Возвращает 0
643 Если (!res)
644   Записывает в ec значение error::sync_receive_push_failed
646 Возвращает size
```

<a id="sym-1740543"></a>

## boost::redis::basic_connection::receive::__anonc92e4d360602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 634 · function

```
boost::redis::basic_connection::receive::__anonc92e4d360602(system::error_code const& ec2, std::size_t n)
```

Лямбда AST · строки 634–637

```
633 Захват лямбды — [&]
635 Записывает в ec значение ec2
636 Записывает в size значение n
```

<a id="sym-1740544"></a>

## boost::redis::basic_connection::async_exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 677 · function

```
auto boost::redis::basic_connection::async_exec(request const & req,Response & resp=ignore,CompletionToken && token={})
```

AST · строки 677–683

```
682 Возвращает this->async_exec(req, any_adapter(resp), std::forward<CompletionToken>(token))
```

<a id="sym-1740545"></a>

## boost::redis::basic_connection::async_exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 692 · function

```
auto boost::redis::basic_connection::async_exec(request const & req,any_adapter adapter,CompletionToken && token={})
```

AST · строки 692–706

```
697 Объявляет — auto& adapter_impl = adapter.impl_;
698 Вызывает BOOST_ASSERT_MSG(req.get_expected_responses() <= adapter_impl.supported_response_size, "Request and response have incompatible sizes.")
700 Объявляет — auto info = std::make_shared<req_info>(req, std::move(adapter_impl.adapt_fn), get_executor());
702 Возвращает asio::async_compose < CompletionToken , void(system::error_code, std::size_t) >(detail::exec_op<this_type>{this, info}, token, writer_timer_)
```

<a id="sym-1740546"></a>

## boost::redis::basic_connection::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 719 · function

```
void boost::redis::basic_connection::cancel(operation op=operation::all)
```

AST · строки 719–750

```
721 Выбор ветви — switch (op)
722   Ветка operation::resolve
723     Вызывает resv_.cancel()
724     Выходит из ближайшего цикла или switch — break;
725   Ветка operation::exec
726     Вызывает cancel_unwritten_requests()
727     Выходит из ближайшего цикла или switch — break;
728   Ветка operation::reconnection
729     Записывает в cfg_.reconnect_wait_interval значение std::chrono::seconds::zero()
730     Выходит из ближайшего цикла или switch — break;
731   Ветка operation::run
732     Вызывает cancel_run()
733     Выходит из ближайшего цикла или switch — break;
734   Ветка operation::receive
735     Вызывает receive_channel_.cancel()
736     Выходит из ближайшего цикла или switch — break;
737   Ветка operation::health_check
738     Вызывает health_checker_.cancel()
739     Выходит из ближайшего цикла или switch — break;
740   Ветка operation::all
741     Вызывает resv_.cancel()
742     Записывает в cfg_.reconnect_wait_interval значение std::chrono::seconds::zero()
743     Вызывает health_checker_.cancel()
744     Вызывает cancel_run()
745     Вызывает receive_channel_.cancel()
746     Вызывает cancel_unwritten_requests()
747     Выходит из ближайшего цикла или switch — break;
748   Ветка default
748     Операция — ;
```

<a id="sym-1740547"></a>

## boost::redis::basic_connection::run_is_canceled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 752 · function

```
auto boost::redis::basic_connection::run_is_canceled() const
```

AST · строки 752–753

```
753 Возвращает cancel_run_called_
```

<a id="sym-1740548"></a>

## boost::redis::basic_connection::will_reconnect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 756 · function

```
bool boost::redis::basic_connection::will_reconnect() const
```

AST · строки 756–757

```
757 Возвращает cfg_.reconnect_wait_interval != std::chrono::seconds::zero()
```

<a id="sym-1740549"></a>

## boost::redis::basic_connection::get_ssl_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 760 · function

```
auto const & boost::redis::basic_connection::get_ssl_context() const
```

Границы Ctags · строки 760–761

```
761 Возвращает ctx_
```

<a id="sym-1740550"></a>

## boost::redis::basic_connection::reset_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 764 · function

```
void boost::redis::basic_connection::reset_stream()
```

AST · строки 764–765

```
765 Записывает в stream_ значение std::make_unique<next_layer_type>(writer_timer_.get_executor(), ctx_)
```

<a id="sym-1740551"></a>

## boost::redis::basic_connection::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 768 · function

```
auto & boost::redis::basic_connection::next_layer()
```

Границы Ctags · строки 768–769

```
769 Возвращает *stream_
```

<a id="sym-1740552"></a>

## boost::redis::basic_connection::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 772 · function

```
auto const & boost::redis::basic_connection::next_layer() const
```

Границы Ctags · строки 772–773

```
773 Возвращает *stream_
```

<a id="sym-1740553"></a>

## boost::redis::basic_connection::set_receive_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 776 · function

```
void boost::redis::basic_connection::set_receive_response(Response & response)
```

AST · строки 776–781

```
778 Объявляет — using namespace boost::redis::adapter;
779 Объявляет — auto g = boost_redis_adapt(response);
780 Записывает в receive_adapter_ значение adapter::detail::make_adapter_wrapper(g)
```

<a id="sym-1740554"></a>

## boost::redis::basic_connection::get_usage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 784 · function

```
usage boost::redis::basic_connection::get_usage() const
```

AST · строки 784–785

```
785 Возвращает usage_
```

<a id="sym-1740555"></a>

## boost::redis::basic_connection::use_ssl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 800 · function

```
auto boost::redis::basic_connection::use_ssl() const
```

AST · строки 800–801

```
801 Возвращает cfg_.use_ssl
```

<a id="sym-1740556"></a>

## boost::redis::basic_connection::cancel_on_conn_lost

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 803 · function

```
std::size_t boost::redis::basic_connection::cancel_on_conn_lost()
```

AST · строки 803–832

```
806 Объявляет — auto cond = [](auto const& ptr) { BOOST_ASSERT(ptr != nullptr); if (ptr->is_waiting()) { return !ptr->req_->get_config().cancel_on_connection_lost; } else { return !ptr->req_->get_config().cancel_if_unresponded; } };
817 Объявляет — auto point = std::stable_partition(std::begin(reqs_), std::end(reqs_), cond);
819 Объявляет — auto const ret = std::distance(point, std::end(reqs_));
821 Вызывает std::for_each(point, std::end(reqs_), [](auto const& ptr) { ptr->stop(); })
825 Вызывает reqs_.erase(point, std::end(reqs_))
827 Вызывает std::for_each(std::begin(reqs_), std::end(reqs_), [](auto const& ptr) { return ptr->mark_waiting(); })
831 Возвращает ret
```

<a id="sym-1740557"></a>

## boost::redis::basic_connection::cancel_on_conn_lost::__anonc92e4d360702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 807 · function

```
boost::redis::basic_connection::cancel_on_conn_lost::__anonc92e4d360702(auto const& ptr)
```

Лямбда AST · строки 807–815

```
806 Захват лямбды — []
808 Вызывает BOOST_ASSERT(ptr != nullptr)
810 Если (ptr->is_waiting())
811   Возвращает !ptr->req_->get_config().cancel_on_connection_lost
812 Иначе
813   Возвращает !ptr->req_->get_config().cancel_if_unresponded
```

<a id="sym-1740558"></a>

## boost::redis::basic_connection::cancel_on_conn_lost::__anonc92e4d360802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 821 · function

```
boost::redis::basic_connection::cancel_on_conn_lost::__anonc92e4d360802(auto const& ptr)
```

Лямбда AST · строки 821–823

```
821 Захват лямбды — []
822 Вызывает ptr->stop()
```

<a id="sym-1740559"></a>

## boost::redis::basic_connection::cancel_on_conn_lost::__anonc92e4d360902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 827 · function

```
boost::redis::basic_connection::cancel_on_conn_lost::__anonc92e4d360902(auto const& ptr)
```

Лямбда AST · строки 827–829

```
827 Захват лямбды — []
828 Возвращает ptr->mark_waiting()
```

<a id="sym-1740560"></a>

## boost::redis::basic_connection::cancel_unwritten_requests

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 834 · function

```
std::size_t boost::redis::basic_connection::cancel_unwritten_requests()
```

AST · строки 834–852

```
836 Объявляет — auto f = [](auto const& ptr) { BOOST_ASSERT(ptr != nullptr); return !ptr->is_waiting(); };
842 Объявляет — auto point = std::stable_partition(std::begin(reqs_), std::end(reqs_), f);
844 Объявляет — auto const ret = std::distance(point, std::end(reqs_));
846 Вызывает std::for_each(point, std::end(reqs_), [](auto const& ptr) { ptr->stop(); })
850 Вызывает reqs_.erase(point, std::end(reqs_))
851 Возвращает ret
```

<a id="sym-1740561"></a>

## boost::redis::basic_connection::cancel_unwritten_requests::__anonc92e4d360a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 837 · function

```
boost::redis::basic_connection::cancel_unwritten_requests::__anonc92e4d360a02(auto const& ptr)
```

Лямбда AST · строки 837–840

```
836 Захват лямбды — []
838 Вызывает BOOST_ASSERT(ptr != nullptr)
839 Возвращает !ptr->is_waiting()
```

<a id="sym-1740562"></a>

## boost::redis::basic_connection::cancel_unwritten_requests::__anonc92e4d360b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 846 · function

```
boost::redis::basic_connection::cancel_unwritten_requests::__anonc92e4d360b02(auto const& ptr)
```

Лямбда AST · строки 846–848

```
846 Захват лямбды — []
847 Вызывает ptr->stop()
```

<a id="sym-1740563"></a>

## boost::redis::basic_connection::cancel_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 854 · function

```
void boost::redis::basic_connection::cancel_run()
```

AST · строки 854–866

```
858 Если (std::exchange(cancel_run_called_, true))
859   Завершает вызов без значения
862 Вызывает close()
863 Вызывает writer_timer_.cancel()
864 Вызывает receive_channel_.cancel()
865 Вызывает cancel_on_conn_lost()
```

<a id="sym-1740564"></a>

## boost::redis::basic_connection::on_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 868 · function

```
void boost::redis::basic_connection::on_write()
```

AST · строки 868–885

```
872 Вызывает write_buffer_.clear()
875 Вызывает cancel_push_requests()
879 Вызывает std::for_each(std::begin(reqs_), std::end(reqs_), [](auto const& ptr) { BOOST_ASSERT_MSG(ptr != nullptr, "Expects non-null pointer."); if (ptr->is_staged()) { ptr->mark_written(); } })
```

<a id="sym-1740565"></a>

## boost::redis::basic_connection::on_write::__anonc92e4d360c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 879 · function

```
boost::redis::basic_connection::on_write::__anonc92e4d360c02(auto const& ptr)
```

Лямбда AST · строки 879–884

```
879 Захват лямбды — []
880 Вызывает BOOST_ASSERT_MSG(ptr != nullptr, "Expects non-null pointer.")
881 Если (ptr->is_staged())
882   Вызывает ptr->mark_written()
```

<a id="sym-1740566"></a>

## boost::redis::basic_connection::req_info::req_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 892 · function

```
boost::redis::basic_connection::req_info::req_info(request const & req,adapter_type adapter,executor_type ex)
```

AST · строки 892–906

```
893 Инициализирует — : notifier_{ex, 1} , req_{&req} , adapter_{} , expected_responses_{req.get_expected_responses()} , status_{status::waiting} , ec_{{}} , read_size_{0}
901 Записывает в adapter_ значение [this, adapter](node_type const& nd, system::error_code& ec) { auto const i = req_->get_expected_responses() - expected_responses_; adapter(i, nd, ec); }
```

<a id="sym-1740567"></a>

## boost::redis::basic_connection::req_info::req_info::__anonc92e4d360d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 902 · function

```
boost::redis::basic_connection::req_info::req_info::__anonc92e4d360d02(node_type const& nd, system::error_code& ec)
```

Лямбда AST · строки 902–905

```
901 Захват лямбды — [this, adapter]
903 Объявляет — auto const i = req_->get_expected_responses() - expected_responses_;
904 Вызывает adapter(i, nd, ec)
```

<a id="sym-1740568"></a>

## boost::redis::basic_connection::req_info::proceed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 908 · function

```
auto boost::redis::basic_connection::req_info::proceed()
```

Передаёт управление notifier_.try_send с аргументами std::error_code{}, 0. Сам вызов записан как отдельная инструкция.

AST · строки 908–911

```
910 Вызывает notifier_.try_send(std::error_code{}, 0)
```

<a id="sym-1740569"></a>

## boost::redis::basic_connection::req_info::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 913 · function

```
void boost::redis::basic_connection::req_info::stop()
```

Передаёт управление notifier_.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 913–916

```
915 Вызывает notifier_.close()
```

<a id="sym-1740570"></a>

## boost::redis::basic_connection::req_info::is_waiting

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 918 · function

```
auto boost::redis::basic_connection::req_info::is_waiting() const
```

Результат определяет оператор == для левого операнда status_ и правого операнда status::waiting.

AST · строки 918–919

```
919 Возвращает status_ == status::waiting
```

<a id="sym-1740571"></a>

## boost::redis::basic_connection::req_info::is_written

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 921 · function

```
auto boost::redis::basic_connection::req_info::is_written() const
```

Результат определяет оператор == для левого операнда status_ и правого операнда status::written.

AST · строки 921–922

```
922 Возвращает status_ == status::written
```

<a id="sym-1740572"></a>

## boost::redis::basic_connection::req_info::is_staged

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 924 · function

```
auto boost::redis::basic_connection::req_info::is_staged() const
```

Результат определяет оператор == для левого операнда status_ и правого операнда status::staged.

AST · строки 924–925

```
925 Возвращает status_ == status::staged
```

<a id="sym-1740573"></a>

## boost::redis::basic_connection::req_info::mark_written

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 927 · function

```
void boost::redis::basic_connection::req_info::mark_written()
```

Выполняет присваивание status_ из status::written. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 927–928

```
928 Записывает в status_ значение status::written
```

<a id="sym-1740574"></a>

## boost::redis::basic_connection::req_info::mark_staged

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 930 · function

```
void boost::redis::basic_connection::req_info::mark_staged()
```

Выполняет присваивание status_ из status::staged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 930–931

```
931 Записывает в status_ значение status::staged
```

<a id="sym-1740575"></a>

## boost::redis::basic_connection::req_info::mark_waiting

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 933 · function

```
void boost::redis::basic_connection::req_info::mark_waiting()
```

Выполняет присваивание status_ из status::waiting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 933–934

```
934 Записывает в status_ значение status::waiting
```

<a id="sym-1740576"></a>

## boost::redis::basic_connection::req_info::stop_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 936 · function

```
auto boost::redis::basic_connection::req_info::stop_requested() const
```

AST · строки 936–937

```
937 Возвращает !notifier_.is_open()
```

<a id="sym-1740577"></a>

## boost::redis::basic_connection::req_info::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 940 · function

```
auto boost::redis::basic_connection::req_info::async_wait(CompletionToken && token)
```

AST · строки 940–943

```
942 Возвращает notifier_.async_receive(std::forward<CompletionToken>(token))
```

<a id="sym-1740578"></a>

## boost::redis::basic_connection::remove_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 964 · function

```
void boost::redis::basic_connection::remove_request(std::shared_ptr<req_info> const & info)
```

AST · строки 964–967

```
966 Вызывает reqs_.erase(std::remove(std::begin(reqs_), std::end(reqs_), info))
```

<a id="sym-1740579"></a>

## boost::redis::basic_connection::cancel_push_requests

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 976 · function

```
void boost::redis::basic_connection::cancel_push_requests()
```

AST · строки 976–987

```
978 Объявляет — auto point = std::stable_partition(std::begin(reqs_), std::end(reqs_), [](auto const& ptr) { return !(ptr->is_staged() && ptr->req_->get_expected_responses() == 0); });
982 Вызывает std::for_each(point, std::end(reqs_), [](auto const& ptr) { ptr->proceed(); })
986 Вызывает reqs_.erase(point, std::end(reqs_))
```

<a id="sym-1740580"></a>

## boost::redis::basic_connection::cancel_push_requests::__anonc92e4d360e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 978 · function

```
boost::redis::basic_connection::cancel_push_requests::__anonc92e4d360e02(auto const& ptr)
```

Лямбда AST · строки 978–980

```
978 Захват лямбды — []
979 Возвращает !(ptr->is_staged() && ptr->req_->get_expected_responses() == 0)
```

<a id="sym-1740581"></a>

## boost::redis::basic_connection::cancel_push_requests::__anonc92e4d360f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 982 · function

```
boost::redis::basic_connection::cancel_push_requests::__anonc92e4d360f02(auto const& ptr)
```

Лямбда AST · строки 982–984

```
982 Захват лямбды — []
983 Вызывает ptr->proceed()
```

<a id="sym-1740582"></a>

## boost::redis::basic_connection::is_writing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 989 · function

```
bool boost::redis::basic_connection::is_writing() const
```

AST · строки 989–992

```
991 Возвращает !write_buffer_.empty()
```

<a id="sym-1740583"></a>

## boost::redis::basic_connection::add_request_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 994 · function

```
void boost::redis::basic_connection::add_request_info(std::shared_ptr<req_info> const & info)
```

AST · строки 994–1008

```
996 Вызывает reqs_.push_back(info)
998 Если (info->req_->has_hello_priority())
999   Объявляет — auto rend = std::partition_point(std::rbegin(reqs_), std::rend(reqs_), [](auto const& e) { return e->is_waiting(); });
1003   Вызывает std::rotate(std::rbegin(reqs_), std::rbegin(reqs_) + 1, rend)
1006 Если (is_open() && !is_writing())
1007   Вызывает writer_timer_.cancel()
```

<a id="sym-1740584"></a>

## boost::redis::basic_connection::add_request_info::__anonc92e4d361002

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 999 · function

```
boost::redis::basic_connection::add_request_info::__anonc92e4d361002(auto const& e)
```

Лямбда AST · строки 999–1001

```
999 Захват лямбды — []
1000 Возвращает e->is_waiting()
```

<a id="sym-1740585"></a>

## boost::redis::basic_connection::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1011 · function

```
auto boost::redis::basic_connection::reader(Logger l,CompletionToken && token)
```

AST · строки 1011–1018

```
1013 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(detail::reader_op<this_type, Logger>{this, l}, std::forward<CompletionToken>(token), writer_timer_)
```

<a id="sym-1740586"></a>

## boost::redis::basic_connection::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1021 · function

```
auto boost::redis::basic_connection::writer(Logger l,CompletionToken && token)
```

AST · строки 1021–1027

```
1023 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(detail::writer_op<this_type, Logger>{this, l}, std::forward<CompletionToken>(token), writer_timer_)
```

<a id="sym-1740587"></a>

## boost::redis::basic_connection::coalesce_requests

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1029 · function

```
bool boost::redis::basic_connection::coalesce_requests()
```

AST · строки 1029–1047

```
1033 Объявляет — auto const point = std::partition_point(std::cbegin(reqs_), std::cend(reqs_), [](auto const& ri) { return !ri->is_waiting(); });
1037 Вызывает std::for_each(point, std::cend(reqs_), [this](auto const& ri) { // Stage the request. write_buffer_ += ri->req_->payload(); ri->mark_staged(); usage_.commands_sent += ri->expected_responses_; })
1044 Обновляет usage_.bytes_sent операцией += с std::size(write_buffer_)
1046 Возвращает point != std::cend(reqs_)
```

<a id="sym-1740588"></a>

## boost::redis::basic_connection::coalesce_requests::__anonc92e4d361102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1033 · function

```
boost::redis::basic_connection::coalesce_requests::__anonc92e4d361102(auto const& ri)
```

Лямбда AST · строки 1033–1035

```
1033 Захват лямбды — []
1034 Возвращает !ri->is_waiting()
```

<a id="sym-1740589"></a>

## boost::redis::basic_connection::coalesce_requests::__anonc92e4d361202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1037 · function

```
boost::redis::basic_connection::coalesce_requests::__anonc92e4d361202(auto const& ri)
```

Лямбда AST · строки 1037–1042

```
1037 Захват лямбды — [this]
1039 Обновляет write_buffer_ операцией += с ri->req_->payload()
1040 Вызывает ri->mark_staged()
1041 Обновляет usage_.commands_sent операцией += с ri->expected_responses_
```

<a id="sym-1740590"></a>

## boost::redis::basic_connection::is_waiting_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1049 · function

```
bool boost::redis::basic_connection::is_waiting_response() const
```

AST · строки 1049–1059

```
1051 Если (std::empty(reqs_))
1052   Возвращает false
1058 Возвращает !reqs_.front()->is_waiting()
```

<a id="sym-1740591"></a>

## boost::redis::basic_connection::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1061 · function

```
void boost::redis::basic_connection::close()
```

AST · строки 1061–1067

```
1063 Если (stream_->next_layer().is_open())
1064   Объявляет — system::error_code ec;
1065   Вызывает stream_->next_layer().close(ec)
```

<a id="sym-1740592"></a>

## boost::redis::basic_connection::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1069 · function

```
auto boost::redis::basic_connection::is_open() const
```

AST · строки 1069–1069

```
1069 Возвращает stream_->next_layer().is_open()
```

<a id="sym-1740593"></a>

## boost::redis::basic_connection::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1070 · function

```
auto & boost::redis::basic_connection::lowest_layer()
```

Возвращает результат stream_->lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1070–1070

```
1070 Возвращает stream_->lowest_layer()
```

<a id="sym-1740594"></a>

## boost::redis::basic_connection::is_next_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1072 · function

```
auto boost::redis::basic_connection::is_next_push()
```

AST · строки 1072–1107

```
1074 Вызывает BOOST_ASSERT(!read_buffer_.empty())
1083 Если (resp3::to_type(read_buffer_.front()) == resp3::type::push)
1084   Возвращает true
1093 Если (reqs_.empty())
1094   Возвращает true
1098 Если (reqs_.front()->expected_responses_ == 0)
1099   Возвращает true
1106 Возвращает reqs_.front()->is_waiting()
```

<a id="sym-1740595"></a>

## boost::redis::basic_connection::get_suggested_buffer_growth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1109 · function

```
auto boost::redis::basic_connection::get_suggested_buffer_growth() const
```

Возвращает результат parser_.get_suggested_buffer_growth с аргументами 4096. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1112

```
1111 Возвращает parser_.get_suggested_buffer_growth(4096)
```

<a id="sym-1740596"></a>

## boost::redis::basic_connection::on_finish_parsing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1118 · function

```
parse_ret_type boost::redis::basic_connection::on_finish_parsing(parse_result t)
```

AST · строки 1118–1133

```
1120 Если (t == parse_result::push)
1121   Обновляет usage_.pushes_received операцией += с 1
1122   Обновляет usage_.push_bytes_received операцией += с parser_.get_consumed()
1123 Иначе
1124   Обновляет usage_.responses_received операцией += с 1
1125   Обновляет usage_.response_bytes_received операцией += с parser_.get_consumed()
1128 Записывает в on_push_ значение false
1129 Вызывает dbuf_.consume(parser_.get_consumed())
1130 Объявляет — auto const res = std::make_pair(t, parser_.get_consumed());
1131 Вызывает parser_.reset()
1132 Возвращает res
```

<a id="sym-1740597"></a>

## boost::redis::basic_connection::on_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1135 · function

```
parse_ret_type boost::redis::basic_connection::on_read(std::string_view data,system::error_code & ec)
```

AST · строки 1135–1183

```
1147 Если (!on_push_)
1148   Записывает в on_push_ значение is_next_push()
1150 Если (on_push_)
1151   Если (!resp3::parse(parser_, data, receive_adapter_, ec))
1152     Возвращает std::make_pair(parse_result::needs_more, 0)
1154   Если (ec)
1155     Возвращает std::make_pair(parse_result::push, 0)
1157   Возвращает on_finish_parsing(parse_result::push)
1160 Вызывает BOOST_ASSERT_MSG(is_waiting_response(), "Not waiting for a response (using MONITOR command perhaps?)")
1161 Вызывает BOOST_ASSERT(!reqs_.empty())
1162 Вызывает BOOST_ASSERT(reqs_.front() != nullptr)
1163 Вызывает BOOST_ASSERT(reqs_.front()->expected_responses_ != 0)
1165 Если (!resp3::parse(parser_, data, reqs_.front()->adapter_, ec))
1166   Возвращает std::make_pair(parse_result::needs_more, 0)
1168 Если (ec)
1169   Записывает в reqs_.front()->ec_ значение ec
1170   Вызывает reqs_.front()->proceed()
1171   Возвращает std::make_pair(parse_result::resp, 0)
1174 Обновляет reqs_.front()->read_size_ операцией += с parser_.get_consumed()
1176 Если (--reqs_.front()->expected_responses_ == 0)
1178   Вызывает reqs_.front()->proceed()
1179   Вызывает reqs_.pop_front()
1182 Возвращает on_finish_parsing(parse_result::resp)
```

<a id="sym-1740598"></a>

## boost::redis::basic_connection::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1185 · function

```
void boost::redis::basic_connection::reset()
```

AST · строки 1185–1192

```
1187 Вызывает write_buffer_.clear()
1188 Вызывает read_buffer_.clear()
1189 Вызывает parser_.reset()
1190 Записывает в on_push_ значение false
1191 Записывает в cancel_run_called_ значение false
```

<a id="sym-1740599"></a>

## boost::redis::connection::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1238 · prototype

```
boost::redis::connection::connection(executor_type ex,asio::ssl::context ctx=asio::ssl::context{asio::ssl::context::tlsv12_client},std::size_t max_read_size=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1741.md#sym-1740665)

<a id="sym-1740600"></a>

## boost::redis::connection::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1245 · prototype

```
boost::redis::connection::connection(asio::io_context & ioc,asio::ssl::context ctx=asio::ssl::context{asio::ssl::context::tlsv12_client},std::size_t max_read_size=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1741.md#sym-1740666)

<a id="sym-1740601"></a>

## boost::redis::connection::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1251 · function

```
executor_type boost::redis::connection::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1251–1252

```
1252 Возвращает impl_.get_executor()
```

<a id="sym-1740602"></a>

## boost::redis::connection::async_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1256 · function

```
auto boost::redis::connection::async_run(config const & cfg,logger l,CompletionToken && token={})
```

AST · строки 1256–1264

```
1258 Возвращает asio::async_initiate< CompletionToken, void(boost::system::error_code)>( [](auto handler, connection* self, config const* cfg, logger l) { self->async_run_impl(*cfg, l, std::move(handler)); }, token, this, &cfg, l)
```

<a id="sym-1740603"></a>

## boost::redis::connection::async_run::__anonc92e4d361302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1261 · function

```
boost::redis::connection::async_run::__anonc92e4d361302(auto handler, connection* self, config const* cfg, logger l)
```

Лямбда AST · строки 1261–1263

```
1260 Захват лямбды — []
1262 Вызывает self->async_run_impl(*cfg, l, std::move(handler))
```

<a id="sym-1740604"></a>

## boost::redis::connection::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1268 · function

```
auto boost::redis::connection::async_receive(CompletionToken && token={})
```

Границы Ctags · строки 1268–1269

```
1269 Возвращает impl_.async_receive(std::forward<CompletionToken>(token))
```

<a id="sym-1740605"></a>

## boost::redis::connection::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1272 · function

```
std::size_t boost::redis::connection::receive(system::error_code & ec)
```

Возвращает результат impl_.receive с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1272–1275

```
1274 Возвращает impl_.receive(ec)
```

<a id="sym-1740606"></a>

## boost::redis::connection::async_exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1279 · function

```
auto boost::redis::connection::async_exec(request const & req,Response & resp,CompletionToken && token={})
```

AST · строки 1279–1282

```
1281 Возвращает async_exec(req, any_adapter(resp), std::forward<CompletionToken>(token))
```

<a id="sym-1740607"></a>

## boost::redis::connection::async_exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1287 · function

```
auto boost::redis::connection::async_exec(request const & req,any_adapter adapter,CompletionToken && token={})
```

AST · строки 1287–1298

```
1292 Возвращает asio::async_initiate< CompletionToken, void(boost::system::error_code, std::size_t)>( [](auto handler, connection* self, request const* req, any_adapter&& adapter) { self->async_exec_impl(*req, std::move(adapter), std::move(handler)); }, token, this, &req, std::move(adapter))
```

<a id="sym-1740608"></a>

## boost::redis::connection::async_exec::__anonc92e4d361402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1295 · function

```
boost::redis::connection::async_exec::__anonc92e4d361402(auto handler, connection* self, request const* req, any_adapter&& adapter)
```

Лямбда AST · строки 1295–1297

```
1294 Захват лямбды — []
1296 Вызывает self->async_exec_impl(*req, std::move(adapter), std::move(handler))
```

<a id="sym-1740609"></a>

## boost::redis::connection::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1301 · prototype

```
void boost::redis::connection::cancel(operation op=operation::all)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740669)

Комментарий исходника

```
Calls `boost::redis::basic_connection::cancel`.
```

<a id="sym-1740610"></a>

## boost::redis::connection::will_reconnect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1304 · function

```
bool boost::redis::connection::will_reconnect() const
```

Возвращает результат impl_.will_reconnect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1304–1305

```
1305 Возвращает impl_.will_reconnect()
```

<a id="sym-1740611"></a>

## boost::redis::connection::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1308 · function

```
auto & boost::redis::connection::next_layer()
```

Возвращает результат impl_.next_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1308–1309

```
1309 Возвращает impl_.next_layer()
```

<a id="sym-1740612"></a>

## boost::redis::connection::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1312 · function

```
auto const & boost::redis::connection::next_layer() const
```

Возвращает результат impl_.next_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1312–1313

```
1313 Возвращает impl_.next_layer()
```

<a id="sym-1740613"></a>

## boost::redis::connection::reset_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1316 · function

```
void boost::redis::connection::reset_stream()
```

Передаёт управление impl_.reset_stream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1316–1317

```
1317 Вызывает impl_.reset_stream()
```

<a id="sym-1740614"></a>

## boost::redis::connection::set_receive_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1321 · function

```
void boost::redis::connection::set_receive_response(Response & response)
```

Передаёт управление impl_.set_receive_response с аргументами response. Сам вызов записан как отдельная инструкция.

AST · строки 1321–1322

```
1322 Вызывает impl_.set_receive_response(response)
```

<a id="sym-1740615"></a>

## boost::redis::connection::get_usage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1325 · function

```
usage boost::redis::connection::get_usage() const
```

Возвращает результат impl_.get_usage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1325–1326

```
1326 Возвращает impl_.get_usage()
```

<a id="sym-1740616"></a>

## boost::redis::connection::get_ssl_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1329 · function

```
auto const & boost::redis::connection::get_ssl_context() const
```

Возвращает результат impl_.get_ssl_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1329–1330

```
1330 Возвращает impl_.get_ssl_context()
```

<a id="sym-1740617"></a>

## boost::redis::connection::async_run_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1334 · prototype

```
void boost::redis::connection::async_run_impl(config const & cfg,logger l,asio::any_completion_handler<void (boost::system::error_code)> token)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740667)

<a id="sym-1740618"></a>

## boost::redis::connection::async_exec_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/connection.hpp, строка 1340 · prototype

```
void boost::redis::connection::async_exec_impl(request const & req,any_adapter && adapter,asio::any_completion_handler<void (boost::system::error_code,std::size_t)> token)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740668)

<a id="sym-1740619"></a>

## boost::redis::detail::connect_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/connector.hpp, строка 31 · function

```
void boost::redis::detail::connect_op::operator ()(Self & self,system::error_code const & ec={} ,asio::ip::tcp::endpoint const & ep={})
```

AST · строки 31–50

```
35 Вложенное определение — BOOST_ASIO_CORO_REENTER (coro)
```

<a id="sym-1740620"></a>

## boost::redis::detail::connect_op::operator ()::__anonf674b4f30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/connector.hpp, строка 39 · function

```
boost::redis::detail::connect_op::operator ()::__anonf674b4f30102(system::error_code const&, auto const&)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает true
```

<a id="sym-1740621"></a>

## boost::redis::detail::connector::set_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/connector.hpp, строка 55 · function

```
void boost::redis::detail::connector::set_config(config const & cfg)
```

Выполняет присваивание timeout_ из cfg.connect_timeout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–56

```
56 Записывает в timeout_ значение cfg.connect_timeout
```

<a id="sym-1740622"></a>

## boost::redis::detail::connector::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/connector.hpp, строка 60 · function

```
auto boost::redis::detail::connector::async_connect(Stream & stream,asio::ip::tcp::resolver::results_type const & res,CompletionToken && token)
```

AST · строки 60–69

```
65 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(connect_op<connector, Stream>{this, &stream, &res}, token)
```

<a id="sym-1740623"></a>

## boost::redis::detail::connector::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/connector.hpp, строка 71 · function

```
auto const & boost::redis::detail::connector::endpoint() const
```

Границы Ctags · строки 71–71

```
71 Возвращает endpoint_
```

<a id="sym-1740624"></a>

## boost::redis::detail::ping_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/health_checker.hpp, строка 35 · function

```
void boost::redis::detail::ping_op::operator ()(Self & self,system::error_code ec={},std::size_t=0)
```

AST с фрагментами · строки 35–73

```
37 Вызывает BOOST_ASIO_CORO_REENTER (coro_)
37 Цикл — for (;;)
39   Если (checker_->ping_interval_ == std::chrono::seconds::zero())
40     Вызывает logger_.trace("ping_op (1): timeout disabled.")
41     Объявляет — BOOST_ASIO_CORO_YIELD asio::post(std::move(self));
43     Вызывает self.complete({})
44     Завершает вызов без значения
47   Если (checker_->checker_has_exited_)
48     Вызывает logger_.trace("ping_op (2): checker has exited.")
49     Вызывает self.complete({})
50     Завершает вызов без значения
53   Объявляет — BOOST_ASIO_CORO_YIELD conn_->async_exec(checker_->req_, any_adapter(checker_->resp_), std::move(self));
55   Если (ec)
56     Вызывает logger_.trace("ping_op (3)", ec)
57     Вызывает checker_->wait_timer_.cancel()
58     Вызывает self.complete(ec)
59     Завершает вызов без значения
63   Вызывает checker_->ping_timer_.expires_after(checker_->ping_interval_)
65   Объявляет — BOOST_ASIO_CORO_YIELD checker_->ping_timer_.async_wait(std::move(self));
67   Если (ec)
68     Вызывает logger_.trace("ping_op (4)", ec)
69     Вызывает self.complete(ec)
70     Завершает вызов без значения
```

<a id="sym-1740625"></a>

## boost::redis::detail::check_timeout_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/health_checker.hpp, строка 85 · function

```
void boost::redis::detail::check_timeout_op::operator ()(Self & self,system::error_code ec={})
```

AST с фрагментами · строки 85–127

```
87 Вызывает BOOST_ASIO_CORO_REENTER (coro_)
87 Цикл — for (;;)
89   Если (checker_->ping_interval_ == std::chrono::seconds::zero())
90     Вызывает logger_.trace("check_timeout_op (1): timeout disabled.")
91     Объявляет — BOOST_ASIO_CORO_YIELD asio::post(std::move(self));
93     Вызывает self.complete({})
94     Завершает вызов без значения
97   Вызывает checker_->wait_timer_.expires_after(2 * checker_->ping_interval_)
99   Объявляет — BOOST_ASIO_CORO_YIELD checker_->wait_timer_.async_wait(std::move(self));
101   Если (ec)
102     Вызывает logger_.trace("check_timeout_op (2)", ec)
103     Вызывает self.complete(ec)
104     Завершает вызов без значения
107   Если (checker_->resp_.has_error())
109     Вызывает logger_.trace("check_timeout_op (3): Response error.")
110     Вызывает self.complete({})
111     Завершает вызов без значения
114   Если (checker_->resp_.value().empty())
115     Вызывает logger_.trace("check_timeout_op (4): pong timeout.")
116     Вызывает checker_->ping_timer_.cancel()
117     Вызывает conn_->cancel(operation::run)
118     Записывает в checker_->checker_has_exited_ значение true
119     Вызывает self.complete(error::pong_timeout)
120     Завершает вызов без значения
123   Если (checker_->resp_.has_value())
124     Вызывает checker_->resp_.value().clear()
```

<a id="sym-1740626"></a>

## boost::redis::detail::health_checker::health_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/health_checker.hpp, строка 140 · function

```
boost::redis::detail::health_checker::health_checker(Executor ex)
```

AST · строки 140–145

```
141 Инициализирует — : ping_timer_{ex} , wait_timer_{ex}
144 Вызывает req_.push("PING", "Boost.Redis")
```

<a id="sym-1740627"></a>

## boost::redis::detail::health_checker::set_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/health_checker.hpp, строка 147 · function

```
void boost::redis::detail::health_checker::set_config(config const & cfg)
```

AST · строки 147–152

```
149 Вызывает req_.clear()
150 Вызывает req_.push("PING", cfg.health_check_id)
151 Записывает в ping_interval_ значение cfg.health_check_interval
```

<a id="sym-1740628"></a>

## boost::redis::detail::health_checker::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/health_checker.hpp, строка 154 · function

```
void boost::redis::detail::health_checker::cancel()
```

AST · строки 154–158

```
156 Вызывает ping_timer_.cancel()
157 Вызывает wait_timer_.cancel()
```

<a id="sym-1740629"></a>

## boost::redis::detail::health_checker::async_ping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/health_checker.hpp, строка 161 · function

```
auto boost::redis::detail::health_checker::async_ping(Connection & conn,Logger l,CompletionToken token)
```

AST · строки 161–167

```
163 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(ping_op<health_checker, Connection, Logger>{this, &conn, l}, token, conn, ping_timer_)
```

<a id="sym-1740630"></a>

## boost::redis::detail::health_checker::async_check_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/health_checker.hpp, строка 170 · function

```
auto boost::redis::detail::health_checker::async_check_timeout(Connection & conn,Logger l,CompletionToken token)
```

AST · строки 170–177

```
172 Записывает в checker_has_exited_ значение false
173 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(check_timeout_op<health_checker, Connection, Logger>{this, &conn, l}, token, conn, wait_timer_)
```

<a id="sym-1740631"></a>

## boost::redis::detail::is_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/helper.hpp, строка 16 · function

```
auto boost::redis::detail::is_cancelled(T const & self)
```

AST · строки 16–19

```
18 Возвращает self.get_cancellation_state().cancelled() != asio::cancellation_type_t::none
```

<a id="sym-1740632"></a>

## boost::redis::detail::resolve_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resolver.hpp, строка 28 · function

```
void boost::redis::detail::resolve_op::operator ()(Self & self,system::error_code ec={} ,asio::ip::tcp::resolver::results_type res={})
```

AST с фрагментами · строки 28–48

```
32 Вложенное определение — BOOST_ASIO_CORO_REENTER (coro)
```

<a id="sym-1740633"></a>

## boost::redis::detail::resolver::resolver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resolver.hpp, строка 54 · function

```
boost::redis::detail::resolver::resolver(Executor ex)
```

AST · строки 54–54

```
54 Инициализирует — : resv_{ex}
54 Пустое тело функции.
```

<a id="sym-1740634"></a>

## boost::redis::detail::resolver::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resolver.hpp, строка 57 · function

```
auto boost::redis::detail::resolver::async_resolve(CompletionToken && token)
```

AST · строки 57–63

```
59 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(resolve_op<resolver>{this}, token, resv_)
```

<a id="sym-1740635"></a>

## boost::redis::detail::resolver::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resolver.hpp, строка 65 · function

```
void boost::redis::detail::resolver::cancel()
```

Передаёт управление resv_.cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–66

```
66 Вызывает resv_.cancel()
```

<a id="sym-1740636"></a>

## boost::redis::detail::resolver::results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resolver.hpp, строка 68 · function

```
auto const & boost::redis::detail::resolver::results() const
```

Границы Ctags · строки 68–69

```
69 Возвращает results_
```

<a id="sym-1740637"></a>

## boost::redis::detail::resolver::set_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resolver.hpp, строка 71 · function

```
void boost::redis::detail::resolver::set_config(config const & cfg)
```

AST · строки 71–75

```
73 Записывает в addr_ значение cfg.addr
74 Записывает в timeout_ значение cfg.resolve_timeout
```

<a id="sym-1740638"></a>

## boost::redis::detail::push_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resp3_handshaker.hpp, строка 26 · prototype

```
void boost::redis::detail::push_hello(config const & cfg,request & req)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740685)

<a id="sym-1740639"></a>

## boost::redis::detail::hello_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resp3_handshaker.hpp, строка 39 · function

```
void boost::redis::detail::hello_op::operator ()(Self & self,system::error_code ec={},std::size_t=0)
```

AST с фрагментами · строки 39–63

```
41 Вложенное определение — BOOST_ASIO_CORO_REENTER (coro_)
```

<a id="sym-1740640"></a>

## boost::redis::detail::resp3_handshaker::set_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resp3_handshaker.hpp, строка 69 · function

```
void boost::redis::detail::resp3_handshaker::set_config(config const & cfg)
```

Выполняет присваивание cfg_ из cfg. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–70

```
70 Записывает в cfg_ значение cfg
```

<a id="sym-1740641"></a>

## boost::redis::detail::resp3_handshaker::async_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resp3_handshaker.hpp, строка 73 · function

```
auto boost::redis::detail::resp3_handshaker::async_hello(Connection & conn,Logger l,CompletionToken token)
```

AST · строки 73–79

```
75 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(hello_op<resp3_handshaker, Connection, Logger>{this, &conn, l}, token, conn)
```

<a id="sym-1740642"></a>

## boost::redis::detail::resp3_handshaker::add_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resp3_handshaker.hpp, строка 84 · function

```
void boost::redis::detail::resp3_handshaker::add_hello()
```

AST · строки 84–90

```
86 Вызывает hello_req_.clear()
87 Если (hello_resp_.has_value())
88   Вызывает hello_resp_.value().clear()
89 Вызывает push_hello(cfg_, hello_req_)
```

<a id="sym-1740643"></a>

## boost::redis::detail::resp3_handshaker::has_error_in_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resp3_handshaker.hpp, строка 92 · function

```
bool boost::redis::detail::resp3_handshaker::has_error_in_response() const
```

AST · строки 92–107

```
94 Если (!hello_resp_.has_value())
95   Возвращает true
97 Объявляет — auto f = [](auto const& e) { switch (e.data_type) { case resp3::type::simple_error: case resp3::type::blob_error: return true; default: return false; } };
106 Возвращает std::any_of(std::cbegin(hello_resp_.value()), std::cend(hello_resp_.value()), f)
```

<a id="sym-1740644"></a>

## boost::redis::detail::resp3_handshaker::has_error_in_response::__anon3321718d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/resp3_handshaker.hpp, строка 98 · function

```
boost::redis::detail::resp3_handshaker::has_error_in_response::__anon3321718d0102(auto const& e)
```

Лямбда AST · строки 98–104

```
97 Захват лямбды — []
99 Выбор ветви — switch (e.data_type)
100   Ветка resp3::type::simple_error
101   Ветка resp3::type::blob_error
101     Возвращает true
102   Ветка default
102     Возвращает false
```

<a id="sym-1740645"></a>

## boost::redis::detail::push_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 33 · prototype

```
void boost::redis::detail::push_hello(config const & cfg,request & req)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740685)

<a id="sym-1740646"></a>

## boost::redis::detail::hello_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 46 · function

```
void boost::redis::detail::hello_op::operator ()(Self & self,system::error_code ec={},std::size_t=0)
```

AST с фрагментами · строки 46–70

```
48 Вложенное определение — BOOST_ASIO_CORO_REENTER (coro_)
```

<a id="sym-1740647"></a>

## boost::redis::detail::runner_op::runner_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 84 · function

```
boost::redis::detail::runner_op::runner_op(Runner * runner,Connection * conn,Logger l)
```

AST · строки 84–88

```
85 Инициализирует — : runner_{runner} , conn_{conn} , logger_{l}
88 Пустое тело функции.
```

<a id="sym-1740648"></a>

## boost::redis::detail::runner_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 91 · function

```
void boost::redis::detail::runner_op::operator ()(Self & self,order_t order={} ,system::error_code ec0={} ,system::error_code ec1={} ,system::error_code ec2={} ,system::error_code ec3={} ,system::error_code ec4={})
```

AST с фрагментами · строки 91–200

```
99 Вызывает BOOST_ASIO_CORO_REENTER (coro_)
99 Цикл — for (;;)
101   Объявляет — BOOST_ASIO_CORO_YIELD conn_->resv_.async_resolve(asio::prepend(std::move(self), order_t {}));
104   Вызывает logger_.on_resolve(ec0, conn_->resv_.results())
106   Если (ec0)
107     Вызывает self.complete(ec0)
108     Завершает вызов без значения
111   Объявляет — BOOST_ASIO_CORO_YIELD conn_->ctor_.async_connect( conn_->next_layer().next_layer(), conn_->resv_.results(), asio::prepend(std::move(self), order_t {}));
117   Вызывает logger_.on_connect(ec0, conn_->ctor_.endpoint())
119   Если (ec0)
120     Вызывает self.complete(ec0)
121     Завершает вызов без значения
124   Если (conn_->use_ssl())
125     Объявляет — BOOST_ASIO_CORO_YIELD conn_->next_layer().async_handshake( asio::ssl::stream_base::client, asio::prepend( asio::cancel_after( runner_->cfg_.ssl_handshake_timeout, std::move(self) ), order_t {} ) );
137     Вызывает logger_.on_ssl_handshake(ec0)
139     Если (ec0)
140       Вызывает self.complete(ec0)
141       Завершает вызов без значения
145   Вызывает conn_->reset()
150   Объявляет — BOOST_ASIO_CORO_YIELD asio::experimental::make_parallel_group( [this](auto token) { return runner_->async_hello(*conn_, logger_, token); }, [this](auto token) { return conn_->health_checker_.async_ping(*conn_, logger_, token); }, [this](auto token) { return conn_->health_checker_.async_check_timeout(*conn_, logger_, token);}, [this](auto token) { return conn_->reader(logger_, token);}, [this](auto token) { return conn_->writer(logger_, token);} ).async_wait( asio::experimental::wait_for_one_error(), std::move(self));
161   Если (order[0] == 0 && !!ec0)
162     Вызывает self.complete(ec0)
163     Завершает вызов без значения
166   Если (order[0] == 2 && ec2 == error::pong_timeout)
167     Вызывает self.complete(ec1)
168     Завершает вызов без значения
174   Вызывает conn_->cancel(operation::receive)
176   Если (!conn_->will_reconnect())
177     Вызывает conn_->cancel(operation::reconnection)
178     Вызывает self.complete(ec3)
179     Завершает вызов без значения
184   Вызывает conn_->writer_timer_.expires_after(conn_->cfg_.reconnect_wait_interval)
186   Объявляет — BOOST_ASIO_CORO_YIELD conn_->writer_timer_.async_wait(asio::prepend(std::move(self), order_t {}));
188   Если (ec0)
189     Вызывает self.complete(ec0)
190     Завершает вызов без значения
193   Если (!conn_->will_reconnect())
194     Вызывает self.complete(asio::error::operation_aborted)
195     Завершает вызов без значения
198   Вызывает conn_->reset_stream()
```

<a id="sym-1740649"></a>

## boost::redis::detail::runner_op::operator ()::__anon91dda9c20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 152 · function

```
boost::redis::detail::runner_op::operator ()::__anon91dda9c20102(auto token)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [this]
152 Возвращает runner_->async_hello(*conn_, logger_, token)
```

<a id="sym-1740650"></a>

## boost::redis::detail::runner_op::operator ()::__anon91dda9c20202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 153 · function

```
boost::redis::detail::runner_op::operator ()::__anon91dda9c20202(auto token)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Возвращает conn_->health_checker_.async_ping(*conn_, logger_, token)
```

<a id="sym-1740651"></a>

## boost::redis::detail::runner_op::operator ()::__anon91dda9c20302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 154 · function

```
boost::redis::detail::runner_op::operator ()::__anon91dda9c20302(auto token)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [this]
154 Возвращает conn_->health_checker_.async_check_timeout(*conn_, logger_, token)
```

<a id="sym-1740652"></a>

## boost::redis::detail::runner_op::operator ()::__anon91dda9c20402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 155 · function

```
boost::redis::detail::runner_op::operator ()::__anon91dda9c20402(auto token)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Возвращает conn_->reader(logger_, token)
```

<a id="sym-1740653"></a>

## boost::redis::detail::runner_op::operator ()::__anon91dda9c20502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 156 · function

```
boost::redis::detail::runner_op::operator ()::__anon91dda9c20502(auto token)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [this]
156 Возвращает conn_->writer(logger_, token)
```

<a id="sym-1740654"></a>

## boost::redis::detail::runner::runner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 206 · function

```
boost::redis::detail::runner::runner(Executor ex,config cfg)
```

AST · строки 206–208

```
207 Инициализирует — : cfg_{cfg}
208 Пустое тело функции.
```

<a id="sym-1740655"></a>

## boost::redis::detail::runner::set_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 210 · function

```
void boost::redis::detail::runner::set_config(config const & cfg)
```

Выполняет присваивание cfg_ из cfg. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в cfg_ значение cfg
```

<a id="sym-1740656"></a>

## boost::redis::detail::runner::async_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 216 · function

```
auto boost::redis::detail::runner::async_run(Connection & conn,Logger l,CompletionToken token)
```

AST · строки 216–222

```
218 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(runner_op<runner, Connection, Logger>{this, &conn, l}, token, conn)
```

<a id="sym-1740657"></a>

## boost::redis::detail::runner::async_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 230 · function

```
auto boost::redis::detail::runner::async_hello(Connection & conn,Logger l,CompletionToken token)
```

AST · строки 230–236

```
232 Возвращает asio::async_compose < CompletionToken , void(system::error_code) >(hello_op<runner, Connection, Logger>{this, &conn, l}, token, conn)
```

<a id="sym-1740658"></a>

## boost::redis::detail::runner::add_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 238 · function

```
void boost::redis::detail::runner::add_hello()
```

AST · строки 238–244

```
240 Вызывает hello_req_.clear()
241 Если (hello_resp_.has_value())
242   Вызывает hello_resp_.value().clear()
243 Вызывает push_hello(cfg_, hello_req_)
```

<a id="sym-1740659"></a>

## boost::redis::detail::runner::has_error_in_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 246 · function

```
bool boost::redis::detail::runner::has_error_in_response() const
```

AST · строки 246–261

```
248 Если (!hello_resp_.has_value())
249   Возвращает true
251 Объявляет — auto f = [](auto const& e) { switch (e.data_type) { case resp3::type::simple_error: case resp3::type::blob_error: return true; default: return false; } };
260 Возвращает std::any_of(std::cbegin(hello_resp_.value()), std::cend(hello_resp_.value()), f)
```

<a id="sym-1740660"></a>

## boost::redis::detail::runner::has_error_in_response::__anon91dda9c20602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/runner.hpp, строка 252 · function

```
boost::redis::detail::runner::has_error_in_response::__anon91dda9c20602(auto const& e)
```

Лямбда AST · строки 252–258

```
251 Захват лямбды — []
253 Выбор ветви — switch (e.data_type)
254   Ветка resp3::type::simple_error
255   Ветка resp3::type::blob_error
255     Возвращает true
256   Ветка default
256     Возвращает false
```

<a id="sym-1740661"></a>

## boost::redis::detail::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/write.hpp, строка 22 · function

```
auto boost::redis::detail::write(SyncWriteStream & stream,request const & req)
```

AST · строки 22–25

```
24 Возвращает asio::write(stream, asio::buffer(req.payload()))
```

<a id="sym-1740662"></a>

## boost::redis::detail::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/write.hpp, строка 28 · function

```
auto boost::redis::detail::write(SyncWriteStream & stream,request const & req,system::error_code & ec)
```

AST · строки 28–31

```
30 Возвращает asio::write(stream, asio::buffer(req.payload()), ec)
```

<a id="sym-1740663"></a>

## boost::redis::detail::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/detail/write.hpp, строка 44 · function

```
auto boost::redis::detail::async_write(AsyncWriteStream & stream,request const & req,CompletionToken && token=asio::default_completion_token_t<typename AsyncWriteStream::executor_type>{})
```

AST · строки 44–51

```
50 Возвращает asio::async_write(stream, asio::buffer(req.payload()), token)
```

<a id="sym-1740664"></a>

## boost::redis::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/error.hpp, строка 94 · prototype

```
system::error_code boost::redis::make_error_code(error e)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740674)

Комментарий исходника

```
\internal
 \brief Creates a error_code object from an error.
 \param e Error code.
 \ingroup any
```

<a id="sym-1740665"></a>

## boost::redis::connection::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/connection.ipp, строка 12 · function

```
boost::redis::connection::connection(executor_type ex,asio::ssl::context ctx,std::size_t max_read_size)
```

AST · строки 12–17

```
16 Инициализирует — : impl_{ex, std::move(ctx), max_read_size}
17 Пустое тело функции.
```

<a id="sym-1740666"></a>

## boost::redis::connection::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/connection.ipp, строка 19 · function

```
boost::redis::connection::connection(asio::io_context & ioc,asio::ssl::context ctx,std::size_t max_read_size)
```

AST · строки 19–24

```
23 Инициализирует — : impl_{ioc.get_executor(), std::move(ctx), max_read_size}
24 Пустое тело функции.
```

<a id="sym-1740667"></a>

## boost::redis::connection::async_run_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/connection.ipp, строка 27 · function

```
void boost::redis::connection::async_run_impl(config const & cfg,logger l,asio::any_completion_handler<void (boost::system::error_code)> token)
```

AST · строки 27–33

```
32 Вызывает impl_.async_run(cfg, l, std::move(token))
```

<a id="sym-1740668"></a>

## boost::redis::connection::async_exec_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/connection.ipp, строка 36 · function

```
void boost::redis::connection::async_exec_impl(request const & req,any_adapter && adapter,asio::any_completion_handler<void (boost::system::error_code,std::size_t)> token)
```

AST · строки 36–42

```
41 Вызывает impl_.async_exec(req, std::move(adapter), std::move(token))
```

<a id="sym-1740669"></a>

## boost::redis::connection::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/connection.ipp, строка 44 · function

```
void boost::redis::connection::cancel(operation op)
```

Передаёт управление impl_.cancel с аргументами op. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает impl_.cancel(op)
```

<a id="sym-1740670"></a>

## boost::redis::detail::error_category_impl::~error_category_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/error.ipp, строка 15 · prototype

```
boost::redis::detail::error_category_impl::~error_category_impl()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1740671"></a>

## boost::redis::detail::error_category_impl::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/error.ipp, строка 17 · function

```
auto boost::redis::detail::error_category_impl::name() const
```

AST · строки 17–20

```
19 Возвращает "boost.redis"
```

<a id="sym-1740672"></a>

## boost::redis::detail::error_category_impl::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/error.ipp, строка 22 · function

```
std::string override boost::redis::detail::error_category_impl::message(int ev) const
```

AST · строки 22–50

```
24 Выбор ветви — switch(static_cast<error>(ev))
25   Ветка error::invalid_data_type
25     Возвращает "Invalid resp3 type."
26   Ветка error::not_a_number
26     Возвращает "Can't convert string to number (maybe forgot to upgrade to RESP3?)."
27   Ветка error::exceeeds_max_nested_depth
27     Возвращает "Exceeds the maximum number of nested responses."
28   Ветка error::unexpected_bool_value
28     Возвращает "Unexpected bool value."
29   Ветка error::empty_field
29     Возвращает "Expected field value is empty."
30   Ветка error::expects_resp3_simple_type
30     Возвращает "Expects a resp3 simple type."
31   Ветка error::expects_resp3_aggregate
31     Возвращает "Expects resp3 aggregate."
32   Ветка error::expects_resp3_map
32     Возвращает "Expects resp3 map."
33   Ветка error::expects_resp3_set
33     Возвращает "Expects resp3 set."
34   Ветка error::nested_aggregate_not_supported
34     Возвращает "Nested aggregate not_supported."
35   Ветка error::resp3_simple_error
35     Возвращает "Got RESP3 simple-error."
36   Ветка error::resp3_blob_error
36     Возвращает "Got RESP3 blob-error."
37   Ветка error::incompatible_size
37     Возвращает "Aggregate container has incompatible size."
38   Ветка error::not_a_double
38     Возвращает "Not a double."
39   Ветка error::resp3_null
39     Возвращает "Got RESP3 null."
40   Ветка error::not_connected
40     Возвращает "Not connected."
41   Ветка error::resolve_timeout
41     Возвращает "Resolve timeout."
42   Ветка error::connect_timeout
42     Возвращает "Connect timeout."
43   Ветка error::pong_timeout
43     Возвращает "Pong timeout."
44   Ветка error::ssl_handshake_timeout
44     Возвращает "SSL handshake timeout."
45   Ветка error::sync_receive_push_failed
45     Возвращает "Can't receive server push synchronously without blocking."
46   Ветка error::incompatible_node_depth
46     Возвращает "Incompatible node depth."
47   Ветка error::resp3_hello
47     Возвращает "RESP3 handshake error (hello command)."
48   Ветка default
48     Вызывает BOOST_ASSERT(false)
48     Возвращает "Boost.Redis error."
```

<a id="sym-1740673"></a>

## boost::redis::detail::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/error.ipp, строка 53 · function

```
system::error_category const & boost::redis::detail::category()
```

AST · строки 53–57

```
55 Объявляет — static error_category_impl instance;
56 Возвращает instance
```

<a id="sym-1740674"></a>

## boost::redis::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/error.ipp, строка 61 · function

```
system::error_code boost::redis::make_error_code(error e)
```

AST · строки 61–64

```
63 Возвращает system::error_code{static_cast<int>(e), detail::category()}
```

<a id="sym-1740675"></a>

## boost::redis::logger::write_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/logger.ipp, строка 15 · function

```
void boost::redis::logger::write_prefix()
```

AST · строки 15–19

```
17 Если (!std::empty(prefix_))
18   Операция — std::clog << prefix_
```

<a id="sym-1740676"></a>

## boost::redis::logger::on_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/logger.ipp, строка 21 · function

```
void boost::redis::logger::on_resolve(system::error_code const & ec,asio::ip::tcp::resolver::results_type const & res)
```

AST · строки 21–45

```
23 Если (level_ < level::info)
24   Завершает вызов без значения
26 Вызывает write_prefix()
28 Операция — std::clog << "resolve results: "
30 Если (ec)
31   Операция — std::clog << ec.message() << std::endl
32 Иначе
33   Объявляет — auto begin = std::cbegin(res);
34   Объявляет — auto end = std::cend(res);
36   Если (begin == end)
37     Завершает вызов без значения
39   Операция — std::clog << begin->endpoint()
40   Цикл — for (auto iter = std::next(begin); iter != end; ++iter)
41     Операция — std::clog << ", " << iter->endpoint()
44 Операция — std::clog << std::endl
```

<a id="sym-1740677"></a>

## boost::redis::logger::on_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/logger.ipp, строка 47 · function

```
void boost::redis::logger::on_connect(system::error_code const & ec,asio::ip::tcp::endpoint const & ep)
```

AST · строки 47–62

```
49 Если (level_ < level::info)
50   Завершает вызов без значения
52 Вызывает write_prefix()
54 Операция — std::clog << "connected to "
56 Если (ec)
57   Операция — std::clog << ec.message() << std::endl
58 Иначе
59   Операция — std::clog << ep
61 Операция — std::clog << std::endl
```

<a id="sym-1740678"></a>

## boost::redis::logger::on_ssl_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/logger.ipp, строка 64 · function

```
void boost::redis::logger::on_ssl_handshake(system::error_code const & ec)
```

AST · строки 64–72

```
66 Если (level_ < level::info)
67   Завершает вызов без значения
69 Вызывает write_prefix()
71 Операция — std::clog << "SSL handshake: " << ec.message() << std::endl
```

<a id="sym-1740679"></a>

## boost::redis::logger::on_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/logger.ipp, строка 75 · function

```
void boost::redis::logger::on_write(system::error_code const & ec,std::string const & payload)
```

AST · строки 75–90

```
79 Если (level_ < level::info)
80   Завершает вызов без значения
82 Вызывает write_prefix()
84 Если (ec)
85   Операция — std::clog << "writer_op: " << ec.message()
86 Иначе
87   Операция — std::clog << "writer_op: " << std::size(payload) << " bytes written."
89 Операция — std::clog << std::endl
```

<a id="sym-1740680"></a>

## boost::redis::logger::on_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/logger.ipp, строка 92 · function

```
void boost::redis::logger::on_read(system::error_code const & ec,std::size_t n)
```

AST · строки 92–105

```
94 Если (level_ < level::info)
95   Завершает вызов без значения
97 Вызывает write_prefix()
99 Если (ec)
100   Операция — std::clog << "reader_op: " << ec.message()
101 Иначе
102   Операция — std::clog << "reader_op: " << n << " bytes read."
104 Операция — std::clog << std::endl
```

<a id="sym-1740681"></a>

## boost::redis::logger::on_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/logger.ipp, строка 108 · function

```
void boost::redis::logger::on_hello(system::error_code const & ec,generic_response const & resp)
```

AST · строки 108–126

```
112 Если (level_ < level::info)
113   Завершает вызов без значения
115 Вызывает write_prefix()
117 Если (ec)
118   Операция — std::clog << "hello_op: " << ec.message()
119   Если (resp.has_error())
120     Операция — std::clog << " (" << resp.error().diagnostic << ")"
121 Иначе
122   Операция — std::clog << "hello_op: Success"
125 Операция — std::clog << std::endl
```

<a id="sym-1740682"></a>

## boost::redis::logger::trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/logger.ipp, строка 128 · function

```
void boost::redis::logger::trace(std::string_view message)
```

AST · строки 128–136

```
130 Если (level_ < level::debug)
131   Завершает вызов без значения
133 Вызывает write_prefix()
135 Операция — std::clog << message << std::endl
```

<a id="sym-1740683"></a>

## boost::redis::logger::trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/logger.ipp, строка 138 · function

```
void boost::redis::logger::trace(std::string_view op,system::error_code const & ec)
```

AST · строки 138–146

```
140 Если (level_ < level::debug)
141   Завершает вызов без значения
143 Вызывает write_prefix()
145 Операция — std::clog << op << ": " << ec.message() << std::endl
```

<a id="sym-1740684"></a>

## boost::redis::detail::has_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/request.ipp, строка 13 · function

```
bool boost::redis::detail::has_response(std::string_view cmd)
```

AST · строки 13–19

```
15 Если (cmd == "SUBSCRIBE")
15   Возвращает true
16 Если (cmd == "PSUBSCRIBE")
16   Возвращает true
17 Если (cmd == "UNSUBSCRIBE")
17   Возвращает true
18 Возвращает false
```

<a id="sym-1740685"></a>

## boost::redis::detail::push_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/resp3_handshaker.ipp, строка 12 · function

```
void boost::redis::detail::push_hello(config const & cfg,request & req)
```

AST · строки 12–25

```
14 Если (!cfg.username.empty() && !cfg.password.empty() && !cfg.clientname.empty())
15   Вызывает req.push("HELLO", "3", "AUTH", cfg.username, cfg.password, "SETNAME", cfg.clientname)
16 Иначе
16   Если (cfg.password.empty() && cfg.clientname.empty())
17     Вызывает req.push("HELLO", "3")
18   Иначе
18     Если (cfg.clientname.empty())
19       Вызывает req.push("HELLO", "3", "AUTH", cfg.username, cfg.password)
20     Иначе
21       Вызывает req.push("HELLO", "3", "SETNAME", cfg.clientname)
23 Если (cfg.database_index && cfg.database_index.value() != 0)
24   Вызывает req.push("SELECT", cfg.database_index.value())
```

<a id="sym-1740686"></a>

## boost::redis::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/response.ipp, строка 14 · function

```
void boost::redis::consume_one(generic_response & r,system::error_code & ec)
```

AST · строки 14–38

```
16 Если (r.has_error())
17   Завершает вызов без значения
19 Если (std::empty(r.value()))
20   Завершает вызов без значения
22 Объявляет — auto const depth = r.value().front().depth;
27 Если (depth != 0)
28   Записывает в ec значение error::incompatible_node_depth
29   Завершает вызов без значения
32 Объявляет — auto f = [depth](auto const& e) { return e.depth == depth; };
35 Объявляет — auto match = std::find_if(std::next(std::cbegin(r.value())), std::cend(r.value()), f);
37 Вызывает r.value().erase(std::cbegin(r.value()), match)
```

<a id="sym-1740687"></a>

## boost::redis::consume_one::__anone5c279f70102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/response.ipp, строка 33 · function

```
boost::redis::consume_one::__anone5c279f70102(auto const& e)
```

Лямбда AST · строки 33–33

```
32 Захват лямбды — [depth]
33 Возвращает e.depth == depth
```

<a id="sym-1740688"></a>

## boost::redis::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/impl/response.ipp, строка 40 · function

```
void boost::redis::consume_one(generic_response & r)
```

AST · строки 40–46

```
42 Объявляет — system::error_code ec;
43 Вызывает consume_one(r, ec)
44 Если (ec)
45   Выбрасывает исключение — throw system::system_error(ec);
```

<a id="sym-1740689"></a>

## boost::redis::logger::logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 67 · function

```
boost::redis::logger::logger(level l=level::debug)
```

AST · строки 67–69

```
68 Инициализирует — : level_{l}
69 Пустое тело функции.
```

<a id="sym-1740690"></a>

## boost::redis::logger::on_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 77 · prototype

```
void boost::redis::logger::on_resolve(system::error_code const & ec,asio::ip::tcp::resolver::results_type const & res)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740676)

Комментарий исходника

```
@brief Called when the resolve operation completes.
 @ingroup high-level-api

 @param ec Error returned by the resolve operation.
 @param res Resolve results.
```

<a id="sym-1740691"></a>

## boost::redis::logger::on_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 85 · prototype

```
void boost::redis::logger::on_connect(system::error_code const & ec,asio::ip::tcp::endpoint const & ep)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740677)

Комментарий исходника

```
@brief Called when the connect operation completes.
 @ingroup high-level-api

 @param ec Error returned by the connect operation.
 @param ep Endpoint to which the connection connected.
```

<a id="sym-1740692"></a>

## boost::redis::logger::on_ssl_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 92 · prototype

```
void boost::redis::logger::on_ssl_handshake(system::error_code const & ec)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740678)

Комментарий исходника

```
@brief Called when the ssl handshake operation completes.
 @ingroup high-level-api

 @param ec Error returned by the handshake operation.
```

<a id="sym-1740693"></a>

## boost::redis::logger::on_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 100 · prototype

```
void boost::redis::logger::on_write(system::error_code const & ec,std::string const & payload)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740679)

Комментарий исходника

```
@brief Called when the write operation completes.
 @ingroup high-level-api

 @param ec Error code returned by the write operation.
 @param payload The payload written to the socket.
```

<a id="sym-1740694"></a>

## boost::redis::logger::on_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 108 · prototype

```
void boost::redis::logger::on_read(system::error_code const & ec,std::size_t n)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740680)

Комментарий исходника

```
@brief Called when the read operation completes.
 @ingroup high-level-api

 @param ec Error code returned by the read operation.
 @param n Number of bytes read.
```

<a id="sym-1740695"></a>

## boost::redis::logger::on_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 116 · prototype

```
void boost::redis::logger::on_hello(system::error_code const & ec,generic_response const & resp)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740681)

Комментарий исходника

```
@brief Called when the `HELLO` request completes.
 @ingroup high-level-api

 @param ec Error code returned by the async_exec operation.
 @param resp Response sent by the Redis server.
```

<a id="sym-1740696"></a>

## boost::redis::logger::set_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 123 · function

```
void boost::redis::logger::set_prefix(std::string_view prefix)
```

Выполняет присваивание prefix_ из prefix. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в prefix_ значение prefix
```

<a id="sym-1740697"></a>

## boost::redis::logger::trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 128 · prototype

```
void boost::redis::logger::trace(std::string_view message)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740682)

<a id="sym-1740698"></a>

## boost::redis::logger::trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 129 · prototype

```
void boost::redis::logger::trace(std::string_view op,system::error_code const & ec)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740683)

<a id="sym-1740699"></a>

## boost::redis::logger::write_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/logger.hpp, строка 132 · prototype

```
void boost::redis::logger::write_prefix()
```

[Разбор связанной реализации](symbols-1741.md#sym-1740675)

<a id="sym-1740700"></a>

## boost::redis::detail::has_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 23 · prototype

```
bool boost::redis::detail::has_response(std::string_view cmd)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740684)

<a id="sym-1740701"></a>

## boost::redis::request::request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 84 · function

```
boost::redis::request::request(config cfg=config{true, false, true, true})
```

AST · строки 84–85

```
85 Инициализирует — : cfg_{cfg}
85 Пустое тело функции.
```

<a id="sym-1740702"></a>

## boost::redis::request::get_expected_responses

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 88 · function

```
auto boost::redis::request::get_expected_responses() const
```

AST · строки 88–89

```
89 Возвращает expected_responses_
```

<a id="sym-1740703"></a>

## boost::redis::request::get_commands

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 92 · function

```
auto boost::redis::request::get_commands() const
```

AST · строки 92–93

```
93 Возвращает commands_
```

<a id="sym-1740704"></a>

## boost::redis::request::payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 95 · function

```
auto boost::redis::request::payload() const
```

AST · строки 95–96

```
96 Возвращает payload_
```

<a id="sym-1740705"></a>

## boost::redis::request::has_hello_priority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 98 · function

```
auto boost::redis::request::has_hello_priority() const
```

AST · строки 98–99

```
99 Возвращает has_hello_priority_
```

<a id="sym-1740706"></a>

## boost::redis::request::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 102 · function

```
void boost::redis::request::clear()
```

AST · строки 102–108

```
104 Вызывает payload_.clear()
105 Записывает в commands_ значение 0
106 Записывает в expected_responses_ значение 0
107 Записывает в has_hello_priority_ значение false
```

<a id="sym-1740707"></a>

## boost::redis::request::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 111 · function

```
void boost::redis::request::reserve(std::size_t new_cap=0)
```

Передаёт управление payload_.reserve с аргументами new_cap. Сам вызов записан как отдельная инструкция.

AST · строки 111–112

```
112 Вызывает payload_.reserve(new_cap)
```

<a id="sym-1740708"></a>

## boost::redis::request::get_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 115 · function

```
auto boost::redis::request::get_config() const
```

AST · строки 115–115

```
115 Возвращает cfg_
```

<a id="sym-1740709"></a>

## boost::redis::request::get_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 118 · function

```
auto boost::redis::request::get_config()
```

AST · строки 118–118

```
118 Возвращает cfg_
```

<a id="sym-1740710"></a>

## boost::redis::request::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 146 · function

```
void boost::redis::request::push(std::string_view cmd,Ts const &...args)
```

AST · строки 146–154

```
148 Объявляет — auto constexpr pack_size = sizeof...(Ts);
149 Вызывает resp3::add_header(payload_, resp3::type::array, 1 + pack_size)
150 Вызывает resp3::add_bulk(payload_, cmd)
151 Вызывает resp3::add_bulk(payload_, std::tie(std::forward<Ts const&>(args)...))
153 Вызывает check_cmd(cmd)
```

<a id="sym-1740711"></a>

## boost::redis::request::push_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 189 · function

```
void boost::redis::request::push_range(std::string_view const & cmd,std::string_view const & key,ForwardIterator begin,ForwardIterator end,typename std::iterator_traits<ForwardIterator>::value_type * =nullptr)
```

AST · строки 189–211

```
196 Операция — using value_type = typename std::iterator_traits<ForwardIterator>::value_type;
198 Если (begin == end)
199   Завершает вызов без значения
201 Объявляет — auto constexpr size = resp3::bulk_counter<value_type>::size;
202 Объявляет — auto const distance = std::distance(begin, end);
203 Вызывает resp3::add_header(payload_, resp3::type::array, 2 + size * distance)
204 Вызывает resp3::add_bulk(payload_, cmd)
205 Вызывает resp3::add_bulk(payload_, key)
207 Цикл — for (; begin != end; ++begin)
208   Вызывает resp3::add_bulk(payload_, *begin)
210 Вызывает check_cmd(cmd)
```

<a id="sym-1740712"></a>

## boost::redis::request::push_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 242 · function

```
void boost::redis::request::push_range(std::string_view const & cmd,ForwardIterator begin,ForwardIterator end,typename std::iterator_traits<ForwardIterator>::value_type * =nullptr)
```

AST · строки 242–262

```
248 Операция — using value_type = typename std::iterator_traits<ForwardIterator>::value_type;
250 Если (begin == end)
251   Завершает вызов без значения
253 Объявляет — auto constexpr size = resp3::bulk_counter<value_type>::size;
254 Объявляет — auto const distance = std::distance(begin, end);
255 Вызывает resp3::add_header(payload_, resp3::type::array, 1 + size * distance)
256 Вызывает resp3::add_bulk(payload_, cmd)
258 Цикл — for (; begin != end; ++begin)
259   Вызывает resp3::add_bulk(payload_, *begin)
261 Вызывает check_cmd(cmd)
```

<a id="sym-1740713"></a>

## boost::redis::request::push_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 276 · function

```
void boost::redis::request::push_range(std::string_view const & cmd,std::string_view const & key,Range const & range,decltype(std::begin (range)) * =nullptr)
```

AST · строки 276–285

```
282 Объявляет — using std::begin;
283 Объявляет — using std::end;
284 Вызывает push_range(cmd, key, begin(range), end(range))
```

<a id="sym-1740714"></a>

## boost::redis::request::push_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 298 · function

```
void boost::redis::request::push_range(std::string_view cmd,Range const & range,decltype(std::cbegin (range)) * =nullptr)
```

AST · строки 298–306

```
303 Объявляет — using std::cbegin;
304 Объявляет — using std::cend;
305 Вызывает push_range(cmd, cbegin(range), cend(range))
```

<a id="sym-1740715"></a>

## boost::redis::request::check_cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/request.hpp, строка 309 · function

```
void boost::redis::request::check_cmd(std::string_view cmd)
```

AST · строки 309–318

```
311 Операция — ++commands_
313 Если (!detail::has_response(cmd))
314   Операция — ++expected_responses_
316 Если (cmd == "HELLO")
317   Записывает в has_hello_priority_ значение cfg_.hello_with_priority
```

<a id="sym-1740716"></a>

## boost::redis::resp3::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/parser.ipp, строка 16 · function

```
void boost::redis::resp3::to_int(std::size_t & i,std::string_view sv,system::error_code & ec)
```

AST · строки 16–21

```
18 Объявляет — auto const res = std::from_chars(sv.data(), sv.data() + std::size(sv), i);
19 Если (res.ec != std::errc())
20   Записывает в ec значение error::not_a_number
```

<a id="sym-1740717"></a>

## boost::redis::resp3::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/parser.ipp, строка 23 · function

```
boost::redis::resp3::parser::parser()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает reset()
```

<a id="sym-1740718"></a>

## boost::redis::resp3::parser::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/parser.ipp, строка 28 · function

```
void boost::redis::resp3::parser::reset()
```

AST · строки 28–36

```
30 Записывает в depth_ значение 0
31 Записывает в sizes_ значение {{1}}
32 Записывает в bulk_length_ значение (std::numeric_limits<std::size_t>::max)()
33 Записывает в bulk_ значение type::invalid
34 Записывает в consumed_ значение 0
35 Записывает в sizes_[0] значение 2
```

<a id="sym-1740719"></a>

## boost::redis::resp3::parser::get_suggested_buffer_growth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/parser.ipp, строка 39 · function

```
std::size_t boost::redis::resp3::parser::get_suggested_buffer_growth(std::size_t hint) const
```

AST · строки 39–48

```
41 Если (!bulk_expected())
42   Возвращает hint
44 Если (hint < bulk_length_ + 2)
45   Возвращает bulk_length_ + 2
47 Возвращает hint
```

<a id="sym-1740720"></a>

## boost::redis::resp3::parser::get_consumed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/parser.ipp, строка 51 · function

```
std::size_t boost::redis::resp3::parser::get_consumed() const
```

AST · строки 51–54

```
53 Возвращает consumed_
```

<a id="sym-1740721"></a>

## boost::redis::resp3::parser::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/parser.ipp, строка 57 · function

```
bool boost::redis::resp3::parser::done() const
```

AST · строки 57–60

```
59 Возвращает depth_ == 0 && bulk_ == type::invalid && consumed_ != 0
```

<a id="sym-1740722"></a>

## boost::redis::resp3::parser::commit_elem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/parser.ipp, строка 63 · function

```
void boost::redis::resp3::parser::commit_elem()
```

AST · строки 63–70

```
65 Операция — --sizes_[depth_]
66 Цикл с условием — while (sizes_[depth_] == 0)
67   Операция — --depth_
68   Операция — --sizes_[depth_]
```

<a id="sym-1740723"></a>

## boost::redis::resp3::parser::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/parser.ipp, строка 73 · function

```
auto boost::redis::resp3::parser::consume(std::string_view view,system::error_code & ec)
```

AST · строки 73–109

```
75 Выбор ветви — switch (bulk_)
76   Ветка type::invalid
78     Объявляет — auto const pos = view.find(sep, consumed_);
79     Если (pos == std::string::npos)
80       Возвращает {}
82     Объявляет — auto const t = to_type(view.at(consumed_));
83     Объявляет — auto const content = view.substr(consumed_ + 1, pos - 1 - consumed_);
84     Объявляет — auto const ret = consume_impl(t, content, ec);
85     Если (ec)
86       Возвращает {}
88     Записывает в consumed_ значение pos + 2
89     Если (!bulk_expected())
90       Возвращает ret
92     Операция — [[fallthrough]];
94   Ветка default
96     Объявляет — auto const span = bulk_length_ + 2;
97     Если ((std::size(view) - consumed_) < span)
98       Возвращает {}
100     Объявляет — auto const bulk_view = view.substr(consumed_, bulk_length_);
101     Объявляет — node_type const ret = {bulk_, 1, depth_, bulk_view};
102     Записывает в bulk_ значение type::invalid
103     Вызывает commit_elem()
105     Обновляет consumed_ операцией += с span
106     Возвращает ret
```

<a id="sym-1740724"></a>

## boost::redis::resp3::parser::consume_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/parser.ipp, строка 112 · function

```
parser::node_type boost::redis::resp3::parser::consume_impl(type t,std::string_view elem,system::error_code & ec)
```

AST · строки 112–219

```
117 Вызывает BOOST_ASSERT(!bulk_expected())
119 Объявляет — node_type ret;
120 Выбор ветви — switch (t)
121   Ветка type::streamed_string_part
123     Вызывает to_int(bulk_length_ , elem, ec)
124     Если (ec)
125       Возвращает {}
127     Если (bulk_length_ == 0)
128       Записывает в ret значение {type::streamed_string_part, 1, depth_, {}}
129       Записывает в sizes_[depth_] значение 1
130       Записывает в bulk_ значение type::invalid
131       Вызывает commit_elem()
132     Иначе
133       Записывает в bulk_ значение type::streamed_string_part
135     Выходит из ближайшего цикла или switch — break;
136   Ветка type::blob_error
137   Ветка type::verbatim_string
138   Ветка type::blob_string
140     Если (elem.at(0) == '?')
145       Записывает в sizes_[++depth_] значение (std::numeric_limits<std::size_t>::max)()
146       Записывает в ret значение {type::streamed_string, 0, depth_, {}}
147     Иначе
148       Вызывает to_int(bulk_length_ , elem , ec)
149       Если (ec)
150         Возвращает {}
152       Записывает в bulk_ значение t
154     Выходит из ближайшего цикла или switch — break;
155   Ветка type::boolean
157     Если (std::empty(elem))
158       Записывает в ec значение error::empty_field
159       Возвращает {}
162     Если (elem.at(0) != 'f' && elem.at(0) != 't')
163       Записывает в ec значение error::unexpected_bool_value
164       Возвращает {}
167     Записывает в ret значение {t, 1, depth_, elem}
168     Вызывает commit_elem()
169     Выходит из ближайшего цикла или switch — break;
170   Ветка type::doublean
171   Ветка type::big_number
172   Ветка type::number
174     Если (std::empty(elem))
175       Записывает в ec значение error::empty_field
176       Возвращает {}
178     Операция — [[fallthrough]];
179   Ветка type::simple_error
180   Ветка type::simple_string
181   Ветка type::null
183     Записывает в ret значение {t, 1, depth_, elem}
184     Вызывает commit_elem()
185     Выходит из ближайшего цикла или switch — break;
186   Ветка type::push
187   Ветка type::set
188   Ветка type::array
189   Ветка type::attribute
190   Ветка type::map
192     Объявляет — std::size_t l = -1;
193     Вызывает to_int(l, elem, ec)
194     Если (ec)
195       Возвращает {}
197     Записывает в ret значение {t, l, depth_, {}}
198     Если (l == 0)
199       Вызывает commit_elem()
200     Иначе
201       Если (depth_ == max_embedded_depth)
202         Записывает в ec значение error::exceeeds_max_nested_depth
203         Возвращает {}
206       Операция — ++depth_
208       Записывает в sizes_[depth_] значение l * element_multiplicity(t)
210     Выходит из ближайшего цикла или switch — break;
211   Ветка default
213     Записывает в ec значение error::invalid_data_type
214     Возвращает {}
218 Возвращает ret
```

<a id="sym-1740725"></a>

## boost::redis::resp3::boost_redis_to_bulk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/serialization.ipp, строка 12 · function

```
void boost::redis::resp3::boost_redis_to_bulk(std::string & payload,std::string_view data)
```

AST · строки 12–21

```
14 Объявляет — auto const str = std::to_string(data.size());
16 Обновляет payload операцией += с to_code(type::blob_string)
17 Вызывает payload.append(std::cbegin(str), std::cend(str))
18 Обновляет payload операцией += с parser::sep
19 Вызывает payload.append(std::cbegin(data), std::cend(data))
20 Обновляет payload операцией += с parser::sep
```

<a id="sym-1740726"></a>

## boost::redis::resp3::add_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/serialization.ipp, строка 23 · function

```
void boost::redis::resp3::add_header(std::string & payload,type t,std::size_t size)
```

AST · строки 23–30

```
25 Объявляет — auto const str = std::to_string(size);
27 Обновляет payload операцией += с to_code(t)
28 Вызывает payload.append(std::cbegin(str), std::cend(str))
29 Обновляет payload операцией += с parser::sep
```

<a id="sym-1740727"></a>

## boost::redis::resp3::add_blob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/serialization.ipp, строка 32 · function

```
void boost::redis::resp3::add_blob(std::string & payload,std::string_view blob)
```

AST · строки 32–36

```
34 Вызывает payload.append(std::cbegin(blob), std::cend(blob))
35 Обновляет payload операцией += с parser::sep
```

<a id="sym-1740728"></a>

## boost::redis::resp3::add_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/serialization.ipp, строка 38 · function

```
void boost::redis::resp3::add_separator(std::string & payload)
```

AST · строки 38–41

```
40 Обновляет payload операцией += с parser::sep
```

<a id="sym-1740729"></a>

## boost::redis::resp3::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/type.ipp, строка 12 · function

```
auto boost::redis::resp3::to_string(type t)
```

AST · строки 12–34

```
14 Выбор ветви — switch (t)
15   Ветка type::array
15     Возвращает "array"
16   Ветка type::push
16     Возвращает "push"
17   Ветка type::set
17     Возвращает "set"
18   Ветка type::map
18     Возвращает "map"
19   Ветка type::attribute
19     Возвращает "attribute"
20   Ветка type::simple_string
20     Возвращает "simple_string"
21   Ветка type::simple_error
21     Возвращает "simple_error"
22   Ветка type::number
22     Возвращает "number"
23   Ветка type::doublean
23     Возвращает "doublean"
24   Ветка type::boolean
24     Возвращает "boolean"
25   Ветка type::big_number
25     Возвращает "big_number"
26   Ветка type::null
26     Возвращает "null"
27   Ветка type::blob_error
27     Возвращает "blob_error"
28   Ветка type::verbatim_string
28     Возвращает "verbatim_string"
29   Ветка type::blob_string
29     Возвращает "blob_string"
30   Ветка type::streamed_string
30     Возвращает "streamed_string"
31   Ветка type::streamed_string_part
31     Возвращает "streamed_string_part"
32   Ветка default
32     Возвращает "invalid"
```

<a id="sym-1740730"></a>

## boost::redis::resp3::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/impl/type.ipp, строка 36 · function

```
std::ostream & boost::redis::resp3::operator <<(std::ostream & os,type t)
```

AST · строки 36–40

```
38 Операция — os << to_string(t)
39 Возвращает os
```

<a id="sym-1740731"></a>

## boost::redis::resp3::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/node.hpp, строка 49 · function

```
auto boost::redis::resp3::operator ==(basic_node<String> const & a,basic_node<String> const & b)
```

AST · строки 49–55

```
51 Возвращает a.aggregate_size == b.aggregate_size && a.depth == b.depth && a.data_type == b.data_type && a.value == b.value
```

<a id="sym-1740732"></a>

## boost::redis::resp3::parser::consume_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 49 · prototype

```
node_type boost::redis::resp3::parser::consume_impl(type t,std::string_view elem,system::error_code & ec)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740724)

Комментарий исходника

```
Returns the number of bytes that have been consumed.
```

<a id="sym-1740733"></a>

## boost::redis::resp3::parser::commit_elem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 51 · prototype

```
void boost::redis::resp3::parser::commit_elem()
```

[Разбор связанной реализации](symbols-1741.md#sym-1740722)

<a id="sym-1740734"></a>

## boost::redis::resp3::parser::bulk_expected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 56 · function

```
auto boost::redis::resp3::parser::bulk_expected() const
```

Результат определяет оператор != для левого операнда bulk_ и правого операнда type::invalid.

AST · строки 56–57

```
57 Возвращает bulk_ != type::invalid
```

<a id="sym-1740735"></a>

## boost::redis::resp3::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 60 · prototype

```
boost::redis::resp3::parser::parser()
```

[Разбор связанной реализации](symbols-1741.md#sym-1740717)

<a id="sym-1740736"></a>

## boost::redis::resp3::parser::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 64 · prototype

```
auto boost::redis::resp3::parser::done() const
```

Комментарий исходника

```
Returns true when the parser is done with the current message.
```

<a id="sym-1740737"></a>

## boost::redis::resp3::parser::get_suggested_buffer_growth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 66 · prototype

```
auto boost::redis::resp3::parser::get_suggested_buffer_growth(std::size_t hint) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1740738"></a>

## boost::redis::resp3::parser::get_consumed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 68 · prototype

```
auto boost::redis::resp3::parser::get_consumed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1740739"></a>

## boost::redis::resp3::parser::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 70 · prototype

```
auto boost::redis::resp3::parser::consume(std::string_view view,system::error_code & ec)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740723)

<a id="sym-1740740"></a>

## boost::redis::resp3::parser::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 72 · prototype

```
void boost::redis::resp3::parser::reset()
```

[Разбор связанной реализации](symbols-1741.md#sym-1740718)

<a id="sym-1740741"></a>

## boost::redis::resp3::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/parser.hpp, строка 80 · function

```
bool boost::redis::resp3::parse(resp3::parser & p,std::string_view const & msg,Adapter & adapter,system::error_code & ec)
```

AST · строки 80–100

```
86 Цикл с условием — while (!p.done())
87   Объявляет — auto const res = p.consume(msg, ec);
88   Если (ec)
89     Возвращает true
91   Если (!res)
92     Возвращает false
94   Вызывает adapter(res.value(), ec)
95   Если (ec)
96     Возвращает true
99 Возвращает true
```

<a id="sym-1740742"></a>

## boost::redis::resp3::boost_redis_to_bulk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 42 · prototype

```
void boost::redis::resp3::boost_redis_to_bulk(std::string & payload,std::string_view data)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740725)

Комментарий исходника

```
@brief Adds a bulk to the request.
 @relates boost::redis::request

 This function is useful in serialization of your own data
 structures in a request. For example

 @code
 void boost_redis_to_bulk(std::string& payload, mystruct const& obj)
 {
    auto const str = // Convert obj to a string.
    boost_redis_to_bulk(payload, str);
 }
 @endcode

 @param payload Storage on which data will be copied into.
 @param data Data that will be serialized and stored in `payload`.

 See more in @ref serialization.
```

<a id="sym-1740743"></a>

## boost::redis::resp3::boost_redis_to_bulk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 45 · function

```
void boost::redis::resp3::boost_redis_to_bulk(std::string & payload,T n)
```

AST · строки 45–49

```
47 Объявляет — auto const s = std::to_string(n);
48 Вызывает boost::redis::resp3::boost_redis_to_bulk(payload, std::string_view{s})
```

<a id="sym-1740744"></a>

## boost::redis::resp3::add_bulk_impl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 53 · function

```
void boost::redis::resp3::add_bulk_impl::add(std::string & payload,T const & from)
```

AST · строки 53–57

```
55 Объявляет — using namespace boost::redis::resp3;
56 Вызывает boost_redis_to_bulk(payload, from)
```

<a id="sym-1740745"></a>

## boost::redis::resp3::add_bulk_impl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 62 · function

```
void boost::redis::resp3::add_bulk_impl::add(std::string & payload,std::tuple<Ts...> const & t)
```

AST · строки 62–71

```
64 Объявляет — auto f = [&](auto const&... vs) { using namespace boost::redis::resp3; (boost_redis_to_bulk(payload, vs), ...); };
70 Вызывает std::apply(f, t)
```

<a id="sym-1740746"></a>

## boost::redis::resp3::add_bulk_impl::add::__anon6e9161a00102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 65 · function

```
boost::redis::resp3::add_bulk_impl::add::__anon6e9161a00102(auto const&... vs)
```

Лямбда AST · строки 65–68

```
64 Захват лямбды — [&]
66 Объявляет — using namespace boost::redis::resp3;
67 Операция — (boost_redis_to_bulk(payload, vs), ...)
```

<a id="sym-1740747"></a>

## boost::redis::resp3::add_bulk_impl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 76 · function

```
void boost::redis::resp3::add_bulk_impl::add(std::string & payload,std::pair<U,V> const & from)
```

AST · строки 76–81

```
78 Объявляет — using namespace boost::redis::resp3;
79 Вызывает boost_redis_to_bulk(payload, from.first)
80 Вызывает boost_redis_to_bulk(payload, from.second)
```

<a id="sym-1740748"></a>

## boost::redis::resp3::add_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 84 · prototype

```
void boost::redis::resp3::add_header(std::string & payload,type t,std::size_t size)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740726)

<a id="sym-1740749"></a>

## boost::redis::resp3::add_bulk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 87 · function

```
void boost::redis::resp3::add_bulk(std::string & payload,T const & data)
```

AST · строки 87–90

```
89 Вызывает add_bulk_impl<T>::add(payload, data)
```

<a id="sym-1740750"></a>

## boost::redis::resp3::add_blob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 105 · prototype

```
void boost::redis::resp3::add_blob(std::string & payload,std::string_view blob)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740727)

<a id="sym-1740751"></a>

## boost::redis::resp3::add_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 106 · prototype

```
void boost::redis::resp3::add_separator(std::string & payload)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740728)

<a id="sym-1740752"></a>

## boost::redis::resp3::detail::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 112 · function

```
void boost::redis::resp3::detail::deserialize(std::string_view const & data,Adapter adapter,system::error_code & ec)
```

AST · строки 112–128

```
114 Объявляет — parser parser;
115 Цикл с условием — while (!parser.done())
116   Объявляет — auto const res = parser.consume(data, ec);
117   Если (ec)
118     Завершает вызов без значения
120   Вызывает BOOST_ASSERT(res.has_value())
122   Вызывает adapter(res.value(), ec)
123   Если (ec)
124     Завершает вызов без значения
127 Вызывает BOOST_ASSERT(parser.get_consumed() == std::size(data))
```

<a id="sym-1740753"></a>

## boost::redis::resp3::detail::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/serialization.hpp, строка 131 · function

```
void boost::redis::resp3::detail::deserialize(std::string_view const & data,Adapter adapter)
```

AST · строки 131–138

```
133 Объявляет — system::error_code ec;
134 Вызывает deserialize(data, adapter, ec)
136 Если (ec)
137   Вызывает BOOST_THROW_EXCEPTION(system::system_error{ec})
```

<a id="sym-1740754"></a>

## boost::redis::resp3::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/type.hpp, строка 65 · prototype

```
auto boost::redis::resp3::to_string(type t)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740729)

Комментарий исходника

```
\brief Converts the data type to a string.
 \ingroup high-level-api
 \param t RESP3 type.
```

<a id="sym-1740755"></a>

## boost::redis::resp3::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/type.hpp, строка 72 · prototype

```
std::ostream & boost::redis::resp3::operator <<(std::ostream & os,type t)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740730)

Комментарий исходника

```
\brief Writes the type to the output stream.
 \ingroup high-level-api
 \param os Output stream.
 \param t RESP3 type.
```

<a id="sym-1740756"></a>

## boost::redis::resp3::is_aggregate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/type.hpp, строка 76 · function

```
auto boost::redis::resp3::is_aggregate(type t)
```

AST · строки 76–86

```
78 Выбор ветви — switch (t)
79   Ветка type::array
80   Ветка type::push
81   Ветка type::set
82   Ветка type::map
83   Ветка type::attribute
83     Возвращает true
84   Ветка default
84     Возвращает false
```

<a id="sym-1740757"></a>

## boost::redis::resp3::element_multiplicity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/type.hpp, строка 90 · function

```
auto boost::redis::resp3::element_multiplicity(type t)
```

AST · строки 90–97

```
92 Выбор ветви — switch (t)
93   Ветка type::map
94   Ветка type::attribute
94     Возвращает 2ULL
95   Ветка default
95     Возвращает 1ULL
```

<a id="sym-1740758"></a>

## boost::redis::resp3::to_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/type.hpp, строка 100 · function

```
auto boost::redis::resp3::to_code(type t)
```

AST · строки 100–122

```
102 Выбор ветви — switch (t)
103   Ветка type::blob_error
103     Возвращает '!'
104   Ветка type::verbatim_string
104     Возвращает '='
105   Ветка type::blob_string
105     Возвращает '$'
106   Ветка type::streamed_string_part
106     Возвращает ';'
107   Ветка type::simple_error
107     Возвращает '-'
108   Ветка type::number
108     Возвращает ':'
109   Ветка type::doublean
109     Возвращает ','
110   Ветка type::boolean
110     Возвращает '#'
111   Ветка type::big_number
111     Возвращает '('
112   Ветка type::simple_string
112     Возвращает '+'
113   Ветка type::null
113     Возвращает '_'
114   Ветка type::push
114     Возвращает '>'
115   Ветка type::set
115     Возвращает '~'
116   Ветка type::array
116     Возвращает '*'
117   Ветка type::attribute
117     Возвращает '|'
118   Ветка type::map
118     Возвращает '%'
120   Ветка default
120     Вызывает BOOST_ASSERT(false)
120     Возвращает ' '
```

<a id="sym-1740759"></a>

## boost::redis::resp3::to_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/resp3/type.hpp, строка 125 · function

```
auto boost::redis::resp3::to_type(char c)
```

AST · строки 125–146

```
127 Выбор ветви — switch (c)
128   Ветка '!'
128     Возвращает type::blob_error
129   Ветка '='
129     Возвращает type::verbatim_string
130   Ветка '$'
130     Возвращает type::blob_string
131   Ветка ';'
131     Возвращает type::streamed_string_part
132   Ветка '-'
132     Возвращает type::simple_error
133   Ветка ':'
133     Возвращает type::number
134   Ветка ','
134     Возвращает type::doublean
135   Ветка '#'
135     Возвращает type::boolean
136   Ветка '('
136     Возвращает type::big_number
137   Ветка '+'
137     Возвращает type::simple_string
138   Ветка '_'
138     Возвращает type::null
139   Ветка '>'
139     Возвращает type::push
140   Ветка '~'
140     Возвращает type::set
141   Ветка '*'
141     Возвращает type::array
142   Ветка '|'
142     Возвращает type::attribute
143   Ветка '%'
143     Возвращает type::map
144   Ветка default
144     Возвращает type::invalid
```

<a id="sym-1740760"></a>

## boost::redis::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/response.hpp, строка 73 · prototype

```
void boost::redis::consume_one(generic_response & r,system::error_code & ec)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740686)

Комментарий исходника

```
@brief Consume on response from a generic response

 This function rotates the elements so that the start of the next
 response becomes the new front element. For example the output of
 the following code

@code
request req;
req.push("PING", "one");
req.push("PING", "two");
req.push("PING", "three");

generic_response resp;
co_await conn->async_exec(req, resp, asio::deferred);

std::cout << "PING: " << resp.value().front().value << std::endl;
consume_one(resp);
std::cout << "PING: " << resp.value().front().value << std::endl;
consume_one(resp);
std::cout << "PING: " << resp.value().front().value << std::endl;
@endcode

is

@code
PING: one
PING: two
PING: three
@endcode

Given that this function rotates elements, it won't be very
efficient for responses with a large number of elements. It was
introduced mainly to deal with buffers server pushes as shown in
the cpp20_subscriber.cpp example. In the future queue-like
responses might be introduced to consume in O(1) operations.
```

<a id="sym-1740761"></a>

## boost::redis::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/redis/response.hpp, строка 76 · prototype

```
void boost::redis::consume_one(generic_response & r)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740688)

Комментарий исходника

```
Throwing overload of `consume_one`.
```

<a id="sym-1740762"></a>

## boost::char_architype::char_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 56 · prototype

```
boost::char_architype::char_architype()
```

Комментарий исходника

```
default constructable:
```

<a id="sym-1740763"></a>

## boost::char_architype::char_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 58 · prototype

```
boost::char_architype::char_architype(const char_architype &)
```

Комментарий исходника

```
copy constructable / assignable:
```

<a id="sym-1740764"></a>

## boost::char_architype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 59 · prototype

```
char_architype & boost::char_architype::operator =(const char_architype &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740765"></a>

## boost::char_architype::char_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 61 · prototype

```
boost::char_architype::char_architype(unsigned long val)
```

Комментарий исходника

```
constructable from an integral value:
```

<a id="sym-1740766"></a>

## boost::char_architype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 63 · prototype

```
bool boost::char_architype::operator ==(const char_architype &) const
```

Комментарий исходника

```
comparable:
```

<a id="sym-1740767"></a>

## boost::char_architype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 64 · prototype

```
bool boost::char_architype::operator !=(const char_architype &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1740768"></a>

## boost::char_architype::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 65 · prototype

```
bool boost::char_architype::operator <(const char_architype &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1740769"></a>

## boost::char_architype::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 66 · prototype

```
bool boost::char_architype::operator <=(const char_architype &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1740770"></a>

## boost::char_architype::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 67 · prototype

```
bool boost::char_architype::operator >=(const char_architype &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1740771"></a>

## boost::char_architype::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 68 · prototype

```
bool boost::char_architype::operator >(const char_architype &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1740772"></a>

## boost::char_architype::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 70 · prototype

```
boost::char_architype::operator long() const
```

Комментарий исходника

```
conversion to integral type:
```

<a id="sym-1740773"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 72 · function

```
long boost::hash_value(char_architype val)
```

AST · строки 72–73

```
73 Возвращает val
```

<a id="sym-1740774"></a>

## allocator_architype::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 108 · function

```
pointer allocator_architype::address(reference r)
```

Применяет унарный оператор & к r и возвращает результат.

AST · строки 108–108

```
108 Возвращает &r
```

<a id="sym-1740775"></a>

## allocator_architype::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 109 · function

```
const_pointer allocator_architype::address(const_reference r)
```

Применяет унарный оператор & к r и возвращает результат.

AST · строки 109–109

```
109 Возвращает &r
```

<a id="sym-1740776"></a>

## allocator_architype::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 110 · function

```
pointer allocator_architype::allocate(size_type n)
```

AST · строки 110–110

```
110 Возвращает static_cast<pointer>(std::malloc(n))
```

<a id="sym-1740777"></a>

## allocator_architype::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 111 · function

```
pointer allocator_architype::allocate(size_type n,pointer)
```

AST · строки 111–111

```
111 Возвращает static_cast<pointer>(std::malloc(n))
```

<a id="sym-1740778"></a>

## allocator_architype::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 112 · function

```
void allocator_architype::deallocate(pointer p,size_type)
```

Передаёт управление std::free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает std::free(p)
```

<a id="sym-1740779"></a>

## allocator_architype::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 113 · function

```
size_type allocator_architype::max_size() const
```

AST · строки 113–113

```
113 Возвращает UINT_MAX
```

<a id="sym-1740780"></a>

## allocator_architype::allocator_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 115 · function

```
allocator_architype::allocator_architype()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1740781"></a>

## allocator_architype::allocator_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 116 · function

```
allocator_architype::allocator_architype(const allocator_architype &)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1740782"></a>

## allocator_architype::allocator_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 119 · function

```
allocator_architype::allocator_architype(const allocator_architype<Other> &)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1740783"></a>

## allocator_architype::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 121 · function

```
void allocator_architype::construct(pointer p,const_reference r)
```

AST · строки 121–121

```
121 Операция — new (p)T(r)
```

<a id="sym-1740784"></a>

## allocator_architype::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 122 · function

```
void allocator_architype::destroy(pointer p)
```

AST · строки 122–122

```
122 Вызывает p->~T()
```

<a id="sym-1740785"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 126 · function

```
bool operator ==(const allocator_architype<T> &,const allocator_architype<T> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-1740786"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 128 · function

```
bool operator !=(const allocator_architype<T> &,const allocator_architype<T> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-1740787"></a>

## boost::regex_traits_architype::regex_traits_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 139 · function

```
boost::regex_traits_architype::regex_traits_architype()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1740788"></a>

## boost::regex_traits_architype::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 146 · function

```
std::size_t boost::regex_traits_architype::length(const char_type *)
```

AST · строки 146–146

```
146 Возвращает 0
```

<a id="sym-1740789"></a>

## boost::regex_traits_architype::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 148 · function

```
charT boost::regex_traits_architype::translate(charT) const
```

Возвращает результат charT без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает charT()
```

<a id="sym-1740790"></a>

## boost::regex_traits_architype::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 149 · function

```
charT boost::regex_traits_architype::translate_nocase(charT) const
```

AST · строки 149–149

```
149 Возвращает static_object<charT>::get()
```

<a id="sym-1740791"></a>

## boost::regex_traits_architype::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 152 · function

```
string_type boost::regex_traits_architype::transform(ForwardIterator,ForwardIterator) const
```

AST · строки 152–153

```
153 Возвращает static_object<string_type>::get()
```

<a id="sym-1740792"></a>

## boost::regex_traits_architype::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 155 · function

```
string_type boost::regex_traits_architype::transform_primary(ForwardIterator,ForwardIterator) const
```

AST · строки 155–156

```
156 Возвращает static_object<string_type>::get()
```

<a id="sym-1740793"></a>

## boost::regex_traits_architype::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 159 · function

```
char_class_type boost::regex_traits_architype::lookup_classname(ForwardIterator,ForwardIterator) const
```

AST · строки 159–160

```
160 Возвращает static_object<char_class_type>::get()
```

<a id="sym-1740794"></a>

## boost::regex_traits_architype::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 162 · function

```
string_type boost::regex_traits_architype::lookup_collatename(ForwardIterator,ForwardIterator) const
```

AST · строки 162–163

```
163 Возвращает static_object<string_type>::get()
```

<a id="sym-1740795"></a>

## boost::regex_traits_architype::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 165 · function

```
bool boost::regex_traits_architype::isctype(charT,char_class_type) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–166

```
166 Возвращает false
```

<a id="sym-1740796"></a>

## boost::regex_traits_architype::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 167 · function

```
int boost::regex_traits_architype::value(charT,int) const
```

AST · строки 167–168

```
168 Возвращает 0
```

<a id="sym-1740797"></a>

## boost::regex_traits_architype::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 170 · function

```
locale_type boost::regex_traits_architype::imbue(locale_type l)
```

AST · строки 170–171

```
171 Возвращает l
```

<a id="sym-1740798"></a>

## boost::regex_traits_architype::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 172 · function

```
locale_type boost::regex_traits_architype::getloc() const
```

AST · строки 172–173

```
173 Возвращает static_object<locale_type>::get()
```

<a id="sym-1740799"></a>

## boost::regex_traits_architype::regex_traits_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 177 · function

```
boost::regex_traits_architype::regex_traits_architype(const regex_traits_architype &)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-1740800"></a>

## boost::regex_traits_architype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 178 · function

```
regex_traits_architype & boost::regex_traits_architype::operator =(const regex_traits_architype &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 178–178

```
178 Возвращает *this
```

<a id="sym-1740801"></a>

## boost::BitmaskConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 193 · function

```
void boost::BitmaskConcept::constraints()
```

AST · строки 193–207

```
195 Вызывает function_requires<CopyConstructibleConcept<Bitmask> >()
196 Вызывает function_requires<AssignableConcept<Bitmask> >()
198 Записывает в m_mask1 значение m_mask2 | m_mask3
199 Записывает в m_mask1 значение m_mask2 & m_mask3
200 Записывает в m_mask1 значение m_mask2 ^ m_mask3
202 Записывает в m_mask1 значение ~m_mask2
204 Обновляет m_mask1 операцией |= с m_mask2
205 Обновляет m_mask1 операцией &= с m_mask2
206 Обновляет m_mask1 операцией ^= с m_mask2
```

<a id="sym-1740802"></a>

## boost::RegexTraitsConcept::RegexTraitsConcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 214 · prototype

```
boost::RegexTraitsConcept::RegexTraitsConcept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740803"></a>

## boost::RegexTraitsConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 222 · function

```
void boost::RegexTraitsConcept::constraints()
```

AST · строки 222–260

```
225 Вызывает function_requires<RandomAccessContainerConcept<string_type> >()
226 Вызывает function_requires<DefaultConstructibleConcept<locale_type> >()
227 Вызывает function_requires<CopyConstructibleConcept<locale_type> >()
228 Вызывает function_requires<AssignableConcept<locale_type> >()
229 Вызывает function_requires<BitmaskConcept<char_class_type> >()
231 Объявляет — std::size_t n = traits::length(m_pointer);
232 Вызывает ignore_unused_variable_warning(n)
234 Объявляет — char_type c = m_ctraits.translate(m_char);
235 Вызывает ignore_unused_variable_warning(c)
236 Записывает в c значение m_ctraits.translate_nocase(m_char)
239 Объявляет — string_type s1 = m_ctraits.transform(m_pointer, m_pointer);
240 Вызывает ignore_unused_variable_warning(s1)
242 Объявляет — string_type s2 = m_ctraits.transform_primary(m_pointer, m_pointer);
243 Вызывает ignore_unused_variable_warning(s2)
245 Объявляет — char_class_type cc = m_ctraits.lookup_classname(m_pointer, m_pointer);
246 Вызывает ignore_unused_variable_warning(cc)
248 Объявляет — string_type s3 = m_ctraits.lookup_collatename(m_pointer, m_pointer);
249 Вызывает ignore_unused_variable_warning(s3)
251 Объявляет — bool b = m_ctraits.isctype(m_char, cc);
252 Вызывает ignore_unused_variable_warning(b)
254 Объявляет — int v = m_ctraits.value(m_char, 16);
255 Вызывает ignore_unused_variable_warning(v)
257 Объявляет — locale_type l(m_ctraits.getloc());
258 Вызывает m_traits.imbue(l)
259 Вызывает ignore_unused_variable_warning(l)
```

<a id="sym-1740804"></a>

## boost::RegexTraitsConcept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 266 · prototype

```
RegexTraitsConcept & boost::RegexTraitsConcept::operator =(RegexTraitsConcept &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740805"></a>

## boost::BaseRegexConcept::global_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 305 · function

```
void boost::BaseRegexConcept::global_constraints()
```

AST · строки 305–376

```
310 Вызывает function_requires<BitmaskConcept<global_regex_namespace::regex_constants::syntax_option_type> >()
311 Объявляет — global_regex_namespace::regex_constants::syntax_option_type opts = global_regex_namespace::regex_constants::icase | global_regex_namespace::regex_constants::nosubs | global_regex_namespace::regex_constants::optimize | global_regex_namespace::regex_constants::collate | global_regex_namespace::regex_constants::ECMAScript | global_regex_namespace::regex_constants::basic | global_regex_namespace::regex_constants::extended | global_regex_namespace::regex_constants::awk | global_regex_namespace::regex_constants::grep | global_regex_namespace::regex_constants::egrep;
322 Вызывает ignore_unused_variable_warning(opts)
324 Вызывает function_requires<BitmaskConcept<global_regex_namespace::regex_constants::match_flag_type> >()
325 Объявляет — global_regex_namespace::regex_constants::match_flag_type mopts = global_regex_namespace::regex_constants::match_default | global_regex_namespace::regex_constants::match_not_bol | global_regex_namespace::regex_constants::match_not_eol | global_regex_namespace::regex_constants::match_not_bow | global_regex_namespace::regex_constants::match_not_eow | global_regex_namespace::regex_constants::match_any | global_regex_namespace::regex_constants::match_not_null | global_regex_namespace::regex_constants::match_continuous | global_regex_namespace::regex_constants::match_prev_avail | global_regex_namespace::regex_constants::format_default | global_regex_namespace::regex_constants::format_sed | global_regex_namespace::regex_constants::format_no_copy | global_regex_namespace::regex_constants::format_first_only;
339 Вызывает ignore_unused_variable_warning(mopts)
341 Вызывает BOOST_STATIC_ASSERT((::boost::is_enum<global_regex_namespace::regex_constants::error_type>::value))
342 Объявляет — global_regex_namespace::regex_constants::error_type e1 = global_regex_namespace::regex_constants::error_collate;
343 Вызывает ignore_unused_variable_warning(e1)
344 Записывает в e1 значение global_regex_namespace::regex_constants::error_ctype
345 Вызывает ignore_unused_variable_warning(e1)
346 Записывает в e1 значение global_regex_namespace::regex_constants::error_escape
347 Вызывает ignore_unused_variable_warning(e1)
348 Записывает в e1 значение global_regex_namespace::regex_constants::error_backref
349 Вызывает ignore_unused_variable_warning(e1)
350 Записывает в e1 значение global_regex_namespace::regex_constants::error_brack
351 Вызывает ignore_unused_variable_warning(e1)
352 Записывает в e1 значение global_regex_namespace::regex_constants::error_paren
353 Вызывает ignore_unused_variable_warning(e1)
354 Записывает в e1 значение global_regex_namespace::regex_constants::error_brace
355 Вызывает ignore_unused_variable_warning(e1)
356 Записывает в e1 значение global_regex_namespace::regex_constants::error_badbrace
357 Вызывает ignore_unused_variable_warning(e1)
358 Записывает в e1 значение global_regex_namespace::regex_constants::error_range
359 Вызывает ignore_unused_variable_warning(e1)
360 Записывает в e1 значение global_regex_namespace::regex_constants::error_space
361 Вызывает ignore_unused_variable_warning(e1)
362 Записывает в e1 значение global_regex_namespace::regex_constants::error_badrepeat
363 Вызывает ignore_unused_variable_warning(e1)
364 Записывает в e1 значение global_regex_namespace::regex_constants::error_complexity
365 Вызывает ignore_unused_variable_warning(e1)
366 Записывает в e1 значение global_regex_namespace::regex_constants::error_stack
367 Вызывает ignore_unused_variable_warning(e1)
369 Вызывает BOOST_STATIC_ASSERT((::boost::is_base_and_derived<std::runtime_error, global_regex_namespace::regex_error>::value ))
370 Объявляет — const global_regex_namespace::regex_error except(e1);
371 Записывает в e1 значение except.code()
373 Операция — typedef typename Regex::value_type regex_value_type;
374 Вызывает function_requires< RegexTraitsConcept<global_regex_namespace::regex_traits<char> > >()
375 Вызывает function_requires< BaseRegexConcept<global_regex_namespace::basic_regex<char> > >()
```

<a id="sym-1740806"></a>

## boost::BaseRegexConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 377 · function

```
void boost::BaseRegexConcept::constraints()
```

AST · строки 377–583

```
379 Вызывает global_constraints()
381 Вызывает BOOST_STATIC_ASSERT((::boost::is_same< flag_type, global_regex_namespace::regex_constants::syntax_option_type>::value))
382 Объявляет — flag_type opts = Regex::icase | Regex::nosubs | Regex::optimize | Regex::collate | Regex::ECMAScript | Regex::basic | Regex::extended | Regex::awk | Regex::grep | Regex::egrep;
393 Вызывает ignore_unused_variable_warning(opts)
395 Вызывает function_requires<DefaultConstructibleConcept<Regex> >()
396 Вызывает function_requires<CopyConstructibleConcept<Regex> >()
399 Объявляет — Regex e1(m_pointer);
400 Вызывает ignore_unused_variable_warning(e1)
401 Объявляет — Regex e2(m_pointer, m_flags);
402 Вызывает ignore_unused_variable_warning(e2)
403 Объявляет — Regex e3(m_pointer, m_size, m_flags);
404 Вызывает ignore_unused_variable_warning(e3)
405 Объявляет — Regex e4(in1, in2);
406 Вызывает ignore_unused_variable_warning(e4)
407 Объявляет — Regex e5(in1, in2, m_flags);
408 Вызывает ignore_unused_variable_warning(e5)
411 Объявляет — Regex e;
412 Записывает в e значение m_pointer
413 Записывает в e значение e1
414 Вызывает e.assign(e1)
415 Вызывает e.assign(m_pointer)
416 Вызывает e.assign(m_pointer, m_flags)
417 Вызывает e.assign(m_pointer, m_size, m_flags)
418 Вызывает e.assign(in1, in2)
419 Вызывает e.assign(in1, in2, m_flags)
422 Объявляет — const Regex ce;
423 Объявляет — typename Regex::size_type i = ce.mark_count();
424 Вызывает ignore_unused_variable_warning(i)
425 Записывает в m_flags значение ce.flags()
426 Вызывает e.imbue(ce.getloc())
427 Вызывает e.swap(e1)
429 Вызывает global_regex_namespace::swap(e, e1)
432 Вызывает BOOST_STATIC_ASSERT((::boost::is_base_and_derived<std::pair<BidiIterator, BidiIterator>, sub_match_type>::value))
433 Операция — typedef typename sub_match_type::value_type sub_value_type;
434 Операция — typedef typename sub_match_type::difference_type sub_diff_type;
435 Операция — typedef typename sub_match_type::iterator sub_iter_type;
436 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<sub_value_type, value_type>::value))
437 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<sub_iter_type, BidiIterator>::value))
438 Объявляет — bool b = m_sub.matched;
439 Вызывает ignore_unused_variable_warning(b)
440 Объявляет — BidiIterator bi = m_sub.first;
441 Вызывает ignore_unused_variable_warning(bi)
442 Записывает в bi значение m_sub.second
443 Вызывает ignore_unused_variable_warning(bi)
444 Объявляет — sub_diff_type diff = m_sub.length();
445 Вызывает ignore_unused_variable_warning(diff)
448 Операция — typedef typename match_results_type::value_type mr_value_type;
449 Операция — typedef typename match_results_type::const_reference mr_const_reference;
450 Операция — typedef typename match_results_type::reference mr_reference;
451 Операция — typedef typename match_results_type::const_iterator mr_const_iterator;
452 Операция — typedef typename match_results_type::iterator mr_iterator;
453 Операция — typedef typename match_results_type::difference_type mr_difference_type;
454 Операция — typedef typename match_results_type::size_type mr_size_type;
455 Операция — typedef typename match_results_type::allocator_type mr_allocator_type;
456 Операция — typedef typename match_results_type::char_type mr_char_type;
457 Операция — typedef typename match_results_type::string_type mr_string_type;
459 Объявляет — match_results_type m1;
460 Объявляет — mr_allocator_type at;
461 Объявляет — match_results_type m2(at);
462 Объявляет — match_results_type m3(m1);
463 Записывает в m1 значение m2
465 Объявляет — int ival = 0;
467 Объявляет — mr_size_type mrs = m_cresults.size();
468 Вызывает ignore_unused_variable_warning(mrs)
469 Записывает в mrs значение m_cresults.max_size()
470 Вызывает ignore_unused_variable_warning(mrs)
471 Записывает в b значение m_cresults.empty()
472 Вызывает ignore_unused_variable_warning(b)
473 Объявляет — mr_difference_type mrd = m_cresults.length();
474 Вызывает ignore_unused_variable_warning(mrd)
475 Записывает в mrd значение m_cresults.length(ival)
476 Вызывает ignore_unused_variable_warning(mrd)
477 Записывает в mrd значение m_cresults.position()
478 Вызывает ignore_unused_variable_warning(mrd)
479 Записывает в mrd значение m_cresults.position(mrs)
480 Вызывает ignore_unused_variable_warning(mrd)
482 Объявляет — mr_const_reference mrcr = m_cresults[ival];
483 Вызывает ignore_unused_variable_warning(mrcr)
484 Объявляет — mr_const_reference mrcr2 = m_cresults.prefix();
485 Вызывает ignore_unused_variable_warning(mrcr2)
486 Объявляет — mr_const_reference mrcr3 = m_cresults.suffix();
487 Вызывает ignore_unused_variable_warning(mrcr3)
488 Объявляет — mr_const_iterator mrci = m_cresults.begin();
489 Вызывает ignore_unused_variable_warning(mrci)
490 Записывает в mrci значение m_cresults.end()
491 Вызывает ignore_unused_variable_warning(mrci)
493 Операция — (void) m_cresults.get_allocator()
494 Вызывает m_results.swap(m_results)
495 Вызывает global_regex_namespace::swap(m_results, m_results)
498 Записывает в b значение global_regex_namespace::regex_match(m_in, m_in, m_results, e)
499 Вызывает ignore_unused_variable_warning(b)
500 Записывает в b значение global_regex_namespace::regex_match(m_in, m_in, m_results, e, m_mft)
501 Вызывает ignore_unused_variable_warning(b)
502 Записывает в b значение global_regex_namespace::regex_match(m_in, m_in, e)
503 Вызывает ignore_unused_variable_warning(b)
504 Записывает в b значение global_regex_namespace::regex_match(m_in, m_in, e, m_mft)
505 Вызывает ignore_unused_variable_warning(b)
506 Записывает в b значение global_regex_namespace::regex_match(m_pointer, m_pmatch, e)
507 Вызывает ignore_unused_variable_warning(b)
508 Записывает в b значение global_regex_namespace::regex_match(m_pointer, m_pmatch, e, m_mft)
509 Вызывает ignore_unused_variable_warning(b)
510 Записывает в b значение global_regex_namespace::regex_match(m_pointer, e)
511 Вызывает ignore_unused_variable_warning(b)
512 Записывает в b значение global_regex_namespace::regex_match(m_pointer, e, m_mft)
513 Вызывает ignore_unused_variable_warning(b)
515 Записывает в b значение global_regex_namespace::regex_search(m_in, m_in, m_results, e)
516 Вызывает ignore_unused_variable_warning(b)
517 Записывает в b значение global_regex_namespace::regex_search(m_in, m_in, m_results, e, m_mft)
518 Вызывает ignore_unused_variable_warning(b)
519 Записывает в b значение global_regex_namespace::regex_search(m_in, m_in, e)
520 Вызывает ignore_unused_variable_warning(b)
521 Записывает в b значение global_regex_namespace::regex_search(m_in, m_in, e, m_mft)
522 Вызывает ignore_unused_variable_warning(b)
523 Записывает в b значение global_regex_namespace::regex_search(m_pointer, m_pmatch, e)
524 Вызывает ignore_unused_variable_warning(b)
525 Записывает в b значение global_regex_namespace::regex_search(m_pointer, m_pmatch, e, m_mft)
526 Вызывает ignore_unused_variable_warning(b)
527 Записывает в b значение global_regex_namespace::regex_search(m_pointer, e)
528 Вызывает ignore_unused_variable_warning(b)
529 Записывает в b значение global_regex_namespace::regex_search(m_pointer, e, m_mft)
530 Вызывает ignore_unused_variable_warning(b)
533 Операция — typedef typename regex_iterator_type::regex_type rit_regex_type;
534 Операция — typedef typename regex_iterator_type::value_type rit_value_type;
535 Операция — typedef typename regex_iterator_type::difference_type rit_difference_type;
536 Операция — typedef typename regex_iterator_type::pointer rit_pointer;
537 Операция — typedef typename regex_iterator_type::reference rit_reference;
538 Операция — typedef typename regex_iterator_type::iterator_category rit_iterator_category;
539 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rit_regex_type, Regex>::value))
540 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rit_value_type, match_results_default_type>::value))
541 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rit_difference_type, std::ptrdiff_t>::value))
542 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rit_pointer, const match_results_default_type*>::value))
543 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rit_reference, const match_results_default_type&>::value))
544 Вызывает BOOST_STATIC_ASSERT((::boost::is_convertible<rit_iterator_category*, std::forward_iterator_tag*>::value))
546 Вызывает function_requires<ForwardIteratorConcept<regex_iterator_type> >()
547 Объявляет — regex_iterator_type iter1(m_in, m_in, e);
548 Вызывает ignore_unused_variable_warning(iter1)
549 Объявляет — regex_iterator_type iter2(m_in, m_in, e, m_mft);
550 Вызывает ignore_unused_variable_warning(iter2)
553 Операция — typedef typename regex_token_iterator_type::regex_type rtit_regex_type;
554 Операция — typedef typename regex_token_iterator_type::value_type rtit_value_type;
555 Операция — typedef typename regex_token_iterator_type::difference_type rtit_difference_type;
556 Операция — typedef typename regex_token_iterator_type::pointer rtit_pointer;
557 Операция — typedef typename regex_token_iterator_type::reference rtit_reference;
558 Операция — typedef typename regex_token_iterator_type::iterator_category rtit_iterator_category;
559 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rtit_regex_type, Regex>::value))
560 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rtit_value_type, sub_match_type>::value))
561 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rtit_difference_type, std::ptrdiff_t>::value))
562 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rtit_pointer, const sub_match_type*>::value))
563 Вызывает BOOST_STATIC_ASSERT((::boost::is_same<rtit_reference, const sub_match_type&>::value))
564 Вызывает BOOST_STATIC_ASSERT((::boost::is_convertible<rtit_iterator_category*, std::forward_iterator_tag*>::value))
566 Вызывает function_requires<ForwardIteratorConcept<regex_token_iterator_type> >()
567 Объявляет — regex_token_iterator_type ti1(m_in, m_in, e);
568 Вызывает ignore_unused_variable_warning(ti1)
569 Объявляет — regex_token_iterator_type ti2(m_in, m_in, e, 0);
570 Вызывает ignore_unused_variable_warning(ti2)
571 Объявляет — regex_token_iterator_type ti3(m_in, m_in, e, 0, m_mft);
572 Вызывает ignore_unused_variable_warning(ti3)
573 Объявляет — std::vector<int> subs;
574 Объявляет — regex_token_iterator_type ti4(m_in, m_in, e, subs);
575 Вызывает ignore_unused_variable_warning(ti4)
576 Объявляет — regex_token_iterator_type ti5(m_in, m_in, e, subs, m_mft);
577 Вызывает ignore_unused_variable_warning(ti5)
578 Объявляет — static const int i_array[3] = { 1, 2, 3, };
579 Объявляет — regex_token_iterator_type ti6(m_in, m_in, e, i_array);
580 Вызывает ignore_unused_variable_warning(ti6)
581 Объявляет — regex_token_iterator_type ti7(m_in, m_in, e, i_array, m_mft);
582 Вызывает ignore_unused_variable_warning(ti7)
```

<a id="sym-1740807"></a>

## boost::BaseRegexConcept::BaseRegexConcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 601 · prototype

```
boost::BaseRegexConcept::BaseRegexConcept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740808"></a>

## boost::BaseRegexConcept::BaseRegexConcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 602 · prototype

```
boost::BaseRegexConcept::BaseRegexConcept(const BaseRegexConcept &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740809"></a>

## boost::BaseRegexConcept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 603 · prototype

```
BaseRegexConcept & boost::BaseRegexConcept::operator =(const BaseRegexConcept &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740810"></a>

## boost::RegexConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 627 · function

```
void boost::RegexConcept::constraints()
```

AST · строки 627–786

```
629 Вызывает function_requires<BaseRegexConcept<Regex> >()
631 Объявляет — Regex e1(m_string);
632 Вызывает ignore_unused_variable_warning(e1)
633 Объявляет — Regex e2(m_string, m_flags);
634 Вызывает ignore_unused_variable_warning(e2)
637 Объявляет — Regex e;
638 Записывает в e значение m_string
639 Вызывает e.assign(m_string)
640 Вызывает e.assign(m_string, m_flags)
643 Объявляет — string_type s(m_sub);
644 Вызывает ignore_unused_variable_warning(s)
645 Записывает в s значение m_sub.str()
646 Вызывает ignore_unused_variable_warning(s)
647 Объявляет — int i = m_sub.compare(m_string);
648 Вызывает ignore_unused_variable_warning(i)
650 Объявляет — int i2 = m_sub.compare(m_sub);
651 Вызывает ignore_unused_variable_warning(i2)
652 Записывает в i2 значение m_sub.compare(m_pointer)
653 Вызывает ignore_unused_variable_warning(i2)
655 Объявляет — bool b = m_sub == m_sub;
656 Вызывает ignore_unused_variable_warning(b)
657 Записывает в b значение m_sub != m_sub
658 Вызывает ignore_unused_variable_warning(b)
659 Записывает в b значение m_sub <= m_sub
660 Вызывает ignore_unused_variable_warning(b)
661 Записывает в b значение m_sub <= m_sub
662 Вызывает ignore_unused_variable_warning(b)
663 Записывает в b значение m_sub > m_sub
664 Вызывает ignore_unused_variable_warning(b)
665 Записывает в b значение m_sub >= m_sub
666 Вызывает ignore_unused_variable_warning(b)
668 Записывает в b значение m_sub == m_pointer
669 Вызывает ignore_unused_variable_warning(b)
670 Записывает в b значение m_sub != m_pointer
671 Вызывает ignore_unused_variable_warning(b)
672 Записывает в b значение m_sub <= m_pointer
673 Вызывает ignore_unused_variable_warning(b)
674 Записывает в b значение m_sub <= m_pointer
675 Вызывает ignore_unused_variable_warning(b)
676 Записывает в b значение m_sub > m_pointer
677 Вызывает ignore_unused_variable_warning(b)
678 Записывает в b значение m_sub >= m_pointer
679 Вызывает ignore_unused_variable_warning(b)
681 Записывает в b значение m_pointer == m_sub
682 Вызывает ignore_unused_variable_warning(b)
683 Записывает в b значение m_pointer != m_sub
684 Вызывает ignore_unused_variable_warning(b)
685 Записывает в b значение m_pointer <= m_sub
686 Вызывает ignore_unused_variable_warning(b)
687 Записывает в b значение m_pointer <= m_sub
688 Вызывает ignore_unused_variable_warning(b)
689 Записывает в b значение m_pointer > m_sub
690 Вызывает ignore_unused_variable_warning(b)
691 Записывает в b значение m_pointer >= m_sub
692 Вызывает ignore_unused_variable_warning(b)
694 Записывает в b значение m_sub == m_char
695 Вызывает ignore_unused_variable_warning(b)
696 Записывает в b значение m_sub != m_char
697 Вызывает ignore_unused_variable_warning(b)
698 Записывает в b значение m_sub <= m_char
699 Вызывает ignore_unused_variable_warning(b)
700 Записывает в b значение m_sub <= m_char
701 Вызывает ignore_unused_variable_warning(b)
702 Записывает в b значение m_sub > m_char
703 Вызывает ignore_unused_variable_warning(b)
704 Записывает в b значение m_sub >= m_char
705 Вызывает ignore_unused_variable_warning(b)
707 Записывает в b значение m_char == m_sub
708 Вызывает ignore_unused_variable_warning(b)
709 Записывает в b значение m_char != m_sub
710 Вызывает ignore_unused_variable_warning(b)
711 Записывает в b значение m_char <= m_sub
712 Вызывает ignore_unused_variable_warning(b)
713 Записывает в b значение m_char <= m_sub
714 Вызывает ignore_unused_variable_warning(b)
715 Записывает в b значение m_char > m_sub
716 Вызывает ignore_unused_variable_warning(b)
717 Записывает в b значение m_char >= m_sub
718 Вызывает ignore_unused_variable_warning(b)
720 Записывает в b значение m_sub == m_string
721 Вызывает ignore_unused_variable_warning(b)
722 Записывает в b значение m_sub != m_string
723 Вызывает ignore_unused_variable_warning(b)
724 Записывает в b значение m_sub <= m_string
725 Вызывает ignore_unused_variable_warning(b)
726 Записывает в b значение m_sub <= m_string
727 Вызывает ignore_unused_variable_warning(b)
728 Записывает в b значение m_sub > m_string
729 Вызывает ignore_unused_variable_warning(b)
730 Записывает в b значение m_sub >= m_string
731 Вызывает ignore_unused_variable_warning(b)
733 Записывает в b значение m_string == m_sub
734 Вызывает ignore_unused_variable_warning(b)
735 Записывает в b значение m_string != m_sub
736 Вызывает ignore_unused_variable_warning(b)
737 Записывает в b значение m_string <= m_sub
738 Вызывает ignore_unused_variable_warning(b)
739 Записывает в b значение m_string <= m_sub
740 Вызывает ignore_unused_variable_warning(b)
741 Записывает в b значение m_string > m_sub
742 Вызывает ignore_unused_variable_warning(b)
743 Записывает в b значение m_string >= m_sub
744 Вызывает ignore_unused_variable_warning(b)
747 Записывает в m_string значение m_results.str()
748 Вызывает ignore_unused_variable_warning(m_string)
749 Записывает в m_string значение m_results.str(0)
750 Вызывает ignore_unused_variable_warning(m_string)
751 Записывает в m_out значение m_cresults.format(m_out, m_string)
752 Записывает в m_out значение m_cresults.format(m_out, m_string, m_mft)
753 Записывает в m_string значение m_cresults.format(m_string)
754 Вызывает ignore_unused_variable_warning(m_string)
755 Записывает в m_string значение m_cresults.format(m_string, m_mft)
756 Вызывает ignore_unused_variable_warning(m_string)
759 Записывает в b значение global_regex_namespace::regex_match(m_string, m_smatch, e)
760 Вызывает ignore_unused_variable_warning(b)
761 Записывает в b значение global_regex_namespace::regex_match(m_string, m_smatch, e, m_mft)
762 Вызывает ignore_unused_variable_warning(b)
763 Записывает в b значение global_regex_namespace::regex_match(m_string, e)
764 Вызывает ignore_unused_variable_warning(b)
765 Записывает в b значение global_regex_namespace::regex_match(m_string, e, m_mft)
766 Вызывает ignore_unused_variable_warning(b)
769 Записывает в b значение global_regex_namespace::regex_search(m_string, m_smatch, e)
770 Вызывает ignore_unused_variable_warning(b)
771 Записывает в b значение global_regex_namespace::regex_search(m_string, m_smatch, e, m_mft)
772 Вызывает ignore_unused_variable_warning(b)
773 Записывает в b значение global_regex_namespace::regex_search(m_string, e)
774 Вызывает ignore_unused_variable_warning(b)
775 Записывает в b значение global_regex_namespace::regex_search(m_string, e, m_mft)
776 Вызывает ignore_unused_variable_warning(b)
779 Записывает в m_out значение global_regex_namespace::regex_replace(m_out, m_in, m_in, e, m_string, m_mft)
780 Записывает в m_out значение global_regex_namespace::regex_replace(m_out, m_in, m_in, e, m_string)
781 Записывает в m_string значение global_regex_namespace::regex_replace(m_string, e, m_string, m_mft)
782 Вызывает ignore_unused_variable_warning(m_string)
783 Записывает в m_string значение global_regex_namespace::regex_replace(m_string, e, m_string)
784 Вызывает ignore_unused_variable_warning(m_string)
```

<a id="sym-1740811"></a>

## boost::RegexConcept::RegexConcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 800 · prototype

```
boost::RegexConcept::RegexConcept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740812"></a>

## boost::RegexConcept::RegexConcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 801 · prototype

```
boost::RegexConcept::RegexConcept(const RegexConcept &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740813"></a>

## boost::RegexConcept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 802 · prototype

```
RegexConcept & boost::RegexConcept::operator =(const RegexConcept &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740814"></a>

## boost::functor1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 811 · function

```
const char_type * boost::functor1::operator ()(const M &) const
```

AST · строки 811–815

```
813 Объявляет — static const char_type c = static_cast<char_type>(0);
814 Возвращает &c
```

<a id="sym-1740815"></a>

## boost::functor1b::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 821 · function

```
std::vector<char_type> boost::functor1b::operator ()(const M &) const
```

AST · строки 821–825

```
823 Объявляет — static const std::vector<char_type> c;
824 Возвращает c
```

<a id="sym-1740816"></a>

## boost::functor2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 831 · function

```
O boost::functor2::operator ()(const M &,O i) const
```

AST · строки 831–834

```
833 Возвращает i
```

<a id="sym-1740817"></a>

## boost::functor3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 840 · function

```
O boost::functor3::operator ()(const M &,O i,regex_constants::match_flag_type) const
```

AST · строки 840–843

```
842 Возвращает i
```

<a id="sym-1740818"></a>

## boost::BoostRegexConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 868 · function

```
void boost::BoostRegexConcept::constraints()
```

AST · строки 868–1114

```
870 Объявляет — global_regex_namespace::regex_constants::match_flag_type mopts = global_regex_namespace::regex_constants::match_default | global_regex_namespace::regex_constants::match_not_bol | global_regex_namespace::regex_constants::match_not_eol | global_regex_namespace::regex_constants::match_not_bow | global_regex_namespace::regex_constants::match_not_eow | global_regex_namespace::regex_constants::match_any | global_regex_namespace::regex_constants::match_not_null | global_regex_namespace::regex_constants::match_continuous | global_regex_namespace::regex_constants::match_partial | global_regex_namespace::regex_constants::match_prev_avail | global_regex_namespace::regex_constants::format_default | global_regex_namespace::regex_constants::format_sed | global_regex_namespace::regex_constants::format_perl | global_regex_namespace::regex_constants::format_no_copy | global_regex_namespace::regex_constants::format_first_only;
887 Операция — (void)mopts
889 Вызывает function_requires<RegexConcept<Regex> >()
890 Объявляет — const global_regex_namespace::regex_error except(global_regex_namespace::regex_constants::error_collate);
891 Объявляет — std::ptrdiff_t pt = except.position();
892 Вызывает ignore_unused_variable_warning(pt)
893 Объявляет — const Regex ce, ce2;
894 Ветка препроцессора — #ifndef BOOST_NO_STD_LOCALE
895   Операция — m_stream << ce
897 Объявляет — unsigned i = ce.error_code();
898 Вызывает ignore_unused_variable_warning(i)
899 Объявляет — pointer_type p = ce.expression();
900 Вызывает ignore_unused_variable_warning(p)
901 Объявляет — int i2 = ce.compare(ce2);
902 Вызывает ignore_unused_variable_warning(i2)
903 Объявляет — bool b = ce == ce2;
904 Вызывает ignore_unused_variable_warning(b)
905 Записывает в b значение ce.empty()
906 Вызывает ignore_unused_variable_warning(b)
907 Записывает в b значение ce != ce2
908 Вызывает ignore_unused_variable_warning(b)
909 Записывает в b значение ce < ce2
910 Вызывает ignore_unused_variable_warning(b)
911 Записывает в b значение ce > ce2
912 Вызывает ignore_unused_variable_warning(b)
913 Записывает в b значение ce <= ce2
914 Вызывает ignore_unused_variable_warning(b)
915 Записывает в b значение ce >= ce2
916 Вызывает ignore_unused_variable_warning(b)
917 Записывает в i значение ce.status()
918 Вызывает ignore_unused_variable_warning(i)
919 Объявляет — size_type s = ce.max_size();
920 Вызывает ignore_unused_variable_warning(s)
921 Записывает в s значение ce.size()
922 Вызывает ignore_unused_variable_warning(s)
923 Объявляет — const_iterator pi = ce.begin();
924 Вызывает ignore_unused_variable_warning(pi)
925 Записывает в pi значение ce.end()
926 Вызывает ignore_unused_variable_warning(pi)
927 Объявляет — string_type s2 = ce.str();
928 Вызывает ignore_unused_variable_warning(s2)
930 Записывает в m_string значение m_sub + m_sub
931 Вызывает ignore_unused_variable_warning(m_string)
932 Записывает в m_string значение m_sub + m_pointer
933 Вызывает ignore_unused_variable_warning(m_string)
934 Записывает в m_string значение m_pointer + m_sub
935 Вызывает ignore_unused_variable_warning(m_string)
936 Записывает в m_string значение m_sub + m_string
937 Вызывает ignore_unused_variable_warning(m_string)
938 Записывает в m_string значение m_string + m_sub
939 Вызывает ignore_unused_variable_warning(m_string)
940 Записывает в m_string значение m_sub + m_char
941 Вызывает ignore_unused_variable_warning(m_string)
942 Записывает в m_string значение m_char + m_sub
943 Вызывает ignore_unused_variable_warning(m_string)
946 Записывает в m_sub значение m_cresults[&m_char]
947 Вызывает ignore_unused_variable_warning(m_sub)
948 Записывает в m_sub значение m_cresults[m_string]
949 Вызывает ignore_unused_variable_warning(m_sub)
950 Записывает в m_sub значение m_cresults[""]
951 Вызывает ignore_unused_variable_warning(m_sub)
952 Записывает в m_sub значение m_cresults[std::string("")]
953 Вызывает ignore_unused_variable_warning(m_sub)
954 Записывает в m_string значение m_cresults.str(&m_char)
955 Вызывает ignore_unused_variable_warning(m_string)
956 Записывает в m_string значение m_cresults.str(m_string)
957 Вызывает ignore_unused_variable_warning(m_string)
958 Записывает в m_string значение m_cresults.str("")
959 Вызывает ignore_unused_variable_warning(m_string)
960 Записывает в m_string значение m_cresults.str(std::string(""))
961 Вызывает ignore_unused_variable_warning(m_string)
963 Объявляет — typename match_results_type::difference_type diff;
964 Записывает в diff значение m_cresults.length(&m_char)
965 Вызывает ignore_unused_variable_warning(diff)
966 Записывает в diff значение m_cresults.length(m_string)
967 Вызывает ignore_unused_variable_warning(diff)
968 Записывает в diff значение m_cresults.length("")
969 Вызывает ignore_unused_variable_warning(diff)
970 Записывает в diff значение m_cresults.length(std::string(""))
971 Вызывает ignore_unused_variable_warning(diff)
972 Записывает в diff значение m_cresults.position(&m_char)
973 Вызывает ignore_unused_variable_warning(diff)
974 Записывает в diff значение m_cresults.position(m_string)
975 Вызывает ignore_unused_variable_warning(diff)
976 Записывает в diff значение m_cresults.position("")
977 Вызывает ignore_unused_variable_warning(diff)
978 Записывает в diff значение m_cresults.position(std::string(""))
979 Вызывает ignore_unused_variable_warning(diff)
981 Ветка препроцессора — #ifndef BOOST_NO_STD_LOCALE
982   Операция — m_stream << m_sub
983   Операция — m_stream << m_cresults
988 Объявляет — regex_constants::match_flag_type f = regex_constants::match_default;
989 Объявляет — OutputIterator out = static_object<OutputIterator>::get();
991 Объявляет — functor3<match_results_default_type> func3;
992 Объявляет — functor2<match_results_default_type> func2;
993 Объявляет — functor1<match_results_default_type> func1;
995 Объявляет — functor3<match_results_type> func3b;
996 Объявляет — functor2<match_results_type> func2b;
997 Объявляет — functor1<match_results_type> func1b;
999 Записывает в out значение regex_format(out, m_cresults, func3b, f)
1000 Записывает в out значение regex_format(out, m_cresults, func3b)
1001 Записывает в out значение regex_format(out, m_cresults, func2b, f)
1002 Записывает в out значение regex_format(out, m_cresults, func2b)
1003 Записывает в out значение regex_format(out, m_cresults, func1b, f)
1004 Записывает в out значение regex_format(out, m_cresults, func1b)
1005 Записывает в out значение regex_format(out, m_cresults, RW_NS::ref(func3b), f)
1006 Записывает в out значение regex_format(out, m_cresults, RW_NS::ref(func3b))
1007 Записывает в out значение regex_format(out, m_cresults, RW_NS::ref(func2b), f)
1008 Записывает в out значение regex_format(out, m_cresults, RW_NS::ref(func2b))
1009 Записывает в out значение regex_format(out, m_cresults, RW_NS::ref(func1b), f)
1010 Записывает в out значение regex_format(out, m_cresults, RW_NS::ref(func1b))
1011 Записывает в out значение regex_format(out, m_cresults, RW_NS::cref(func3b), f)
1012 Записывает в out значение regex_format(out, m_cresults, RW_NS::cref(func3b))
1013 Записывает в out значение regex_format(out, m_cresults, RW_NS::cref(func2b), f)
1014 Записывает в out значение regex_format(out, m_cresults, RW_NS::cref(func2b))
1015 Записывает в out значение regex_format(out, m_cresults, RW_NS::cref(func1b), f)
1016 Записывает в out значение regex_format(out, m_cresults, RW_NS::cref(func1b))
1017 Обновляет m_string операцией += с regex_format(m_cresults, func3b, f)
1018 Обновляет m_string операцией += с regex_format(m_cresults, func3b)
1019 Обновляет m_string операцией += с regex_format(m_cresults, func2b, f)
1020 Обновляет m_string операцией += с regex_format(m_cresults, func2b)
1021 Обновляет m_string операцией += с regex_format(m_cresults, func1b, f)
1022 Обновляет m_string операцией += с regex_format(m_cresults, func1b)
1023 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::ref(func3b), f)
1024 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::ref(func3b))
1025 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::ref(func2b), f)
1026 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::ref(func2b))
1027 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::ref(func1b), f)
1028 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::ref(func1b))
1029 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::cref(func3b), f)
1030 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::cref(func3b))
1031 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::cref(func2b), f)
1032 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::cref(func2b))
1033 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::cref(func1b), f)
1034 Обновляет m_string операцией += с regex_format(m_cresults, RW_NS::cref(func1b))
1036 Записывает в out значение m_cresults.format(out, func3b, f)
1037 Записывает в out значение m_cresults.format(out, func3b)
1038 Записывает в out значение m_cresults.format(out, func2b, f)
1039 Записывает в out значение m_cresults.format(out, func2b)
1040 Записывает в out значение m_cresults.format(out, func1b, f)
1041 Записывает в out значение m_cresults.format(out, func1b)
1042 Записывает в out значение m_cresults.format(out, RW_NS::ref(func3b), f)
1043 Записывает в out значение m_cresults.format(out, RW_NS::ref(func3b))
1044 Записывает в out значение m_cresults.format(out, RW_NS::ref(func2b), f)
1045 Записывает в out значение m_cresults.format(out, RW_NS::ref(func2b))
1046 Записывает в out значение m_cresults.format(out, RW_NS::ref(func1b), f)
1047 Записывает в out значение m_cresults.format(out, RW_NS::ref(func1b))
1048 Записывает в out значение m_cresults.format(out, RW_NS::cref(func3b), f)
1049 Записывает в out значение m_cresults.format(out, RW_NS::cref(func3b))
1050 Записывает в out значение m_cresults.format(out, RW_NS::cref(func2b), f)
1051 Записывает в out значение m_cresults.format(out, RW_NS::cref(func2b))
1052 Записывает в out значение m_cresults.format(out, RW_NS::cref(func1b), f)
1053 Записывает в out значение m_cresults.format(out, RW_NS::cref(func1b))
1055 Обновляет m_string операцией += с m_cresults.format(func3b, f)
1056 Обновляет m_string операцией += с m_cresults.format(func3b)
1057 Обновляет m_string операцией += с m_cresults.format(func2b, f)
1058 Обновляет m_string операцией += с m_cresults.format(func2b)
1059 Обновляет m_string операцией += с m_cresults.format(func1b, f)
1060 Обновляет m_string операцией += с m_cresults.format(func1b)
1061 Обновляет m_string операцией += с m_cresults.format(RW_NS::ref(func3b), f)
1062 Обновляет m_string операцией += с m_cresults.format(RW_NS::ref(func3b))
1063 Обновляет m_string операцией += с m_cresults.format(RW_NS::ref(func2b), f)
1064 Обновляет m_string операцией += с m_cresults.format(RW_NS::ref(func2b))
1065 Обновляет m_string операцией += с m_cresults.format(RW_NS::ref(func1b), f)
1066 Обновляет m_string операцией += с m_cresults.format(RW_NS::ref(func1b))
1067 Обновляет m_string операцией += с m_cresults.format(RW_NS::cref(func3b), f)
1068 Обновляет m_string операцией += с m_cresults.format(RW_NS::cref(func3b))
1069 Обновляет m_string операцией += с m_cresults.format(RW_NS::cref(func2b), f)
1070 Обновляет m_string операцией += с m_cresults.format(RW_NS::cref(func2b))
1071 Обновляет m_string операцией += с m_cresults.format(RW_NS::cref(func1b), f)
1072 Обновляет m_string операцией += с m_cresults.format(RW_NS::cref(func1b))
1074 Записывает в out значение regex_replace(out, m_in, m_in, ce, func3, f)
1075 Записывает в out значение regex_replace(out, m_in, m_in, ce, func3)
1076 Записывает в out значение regex_replace(out, m_in, m_in, ce, func2, f)
1077 Записывает в out значение regex_replace(out, m_in, m_in, ce, func2)
1078 Записывает в out значение regex_replace(out, m_in, m_in, ce, func1, f)
1079 Записывает в out значение regex_replace(out, m_in, m_in, ce, func1)
1080 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::ref(func3), f)
1081 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::ref(func3))
1082 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::ref(func2), f)
1083 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::ref(func2))
1084 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::ref(func1), f)
1085 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::ref(func1))
1086 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::cref(func3), f)
1087 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::cref(func3))
1088 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::cref(func2), f)
1089 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::cref(func2))
1090 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::cref(func1), f)
1091 Записывает в out значение regex_replace(out, m_in, m_in, ce, RW_NS::cref(func1))
1093 Объявляет — functor3<match_results<typename string_type::const_iterator> > func3s;
1094 Объявляет — functor2<match_results<typename string_type::const_iterator> > func2s;
1095 Объявляет — functor1<match_results<typename string_type::const_iterator> > func1s;
1096 Обновляет m_string операцией += с regex_replace(m_string, ce, func3s, f)
1097 Обновляет m_string операцией += с regex_replace(m_string, ce, func3s)
1098 Обновляет m_string операцией += с regex_replace(m_string, ce, func2s, f)
1099 Обновляет m_string операцией += с regex_replace(m_string, ce, func2s)
1100 Обновляет m_string операцией += с regex_replace(m_string, ce, func1s, f)
1101 Обновляет m_string операцией += с regex_replace(m_string, ce, func1s)
1102 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::ref(func3s), f)
1103 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::ref(func3s))
1104 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::ref(func2s), f)
1105 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::ref(func2s))
1106 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::ref(func1s), f)
1107 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::ref(func1s))
1108 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::cref(func3s), f)
1109 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::cref(func3s))
1110 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::cref(func2s), f)
1111 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::cref(func2s))
1112 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::cref(func1s), f)
1113 Обновляет m_string операцией += с regex_replace(m_string, ce, RW_NS::cref(func1s))
```

<a id="sym-1740819"></a>

## boost::BoostRegexConcept::BoostRegexConcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 1125 · prototype

```
boost::BoostRegexConcept::BoostRegexConcept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740820"></a>

## boost::BoostRegexConcept::BoostRegexConcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 1126 · prototype

```
boost::BoostRegexConcept::BoostRegexConcept(const BoostRegexConcept &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740821"></a>

## boost::BoostRegexConcept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/concepts.hpp, строка 1127 · prototype

```
BoostRegexConcept & boost::BoostRegexConcept::operator =(const BoostRegexConcept &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740822"></a>

## boost::BOOST_REGEX_DETAIL_NS::reset_stack_guard_page

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/config.hpp, строка 401 · prototype

```
BOOST_REGEX_DECL void BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::reset_stack_guard_page()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740823"></a>

## print_regex_library_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/config.hpp, строка 453 · prototype

```
BOOST_REGEX_DECL void BOOST_REGEX_CALL print_regex_library_info()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740824"></a>

## std::wint_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/config/cwchar.hpp, строка 144 · function

```
std::wint_t(towlower)
```

Возвращает результат towlower с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–145

```
145 Возвращает towlower(i)
```

<a id="sym-1740825"></a>

## std::wint_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/config/cwchar.hpp, строка 152 · function

```
std::wint_t(towupper)
```

Возвращает результат towupper с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–153

```
153 Возвращает towupper(i)
```

<a id="sym-1740826"></a>

## std::size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/config/cwchar.hpp, строка 184 · function

```
std::size_t(wcslen)
```

Возвращает результат wcslen с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–185

```
185 Возвращает wcslen(p)
```

<a id="sym-1740827"></a>

## std::wcsxfrm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/config/cwchar.hpp, строка 192 · function

```
size_t std::wcsxfrm(wchar_t * p1,const wchar_t * p2,size_t s)
```

Возвращает результат wcsxfrm с аргументами p1,p2,s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–193

```
193 Возвращает wcsxfrm(p1,p2,s)
```

<a id="sym-1740828"></a>

## boost::make_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 43 · function

```
basic_regex<B> boost::make_regex(const ATL::CSimpleStringT<B,b> & s,::boost::regex_constants::syntax_option_type f=boost::regex_constants::normal)
```

AST · строки 43–47

```
45 Объявляет — basic_regex<B> result(s.GetString(), s.GetString() + s.GetLength(), f);
46 Возвращает result
```

<a id="sym-1740829"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 52 · function

```
bool boost::regex_match(const ATL::CSimpleStringT<B,b> & s,match_results<const B *,A> & what,const basic_regex<B,T> & e,boost::regex_constants::match_flag_type f=boost::regex_constants::match_default)
```

AST · строки 52–62

```
57 Возвращает ::boost::regex_match(s.GetString(), s.GetString() + s.GetLength(), what, e, f)
```

<a id="sym-1740830"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 65 · function

```
bool boost::regex_match(const ATL::CSimpleStringT<B,b> & s,const basic_regex<B,T> & e,boost::regex_constants::match_flag_type f=boost::regex_constants::match_default)
```

AST · строки 65–73

```
69 Возвращает ::boost::regex_match(s.GetString(), s.GetString() + s.GetLength(), e, f)
```

<a id="sym-1740831"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 78 · function

```
bool boost::regex_search(const ATL::CSimpleStringT<B,b> & s,match_results<const B *,A> & what,const basic_regex<B,T> & e,boost::regex_constants::match_flag_type f=boost::regex_constants::match_default)
```

AST · строки 78–88

```
83 Возвращает ::boost::regex_search(s.GetString(), s.GetString() + s.GetLength(), what, e, f)
```

<a id="sym-1740832"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 91 · function

```
bool boost::regex_search(const ATL::CSimpleStringT<B,b> & s,const basic_regex<B,T> & e,boost::regex_constants::match_flag_type f=boost::regex_constants::match_default)
```

AST · строки 91–99

```
95 Возвращает ::boost::regex_search(s.GetString(), s.GetString() + s.GetLength(), e, f)
```

<a id="sym-1740833"></a>

## boost::make_regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 105 · function

```
regex_iterator<B const * > boost::make_regex_iterator(const ATL::CSimpleStringT<B,b> & s,const basic_regex<B> & e,::boost::regex_constants::match_flag_type f=boost::regex_constants::match_default)
```

AST · строки 105–109

```
107 Объявляет — regex_iterator<B const*> result(s.GetString(), s.GetString() + s.GetLength(), e, f);
108 Возвращает result
```

<a id="sym-1740834"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 113 · function

```
regex_token_iterator<B const * > boost::make_regex_token_iterator(const ATL::CSimpleStringT<B,b> & s,const basic_regex<B> & e,int sub=0,::boost::regex_constants::match_flag_type f=boost::regex_constants::match_default)
```

AST · строки 113–117

```
115 Объявляет — regex_token_iterator<B const*> result(s.GetString(), s.GetString() + s.GetLength(), e, sub, f);
116 Возвращает result
```

<a id="sym-1740835"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 121 · function

```
regex_token_iterator<B const * > boost::make_regex_token_iterator(const ATL::CSimpleStringT<B,b> & s,const basic_regex<B> & e,const std::vector<int> & subs,::boost::regex_constants::match_flag_type f=boost::regex_constants::match_default)
```

AST · строки 121–125

```
123 Объявляет — regex_token_iterator<B const*> result(s.GetString(), s.GetString() + s.GetLength(), e, subs, f);
124 Возвращает result
```

<a id="sym-1740836"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 129 · function

```
regex_token_iterator<B const * > boost::make_regex_token_iterator(const ATL::CSimpleStringT<B,b> & s,const basic_regex<B> & e,const int (& subs)[N],::boost::regex_constants::match_flag_type f=boost::regex_constants::match_default)
```

AST · строки 129–133

```
131 Объявляет — regex_token_iterator<B const*> result(s.GetString(), s.GetString() + s.GetLength(), e, subs, f);
132 Возвращает result
```

<a id="sym-1740837"></a>

## boost::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 137 · function

```
OutputIterator boost::regex_replace(OutputIterator out,BidirectionalIterator first,BidirectionalIterator last,const basic_regex<B,traits> & e,const ATL::CSimpleStringT<B,b> & fmt,match_flag_type flags=match_default)
```

AST · строки 137–145

```
144 Возвращает ::boost::regex_replace(out, first, last, e, fmt.GetString(), flags)
```

<a id="sym-1740838"></a>

## boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::mfc_string_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 154 · function

```
boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::mfc_string_out_iterator(ATL::CSimpleStringT<B,b> & s)
```

AST · строки 154–154

```
154 Инициализирует — : out(&s)
154 Пустое тело функции.
```

<a id="sym-1740839"></a>

## boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 155 · function

```
mfc_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 155–155

```
155 Возвращает *this
```

<a id="sym-1740840"></a>

## boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 156 · function

```
mfc_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 156–156

```
156 Возвращает *this
```

<a id="sym-1740841"></a>

## boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 157 · function

```
mfc_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 157–157

```
157 Возвращает *this
```

<a id="sym-1740842"></a>

## boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 158 · function

```
mfc_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator::operator =(B v)
```

Границы Ctags · строки 158–162

```
160 Вызывает out->AppendChar(v)
161 Возвращает *this
```

<a id="sym-1740843"></a>

## boost::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/mfc.hpp, строка 173 · function

```
ATL::CSimpleStringT<B,b> boost::regex_replace(const ATL::CSimpleStringT<B,b> & s,const basic_regex<B,traits> & e,const ATL::CSimpleStringT<B,b> & fmt,match_flag_type flags=match_default)
```

AST · строки 173–182

```
178 Объявляет — ATL::CSimpleStringT<B, b> result(s.GetManager());
179 Объявляет — BOOST_REGEX_DETAIL_NS::mfc_string_out_iterator<B, b> i(result);
180 Вызывает regex_replace(i, s.GetString(), s.GetString() + s.GetLength(), e, fmt.GetString(), flags)
181 Возвращает result
```

<a id="sym-1740844"></a>

## boost::scoped_static_mutex_lock::scoped_static_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 46 · prototype

```
boost::scoped_static_mutex_lock::scoped_static_mutex_lock(static_mutex & mut,bool lk=true)
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается scoped_static_mutex_lock(static_mutex& mut, bool lk = true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1740845"></a>

## boost::scoped_static_mutex_lock::~scoped_static_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 47 · prototype

```
boost::scoped_static_mutex_lock::~scoped_static_mutex_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740846"></a>

## boost::scoped_static_mutex_lock::locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 48 · function

```
bool boost::scoped_static_mutex_lock::locked() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_STATIC_MUTEX_HPP
#if defined(BOOST_HAS_PTHREADS) && defined(PTHREAD_MUTEX_INITIALIZER)
```

AST · строки 48–51

```
50 Возвращает m_have_lock
```

<a id="sym-1740847"></a>

## boost::scoped_static_mutex_lock::operator void const*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 52 · function

```
boost::scoped_static_mutex_lock::operator void const*() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_STATIC_MUTEX_HPP
#if defined(BOOST_HAS_PTHREADS) && defined(PTHREAD_MUTEX_INITIALIZER)
```

Границы Ctags · строки 52–55

```
54 Возвращает locked() ? this : 0
```

<a id="sym-1740848"></a>

## boost::scoped_static_mutex_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 56 · prototype

```
void boost::scoped_static_mutex_lock::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740849"></a>

## boost::scoped_static_mutex_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 57 · prototype

```
void boost::scoped_static_mutex_lock::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740850"></a>

## boost::scoped_static_mutex_lock::scoped_static_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 96 · prototype

```
boost::scoped_static_mutex_lock::scoped_static_mutex_lock(static_mutex & mut,bool lk=true)
```

Вхождение вызова · строки 96–96

```
96 В теле другой функции вызывается scoped_static_mutex_lock(static_mutex& mut, bool lk = true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1740851"></a>

## boost::scoped_static_mutex_lock::~scoped_static_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 97 · prototype

```
boost::scoped_static_mutex_lock::~scoped_static_mutex_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740852"></a>

## boost::scoped_static_mutex_lock::operator void const*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 98 · function

```
boost::scoped_static_mutex_lock::operator void const*() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_STATIC_MUTEX_HPP
#if defined(BOOST_HAS_PTHREADS) && defined(PTHREAD_MUTEX_INITIALIZER) → #elif defined(BOOST_HAS_WINTHREADS)
```

Границы Ctags · строки 98–101

```
100 Возвращает locked() ? this : 0
```

<a id="sym-1740853"></a>

## boost::scoped_static_mutex_lock::locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 102 · function

```
bool boost::scoped_static_mutex_lock::locked() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_STATIC_MUTEX_HPP
#if defined(BOOST_HAS_PTHREADS) && defined(PTHREAD_MUTEX_INITIALIZER) → #elif defined(BOOST_HAS_WINTHREADS)
```

AST · строки 102–105

```
104 Возвращает m_have_lock
```

<a id="sym-1740854"></a>

## boost::scoped_static_mutex_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 106 · prototype

```
void boost::scoped_static_mutex_lock::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740855"></a>

## boost::scoped_static_mutex_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 107 · prototype

```
void boost::scoped_static_mutex_lock::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740856"></a>

## boost::scoped_static_mutex_lock::scoped_static_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 111 · prototype

```
boost::scoped_static_mutex_lock::scoped_static_mutex_lock(const scoped_static_mutex_lock &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740857"></a>

## boost::scoped_static_mutex_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 112 · prototype

```
scoped_static_mutex_lock & boost::scoped_static_mutex_lock::operator =(const scoped_static_mutex_lock &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1740858"></a>

## boost::boost_regex_free_static_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 141 · prototype

```
BOOST_REGEX_DECL void boost::boost_regex_free_static_mutex()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740859"></a>

## boost::static_mutex::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 147 · prototype

```
void boost::static_mutex::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740860"></a>

## boost::scoped_static_mutex_lock::scoped_static_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 157 · prototype

```
boost::scoped_static_mutex_lock::scoped_static_mutex_lock(static_mutex & mut,bool lk=true)
```

Вхождение вызова · строки 157–157

```
157 В теле другой функции вызывается scoped_static_mutex_lock(static_mutex& mut, bool lk = true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1740861"></a>

## boost::scoped_static_mutex_lock::~scoped_static_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 158 · prototype

```
boost::scoped_static_mutex_lock::~scoped_static_mutex_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740862"></a>

## boost::scoped_static_mutex_lock::operator void const*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 159 · prototype

```
boost::scoped_static_mutex_lock::operator void const*() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1741.md#sym-1740847) · [вариант 2](symbols-1741.md#sym-1740852) · [вариант 3](symbols-1741.md#sym-1740866)

<a id="sym-1740863"></a>

## boost::scoped_static_mutex_lock::locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 160 · prototype

```
bool boost::scoped_static_mutex_lock::locked() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1741.md#sym-1740846) · [вариант 2](symbols-1741.md#sym-1740853) · [вариант 3](symbols-1741.md#sym-1740867)

Употребления имени в той же области · [строка 54](symbols-1741.md#sym-1740847) · [строка 100](symbols-1741.md#sym-1740852) · [строка 170](symbols-1741.md#sym-1740866)

<a id="sym-1740864"></a>

## boost::scoped_static_mutex_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 161 · prototype

```
void boost::scoped_static_mutex_lock::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740865"></a>

## boost::scoped_static_mutex_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 162 · prototype

```
void boost::scoped_static_mutex_lock::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1740866"></a>

## boost::scoped_static_mutex_lock::operator void const*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 168 · function

```
boost::scoped_static_mutex_lock::operator void const*() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_STATIC_MUTEX_HPP
#if defined(BOOST_HAS_PTHREADS) && defined(PTHREAD_MUTEX_INITIALIZER) → #elif defined(BOOST_HAS_WINTHREADS) → #else
```

Границы Ctags · строки 168–171

```
170 Возвращает locked() ? this : 0
```

<a id="sym-1740867"></a>

## boost::scoped_static_mutex_lock::locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/pending/static_mutex.hpp, строка 173 · function

```
bool boost::scoped_static_mutex_lock::locked() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_STATIC_MUTEX_HPP
#if defined(BOOST_HAS_PTHREADS) && defined(PTHREAD_MUTEX_INITIALIZER) → #elif defined(BOOST_HAS_WINTHREADS) → #else
```

AST · строки 173–176

```
175 Возвращает m_have_lock
```

<a id="sym-1740868"></a>

## boost::BOOST_REGEX_DETAIL_NS::bubble_down_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 60 · function

```
void boost::BOOST_REGEX_DETAIL_NS::bubble_down_one(I first,I last)
```

AST · строки 60–71

```
62 Если (first != last)
64   Объявляет — I next = last - 1;
65   Цикл с условием — while((next != first) && (*next < *(next-1)))
67     Вызывает (next-1)->swap(*next)
68     Операция — --next
```

<a id="sym-1740869"></a>

## boost::BOOST_REGEX_DETAIL_NS::hash_value_from_capture_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 76 · function

```
int boost::BOOST_REGEX_DETAIL_NS::hash_value_from_capture_name(Iterator i,Iterator j)
```

AST · строки 76–81

```
78 Объявляет — std::size_t r = boost::hash_range(i, j);
79 Обновляет r операцией %= с ((std::numeric_limits<int>::max)())
80 Возвращает static_cast<int>(r) | hash_value_mask
```

<a id="sym-1740870"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 89 · function

```
boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::name(const charT * i,const charT * j,int idx)
```

AST · строки 89–93

```
90 Инициализирует — : index(idx)
92 Записывает в hash значение hash_value_from_capture_name(i, j)
```

<a id="sym-1740871"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 94 · function

```
boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::name(int h,int idx)
```

AST · строки 94–97

```
95 Инициализирует — : index(idx), hash(h)
96 Пустое тело функции.
```

<a id="sym-1740872"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 100 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::operator <(const name & other) const
```

Результат определяет оператор < для левого операнда hash и правого операнда other.hash.

AST · строки 100–103

```
102 Возвращает hash < other.hash
```

<a id="sym-1740873"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 104 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::operator ==(const name & other) const
```

Результат определяет оператор == для левого операнда hash и правого операнда other.hash.

AST · строки 104–107

```
106 Возвращает hash == other.hash
```

<a id="sym-1740874"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 108 · function

```
void boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::swap(name & other)
```

AST · строки 108–112

```
110 Вызывает std::swap(index, other.index)
111 Вызывает std::swap(hash, other.hash)
```

<a id="sym-1740875"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::named_subexpressions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 118 · function

```
boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::named_subexpressions()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1740876"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::set_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 121 · function

```
void boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::set_name(const charT * i,const charT * j,int index)
```

AST · строки 121–125

```
123 Вызывает m_sub_names.push_back(name(i, j, index))
124 Вызывает bubble_down_one(m_sub_names.begin(), m_sub_names.end())
```

<a id="sym-1740877"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 127 · function

```
int boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::get_id(const charT * i,const charT * j) const
```

AST · строки 127–136

```
129 Объявляет — name t(i, j, 0);
130 Объявляет — typename std::vector<name>::const_iterator pos = std::lower_bound(m_sub_names.begin(), m_sub_names.end(), t);
131 Если ((pos != m_sub_names.end()) && (*pos == t))
133   Возвращает pos->index
135 Возвращает -1
```

<a id="sym-1740878"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 138 · function

```
range_type boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::equal_range(const charT * i,const charT * j) const
```

AST · строки 138–142

```
140 Объявляет — name t(i, j, 0);
141 Возвращает std::equal_range(m_sub_names.begin(), m_sub_names.end(), t)
```

<a id="sym-1740879"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 143 · function

```
int boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::get_id(int h) const
```

AST · строки 143–152

```
145 Объявляет — name t(h, 0);
146 Объявляет — std::vector<name>::const_iterator pos = std::lower_bound(m_sub_names.begin(), m_sub_names.end(), t);
147 Если ((pos != m_sub_names.end()) && (*pos == t))
149   Возвращает pos->index
151 Возвращает -1
```

<a id="sym-1740880"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 153 · function

```
range_type boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::equal_range(int h) const
```

AST · строки 153–157

```
155 Объявляет — name t(h, 0);
156 Возвращает std::equal_range(m_sub_names.begin(), m_sub_names.end(), t)
```

<a id="sym-1740881"></a>

## boost::BOOST_REGEX_DETAIL_NS::regex_data::regex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 172 · function

```
boost::BOOST_REGEX_DETAIL_NS::regex_data::regex_data(const::boost::shared_ptr<::boost::regex_traits_wrapper<traits>> & t)
```

AST с фрагментами · строки 172–179

```
174 Инициализирует — : m_ptraits(t), m_flags(0), m_status(0), m_expression(0), m_expression_len(0), m_mark_count(0), m_first_state(0), m_restart_type(0), #if !defined(BOOST_NO_CXX11_UNIFIED_INITIALIZATION_SYNTAX) && !(defined(BOOST_MSVC) && (BOOST_MSVC < 1900)
177 Операция — 0 }, #endif m_can_be_null(0), m_word_mask(0), m_has_recursions(false), m_disable_match_any(false)
```

<a id="sym-1740882"></a>

## boost::BOOST_REGEX_DETAIL_NS::regex_data::regex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 180 · function

```
boost::BOOST_REGEX_DETAIL_NS::regex_data::regex_data()
```

AST с фрагментами · строки 180–186

```
181 Инициализирует — : m_ptraits(new ::boost::regex_traits_wrapper<traits>()), m_flags(0), m_status(0), m_expression(0), m_expression_len(0), m_mark_count(0), m_first_state(0), m_restart_type(0), #if !defined(BOOST_NO_CXX11_UNIFIED_INITIALIZATION_SYNTAX) && !(defined(BOOST_MSVC) && (BOOST_MSVC < 1900)
184 Операция — 0 }, #endif m_can_be_null(0), m_word_mask(0), m_has_recursions(false), m_disable_match_any(false)
```

<a id="sym-1740883"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::basic_regex_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 223 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::basic_regex_implementation()
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1740884"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::basic_regex_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 224 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::basic_regex_implementation(const::boost::shared_ptr<::boost::regex_traits_wrapper<traits>> & t)
```

AST · строки 224–226

```
226 Инициализирует — : regex_data<charT, traits>(t)
226 Пустое тело функции.
```

<a id="sym-1740885"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 227 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::assign(const charT * arg_first,const charT * arg_last,flag_type f)
```

AST · строки 227–234

```
231 Объявляет — regex_data<charT, traits>* pdat = this;
232 Объявляет — basic_regex_parser<charT, traits> parser(pdat);
233 Вызывает parser.parse(arg_first, arg_last, f)
```

<a id="sym-1740886"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 236 · function

```
locale_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::imbue(locale_type l)
```

Возвращает результат this->m_ptraits->imbue с аргументами l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает this->m_ptraits->imbue(l)
```

<a id="sym-1740887"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 240 · function

```
locale_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::getloc() const
```

Возвращает результат this->m_ptraits->getloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает this->m_ptraits->getloc()
```

<a id="sym-1740888"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 244 · function

```
std::basic_string<charT> BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::str() const
```

AST · строки 244–250

```
246 Объявляет — std::basic_string<charT> result;
247 Если (this->m_status == 0)
248   Записывает в result значение std::basic_string<charT>(this->m_expression, this->m_expression_len)
249 Возвращает result
```

<a id="sym-1740889"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 251 · function

```
const_iterator BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::expression() const
```

AST · строки 251–254

```
253 Возвращает this->m_expression
```

<a id="sym-1740890"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::subexpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 255 · function

```
std::pair<const_iterator,const_iterator> BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::subexpression(std::size_t n) const
```

AST · строки 255–260

```
257 Объявляет — const std::pair<std::size_t, std::size_t>& pi = this->m_subs.at(n);
258 Объявляет — std::pair<const_iterator, const_iterator> p(expression() + pi.first, expression() + pi.second);
259 Возвращает p
```

<a id="sym-1740891"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 263 · function

```
const_iterator BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::begin() const
```

AST · строки 263–266

```
265 Возвращает (this->m_status ? 0 : this->m_expression)
```

<a id="sym-1740892"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 267 · function

```
const_iterator BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::end() const
```

AST · строки 267–270

```
269 Возвращает (this->m_status ? 0 : this->m_expression + this->m_expression_len)
```

<a id="sym-1740893"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 271 · function

```
flag_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::flags() const
```

AST · строки 271–274

```
273 Возвращает this->m_flags
```

<a id="sym-1740894"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 275 · function

```
size_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::size() const
```

AST · строки 275–278

```
277 Возвращает this->m_expression_len
```

<a id="sym-1740895"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 279 · function

```
int BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::status() const
```

AST · строки 279–282

```
281 Возвращает this->m_status
```

<a id="sym-1740896"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::mark_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 283 · function

```
size_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::mark_count() const
```

AST · строки 283–286

```
285 Возвращает this->m_mark_count - 1
```

<a id="sym-1740897"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_first_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 287 · function

```
const BOOST_REGEX_DETAIL_NS::re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_first_state() const
```

AST · строки 287–290

```
289 Возвращает this->m_first_state
```

<a id="sym-1740898"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_restart_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 291 · function

```
unsigned boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_restart_type() const
```

AST · строки 291–294

```
293 Возвращает this->m_restart_type
```

<a id="sym-1740899"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 295 · function

```
const unsigned char * boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_map() const
```

AST · строки 295–298

```
297 Возвращает this->m_startmap
```

<a id="sym-1740900"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 299 · function

```
const::boost::regex_traits_wrapper<traits> & boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_traits() const
```

Границы Ctags · строки 299–302

```
301 Возвращает *(this->m_ptraits)
```

<a id="sym-1740901"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::can_be_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 303 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::can_be_null() const
```

AST · строки 303–306

```
305 Возвращает this->m_can_be_null
```

<a id="sym-1740902"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 307 · function

```
const regex_data<charT,traits> & boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_data() const
```

Границы Ctags · строки 307–311

```
309 Объявляет — basic_regex_implementation<charT, traits> const* p = this;
310 Возвращает *static_cast<const regex_data<charT, traits>*>(p)
```

<a id="sym-1740903"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 349 · function

```
boost::basic_regex::basic_regex()
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-1740904"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 350 · function

```
boost::basic_regex::basic_regex(const charT * p,flag_type f=regex_constants::normal)
```

Передаёт управление assign с аргументами p, f. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает assign(p, f)
```

<a id="sym-1740905"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 354 · function

```
boost::basic_regex::basic_regex(const charT * p1,const charT * p2,flag_type f=regex_constants::normal)
```

Передаёт управление assign с аргументами p1, p2, f. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает assign(p1, p2, f)
```

<a id="sym-1740906"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 358 · function

```
boost::basic_regex::basic_regex(const charT * p,size_type len,flag_type f)
```

Передаёт управление assign с аргументами p, len, f. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает assign(p, len, f)
```

<a id="sym-1740907"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 362 · function

```
boost::basic_regex::basic_regex(const basic_regex & that)
```

AST · строки 362–363

```
363 Инициализирует — : m_pimpl(that.m_pimpl)
363 Пустое тело функции.
```

<a id="sym-1740908"></a>

## boost::basic_regex::~basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 364 · function

```
boost::basic_regex::~basic_regex()
```

AST · строки 364–364

```
364 Пустое тело функции.
```

<a id="sym-1740909"></a>

## boost::basic_regex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 365 · function

```
basic_regex & BOOST_REGEX_CALL boost::basic_regex::operator =(const basic_regex & that)
```

Возвращает результат assign с аргументами that. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 365–368

```
367 Возвращает assign(that)
```

<a id="sym-1740910"></a>

## boost::basic_regex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 369 · function

```
basic_regex & BOOST_REGEX_CALL boost::basic_regex::operator =(const charT * ptr)
```

Возвращает результат assign с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 369–372

```
371 Возвращает assign(ptr)
```

<a id="sym-1740911"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 376 · function

```
basic_regex & boost::basic_regex::assign(const basic_regex & that)
```

Границы Ctags · строки 376–380

```
378 Записывает в m_pimpl значение that.m_pimpl
379 Возвращает *this
```

<a id="sym-1740912"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 381 · function

```
basic_regex & boost::basic_regex::assign(const charT * p,flag_type f=regex_constants::normal)
```

Границы Ctags · строки 381–384

```
383 Возвращает assign(p, p + traits::length(p), f)
```

<a id="sym-1740913"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 385 · function

```
basic_regex & boost::basic_regex::assign(const charT * p,size_type len,flag_type f)
```

Возвращает результат assign с аргументами p, p + len, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 385–388

```
387 Возвращает assign(p, p + len, f)
```

<a id="sym-1740914"></a>

## boost::basic_regex::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 390 · prototype

```
basic_regex & boost::basic_regex::do_assign(const charT * p1,const charT * p2,flag_type f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 398](symbols-1741.md#sym-1740915) · [строка 387](symbols-1743.md#sym-1742315)

<a id="sym-1740915"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 394 · function

```
basic_regex & boost::basic_regex::assign(const charT * p1,const charT * p2,flag_type f=regex_constants::normal)
```

Возвращает результат do_assign с аргументами p1, p2, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 394–399

```
398 Возвращает do_assign(p1, p2, f)
```

<a id="sym-1740916"></a>

## boost::basic_regex::set_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 403 · function

```
unsigned int BOOST_REGEX_CALL boost::basic_regex::set_expression(const std::basic_string<charT,ST,SA> & p,flag_type f=regex_constants::normal)
```

AST · строки 403–406

```
405 Возвращает set_expression(p.data(), p.data() + p.size(), f)
```

<a id="sym-1740917"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 409 · function

```
boost::basic_regex::basic_regex(const std::basic_string<charT,ST,SA> & p,flag_type f=regex_constants::normal)
```

Передаёт управление assign с аргументами p, f. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает assign(p, f)
```

<a id="sym-1740918"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 415 · function

```
boost::basic_regex::basic_regex(InputIterator arg_first,InputIterator arg_last,flag_type f=regex_constants::normal)
```

AST · строки 415–423

```
417 Операция — typedef typename traits::string_type seq_type;
418 Объявляет — seq_type a(arg_first, arg_last);
419 Если (!a.empty())
420   Вызывает assign(static_cast<const charT*>(&*a.begin()), static_cast<const charT*>(&*a.begin() + a.size()), f)
421 Иначе
422   Вызывает assign(static_cast<const charT*>(0), static_cast<const charT*>(0), f)
```

<a id="sym-1740919"></a>

## boost::basic_regex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 426 · function

```
basic_regex & BOOST_REGEX_CALL boost::basic_regex::operator =(const std::basic_string<charT,ST,SA> & p)
```

Границы Ctags · строки 426–429

```
428 Возвращает assign(p.data(), p.data() + p.size(), regex_constants::normal)
```

<a id="sym-1740920"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 432 · function

```
basic_regex & BOOST_REGEX_CALL boost::basic_regex::assign(const std::basic_string<charT,string_traits,A> & s,flag_type f=regex_constants::normal)
```

Границы Ctags · строки 432–437

```
436 Возвращает assign(s.data(), s.data() + s.size(), f)
```

<a id="sym-1740921"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 440 · function

```
basic_regex & BOOST_REGEX_CALL boost::basic_regex::assign(InputIterator arg_first,InputIterator arg_last,flag_type f=regex_constants::normal)
```

Границы Ctags · строки 440–453

```
444 Операция — typedef typename traits::string_type seq_type;
445 Объявляет — seq_type a(arg_first, arg_last);
446 Если (a.size())
448   Объявляет — const charT* p1 = &*a.begin();
449   Объявляет — const charT* p2 = &*a.begin() + a.size();
450   Возвращает assign(p1, p2, f)
452 Возвращает assign(static_cast<const charT*>(0), static_cast<const charT*>(0), f)
```

<a id="sym-1740922"></a>

## boost::basic_regex::set_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 455 · function

```
unsigned int BOOST_REGEX_CALL boost::basic_regex::set_expression(const std::basic_string<charT> & p,flag_type f=regex_constants::normal)
```

AST · строки 455–458

```
457 Возвращает set_expression(p.data(), p.data() + p.size(), f)
```

<a id="sym-1740923"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 460 · function

```
boost::basic_regex::basic_regex(const std::basic_string<charT> & p,flag_type f=regex_constants::normal)
```

Передаёт управление assign с аргументами p, f. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает assign(p, f)
```

<a id="sym-1740924"></a>

## boost::basic_regex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 465 · function

```
basic_regex & BOOST_REGEX_CALL boost::basic_regex::operator =(const std::basic_string<charT> & p)
```

Границы Ctags · строки 465–468

```
467 Возвращает assign(p.data(), p.data() + p.size(), regex_constants::normal)
```

<a id="sym-1740925"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 470 · function

```
basic_regex & BOOST_REGEX_CALL boost::basic_regex::assign(const std::basic_string<charT> & s,flag_type f=regex_constants::normal)
```

Границы Ctags · строки 470–475

```
474 Возвращает assign(s.data(), s.data() + s.size(), f)
```

<a id="sym-1740926"></a>

## boost::basic_regex::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 481 · prototype

```
locale_type BOOST_REGEX_CALL boost::basic_regex::imbue(locale_type l)
```

[Разбор связанной реализации](symbols-1741.md#sym-1740959)

Комментарий исходника

```

locale:
```

<a id="sym-1740927"></a>

## boost::basic_regex::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 482 · function

```
locale_type BOOST_REGEX_CALL boost::basic_regex::getloc() const
```

AST · строки 482–485

```
484 Возвращает m_pimpl.get() ? m_pimpl->getloc() : locale_type()
```

<a id="sym-1740928"></a>

## boost::basic_regex::getflags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 490 · function

```
flag_type BOOST_REGEX_CALL boost::basic_regex::getflags() const
```

Возвращает результат flags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает flags()
```

<a id="sym-1740929"></a>

## boost::basic_regex::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 494 · function

```
flag_type BOOST_REGEX_CALL boost::basic_regex::flags() const
```

AST · строки 494–497

```
496 Возвращает m_pimpl.get() ? m_pimpl->flags() : 0
```

<a id="sym-1740930"></a>

## boost::basic_regex::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 500 · function

```
std::basic_string<charT> BOOST_REGEX_CALL boost::basic_regex::str() const
```

AST · строки 500–503

```
502 Возвращает m_pimpl.get() ? m_pimpl->str() : std::basic_string<charT>()
```

<a id="sym-1740931"></a>

## boost::basic_regex::subexpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 506 · function

```
std::pair<const_iterator,const_iterator> BOOST_REGEX_CALL boost::basic_regex::subexpression(std::size_t n) const
```

AST · строки 506–511

```
508 Если (!m_pimpl.get())
509   Вызывает boost::throw_exception(std::logic_error("Can't access subexpressions in an invalid regex."))
510 Возвращает m_pimpl->subexpression(n)
```

<a id="sym-1740932"></a>

## boost::basic_regex::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 512 · function

```
const_iterator BOOST_REGEX_CALL boost::basic_regex::begin() const
```

AST · строки 512–515

```
514 Возвращает (m_pimpl.get() ? m_pimpl->begin() : 0)
```

<a id="sym-1740933"></a>

## boost::basic_regex::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 516 · function

```
const_iterator BOOST_REGEX_CALL boost::basic_regex::end() const
```

AST · строки 516–519

```
518 Возвращает (m_pimpl.get() ? m_pimpl->end() : 0)
```

<a id="sym-1740934"></a>

## boost::basic_regex::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 522 · function

```
void BOOST_REGEX_CALL boost::basic_regex::swap(basic_regex & that)
```

Передаёт управление m_pimpl.swap с аргументами that.m_pimpl. Сам вызов записан как отдельная инструкция.

AST · строки 522–525

```
524 Вызывает m_pimpl.swap(that.m_pimpl)
```

<a id="sym-1740935"></a>

## boost::basic_regex::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 528 · function

```
size_type BOOST_REGEX_CALL boost::basic_regex::size() const
```

AST · строки 528–531

```
530 Возвращает (m_pimpl.get() ? m_pimpl->size() : 0)
```

<a id="sym-1740936"></a>

## boost::basic_regex::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 534 · function

```
size_type BOOST_REGEX_CALL boost::basic_regex::max_size() const
```

AST · строки 534–537

```
536 Возвращает UINT_MAX
```

<a id="sym-1740937"></a>

## boost::basic_regex::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 540 · function

```
bool BOOST_REGEX_CALL boost::basic_regex::empty() const
```

AST · строки 540–543

```
542 Возвращает (m_pimpl.get() ? 0 != m_pimpl->status() : true)
```

<a id="sym-1740938"></a>

## boost::basic_regex::mark_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 545 · function

```
size_type BOOST_REGEX_CALL boost::basic_regex::mark_count() const
```

AST · строки 545–548

```
547 Возвращает (m_pimpl.get() ? m_pimpl->mark_count() : 0)
```

<a id="sym-1740939"></a>

## boost::basic_regex::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 550 · function

```
int boost::basic_regex::status() const
```

AST · строки 550–553

```
552 Возвращает (m_pimpl.get() ? m_pimpl->status() : regex_constants::error_empty)
```

<a id="sym-1740940"></a>

## boost::basic_regex::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 555 · function

```
int BOOST_REGEX_CALL boost::basic_regex::compare(const basic_regex & that) const
```

AST · строки 555–568

```
557 Если (m_pimpl.get() == that.m_pimpl.get())
558   Возвращает 0
559 Если (!m_pimpl.get())
560   Возвращает -1
561 Если (!that.m_pimpl.get())
562   Возвращает 1
563 Если (status() != that.status())
564   Возвращает status() - that.status()
565 Если (flags() != that.flags())
566   Возвращает flags() - that.flags()
567 Возвращает str().compare(that.str())
```

<a id="sym-1740941"></a>

## boost::basic_regex::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 569 · function

```
bool BOOST_REGEX_CALL boost::basic_regex::operator ==(const basic_regex & e) const
```

AST · строки 569–572

```
571 Возвращает compare(e) == 0
```

<a id="sym-1740942"></a>

## boost::basic_regex::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 573 · function

```
bool BOOST_REGEX_CALL boost::basic_regex::operator !=(const basic_regex & e) const
```

AST · строки 573–576

```
575 Возвращает compare(e) != 0
```

<a id="sym-1740943"></a>

## boost::basic_regex::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 577 · function

```
bool BOOST_REGEX_CALL boost::basic_regex::operator <(const basic_regex & e) const
```

AST · строки 577–580

```
579 Возвращает compare(e) < 0
```

<a id="sym-1740944"></a>

## boost::basic_regex::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 581 · function

```
bool BOOST_REGEX_CALL boost::basic_regex::operator >(const basic_regex & e) const
```

AST · строки 581–584

```
583 Возвращает compare(e) > 0
```

<a id="sym-1740945"></a>

## boost::basic_regex::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 585 · function

```
bool BOOST_REGEX_CALL boost::basic_regex::operator <=(const basic_regex & e) const
```

AST · строки 585–588

```
587 Возвращает compare(e) <= 0
```

<a id="sym-1740946"></a>

## boost::basic_regex::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 589 · function

```
bool BOOST_REGEX_CALL boost::basic_regex::operator >=(const basic_regex & e) const
```

AST · строки 589–592

```
591 Возвращает compare(e) >= 0
```

<a id="sym-1740947"></a>

## boost::basic_regex::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 597 · function

```
const charT * BOOST_REGEX_CALL boost::basic_regex::expression() const
```

AST · строки 597–600

```
599 Возвращает (m_pimpl.get() && !m_pimpl->status() ? m_pimpl->expression() : 0)
```

<a id="sym-1740948"></a>

## boost::basic_regex::set_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 601 · function

```
unsigned int BOOST_REGEX_CALL boost::basic_regex::set_expression(const charT * p1,const charT * p2,flag_type f=regex_constants::normal)
```

AST · строки 601–605

```
603 Вызывает assign(p1, p2, f | regex_constants::no_except)
604 Возвращает status()
```

<a id="sym-1740949"></a>

## boost::basic_regex::set_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 606 · function

```
unsigned int BOOST_REGEX_CALL boost::basic_regex::set_expression(const charT * p,flag_type f=regex_constants::normal)
```

AST · строки 606–610

```
608 Вызывает assign(p, f | regex_constants::no_except)
609 Возвращает status()
```

<a id="sym-1740950"></a>

## boost::basic_regex::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 611 · function

```
unsigned int BOOST_REGEX_CALL boost::basic_regex::error_code() const
```

Возвращает результат status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает status()
```

<a id="sym-1740951"></a>

## boost::basic_regex::get_first_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 618 · function

```
const BOOST_REGEX_DETAIL_NS::re_syntax_base * boost::basic_regex::get_first_state() const
```

AST · строки 618–622

```
620 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
621 Возвращает m_pimpl->get_first_state()
```

<a id="sym-1740952"></a>

## boost::basic_regex::get_restart_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 623 · function

```
unsigned boost::basic_regex::get_restart_type() const
```

AST · строки 623–627

```
625 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
626 Возвращает m_pimpl->get_restart_type()
```

<a id="sym-1740953"></a>

## boost::basic_regex::get_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 628 · function

```
const unsigned char * boost::basic_regex::get_map() const
```

AST · строки 628–632

```
630 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
631 Возвращает m_pimpl->get_map()
```

<a id="sym-1740954"></a>

## boost::basic_regex::get_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 633 · function

```
const::boost::regex_traits_wrapper<traits> & boost::basic_regex::get_traits() const
```

Границы Ctags · строки 633–637

```
635 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
636 Возвращает m_pimpl->get_traits()
```

<a id="sym-1740955"></a>

## boost::basic_regex::can_be_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 638 · function

```
bool boost::basic_regex::can_be_null() const
```

AST · строки 638–642

```
640 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
641 Возвращает m_pimpl->can_be_null()
```

<a id="sym-1740956"></a>

## boost::basic_regex::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 643 · function

```
const BOOST_REGEX_DETAIL_NS::regex_data<charT,traits> & boost::basic_regex::get_data() const
```

Границы Ctags · строки 643–647

```
645 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
646 Возвращает m_pimpl->get_data()
```

<a id="sym-1740957"></a>

## boost::basic_regex::get_named_subs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 648 · function

```
boost::shared_ptr<BOOST_REGEX_DETAIL_NS::named_subexpressions> boost::basic_regex::get_named_subs() const
```

AST · строки 648–651

```
650 Возвращает m_pimpl
```

<a id="sym-1740958"></a>

## boost::basic_regex::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 664 · function

```
basic_regex<charT,traits> & boost::basic_regex::do_assign(const charT * p1,const charT * p2,flag_type f)
```

Границы Ctags · строки 664–680

```
668 Объявляет — shared_ptr<BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits> > temp;
669 Если (!m_pimpl.get())
671   Записывает в temp значение shared_ptr<BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits> >(new BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits>())
673 Иначе
675   Записывает в temp значение shared_ptr<BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits> >(new BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits>(m_pimpl->m_ptraits))
677 Вызывает temp->assign(p1, p2, f)
678 Вызывает temp.swap(m_pimpl)
679 Возвращает *this
```

<a id="sym-1740959"></a>

## boost::basic_regex::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 683 · function

```
basic_regex<charT,traits>::locale_type BOOST_REGEX_CALL boost::basic_regex::imbue(locale_type l)
```

Границы Ctags · строки 683–689

```
685 Объявляет — shared_ptr<BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits> > temp(new BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits>());
686 Объявляет — locale_type result = temp->imbue(l);
687 Вызывает temp.swap(m_pimpl)
688 Возвращает result
```

<a id="sym-1740960"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 695 · function

```
void boost::swap(basic_regex<charT,traits> & e1,basic_regex<charT,traits> & e2)
```

Передаёт управление e1.swap с аргументами e2. Сам вызов записан как отдельная инструкция.

AST · строки 695–698

```
697 Вызывает e1.swap(e2)
```

<a id="sym-1740961"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 703 · function

```
std::basic_ostream<charT,traits> & boost::operator <<(std::basic_ostream<charT,traits> & os,const basic_regex<charT,traits2> & e)
```

AST · строки 703–707

```
706 Возвращает (os << e.str())
```

<a id="sym-1740962"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 710 · function

```
std::ostream & boost::operator <<(std::ostream & os,const basic_regex<char,traits> & e)
```

Границы Ctags · строки 710–713

```
712 Возвращает (os << e.str())
```

<a id="sym-1740963"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 731 · function

```
boost::reg_expression::reg_expression()
```

AST · строки 731–731

```
731 Пустое тело функции.
```

<a id="sym-1740964"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 732 · function

```
boost::reg_expression::reg_expression(const charT * p,flag_type f=regex_constants::normal)
```

AST · строки 732–733

```
733 Инициализирует — : basic_regex<charT, traits>(p, f)
733 Пустое тело функции.
```

<a id="sym-1740965"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 734 · function

```
boost::reg_expression::reg_expression(const charT * p1,const charT * p2,flag_type f=regex_constants::normal)
```

AST · строки 734–735

```
735 Инициализирует — : basic_regex<charT, traits>(p1, p2, f)
735 Пустое тело функции.
```

<a id="sym-1740966"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 736 · function

```
boost::reg_expression::reg_expression(const charT * p,size_type len,flag_type f)
```

AST · строки 736–737

```
737 Инициализирует — : basic_regex<charT, traits>(p, len, f)
737 Пустое тело функции.
```

<a id="sym-1740967"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 738 · function

```
boost::reg_expression::reg_expression(const reg_expression & that)
```

AST · строки 738–739

```
739 Инициализирует — : basic_regex<charT, traits>(that)
739 Пустое тело функции.
```

<a id="sym-1740968"></a>

## boost::reg_expression::~reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 740 · function

```
boost::reg_expression::~reg_expression()
```

AST · строки 740–740

```
740 Пустое тело функции.
```

<a id="sym-1740969"></a>

## boost::reg_expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 741 · function

```
reg_expression & BOOST_REGEX_CALL boost::reg_expression::operator =(const reg_expression & that)
```

Возвращает результат this->assign с аргументами that. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 741–744

```
743 Возвращает this->assign(that)
```

<a id="sym-1740970"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 748 · function

```
boost::reg_expression::reg_expression(const std::basic_string<charT,ST,SA> & p,flag_type f=regex_constants::normal)
```

AST · строки 748–751

```
749 Инициализирует — : basic_regex<charT, traits>(p, f)
750 Пустое тело функции.
```

<a id="sym-1740971"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 754 · function

```
boost::reg_expression::reg_expression(InputIterator arg_first,InputIterator arg_last,flag_type f=regex_constants::normal)
```

AST · строки 754–757

```
755 Инициализирует — : basic_regex<charT, traits>(arg_first, arg_last, f)
756 Пустое тело функции.
```

<a id="sym-1740972"></a>

## boost::reg_expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 760 · function

```
reg_expression & BOOST_REGEX_CALL boost::reg_expression::operator =(const std::basic_string<charT,ST,SA> & p)
```

Границы Ctags · строки 760–764

```
762 Вызывает this->assign(p)
763 Возвращает *this
```

<a id="sym-1740973"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 766 · function

```
boost::reg_expression::reg_expression(const std::basic_string<charT> & p,flag_type f=regex_constants::normal)
```

AST · строки 766–769

```
767 Инициализирует — : basic_regex<charT, traits>(p, f)
768 Пустое тело функции.
```

<a id="sym-1740974"></a>

## boost::reg_expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex.hpp, строка 771 · function

```
reg_expression & BOOST_REGEX_CALL boost::reg_expression::operator =(const std::basic_string<charT> & p)
```

Границы Ctags · строки 771–775

```
773 Вызывает this->assign(p)
774 Возвращает *this
```

<a id="sym-1740975"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 50 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph()
```

AST · строки 50–50

```
50 Инициализирует — : std::pair<charT, charT>(charT(0), charT(0))
50 Пустое тело функции.
```

<a id="sym-1740976"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 51 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph(charT c1)
```

AST · строки 51–51

```
51 Инициализирует — : std::pair<charT, charT>(c1, charT(0))
51 Пустое тело функции.
```

<a id="sym-1740977"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 52 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph(charT c1,charT c2)
```

AST · строки 52–53

```
52 Инициализирует — : std::pair<charT, charT>(c1, c2)
53 Пустое тело функции.
```

<a id="sym-1740978"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 54 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph(const digraph<charT> & d)
```

AST · строки 54–54

```
54 Инициализирует — : std::pair<charT, charT>(d.first, d.second)
54 Пустое тело функции.
```

<a id="sym-1740979"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 56 · prototype

```
digraph<charT> & boost::BOOST_REGEX_DETAIL_NS::digraph::operator =(const digraph<charT> &)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1740980"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 59 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph(const Seq & s)
```

AST · строки 59–65

```
59 Инициализирует — : std::pair<charT, charT>()
61 Вызывает BOOST_REGEX_ASSERT(s.size() <= 2)
62 Вызывает BOOST_REGEX_ASSERT(s.size())
63 Записывает в this->first значение s[0]
64 Записывает в this->second значение (s.size() > 1) ? s[1] : 0
```

<a id="sym-1740981"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::basic_char_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 76 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_char_set::basic_char_set()
```

AST · строки 76–83

```
78 Записывает в m_negate значение false
79 Записывает в m_has_digraphs значение false
80 Записывает в m_classes значение 0
81 Записывает в m_negated_classes значение 0
82 Записывает в m_empty значение true
```

<a id="sym-1740982"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_single

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 85 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_single(const digraph_type & s)
```

AST · строки 85–91

```
87 Вызывает m_singles.insert(s)
88 Если (s.second)
89   Записывает в m_has_digraphs значение true
90 Записывает в m_empty значение false
```

<a id="sym-1740983"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 92 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_range(const digraph_type & first,const digraph_type & end)
```

AST · строки 92–107

```
94 Вызывает m_ranges.push_back(first)
95 Вызывает m_ranges.push_back(end)
96 Если (first.second)
98   Записывает в m_has_digraphs значение true
99   Вызывает add_single(first)
101 Если (end.second)
103   Записывает в m_has_digraphs значение true
104   Вызывает add_single(end)
106 Записывает в m_empty значение false
```

<a id="sym-1740984"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 108 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_class(m_type m)
```

AST · строки 108–112

```
110 Обновляет m_classes операцией |= с m
111 Записывает в m_empty значение false
```

<a id="sym-1740985"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_negated_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 113 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_negated_class(m_type m)
```

AST · строки 113–117

```
115 Обновляет m_negated_classes операцией |= с m
116 Записывает в m_empty значение false
```

<a id="sym-1740986"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 118 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_equivalent(const digraph_type & s)
```

AST · строки 118–127

```
120 Вызывает m_equivalents.insert(s)
121 Если (s.second)
123   Записывает в m_has_digraphs значение true
124   Вызывает add_single(s)
126 Записывает в m_empty значение false
```

<a id="sym-1740987"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 128 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::negate()
```

Выполняет присваивание m_negate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–132

```
130 Записывает в m_negate значение true
```

<a id="sym-1740988"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::has_digraphs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 137 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_char_set::has_digraphs() const
```

AST · строки 137–140

```
139 Возвращает m_has_digraphs
```

<a id="sym-1740989"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::is_negated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 141 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_char_set::is_negated() const
```

AST · строки 141–144

```
143 Возвращает m_negate
```

<a id="sym-1740990"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::singles_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 147 · function

```
set_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::singles_begin() const
```

Возвращает результат m_singles.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает m_singles.begin()
```

<a id="sym-1740991"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::singles_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 151 · function

```
set_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::singles_end() const
```

Возвращает результат m_singles.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает m_singles.end()
```

<a id="sym-1740992"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::ranges_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 155 · function

```
list_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::ranges_begin() const
```

Возвращает результат m_ranges.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает m_ranges.begin()
```

<a id="sym-1740993"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::ranges_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 159 · function

```
list_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::ranges_end() const
```

Возвращает результат m_ranges.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает m_ranges.end()
```

<a id="sym-1740994"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::equivalents_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 163 · function

```
set_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::equivalents_begin() const
```

Возвращает результат m_equivalents.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает m_equivalents.begin()
```

<a id="sym-1740995"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::equivalents_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 167 · function

```
set_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::equivalents_end() const
```

Возвращает результат m_equivalents.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает m_equivalents.end()
```

<a id="sym-1740996"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::classes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 171 · function

```
m_type boost::BOOST_REGEX_DETAIL_NS::basic_char_set::classes() const
```

AST · строки 171–174

```
173 Возвращает m_classes
```

<a id="sym-1740997"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::negated_classes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 175 · function

```
m_type boost::BOOST_REGEX_DETAIL_NS::basic_char_set::negated_classes() const
```

AST · строки 175–178

```
177 Возвращает m_negated_classes
```

<a id="sym-1740998"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 179 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_char_set::empty() const
```

AST · строки 179–182

```
181 Возвращает m_empty
```

<a id="sym-1740999"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 198 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator(regex_data<charT,traits> * data)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741027) · [вариант 2](symbols-1743.md#sym-1742420)

<a id="sym-1741000"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getoffset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 199 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getoffset(void * addr)
```

AST · строки 199–202

```
201 Возвращает getoffset(addr, m_pdata->m_data.data())
```

