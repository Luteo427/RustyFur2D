# Записи 1637001–1638000

[По модулям](README.md) · [Предыдущий том](symbols-1637.md) · [Следующий том](symbols-1639.md)

<a id="sym-1637001"></a>

## boost::date_time::tz_db_base::get_week_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/tz_db_base.hpp, строка 272 · function

```
week_num boost::date_time::tz_db_base::get_week_num(int nth) const
```

AST · строки 272–292

```
274 Операция — typedef typename rule_type::start_rule start_rule;
275 Выбор ветви — switch(nth)
276   Ветка 1
277     Возвращает start_rule::first
278   Ветка 2
279     Возвращает start_rule::second
280   Ветка 3
281     Возвращает start_rule::third
282   Ветка 4
283     Возвращает start_rule::fourth
284   Ветка 5
285   Ветка -1
286     Возвращает start_rule::fifth
287   Ветка default
289     Выходит из ближайшего цикла или switch — break;
291 Возвращает start_rule::fifth
```

<a id="sym-1637002"></a>

## boost::date_time::tz_db_base::split_rule_spec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/tz_db_base.hpp, строка 295 · function

```
void boost::date_time::tz_db_base::split_rule_spec(int & nth,int & d,int & m,string_type rule) const
```

AST · строки 295–321

```
297 Операция — typedef boost::char_separator<char_type, std::char_traits<char_type> > char_separator_type;
298 Операция — typedef boost::tokenizer<char_separator_type, std::basic_string<char_type>::const_iterator, std::basic_string<char_type> > tokenizer;
301 Операция — typedef boost::tokenizer<char_separator_type, std::basic_string<char_type>::const_iterator, std::basic_string<char_type> >::iterator tokenizer_iterator;
305 Объявляет — const char_type sep_char[] = { ';', '\0'};
306 Объявляет — char_separator_type sep(sep_char);
307 Объявляет — tokenizer tokens(rule, sep);
309 Если ( std::distance ( tokens.begin(), tokens.end ()) != 3 )
310   Объявляет — std::ostringstream msg;
311   Операция — msg << "Expecting 3 fields, got " << std::distance ( tokens.begin(), tokens.end ()) << " fields in line: " << rule
314   Вызывает boost::throw_exception(bad_field_count(msg.str()))
317 Объявляет — tokenizer_iterator tok_iter = tokens.begin();
318 Записывает в nth значение std::atoi(tok_iter->c_str())
318 Операция — ++tok_iter
319 Записывает в d значение std::atoi(tok_iter->c_str())
319 Операция — ++tok_iter
320 Записывает в m значение std::atoi(tok_iter->c_str())
```

<a id="sym-1637003"></a>

## boost::date_time::tz_db_base::parse_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/tz_db_base.hpp, строка 329 · function

```
bool boost::date_time::tz_db_base::parse_string(string_type & s)
```

AST с фрагментами · строки 329–391

```
331 Объявляет — std::vector<string_type> result;
332 Операция — typedef boost::token_iterator_generator<boost::escaped_list_separator<char_type>, string_type::const_iterator, string_type >::type token_iter_type;
334 Объявляет — token_iter_type i = boost::make_token_iterator<string_type>(s.begin(), s.end(),boost::escaped_list_separator<char_type>());
336 Объявляет — token_iter_type end;
337 Цикл с условием — while (i != end)
338   Вызывает result.push_back(*i)
339   Операция — i++
342 Операция — enum db_fields { ID, STDABBR, STDNAME, DSTABBR, DSTNAME, GMTOFFSET, DSTADJUST, START_DATE_RULE, START_TIME, END_DATE_RULE, END_TIME, FIELD_COUNT }
347 Объявляет — const unsigned int expected_fields = static_cast<unsigned int>(FIELD_COUNT);
348 Если (result.size() != expected_fields)
349   Объявляет — std::ostringstream msg;
350   Операция — msg << "Expecting " << FIELD_COUNT << " fields, got " << result.size() << " fields in line: " << s
352   Вызывает boost::throw_exception(bad_field_count(msg.str()))
353   Фрагмент с неоднозначным синтаксисом — BOOST_DATE_TIME_UNREACHABLE_EXPRESSION(return false)
353   Операция — ;
357 Объявляет — bool has_dst = true;
358 Если (result[DSTABBR] == std::string())
359   Записывает в has_dst значение false
364 Объявляет — time_zone_names names(result[STDNAME], result[STDABBR], result[DSTNAME], result[DSTABBR]);
367 Объявляет — time_duration_type utc_offset = str_from_delimited_time_duration<time_duration_type,char_type>(result[GMTOFFSET]);
370 Объявляет — dst_adjustment_offsets adjust(time_duration_type(0,0,0), time_duration_type(0,0,0), time_duration_type(0,0,0));
374 Объявляет — boost::shared_ptr<rule_type> rules;
376 Если (has_dst)
377   Записывает в adjust значение dst_adjustment_offsets( str_from_delimited_time_duration<time_duration_type,char_type>(result[DSTADJUST]), str_from_delimited_time_duration<time_duration_type,char_type>(result[START_TIME]), str_from_delimited_time_duration<time_duration_type,char_type>(result[END_TIME]) )
383   Записывает в rules значение boost::shared_ptr<rule_type>(parse_rules(result[START_DATE_RULE], result[END_DATE_RULE]))
387 Объявляет — string_type id(result[ID]);
388 Объявляет — boost::shared_ptr<time_zone_base_type> zone(new time_zone_type(names, utc_offset, adjust, rules));
389 Возвращает (add_record(id, zone))
```

<a id="sym-1637004"></a>

## boost::date_time::wrapping_int::wrap_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 36 · function

```
BOOST_CONSTEXPR int_type boost::date_time::wrapping_int::wrap_value()
```

AST · строки 36–36

```
36 Возвращает wrap_val
```

<a id="sym-1637005"></a>

## boost::date_time::wrapping_int::wrapping_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 38 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::wrapping_int::wrapping_int(int_type v)
```

Границы Ctags · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1637006"></a>

## boost::date_time::wrapping_int::as_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 40 · function

```
BOOST_CONSTEXPR int_type boost::date_time::wrapping_int::as_int() const
```

AST · строки 40–40

```
40 Возвращает value_
```

<a id="sym-1637007"></a>

## boost::date_time::wrapping_int::operator int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 41 · function

```
BOOST_CONSTEXPR boost::date_time::wrapping_int::operator int_type() const
```

Границы Ctags · строки 41–41

```
41 Возвращает value_
```

<a id="sym-1637008"></a>

## boost::date_time::wrapping_int::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 48 · function

```
BOOST_CXX14_CONSTEXPR IntT boost::date_time::wrapping_int::add(IntT v)
```

AST · строки 48–54

```
50 Объявляет — int_type remainder = static_cast<int_type>(v % (wrap_val));
51 Объявляет — IntT overflow = static_cast<IntT>(v / (wrap_val));
52 Записывает в value_ значение static_cast<int_type>(value_ + remainder)
53 Возвращает calculate_wrap(overflow)
```

<a id="sym-1637009"></a>

## boost::date_time::wrapping_int::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 62 · function

```
BOOST_CXX14_CONSTEXPR IntT boost::date_time::wrapping_int::subtract(IntT v)
```

AST · строки 62–68

```
64 Объявляет — int_type remainder = static_cast<int_type>(v % (wrap_val));
65 Объявляет — IntT underflow = static_cast<IntT>(-(v / (wrap_val)));
66 Записывает в value_ значение static_cast<int_type>(value_ - remainder)
67 Возвращает calculate_wrap(underflow) * -1
```

<a id="sym-1637010"></a>

## boost::date_time::wrapping_int::calculate_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 73 · function

```
BOOST_CXX14_CONSTEXPR IntT boost::date_time::wrapping_int::calculate_wrap(IntT wrap)
```

AST · строки 73–86

```
75 Если ((value_) >= wrap_val)
77   Операция — ++wrap
78   Обновляет value_ операцией -= с (wrap_val)
80 Иначе
80   Если (value_ < 0)
82     Операция — --wrap
83     Обновляет value_ операцией += с (wrap_val)
85 Возвращает wrap
```

<a id="sym-1637011"></a>

## boost::date_time::wrapping_int2::wrap_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 99 · function

```
BOOST_CONSTEXPR int_type boost::date_time::wrapping_int2::wrap_value()
```

AST · строки 99–99

```
99 Возвращает wrap_max
```

<a id="sym-1637012"></a>

## boost::date_time::wrapping_int2::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 100 · function

```
BOOST_CONSTEXPR int_type boost::date_time::wrapping_int2::min_value()
```

AST · строки 100–100

```
100 Возвращает wrap_min
```

<a id="sym-1637013"></a>

## boost::date_time::wrapping_int2::wrapping_int2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 103 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::wrapping_int2::wrapping_int2(int_type v)
```

Границы Ctags · строки 103–112

```
104 Если (value_ < wrap_min)
106   Записывает в value_ значение wrap_min
108 Если (value_ > wrap_max)
110   Записывает в value_ значение wrap_max
```

<a id="sym-1637014"></a>

## boost::date_time::wrapping_int2::as_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 114 · function

```
BOOST_CONSTEXPR int_type boost::date_time::wrapping_int2::as_int() const
```

AST · строки 114–114

```
114 Возвращает value_
```

<a id="sym-1637015"></a>

## boost::date_time::wrapping_int2::operator int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 115 · function

```
BOOST_CONSTEXPR boost::date_time::wrapping_int2::operator int_type() const
```

Границы Ctags · строки 115–115

```
115 Возвращает value_
```

<a id="sym-1637016"></a>

## boost::date_time::wrapping_int2::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 122 · function

```
BOOST_CXX14_CONSTEXPR IntT boost::date_time::wrapping_int2::add(IntT v)
```

AST · строки 122–128

```
124 Объявляет — int_type remainder = static_cast<int_type>(v % (wrap_max - wrap_min + 1));
125 Объявляет — IntT overflow = static_cast<IntT>(v / (wrap_max - wrap_min + 1));
126 Записывает в value_ значение static_cast<int_type>(value_ + remainder)
127 Возвращает calculate_wrap(overflow)
```

<a id="sym-1637017"></a>

## boost::date_time::wrapping_int2::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 135 · function

```
BOOST_CXX14_CONSTEXPR IntT boost::date_time::wrapping_int2::subtract(IntT v)
```

AST · строки 135–141

```
137 Объявляет — int_type remainder = static_cast<int_type>(v % (wrap_max - wrap_min + 1));
138 Объявляет — IntT underflow = static_cast<IntT>(-(v / (wrap_max - wrap_min + 1)));
139 Записывает в value_ значение static_cast<int_type>(value_ - remainder)
140 Возвращает calculate_wrap(underflow)
```

<a id="sym-1637018"></a>

## boost::date_time::wrapping_int2::calculate_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/wrapping_int.hpp, строка 147 · function

```
BOOST_CXX14_CONSTEXPR IntT boost::date_time::wrapping_int2::calculate_wrap(IntT wrap)
```

AST · строки 147–160

```
149 Если ((value_) > wrap_max)
151   Операция — ++wrap
152   Обновляет value_ операцией -= с (wrap_max - wrap_min + 1)
154 Иначе
154   Если ((value_) < wrap_min)
156     Операция — --wrap
157     Обновляет value_ операцией += с (wrap_max - wrap_min + 1)
159 Возвращает wrap
```

<a id="sym-1637019"></a>

## boost::date_time::year_month_day_base::year_month_day_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/year_month_day.hpp, строка 21 · prototype

```
BOOST_CXX14_CONSTEXPR boost::date_time::year_month_day_base::year_month_day_base(YearType year,MonthType month,DayType day)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637020)

<a id="sym-1637020"></a>

## boost::date_time::year_month_day_base::year_month_day_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/year_month_day.hpp, строка 37 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::year_month_day_base::year_month_day_base(YearType y,MonthType m,DayType d)
```

AST · строки 37–43

```
39 Инициализирует — : year(y), month(m), day(d)
43 Пустое тело функции.
```

<a id="sym-1637021"></a>

## boost::describe::detail::cx_pmeq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/descriptor_by_pointer.hpp, строка 24 · function

```
bool boost::describe::detail::cx_pmeq(Pm p1,Pm p2)
```

Результат определяет оператор == для левого операнда p1 и правого операнда p2.

AST · строки 24–27

```
26 Возвращает p1 == p2
```

<a id="sym-1637022"></a>

## boost::describe::detail::cx_pmeq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/descriptor_by_pointer.hpp, строка 29 · function

```
bool boost::describe::detail::cx_pmeq(Pm1,Pm2)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-1637023"></a>

## boost::describe::detail::ipb_non_final::fn::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/compute_base_modifiers.hpp, строка 39 · prototype

```
std::true_type boost::describe::detail::ipb_non_final::fn::f(T *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637024"></a>

## boost::describe::detail::ipb_non_final::fn::g

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/compute_base_modifiers.hpp, строка 41 · prototype

```
decltype(f (x)) boost::describe::detail::ipb_non_final::fn::g(X x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637025"></a>

## boost::describe::detail::ipb_non_final::fn::g

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/compute_base_modifiers.hpp, строка 42 · prototype

```
std::false_type boost::describe::detail::ipb_non_final::fn::g(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637026"></a>

## boost::describe::detail::compute_base_modifiers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/compute_base_modifiers.hpp, строка 60 · function

```
unsigned boost::describe::detail::compute_base_modifiers()
```

AST · строки 60–63

```
62 Возвращает (is_public_base_of<B, C>::value? mod_public: (is_protected_base_of<B, C>::value? mod_protected: mod_private)) | (is_virtual_base_of<B, C>::value? mod_virtual: 0)
```

<a id="sym-1637027"></a>

## boost::describe::detail::cx_streq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/cx_streq.hpp, строка 19 · function

```
bool boost::describe::detail::cx_streq(char const * s1,char const * s2)
```

AST · строки 19–22

```
21 Возвращает s1[0] == s2[0] && ( s1[0] == 0 || cx_streq( s1 + 1, s2 + 1 ) )
```

<a id="sym-1637028"></a>

## boost::describe::detail::add_static_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/members.hpp, строка 21 · function

```
unsigned boost::describe::detail::add_static_modifier(Pm)
```

AST · строки 21–24

```
23 Возвращает std::is_member_pointer<Pm>::value? 0: mod_static
```

<a id="sym-1637029"></a>

## boost::describe::detail::add_function_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/members.hpp, строка 26 · function

```
unsigned boost::describe::detail::add_function_modifier(Pm)
```

AST · строки 26–29

```
28 Возвращает std::is_member_function_pointer<Pm>::value || std::is_function< std::remove_pointer_t<Pm> >::value? mod_function: 0
```

<a id="sym-1637030"></a>

## boost::describe::detail::member_descriptor::D::pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/members.hpp, строка 33 · prototype

```
decltype() pointer boost::describe::detail::member_descriptor::D::pointer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1637031"></a>

## boost::describe::detail::member_descriptor::D::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/members.hpp, строка 34 · prototype

```
decltype() name boost::describe::detail::member_descriptor::D::name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1637032"></a>

## boost::describe::detail::D::pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/members.hpp, строка 39 · prototype

```
decltype() member_descriptor<D,M>::pointer boost::describe::detail::D::pointer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1637033"></a>

## boost::describe::detail::D::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/members.hpp, строка 40 · prototype

```
decltype() member_descriptor<D,M>::name boost::describe::detail::D::name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1637034"></a>

## boost::describe::detail::member_descriptor_fn_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/members.hpp, строка 44 · function

```
auto boost::describe::detail::member_descriptor_fn_impl(int,T...)
```

AST · строки 44–47

```
46 Возвращает list<member_descriptor<T, M>...>()
```

<a id="sym-1637035"></a>

## boost::describe::detail::mfn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/members.hpp, строка 49 · function

```
auto boost::describe::detail::mfn(F C::* p)
```

AST · строки 49–49

```
49 Возвращает p
```

<a id="sym-1637036"></a>

## boost::describe::detail::mfn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/detail/members.hpp, строка 50 · function

```
auto boost::describe::detail::mfn(F * p)
```

AST · строки 50–50

```
50 Возвращает p
```

<a id="sym-1637037"></a>

## boost::describe::detail::enum_descriptor::D::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum.hpp, строка 31 · prototype

```
decltype() value boost::describe::detail::enum_descriptor::D::value()
```

Комментарий исходника

```
can't use auto here because of the need to supply the definitions below
```

<a id="sym-1637038"></a>

## boost::describe::detail::enum_descriptor::D::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum.hpp, строка 32 · prototype

```
decltype() name boost::describe::detail::enum_descriptor::D::name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1637039"></a>

## boost::describe::detail::D::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum.hpp, строка 37 · prototype

```
decltype() enum_descriptor<D>::value boost::describe::detail::D::value()
```

Комментарий исходника

```
GCC requires these definitions
```

<a id="sym-1637040"></a>

## boost::describe::detail::D::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum.hpp, строка 38 · prototype

```
decltype() enum_descriptor<D>::name boost::describe::detail::D::name()
```

Комментарий исходника

```
GCC requires these definitions
```

<a id="sym-1637041"></a>

## boost::describe::detail::enum_descriptor_fn_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum.hpp, строка 41 · function

```
auto boost::describe::detail::enum_descriptor_fn_impl(int,T...)
```

AST · строки 41–44

```
43 Возвращает list<enum_descriptor<T>...>()
```

<a id="sym-1637042"></a>

## boost::describe::enum_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum_from_string.hpp, строка 28 · function

```
bool boost::describe::enum_from_string(char const * name,E & e)
```

AST · строки 28–43

```
30 Объявляет — bool found = false;
32 Вызывает mp11::mp_for_each<De>([&](auto D){ if( !found && std::strcmp( D.name, name ) == 0 ) { found = true; e = D.value; } })
42 Возвращает found
```

<a id="sym-1637043"></a>

## boost::describe::enum_from_string::__anonb6b7258e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum_from_string.hpp, строка 32 · function

```
boost::describe::enum_from_string::__anonb6b7258e0102(auto D)
```

Лямбда AST · строки 32–40

```
32 Захват лямбды — [&]
34 Если ( !found && std::strcmp( D.name, name ) == 0 )
36   Записывает в found значение true
37   Записывает в e значение D.value
```

<a id="sym-1637044"></a>

## boost::describe::enum_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum_from_string.hpp, строка 51 · function

```
bool boost::describe::enum_from_string(S const & name,E & e)
```

AST · строки 51–66

```
53 Объявляет — bool found = false;
55 Вызывает mp11::mp_for_each<De>([&](auto D){ if( !found && name == D.name ) { found = true; e = D.value; } })
65 Возвращает found
```

<a id="sym-1637045"></a>

## boost::describe::enum_from_string::__anonb6b7258e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum_from_string.hpp, строка 55 · function

```
boost::describe::enum_from_string::__anonb6b7258e0202(auto D)
```

Лямбда AST · строки 55–63

```
55 Захват лямбды — [&]
57 Если ( !found && name == D.name )
59   Записывает в found значение true
60   Записывает в e значение D.value
```

<a id="sym-1637046"></a>

## boost::describe::enum_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum_to_string.hpp, строка 26 · function

```
char const * boost::describe::enum_to_string(E e,char const * def)
```

AST · строки 26–37

```
28 Объявляет — char const * r = def;
30 Вызывает mp11::mp_for_each<De>([&](auto D){ if( e == D.value ) r = D.name; })
36 Возвращает r
```

<a id="sym-1637047"></a>

## boost::describe::enum_to_string::__anonaf6907bd0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/enum_to_string.hpp, строка 30 · function

```
boost::describe::enum_to_string::__anonaf6907bd0102(auto D)
```

Лямбда AST · строки 30–34

```
30 Захват лямбды — [&]
32 Если ( e == D.value )
32   Записывает в r значение D.name
```

<a id="sym-1637048"></a>

## boost::describe::detail::cx_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/members.hpp, строка 68 · function

```
unsigned boost::describe::detail::cx_max(unsigned m1,unsigned m2)
```

AST · строки 68–71

```
70 Возвращает m1 > m2? m1: m2
```

<a id="sym-1637049"></a>

## boost::describe::detail::eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 35 · function

```
bool boost::describe::detail::eq(T const & t1,T const & t2)
```

AST · строки 35–53

```
37 Объявляет — bool r = true;
39 Вызывает mp11::mp_for_each<Bd>([&](auto D){ using B = typename decltype(D)::type; r = r && (B const&)t1 == (B const&)t2; })
46 Вызывает mp11::mp_for_each<Md>([&](auto D){ r = r && t1.*D.pointer == t2.*D.pointer; })
52 Возвращает r
```

<a id="sym-1637050"></a>

## boost::describe::detail::eq::__anon014aea4f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 39 · function

```
boost::describe::detail::eq::__anon014aea4f0102(auto D)
```

Лямбда AST · строки 39–44

```
39 Захват лямбды — [&]
41 Операция — using B = typename decltype(D)::type;
42 Записывает в r значение r && (B const&)t1 == (B const&)t2
```

<a id="sym-1637051"></a>

## boost::describe::detail::eq::__anon014aea4f0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 46 · function

```
boost::describe::detail::eq::__anon014aea4f0202(auto D)
```

Лямбда AST · строки 46–50

```
46 Захват лямбды — [&]
48 Записывает в r значение r && t1.*D.pointer == t2.*D.pointer
```

<a id="sym-1637052"></a>

## boost::describe::detail::lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 58 · function

```
bool boost::describe::detail::lt(T const & t1,T const & t2)
```

AST · строки 58–78

```
60 Объявляет — int r = 0;
62 Вызывает mp11::mp_for_each<Bd>([&](auto D){ using B = typename decltype(D)::type; if( r == 0 && (B const&)t1 < (B const&)t2 ) r = -1; if( r == 0 && (B const&)t2 < (B const&)t1 ) r = +1; })
70 Вызывает mp11::mp_for_each<Md>([&](auto D){ if( r == 0 && t1.*D.pointer < t2.*D.pointer ) r = -1; if( r == 0 && t2.*D.pointer < t1.*D.pointer ) r = +1; })
77 Возвращает r < 0
```

<a id="sym-1637053"></a>

## boost::describe::detail::lt::__anon014aea4f0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 62 · function

```
boost::describe::detail::lt::__anon014aea4f0302(auto D)
```

Лямбда AST · строки 62–68

```
62 Захват лямбды — [&]
64 Операция — using B = typename decltype(D)::type;
65 Если ( r == 0 && (B const&)t1 < (B const&)t2 )
65   Записывает в r значение -1
66 Если ( r == 0 && (B const&)t2 < (B const&)t1 )
66   Записывает в r значение +1
```

<a id="sym-1637054"></a>

## boost::describe::detail::lt::__anon014aea4f0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 70 · function

```
boost::describe::detail::lt::__anon014aea4f0402(auto D)
```

Лямбда AST · строки 70–75

```
70 Захват лямбды — [&]
72 Если ( r == 0 && t1.*D.pointer < t2.*D.pointer )
72   Записывает в r значение -1
73 Если ( r == 0 && t2.*D.pointer < t1.*D.pointer )
73   Записывает в r значение +1
```

<a id="sym-1637055"></a>

## boost::describe::detail::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 83 · function

```
void boost::describe::detail::print(Os & os,T const & t)
```

AST · строки 83–109

```
85 Операция — os << "{"
87 Объявляет — bool first = true;
89 Вызывает mp11::mp_for_each<Bd>([&](auto D){ if( !first ) { os << ", "; } first = false; using B = typename decltype(D)::type; os << (B const&)t; })
99 Вызывает mp11::mp_for_each<Md>([&](auto D){ if( !first ) { os << ", "; } first = false; os << "." << D.name << " = " << t.*D.pointer; })
108 Операция — os << "}"
```

<a id="sym-1637056"></a>

## boost::describe::detail::print::__anon014aea4f0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 89 · function

```
boost::describe::detail::print::__anon014aea4f0502(auto D)
```

Лямбда AST · строки 89–97

```
89 Захват лямбды — [&]
91 Если ( !first )
91   Операция — os << ", "
92 Записывает в first значение false
94 Операция — using B = typename decltype(D)::type;
95 Операция — os << (B const&)t
```

<a id="sym-1637057"></a>

## boost::describe::detail::print::__anon014aea4f0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 99 · function

```
boost::describe::detail::print::__anon014aea4f0602(auto D)
```

Лямбда AST · строки 99–106

```
99 Захват лямбды — [&]
101 Если ( !first )
101   Операция — os << ", "
102 Записывает в first значение false
104 Операция — os << "." << D.name << " = " << t.*D.pointer
```

<a id="sym-1637058"></a>

## boost::describe::operators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 118 · function

```
std::enable_if_t<has_describe_bases<T>::value && has_describe_members<T>::value &&!std::is_union<T>::value,bool> boost::describe::operators::operator ==(T const & t1,T const & t2)
```

Возвращает результат detail::eq с аргументами  t1, t2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает detail::eq( t1, t2 )
```

<a id="sym-1637059"></a>

## boost::describe::operators::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 125 · function

```
std::enable_if_t<has_describe_bases<T>::value && has_describe_members<T>::value &&!std::is_union<T>::value,bool> boost::describe::operators::operator !=(T const & t1,T const & t2)
```

AST · строки 125–128

```
127 Возвращает !detail::eq( t1, t2 )
```

<a id="sym-1637060"></a>

## boost::describe::operators::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 132 · function

```
std::enable_if_t<has_describe_bases<T>::value && has_describe_members<T>::value &&!std::is_union<T>::value,bool> boost::describe::operators::operator <(T const & t1,T const & t2)
```

Возвращает результат detail::lt с аргументами  t1, t2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает detail::lt( t1, t2 )
```

<a id="sym-1637061"></a>

## boost::describe::operators::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 139 · function

```
std::enable_if_t<has_describe_bases<T>::value && has_describe_members<T>::value &&!std::is_union<T>::value,bool> boost::describe::operators::operator >=(T const & t1,T const & t2)
```

AST · строки 139–142

```
141 Возвращает !detail::lt( t1, t2 )
```

<a id="sym-1637062"></a>

## boost::describe::operators::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 146 · function

```
std::enable_if_t<has_describe_bases<T>::value && has_describe_members<T>::value &&!std::is_union<T>::value,bool> boost::describe::operators::operator >(T const & t1,T const & t2)
```

Возвращает результат detail::lt с аргументами  t2, t1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает detail::lt( t2, t1 )
```

<a id="sym-1637063"></a>

## boost::describe::operators::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 153 · function

```
std::enable_if_t<has_describe_bases<T>::value && has_describe_members<T>::value &&!std::is_union<T>::value,bool> boost::describe::operators::operator <=(T const & t1,T const & t2)
```

AST · строки 153–156

```
155 Возвращает !detail::lt( t2, t1 )
```

<a id="sym-1637064"></a>

## boost::describe::operators::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/describe/operators.hpp, строка 161 · function

```
boost::describe::operators::operator <<(std::basic_ostream<Ch,Tr> & os,T const & t)
```

AST · строки 161–166

```
163 Вызывает os.width( 0 )
164 Вызывает detail::print( os, t )
165 Возвращает os
```

<a id="sym-1637065"></a>

## boost::any_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/algorithm.hpp, строка 59 · function

```
bool boost::any_if(InputIterator first,InputIterator last,Predicate p)
```

AST · строки 59–62

```
61 Возвращает std::find_if(first, last, p) != last
```

<a id="sym-1637066"></a>

## boost::any_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/algorithm.hpp, строка 65 · function

```
bool boost::any_if(const Container & c,Predicate p)
```

AST · строки 65–68

```
67 Возвращает any_if(boost::begin(c), boost::end(c), p)
```

<a id="sym-1637067"></a>

## boost::container_contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/algorithm.hpp, строка 71 · function

```
bool boost::container_contains(InputIterator first,InputIterator last,T value)
```

AST · строки 71–74

```
73 Возвращает std::find(first, last, value) != last
```

<a id="sym-1637068"></a>

## boost::container_contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/algorithm.hpp, строка 76 · function

```
bool boost::container_contains(const Container & c,const T & value)
```

AST · строки 76–79

```
78 Возвращает container_contains(boost::begin(c), boost::end(c), value)
```

<a id="sym-1637069"></a>

## boost::detail::allocator::partial_std_allocator_wrapper::partial_std_allocator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/allocator_utilities.hpp, строка 47 · function

```
boost::detail::allocator::partial_std_allocator_wrapper::partial_std_allocator_wrapper()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1637070"></a>

## boost::detail::allocator::partial_std_allocator_wrapper::partial_std_allocator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/allocator_utilities.hpp, строка 50 · function

```
boost::detail::allocator::partial_std_allocator_wrapper::partial_std_allocator_wrapper(const partial_std_allocator_wrapper<Other> &)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1637071"></a>

## boost::detail::allocator::partial_std_allocator_wrapper::partial_std_allocator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/allocator_utilities.hpp, строка 52 · function

```
boost::detail::allocator::partial_std_allocator_wrapper::partial_std_allocator_wrapper(const std::allocator<Type> & x)
```

AST · строки 52–55

```
52 Инициализирует — : std::allocator<Type>(x)
54 Пустое тело функции.
```

<a id="sym-1637072"></a>

## boost::detail::allocator::partial_std_allocator_wrapper::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/allocator_utilities.hpp, строка 62 · function

```
Type * boost::detail::allocator::partial_std_allocator_wrapper::allocate(std::size_t n,const void * hint=0)
```

AST · строки 62–66

```
64 Объявляет — std::allocator<Type>& a=*this;
65 Возвращает a.allocate(n,hint)
```

<a id="sym-1637073"></a>

## boost::detail::allocator::is_partial_std_allocator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/allocator_utilities.hpp, строка 85 · prototype

```
boost::detail::allocator::is_partial_std_allocator::BOOST_STATIC_CONSTANT(bool,value=(is_same<std::allocator<BOOST_DEDUCED_TYPENAME Allocator::value_type>,Allocator>::value)||(is_same<partial_std_allocator_wrapper<BOOST_DEDUCED_TYPENAME Allocator::value_type>,Allocator>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1637074"></a>

## boost::detail::allocator::is_partial_std_allocator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/allocator_utilities.hpp, строка 103 · prototype

```
boost::detail::allocator::is_partial_std_allocator::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1637075"></a>

## boost::detail::allocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/allocator_utilities.hpp, строка 157 · function

```
void boost::detail::allocator::construct(void * p,const Type & t)
```

AST · строки 157–160

```
159 Операция — new (p) Type(t)
```

<a id="sym-1637076"></a>

## boost::detail::allocator::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/allocator_utilities.hpp, строка 172 · function

```
void boost::detail::allocator::destroy(const Type * p)
```

AST · строки 172–181

```
175 Ветка препроцессора — #if BOOST_WORKAROUND(__SUNPRO_CC,BOOST_TESTED_AT(0x590))
176   Вызывает const_cast<Type*>(p)->~Type()
177   Ветка препроцессора — #else
178     Вызывает p->~Type()
```

<a id="sym-1637077"></a>

## boost::detail::basic_pointerbuf::basic_pointerbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 43 · function

```
boost::detail::basic_pointerbuf::basic_pointerbuf()
```

AST · строки 43–43

```
43 Инициализирует — : base_type()
43 Вызывает this_type::setbuf(0, 0)
```

<a id="sym-1637078"></a>

## boost::detail::basic_pointerbuf::getnext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 44 · function

```
const charT * boost::detail::basic_pointerbuf::getnext()
```

Возвращает результат this->gptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает this->gptr()
```

<a id="sym-1637079"></a>

## boost::detail::basic_pointerbuf::setbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 54 · prototype

```
base_type * boost::detail::basic_pointerbuf::setbuf(char_type * s,streamsize n)
```

Комментарий исходника

```
VC mistakenly assumes that `setbuf` and other functions are not referenced.
Marking those functions with `inline` suppresses the warnings.
There must be no harm from marking virtual functions as inline: inline virtual
call can be inlined ONLY when the compiler knows the "exact class".
```

<a id="sym-1637080"></a>

## boost::detail::basic_pointerbuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 55 · prototype

```
this_type::pos_type boost::detail::basic_pointerbuf::seekpos(pos_type sp,::std::ios_base::openmode which)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637081"></a>

## boost::detail::basic_pointerbuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 56 · prototype

```
this_type::pos_type boost::detail::basic_pointerbuf::seekoff(off_type off,::std::ios_base::seekdir way,::std::ios_base::openmode which)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637082"></a>

## boost::detail::basic_pointerbuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 59 · prototype

```
basic_pointerbuf & boost::detail::basic_pointerbuf::operator =(const basic_pointerbuf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637083"></a>

## boost::detail::basic_pointerbuf::basic_pointerbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 60 · prototype

```
boost::detail::basic_pointerbuf::basic_pointerbuf(const basic_pointerbuf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637084"></a>

## boost::detail::basic_pointerbuf::setbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 65 · function

```
BufferT * boost::detail::basic_pointerbuf::setbuf(char_type * s,streamsize n)
```

AST · строки 65–69

```
67 Вызывает this->setg(s, s, s + n)
68 Возвращает this
```

<a id="sym-1637085"></a>

## boost::detail::basic_pointerbuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 73 · function

```
basic_pointerbuf<charT,BufferT>::pos_type boost::detail::basic_pointerbuf::seekoff(off_type off,::std::ios_base::seekdir way,::std::ios_base::openmode which)
```

AST · строки 73–115

```
75 Операция — typedef ::std::ios_base::seekdir cast_type;
77 Если (which & ::std::ios_base::out)
78   Возвращает pos_type(off_type(-1))
79 Объявляет — std::ptrdiff_t size = this->egptr() - this->eback();
80 Объявляет — std::ptrdiff_t pos = this->gptr() - this->eback();
81 Объявляет — charT* g = this->eback();
82 Выбор ветви — switch(static_cast<cast_type>(way))
84   Ветка ::std::ios_base::beg
85     Если ((off < 0) || (off > size))
86       Возвращает pos_type(off_type(-1))
87     Иначе
88       Вызывает this->setg(g, g + off, g + size)
89     Выходит из ближайшего цикла или switch — break;
90   Ветка ::std::ios_base::end
91     Если ((off < 0) || (off > size))
92       Возвращает pos_type(off_type(-1))
93     Иначе
94       Вызывает this->setg(g, g + size - off, g + size)
95     Выходит из ближайшего цикла или switch — break;
96   Ветка ::std::ios_base::cur
98     Объявляет — std::ptrdiff_t newpos = static_cast<std::ptrdiff_t>(pos + off);
99     Если ((newpos < 0) || (newpos > size))
100       Возвращает pos_type(off_type(-1))
101     Иначе
102       Вызывает this->setg(g, g + newpos, g + size)
103     Выходит из ближайшего цикла или switch — break;
105   Ветка default
105     Операция — ;
107 Ветка препроцессора — #ifdef BOOST_MSVC
108   Операция — #pragma warning(push)
109   Операция — #pragma warning(disable:4244)
111 Возвращает static_cast<pos_type>(this->gptr() - this->eback())
112 Ветка препроцессора — #ifdef BOOST_MSVC
113   Операция — #pragma warning(pop)
```

<a id="sym-1637086"></a>

## boost::detail::basic_pointerbuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/basic_pointerbuf.hpp, строка 119 · function

```
basic_pointerbuf<charT,BufferT>::pos_type boost::detail::basic_pointerbuf::seekpos(pos_type sp,::std::ios_base::openmode which)
```

AST · строки 119–130

```
121 Если (which & ::std::ios_base::out)
122   Возвращает pos_type(off_type(-1))
123 Объявляет — off_type size = static_cast<off_type>(this->egptr() - this->eback());
124 Объявляет — charT* g = this->eback();
125 Если (off_type(sp) <= size)
127   Вызывает this->setg(g, g + off_type(sp), g + size)
129 Возвращает pos_type(off_type(-1))
```

<a id="sym-1637087"></a>

## boost::detail::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/binary_search.hpp, строка 37 · function

```
ForwardIter boost::detail::lower_bound(ForwardIter first,ForwardIter last,const Tp & val)
```

AST · строки 37–59

```
40 Операция — typedef std::iterator_traits<ForwardIter> traits;
42 Объявляет — typename traits::difference_type len = std::distance(first, last);
43 Объявляет — typename traits::difference_type half;
44 Объявляет — ForwardIter middle;
46 Цикл с условием — while (len > 0)
47   Записывает в half значение len >> 1
48   Записывает в middle значение first
49   Вызывает std::advance(middle, half)
50   Если (*middle < val)
51     Записывает в first значение middle
52     Операция — ++first
53     Записывает в len значение len - half - 1
55   Иначе
56     Записывает в len значение half
58 Возвращает first
```

<a id="sym-1637088"></a>

## boost::detail::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/binary_search.hpp, строка 62 · function

```
ForwardIter boost::detail::lower_bound(ForwardIter first,ForwardIter last,const Tp & val,Compare comp)
```

AST · строки 62–84

```
65 Операция — typedef std::iterator_traits<ForwardIter> traits;
67 Объявляет — typename traits::difference_type len = std::distance(first, last);
68 Объявляет — typename traits::difference_type half;
69 Объявляет — ForwardIter middle;
71 Цикл с условием — while (len > 0)
72   Записывает в half значение len >> 1
73   Записывает в middle значение first
74   Вызывает std::advance(middle, half)
75   Если (comp(*middle, val))
76     Записывает в first значение middle
77     Операция — ++first
78     Записывает в len значение len - half - 1
80   Иначе
81     Записывает в len значение half
83 Возвращает first
```

<a id="sym-1637089"></a>

## boost::detail::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/binary_search.hpp, строка 87 · function

```
ForwardIter boost::detail::upper_bound(ForwardIter first,ForwardIter last,const Tp & val)
```

AST · строки 87–109

```
90 Операция — typedef std::iterator_traits<ForwardIter> traits;
92 Объявляет — typename traits::difference_type len = std::distance(first, last);
93 Объявляет — typename traits::difference_type half;
94 Объявляет — ForwardIter middle;
96 Цикл с условием — while (len > 0)
97   Записывает в half значение len >> 1
98   Записывает в middle значение first
99   Вызывает std::advance(middle, half)
100   Если (val < *middle)
101     Записывает в len значение half
102   Иначе
103     Записывает в first значение middle
104     Операция — ++first
105     Записывает в len значение len - half - 1
108 Возвращает first
```

<a id="sym-1637090"></a>

## boost::detail::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/binary_search.hpp, строка 112 · function

```
ForwardIter boost::detail::upper_bound(ForwardIter first,ForwardIter last,const Tp & val,Compare comp)
```

AST · строки 112–134

```
115 Операция — typedef std::iterator_traits<ForwardIter> traits;
117 Объявляет — typename traits::difference_type len = std::distance(first, last);
118 Объявляет — typename traits::difference_type half;
119 Объявляет — ForwardIter middle;
121 Цикл с условием — while (len > 0)
122   Записывает в half значение len >> 1
123   Записывает в middle значение first
124   Вызывает std::advance(middle, half)
125   Если (comp(val, *middle))
126     Записывает в len значение half
127   Иначе
128     Записывает в first значение middle
129     Операция — ++first
130     Записывает в len значение len - half - 1
133 Возвращает first
```

<a id="sym-1637091"></a>

## boost::detail::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/binary_search.hpp, строка 138 · function

```
std::pair<ForwardIter,ForwardIter> boost::detail::equal_range(ForwardIter first,ForwardIter last,const Tp & val)
```

AST · строки 138–165

```
140 Операция — typedef std::iterator_traits<ForwardIter> traits;
142 Объявляет — typename traits::difference_type len = std::distance(first, last);
143 Объявляет — typename traits::difference_type half;
144 Объявляет — ForwardIter middle, left, right;
146 Цикл с условием — while (len > 0)
147   Записывает в half значение len >> 1
148   Записывает в middle значение first
149   Вызывает std::advance(middle, half)
150   Если (*middle < val)
151     Записывает в first значение middle
152     Операция — ++first
153     Записывает в len значение len - half - 1
155   Иначе
155     Если (val < *middle)
156       Записывает в len значение half
157     Иначе
158       Записывает в left значение boost::detail::lower_bound(first, middle, val)
159       Вызывает std::advance(first, len)
160       Записывает в right значение boost::detail::upper_bound(++middle, first, val)
161       Возвращает std::pair<ForwardIter, ForwardIter>(left, right)
164 Возвращает std::pair<ForwardIter, ForwardIter>(first, first)
```

<a id="sym-1637092"></a>

## boost::detail::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/binary_search.hpp, строка 169 · function

```
std::pair<ForwardIter,ForwardIter> boost::detail::equal_range(ForwardIter first,ForwardIter last,const Tp & val,Compare comp)
```

AST · строки 169–197

```
172 Операция — typedef std::iterator_traits<ForwardIter> traits;
174 Объявляет — typename traits::difference_type len = std::distance(first, last);
175 Объявляет — typename traits::difference_type half;
176 Объявляет — ForwardIter middle, left, right;
178 Цикл с условием — while (len > 0)
179   Записывает в half значение len >> 1
180   Записывает в middle значение first
181   Вызывает std::advance(middle, half)
182   Если (comp(*middle, val))
183     Записывает в first значение middle
184     Операция — ++first
185     Записывает в len значение len - half - 1
187   Иначе
187     Если (comp(val, *middle))
188       Записывает в len значение half
189     Иначе
190       Записывает в left значение boost::detail::lower_bound(first, middle, val, comp)
191       Вызывает std::advance(first, len)
192       Записывает в right значение boost::detail::upper_bound(++middle, first, val, comp)
193       Возвращает std::pair<ForwardIter, ForwardIter>(left, right)
196 Возвращает std::pair<ForwardIter, ForwardIter>(first, first)
```

<a id="sym-1637093"></a>

## boost::detail::binary_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/binary_search.hpp, строка 200 · function

```
bool boost::detail::binary_search(ForwardIter first,ForwardIter last,const Tp & val)
```

AST · строки 200–204

```
202 Объявляет — ForwardIter i = boost::detail::lower_bound(first, last, val);
203 Возвращает i != last && !(val < *i)
```

<a id="sym-1637094"></a>

## boost::detail::binary_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/binary_search.hpp, строка 207 · function

```
bool boost::detail::binary_search(ForwardIter first,ForwardIter last,const Tp & val,Compare comp)
```

AST · строки 207–212

```
210 Объявляет — ForwardIter i = boost::detail::lower_bound(first, last, val, comp);
211 Возвращает i != last && !comp(val, *i)
```

<a id="sym-1637095"></a>

## boost::detail::report_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/catch_exceptions.hpp, строка 45 · function

```
void boost::detail::report_exception(std::ostream & os,const char * name,const char * info)
```

AST · строки 45–47

```
47 Операция — os << "\n** uncaught exception: " << name << " " << info << std::endl
```

<a id="sym-1637096"></a>

## boost::catch_exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/catch_exceptions.hpp, строка 53 · function

```
int boost::catch_exceptions(Generator function_object,std::ostream & out,std::ostream & err)
```

AST с фрагментами · строки 53–138

```
56 Объявляет — int result = 0;
57 Объявляет — bool exception_thrown = true;
59 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
60   Защищённый блок — try
62     Операция — #endif
63     Записывает в result значение function_object()
64     Записывает в exception_thrown значение false
65     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
76     Обработчик исключения — catch ( const char * ex )
77       Вызывает detail::report_exception( out, "", ex )
78     Обработчик исключения — catch ( const std::string & ex )
79       Вызывает detail::report_exception( out, "", ex.c_str() )
82     Обработчик исключения — catch ( const std::bad_alloc & ex )
83       Вызывает detail::report_exception( out, "std::bad_alloc:", ex.what() )
85   Ветка препроцессора — # ifndef BOOST_BUILT_IN_EXCEPTIONS_MISSING_WHAT
86     Вложенное определение — catch ( const std::bad_cast & ex )
88     Вложенное определение — catch ( const std::bad_typeid & ex )
90     Ветка препроцессора — # else
91       Вложенное определение — catch ( const std::bad_cast & )
93       Вложенное определение — catch ( const std::bad_typeid & )
97   Вложенное определение — catch ( const std::bad_exception & ex )
99   Вложенное определение — catch ( const std::domain_error & ex )
101   Вложенное определение — catch ( const std::invalid_argument & ex )
103   Вложенное определение — catch ( const std::length_error & ex )
105   Вложенное определение — catch ( const std::out_of_range & ex )
107   Вложенное определение — catch ( const std::range_error & ex )
109   Вложенное определение — catch ( const std::overflow_error & ex )
111   Вложенное определение — catch ( const std::underflow_error & ex )
113   Вложенное определение — catch ( const std::logic_error & ex )
115   Вложенное определение — catch ( const std::runtime_error & ex )
117   Вложенное определение — catch ( const std::exception & ex )
120   Вложенное определение — catch ( ... )
124 Если ( exception_thrown )
124   Записывает в result значение boost::exit_exception_failure
126 Если ( result != 0 && result != exit_success )
128   Операция — out << std::endl << "**** returning with error code " << result << std::endl
130   Операция — err << "**********  errors detected; see stdout for details  ***********" << std::endl
134 Ветка препроцессора — #if !defined(BOOST_NO_CPP_MAIN_SUCCESS_MESSAGE)
135   Операция — else { out << std::flush << "no errors detected" << std::endl; }
137 Возвращает result
```

<a id="sym-1637097"></a>

## boost::details::cp_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 94 · function

```
void boost::details::cp_swap(T & t1,T & t2)
```

AST · строки 94–100

```
96 Ветка препроцессора — #ifndef __GNUC__
97   Объявляет — using std::swap;
99 Вызывает swap(t1, t2)
```

<a id="sym-1637098"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 117 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1637099"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 119 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x,second_param_type y)
```

AST · строки 119–120

```
120 Инициализирует — : first_(x), second_(y)
120 Пустое тело функции.
```

<a id="sym-1637100"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 122 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x)
```

AST · строки 122–123

```
123 Инициализирует — : first_(x)
123 Пустое тело функции.
```

<a id="sym-1637101"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 125 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(second_param_type y)
```

AST · строки 125–126

```
126 Инициализирует — : second_(y)
126 Пустое тело функции.
```

<a id="sym-1637102"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 128 · function

```
first_reference boost::details::compressed_pair_imp::first()
```

AST · строки 128–128

```
128 Возвращает first_
```

<a id="sym-1637103"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 129 · function

```
first_const_reference boost::details::compressed_pair_imp::first() const
```

AST · строки 129–129

```
129 Возвращает first_
```

<a id="sym-1637104"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 131 · function

```
second_reference boost::details::compressed_pair_imp::second()
```

AST · строки 131–131

```
131 Возвращает second_
```

<a id="sym-1637105"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 132 · function

```
second_const_reference boost::details::compressed_pair_imp::second() const
```

AST · строки 132–132

```
132 Возвращает second_
```

<a id="sym-1637106"></a>

## boost::details::compressed_pair_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 134 · function

```
void boost::details::compressed_pair_imp::swap(::boost::compressed_pair<T1,T2> & y)
```

AST · строки 134–138

```
136 Вызывает cp_swap(first_, y.first())
137 Вызывает cp_swap(second_, y.second())
```

<a id="sym-1637107"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 160 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1637108"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 162 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x,second_param_type y)
```

AST · строки 162–163

```
163 Инициализирует — : first_type(x), second_(y)
163 Пустое тело функции.
```

<a id="sym-1637109"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 165 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x)
```

AST · строки 165–166

```
166 Инициализирует — : first_type(x)
166 Пустое тело функции.
```

<a id="sym-1637110"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 168 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(second_param_type y)
```

AST · строки 168–169

```
169 Инициализирует — : second_(y)
169 Пустое тело функции.
```

<a id="sym-1637111"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 171 · function

```
first_reference boost::details::compressed_pair_imp::first()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 171–171

```
171 Возвращает *this
```

<a id="sym-1637112"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 172 · function

```
first_const_reference boost::details::compressed_pair_imp::first() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 172–172

```
172 Возвращает *this
```

<a id="sym-1637113"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 174 · function

```
second_reference boost::details::compressed_pair_imp::second()
```

AST · строки 174–174

```
174 Возвращает second_
```

<a id="sym-1637114"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 175 · function

```
second_const_reference boost::details::compressed_pair_imp::second() const
```

AST · строки 175–175

```
175 Возвращает second_
```

<a id="sym-1637115"></a>

## boost::details::compressed_pair_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 177 · function

```
void boost::details::compressed_pair_imp::swap(::boost::compressed_pair<T1,T2> & y)
```

AST · строки 177–181

```
180 Вызывает cp_swap(second_, y.second())
```

<a id="sym-1637116"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 202 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp()
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1637117"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 204 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x,second_param_type y)
```

AST · строки 204–205

```
205 Инициализирует — : second_type(y), first_(x)
205 Пустое тело функции.
```

<a id="sym-1637118"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 207 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x)
```

AST · строки 207–208

```
208 Инициализирует — : first_(x)
208 Пустое тело функции.
```

<a id="sym-1637119"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 210 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(second_param_type y)
```

AST · строки 210–211

```
211 Инициализирует — : second_type(y)
211 Пустое тело функции.
```

<a id="sym-1637120"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 213 · function

```
first_reference boost::details::compressed_pair_imp::first()
```

AST · строки 213–213

```
213 Возвращает first_
```

<a id="sym-1637121"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 214 · function

```
first_const_reference boost::details::compressed_pair_imp::first() const
```

AST · строки 214–214

```
214 Возвращает first_
```

<a id="sym-1637122"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 216 · function

```
second_reference boost::details::compressed_pair_imp::second()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 216–216

```
216 Возвращает *this
```

<a id="sym-1637123"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 217 · function

```
second_const_reference boost::details::compressed_pair_imp::second() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 217–217

```
217 Возвращает *this
```

<a id="sym-1637124"></a>

## boost::details::compressed_pair_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 219 · function

```
void boost::details::compressed_pair_imp::swap(::boost::compressed_pair<T1,T2> & y)
```

AST · строки 219–223

```
222 Вызывает cp_swap(first_, y.first())
```

<a id="sym-1637125"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 246 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp()
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-1637126"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 248 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x,second_param_type y)
```

AST · строки 248–249

```
249 Инициализирует — : first_type(x), second_type(y)
249 Пустое тело функции.
```

<a id="sym-1637127"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 251 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x)
```

AST · строки 251–252

```
252 Инициализирует — : first_type(x)
252 Пустое тело функции.
```

<a id="sym-1637128"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 254 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(second_param_type y)
```

AST · строки 254–255

```
255 Инициализирует — : second_type(y)
255 Пустое тело функции.
```

<a id="sym-1637129"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 257 · function

```
first_reference boost::details::compressed_pair_imp::first()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 257–257

```
257 Возвращает *this
```

<a id="sym-1637130"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 258 · function

```
first_const_reference boost::details::compressed_pair_imp::first() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 258–258

```
258 Возвращает *this
```

<a id="sym-1637131"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 260 · function

```
second_reference boost::details::compressed_pair_imp::second()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 260–260

```
260 Возвращает *this
```

<a id="sym-1637132"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 261 · function

```
second_const_reference boost::details::compressed_pair_imp::second() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 261–261

```
261 Возвращает *this
```

<a id="sym-1637133"></a>

## boost::details::compressed_pair_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 264 · function

```
void boost::details::compressed_pair_imp::swap(::boost::compressed_pair<T1,T2> &)
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1637134"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 288 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1637135"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 290 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x,second_param_type y)
```

AST · строки 290–291

```
291 Инициализирует — : first_type(x), m_second(y)
291 Пустое тело функции.
```

<a id="sym-1637136"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 293 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x)
```

AST · строки 293–294

```
294 Инициализирует — : first_type(x), m_second(x)
294 Пустое тело функции.
```

<a id="sym-1637137"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 296 · function

```
first_reference boost::details::compressed_pair_imp::first()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 296–296

```
296 Возвращает *this
```

<a id="sym-1637138"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 297 · function

```
first_const_reference boost::details::compressed_pair_imp::first() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 297–297

```
297 Возвращает *this
```

<a id="sym-1637139"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 299 · function

```
second_reference boost::details::compressed_pair_imp::second()
```

AST · строки 299–299

```
299 Возвращает m_second
```

<a id="sym-1637140"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 300 · function

```
second_const_reference boost::details::compressed_pair_imp::second() const
```

AST · строки 300–300

```
300 Возвращает m_second
```

<a id="sym-1637141"></a>

## boost::details::compressed_pair_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 302 · function

```
void boost::details::compressed_pair_imp::swap(::boost::compressed_pair<T1,T2> &)
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-1637142"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 322 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp()
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-1637143"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 324 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x,second_param_type y)
```

AST · строки 324–325

```
325 Инициализирует — : first_(x), second_(y)
325 Пустое тело функции.
```

<a id="sym-1637144"></a>

## boost::details::compressed_pair_imp::compressed_pair_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 327 · function

```
boost::details::compressed_pair_imp::compressed_pair_imp(first_param_type x)
```

AST · строки 327–328

```
328 Инициализирует — : first_(x), second_(x)
328 Пустое тело функции.
```

<a id="sym-1637145"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 330 · function

```
first_reference boost::details::compressed_pair_imp::first()
```

AST · строки 330–330

```
330 Возвращает first_
```

<a id="sym-1637146"></a>

## boost::details::compressed_pair_imp::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 331 · function

```
first_const_reference boost::details::compressed_pair_imp::first() const
```

AST · строки 331–331

```
331 Возвращает first_
```

<a id="sym-1637147"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 333 · function

```
second_reference boost::details::compressed_pair_imp::second()
```

AST · строки 333–333

```
333 Возвращает second_
```

<a id="sym-1637148"></a>

## boost::details::compressed_pair_imp::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 334 · function

```
second_const_reference boost::details::compressed_pair_imp::second() const
```

AST · строки 334–334

```
334 Возвращает second_
```

<a id="sym-1637149"></a>

## boost::details::compressed_pair_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 336 · function

```
void boost::details::compressed_pair_imp::swap(::boost::compressed_pair<T1,T2> & y)
```

AST · строки 336–340

```
338 Вызывает cp_swap(first_, y.first())
339 Вызывает cp_swap(second_, y.second())
```

<a id="sym-1637150"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 378 · function

```
boost::compressed_pair::compressed_pair()
```

AST · строки 378–378

```
378 Инициализирует — : base()
378 Пустое тело функции.
```

<a id="sym-1637151"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 379 · function

```
boost::compressed_pair::compressed_pair(first_param_type x,second_param_type y)
```

AST · строки 379–379

```
379 Инициализирует — : base(x, y)
379 Пустое тело функции.
```

<a id="sym-1637152"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 380 · function

```
boost::compressed_pair::compressed_pair(first_param_type x)
```

AST · строки 380–380

```
380 Инициализирует — : base(x)
380 Пустое тело функции.
```

<a id="sym-1637153"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 381 · function

```
boost::compressed_pair::compressed_pair(second_param_type y)
```

AST · строки 381–381

```
381 Инициализирует — : base(y)
381 Пустое тело функции.
```

<a id="sym-1637154"></a>

## boost::compressed_pair::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 383 · function

```
first_reference boost::compressed_pair::first()
```

Возвращает результат base::first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает base::first()
```

<a id="sym-1637155"></a>

## boost::compressed_pair::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 384 · function

```
first_const_reference boost::compressed_pair::first() const
```

Возвращает результат base::first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает base::first()
```

<a id="sym-1637156"></a>

## boost::compressed_pair::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 386 · function

```
second_reference boost::compressed_pair::second()
```

Возвращает результат base::second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает base::second()
```

<a id="sym-1637157"></a>

## boost::compressed_pair::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 387 · function

```
second_const_reference boost::compressed_pair::second() const
```

Возвращает результат base::second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает base::second()
```

<a id="sym-1637158"></a>

## boost::compressed_pair::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 389 · function

```
void boost::compressed_pair::swap(compressed_pair & y)
```

Передаёт управление base::swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 389–389

```
389 Вызывает base::swap(y)
```

<a id="sym-1637159"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 425 · function

```
boost::compressed_pair::compressed_pair()
```

AST · строки 425–425

```
425 Инициализирует — : base()
425 Пустое тело функции.
```

<a id="sym-1637160"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 426 · function

```
boost::compressed_pair::compressed_pair(first_param_type x,second_param_type y)
```

AST · строки 426–426

```
426 Инициализирует — : base(x, y)
426 Пустое тело функции.
```

<a id="sym-1637161"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 430 · function

```
boost::compressed_pair::compressed_pair(first_param_type x)
```

AST · строки 430–430

```
430 Инициализирует — : base(x)
430 Пустое тело функции.
```

<a id="sym-1637162"></a>

## boost::compressed_pair::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 432 · function

```
first_reference boost::compressed_pair::first()
```

Возвращает результат base::first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–432

```
432 Возвращает base::first()
```

<a id="sym-1637163"></a>

## boost::compressed_pair::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 433 · function

```
first_const_reference boost::compressed_pair::first() const
```

Возвращает результат base::first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–433

```
433 Возвращает base::first()
```

<a id="sym-1637164"></a>

## boost::compressed_pair::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 435 · function

```
second_reference boost::compressed_pair::second()
```

Возвращает результат base::second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–435

```
435 Возвращает base::second()
```

<a id="sym-1637165"></a>

## boost::compressed_pair::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 436 · function

```
second_const_reference boost::compressed_pair::second() const
```

Возвращает результат base::second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает base::second()
```

<a id="sym-1637166"></a>

## boost::compressed_pair::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 438 · function

```
void boost::compressed_pair::swap(::boost::compressed_pair<T,T> & y)
```

Передаёт управление base::swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 438–438

```
438 Вызывает base::swap(y)
```

<a id="sym-1637167"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/compressed_pair.hpp, строка 444 · function

```
void boost::swap(compressed_pair<T1,T2> & x,compressed_pair<T1,T2> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 444–447

```
446 Вызывает x.swap(y)
```

<a id="sym-1637168"></a>

## fegetexceptflag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 29 · prototype

```
int fegetexceptflag(fexcept_t *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637169"></a>

## fesetexceptflag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 30 · prototype

```
int fesetexceptflag(__const fexcept_t *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637170"></a>

## feclearexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 31 · prototype

```
int feclearexcept(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637171"></a>

## feraiseexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 32 · prototype

```
int feraiseexcept(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637172"></a>

## fetestexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 33 · prototype

```
int fetestexcept(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637173"></a>

## fegetround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 34 · prototype

```
int fegetround(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637174"></a>

## fesetround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 35 · prototype

```
int fesetround(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637175"></a>

## fegetenv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 36 · prototype

```
int fegetenv(fenv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637176"></a>

## fesetenv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 37 · prototype

```
int fesetenv(__const fenv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637177"></a>

## feupdateenv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 38 · prototype

```
int feupdateenv(__const fenv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637178"></a>

## feholdexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 39 · prototype

```
int feholdexcept(fenv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637179"></a>

## feenableexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 42 · prototype

```
int feenableexcept(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637180"></a>

## fedisableexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 43 · prototype

```
int fedisableexcept(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637181"></a>

## fegetexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/fenv.hpp, строка 44 · prototype

```
int fegetexcept(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637182"></a>

## boost::detail::identifier::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 38 · function

```
const value_type boost::detail::identifier::value() const
```

AST · строки 38–38

```
38 Возвращает m_value
```

<a id="sym-1637183"></a>

## boost::detail::identifier::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 39 · function

```
void boost::detail::identifier::assign(value_type v)
```

Выполняет присваивание m_value из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в m_value значение v
```

<a id="sym-1637184"></a>

## boost::detail::identifier::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 41 · function

```
bool boost::detail::identifier::operator ==(const D & rhs) const
```

Результат определяет оператор == для левого операнда m_value и правого операнда rhs.m_value.

AST · строки 41–41

```
41 Возвращает m_value == rhs.m_value
```

<a id="sym-1637185"></a>

## boost::detail::identifier::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 42 · function

```
bool boost::detail::identifier::operator !=(const D & rhs) const
```

Результат определяет оператор != для левого операнда m_value и правого операнда rhs.m_value.

AST · строки 42–42

```
42 Возвращает m_value != rhs.m_value
```

<a id="sym-1637186"></a>

## boost::detail::identifier::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 43 · function

```
bool boost::detail::identifier::operator <(const D & rhs) const
```

Результат определяет оператор < для левого операнда m_value и правого операнда rhs.m_value.

AST · строки 43–43

```
43 Возвращает m_value < rhs.m_value
```

<a id="sym-1637187"></a>

## boost::detail::identifier::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 44 · function

```
bool boost::detail::identifier::operator <=(const D & rhs) const
```

Результат определяет оператор <= для левого операнда m_value и правого операнда rhs.m_value.

AST · строки 44–44

```
44 Возвращает m_value <= rhs.m_value
```

<a id="sym-1637188"></a>

## boost::detail::identifier::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 45 · function

```
bool boost::detail::identifier::operator >(const D & rhs) const
```

Результат определяет оператор > для левого операнда m_value и правого операнда rhs.m_value.

AST · строки 45–45

```
45 Возвращает m_value > rhs.m_value
```

<a id="sym-1637189"></a>

## boost::detail::identifier::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 46 · function

```
bool boost::detail::identifier::operator >=(const D & rhs) const
```

Результат определяет оператор >= для левого операнда m_value и правого операнда rhs.m_value.

AST · строки 46–46

```
46 Возвращает m_value >= rhs.m_value
```

<a id="sym-1637190"></a>

## boost::detail::identifier::unspecified_bool_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 49 · function

```
void boost::detail::identifier::unspecified_bool_true(D)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1637191"></a>

## boost::detail::identifier::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 52 · function

```
boost::detail::identifier::operator unspecified_bool_type() const
```

Границы Ctags · строки 52–52

```
52 Возвращает m_value == value_type() ? 0 : unspecified_bool_true
```

<a id="sym-1637192"></a>

## boost::detail::identifier::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 53 · function

```
bool boost::detail::identifier::operator !() const
```

AST · строки 53–53

```
53 Возвращает m_value == value_type()
```

<a id="sym-1637193"></a>

## boost::detail::identifier::identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 57 · function

```
boost::detail::identifier::identifier()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1637194"></a>

## boost::detail::identifier::identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/identifier.hpp, строка 58 · function

```
boost::detail::identifier::identifier(value_type v)
```

AST · строки 58–58

```
58 Инициализирует — : m_value(v)
58 Пустое тело функции.
```

<a id="sym-1637195"></a>

## _InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 115 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl _InterlockedIncrement(BOOST_INTERLOCKED_LONG32 volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637196"></a>

## _InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 116 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl _InterlockedDecrement(BOOST_INTERLOCKED_LONG32 volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637197"></a>

## _InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 117 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl _InterlockedCompareExchange(BOOST_INTERLOCKED_LONG32 volatile *,BOOST_INTERLOCKED_LONG32,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637198"></a>

## _InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 118 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl _InterlockedExchange(BOOST_INTERLOCKED_LONG32 volatile *,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637199"></a>

## _InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 119 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl _InterlockedExchangeAdd(BOOST_INTERLOCKED_LONG32 volatile *,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637200"></a>

## InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 136 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl InterlockedIncrement(BOOST_INTERLOCKED_LONG32 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637201"></a>

## InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 137 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl InterlockedDecrement(BOOST_INTERLOCKED_LONG32 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637202"></a>

## InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 138 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl InterlockedCompareExchange(BOOST_INTERLOCKED_LONG32 *,BOOST_INTERLOCKED_LONG32,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637203"></a>

## InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 139 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl InterlockedExchange(BOOST_INTERLOCKED_LONG32 *,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637204"></a>

## InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 140 · prototype

```
BOOST_INTERLOCKED_LONG32 __cdecl InterlockedExchangeAdd(BOOST_INTERLOCKED_LONG32 *,BOOST_INTERLOCKED_LONG32)
```

[Одноимённые определения макроса](macros.md#macro-709)

<a id="sym-1637205"></a>

## _InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 168 · prototype

```
BOOST_INTERLOCKED_LONG32 BOOST_INTERLOCKED_CLRCALL_PURE_OR_CDECL _InterlockedIncrement(BOOST_INTERLOCKED_LONG32 volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637206"></a>

## _InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 169 · prototype

```
BOOST_INTERLOCKED_LONG32 BOOST_INTERLOCKED_CLRCALL_PURE_OR_CDECL _InterlockedDecrement(BOOST_INTERLOCKED_LONG32 volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637207"></a>

## _InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 170 · prototype

```
BOOST_INTERLOCKED_LONG32 BOOST_INTERLOCKED_CLRCALL_PURE_OR_CDECL _InterlockedCompareExchange(BOOST_INTERLOCKED_LONG32 volatile *,BOOST_INTERLOCKED_LONG32,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637208"></a>

## _InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 171 · prototype

```
BOOST_INTERLOCKED_LONG32 BOOST_INTERLOCKED_CLRCALL_PURE_OR_CDECL _InterlockedExchange(BOOST_INTERLOCKED_LONG32 volatile *,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637209"></a>

## _InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 172 · prototype

```
BOOST_INTERLOCKED_LONG32 BOOST_INTERLOCKED_CLRCALL_PURE_OR_CDECL _InterlockedExchangeAdd(BOOST_INTERLOCKED_LONG32 volatile *,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637210"></a>

## _InterlockedCompareExchangePointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 184 · prototype

```
void * BOOST_INTERLOCKED_CLRCALL_PURE_OR_CDECL _InterlockedCompareExchangePointer(void * volatile *,void *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637211"></a>

## _InterlockedExchangePointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 185 · prototype

```
void * BOOST_INTERLOCKED_CLRCALL_PURE_OR_CDECL _InterlockedExchangePointer(void * volatile *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637212"></a>

## boost::detail::InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 229 · prototype

```
BOOST_INTERLOCKED_IMPORT BOOST_INTERLOCKED_LONG32 __stdcall boost::detail::InterlockedIncrement(BOOST_INTERLOCKED_LONG32 volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637213"></a>

## boost::detail::InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 230 · prototype

```
BOOST_INTERLOCKED_IMPORT BOOST_INTERLOCKED_LONG32 __stdcall boost::detail::InterlockedDecrement(BOOST_INTERLOCKED_LONG32 volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637214"></a>

## boost::detail::InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 231 · prototype

```
BOOST_INTERLOCKED_IMPORT BOOST_INTERLOCKED_LONG32 __stdcall boost::detail::InterlockedCompareExchange(BOOST_INTERLOCKED_LONG32 volatile *,BOOST_INTERLOCKED_LONG32,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637215"></a>

## boost::detail::InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 232 · prototype

```
BOOST_INTERLOCKED_IMPORT BOOST_INTERLOCKED_LONG32 __stdcall boost::detail::InterlockedExchange(BOOST_INTERLOCKED_LONG32 volatile *,BOOST_INTERLOCKED_LONG32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637216"></a>

## boost::detail::InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 233 · prototype

```
BOOST_INTERLOCKED_IMPORT BOOST_INTERLOCKED_LONG32 __stdcall boost::detail::InterlockedExchangeAdd(BOOST_INTERLOCKED_LONG32 volatile *,BOOST_INTERLOCKED_LONG32)
```

[Одноимённые определения макроса](macros.md#macro-709)

<a id="sym-1637217"></a>

## boost::detail::InterlockedCompareExchangePointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 236 · prototype

```
BOOST_INTERLOCKED_IMPORT void * __stdcall boost::detail::InterlockedCompareExchangePointer(void * volatile *,void *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637218"></a>

## boost::detail::InterlockedExchangePointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/interlocked.hpp, строка 237 · prototype

```
BOOST_INTERLOCKED_IMPORT void * __stdcall boost::detail::InterlockedExchangePointer(void * volatile *,void *)
```

[Одноимённые определения макроса](macros.md#macro-710)

<a id="sym-1637219"></a>

## boost::detail::is_incrementable_::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_incrementable.hpp, строка 29 · prototype

```
boost::detail::is_incrementable_::any::any(T const &)
```

Комментарий исходника

```
any soaks up implicit conversions and makes the following
operator++ less-preferred than any other such operator that
might be found via ADL.
```

<a id="sym-1637220"></a>

## boost::detail::is_incrementable_2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_incrementable.hpp, строка 38 · prototype

```
is_incrementable_::tag boost::detail::is_incrementable_2::operator ++(is_incrementable_::any const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637221"></a>

## boost::detail::is_incrementable_2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_incrementable.hpp, строка 39 · prototype

```
is_incrementable_::tag boost::detail::is_incrementable_2::operator ++(is_incrementable_::any const &,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637222"></a>

## boost::detail::is_incrementable_::check_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_incrementable.hpp, строка 67 · prototype

```
char (&)[2] boost::detail::is_incrementable_::check_(tag)
```

Комментарий исходника

```
two check overloads help us identify which operator++ was picked
```

<a id="sym-1637223"></a>

## boost::detail::is_incrementable_::check_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_incrementable.hpp, строка 70 · prototype

```
char boost::detail::is_incrementable_::check_(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637224"></a>

## boost::detail::is_incrementable_::impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_incrementable.hpp, строка 78 · prototype

```
boost::detail::is_incrementable_::impl::BOOST_STATIC_CONSTANT(bool,value=sizeof (is_incrementable_::check_ (BOOST_comma (++x,0)))==1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1637225"></a>

## boost::detail::is_incrementable_::postfix_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_incrementable.hpp, строка 89 · prototype

```
boost::detail::is_incrementable_::postfix_impl::BOOST_STATIC_CONSTANT(bool,value=sizeof (is_incrementable_::check_ (BOOST_comma (x++,0)))==1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1637226"></a>

## boost::detail::is_sorted_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_sorted.hpp, строка 18 · function

```
Iterator boost::detail::is_sorted_until(Iterator first,Iterator last,Comp c)
```

AST · строки 18–29

```
19 Если (first == last)
20   Возвращает last
22 Объявляет — Iterator it = first;
22 Операция — ++it
24 Цикл — for (; it != last; first = it, ++it)
25   Если (c(*it, *first))
26     Возвращает it
28 Возвращает it
```

<a id="sym-1637227"></a>

## boost::detail::is_sorted_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_sorted.hpp, строка 32 · function

```
Iterator boost::detail::is_sorted_until(Iterator first,Iterator last)
```

AST · строки 32–39

```
33 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
36 Операция — typedef std::less<value_type> c;
38 Возвращает ::boost::detail::is_sorted_until(first, last, c())
```

<a id="sym-1637228"></a>

## boost::detail::is_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_sorted.hpp, строка 42 · function

```
bool boost::detail::is_sorted(Iterator first,Iterator last,Comp c)
```

AST · строки 42–44

```
43 Возвращает ::boost::detail::is_sorted_until(first, last, c) == last
```

<a id="sym-1637229"></a>

## boost::detail::is_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/is_sorted.hpp, строка 47 · function

```
bool boost::detail::is_sorted(Iterator first,Iterator last)
```

AST · строки 47–49

```
48 Возвращает ::boost::detail::is_sorted_until(first, last) == last
```

<a id="sym-1637230"></a>

## boost::detail::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/iterator.hpp, строка 33 · function

```
std::iterator_traits<T * >::difference_type boost::detail::distance(T (& left)[N],T * right)
```

AST · строки 33–36

```
35 Возвращает std::distance(static_cast< T* >(left), right)
```

<a id="sym-1637231"></a>

## boost::detail::lcast_set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/lcast_precision.hpp, строка 67 · function

```
void boost::detail::lcast_set_precision(std::ios_base & stream,T *)
```

Передаёт управление stream.precision с аргументами lcast_precision<T>::value. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает stream.precision(lcast_precision<T>::value)
```

<a id="sym-1637232"></a>

## boost::detail::lcast_set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/lcast_precision.hpp, строка 73 · function

```
void boost::detail::lcast_set_precision(std::ios_base & stream,Source *,Target *)
```

AST · строки 73–78

```
75 Объявляет — std::streamsize const s = lcast_precision<Source>::value;
76 Объявляет — std::streamsize const t = lcast_precision<Target*>::value;
77 Вызывает stream.precision(s > t ? s : t)
```

<a id="sym-1637233"></a>

## cpp_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/lightweight_main.hpp, строка 17 · prototype

```
int cpp_main(int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 23](symbols-1638.md#sym-1637234)

<a id="sym-1637234"></a>

## main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/lightweight_main.hpp, строка 19 · function

```
int main(int argc,char * argv[])
```

AST · строки 19–36

```
21 Защищённый блок — try
23   Возвращает cpp_main(argc, argv)
26   Обработчик исключения — catch (const std::exception& ex)
28     Операция — std::cout << "\nERROR  ERROR  ERROR  ERROR  ERROR  ERROR  ERROR  ERROR  ERROR  ERROR  ERROR\n" << "\n****************************** std::exception *****************************\n" << ex.what() << "\n***************************************************************************\n" << std::endl
35 Возвращает 1
```

<a id="sym-1637235"></a>

## test_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/lightweight_test_report.hpp, строка 27 · prototype

```
int test_main(int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-1638.md#sym-1637236)

<a id="sym-1637236"></a>

## cpp_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/lightweight_test_report.hpp, строка 29 · function

```
int cpp_main(int argc,char * argv[])
```

AST с фрагментами · строки 29–56

```
31 Операция — std::cout << BOOST_COMPILER #ifdef __GNUC__ << ", __GXX_EXPERIMENTAL_CXX0X__ "
34 Ветка препроцессора — # ifdef __GXX_EXPERIMENTAL_CXX0X__
35   Операция — "defined" # else "not defined"
39 Операция — #endif
40 Операция — << "\n" << BOOST_STDLIB << "\n" << BOOST_PLATFORM << "\n" << "Boost version " << BOOST_VERSION / 100000 << '.' << BOOST_VERSION / 100 % 1000 << '.' << BOOST_VERSION % 100 << "\n"
46 Операция — std::cout << "Command line: "
47 Цикл — for (int a = 0; a < argc; ++a)
49   Операция — std::cout << argv[a]
50   Если (a != argc - 1)
51     Операция — std::cout << ' '
53 Операция — std::cout << std::endl
55 Возвращает test_main(argc, argv)
```

<a id="sym-1637237"></a>

## boost::detail::digit_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/numeric_traits.hpp, строка 81 · prototype

```
boost::detail::digit_traits::BOOST_STATIC_CONSTANT(int,digits=std::numeric_limits<T>::digits)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1637238"></a>

## boost::detail::digit_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/numeric_traits.hpp, строка 88 · prototype

```
boost::detail::digit_traits::BOOST_STATIC_CONSTANT(int,digits=(sizeof (T)* std::numeric_limits<unsigned char>::digits-(boost::is_signed<T>::value?1:0)))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1637239"></a>

## boost::detail::numeric_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/numeric_traits.hpp, строка 153 · function

```
BOOST_CONSTEXPR typename numeric_traits<Number>::difference_type boost::detail::numeric_distance(Number x,Number y)
```

AST · строки 153–157

```
155 Операция — typedef typename numeric_traits<Number>::difference_type difference_type;
156 Возвращает difference_type(y) - difference_type(x)
```

<a id="sym-1637240"></a>

## boost::detail::best_conversion_traits::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 62 · prototype

```
one boost::detail::best_conversion_traits::test(T1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637241"></a>

## boost::detail::best_conversion_traits::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 63 · prototype

```
two boost::detail::best_conversion_traits::test(T2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637242"></a>

## boost::detail::init_one::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 75 · function

```
void boost::detail::init_one::init(const A & a,T1 * p1,T2 *)
```

AST · строки 75–78

```
77 Записывает в *p1 значение a
```

<a id="sym-1637243"></a>

## boost::detail::init_one::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 85 · function

```
void boost::detail::init_one::init(const A & a,T1 *,T2 * p2)
```

AST · строки 85–88

```
87 Записывает в *p2 значение a
```

<a id="sym-1637244"></a>

## boost::detail::compressed_pair_0::compressed_pair_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 109 · function

```
boost::detail::compressed_pair_0::compressed_pair_0()
```

AST · строки 109–109

```
109 Инициализирует — : _first(), _second()
109 Пустое тело функции.
```

<a id="sym-1637245"></a>

## boost::detail::compressed_pair_0::compressed_pair_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 110 · function

```
boost::detail::compressed_pair_0::compressed_pair_0(first_param_type x,second_param_type y)
```

AST · строки 110–110

```
110 Инициализирует — : _first(x), _second(y)
110 Пустое тело функции.
```

<a id="sym-1637246"></a>

## boost::detail::compressed_pair_0::compressed_pair_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 112 · function

```
boost::detail::compressed_pair_0::compressed_pair_0(const A & val)
```

AST · строки 112–115

```
114 Вызывает init_one<best_conversion_traits<A, T1, T2>::value>::init(val, &_first, &_second)
```

<a id="sym-1637247"></a>

## boost::detail::compressed_pair_0::compressed_pair_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 116 · function

```
boost::detail::compressed_pair_0::compressed_pair_0(const::boost::compressed_pair<T1,T2> & x)
```

AST · строки 116–117

```
117 Инициализирует — : _first(x.first()), _second(x.second())
117 Пустое тело функции.
```

<a id="sym-1637248"></a>

## boost::detail::compressed_pair_0::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 129 · function

```
first_reference boost::detail::compressed_pair_0::first()
```

AST · строки 129–129

```
129 Возвращает _first
```

<a id="sym-1637249"></a>

## boost::detail::compressed_pair_0::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 130 · function

```
first_const_reference boost::detail::compressed_pair_0::first() const
```

AST · строки 130–130

```
130 Возвращает _first
```

<a id="sym-1637250"></a>

## boost::detail::compressed_pair_0::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 132 · function

```
second_reference boost::detail::compressed_pair_0::second()
```

AST · строки 132–132

```
132 Возвращает _second
```

<a id="sym-1637251"></a>

## boost::detail::compressed_pair_0::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 133 · function

```
second_const_reference boost::detail::compressed_pair_0::second() const
```

AST · строки 133–133

```
133 Возвращает _second
```

<a id="sym-1637252"></a>

## boost::detail::compressed_pair_0::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 135 · function

```
void boost::detail::compressed_pair_0::swap(compressed_pair_0 & y)
```

AST · строки 135–140

```
137 Объявляет — using std::swap;
138 Вызывает swap(_first, y._first)
139 Вызывает swap(_second, y._second)
```

<a id="sym-1637253"></a>

## boost::detail::compressed_pair_1::compressed_pair_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 159 · function

```
boost::detail::compressed_pair_1::compressed_pair_1()
```

AST · строки 159–159

```
159 Инициализирует — : T2(), _first()
159 Пустое тело функции.
```

<a id="sym-1637254"></a>

## boost::detail::compressed_pair_1::compressed_pair_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 160 · function

```
boost::detail::compressed_pair_1::compressed_pair_1(first_param_type x,second_param_type y)
```

AST · строки 160–160

```
160 Инициализирует — : T2(y), _first(x)
160 Пустое тело функции.
```

<a id="sym-1637255"></a>

## boost::detail::compressed_pair_1::compressed_pair_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 163 · function

```
boost::detail::compressed_pair_1::compressed_pair_1(const A & val)
```

AST · строки 163–166

```
165 Вызывает init_one<best_conversion_traits<A, T1, T2>::value>::init(val, &_first, static_cast<T2*>(this))
```

<a id="sym-1637256"></a>

## boost::detail::compressed_pair_1::compressed_pair_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 168 · function

```
boost::detail::compressed_pair_1::compressed_pair_1(const::boost::compressed_pair<T1,T2> & x)
```

AST · строки 168–169

```
169 Инициализирует — : T2(x.second()), _first(x.first())
169 Пустое тело функции.
```

<a id="sym-1637257"></a>

## boost::detail::compressed_pair_1::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 171 · function

```
first_reference boost::detail::compressed_pair_1::first()
```

AST · строки 171–171

```
171 Возвращает _first
```

<a id="sym-1637258"></a>

## boost::detail::compressed_pair_1::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 172 · function

```
first_const_reference boost::detail::compressed_pair_1::first() const
```

AST · строки 172–172

```
172 Возвращает _first
```

<a id="sym-1637259"></a>

## boost::detail::compressed_pair_1::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 174 · function

```
second_reference boost::detail::compressed_pair_1::second()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 174–174

```
174 Возвращает *this
```

<a id="sym-1637260"></a>

## boost::detail::compressed_pair_1::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 175 · function

```
second_const_reference boost::detail::compressed_pair_1::second() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 175–175

```
175 Возвращает *this
```

<a id="sym-1637261"></a>

## boost::detail::compressed_pair_1::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 177 · function

```
void boost::detail::compressed_pair_1::swap(compressed_pair_1 & y)
```

AST · строки 177–182

```
180 Объявляет — using std::swap;
181 Вызывает swap(_first, y._first)
```

<a id="sym-1637262"></a>

## boost::detail::compressed_pair_2::compressed_pair_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 201 · function

```
boost::detail::compressed_pair_2::compressed_pair_2()
```

AST · строки 201–201

```
201 Инициализирует — : T1(), _second()
201 Пустое тело функции.
```

<a id="sym-1637263"></a>

## boost::detail::compressed_pair_2::compressed_pair_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 202 · function

```
boost::detail::compressed_pair_2::compressed_pair_2(first_param_type x,second_param_type y)
```

AST · строки 202–202

```
202 Инициализирует — : T1(x), _second(y)
202 Пустое тело функции.
```

<a id="sym-1637264"></a>

## boost::detail::compressed_pair_2::compressed_pair_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 204 · function

```
boost::detail::compressed_pair_2::compressed_pair_2(const A & val)
```

AST · строки 204–207

```
206 Вызывает init_one<best_conversion_traits<A, T1, T2>::value>::init(val, static_cast<T1*>(this), &_second)
```

<a id="sym-1637265"></a>

## boost::detail::compressed_pair_2::compressed_pair_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 208 · function

```
boost::detail::compressed_pair_2::compressed_pair_2(const::boost::compressed_pair<T1,T2> & x)
```

AST · строки 208–209

```
209 Инициализирует — : T1(x.first()), _second(x.second())
209 Пустое тело функции.
```

<a id="sym-1637266"></a>

## boost::detail::compressed_pair_2::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 220 · function

```
first_reference boost::detail::compressed_pair_2::first()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 220–220

```
220 Возвращает *this
```

<a id="sym-1637267"></a>

## boost::detail::compressed_pair_2::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 221 · function

```
first_const_reference boost::detail::compressed_pair_2::first() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 221–221

```
221 Возвращает *this
```

<a id="sym-1637268"></a>

## boost::detail::compressed_pair_2::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 223 · function

```
second_reference boost::detail::compressed_pair_2::second()
```

AST · строки 223–223

```
223 Возвращает _second
```

<a id="sym-1637269"></a>

## boost::detail::compressed_pair_2::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 224 · function

```
second_const_reference boost::detail::compressed_pair_2::second() const
```

AST · строки 224–224

```
224 Возвращает _second
```

<a id="sym-1637270"></a>

## boost::detail::compressed_pair_2::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 226 · function

```
void boost::detail::compressed_pair_2::swap(compressed_pair_2 & y)
```

AST · строки 226–231

```
229 Объявляет — using std::swap;
230 Вызывает swap(_second, y._second)
```

<a id="sym-1637271"></a>

## boost::detail::compressed_pair_3::compressed_pair_3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 248 · function

```
boost::detail::compressed_pair_3::compressed_pair_3()
```

AST · строки 248–248

```
248 Инициализирует — : T1(), T2()
248 Пустое тело функции.
```

<a id="sym-1637272"></a>

## boost::detail::compressed_pair_3::compressed_pair_3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 249 · function

```
boost::detail::compressed_pair_3::compressed_pair_3(first_param_type x,second_param_type y)
```

AST · строки 249–249

```
249 Инициализирует — : T1(x), T2(y)
249 Пустое тело функции.
```

<a id="sym-1637273"></a>

## boost::detail::compressed_pair_3::compressed_pair_3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 251 · function

```
boost::detail::compressed_pair_3::compressed_pair_3(const A & val)
```

AST · строки 251–254

```
253 Вызывает init_one<best_conversion_traits<A, T1, T2>::value>::init(val, static_cast<T1*>(this), static_cast<T2*>(this))
```

<a id="sym-1637274"></a>

## boost::detail::compressed_pair_3::compressed_pair_3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 255 · function

```
boost::detail::compressed_pair_3::compressed_pair_3(const::boost::compressed_pair<T1,T2> & x)
```

AST · строки 255–256

```
256 Инициализирует — : T1(x.first()), T2(x.second())
256 Пустое тело функции.
```

<a id="sym-1637275"></a>

## boost::detail::compressed_pair_3::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 258 · function

```
first_reference boost::detail::compressed_pair_3::first()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 258–258

```
258 Возвращает *this
```

<a id="sym-1637276"></a>

## boost::detail::compressed_pair_3::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 259 · function

```
first_const_reference boost::detail::compressed_pair_3::first() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 259–259

```
259 Возвращает *this
```

<a id="sym-1637277"></a>

## boost::detail::compressed_pair_3::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 261 · function

```
second_reference boost::detail::compressed_pair_3::second()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 261–261

```
261 Возвращает *this
```

<a id="sym-1637278"></a>

## boost::detail::compressed_pair_3::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 262 · function

```
second_const_reference boost::detail::compressed_pair_3::second() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 262–262

```
262 Возвращает *this
```

<a id="sym-1637279"></a>

## boost::detail::compressed_pair_3::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 264 · function

```
void boost::detail::compressed_pair_3::swap(compressed_pair_3 & y)
```

AST · строки 264–267

```
265 Пустое тело функции.
```

<a id="sym-1637280"></a>

## boost::detail::compressed_pair_4::compressed_pair_4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 284 · function

```
boost::detail::compressed_pair_4::compressed_pair_4()
```

AST · строки 284–284

```
284 Инициализирует — : T1()
284 Пустое тело функции.
```

<a id="sym-1637281"></a>

## boost::detail::compressed_pair_4::compressed_pair_4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 285 · function

```
boost::detail::compressed_pair_4::compressed_pair_4(first_param_type x,second_param_type y)
```

AST · строки 285–285

```
285 Инициализирует — : T1(x), m_second(y)
285 Пустое тело функции.
```

<a id="sym-1637282"></a>

## boost::detail::compressed_pair_4::compressed_pair_4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 287 · function

```
boost::detail::compressed_pair_4::compressed_pair_4(first_param_type x)
```

AST · строки 287–287

```
287 Инициализирует — : T1(x), m_second(x)
287 Пустое тело функции.
```

<a id="sym-1637283"></a>

## boost::detail::compressed_pair_4::compressed_pair_4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 288 · function

```
boost::detail::compressed_pair_4::compressed_pair_4(const::boost::compressed_pair<T1,T2> & x)
```

AST · строки 288–289

```
289 Инициализирует — : T1(x.first()), m_second(x.second())
289 Пустое тело функции.
```

<a id="sym-1637284"></a>

## boost::detail::compressed_pair_4::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 291 · function

```
first_reference boost::detail::compressed_pair_4::first()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 291–291

```
291 Возвращает *this
```

<a id="sym-1637285"></a>

## boost::detail::compressed_pair_4::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 292 · function

```
first_const_reference boost::detail::compressed_pair_4::first() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 292–292

```
292 Возвращает *this
```

<a id="sym-1637286"></a>

## boost::detail::compressed_pair_4::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 294 · function

```
second_reference boost::detail::compressed_pair_4::second()
```

AST · строки 294–294

```
294 Возвращает m_second
```

<a id="sym-1637287"></a>

## boost::detail::compressed_pair_4::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 295 · function

```
second_const_reference boost::detail::compressed_pair_4::second() const
```

AST · строки 295–295

```
295 Возвращает m_second
```

<a id="sym-1637288"></a>

## boost::detail::compressed_pair_4::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 297 · function

```
void boost::detail::compressed_pair_4::swap(compressed_pair_4 & y)
```

AST · строки 297–300

```
298 Пустое тело функции.
```

<a id="sym-1637289"></a>

## boost::detail::compressed_pair_5::compressed_pair_5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 322 · function

```
boost::detail::compressed_pair_5::compressed_pair_5()
```

AST · строки 322–322

```
322 Инициализирует — : _first(), _second()
322 Пустое тело функции.
```

<a id="sym-1637290"></a>

## boost::detail::compressed_pair_5::compressed_pair_5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 323 · function

```
boost::detail::compressed_pair_5::compressed_pair_5(first_param_type x,second_param_type y)
```

AST · строки 323–323

```
323 Инициализирует — : _first(x), _second(y)
323 Пустое тело функции.
```

<a id="sym-1637291"></a>

## boost::detail::compressed_pair_5::compressed_pair_5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 325 · function

```
boost::detail::compressed_pair_5::compressed_pair_5(first_param_type x)
```

AST · строки 325–325

```
325 Инициализирует — : _first(x), _second(x)
325 Пустое тело функции.
```

<a id="sym-1637292"></a>

## boost::detail::compressed_pair_5::compressed_pair_5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 326 · function

```
boost::detail::compressed_pair_5::compressed_pair_5(const::boost::compressed_pair<T1,T2> & c)
```

AST · строки 326–327

```
327 Инициализирует — : _first(c.first()), _second(c.second())
327 Пустое тело функции.
```

<a id="sym-1637293"></a>

## boost::detail::compressed_pair_5::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 329 · function

```
first_reference boost::detail::compressed_pair_5::first()
```

AST · строки 329–329

```
329 Возвращает _first
```

<a id="sym-1637294"></a>

## boost::detail::compressed_pair_5::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 330 · function

```
first_const_reference boost::detail::compressed_pair_5::first() const
```

AST · строки 330–330

```
330 Возвращает _first
```

<a id="sym-1637295"></a>

## boost::detail::compressed_pair_5::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 332 · function

```
second_reference boost::detail::compressed_pair_5::second()
```

AST · строки 332–332

```
332 Возвращает _second
```

<a id="sym-1637296"></a>

## boost::detail::compressed_pair_5::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 333 · function

```
second_const_reference boost::detail::compressed_pair_5::second() const
```

AST · строки 333–333

```
333 Возвращает _second
```

<a id="sym-1637297"></a>

## boost::detail::compressed_pair_5::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 335 · function

```
void boost::detail::compressed_pair_5::swap(compressed_pair_5 & y)
```

AST · строки 335–340

```
337 Объявляет — using std::swap;
338 Вызывает swap(_first, y._first)
339 Вызывает swap(_second, y._second)
```

<a id="sym-1637298"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 430 · function

```
boost::compressed_pair::compressed_pair()
```

AST · строки 430–430

```
430 Инициализирует — : base_type()
430 Пустое тело функции.
```

<a id="sym-1637299"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 431 · function

```
boost::compressed_pair::compressed_pair(first_param_type x,second_param_type y)
```

AST · строки 431–431

```
431 Инициализирует — : base_type(x, y)
431 Пустое тело функции.
```

<a id="sym-1637300"></a>

## boost::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 433 · function

```
boost::compressed_pair::compressed_pair(const A & x)
```

AST · строки 433–433

```
433 Инициализирует — : base_type(x)
433 Пустое тело функции.
```

<a id="sym-1637301"></a>

## boost::compressed_pair::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 435 · function

```
first_reference boost::compressed_pair::first()
```

Возвращает результат base_type::first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–435

```
435 Возвращает base_type::first()
```

<a id="sym-1637302"></a>

## boost::compressed_pair::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 436 · function

```
first_const_reference boost::compressed_pair::first() const
```

Возвращает результат base_type::first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает base_type::first()
```

<a id="sym-1637303"></a>

## boost::compressed_pair::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 438 · function

```
second_reference boost::compressed_pair::second()
```

Возвращает результат base_type::second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–438

```
438 Возвращает base_type::second()
```

<a id="sym-1637304"></a>

## boost::compressed_pair::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 439 · function

```
second_const_reference boost::compressed_pair::second() const
```

Возвращает результат base_type::second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–439

```
439 Возвращает base_type::second()
```

<a id="sym-1637305"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/ob_compressed_pair.hpp, строка 443 · function

```
void boost::swap(compressed_pair<T1,T2> & x,compressed_pair<T1,T2> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает x.swap(y)
```

<a id="sym-1637306"></a>

## boost::detail::reference_content::~reference_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/reference_content.hpp, строка 41 · function

```
boost::detail::reference_content::~reference_content()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1637307"></a>

## boost::detail::reference_content::reference_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/reference_content.hpp, строка 45 · function

```
boost::detail::reference_content::reference_content(RefT r)
```

AST · строки 45–48

```
46 Инициализирует — : content_( r )
47 Пустое тело функции.
```

<a id="sym-1637308"></a>

## boost::detail::reference_content::reference_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/reference_content.hpp, строка 50 · function

```
boost::detail::reference_content::reference_content(const reference_content & operand)
```

AST · строки 50–53

```
51 Инициализирует — : content_( operand.content_ )
52 Пустое тело функции.
```

<a id="sym-1637309"></a>

## boost::detail::reference_content::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/reference_content.hpp, строка 57 · prototype

```
reference_content & boost::detail::reference_content::operator =(const reference_content &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637310"></a>

## boost::detail::reference_content::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/reference_content.hpp, строка 61 · function

```
RefT boost::detail::reference_content::get() const
```

AST · строки 61–64

```
63 Возвращает content_
```

<a id="sym-1637311"></a>

## utf8_codecvt_facet::utf8_codecvt_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 116 · prototype

```
BOOST_UTF8_DECL utf8_codecvt_facet::utf8_codecvt_facet(std::size_t no_locale_manage=0)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637327)

<a id="sym-1637312"></a>

## utf8_codecvt_facet::~utf8_codecvt_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 117 · prototype

```
BOOST_UTF8_DECL utf8_codecvt_facet::~utf8_codecvt_facet()
```

[Разбор связанной реализации](symbols-1638.md#sym-1637328)

<a id="sym-1637313"></a>

## utf8_codecvt_facet::do_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 120 · prototype

```
BOOST_UTF8_DECL std::codecvt_base::result utf8_codecvt_facet::do_in(std::mbstate_t & state,const char * from,const char * from_end,const char * & from_next,wchar_t * to,wchar_t * to_end,wchar_t * & to_next) const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637329)

<a id="sym-1637314"></a>

## utf8_codecvt_facet::do_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 130 · prototype

```
BOOST_UTF8_DECL std::codecvt_base::result utf8_codecvt_facet::do_out(std::mbstate_t & state,const wchar_t * from,const wchar_t * from_end,const wchar_t * & from_next,char * to,char * to_end,char * & to_next) const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637330)

<a id="sym-1637315"></a>

## utf8_codecvt_facet::invalid_continuing_octet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 140 · function

```
bool utf8_codecvt_facet::invalid_continuing_octet(unsigned char octet_1) const
```

AST · строки 140–142

```
141 Возвращает (octet_1 < 0x80|| 0xbf< octet_1)
```

<a id="sym-1637316"></a>

## utf8_codecvt_facet::invalid_leading_octet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 144 · function

```
bool utf8_codecvt_facet::invalid_leading_octet(unsigned char octet_1) const
```

AST · строки 144–147

```
145 Возвращает (0x7f < octet_1 && octet_1 < 0xc0) || (octet_1 > 0xfd)
```

<a id="sym-1637317"></a>

## utf8_codecvt_facet::get_cont_octet_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 150 · function

```
unsigned int utf8_codecvt_facet::get_cont_octet_count(unsigned char lead_octet)
```

AST · строки 150–152

```
151 Возвращает get_octet_count(lead_octet) - 1
```

<a id="sym-1637318"></a>

## utf8_codecvt_facet::get_octet_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 154 · prototype

```
BOOST_UTF8_DECL unsigned int utf8_codecvt_facet::get_octet_count(unsigned char lead_octet)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637332)

<a id="sym-1637319"></a>

## utf8_codecvt_facet::get_cont_octet_out_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 158 · prototype

```
BOOST_UTF8_DECL int utf8_codecvt_facet::get_cont_octet_out_count(wchar_t word)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637335)

Комментарий исходника

```
How many "continuing octets" will be needed for this word
==   total octets - 1.
```

<a id="sym-1637320"></a>

## utf8_codecvt_facet::do_always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 160 · function

```
bool utf8_codecvt_facet::do_always_noconv() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 160–162

```
161 Возвращает false
```

<a id="sym-1637321"></a>

## utf8_codecvt_facet::do_unshift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 165 · function

```
std::codecvt_base::result utf8_codecvt_facet::do_unshift(std::mbstate_t &,char * from,char *,char * & next) const
```

AST · строки 165–173

```
171 Записывает в next значение from
172 Возвращает ok
```

<a id="sym-1637322"></a>

## utf8_codecvt_facet::do_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 175 · function

```
int utf8_codecvt_facet::do_encoding() const
```

Границы Ctags · строки 175–178

```
176 Объявляет — const int variable_byte_external_encoding=0;
177 Возвращает variable_byte_external_encoding
```

<a id="sym-1637323"></a>

## utf8_codecvt_facet::do_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 182 · prototype

```
BOOST_UTF8_DECL int utf8_codecvt_facet::do_length(std::mbstate_t &,const char * from,const char * from_end,std::size_t max_limit) const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637331)

Комментарий исходника

```
How many char objects can I process to get <= max_limit
wchar_t objects?
```

<a id="sym-1637324"></a>

## utf8_codecvt_facet::do_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 194 · function

```
int utf8_codecvt_facet::do_length(const std::mbstate_t & s,const char * from,const char * from_end,std::size_t max_limit) const
```

Границы Ctags · строки 194–210

```
204 Возвращает do_length( const_cast<std::mbstate_t &>(s), from, from_end, max_limit )
```

<a id="sym-1637325"></a>

## utf8_codecvt_facet::do_max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.hpp, строка 213 · function

```
int utf8_codecvt_facet::do_max_length() const
```

Границы Ctags · строки 213–215

```
214 Возвращает 6
```

<a id="sym-1637326"></a>

## detail::get_octet1_modifier_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 35 · function

```
const wchar_t * detail::get_octet1_modifier_table()
```

AST · строки 35–41

```
37 Объявляет — static const wchar_t octet1_modifier_table[] = { 0x00, 0xc0, 0xe0, 0xf0, 0xf8, 0xfc };
40 Возвращает octet1_modifier_table
```

<a id="sym-1637327"></a>

## utf8_codecvt_facet::utf8_codecvt_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 46 · function

```
BOOST_UTF8_DECL utf8_codecvt_facet::utf8_codecvt_facet(std::size_t no_locale_manage)
```

Границы Ctags · строки 46–50

```
50 Пустое тело функции.
```

<a id="sym-1637328"></a>

## utf8_codecvt_facet::~utf8_codecvt_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 52 · function

```
BOOST_UTF8_DECL utf8_codecvt_facet::~utf8_codecvt_facet()
```

AST · строки 52–53

```
53 Пустое тело функции.
```

<a id="sym-1637329"></a>

## utf8_codecvt_facet::do_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 56 · function

```
BOOST_UTF8_DECL std::codecvt_base::result utf8_codecvt_facet::do_in(std::mbstate_t &,const char * from,const char * from_end,const char * & from_next,wchar_t * to,wchar_t * to_end,wchar_t * & to_next) const
```

Границы Ctags · строки 56–131

```
73 Объявляет — const wchar_t * const octet1_modifier_table = detail::get_octet1_modifier_table();
74 Цикл с условием — while (from != from_end && to != to_end)
77   Если (invalid_leading_octet(*from))
78     Записывает в from_next значение from
79     Записывает в to_next значение to
80     Возвращает std::codecvt_base::error
85   Объявляет — const int cont_octet_count = get_cont_octet_count(*from);
89   Объявляет — wchar_t ucs_result = (unsigned char)(*from++) - octet1_modifier_table[cont_octet_count];
96   Объявляет — int i = 0;
97   Цикл с условием — while (i != cont_octet_count && from != from_end)
100     Если (invalid_continuing_octet(*from))
101       Записывает в from_next значение from
102       Записывает в to_next значение to
103       Возвращает std::codecvt_base::error
106     Обновляет ucs_result операцией *= с (1 << 6)
110     Обновляет ucs_result операцией += с (unsigned char)(*from++) - 0x80
111     Операция — ++i
115   Если (from == from_end && i != cont_octet_count)
117     Записывает в from_next значение from - (i + 1)
118     Записывает в to_next значение to
119     Возвращает std::codecvt_base::partial
121   Записывает в *to++ значение ucs_result
123 Записывает в from_next значение from
124 Записывает в to_next значение to
127 Если (from == from_end)
128   Возвращает std::codecvt_base::ok
129 Иначе
130   Возвращает std::codecvt_base::partial
```

<a id="sym-1637330"></a>

## utf8_codecvt_facet::do_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 133 · function

```
BOOST_UTF8_DECL std::codecvt_base::result utf8_codecvt_facet::do_out(std::mbstate_t &,const wchar_t * from,const wchar_t * from_end,const wchar_t * & from_next,char * to,char * to_end,char * & to_next) const
```

Границы Ctags · строки 133–190

```
143 Объявляет — const wchar_t * const octet1_modifier_table = detail::get_octet1_modifier_table();
144 Объявляет — wchar_t max_wchar = (std::numeric_limits<wchar_t>::max)();
145 Цикл с условием — while (from != from_end && to != to_end)
148   Если (*from > max_wchar)
149     Записывает в from_next значение from
150     Записывает в to_next значение to
151     Возвращает std::codecvt_base::error
154   Объявляет — int cont_octet_count = get_cont_octet_out_count(*from);
157   Объявляет — int shift_exponent = cont_octet_count * 6;
160   Записывает в *to++ значение static_cast<char>(octet1_modifier_table[cont_octet_count] + (unsigned char)(*from / (1 << shift_exponent)))
168   Объявляет — int i = 0;
169   Цикл с условием — while (i != cont_octet_count && to != to_end)
170     Обновляет shift_exponent операцией -= с 6
171     Записывает в *to++ значение static_cast<char>(0x80 + ((*from / (1 << shift_exponent)) % (1 << 6)))
172     Операция — ++i
175   Если (to == to_end && i != cont_octet_count)
176     Записывает в from_next значение from
177     Записывает в to_next значение to - (i + 1)
178     Возвращает std::codecvt_base::partial
180   Операция — ++from
182 Записывает в from_next значение from
183 Записывает в to_next значение to
186 Если (from == from_end)
187   Возвращает std::codecvt_base::ok
188 Иначе
189   Возвращает std::codecvt_base::partial
```

<a id="sym-1637331"></a>

## utf8_codecvt_facet::do_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 194 · function

```
BOOST_UTF8_DECL int utf8_codecvt_facet::do_length(std::mbstate_t &,const char * from,const char * from_end,std::size_t max_limit) const
```

Границы Ctags · строки 194–214

```
204 Объявляет — const char * from_next = from;
205 Цикл — for (std::size_t char_count = 0u; char_count < max_limit && from_next < from_end; ++char_count)
206   Объявляет — unsigned int octet_count = get_octet_count(*from_next);
208   Если (octet_count > static_cast<std::size_t>(from_end - from_next))
209     Выходит из ближайшего цикла или switch — break;
210   Обновляет from_next операцией += с octet_count
213 Возвращает static_cast<int>(from_next - from)
```

<a id="sym-1637332"></a>

## utf8_codecvt_facet::get_octet_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 216 · function

```
BOOST_UTF8_DECL unsigned int utf8_codecvt_facet::get_octet_count(unsigned char lead_octet)
```

AST · строки 216–230

```
220 Если (lead_octet <= 0x7f)
220   Возвращает 1
225 Если (0xc0 <= lead_octet && lead_octet <= 0xdf)
225   Возвращает 2
226 Иначе
226   Если (0xe0 <= lead_octet && lead_octet <= 0xef)
226     Возвращает 3
227   Иначе
227     Если (0xf0 <= lead_octet && lead_octet <= 0xf7)
227       Возвращает 4
228     Иначе
228       Если (0xf8 <= lead_octet && lead_octet <= 0xfb)
228         Возвращает 5
229       Иначе
229         Возвращает 6
```

<a id="sym-1637333"></a>

## detail::get_cont_octet_out_count_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 235 · function

```
int detail::get_cont_octet_out_count_impl(wchar_t word)
```

AST · строки 235–243

```
236 Если (word < 0x80)
237   Возвращает 0
239 Если (word < 0x800)
240   Возвращает 1
242 Возвращает 2
```

<a id="sym-1637334"></a>

## detail::get_cont_octet_out_count_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 246 · function

```
int detail::get_cont_octet_out_count_impl(wchar_t word)
```

AST · строки 246–282

```
247 Если (word < 0x80)
248   Возвращает 0
250 Если (word < 0x800)
251   Возвращает 1
260 Ветка препроцессора — #if !defined(WCHAR_MAX)
261   Операция — # error WCHAR_MAX not defined!
264 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER <= 1310 // 7.1 or earlier
265   Возвращает 2
266   Ветка препроцессора — #elif WCHAR_MAX > 0x10000
268     Если (word < 0x10000)
269       Возвращает 2
271     Если (word < 0x200000)
272       Возвращает 3
274     Если (word < 0x4000000)
275       Возвращает 4
277     Возвращает 5
279     Ветка препроцессора — #else
280       Возвращает 2
```

<a id="sym-1637335"></a>

## utf8_codecvt_facet::get_cont_octet_out_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/detail/utf8_codecvt_facet.ipp, строка 288 · function

```
BOOST_UTF8_DECL int utf8_codecvt_facet::get_cont_octet_out_count(wchar_t word)
```

AST · строки 288–292

```
291 Возвращает detail::get_cont_octet_out_count_impl<sizeof(wchar_t)>(word)
```

<a id="sym-1637336"></a>

## boost::dll::detail::aggressive_ptr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/aggressive_ptr_cast.hpp, строка 30 · function

```
boost::dll::detail::aggressive_ptr_cast(From v)
```

AST · строки 30–49

```
32 Операция — static_assert( std::is_pointer<To>::value && std::is_pointer<From>::value, "`agressive_ptr_cast` function must be used only for pointer casting." );
37 Операция — static_assert( std::is_void< typename std::remove_pointer<To>::type >::value || std::is_void< typename std::remove_pointer<From>::type >::value, "`agressive_ptr_cast` function must be used only for casting to or from void pointers." );
43 Операция — static_assert( sizeof(v) == sizeof(To), "Pointer to function and pointer to object differ in size on your platform." );
48 Возвращает reinterpret_cast<To>(v)
```

<a id="sym-1637337"></a>

## boost::dll::detail::aggressive_ptr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/aggressive_ptr_cast.hpp, строка 58 · function

```
BOOST_FORCEINLINE typename std::enable_if<std::is_reference<To>::value &&!std::is_member_pointer<From>::value,To>::type boost::dll::detail::aggressive_ptr_cast(From v)
```

AST · строки 58–79

```
60 Операция — static_assert( std::is_pointer<From>::value, "`agressive_ptr_cast` function must be used only for pointer casting." );
65 Операция — static_assert( std::is_void< typename std::remove_pointer<From>::type >::value, "`agressive_ptr_cast` function must be used only for casting to or from void pointers." );
70 Операция — static_assert( sizeof(v) == sizeof(typename std::remove_reference<To>::type*), "Pointer to function and pointer to object differ in size on your platform." );
74 Возвращает static_cast<To>( **reinterpret_cast<typename std::remove_reference<To>::type**>( v ) )
```

<a id="sym-1637338"></a>

## boost::dll::detail::aggressive_ptr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/aggressive_ptr_cast.hpp, строка 87 · function

```
BOOST_FORCEINLINE typename std::enable_if<std::is_member_pointer<To>::value &&!std::is_member_pointer<From>::value,To>::type boost::dll::detail::aggressive_ptr_cast(From v)
```

AST · строки 87–102

```
89 Операция — static_assert( std::is_pointer<From>::value, "`agressive_ptr_cast` function must be used only for pointer casting." );
94 Операция — static_assert( std::is_void< typename std::remove_pointer<From>::type >::value, "`agressive_ptr_cast` function must be used only for casting to or from void pointers." );
99 Объявляет — To res = 0;
100 Вызывает std::memcpy(&res, &v, sizeof(From))
101 Возвращает res
```

<a id="sym-1637339"></a>

## boost::dll::detail::aggressive_ptr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/aggressive_ptr_cast.hpp, строка 106 · function

```
BOOST_FORCEINLINE typename std::enable_if<!std::is_member_pointer<To>::value && std::is_member_pointer<From>::value,To>::type boost::dll::detail::aggressive_ptr_cast(From)
```

AST · строки 106–124

```
108 Операция — static_assert( std::is_pointer<To>::value, "`agressive_ptr_cast` function must be used only for pointer casting." );
113 Операция — static_assert( std::is_void< typename std::remove_pointer<To>::type >::value, "`agressive_ptr_cast` function must be used only for casting to or from void pointers." );
118 Операция — static_assert( !sizeof(From), "Casting from member pointers to void pointer is not implemnted in `agressive_ptr_cast`." );
123 Возвращает 0
```

<a id="sym-1637340"></a>

## boost::dll::detail::constructor::call_standard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 50 · function

```
void boost::dll::detail::constructor::call_standard(Class * const ptr,Args...args)
```

AST с фрагментами · строки 50–50

```
50 Вызывает (ptr->*standard)(static_cast<Args>(args)...)
```

<a id="sym-1637341"></a>

## boost::dll::detail::constructor::call_allocating

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 53 · function

```
Class * boost::dll::detail::constructor::call_allocating(Args...args)
```

AST · строки 53–53

```
53 Возвращает allocating(static_cast<Args>(args)...)
```

<a id="sym-1637342"></a>

## boost::dll::detail::constructor::has_allocating

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 57 · function

```
bool boost::dll::detail::constructor::has_allocating() const
```

Результат определяет оператор != для левого операнда allocating и правого операнда nullptr.

AST · строки 57–57

```
57 Возвращает allocating != nullptr
```

<a id="sym-1637343"></a>

## boost::dll::detail::constructor::has_standard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 60 · function

```
bool boost::dll::detail::constructor::has_standard() const
```

Результат определяет оператор != для левого операнда standard и правого операнда nullptr.

AST · строки 60–60

```
60 Возвращает standard != nullptr
```

<a id="sym-1637344"></a>

## boost::dll::detail::constructor::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 63 · function

```
bool boost::dll::detail::constructor::is_empty() const
```

AST · строки 63–63

```
63 Возвращает (allocating == nullptr) && (standard == nullptr)
```

<a id="sym-1637345"></a>

## boost::dll::detail::constructor::constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 65 · prototype

```
boost::dll::detail::constructor::constructor()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1637346"></a>

## boost::dll::detail::constructor::constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 66 · prototype

```
boost::dll::detail::constructor::constructor(const constructor &)
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637347"></a>

## boost::dll::detail::constructor::constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 68 · function

```
boost::dll::detail::constructor::constructor(standard_t standard,allocating_t allocating=nullptr)
```

AST · строки 68–71

```
69 Инициализирует — : standard(standard) , allocating(allocating)
71 Пустое тело функции.
```

<a id="sym-1637348"></a>

## boost::dll::detail::destructor::call_standard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 95 · function

```
void boost::dll::detail::destructor::call_standard(Class * const ptr)
```

Передаёт управление standard с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает standard(ptr)
```

<a id="sym-1637349"></a>

## boost::dll::detail::destructor::call_deleting

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 98 · function

```
void boost::dll::detail::destructor::call_deleting(Class * const ptr)
```

Передаёт управление deleting с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 98–98

```
98 Вызывает deleting(ptr)
```

<a id="sym-1637350"></a>

## boost::dll::detail::destructor::has_deleting

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 101 · function

```
bool boost::dll::detail::destructor::has_deleting() const
```

Результат определяет оператор != для левого операнда deleting и правого операнда nullptr.

AST · строки 101–101

```
101 Возвращает deleting != nullptr
```

<a id="sym-1637351"></a>

## boost::dll::detail::destructor::has_standard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 104 · function

```
bool boost::dll::detail::destructor::has_standard() const
```

Результат определяет оператор != для левого операнда standard и правого операнда nullptr.

AST · строки 104–104

```
104 Возвращает standard != nullptr
```

<a id="sym-1637352"></a>

## boost::dll::detail::destructor::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 107 · function

```
bool boost::dll::detail::destructor::is_empty() const
```

AST · строки 107–107

```
107 Возвращает (deleting == nullptr) && (standard == nullptr)
```

<a id="sym-1637353"></a>

## boost::dll::detail::destructor::destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 108 · prototype

```
boost::dll::detail::destructor::destructor()
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1637354"></a>

## boost::dll::detail::destructor::destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 111 · prototype

```
boost::dll::detail::destructor::destructor(const destructor &)
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637355"></a>

## boost::dll::detail::destructor::destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 114 · function

```
boost::dll::detail::destructor::destructor(const standard_t & standard,const deleting_t & deleting=nullptr)
```

AST · строки 114–117

```
115 Инициализирует — : standard(standard) , deleting(deleting)
117 Пустое тело функции.
```

<a id="sym-1637356"></a>

## boost::dll::detail::load_ctor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 123 · function

```
constructor<Signature> boost::dll::detail::load_ctor(Lib & lib,const mangled_storage_impl::ctor_sym & ct)
```

AST · строки 123–127

```
124 Операция — typedef typename constructor<Signature>::standard_t standard_t;
125 Объявляет — standard_t ctor = lib.template get<standard_t>(ct);
126 Возвращает constructor<Signature>(ctor)
```

<a id="sym-1637357"></a>

## boost::dll::detail::load_dtor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 130 · function

```
destructor<Class> boost::dll::detail::load_dtor(Lib & lib,const mangled_storage_impl::dtor_sym & dt)
```

AST · строки 130–138

```
131 Операция — typedef typename destructor<Class>::standard_t standard_t;
134 Объявляет — void * buf = &lib.template get<unsigned char>(dt);
135 Объявляет — standard_t dtor;
136 Вызывает std::memcpy(&dtor, &buf, sizeof(dtor))
137 Возвращает destructor<Class>(dtor)
```

<a id="sym-1637358"></a>

## boost::dll::detail::load_ctor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 143 · function

```
constructor<Signature> boost::dll::detail::load_ctor(Lib & lib,const mangled_storage_impl::ctor_sym & ct)
```

AST · строки 143–166

```
144 Операция — typedef typename constructor<Signature>::standard_t stand;
145 Операция — typedef typename constructor<Signature>::allocating_t alloc;
147 Объявляет — stand s = nullptr;
148 Объявляет — alloc a = nullptr;
152 Если (!ct.C1.empty())
156   Объявляет — void *buf = &lib.template get<unsigned char>(ct.C1);
157   Вызывает std::memcpy(&s, &buf, sizeof(void*))
159 Если (!ct.C3.empty())
161   Объявляет — void *buf = &lib.template get<unsigned char>(ct.C3);
162   Вызывает std::memcpy(&a, &buf, sizeof(void*))
165 Возвращает constructor<Signature>(s,a)
```

<a id="sym-1637359"></a>

## boost::dll::detail::load_dtor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/ctor_dtor.hpp, строка 169 · function

```
destructor<Class> boost::dll::detail::load_dtor(Lib & lib,const mangled_storage_impl::dtor_sym & dt)
```

AST · строки 169–187

```
170 Операция — typedef typename destructor<Class>::standard_t stand;
171 Операция — typedef typename destructor<Class>::deleting_t delet;
173 Объявляет — stand s = nullptr;
174 Объявляет — delet d = nullptr;
177 Если (!dt.D1.empty())
178   Записывает в s значение &lib.template get< typename std::remove_pointer<stand>::type >(dt.D1)
181 Если (!dt.D0.empty())
182   Записывает в d значение &lib.template get< typename std::remove_pointer<delet>::type >(dt.D0)
185 Возвращает destructor<Class>(s,d)
```

<a id="sym-1637360"></a>

## boost::dll::detail::__unDName

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/demangle_symbol.hpp, строка 28 · prototype

```
char * boost::dll::detail::__unDName(char * outputString,const char * name,int maxStringLength,allocation_function pAlloc,free_function pFree,unsigned short disableFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637361"></a>

## boost::dll::detail::demangle_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/demangle_symbol.hpp, строка 37 · function

```
std::string boost::dll::detail::demangle_symbol(const char * mangled_name)
```

AST · строки 37–54

```
40 Объявляет — allocation_function alloc = [](std::size_t size){return static_cast<void*>(new char[size]);};
41 Объявляет — free_function free_f = [](void* p){delete [] static_cast<char*>(p);};
45 Объявляет — std::unique_ptr<char> name { __unDName( nullptr, mangled_name, 0, alloc, free_f, static_cast<unsigned short>(0))};
53 Возвращает std::string(name.get())
```

<a id="sym-1637362"></a>

## boost::dll::detail::demangle_symbol::__anonae0aab040102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/demangle_symbol.hpp, строка 40 · function

```
boost::dll::detail::demangle_symbol::__anonae0aab040102(std::size_t size)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает static_cast<void*>(new char[size])
```

<a id="sym-1637363"></a>

## boost::dll::detail::demangle_symbol::__anonae0aab040202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/demangle_symbol.hpp, строка 41 · function

```
boost::dll::detail::demangle_symbol::__anonae0aab040202(void* p)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Операция — delete [] static_cast<char*>(p)
```

<a id="sym-1637364"></a>

## boost::dll::detail::demangle_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/demangle_symbol.hpp, строка 55 · function

```
std::string boost::dll::detail::demangle_symbol(const std::string & mangled_name)
```

AST · строки 55–58

```
57 Возвращает demangle_symbol(mangled_name.c_str())
```

<a id="sym-1637365"></a>

## boost::dll::detail::demangle_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/demangle_symbol.hpp, строка 73 · function

```
std::string boost::dll::detail::demangle_symbol(const char * mangled_name)
```

AST · строки 73–90

```
76 Если (*mangled_name == '_')
79   Объявляет — auto dm = boost::core::demangle(mangled_name);
80   Если (!dm.empty())
81     Возвращает dm
82   Иначе
83     Возвращает (mangled_name)
87 Возвращает ""
```

<a id="sym-1637366"></a>

## boost::dll::detail::demangle_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/demangle_symbol.hpp, строка 93 · function

```
std::string boost::dll::detail::demangle_symbol(const std::string & mangled_name)
```

AST · строки 93–96

```
95 Возвращает demangle_symbol(mangled_name.c_str())
```

<a id="sym-1637367"></a>

## boost::dll::detail::mangled_storage_impl::get_func_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 26 · function

```
std::vector<std::string> boost::dll::detail::mangled_storage_impl::get_func_params(dummy<Return (Args...)>) const
```

AST · строки 26–29

```
28 Возвращает {get_name<Args>()...}
```

<a id="sym-1637368"></a>

## boost::dll::detail::mangled_storage_impl::get_return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 31 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_return_type(dummy<Return (Args...)>) const
```

AST · строки 31–34

```
33 Возвращает get_name<Return>()
```

<a id="sym-1637369"></a>

## boost::dll::detail::mangled_storage_impl::ctor_sym::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 43 · function

```
bool boost::dll::detail::mangled_storage_impl::ctor_sym::empty() const
```

AST · строки 43–46

```
45 Возвращает C1.empty() && C2.empty() && C3.empty()
```

<a id="sym-1637370"></a>

## boost::dll::detail::mangled_storage_impl::dtor_sym::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 54 · function

```
bool boost::dll::detail::mangled_storage_impl::dtor_sym::empty() const
```

AST · строки 54–57

```
56 Возвращает D0.empty() && D1.empty() && D2.empty()
```

<a id="sym-1637371"></a>

## boost::dll::detail::mangled_storage_impl::get_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 61 · prototype

```
std::string boost::dll::detail::mangled_storage_impl::get_variable(const std::string & name) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637415) · [вариант 2](symbols-1638.md#sym-1637484)

<a id="sym-1637372"></a>

## boost::dll::detail::mangled_storage_impl::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 64 · prototype

```
std::string boost::dll::detail::mangled_storage_impl::get_function(const std::string & name) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637417) · [вариант 2](symbols-1638.md#sym-1637485)

<a id="sym-1637373"></a>

## boost::dll::detail::mangled_storage_impl::get_mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 67 · prototype

```
std::string boost::dll::detail::mangled_storage_impl::get_mem_fn(const std::string & name) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637419) · [вариант 2](symbols-1638.md#sym-1637486)

<a id="sym-1637374"></a>

## boost::dll::detail::mangled_storage_impl::get_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 70 · prototype

```
ctor_sym boost::dll::detail::mangled_storage_impl::get_constructor() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637421) · [вариант 2](symbols-1638.md#sym-1637487)

<a id="sym-1637375"></a>

## boost::dll::detail::mangled_storage_impl::get_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 73 · prototype

```
dtor_sym boost::dll::detail::mangled_storage_impl::get_destructor() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637423) · [вариант 2](symbols-1638.md#sym-1637488)

<a id="sym-1637376"></a>

## boost::dll::detail::mangled_storage_impl::get_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 76 · prototype

```
std::string boost::dll::detail::mangled_storage_impl::get_type_info() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637424)

<a id="sym-1637377"></a>

## boost::dll::detail::mangled_storage_impl::get_related

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 79 · prototype

```
std::vector<std::string> boost::dll::detail::mangled_storage_impl::get_related() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637426) · [вариант 2](symbols-1638.md#sym-1637491)

<a id="sym-1637378"></a>

## boost::dll::detail::parser::parse_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 92 · prototype

```
std::string boost::dll::detail::parser::parse_type_helper(const mangled_storage_impl & ms,dummy<T> *)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637406)

<a id="sym-1637379"></a>

## boost::dll::detail::parser::parse_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 95 · prototype

```
std::string boost::dll::detail::parser::parse_type_helper(const mangled_storage_impl & ms,dummy<Tn<T...>> *)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637407)

<a id="sym-1637380"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 98 · prototype

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<Tn<T...>> *)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637412)

<a id="sym-1637381"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 101 · prototype

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<T> *)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637410)

<a id="sym-1637382"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 104 · prototype

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<T1,T2,T3...> *)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637411)

<a id="sym-1637383"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 107 · prototype

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<R (Args...)> *)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637409)

<a id="sym-1637384"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 109 · prototype

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<> *)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637413)

<a id="sym-1637385"></a>

## boost::dll::detail::parser::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 113 · prototype

```
std::string boost::dll::detail::parser::type_name(const mangled_storage_impl &)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637414)

<a id="sym-1637386"></a>

## boost::dll::detail::parser::pure_type::type_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 121 · function

```
std::string boost::dll::detail::parser::pure_type::type_rule()
```

AST · строки 121–121

```
121 Возвращает ""
```

<a id="sym-1637387"></a>

## boost::dll::detail::parser::pure_type::type_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 128 · function

```
std::string boost::dll::detail::parser::pure_type::type_rule()
```

AST · строки 128–131

```
130 Возвращает pure_type<T>::type_rule() + "*"
```

<a id="sym-1637388"></a>

## boost::dll::detail::parser::pure_type::type_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 138 · function

```
std::string boost::dll::detail::parser::pure_type::type_rule()
```

AST · строки 138–141

```
140 Возвращает pure_type<T>::type_rule() + " const"
```

<a id="sym-1637389"></a>

## boost::dll::detail::parser::pure_type::type_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 148 · function

```
std::string boost::dll::detail::parser::pure_type::type_rule()
```

AST · строки 148–151

```
150 Возвращает pure_type<T>::type_rule() + " volatile"
```

<a id="sym-1637390"></a>

## boost::dll::detail::parser::pure_type::type_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 158 · function

```
std::string boost::dll::detail::parser::pure_type::type_rule()
```

AST · строки 158–161

```
160 Возвращает pure_type<T>::type_rule() + " const volatile"
```

<a id="sym-1637391"></a>

## boost::dll::detail::parser::pure_type::type_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 168 · function

```
std::string boost::dll::detail::parser::pure_type::type_rule()
```

AST · строки 168–171

```
170 Возвращает pure_type<T>::type_rule() + "&"
```

<a id="sym-1637392"></a>

## boost::dll::detail::parser::pure_type::type_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 178 · function

```
std::string boost::dll::detail::parser::pure_type::type_rule()
```

AST · строки 178–181

```
180 Возвращает pure_type<T>::type_rule() + "&&"
```

<a id="sym-1637393"></a>

## boost::dll::detail::parser::const_rule_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 184 · function

```
std::string boost::dll::detail::parser::const_rule_impl(std::true_type)
```

AST · строки 184–184

```
184 Возвращает " const"
```

<a id="sym-1637394"></a>

## boost::dll::detail::parser::const_rule_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 185 · function

```
std::string boost::dll::detail::parser::const_rule_impl(std::false_type)
```

AST · строки 185–185

```
185 Возвращает ""
```

<a id="sym-1637395"></a>

## boost::dll::detail::parser::const_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 187 · function

```
std::string boost::dll::detail::parser::const_rule()
```

AST · строки 187–187

```
187 Операция — using t = std::is_const<typename std::remove_reference<T>::type>;
187 Возвращает const_rule_impl(t())
```

<a id="sym-1637396"></a>

## boost::dll::detail::parser::volatile_rule_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 189 · function

```
std::string boost::dll::detail::parser::volatile_rule_impl(std::true_type)
```

AST · строки 189–189

```
189 Возвращает " volatile"
```

<a id="sym-1637397"></a>

## boost::dll::detail::parser::volatile_rule_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 190 · function

```
std::string boost::dll::detail::parser::volatile_rule_impl(std::false_type)
```

AST · строки 190–190

```
190 Возвращает ""
```

<a id="sym-1637398"></a>

## boost::dll::detail::parser::volatile_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 192 · function

```
std::string boost::dll::detail::parser::volatile_rule()
```

AST · строки 192–192

```
192 Операция — using t = std::is_volatile<typename std::remove_reference<T>::type>;
192 Возвращает volatile_rule_impl(t())
```

<a id="sym-1637399"></a>

## boost::dll::detail::parser::reference_rule_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 194 · function

```
std::string boost::dll::detail::parser::reference_rule_impl(std::false_type,std::false_type)
```

AST · строки 194–194

```
194 Возвращает ""
```

<a id="sym-1637400"></a>

## boost::dll::detail::parser::reference_rule_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 195 · function

```
std::string boost::dll::detail::parser::reference_rule_impl(std::true_type,std::false_type)
```

AST · строки 195–195

```
195 Возвращает "&"
```

<a id="sym-1637401"></a>

## boost::dll::detail::parser::reference_rule_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 196 · function

```
std::string boost::dll::detail::parser::reference_rule_impl(std::false_type,std::true_type)
```

AST · строки 196–196

```
196 Возвращает "&&"
```

<a id="sym-1637402"></a>

## boost::dll::detail::parser::reference_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 199 · function

```
std::string boost::dll::detail::parser::reference_rule()
```

AST · строки 199–199

```
199 Операция — using t_l = std::is_lvalue_reference<T>;
199 Операция — using t_r = std::is_rvalue_reference<T>;
199 Возвращает reference_rule_impl(t_l(), t_r())
```

<a id="sym-1637403"></a>

## boost::dll::detail::parser::arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 203 · function

```
std::string boost::dll::detail::parser::arg_list(const mangled_storage_impl & ms,Return (*)(Arg))
```

AST · строки 203–207

```
205 Объявляет — using namespace std;
206 Возвращает type_name<Arg>(ms)
```

<a id="sym-1637404"></a>

## boost::dll::detail::parser::arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 210 · function

```
std::string boost::dll::detail::parser::arg_list(const mangled_storage_impl & ms,Return (*)(First,Second,Args...))
```

AST · строки 210–214

```
212 Операция — using next_type = Return (*)(Second, Args...);
213 Возвращает type_name<First>(ms) + ", " + arg_list(ms, next_type())
```

<a id="sym-1637405"></a>

## boost::dll::detail::parser::arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 217 · function

```
std::string boost::dll::detail::parser::arg_list(const mangled_storage_impl &,Return (*)())
```

AST · строки 217–220

```
219 Возвращает ""
```

<a id="sym-1637406"></a>

## boost::dll::detail::parser::parse_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 224 · function

```
std::string boost::dll::detail::parser::parse_type_helper(const mangled_storage_impl & ms,dummy<T> *)
```

AST · строки 224–226

```
225 Возвращает ms.get_name<T>()
```

<a id="sym-1637407"></a>

## boost::dll::detail::parser::parse_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 229 · function

```
std::string boost::dll::detail::parser::parse_type_helper(const mangled_storage_impl & ms,dummy<Tn<T...>> *)
```

AST · строки 229–232

```
230 Операция — using type = dummy<Tn<T...>>*;
231 Возвращает parse_type(ms, type())
```

<a id="sym-1637408"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 235 · function

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<R (*)(Args...)> *)
```

AST · строки 235–239

```
236 Операция — using args_type = dummy<Args...>*;
237 Операция — using return_type = dummy<R>*;
238 Возвращает parse_type(ms, return_type()) + " (*)(" + parse_type(ms, args_type()) + ")"
```

<a id="sym-1637409"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 242 · function

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<R (Args...)> *)
```

AST · строки 242–246

```
243 Операция — using args_type = dummy<Args...>*;
244 Операция — using return_type = dummy<R>*;
245 Возвращает parse_type(ms, return_type()) + " (" + parse_type(ms, args_type()) + ")"
```

<a id="sym-1637410"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 249 · function

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<T> *)
```

AST · строки 249–253

```
250 Операция — using type = dummy<typename pure_type<T>::type>*;
251 Объявляет — auto str = parse_type_helper(ms, type());
252 Возвращает str + pure_type<T>::type_rule()
```

<a id="sym-1637411"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 256 · function

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<T1,T2,T3...> *)
```

AST · строки 256–260

```
257 Операция — using first_type = dummy<T1>*;
258 Операция — using next_type = dummy<T2, T3...>*;
259 Возвращает parse_type(ms, first_type()) + ", " + parse_type(ms, next_type())
```

<a id="sym-1637412"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 263 · function

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl & ms,dummy<Tn<T...>> *)
```

AST · строки 263–271

```
264 Операция — using next_type = dummy<T...>*;
265 Объявляет — std::string str = ms.get_name<Tn<T...>>();
266 Объявляет — auto frist = str.find_first_of("<");
267 Объявляет — std::string template_name = str.substr(0, frist);
268 Объявляет — std::string args_name = parse_type(ms, next_type());
269 Объявляет — char last_ch = args_name[args_name.size() - 1];
270 Возвращает template_name + "<" + args_name + (last_ch == '>' ? " >" : ">")
```

<a id="sym-1637413"></a>

## boost::dll::detail::parser::parse_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 273 · function

```
std::string boost::dll::detail::parser::parse_type(const mangled_storage_impl &,dummy<> *)
```

AST · строки 273–275

```
274 Возвращает ""
```

<a id="sym-1637414"></a>

## boost::dll::detail::parser::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 279 · function

```
std::string boost::dll::detail::parser::type_name(const mangled_storage_impl & ms)
```

AST · строки 279–284

```
281 Объявляет — using namespace parser;
282 Операция — using type = dummy<T>*;
283 Возвращает parse_type(ms, type())
```

<a id="sym-1637415"></a>

## boost::dll::detail::mangled_storage_impl::get_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 289 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_variable(const std::string & name) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_ITANIUM_HPP_
```

AST · строки 289–298

```
291 Объявляет — auto found = std::find_if(storage_.begin(), storage_.end(), [&](const entry& e) {return e.demangled == name;});
294 Если (found != storage_.end())
295   Возвращает found->mangled
296 Иначе
297   Возвращает ""
```

<a id="sym-1637416"></a>

## boost::dll::detail::mangled_storage_impl::get_variable::__anon799157890102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 292 · function

```
boost::dll::detail::mangled_storage_impl::get_variable::__anon799157890102(const entry& e)
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — [&]
292 Возвращает e.demangled == name
```

<a id="sym-1637417"></a>

## boost::dll::detail::mangled_storage_impl::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 300 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_function(const std::string & name) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_ITANIUM_HPP_
```

AST · строки 300–312

```
302 Операция — using func_type = Func*;
304 Объявляет — auto matcher = name + '(' + parser::arg_list(*this, func_type()) + ')';
306 Объявляет — auto found = std::find_if(storage_.begin(), storage_.end(), [&](const entry& e) {return e.demangled == matcher;});
307 Если (found != storage_.end())
308   Возвращает found->mangled
309 Иначе
310   Возвращает ""
```

<a id="sym-1637418"></a>

## boost::dll::detail::mangled_storage_impl::get_function::__anon799157890202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 306 · function

```
boost::dll::detail::mangled_storage_impl::get_function::__anon799157890202(const entry& e)
```

Лямбда AST · строки 306–306

```
306 Захват лямбды — [&]
306 Возвращает e.demangled == matcher
```

<a id="sym-1637419"></a>

## boost::dll::detail::mangled_storage_impl::get_mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 315 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_mem_fn(const std::string & name) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_ITANIUM_HPP_
```

AST · строки 315–353

```
317 Объявляет — using namespace parser;
319 Операция — using func_type = Func*;
321 Объявляет — std::string cname = get_name<Class>();
323 Объявляет — const auto matcher = cname + "::" + name + '(' + parser::arg_list(*this, func_type()) + ')' + const_rule<Class>() + volatile_rule<Class>();
328 Объявляет — auto found = std::find_if(storage_.begin(), storage_.end(), [&matcher](const entry& e) { if (e.demangled == matcher) { return true; } const auto pos = e.demangled.rfind(matcher); if (pos == std::string::npos) { // Not found. return false; } if (pos + matcher.size() != e.demangled.size()) { // There are some characters after the `matcher` string. return false; } // Double checking that we matched a full function name return e.demangled[pos - 1] == ' '; // `if (e.demangled == matcher)` makes sure that `pos > 0` });
348 Если (found != storage_.end())
349   Возвращает found->mangled
350 Иначе
351   Возвращает ""
```

<a id="sym-1637420"></a>

## boost::dll::detail::mangled_storage_impl::get_mem_fn::__anon799157890302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 328 · function

```
boost::dll::detail::mangled_storage_impl::get_mem_fn::__anon799157890302(const entry& e)
```

Лямбда AST · строки 328–346

```
328 Захват лямбды — [&matcher]
329 Если (e.demangled == matcher)
330   Возвращает true
333 Объявляет — const auto pos = e.demangled.rfind(matcher);
334 Если (pos == std::string::npos)
336   Возвращает false
339 Если (pos + matcher.size() != e.demangled.size())
341   Возвращает false
345 Возвращает e.demangled[pos - 1] == ' '
```

<a id="sym-1637421"></a>

## boost::dll::detail::mangled_storage_impl::get_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 357 · function

```
ctor_sym boost::dll::detail::mangled_storage_impl::get_constructor() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_ITANIUM_HPP_
```

AST · строки 357–401

```
359 Объявляет — using namespace parser;
361 Операция — using func_type = Signature*;
363 Объявляет — std::string ctor_name;
364 Объявляет — std::string unscoped_cname;
366 Объявляет — auto class_name = get_return_type(dummy<Signature>());
367 Объявляет — auto pos = class_name.rfind("::");
368 Если (pos == std::string::npos)
370   Записывает в ctor_name значение class_name+ "::" +class_name
371   Записывает в unscoped_cname значение class_name
373 Иначе
375   Записывает в unscoped_cname значение class_name.substr(pos+2)
376   Записывает в ctor_name значение class_name+ "::" + unscoped_cname
380 Объявляет — auto matcher = ctor_name + '(' + parser::arg_list(*this, func_type()) + ')';
384 Объявляет — std::vector<entry> findings;
385 Вызывает std::copy_if(storage_.begin(), storage_.end(), std::back_inserter(findings), [&](const entry& e) {return e.demangled == matcher;})
388 Объявляет — ctor_sym ct;
390 Перебор — for (auto & e : findings)
393   Если (e.mangled.find(unscoped_cname +"C1E") != std::string::npos)
394     Записывает в ct.C1 значение e.mangled
395   Иначе
395     Если (e.mangled.find(unscoped_cname +"C2E") != std::string::npos)
396       Записывает в ct.C2 значение e.mangled
397     Иначе
397       Если (e.mangled.find(unscoped_cname +"C3E") != std::string::npos)
398         Записывает в ct.C3 значение e.mangled
400 Возвращает ct
```

<a id="sym-1637422"></a>

## boost::dll::detail::mangled_storage_impl::get_constructor::__anon799157890402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 386 · function

```
boost::dll::detail::mangled_storage_impl::get_constructor::__anon799157890402(const entry& e)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — [&]
386 Возвращает e.demangled == matcher
```

<a id="sym-1637423"></a>

## boost::dll::detail::mangled_storage_impl::get_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 404 · function

```
dtor_sym boost::dll::detail::mangled_storage_impl::get_destructor() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_ITANIUM_HPP_
```

AST · строки 404–445

```
406 Объявляет — std::string dtor_name;
407 Объявляет — std::string unscoped_cname;
409 Объявляет — auto class_name = get_name<Class>();
410 Объявляет — auto pos = class_name.rfind("::");
411 Если (pos == std::string::npos)
413   Записывает в dtor_name значение class_name+ "::~" + class_name + "()"
414   Записывает в unscoped_cname значение class_name
416 Иначе
418   Записывает в unscoped_cname значение class_name.substr(pos+2)
419   Записывает в dtor_name значение class_name+ "::~" + unscoped_cname + "()"
423 Объявляет — auto d0 = unscoped_cname + "D0Ev";
424 Объявляет — auto d1 = unscoped_cname + "D1Ev";
425 Объявляет — auto d2 = unscoped_cname + "D2Ev";
427 Объявляет — dtor_sym dt;
429 Перебор — for (auto & s : storage_)
432   Если (s.demangled == dtor_name)
434     Если (s.mangled.find(d0) != std::string::npos)
435       Записывает в dt.D0 значение s.mangled
436     Иначе
436       Если (s.mangled.find(d1) != std::string::npos)
437         Записывает в dt.D1 значение s.mangled
438       Иначе
438         Если (s.mangled.find(d2) != std::string::npos)
439           Записывает в dt.D2 значение s.mangled
443 Возвращает dt
```

<a id="sym-1637424"></a>

## boost::dll::detail::mangled_storage_impl::get_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 448 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_type_info() const
```

AST · строки 448–465

```
450 Объявляет — std::string id = "typeinfo for " + get_name<T>();
453 Объявляет — auto predicate = [&](const mangled_storage_base::entry & e) { return e.demangled == id; };
458 Объявляет — auto found = std::find_if(storage_.begin(), storage_.end(), predicate);
461 Если (found != storage_.end())
462   Возвращает found->mangled
463 Иначе
464   Возвращает ""
```

<a id="sym-1637425"></a>

## boost::dll::detail::mangled_storage_impl::get_type_info::__anon799157890502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 454 · function

```
boost::dll::detail::mangled_storage_impl::get_type_info::__anon799157890502(const mangled_storage_base::entry & e)
```

Лямбда AST · строки 454–456

```
453 Захват лямбды — [&]
455 Возвращает e.demangled == id
```

<a id="sym-1637426"></a>

## boost::dll::detail::mangled_storage_impl::get_related

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/itanium.hpp, строка 468 · function

```
std::vector<std::string> boost::dll::detail::mangled_storage_impl::get_related() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_ITANIUM_HPP_
```

AST · строки 468–480

```
470 Объявляет — std::vector<std::string> ret;
471 Объявляет — auto name = get_name<T>();
473 Перебор — for (auto & c : storage_)
475   Если (c.demangled.find(name) != std::string::npos)
476     Вызывает ret.push_back(c.demangled)
479 Возвращает ret
```

<a id="sym-1637427"></a>

## boost::dll::detail::mangled_storage_base::entry::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 29 · prototype

```
boost::dll::detail::mangled_storage_base::entry::entry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637428"></a>

## boost::dll::detail::mangled_storage_base::entry::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 30 · function

```
boost::dll::detail::mangled_storage_base::entry::entry(const std::string & m,const std::string & d)
```

AST · строки 30–30

```
30 Инициализирует — : mangled(m), demangled(d)
30 Пустое тело функции.
```

<a id="sym-1637429"></a>

## boost::dll::detail::mangled_storage_base::entry::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 31 · prototype

```
boost::dll::detail::mangled_storage_base::entry::entry(const entry &)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637430"></a>

## boost::dll::detail::mangled_storage_base::entry::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 32 · prototype

```
boost::dll::detail::mangled_storage_base::entry::entry(entry &&)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637431"></a>

## boost::dll::detail::mangled_storage_base::entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 33 · prototype

```
entry & boost::dll::detail::mangled_storage_base::entry::operator =(const entry &)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1637432"></a>

## boost::dll::detail::mangled_storage_base::entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 34 · prototype

```
entry & boost::dll::detail::mangled_storage_base::entry::operator =(entry &&)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1637433"></a>

## boost::dll::detail::mangled_storage_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 41 · function

```
void boost::dll::detail::mangled_storage_base::assign(const mangled_storage_base & storage)
```

AST · строки 41–45

```
43 Записывает в aliases_ значение storage.aliases_
44 Записывает в storage_ значение storage.storage_
```

<a id="sym-1637434"></a>

## boost::dll::detail::mangled_storage_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 46 · function

```
void boost::dll::detail::mangled_storage_base::swap(mangled_storage_base & storage)
```

AST · строки 46–50

```
48 Вызывает aliases_.swap(storage.aliases_)
49 Вызывает storage_.swap(storage.storage_)
```

<a id="sym-1637435"></a>

## boost::dll::detail::mangled_storage_base::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 51 · function

```
void boost::dll::detail::mangled_storage_base::clear()
```

AST · строки 51–55

```
53 Вызывает storage_.clear()
54 Вызывает aliases_.clear()
```

<a id="sym-1637436"></a>

## boost::dll::detail::mangled_storage_base::get_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 56 · function

```
std::vector<entry> & boost::dll::detail::mangled_storage_base::get_storage()
```

Границы Ctags · строки 56–56

```
56 Возвращает storage_
```

<a id="sym-1637437"></a>

## boost::dll::detail::mangled_storage_base::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 58 · function

```
std::string boost::dll::detail::mangled_storage_base::get_name() const
```

AST · строки 58–64

```
60 Объявляет — using boost::typeindex::ctti_type_index;
61 Объявляет — auto tx = ctti_type_index::type_id<T>();
62 Объявляет — auto val = (aliases_.count(tx) > 0) ? aliases_.at(tx) : tx.pretty_name();
63 Возвращает val
```

<a id="sym-1637438"></a>

## boost::dll::detail::mangled_storage_base::mangled_storage_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 66 · prototype

```
boost::dll::detail::mangled_storage_base::mangled_storage_base()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637439"></a>

## boost::dll::detail::mangled_storage_base::mangled_storage_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 67 · prototype

```
boost::dll::detail::mangled_storage_base::mangled_storage_base(mangled_storage_base &&)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637440"></a>

## boost::dll::detail::mangled_storage_base::mangled_storage_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 68 · prototype

```
boost::dll::detail::mangled_storage_base::mangled_storage_base(const mangled_storage_base &)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637441"></a>

## boost::dll::detail::mangled_storage_base::mangled_storage_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 70 · function

```
boost::dll::detail::mangled_storage_base::mangled_storage_base(const std::vector<std::string> & symbols)
```

Передаёт управление add_symbols с аргументами symbols. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает add_symbols(symbols)
```

<a id="sym-1637442"></a>

## boost::dll::detail::mangled_storage_base::mangled_storage_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 72 · function

```
boost::dll::detail::mangled_storage_base::mangled_storage_base(library_info & li)
```

AST · строки 72–72

```
72 Инициализирует — : mangled_storage_base(li.symbols())
72 Пустое тело функции.
```

<a id="sym-1637443"></a>

## boost::dll::detail::mangled_storage_base::mangled_storage_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 74 · function

```
boost::dll::detail::mangled_storage_base::mangled_storage_base(const boost::dll::fs::path & library_path,bool throw_if_not_native_format=true)
```

AST · строки 74–80

```
77 Инициализирует — : mangled_storage_base(library_info(library_path, throw_if_not_native_format).symbols())
78 Пустое тело функции.
```

<a id="sym-1637444"></a>

## boost::dll::detail::mangled_storage_base::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 82 · function

```
void boost::dll::detail::mangled_storage_base::load(library_info & li)
```

AST · строки 82–82

```
82 Вызывает storage_.clear()
82 Вызывает add_symbols(li.symbols())
```

<a id="sym-1637445"></a>

## boost::dll::detail::mangled_storage_base::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 83 · function

```
void boost::dll::detail::mangled_storage_base::load(const boost::dll::fs::path & library_path,bool throw_if_not_native_format=true)
```

AST · строки 83–88

```
86 Вызывает storage_.clear()
87 Вызывает add_symbols(library_info(library_path, throw_if_not_native_format).symbols())
```

<a id="sym-1637446"></a>

## boost::dll::detail::mangled_storage_base::add_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 97 · function

```
void boost::dll::detail::mangled_storage_base::add_alias(const std::string & name)
```

AST · строки 97–103

```
99 Вызывает aliases_.emplace( boost::typeindex::ctti_type_index::type_id<Alias>(), name )
```

<a id="sym-1637447"></a>

## boost::dll::detail::mangled_storage_base::add_symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/mangled_storage_base.hpp, строка 104 · function

```
void boost::dll::detail::mangled_storage_base::add_symbols(const std::vector<std::string> & symbols)
```

AST · строки 104–114

```
106 Перебор — for (auto & sym : symbols)
108   Объявляет — auto dm = demangle_symbol(sym);
109   Если (!dm.empty())
110     Вызывает storage_.emplace_back(sym, dm)
111   Иначе
112     Вызывает storage_.emplace_back(sym, sym)
```

<a id="sym-1637448"></a>

## boost::dll::detail::mangled_storage_impl::get_return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 26 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_return_type(dummy<Return (Args...)>) const
```

AST · строки 26–29

```
28 Возвращает get_name<Return>()
```

<a id="sym-1637449"></a>

## boost::dll::detail::mangled_storage_impl::trim_typename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 32 · prototype

```
void boost::dll::detail::mangled_storage_impl::trim_typename(std::string & val)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637458)

<a id="sym-1637450"></a>

## boost::dll::detail::mangled_storage_impl::get_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 40 · prototype

```
std::string boost::dll::detail::mangled_storage_impl::get_variable(const std::string & name) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637415) · [вариант 2](symbols-1638.md#sym-1637484)

<a id="sym-1637451"></a>

## boost::dll::detail::mangled_storage_impl::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 43 · prototype

```
std::string boost::dll::detail::mangled_storage_impl::get_function(const std::string & name) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637417) · [вариант 2](symbols-1638.md#sym-1637485)

<a id="sym-1637452"></a>

## boost::dll::detail::mangled_storage_impl::get_mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 46 · prototype

```
std::string boost::dll::detail::mangled_storage_impl::get_mem_fn(const std::string & name) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637419) · [вариант 2](symbols-1638.md#sym-1637486)

<a id="sym-1637453"></a>

## boost::dll::detail::mangled_storage_impl::get_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 49 · prototype

```
ctor_sym boost::dll::detail::mangled_storage_impl::get_constructor() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637421) · [вариант 2](symbols-1638.md#sym-1637487)

<a id="sym-1637454"></a>

## boost::dll::detail::mangled_storage_impl::get_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 52 · prototype

```
dtor_sym boost::dll::detail::mangled_storage_impl::get_destructor() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637423) · [вариант 2](symbols-1638.md#sym-1637488)

<a id="sym-1637455"></a>

## boost::dll::detail::mangled_storage_impl::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 55 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_name() const
```

AST · строки 55–60

```
57 Объявляет — auto nm = mangled_storage_base::get_name<T>();
58 Вызывает trim_typename(nm)
59 Возвращает nm
```

<a id="sym-1637456"></a>

## boost::dll::detail::mangled_storage_impl::get_vtable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 63 · prototype

```
std::string boost::dll::detail::mangled_storage_impl::get_vtable() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637489)

<a id="sym-1637457"></a>

## boost::dll::detail::mangled_storage_impl::get_related

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 66 · prototype

```
std::vector<std::string> boost::dll::detail::mangled_storage_impl::get_related() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1638.md#sym-1637426) · [вариант 2](symbols-1638.md#sym-1637491)

<a id="sym-1637458"></a>

## boost::dll::detail::mangled_storage_impl::trim_typename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 70 · function

```
void boost::dll::detail::mangled_storage_impl::trim_typename(std::string & val)
```

AST · строки 70–85

```
73 Если (val.size() >= 6)
75   Объявляет — using namespace std;
76   Объявляет — static constexpr char class_ [7] = "class ";
77   Объявляет — static constexpr char struct_[8] = "struct ";
79   Если (equal(begin(class_), end(class_)-1, val.begin()))
80     Вызывает val.erase(0, 6)
81   Иначе
81     Если (val.size() >= 7)
82       Если (equal(begin(struct_), end(struct_)-1, val.begin()))
83         Вызывает val.erase(0, 7)
```

<a id="sym-1637459"></a>

## boost::dll::detail::parser::try_consume_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 89 · function

```
bool boost::dll::detail::parser::try_consume_prefix(boost::core::string_view & s,boost::core::string_view prefix)
```

AST · строки 89–95

```
90 Объявляет — const bool result = s.starts_with(prefix);
91 Если (result)
92   Вызывает s.remove_prefix(prefix.size())
94 Возвращает result
```

<a id="sym-1637460"></a>

## boost::dll::detail::parser::ignore_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 97 · function

```
bool boost::dll::detail::parser::ignore_prefix(boost::core::string_view & s,boost::core::string_view prefix)
```

AST · строки 97–100

```
98 Вызывает parser::try_consume_prefix(s, prefix)
99 Возвращает true
```

<a id="sym-1637461"></a>

## boost::dll::detail::parser::consume_ptrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 102 · function

```
void boost::dll::detail::parser::consume_ptrs(boost::core::string_view & s)
```

AST · строки 102–106

```
103 Тело цикла — do
104   Цикл с условием — while (parser::try_consume_prefix(s, " "))
103 Условие продолжения — (parser::try_consume_prefix(s, "__ptr32") || parser::try_consume_prefix(s, "__ptr64"))
```

<a id="sym-1637462"></a>

## boost::dll::detail::parser::ignore_ptrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 108 · function

```
bool boost::dll::detail::parser::ignore_ptrs(boost::core::string_view & s)
```

AST · строки 108–111

```
109 Вызывает parser::consume_ptrs(s)
110 Возвращает true
```

<a id="sym-1637463"></a>

## boost::dll::detail::parser::try_consume_visibility

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 113 · function

```
bool boost::dll::detail::parser::try_consume_visibility(boost::core::string_view & s)
```

AST · строки 113–117

```
114 Возвращает parser::try_consume_prefix(s, "public:") || parser::try_consume_prefix(s, "protected:") || parser::try_consume_prefix(s, "private:")
```

<a id="sym-1637464"></a>

## boost::dll::detail::parser::try_consume_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 120 · function

```
bool boost::dll::detail::parser::try_consume_type(boost::core::string_view & s,const mangled_storage_impl & ms)
```

AST · строки 120–167

```
121 Если (std::is_void<T>::value)
122   Возвращает parser::try_consume_prefix(s, "void")
125 Вызывает parser::ignore_prefix(s, "class ")
126 Вызывает parser::ignore_prefix(s, "struct ")
128 Объявляет — const auto& mangled_name = ms.get_name<T>();
130 Операция — static_assert( !std::is_function<typename std::remove_pointer<T>::type>::value, "boost::dll::smart_library on Windows platform does not support " "functions that accept functions. If you wish to see such support " "- please provide a working PR on github with sufficient tests. " "Otherwise simplify the function. For example, use `void*` " "parameter instead of a function pointer. " );
138 Если (!parser::try_consume_prefix(s, mangled_name))
139   Возвращает false
142 Если (std::is_const<typename std::remove_reference<T>::type>::value)
143   Если (!parser::try_consume_prefix(s, " const"))
144     Возвращает false
148 Если (std::is_volatile<typename std::remove_reference<T>::type>::value)
149   Если (!parser::try_consume_prefix(s, " volatile"))
150     Возвращает false
154 Если (std::is_rvalue_reference<T>::value)
155   Если (!parser::try_consume_prefix(s, " &&"))
156     Возвращает false
160 Если (std::is_lvalue_reference<T>::value)
161   Если (!parser::try_consume_prefix(s, " &"))
162     Возвращает false
166 Возвращает parser::ignore_ptrs(s)
```

<a id="sym-1637465"></a>

## boost::dll::detail::parser::try_consume_thiscall

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 169 · function

```
bool boost::dll::detail::parser::try_consume_thiscall(boost::core::string_view & s)
```

AST · строки 169–173

```
170 Вызывает parser::try_consume_prefix(s, " ")
171 Возвращает parser::try_consume_prefix(s, "__cdecl ") // Win 64bit || parser::try_consume_prefix(s, "__thiscall ")
```

<a id="sym-1637466"></a>

## boost::dll::detail::parser::try_consume_arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 176 · function

```
bool boost::dll::detail::parser::try_consume_arg_list(boost::core::string_view & s,const mangled_storage_impl & ms,Return (*)(Arg))
```

AST · строки 176–178

```
177 Возвращает parser::try_consume_type<Arg>(s, ms)
```

<a id="sym-1637467"></a>

## boost::dll::detail::parser::try_consume_arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 181 · function

```
bool boost::dll::detail::parser::try_consume_arg_list(boost::core::string_view & s,const mangled_storage_impl & ms,Return (*)(First,Second,Args...))
```

AST · строки 181–186

```
182 Операция — using next_type = Return (*)(Second, Args...);
183 Возвращает parser::try_consume_type<First>(s, ms) && parser::try_consume_prefix(s, ",") && parser::try_consume_arg_list(s, ms, next_type())
```

<a id="sym-1637468"></a>

## boost::dll::detail::parser::try_consume_arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 189 · function

```
bool boost::dll::detail::parser::try_consume_arg_list(boost::core::string_view & s,const mangled_storage_impl & ms,Return (*)())
```

AST · строки 189–191

```
190 Возвращает parser::try_consume_type<void>(s, ms)
```

<a id="sym-1637469"></a>

## boost::dll::detail::parser::is_destructor_with_name::is_destructor_with_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 197 · function

```
boost::dll::detail::parser::is_destructor_with_name::is_destructor_with_name(const std::string & dtor_name)
```

AST · строки 197–198

```
198 Инициализирует — : dtor_name_(dtor_name)
198 Пустое тело функции.
```

<a id="sym-1637470"></a>

## boost::dll::detail::parser::is_destructor_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 200 · function

```
bool boost::dll::detail::parser::is_destructor_with_name::operator ()(boost::core::string_view s) const
```

AST · строки 200–207

```
201 Возвращает parser::try_consume_visibility(s) && parser::ignore_prefix(s, " virtual") && parser::try_consume_thiscall(s) && parser::try_consume_prefix(s, dtor_name_) && parser::ignore_ptrs(s) && s.empty()
```

<a id="sym-1637471"></a>

## boost::dll::detail::parser::is_destructor_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 209 · function

```
bool boost::dll::detail::parser::is_destructor_with_name::operator ()(const mangled_storage_base::entry & e) const
```

AST · строки 209–211

```
210 Возвращает (*this)(boost::core::string_view(e.demangled.data(), e.demangled.size()))
```

<a id="sym-1637472"></a>

## boost::dll::detail::parser::is_variable_with_name::is_variable_with_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 220 · function

```
boost::dll::detail::parser::is_variable_with_name::is_variable_with_name(const std::string & variable_name,const mangled_storage_impl & ms)
```

AST · строки 220–221

```
221 Инициализирует — : variable_name_(variable_name), ms_(ms)
221 Пустое тело функции.
```

<a id="sym-1637473"></a>

## boost::dll::detail::parser::is_variable_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 223 · function

```
bool boost::dll::detail::parser::is_variable_with_name::operator ()(boost::core::string_view s) const
```

AST · строки 223–231

```
224 Если (parser::try_consume_visibility(s) && !parser::try_consume_prefix(s, " static "))
225   Возвращает false
228 Возвращает parser::try_consume_type<T>(s, ms_) && parser::try_consume_prefix(s, variable_name_) && s.empty()
```

<a id="sym-1637474"></a>

## boost::dll::detail::parser::is_variable_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 233 · function

```
bool boost::dll::detail::parser::is_variable_with_name::operator ()(const mangled_storage_base::entry & e) const
```

AST · строки 233–235

```
234 Возвращает (*this)(boost::core::string_view(e.demangled.data(), e.demangled.size()))
```

<a id="sym-1637475"></a>

## boost::dll::detail::parser::is_constructor_with_name::is_constructor_with_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 244 · function

```
boost::dll::detail::parser::is_constructor_with_name::is_constructor_with_name(const std::string & ctor_name,const mangled_storage_impl & ms)
```

AST · строки 244–245

```
245 Инициализирует — : ctor_name_(ctor_name), ms_(ms)
245 Пустое тело функции.
```

<a id="sym-1637476"></a>

## boost::dll::detail::parser::is_constructor_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 247 · function

```
bool boost::dll::detail::parser::is_constructor_with_name::operator ()(boost::core::string_view s) const
```

AST · строки 247–256

```
248 Возвращает parser::try_consume_visibility(s) && parser::try_consume_thiscall(s) && parser::try_consume_prefix(s, ctor_name_) && parser::try_consume_prefix(s, "(") && parser::try_consume_arg_list(s, ms_, Signature()) && parser::try_consume_prefix(s, ")") && parser::ignore_ptrs(s) && s.empty()
```

<a id="sym-1637477"></a>

## boost::dll::detail::parser::is_constructor_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 258 · function

```
bool boost::dll::detail::parser::is_constructor_with_name::operator ()(const mangled_storage_base::entry & e) const
```

AST · строки 258–260

```
259 Возвращает (*this)(boost::core::string_view(e.demangled.data(), e.demangled.size()))
```

<a id="sym-1637478"></a>

## boost::dll::detail::parser::is_function_with_name::is_function_with_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 272 · function

```
boost::dll::detail::parser::is_function_with_name::is_function_with_name(const std::string & function_name,const mangled_storage_impl & ms)
```

AST · строки 272–273

```
273 Инициализирует — : function_name_(function_name), ms_(ms)
273 Пустое тело функции.
```

<a id="sym-1637479"></a>

## boost::dll::detail::parser::is_function_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 275 · function

```
bool boost::dll::detail::parser::is_function_with_name::operator ()(boost::core::string_view s) const
```

AST · строки 275–290

```
276 Если (parser::try_consume_visibility(s) && !parser::try_consume_prefix(s, " static "))
277   Возвращает false
280 Операция — using Signature = Result(*)(Args...);
281 Возвращает parser::try_consume_type<Result>(s, ms_) && parser::ignore_prefix(s, " ") && parser::try_consume_prefix(s, "__cdecl ") && parser::try_consume_prefix(s, function_name_) && parser::try_consume_prefix(s, "(") && parser::try_consume_arg_list(s, ms_, Signature()) && parser::try_consume_prefix(s, ")") && parser::ignore_ptrs(s) && s.empty()
```

<a id="sym-1637480"></a>

## boost::dll::detail::parser::is_function_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 292 · function

```
bool boost::dll::detail::parser::is_function_with_name::operator ()(const mangled_storage_base::entry & e) const
```

AST · строки 292–294

```
293 Возвращает (*this)(boost::core::string_view(e.demangled.data(), e.demangled.size()))
```

<a id="sym-1637481"></a>

## boost::dll::detail::parser::is_mem_fn_with_name::is_mem_fn_with_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 306 · function

```
boost::dll::detail::parser::is_mem_fn_with_name::is_mem_fn_with_name(const std::string & function_name,const mangled_storage_impl & ms)
```

AST · строки 306–307

```
307 Инициализирует — : function_name_(function_name), ms_(ms)
307 Пустое тело функции.
```

<a id="sym-1637482"></a>

## boost::dll::detail::parser::is_mem_fn_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 309 · function

```
bool boost::dll::detail::parser::is_mem_fn_with_name::operator ()(boost::core::string_view s) const
```

AST · строки 309–326

```
310 Операция — using Signature = Result(*)(Args...);
311 Возвращает parser::try_consume_visibility(s) && parser::ignore_prefix(s, " virtual") && parser::try_consume_prefix(s, " ") && parser::try_consume_type<Result>(s, ms_) && parser::try_consume_thiscall(s) && parser::try_consume_type<typename std::remove_cv<Class>::type>(s, ms_) && parser::try_consume_prefix(s, "::") && parser::try_consume_prefix(s, function_name_) && parser::try_consume_prefix(s, "(") && parser::try_consume_arg_list(s, ms_, Signature()) && parser::try_consume_prefix(s, ")") && (!std::is_const<Class>::value || parser::try_consume_prefix(s, "const ")) && (!std::is_volatile<Class>::value || parser::try_consume_prefix(s, "volatile ")) && parser::ignore_ptrs(s) && s.empty()
```

<a id="sym-1637483"></a>

## boost::dll::detail::parser::is_mem_fn_with_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 328 · function

```
bool boost::dll::detail::parser::is_mem_fn_with_name::operator ()(const mangled_storage_base::entry & e) const
```

AST · строки 328–330

```
329 Возвращает (*this)(boost::core::string_view(e.demangled.data(), e.demangled.size()))
```

<a id="sym-1637484"></a>

## boost::dll::detail::mangled_storage_impl::get_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 335 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_variable(const std::string & name) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_MSVC_HPP_
```

AST · строки 335–342

```
336 Объявляет — const auto found = std::find_if(storage_.begin(), storage_.end(), parser::is_variable_with_name<T>(name, *this));
338 Если (found != storage_.end())
339   Возвращает found->mangled
340 Иначе
341   Возвращает ""
```

<a id="sym-1637485"></a>

## boost::dll::detail::mangled_storage_impl::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 345 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_function(const std::string & name) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_MSVC_HPP_
```

AST · строки 345–352

```
346 Объявляет — const auto found = std::find_if(storage_.begin(), storage_.end(), parser::is_function_with_name<Func*>(name, *this));
348 Если (found != storage_.end())
349   Возвращает found->mangled
350 Иначе
351   Возвращает ""
```

<a id="sym-1637486"></a>

## boost::dll::detail::mangled_storage_impl::get_mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 355 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_mem_fn(const std::string & name) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_MSVC_HPP_
```

AST · строки 355–362

```
356 Объявляет — const auto found = std::find_if(storage_.begin(), storage_.end(), parser::is_mem_fn_with_name<Class, Func*>(name, *this));
358 Если (found != storage_.end())
359   Возвращает found->mangled
360 Иначе
361   Возвращает ""
```

<a id="sym-1637487"></a>

## boost::dll::detail::mangled_storage_impl::get_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 366 · function

```
ctor_sym boost::dll::detail::mangled_storage_impl::get_constructor() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_MSVC_HPP_
```

AST · строки 366–390

```
367 Объявляет — std::string ctor_name;
368 Объявляет — std::string unscoped_cname;
370 Объявляет — auto class_name = get_return_type(dummy<Signature>());
371 Объявляет — auto pos = class_name.rfind("::");
372 Если (pos == std::string::npos)
374   Записывает в ctor_name значение class_name+ "::" + class_name
375   Записывает в unscoped_cname значение class_name
377 Иначе
379   Записывает в unscoped_cname значение class_name.substr(pos+2)
380   Записывает в ctor_name значение class_name+ "::" + unscoped_cname
384 Объявляет — const auto f = std::find_if(storage_.begin(), storage_.end(), parser::is_constructor_with_name<Signature*>(ctor_name, *this));
386 Если (f != storage_.end())
387   Возвращает f->mangled
388 Иначе
389   Возвращает ""
```

<a id="sym-1637488"></a>

## boost::dll::detail::mangled_storage_impl::get_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 393 · function

```
dtor_sym boost::dll::detail::mangled_storage_impl::get_destructor() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_MSVC_HPP_
```

AST · строки 393–417

```
394 Объявляет — std::string dtor_name;
395 Объявляет — std::string unscoped_cname;
397 Объявляет — auto class_name = get_name<Class>();
398 Объявляет — auto pos = class_name.rfind("::");
399 Если (pos == std::string::npos)
401   Записывает в dtor_name значение class_name+ "::~" + class_name + "(void)"
402   Записывает в unscoped_cname значение class_name
404 Иначе
406   Записывает в unscoped_cname значение class_name.substr(pos+2)
407   Записывает в dtor_name значение class_name+ "::~" + unscoped_cname + "(void)"
411 Объявляет — const auto found = std::find_if(storage_.begin(), storage_.end(), parser::is_destructor_with_name(dtor_name));
413 Если (found != storage_.end())
414   Возвращает found->mangled
415 Иначе
416   Возвращает ""
```

<a id="sym-1637489"></a>

## boost::dll::detail::mangled_storage_impl::get_vtable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 420 · function

```
std::string boost::dll::detail::mangled_storage_impl::get_vtable() const
```

AST · строки 420–435

```
421 Объявляет — std::string id = "const " + get_name<T>() + "::`vftable'";
423 Объявляет — auto predicate = [&](const mangled_storage_base::entry & e) { return e.demangled == id; };
428 Объявляет — auto found = std::find_if(storage_.begin(), storage_.end(), predicate);
431 Если (found != storage_.end())
432   Возвращает found->mangled
433 Иначе
434   Возвращает ""
```

<a id="sym-1637490"></a>

## boost::dll::detail::mangled_storage_impl::get_vtable::__anond8dd1b4b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 424 · function

```
boost::dll::detail::mangled_storage_impl::get_vtable::__anond8dd1b4b0102(const mangled_storage_base::entry & e)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [&]
425 Возвращает e.demangled == id
```

<a id="sym-1637491"></a>

## boost::dll::detail::mangled_storage_impl::get_related

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/demangling/msvc.hpp, строка 438 · function

```
std::vector<std::string> boost::dll::detail::mangled_storage_impl::get_related() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_DLL_DETAIL_DEMANGLING_MSVC_HPP_
```

AST · строки 438–449

```
439 Объявляет — std::vector<std::string> ret;
440 Объявляет — auto name = get_name<T>();
442 Перебор — for (auto & c : storage_)
444   Если (c.demangled.find(name) != std::string::npos)
445     Вызывает ret.push_back(c.demangled)
448 Возвращает ret
```

<a id="sym-1637492"></a>

## boost::dll::detail::elf_info::parsing_supported

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 116 · function

```
bool boost::dll::detail::elf_info::parsing_supported(std::ifstream & fs)
```

AST · строки 116–131

```
117 Объявляет — const unsigned char magic_bytes[5] = { 0x7f, 'E', 'L', 'F', sizeof(std::uint32_t) == sizeof(AddressOffsetT) ? 1 : 2 };
121 Объявляет — unsigned char ch;
122 Вызывает fs.seekg(0)
123 Цикл — for (std::size_t i = 0; i < sizeof(magic_bytes); ++i)
124   Операция — fs >> ch
125   Если (ch != magic_bytes[i])
126     Возвращает false
130 Возвращает true
```

<a id="sym-1637493"></a>

## boost::dll::detail::elf_info::sections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 133 · function

```
std::vector<std::string> boost::dll::detail::elf_info::sections(std::ifstream & fs)
```

AST · строки 133–151

```
134 Объявляет — std::vector<std::string> ret;
135 Объявляет — std::vector<char> names;
136 Вызывает sections_names_raw(fs, names)
138 Объявляет — const char* name_begin = &names[0];
139 Объявляет — const char* const name_end = name_begin + names.size();
140 Вызывает ret.reserve(header(fs).e_shnum)
141 Тело цикла — do
142   Если (*name_begin)
143     Вызывает ret.push_back(name_begin)
144     Обновляет name_begin операцией += с ret.back().size() + 1
145   Иначе
146     Операция — ++name_begin
141 Условие продолжения — (name_begin != name_end)
150 Возвращает ret
```

<a id="sym-1637494"></a>

## boost::dll::detail::elf_info::checked_seekg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 155 · function

```
void boost::dll::detail::elf_info::checked_seekg(std::ifstream & fs,Integer pos)
```

AST · строки 155–166

```
156 Если (pos < 0)
157   Вызывает boost::throw_exception(std::runtime_error("Integral underflow while getting info from ELF file"))
159 Если (static_cast<std::streamoff>(pos) < 0)
160   Вызывает boost::throw_exception(std::runtime_error("Integral overflow while getting info from ELF file"))
165 Вызывает fs.seekg(static_cast<std::streamoff>(pos))
```

<a id="sym-1637495"></a>

## boost::dll::detail::elf_info::read_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 169 · function

```
void boost::dll::detail::elf_info::read_raw(std::ifstream & fs,T & value,std::size_t size=sizeof (T))
```

AST · строки 169–171

```
170 Вызывает fs.read(reinterpret_cast<char*>(&value), size)
```

<a id="sym-1637496"></a>

## boost::dll::detail::elf_info::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 173 · function

```
header_t boost::dll::detail::elf_info::header(std::ifstream & fs)
```

AST · строки 173–180

```
174 Объявляет — header_t elf;
176 Вызывает fs.seekg(0)
177 Вызывает read_raw(fs, elf)
179 Возвращает elf
```

<a id="sym-1637497"></a>

## boost::dll::detail::elf_info::sections_names_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 182 · function

```
void boost::dll::detail::elf_info::sections_names_raw(std::ifstream & fs,std::vector<char> & sections)
```

AST · строки 182–192

```
183 Объявляет — const header_t elf = header(fs);
185 Объявляет — section_t section_names_section;
186 Вызывает checked_seekg(fs, elf.e_shoff + elf.e_shstrndx * sizeof(section_t))
187 Вызывает read_raw(fs, section_names_section)
189 Вызывает sections.resize(static_cast<std::size_t>(section_names_section.sh_size) + 1, '\0')
190 Вызывает checked_seekg(fs, section_names_section.sh_offset)
191 Вызывает read_raw(fs, sections[0], static_cast<std::size_t>(section_names_section.sh_size))
```

<a id="sym-1637498"></a>

## boost::dll::detail::elf_info::symbols_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 194 · function

```
void boost::dll::detail::elf_info::symbols_text(std::ifstream & fs,std::vector<symbol_t> & symbols,std::vector<char> & text)
```

AST · строки 194–198

```
195 Объявляет — std::vector<char> names;
196 Вызывает sections_names_raw(fs, names)
197 Вызывает symbols_text(fs, symbols, text, names)
```

<a id="sym-1637499"></a>

## boost::dll::detail::elf_info::symbols_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 200 · function

```
void boost::dll::detail::elf_info::symbols_text(std::ifstream & fs,std::vector<symbol_t> & symbols,std::vector<char> & text,const std::vector<char> & names)
```

AST · строки 200–260

```
201 Объявляет — const header_t elf = header(fs);
202 Вызывает checked_seekg(fs, elf.e_shoff)
206 Объявляет — AddressOffsetT symtab_size = 0;
207 Объявляет — AddressOffsetT symtab_offset = 0;
208 Объявляет — AddressOffsetT strtab_size = 0;
209 Объявляет — AddressOffsetT strtab_offset = 0;
211 Объявляет — AddressOffsetT dynsym_size = 0;
212 Объявляет — AddressOffsetT dynsym_offset = 0;
213 Объявляет — AddressOffsetT dynstr_size = 0;
214 Объявляет — AddressOffsetT dynstr_offset = 0;
216 Цикл — for (std::size_t i = 0; i < elf.e_shnum; ++i)
217   Объявляет — section_t section;
218   Вызывает read_raw(fs, section)
219   Если (section.sh_name >= names.size())
220     Переходит к следующей итерации — continue;
222   Объявляет — const char* name = &names[section.sh_name];
224   Если (section.sh_type == SHT_SYMTAB_ && !std::strcmp(name, ".symtab"))
225     Записывает в symtab_size значение section.sh_size
226     Записывает в symtab_offset значение section.sh_offset
227   Иначе
227     Если (section.sh_type == SHT_STRTAB_)
228       Если (!std::strcmp(name, ".dynstr"))
229         Записывает в dynstr_size значение section.sh_size
230         Записывает в dynstr_offset значение section.sh_offset
231       Иначе
231         Если (!std::strcmp(name, ".strtab"))
232           Записывает в strtab_size значение section.sh_size
233           Записывает в strtab_offset значение section.sh_offset
235     Иначе
235       Если (section.sh_type == SHT_DYNSYM_ && !std::strcmp(name, ".dynsym"))
236         Записывает в dynsym_size значение section.sh_size
237         Записывает в dynsym_offset значение section.sh_offset
241 Если (!symtab_size || !strtab_size)
243   Записывает в symtab_size значение dynsym_size
244   Записывает в symtab_offset значение dynsym_offset
245   Записывает в strtab_size значение dynstr_size
246   Записывает в strtab_offset значение dynstr_offset
249 Если (!symtab_size || !strtab_size)
250   Завершает вызов без значения
253 Вызывает text.resize(static_cast<std::size_t>(strtab_size) + 1, '\0')
254 Вызывает checked_seekg(fs, strtab_offset)
255 Вызывает read_raw(fs, text[0], static_cast<std::size_t>(strtab_size))
257 Вызывает symbols.resize(static_cast<std::size_t>(symtab_size / sizeof(symbol_t)))
258 Вызывает checked_seekg(fs, symtab_offset)
259 Вызывает read_raw(fs, symbols[0], static_cast<std::size_t>(symtab_size - (symtab_size % sizeof(symbol_t))) )
```

<a id="sym-1637500"></a>

## boost::dll::detail::elf_info::is_visible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 262 · function

```
bool boost::dll::detail::elf_info::is_visible(const symbol_t & sym)
```

AST · строки 262–268

```
263 Объявляет — const unsigned char visibility = (sym.st_other & 0x03);
266 Возвращает (visibility == STV_DEFAULT_ || visibility == STV_PROTECTED_) && (sym.st_info >> 4) != STB_LOCAL_ && !!sym.st_size
```

<a id="sym-1637501"></a>

## boost::dll::detail::elf_info::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 271 · function

```
std::vector<std::string> boost::dll::detail::elf_info::symbols(std::ifstream & fs)
```

AST · строки 271–289

```
272 Объявляет — std::vector<std::string> ret;
274 Объявляет — std::vector<symbol_t> symbols;
275 Объявляет — std::vector<char> text;
276 Вызывает symbols_text(fs, symbols, text)
278 Вызывает ret.reserve(symbols.size())
279 Цикл — for (std::size_t i = 0; i < symbols.size(); ++i)
280   Если (is_visible(symbols[i]) && symbols[i].st_name < text.size())
281     Вызывает ret.push_back(&text[symbols[i].st_name])
282     Если (ret.back().empty())
283       Вызывает ret.pop_back()
288 Возвращает ret
```

<a id="sym-1637502"></a>

## boost::dll::detail::elf_info::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/elf_info.hpp, строка 291 · function

```
std::vector<std::string> boost::dll::detail::elf_info::symbols(std::ifstream & fs,const char * section_name)
```

AST · строки 291–336

```
292 Объявляет — std::vector<std::string> ret;
294 Объявляет — std::size_t index = 0;
295 Объявляет — std::size_t ptrs_in_section_count = 0;
297 Объявляет — std::vector<char> names;
298 Вызывает sections_names_raw(fs, names)
300 Объявляет — const header_t elf = header(fs);
302 Цикл — for (; index < elf.e_shnum; ++index)
303   Объявляет — section_t section;
304   Вызывает checked_seekg(fs, elf.e_shoff + index * sizeof(section_t))
305   Вызывает read_raw(fs, section)
307   Если (!std::strcmp(&names.at(section.sh_name), section_name))
308     Если (!section.sh_entsize)
309       Записывает в section.sh_entsize значение 1
311     Записывает в ptrs_in_section_count значение static_cast<std::size_t>(section.sh_size / section.sh_entsize)
312     Выходит из ближайшего цикла или switch — break;
316 Объявляет — std::vector<symbol_t> symbols;
317 Объявляет — std::vector<char> text;
318 Вызывает symbols_text(fs, symbols, text, names)
320 Если (ptrs_in_section_count < symbols.size())
321   Вызывает ret.reserve(ptrs_in_section_count)
322 Иначе
323   Вызывает ret.reserve(symbols.size())
326 Цикл — for (std::size_t i = 0; i < symbols.size(); ++i)
327   Если (symbols[i].st_shndx == index && is_visible(symbols[i]) && symbols[i].st_name < text.size())
328     Вызывает ret.push_back(&text[symbols[i].st_name])
329     Если (ret.back().empty())
330       Вызывает ret.pop_back()
335 Возвращает ret
```

<a id="sym-1637503"></a>

## boost::dll::experimental::detail::function_tuple::function_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/import_mangled_helpers.hpp, строка 75 · function

```
boost::dll::experimental::detail::function_tuple::function_tuple(Return (* t)(Args...),T2 * t2,Ts * ...ts)
```

AST · строки 75–78

```
76 Инициализирует — : function_tuple<T2, Ts...>(t2, ts...) , f_(t)
78 Пустое тело функции.
```

<a id="sym-1637504"></a>

## boost::dll::experimental::detail::function_tuple::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/import_mangled_helpers.hpp, строка 80 · function

```
Return boost::dll::experimental::detail::function_tuple::operator ()(Args...args) const
```

AST · строки 80–82

```
81 Возвращает (*f_)(static_cast<Args>(args)...)
```

<a id="sym-1637505"></a>

## boost::dll::experimental::detail::function_tuple::function_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/import_mangled_helpers.hpp, строка 90 · function

```
boost::dll::experimental::detail::function_tuple::function_tuple(Return (* t)(Args...))
```

AST · строки 90–92

```
91 Инициализирует — : f_(t)
92 Пустое тело функции.
```

<a id="sym-1637506"></a>

## boost::dll::experimental::detail::function_tuple::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/import_mangled_helpers.hpp, строка 94 · function

```
Return boost::dll::experimental::detail::function_tuple::operator ()(Args...args) const
```

AST · строки 94–96

```
95 Возвращает (*f_)(static_cast<Args>(args)...)
```

<a id="sym-1637507"></a>

## boost::dll::experimental::detail::mem_fn_tuple::mem_fn_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/import_mangled_helpers.hpp, строка 259 · function

```
boost::dll::experimental::detail::mem_fn_tuple::mem_fn_tuple(mem_fn f,typename T2::mem_fn t2,typename Ts::mem_fn...ts)
```

AST · строки 259–262

```
260 Инициализирует — : mem_fn_tuple<T2, Ts...>(t2, ts...) , f_(f)
262 Пустое тело функции.
```

<a id="sym-1637508"></a>

## boost::dll::experimental::detail::mem_fn_tuple::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/import_mangled_helpers.hpp, строка 264 · function

```
Return boost::dll::experimental::detail::mem_fn_tuple::operator ()(Class * const cl,Args...args) const
```

AST с фрагментами · строки 264–266

```
265 Возвращает (cl->*f_)(static_cast<Args>(args)...)
```

<a id="sym-1637509"></a>

## boost::dll::experimental::detail::mem_fn_tuple::mem_fn_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/import_mangled_helpers.hpp, строка 276 · function

```
boost::dll::experimental::detail::mem_fn_tuple::mem_fn_tuple(mem_fn f)
```

AST · строки 276–278

```
277 Инициализирует — : f_(f)
278 Пустое тело функции.
```

<a id="sym-1637510"></a>

## boost::dll::experimental::detail::mem_fn_tuple::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/import_mangled_helpers.hpp, строка 280 · function

```
Return boost::dll::experimental::detail::mem_fn_tuple::operator ()(Class * const cl,Args...args) const
```

AST с фрагментами · строки 280–282

```
281 Возвращает (cl->*f_)(static_cast<Args>(args)...)
```

<a id="sym-1637511"></a>

## boost::dll::detail::macho_info::parsing_supported

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/macho_info.hpp, строка 171 · function

```
bool boost::dll::detail::macho_info::parsing_supported(std::ifstream & fs)
```

AST · строки 171–178

```
172 Объявляет — static const uint32_t magic_bytes = (sizeof(AddressOffsetT) <= sizeof(uint32_t) ? 0xfeedface : 0xfeedfacf);
174 Объявляет — uint32_t magic;
175 Вызывает fs.seekg(0)
176 Вызывает fs.read(reinterpret_cast<char*>(&magic), sizeof(magic))
177 Возвращает (magic_bytes == magic)
```

<a id="sym-1637512"></a>

## boost::dll::detail::macho_info::read_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/macho_info.hpp, строка 182 · function

```
void boost::dll::detail::macho_info::read_raw(std::ifstream & fs,T & value,std::size_t size=sizeof (T))
```

AST · строки 182–184

```
183 Вызывает fs.read(reinterpret_cast<char*>(&value), size)
```

<a id="sym-1637513"></a>

## boost::dll::detail::macho_info::command_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/macho_info.hpp, строка 187 · function

```
void boost::dll::detail::macho_info::command_finder(std::ifstream & fs,uint32_t cmd_num,F callback_f)
```

AST · строки 187–203

```
188 Объявляет — const header_t h = header(fs);
189 Объявляет — load_command_t command;
190 Вызывает fs.seekg(sizeof(header_t))
191 Цикл — for (std::size_t i = 0; i < h.ncmds; ++i)
192   Объявляет — const std::ifstream::pos_type pos = fs.tellg();
193   Вызывает read_raw(fs, command)
194   Если (command.cmd != cmd_num)
195     Вызывает fs.seekg(pos + static_cast<std::ifstream::pos_type>(command.cmdsize))
196     Переходит к следующей итерации — continue;
199   Вызывает fs.seekg(pos)
200   Вызывает callback_f(fs)
201   Вызывает fs.seekg(pos + static_cast<std::ifstream::pos_type>(command.cmdsize))
```

<a id="sym-1637514"></a>

## boost::dll::detail::macho_info::section_names_gather::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/macho_info.hpp, строка 208 · function

```
void boost::dll::detail::macho_info::section_names_gather::operator ()(std::ifstream & fs) const
```

AST · строки 208–224

```
209 Объявляет — segment_t segment;
210 Вызывает read_raw(fs, segment)
212 Объявляет — section_t section;
213 Вызывает ret.reserve(ret.size() + segment.nsects)
214 Цикл — for (std::size_t j = 0; j < segment.nsects; ++j)
215   Вызывает read_raw(fs, section)
218   Записывает в section.segname[0] значение '\0'
219   Вызывает ret.push_back(section.sectname)
220   Если (ret.back().empty())
221     Вызывает ret.pop_back()
```

<a id="sym-1637515"></a>

## boost::dll::detail::macho_info::symbol_names_gather::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/macho_info.hpp, строка 231 · function

```
void boost::dll::detail::macho_info::symbol_names_gather::operator ()(std::ifstream & fs) const
```

AST · строки 231–266

```
232 Объявляет — symbol_header_t symbh;
233 Вызывает read_raw(fs, symbh)
234 Вызывает ret.reserve(ret.size() + symbh.nsyms)
236 Объявляет — nlist_t symbol;
237 Объявляет — std::string symbol_name;
238 Цикл — for (std::size_t j = 0; j < symbh.nsyms; ++j)
239   Вызывает fs.seekg(symbh.symoff + j * sizeof(nlist_t))
240   Вызывает read_raw(fs, symbol)
241   Если (!symbol.n_strx)
242     Переходит к следующей итерации — continue;
245   Если ((symbol.n_type & 0x0e) != 0xe || !symbol.n_sect)
246     Переходит к следующей итерации — continue;
249   Если (section_index && section_index != symbol.n_sect)
250     Переходит к следующей итерации — continue;
253   Вызывает fs.seekg(symbh.stroff + symbol.n_strx)
254   Вызывает std::getline(fs, symbol_name, '\0')
255   Если (symbol_name.empty())
256     Переходит к следующей итерации — continue;
259   Если (symbol_name[0] == '_')
261     Вызывает ret.push_back(symbol_name.c_str() + 1)
262   Иначе
263     Вызывает ret.push_back(symbol_name)
```

<a id="sym-1637516"></a>

## boost::dll::detail::macho_info::sections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/macho_info.hpp, строка 270 · function

```
std::vector<std::string> boost::dll::detail::macho_info::sections(std::ifstream & fs)
```

AST · строки 270–275

```
271 Объявляет — std::vector<std::string> ret;
272 Объявляет — section_names_gather f = { ret };
273 Вызывает command_finder(fs, SEGMENT_CMD_NUMBER, f)
274 Возвращает ret
```

<a id="sym-1637517"></a>

## boost::dll::detail::macho_info::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/macho_info.hpp, строка 278 · function

```
header_t boost::dll::detail::macho_info::header(std::ifstream & fs)
```

AST · строки 278–285

```
279 Объявляет — header_t h;
281 Вызывает fs.seekg(0)
282 Вызывает read_raw(fs, h)
284 Возвращает h
```

<a id="sym-1637518"></a>

## boost::dll::detail::macho_info::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/macho_info.hpp, строка 288 · function

```
std::vector<std::string> boost::dll::detail::macho_info::symbols(std::ifstream & fs)
```

AST · строки 288–293

```
289 Объявляет — std::vector<std::string> ret;
290 Объявляет — symbol_names_gather f = { ret, 0 };
291 Вызывает command_finder(fs, load_command_types::LC_SYMTAB_, f)
292 Возвращает ret
```

<a id="sym-1637519"></a>

## boost::dll::detail::macho_info::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/macho_info.hpp, строка 295 · function

```
std::vector<std::string> boost::dll::detail::macho_info::symbols(std::ifstream & fs,const char * section_name)
```

AST · строки 295–310

```
297 Объявляет — std::vector<std::string> ret = sections(fs);
298 Объявляет — std::vector<std::string>::iterator it = std::find(ret.begin(), ret.end(), section_name);
299 Если (it == ret.end())
301   Вызывает ret.clear()
302   Возвращает ret
306 Объявляет — symbol_names_gather f = { ret, static_cast<std::size_t>(1 + (it - ret.begin())) };
307 Вызывает ret.clear()
308 Вызывает command_finder(fs, load_command_types::LC_SYMTAB_, f)
309 Возвращает ret
```

<a id="sym-1637520"></a>

## boost::dll::detail::pe_info::read_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/pe_info.hpp, строка 173 · function

```
void boost::dll::detail::pe_info::read_raw(std::ifstream & fs,T & value,std::size_t size=sizeof (T))
```

AST · строки 173–175

```
174 Вызывает fs.read(reinterpret_cast<char*>(&value), size)
```

<a id="sym-1637521"></a>

## boost::dll::detail::pe_info::parsing_supported

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/pe_info.hpp, строка 178 · function

```
bool boost::dll::detail::pe_info::parsing_supported(std::ifstream & fs)
```

AST · строки 178–194

```
179 Объявляет — dos_t dos;
180 Вызывает fs.seekg(0)
181 Вызывает fs.read(reinterpret_cast<char*>(&dos), sizeof(dos))
184 Если (dos.e_magic != 0x4D5A && dos.e_magic != 0x5A4D)
185   Возвращает false
188 Объявляет — header_t h;
189 Вызывает fs.seekg(dos.e_lfanew)
190 Вызывает fs.read(reinterpret_cast<char*>(&h), sizeof(h))
192 Возвращает h.Signature == 0x00004550 // 'PE00' && h.OptionalHeader.Magic == (sizeof(std::uint32_t) == sizeof(AddressOffsetT) ? 0x10B : 0x20B)
```

<a id="sym-1637522"></a>

## boost::dll::detail::pe_info::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/pe_info.hpp, строка 197 · function

```
header_t boost::dll::detail::pe_info::header(std::ifstream & fs)
```

AST · строки 197–208

```
198 Объявляет — header_t h;
200 Объявляет — dos_t dos;
201 Вызывает fs.seekg(0)
202 Вызывает read_raw(fs, dos)
204 Вызывает fs.seekg(dos.e_lfanew)
205 Вызывает read_raw(fs, h)
207 Возвращает h
```

<a id="sym-1637523"></a>

## boost::dll::detail::pe_info::exports

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/pe_info.hpp, строка 210 · function

```
exports_t boost::dll::detail::pe_info::exports(std::ifstream & fs,const header_t & h)
```

AST · строки 210–227

```
211 Объявляет — static const unsigned int IMAGE_DIRECTORY_ENTRY_EXPORT_ = 0;
212 Объявляет — const std::size_t exp_virtual_address = h.OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_EXPORT_].VirtualAddress;
213 Объявляет — exports_t exports;
215 Если (exp_virtual_address == 0)
217   Вызывает std::memset(&exports, 0, sizeof(exports))
218   Возвращает exports
221 Объявляет — const std::size_t real_offset = get_file_offset(fs, exp_virtual_address, h);
223 Вызывает fs.seekg(real_offset)
224 Вызывает read_raw(fs, exports)
226 Возвращает exports
```

<a id="sym-1637524"></a>

## boost::dll::detail::pe_info::get_file_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/pe_info.hpp, строка 229 · function

```
std::size_t boost::dll::detail::pe_info::get_file_offset(std::ifstream & fs,std::size_t virtual_address,const header_t & h)
```

AST · строки 229–249

```
230 Объявляет — section_t image_section_header;
233 Объявляет — dos_t dos;
234 Вызывает fs.seekg(0)
235 Вызывает read_raw(fs, dos)
236 Вызывает fs.seekg(dos.e_lfanew + sizeof(header_t))
239 Цикл — for (std::size_t i = 0;i < h.FileHeader.NumberOfSections;++i)
240   Вызывает read_raw(fs, image_section_header)
241   Если (virtual_address >= image_section_header.VirtualAddress && virtual_address < image_section_header.VirtualAddress + image_section_header.SizeOfRawData)
244     Возвращает image_section_header.PointerToRawData + virtual_address - image_section_header.VirtualAddress
248 Возвращает 0
```

<a id="sym-1637525"></a>

## boost::dll::detail::pe_info::sections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/pe_info.hpp, строка 252 · function

```
std::vector<std::string> boost::dll::detail::pe_info::sections(std::ifstream & fs)
```

AST · строки 252–278

```
253 Объявляет — std::vector<std::string> ret;
255 Объявляет — const header_t h = header(fs);
256 Вызывает ret.reserve(h.FileHeader.NumberOfSections)
259 Объявляет — section_t image_section_header;
260 Объявляет — char name_helper[section_t::IMAGE_SIZEOF_SHORT_NAME_ + 1];
261 Вызывает std::memset(name_helper, 0, sizeof(name_helper))
262 Цикл — for (std::size_t i = 0;i < h.FileHeader.NumberOfSections;++i)
264   Вызывает read_raw(fs, image_section_header)
265   Вызывает std::memcpy(name_helper, image_section_header.Name, section_t::IMAGE_SIZEOF_SHORT_NAME_)
267   Если (name_helper[0] != '/')
268     Вызывает ret.push_back(name_helper)
269   Иначе
273     Вызывает ret.push_back(name_helper)
277 Возвращает ret
```

<a id="sym-1637526"></a>

## boost::dll::detail::pe_info::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/pe_info.hpp, строка 280 · function

```
std::vector<std::string> boost::dll::detail::pe_info::symbols(std::ifstream & fs)
```

AST · строки 280–305

```
281 Объявляет — std::vector<std::string> ret;
283 Объявляет — const header_t h = header(fs);
284 Объявляет — const exports_t exprt = exports(fs, h);
285 Объявляет — const std::size_t exported_symbols = exprt.NumberOfNames;
287 Если (exported_symbols == 0)
288   Возвращает ret
291 Объявляет — const std::size_t fixed_names_addr = get_file_offset(fs, exprt.AddressOfNames, h);
293 Вызывает ret.reserve(exported_symbols)
294 Объявляет — boost::dll::detail::DWORD_ name_offset;
295 Объявляет — std::string symbol_name;
296 Цикл — for (std::size_t i = 0;i < exported_symbols;++i)
297   Вызывает fs.seekg(fixed_names_addr + i * sizeof(name_offset))
298   Вызывает read_raw(fs, name_offset)
299   Вызывает fs.seekg(get_file_offset(fs, name_offset, h))
300   Вызывает std::getline(fs, symbol_name, '\0')
301   Вызывает ret.push_back(symbol_name)
304 Возвращает ret
```

<a id="sym-1637527"></a>

## boost::dll::detail::pe_info::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/pe_info.hpp, строка 307 · function

```
std::vector<std::string> boost::dll::detail::pe_info::symbols(std::ifstream & fs,const char * section_name)
```

AST · строки 307–369

```
308 Объявляет — std::vector<std::string> ret;
310 Объявляет — const header_t h = header(fs);
312 Объявляет — std::size_t section_begin_addr = 0;
313 Объявляет — std::size_t section_end_addr = 0;
316 Объявляет — section_t image_section_header;
317 Объявляет — char name_helper[section_t::IMAGE_SIZEOF_SHORT_NAME_ + 1];
318 Вызывает std::memset(name_helper, 0, sizeof(name_helper))
319 Цикл — for (std::size_t i = 0;i < h.FileHeader.NumberOfSections;++i)
321   Вызывает read_raw(fs, image_section_header)
322   Вызывает std::memcpy(name_helper, image_section_header.Name, section_t::IMAGE_SIZEOF_SHORT_NAME_)
323   Если (!std::strcmp(section_name, name_helper))
324     Записывает в section_begin_addr значение image_section_header.PointerToRawData
325     Записывает в section_end_addr значение section_begin_addr + image_section_header.SizeOfRawData
330 Если (section_begin_addr == 0 || section_end_addr == 0)
331   Возвращает ret
334 Объявляет — const exports_t exprt = exports(fs, h);
335 Объявляет — const std::size_t exported_symbols = exprt.NumberOfFunctions;
336 Объявляет — const std::size_t fixed_names_addr = get_file_offset(fs, exprt.AddressOfNames, h);
337 Объявляет — const std::size_t fixed_ordinals_addr = get_file_offset(fs, exprt.AddressOfNameOrdinals, h);
338 Объявляет — const std::size_t fixed_functions_addr = get_file_offset(fs, exprt.AddressOfFunctions, h);
340 Вызывает ret.reserve(exported_symbols)
341 Объявляет — boost::dll::detail::DWORD_ ptr;
342 Объявляет — boost::dll::detail::WORD_ ordinal;
343 Объявляет — std::string symbol_name;
344 Цикл — for (std::size_t i = 0;i < exported_symbols;++i)
346   Вызывает fs.seekg(fixed_ordinals_addr + i * sizeof(ordinal))
347   Вызывает read_raw(fs, ordinal)
348   Если (ordinal >= exported_symbols)
349     Переходит к следующей итерации — continue;
353   Вызывает fs.seekg(fixed_functions_addr + ordinal * sizeof(ptr))
354   Вызывает read_raw(fs, ptr)
355   Записывает в ptr значение static_cast<boost::dll::detail::DWORD_>( get_file_offset(fs, ptr, h) )
357   Если (ptr >= section_end_addr || ptr < section_begin_addr)
358     Переходит к следующей итерации — continue;
361   Вызывает fs.seekg(fixed_names_addr + i * sizeof(ptr))
362   Вызывает read_raw(fs, ptr)
363   Вызывает fs.seekg(get_file_offset(fs, ptr, h))
364   Вызывает std::getline(fs, symbol_name, '\0')
365   Вызывает ret.push_back(symbol_name)
368 Возвращает ret
```

<a id="sym-1637528"></a>

## boost::dll::detail::strip_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/path_from_handle.hpp, строка 27 · function

```
void * boost::dll::detail::strip_handle(void * handle)
```

AST · строки 27–31

```
28 Возвращает reinterpret_cast<void*>( (reinterpret_cast<std::ptrdiff_t>(handle) >> 2) << 2 )
```

<a id="sym-1637529"></a>

## boost::dll::detail::path_from_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/path_from_handle.hpp, строка 33 · function

```
boost::dll::fs::path boost::dll::detail::path_from_handle(void * handle,std::error_code & ec)
```

AST · строки 33–61

```
34 Записывает в handle значение strip_handle(handle)
38 Объявляет — const uint32_t count = _dyld_image_count();
39 Цикл — for (uint32_t i = 0; i <= count; ++i)
42   Объявляет — const char* image_name = _dyld_get_image_name(i);
45   Объявляет — void* probe_handle = dlopen(image_name, RTLD_LAZY);
46   Вызывает dlclose(probe_handle)
49   Если (handle == strip_handle(probe_handle))
50     Вызывает boost::dll::detail::reset_dlerror()
51     Возвращает image_name
55 Вызывает boost::dll::detail::reset_dlerror()
56 Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
60 Возвращает boost::dll::fs::path()
```

<a id="sym-1637530"></a>

## boost::dll::detail::path_from_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/path_from_handle.hpp, строка 81 · function

```
boost::dll::fs::path boost::dll::detail::path_from_handle(const void * handle,std::error_code & ec)
```

AST · строки 81–95

```
82 Объявляет — static const std::size_t work_around_b_24465209__offset = 128;
83 Объявляет — const struct soinfo* si = reinterpret_cast<const struct soinfo*>( static_cast<const char*>(handle) + work_around_b_24465209__offset );
86 Объявляет — boost::dll::fs::path ret = boost::dll::symbol_location_ptr(si->base, ec);
88 Если (ec)
89   Вызывает ec.clear()
90   Записывает в si значение static_cast<const struct soinfo*>(handle)
91   Возвращает boost::dll::symbol_location_ptr(si->base, ec)
94 Возвращает ret
```

<a id="sym-1637531"></a>

## boost::dll::detail::path_from_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/path_from_handle.hpp, строка 122 · function

```
boost::dll::fs::path boost::dll::detail::path_from_handle(void * handle,std::error_code & ec)
```

AST · строки 122–159

```
135 Объявляет — const struct link_map* link_map = 0;
136 Ветка препроцессора — #if BOOST_OS_BSD_FREE
139   Если (dlinfo(handle, RTLD_DI_LINKMAP, &link_map) < 0)
140     Записывает в link_map значение 0
142   Ветка препроцессора — #else
143     Записывает в link_map значение static_cast<const struct link_map*>(handle)
145 Если (!link_map)
146   Вызывает boost::dll::detail::reset_dlerror()
147   Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
151   Возвращает boost::dll::fs::path()
154 Если (!link_map->l_name || *link_map->l_name == '\0')
155   Возвращает program_location_impl(ec)
158 Возвращает boost::dll::fs::path(link_map->l_name)
```

<a id="sym-1637532"></a>

## boost::dll::detail::program_location_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/program_location_impl.hpp, строка 25 · function

```
boost::dll::fs::path boost::dll::detail::program_location_impl(std::error_code & ec)
```

AST · строки 25–42

```
26 Вызывает ec.clear()
28 Объявляет — char path[1024];
29 Объявляет — uint32_t size = sizeof(path);
30 Если (_NSGetExecutablePath(path, &size) == 0)
31   Возвращает boost::dll::fs::path(path)
33 Объявляет — std::string p;
34 Вызывает p.resize(size)
35 Если (_NSGetExecutablePath(&p[0], &size) != 0)
36   Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
41 Возвращает boost::dll::fs::path(std::move(p))
```

<a id="sym-1637533"></a>

## boost::dll::detail::program_location_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/program_location_impl.hpp, строка 49 · function

```
boost::dll::fs::path boost::dll::detail::program_location_impl(std::error_code & ec)
```

AST · строки 49–53

```
50 Вызывает ec.clear()
52 Возвращает boost::dll::fs::path(getexecname())
```

<a id="sym-1637534"></a>

## boost::dll::detail::program_location_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/program_location_impl.hpp, строка 64 · function

```
boost::dll::fs::path boost::dll::detail::program_location_impl(std::error_code & ec)
```

AST · строки 64–93

```
65 Вызывает ec.clear()
67 Объявляет — int mib[4];
68 Записывает в mib[0] значение CTL_KERN
69 Записывает в mib[1] значение KERN_PROC
70 Записывает в mib[2] значение KERN_PROC_PATHNAME
71 Записывает в mib[3] значение -1
72 Объявляет — char path[1024];
73 Объявляет — size_t size = sizeof(buf);
74 Если (sysctl(mib, 4, path, &size, nullptr, 0) == 0)
75   Возвращает boost::dll::fs::path(path)
77 Объявляет — const auto errno_snapshot = static_cast<std::errc>(errno);
78 Если (errno_snapshot != std::errc::not_enough_memory)
79   Записывает в ec значение std::make_error_code( errno_snapshot )
84 Объявляет — std::string p;
85 Вызывает p.resize(size)
86 Если (sysctl(mib, 4, p.data(), &size, nullptr, 0) != 0)
87   Записывает в ec значение std::make_error_code( static_cast<std::errc>(errno) )
92 Возвращает boost::dll::fs::path(std::move(p))
```

<a id="sym-1637535"></a>

## boost::dll::detail::program_location_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/program_location_impl.hpp, строка 101 · function

```
boost::dll::fs::path boost::dll::detail::program_location_impl(std::error_code & ec)
```

Возвращает результат boost::dll::fs::read_symlink с аргументами "/proc/curproc/exe", ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает boost::dll::fs::read_symlink("/proc/curproc/exe", ec)
```

<a id="sym-1637536"></a>

## boost::dll::detail::program_location_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/program_location_impl.hpp, строка 110 · function

```
boost::dll::fs::path boost::dll::detail::program_location_impl(std::error_code & ec)
```

Возвращает результат boost::dll::fs::read_symlink с аргументами "/proc/curproc/file", ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–112

```
111 Возвращает boost::dll::fs::read_symlink("/proc/curproc/file", ec)
```

<a id="sym-1637537"></a>

## boost::dll::detail::program_location_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/program_location_impl.hpp, строка 120 · function

```
boost::dll::fs::path boost::dll::detail::program_location_impl(std::error_code & ec)
```

AST · строки 120–134

```
121 Вызывает ec.clear()
123 Объявляет — std::string path;
124 Объявляет — std::ifstream ifs("/proc/self/exefile");
125 Вызывает std::getline(ifs, path)
127 Если (ifs.fail() || path.empty())
128   Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
133 Возвращает boost::dll::fs::path(std::move(path))
```

<a id="sym-1637538"></a>

## boost::dll::detail::program_location_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/program_location_impl.hpp, строка 140 · function

```
boost::dll::fs::path boost::dll::detail::program_location_impl(std::error_code & ec)
```

AST · строки 140–149

```
145 Объявляет — boost::dll::fs::error_code fs_errc;
146 Объявляет — auto result = boost::dll::fs::read_symlink("/proc/self/exe", fs_errc);
147 Записывает в ec значение fs_errc
148 Возвращает result
```

<a id="sym-1637539"></a>

## boost::dll::detail::shared_library_impl::shared_library_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 40 · function

```
boost::dll::detail::shared_library_impl::shared_library_impl()
```

AST · строки 40–42

```
41 Инициализирует — : handle_(nullptr)
42 Пустое тело функции.
```

<a id="sym-1637540"></a>

## boost::dll::detail::shared_library_impl::~shared_library_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 44 · function

```
boost::dll::detail::shared_library_impl::~shared_library_impl()
```

Передаёт управление unload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–46

```
45 Вызывает unload()
```

<a id="sym-1637541"></a>

## boost::dll::detail::shared_library_impl::shared_library_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 48 · function

```
boost::dll::detail::shared_library_impl::shared_library_impl(shared_library_impl && sl)
```

AST · строки 48–52

```
49 Инициализирует — : handle_(sl.handle_)
51 Записывает в sl.handle_ значение nullptr
```

<a id="sym-1637542"></a>

## boost::dll::detail::shared_library_impl::shared_library_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 54 · function

```
boost::dll::detail::shared_library_impl::shared_library_impl(native_handle_t handle)
```

AST · строки 54–56

```
55 Инициализирует — : handle_(handle)
56 Пустое тело функции.
```

<a id="sym-1637543"></a>

## boost::dll::detail::shared_library_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 58 · function

```
shared_library_impl & boost::dll::detail::shared_library_impl::operator =(shared_library_impl && sl)
```

Границы Ctags · строки 58–61

```
59 Вызывает swap(sl)
60 Возвращает *this
```

<a id="sym-1637544"></a>

## boost::dll::detail::shared_library_impl::decorate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 64 · function

```
boost::dll::fs::path boost::dll::detail::shared_library_impl::decorate(const boost::dll::fs::path & sl)
```

AST · строки 64–72

```
65 Объявляет — boost::dll::fs::path actual_path = ( std::strncmp(sl.filename().string().c_str(), "lib", 3) ? boost::dll::fs::path((sl.has_parent_path() ? sl.parent_path() / "lib" : "lib").native() + sl.filename().native()) : sl );
70 Обновляет actual_path операцией += с suffix()
71 Возвращает actual_path
```

<a id="sym-1637545"></a>

## boost::dll::detail::shared_library_impl::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 74 · function

```
void boost::dll::detail::shared_library_impl::load(boost::dll::fs::path sl,load_mode::type portable_mode,std::error_code & ec)
```

AST · строки 74–166

```
75 Операция — typedef int native_mode_t;
76 Объявляет — native_mode_t native_mode = static_cast<native_mode_t>(portable_mode);
77 Вызывает unload()
80 Если (sl.empty())
81   Вызывает boost::dll::detail::reset_dlerror()
82   Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
86   Завершает вызов без значения
90 Если (!(native_mode & load_mode::rtld_now))
91   Обновляет native_mode операцией |= с load_mode::rtld_lazy
94 Если (!(native_mode & load_mode::rtld_global))
95   Обновляет native_mode операцией |= с load_mode::rtld_local
98 Ветка препроцессора — #if BOOST_OS_LINUX || BOOST_OS_ANDROID
99   Если (!sl.has_parent_path() && !(native_mode & load_mode::search_system_folders))
100     Записывает в sl значение "." / sl
102   Ветка препроцессора — #else
103     Если (!sl.is_absolute() && !(native_mode & load_mode::search_system_folders))
104       Объявляет — boost::dll::fs::error_code current_path_ec;
105       Объявляет — boost::dll::fs::path prog_loc = boost::dll::fs::current_path(current_path_ec);
106       Если (!current_path_ec)
107         Обновляет prog_loc операцией /= с sl
108         Вызывает sl.swap(prog_loc)
113 Записывает в native_mode значение static_cast<unsigned>(native_mode) & ~static_cast<unsigned>(load_mode::search_system_folders)
116 Если (!!(native_mode & load_mode::append_decorations))
117   Записывает в native_mode значение static_cast<unsigned>(native_mode) & ~static_cast<unsigned>(load_mode::append_decorations)
119   Объявляет — boost::dll::fs::path actual_path = decorate(sl);
120   Записывает в handle_ значение dlopen(actual_path.c_str(), native_mode)
121   Если (handle_)
122     Вызывает boost::dll::detail::reset_dlerror()
123     Завершает вызов без значения
125   Объявляет — boost::dll::fs::error_code prog_loc_err;
126   Объявляет — boost::dll::fs::path loc = boost::dll::detail::program_location_impl(prog_loc_err);
127   Если (boost::dll::fs::exists(actual_path) && !boost::dll::fs::equivalent(sl, loc, prog_loc_err))
129     Записывает в ec значение std::make_error_code( std::errc::executable_format_error )
132     Завершает вызов без значения
137 Записывает в handle_ значение dlopen(sl.c_str(), native_mode)
138 Если (handle_)
139   Вызывает boost::dll::detail::reset_dlerror()
140   Завершает вызов без значения
143 Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
150 Объявляет — boost::dll::fs::error_code prog_loc_err;
151 Объявляет — boost::dll::fs::path loc = boost::dll::detail::program_location_impl(prog_loc_err);
152 Если (!prog_loc_err && boost::dll::fs::equivalent(sl, loc, prog_loc_err) && !prog_loc_err)
157   Вызывает ec.clear()
158   Вызывает boost::dll::detail::reset_dlerror()
159   Записывает в handle_ значение dlopen(nullptr, native_mode)
160   Если (!handle_)
161     Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
```

<a id="sym-1637546"></a>

## boost::dll::detail::shared_library_impl::is_loaded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 168 · function

```
bool boost::dll::detail::shared_library_impl::is_loaded() const
```

AST · строки 168–170

```
169 Возвращает (handle_ != 0)
```

<a id="sym-1637547"></a>

## boost::dll::detail::shared_library_impl::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 172 · function

```
void boost::dll::detail::shared_library_impl::unload()
```

AST · строки 172–179

```
173 Если (!is_loaded())
174   Завершает вызов без значения
177 Вызывает dlclose(handle_)
178 Записывает в handle_ значение 0
```

<a id="sym-1637548"></a>

## boost::dll::detail::shared_library_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 181 · function

```
void boost::dll::detail::shared_library_impl::swap(shared_library_impl & rhs)
```

Передаёт управление boost::core::invoke_swap с аргументами handle_, rhs.handle_. Сам вызов записан как отдельная инструкция.

AST · строки 181–183

```
182 Вызывает boost::core::invoke_swap(handle_, rhs.handle_)
```

<a id="sym-1637549"></a>

## boost::dll::detail::shared_library_impl::full_module_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 185 · function

```
boost::dll::fs::path boost::dll::detail::shared_library_impl::full_module_path(std::error_code & ec) const
```

Возвращает результат boost::dll::detail::path_from_handle с аргументами handle_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает boost::dll::detail::path_from_handle(handle_, ec)
```

<a id="sym-1637550"></a>

## boost::dll::detail::shared_library_impl::suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 189 · function

```
boost::dll::fs::path boost::dll::detail::shared_library_impl::suffix()
```

AST · строки 189–196

```
191 Ветка препроцессора — #if BOOST_OS_MACOS || BOOST_OS_IOS
192   Возвращает ".dylib"
193   Ветка препроцессора — #else
194     Возвращает ".so"
```

<a id="sym-1637551"></a>

## boost::dll::detail::shared_library_impl::symbol_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 198 · function

```
void * boost::dll::detail::shared_library_impl::symbol_addr(const char * sb,std::error_code & ec) const
```

AST · строки 198–213

```
200 Объявляет — void* const symbol = dlsym(handle_, sb);
201 Если (symbol == nullptr)
202   Записывает в ec значение std::make_error_code( std::errc::invalid_seek )
212 Возвращает symbol
```

<a id="sym-1637552"></a>

## boost::dll::detail::shared_library_impl::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/posix/shared_library_impl.hpp, строка 215 · function

```
native_handle_t boost::dll::detail::shared_library_impl::native() const
```

AST · строки 215–217

```
216 Возвращает handle_
```

<a id="sym-1637553"></a>

## boost::dll::detail::reset_dlerror

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/system_error.hpp, строка 25 · function

```
void boost::dll::detail::reset_dlerror()
```

AST · строки 25–30

```
26 Ветка препроцессора — #if !BOOST_OS_WINDOWS
27   Объявляет — const char* const error_txt = dlerror();
28   Операция — (void)error_txt
```

<a id="sym-1637554"></a>

## boost::dll::detail::report_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/system_error.hpp, строка 32 · function

```
void boost::dll::detail::report_error(const std::error_code & ec,const char * message)
```

AST · строки 32–50

```
33 Ветка препроцессора — #if !BOOST_OS_WINDOWS
34   Объявляет — const char* const error_txt = dlerror();
35   Если (error_txt)
36     Вызывает boost::throw_exception( boost::dll::fs::system_error( ec, message + std::string(" (dlerror system message: ") + error_txt + std::string(")") ) )
45 Вызывает boost::throw_exception( boost::dll::fs::system_error( ec, message ) )
```

<a id="sym-1637555"></a>

## boost::dll::detail::load_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/type_info.hpp, строка 26 · function

```
const std::type_info & boost::dll::detail::load_type_info(Lib & lib,Storage & storage)
```

Границы Ctags · строки 26–48

```
28 Операция — struct RTTICompleteObjectLocator { boost::winapi::DWORD_ signature; //always zero ? boost::winapi::DWORD_ offset; //offset of this vtable in the complete class boost::winapi::DWORD_ cdOffset; //constructor displacement offset boost::winapi::DWORD_ pTypeDescriptorOffset; //TypeDescriptor of the complete class boost::winapi::DWORD_ pClassDescriptorOffset; //describes inheritance hierarchy (ignored) }
37 Объявляет — RTTICompleteObjectLocator** vtable_p = &lib.template get<RTTICompleteObjectLocator*>(storage.template get_vtable<Class>());
39 Операция — vtable_p--
40 Объявляет — auto vtable = *vtable_p;
42 Объявляет — auto nat = reinterpret_cast<const char*>(lib.native());
44 Обновляет nat операцией += с vtable->pTypeDescriptorOffset
46 Возвращает *reinterpret_cast<const std::type_info*>(nat)
```

<a id="sym-1637556"></a>

## boost::dll::detail::last_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/path_from_handle.hpp, строка 22 · function

```
std::error_code boost::dll::detail::last_error_code()
```

AST · строки 22–28

```
23 Объявляет — boost::winapi::DWORD_ err = boost::winapi::GetLastError();
24 Возвращает std::error_code( static_cast<int>(err), std::system_category() )
```

<a id="sym-1637557"></a>

## boost::dll::detail::path_from_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/path_from_handle.hpp, строка 30 · function

```
boost::dll::fs::path boost::dll::detail::path_from_handle(boost::winapi::HMODULE_ handle,std::error_code & ec)
```

AST · строки 30–67

```
31 Объявляет — constexpr boost::winapi::DWORD_ ERROR_INSUFFICIENT_BUFFER_ = 0x7A;
32 Объявляет — constexpr boost::winapi::DWORD_ DEFAULT_PATH_SIZE_ = 260;
34 Вызывает ec.clear()
38 Объявляет — boost::winapi::WCHAR_ path_hldr[DEFAULT_PATH_SIZE_];
39 Объявляет — const boost::winapi::DWORD_ size = boost::winapi::GetModuleFileNameW(handle, path_hldr, DEFAULT_PATH_SIZE_);
46 Если (size != 0 && size < DEFAULT_PATH_SIZE_)
48   Возвращает boost::dll::fs::path(path_hldr)
51 Записывает в ec значение boost::dll::detail::last_error_code()
52 Цикл — for (boost::winapi::DWORD_ new_size = 1024; new_size < 1024 * 1024 && static_cast<boost::winapi::DWORD_>(ec.value()) == ERROR_INSUFFICIENT_BUFFER_; new_size *= 2)
53   Объявляет — std::wstring p(new_size, L'\0');
54   Объявляет — const std::size_t size = boost::winapi::GetModuleFileNameW(handle, &p[0], static_cast<boost::winapi::DWORD_>(p.size()));
55   Если (size != 0 && size < p.size())
57     Вызывает ec.clear()
58     Вызывает p.resize(size)
59     Возвращает boost::dll::fs::path(std::move(p))
62   Записывает в ec значение boost::dll::detail::last_error_code()
66 Возвращает boost::dll::fs::path()
```

<a id="sym-1637558"></a>

## boost::dll::detail::shared_library_impl::shared_library_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 33 · function

```
boost::dll::detail::shared_library_impl::shared_library_impl()
```

AST · строки 33–35

```
34 Инициализирует — : shared_library_impl(nullptr)
35 Пустое тело функции.
```

<a id="sym-1637559"></a>

## boost::dll::detail::shared_library_impl::~shared_library_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 37 · function

```
boost::dll::detail::shared_library_impl::~shared_library_impl()
```

Передаёт управление unload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–39

```
38 Вызывает unload()
```

<a id="sym-1637560"></a>

## boost::dll::detail::shared_library_impl::shared_library_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 41 · function

```
boost::dll::detail::shared_library_impl::shared_library_impl(shared_library_impl && sl)
```

AST · строки 41–45

```
42 Инициализирует — : handle_(sl.handle_)
44 Записывает в sl.handle_ значение nullptr
```

<a id="sym-1637561"></a>

## boost::dll::detail::shared_library_impl::shared_library_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 47 · function

```
boost::dll::detail::shared_library_impl::shared_library_impl(native_handle_t handle)
```

AST · строки 47–49

```
48 Инициализирует — : handle_(handle)
49 Пустое тело функции.
```

<a id="sym-1637562"></a>

## boost::dll::detail::shared_library_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 51 · function

```
shared_library_impl & boost::dll::detail::shared_library_impl::operator =(shared_library_impl && sl)
```

Границы Ctags · строки 51–54

```
52 Вызывает swap(sl)
53 Возвращает *this
```

<a id="sym-1637563"></a>

## boost::dll::detail::shared_library_impl::decorate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 56 · function

```
boost::dll::fs::path boost::dll::detail::shared_library_impl::decorate(const boost::dll::fs::path & sl)
```

AST · строки 56–60

```
57 Объявляет — boost::dll::fs::path actual_path = sl;
58 Обновляет actual_path операцией += с suffix()
59 Возвращает actual_path
```

<a id="sym-1637564"></a>

## boost::dll::detail::shared_library_impl::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 62 · function

```
void boost::dll::detail::shared_library_impl::load(boost::dll::fs::path sl,load_mode::type portable_mode,std::error_code & ec)
```

AST · строки 62–115

```
63 Операция — typedef boost::winapi::DWORD_ native_mode_t;
64 Объявляет — native_mode_t native_mode = static_cast<native_mode_t>(portable_mode);
65 Вызывает unload()
67 Если (!sl.is_absolute() && !(native_mode & load_mode::search_system_folders))
68   Объявляет — boost::dll::fs::error_code current_path_ec;
69   Объявляет — boost::dll::fs::path prog_loc = boost::dll::fs::current_path(current_path_ec);
71   Если (!current_path_ec)
72     Обновляет prog_loc операцией /= с sl
73     Вызывает sl.swap(prog_loc)
76 Записывает в native_mode значение static_cast<unsigned>(native_mode) & ~static_cast<unsigned>(load_mode::search_system_folders)
79 Если (!!(native_mode & load_mode::append_decorations))
80   Записывает в native_mode значение static_cast<unsigned>(native_mode) & ~static_cast<unsigned>(load_mode::append_decorations)
82   Если (load_impl(decorate(sl), native_mode, ec))
83     Завершает вызов без значения
87   Объявляет — const boost::dll::fs::path mingw_load_path = ( sl.has_parent_path() ? sl.parent_path() / L"lib" : L"lib" ).native() + sl.filename().native() + suffix().native();
92   Если (load_impl(mingw_load_path, native_mode, ec))
93     Завершает вызов без значения
104 Если (sl.has_extension())
105   Записывает в handle_ значение boost::winapi::LoadLibraryExW(sl.c_str(), 0, native_mode)
106 Иначе
107   Записывает в handle_ значение boost::winapi::LoadLibraryExW((sl.native() + L".").c_str(), 0, native_mode)
112 Если (!handle_)
113   Записывает в ec значение boost::dll::detail::last_error_code()
```

<a id="sym-1637565"></a>

## boost::dll::detail::shared_library_impl::is_loaded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 117 · function

```
bool boost::dll::detail::shared_library_impl::is_loaded() const
```

AST · строки 117–119

```
118 Возвращает (handle_ != 0)
```

<a id="sym-1637566"></a>

## boost::dll::detail::shared_library_impl::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 121 · function

```
void boost::dll::detail::shared_library_impl::unload()
```

AST · строки 121–126

```
122 Если (handle_)
123   Вызывает boost::winapi::FreeLibrary(handle_)
124   Записывает в handle_ значение 0
```

<a id="sym-1637567"></a>

## boost::dll::detail::shared_library_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 128 · function

```
void boost::dll::detail::shared_library_impl::swap(shared_library_impl & rhs)
```

Передаёт управление boost::core::invoke_swap с аргументами handle_, rhs.handle_. Сам вызов записан как отдельная инструкция.

AST · строки 128–130

```
129 Вызывает boost::core::invoke_swap(handle_, rhs.handle_)
```

<a id="sym-1637568"></a>

## boost::dll::detail::shared_library_impl::full_module_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 132 · function

```
boost::dll::fs::path boost::dll::detail::shared_library_impl::full_module_path(std::error_code & ec) const
```

Возвращает результат boost::dll::detail::path_from_handle с аргументами handle_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает boost::dll::detail::path_from_handle(handle_, ec)
```

<a id="sym-1637569"></a>

## boost::dll::detail::shared_library_impl::suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 136 · function

```
boost::dll::fs::path boost::dll::detail::shared_library_impl::suffix()
```

AST · строки 136–138

```
137 Возвращает L".dll"
```

<a id="sym-1637570"></a>

## boost::dll::detail::shared_library_impl::symbol_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 140 · function

```
void * boost::dll::detail::shared_library_impl::symbol_addr(const char * sb,std::error_code & ec) const
```

AST · строки 140–163

```
141 Если (is_resource())
145   Записывает в ec значение std::make_error_code( std::errc::operation_not_supported )
149   Возвращает nullptr
155 Объявляет — void* const symbol = boost::dll::detail::aggressive_ptr_cast<void*>( boost::winapi::get_proc_address(handle_, sb) );
158 Если (symbol == nullptr)
159   Записывает в ec значение boost::dll::detail::last_error_code()
162 Возвращает symbol
```

<a id="sym-1637571"></a>

## boost::dll::detail::shared_library_impl::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 165 · function

```
native_handle_t boost::dll::detail::shared_library_impl::native() const
```

AST · строки 165–167

```
166 Возвращает handle_
```

<a id="sym-1637572"></a>

## boost::dll::detail::shared_library_impl::load_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 171 · function

```
bool boost::dll::detail::shared_library_impl::load_impl(const boost::dll::fs::path & load_path,boost::winapi::DWORD_ mode,std::error_code & ec)
```

AST · строки 171–185

```
172 Записывает в handle_ значение boost::winapi::LoadLibraryExW(load_path.c_str(), 0, mode)
173 Если (handle_)
174   Возвращает true
177 Записывает в ec значение boost::dll::detail::last_error_code()
178 Если (boost::dll::fs::exists(load_path))
180   Возвращает true
183 Вызывает ec.clear()
184 Возвращает false
```

<a id="sym-1637573"></a>

## boost::dll::detail::shared_library_impl::is_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/detail/windows/shared_library_impl.hpp, строка 187 · function

```
bool boost::dll::detail::shared_library_impl::is_resource() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 187–191

```
188 Возвращает false
```

<a id="sym-1637574"></a>

## boost::dll::detail::library_function::library_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 37 · function

```
boost::dll::detail::library_function::library_function(const boost::dll::detail::shared_ptr<shared_library> & lib,T * func_ptr)
```

AST · строки 37–39

```
38 Инициализирует — : f_(lib, func_ptr)
39 Пустое тело функции.
```

<a id="sym-1637575"></a>

## boost::dll::detail::library_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 50 · function

```
decltype((* f_)(static_cast<Args &&> (args)...)) boost::dll::detail::library_function::operator ()(Args &&...args) const
```

AST · строки 50–54

```
53 Возвращает (*f_)(static_cast<Args&&>(args)...)
```

<a id="sym-1637576"></a>

## boost::dll::import_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 108 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_symbol(const boost::dll::fs::path & lib,const char * name,load_mode::type mode=load_mode::default_mode)
```

AST · строки 108–116

```
111 Операция — using type = boost::dll::detail::import_type<T>;
113 Объявляет — auto p = boost::dll::detail::make_shared<boost::dll::shared_library>(lib, mode);
114 Объявляет — auto* addr = std::addressof(p->get<T>(name));
115 Возвращает type(std::move(p), addr)
```

<a id="sym-1637577"></a>

## boost::dll::import_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 120 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_symbol(const boost::dll::fs::path & lib,const std::string & name,load_mode::type mode=load_mode::default_mode)
```

AST · строки 120–124

```
123 Возвращает dll::import_symbol<T>(lib, name.c_str(), mode)
```

<a id="sym-1637578"></a>

## boost::dll::import_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 128 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_symbol(const shared_library & lib,const char * name)
```

AST · строки 128–133

```
129 Операция — using type = boost::dll::detail::import_type<T>;
131 Объявляет — auto p = boost::dll::detail::make_shared<boost::dll::shared_library>(lib);
132 Возвращает type(p, std::addressof(p->get<T>(name)))
```

<a id="sym-1637579"></a>

## boost::dll::import_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 137 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_symbol(const shared_library & lib,const std::string & name)
```

AST · строки 137–139

```
138 Возвращает dll::import_symbol<T>(lib, name.c_str())
```

<a id="sym-1637580"></a>

## boost::dll::import_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 143 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_symbol(shared_library && lib,const char * name)
```

AST · строки 143–151

```
144 Операция — using type = boost::dll::detail::import_type<T>;
146 Объявляет — auto p = boost::dll::detail::make_shared<boost::dll::shared_library>( std::move(lib) );
149 Объявляет — auto* addr = std::addressof(p->get<T>(name));
150 Возвращает type(std::move(p), addr)
```

<a id="sym-1637581"></a>

## boost::dll::import_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 155 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_symbol(shared_library && lib,const std::string & name)
```

AST · строки 155–157

```
156 Возвращает dll::import_symbol<T>(std::move(lib), name.c_str())
```

<a id="sym-1637582"></a>

## boost::dll::import_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 202 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_alias(const boost::dll::fs::path & lib,const char * name,load_mode::type mode=load_mode::default_mode)
```

AST · строки 202–210

```
205 Операция — using type = boost::dll::detail::import_type<T>;
207 Объявляет — auto p = boost::dll::detail::make_shared<boost::dll::shared_library>(lib, mode);
208 Объявляет — auto* addr = p->get<T*>(name);
209 Возвращает type(std::move(p), addr)
```

<a id="sym-1637583"></a>

## boost::dll::import_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 214 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_alias(const boost::dll::fs::path & lib,const std::string & name,load_mode::type mode=load_mode::default_mode)
```

AST · строки 214–218

```
217 Возвращает dll::import_alias<T>(lib, name.c_str(), mode)
```

<a id="sym-1637584"></a>

## boost::dll::import_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 222 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_alias(const shared_library & lib,const char * name)
```

AST · строки 222–228

```
223 Операция — using type = boost::dll::detail::import_type<T>;
225 Объявляет — auto p = boost::dll::detail::make_shared<boost::dll::shared_library>(lib);
226 Объявляет — auto* addr = p->get<T*>(name);
227 Возвращает type(std::move(p), addr)
```

<a id="sym-1637585"></a>

## boost::dll::import_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 232 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_alias(const shared_library & lib,const std::string & name)
```

AST · строки 232–234

```
233 Возвращает dll::import_alias<T>(lib, name.c_str())
```

<a id="sym-1637586"></a>

## boost::dll::import_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 238 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_alias(shared_library && lib,const char * name)
```

AST · строки 238–246

```
239 Операция — using type = boost::dll::detail::import_type<T>;
241 Объявляет — auto p = boost::dll::detail::make_shared<boost::dll::shared_library>( std::move(lib) );
244 Объявляет — auto* addr = p->get<T*>(name);
245 Возвращает type(std::move(p), addr)
```

<a id="sym-1637587"></a>

## boost::dll::import_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import.hpp, строка 250 · function

```
BOOST_DLL_IMPORT_RESULT_TYPE boost::dll::import_alias(shared_library && lib,const std::string & name)
```

AST · строки 250–252

```
251 Возвращает dll::import_alias<T>(std::move(lib), name.c_str())
```

<a id="sym-1637588"></a>

## boost::dll::experimental::detail::deleter::deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 41 · function

```
boost::dll::experimental::detail::deleter::deleter(const destructor<T> & dtor,bool use_deleting=false)
```

AST · строки 41–42

```
41 Инициализирует — : dtor(dtor), use_deleting(use_deleting)
42 Пустое тело функции.
```

<a id="sym-1637589"></a>

## boost::dll::experimental::detail::deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 44 · function

```
void boost::dll::experimental::detail::deleter::operator ()(T * t)
```

AST · строки 44–55

```
46 Если (use_deleting)
47   Вызывает dtor.call_deleting(t)
48 Иначе
50   Вызывает dtor.call_standard(t)
52   Объявляет — auto p = reinterpret_cast<char*>(t);
53   Операция — delete [] p
```

<a id="sym-1637590"></a>

## boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 68 · prototype

```
boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy(mem_fn_call_proxy &&)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637591"></a>

## boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 69 · prototype

```
boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy(const mem_fn_call_proxy &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1637592"></a>

## boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 70 · function

```
boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy(Class * t,mem_fn_t & mem_fn)
```

AST · строки 70–71

```
71 Инициализирует — : t(t), mem_fn(mem_fn)
71 Пустое тело функции.
```

<a id="sym-1637593"></a>

## boost::dll::experimental::detail::mem_fn_call_proxy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 74 · function

```
decltype(mem_fn (t,std::forward<Args> (args)...)) boost::dll::experimental::detail::mem_fn_call_proxy::operator ()(Args &&...args) const
```

AST · строки 74–77

```
76 Возвращает mem_fn(t, std::forward<Args>(args)...)
```

<a id="sym-1637594"></a>

## boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 88 · prototype

```
boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy(mem_fn_call_proxy &&)
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637595"></a>

## boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 89 · prototype

```
boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy(const mem_fn_call_proxy &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1637596"></a>

## boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 90 · function

```
boost::dll::experimental::detail::mem_fn_call_proxy::mem_fn_call_proxy(T * t,const std::string & name,smart_library & _lib)
```

AST · строки 90–91

```
91 Инициализирует — : t(t), name(name), _lib(_lib)
91 Пустое тело функции.
```

<a id="sym-1637597"></a>

## boost::dll::experimental::detail::mem_fn_call_proxy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 93 · function

```
Return boost::dll::experimental::detail::mem_fn_call_proxy::operator ()(Args...args) const
```

AST с фрагментами · строки 93–97

```
95 Объявляет — auto f = _lib.get_mem_fn<T, Return(Args...)>(name);
96 Возвращает (t->*f)(static_cast<Args>(args)...)
```

<a id="sym-1637598"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 106 · prototype

```
imported_class<T> boost::dll::experimental::import_class(const smart_library & lib,Args...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637599"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 108 · prototype

```
imported_class<T> boost::dll::experimental::import_class(const smart_library & lib,const std::string & alias_name,Args...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637600"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 110 · prototype

```
imported_class<T> boost::dll::experimental::import_class(const smart_library & lib,std::size_t size,Args...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637601"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 112 · prototype

```
imported_class<T> boost::dll::experimental::import_class(const smart_library & lib,std::size_t size,const std::string & alias_name,Args...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637602"></a>

## boost::dll::experimental::imported_class::make_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 132 · prototype

```
std::unique_ptr<T,detail::deleter<T>> boost::dll::experimental::imported_class::make_data(const smart_library & lib,Args...args)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637632)

<a id="sym-1637603"></a>

## boost::dll::experimental::imported_class::make_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 134 · prototype

```
std::unique_ptr<T,detail::deleter<T>> boost::dll::experimental::imported_class::make_data(const smart_library & lib,std::size_t size,Args...args)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637633)

<a id="sym-1637604"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 137 · prototype

```
boost::dll::experimental::imported_class::imported_class(detail::sequence<Args...> *,const smart_library & lib,Args...args)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637634)

<a id="sym-1637605"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 140 · prototype

```
boost::dll::experimental::imported_class::imported_class(detail::sequence<Args...> *,const smart_library & lib,std::size_t size,Args...args)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637635)

<a id="sym-1637606"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 143 · prototype

```
boost::dll::experimental::imported_class::imported_class(detail::sequence<Args...> *,smart_library && lib,Args...args)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637636)

<a id="sym-1637607"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 146 · prototype

```
boost::dll::experimental::imported_class::imported_class(detail::sequence<Args...> *,smart_library && lib,std::size_t size,Args...args)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637637)

<a id="sym-1637608"></a>

## boost::dll::experimental::imported_class::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 150 · function

```
imported_class<T> boost::dll::experimental::imported_class::make(smart_library && lib,Args...args)
```

AST · строки 150–154

```
152 Операция — typedef detail::sequence<Args...> *seq;
153 Возвращает imported_class(seq(), std::move(lib), static_cast<Args>(args)...)
```

<a id="sym-1637609"></a>

## boost::dll::experimental::imported_class::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 157 · function

```
imported_class<T> boost::dll::experimental::imported_class::make(smart_library && lib,std::size_t size,Args...args)
```

AST · строки 157–161

```
159 Операция — typedef detail::sequence<Args...> *seq;
160 Возвращает imported_class(seq(), std::move(lib), size, static_cast<Args>(args)...)
```

<a id="sym-1637610"></a>

## boost::dll::experimental::imported_class::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 163 · function

```
imported_class<T> boost::dll::experimental::imported_class::make(const smart_library & lib,Args...args)
```

AST · строки 163–167

```
165 Операция — typedef detail::sequence<Args...> *seq;
166 Возвращает imported_class(seq(), lib, static_cast<Args>(args)...)
```

<a id="sym-1637611"></a>

## boost::dll::experimental::imported_class::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 170 · function

```
imported_class<T> boost::dll::experimental::imported_class::make(const smart_library & lib,std::size_t size,Args...args)
```

AST · строки 170–174

```
172 Операция — typedef detail::sequence<Args...> *seq;
173 Возвращает imported_class(seq(), lib, size, static_cast<Args>(args)...)
```

<a id="sym-1637612"></a>

## boost::dll::experimental::imported_class::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 178 · function

```
T * boost::dll::experimental::imported_class::get()
```

Возвращает результат data_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает data_.get()
```

<a id="sym-1637613"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 179 · prototype

```
boost::dll::experimental::imported_class::imported_class()
```

Явное объявление · строки 179–179

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1637614"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 181 · prototype

```
boost::dll::experimental::imported_class::imported_class(imported_class &)
```

Явное объявление · строки 181–181

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1637615"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 182 · prototype

```
boost::dll::experimental::imported_class::imported_class(imported_class &&)
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637616"></a>

## boost::dll::experimental::imported_class::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 183 · prototype

```
imported_class & boost::dll::experimental::imported_class::operator =(imported_class &)
```

Явное объявление · строки 183–183

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1637617"></a>

## boost::dll::experimental::imported_class::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 184 · prototype

```
imported_class & boost::dll::experimental::imported_class::operator =(imported_class &&)
```

Явное объявление · строки 184–184

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1637618"></a>

## boost::dll::experimental::imported_class::is_move_constructible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 187 · function

```
bool boost::dll::experimental::imported_class::is_move_constructible()
```

AST · строки 187–187

```
187 Возвращает !lib_.symbol_storage().template get_constructor<T(T&&)> ().empty()
```

<a id="sym-1637619"></a>

## boost::dll::experimental::imported_class::is_move_assignable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 189 · function

```
bool boost::dll::experimental::imported_class::is_move_assignable()
```

AST · строки 189–189

```
189 Возвращает !lib_.symbol_storage().template get_mem_fn<T, T&(T&&)> ("operator=").empty()
```

<a id="sym-1637620"></a>

## boost::dll::experimental::imported_class::is_copy_constructible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 191 · function

```
bool boost::dll::experimental::imported_class::is_copy_constructible()
```

AST · строки 191–191

```
191 Возвращает !lib_.symbol_storage().template get_constructor<T(const T&)>().empty()
```

<a id="sym-1637621"></a>

## boost::dll::experimental::imported_class::is_copy_assignable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 193 · function

```
bool boost::dll::experimental::imported_class::is_copy_assignable()
```

AST · строки 193–193

```
193 Возвращает !lib_.symbol_storage().template get_mem_fn<T, T&(const T&)>("operator=").empty()
```

<a id="sym-1637622"></a>

## boost::dll::experimental::imported_class::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 195 · prototype

```
imported_class<T> boost::dll::experimental::imported_class::copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1637623"></a>

## boost::dll::experimental::imported_class::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 196 · prototype

```
imported_class<T> boost::dll::experimental::imported_class::move()
```

Реализация для этой записи пока не установлена.

<a id="sym-1637624"></a>

## boost::dll::experimental::imported_class::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 199 · prototype

```
void boost::dll::experimental::imported_class::copy_assign(const imported_class<T> & lhs) const
```

Комментарий исходника

```
Invoke the copy assignment. \attention Undefined behaviour if the imported object is not copy assignable.
```

<a id="sym-1637625"></a>

## boost::dll::experimental::imported_class::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 201 · prototype

```
void boost::dll::experimental::imported_class::move_assign(imported_class<T> & lhs)
```

Комментарий исходника

```
Invoke the move assignment. \attention Undefined behaviour if the imported object is not move assignable.
```

<a id="sym-1637626"></a>

## boost::dll::experimental::imported_class::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 204 · function

```
boost::dll::experimental::imported_class::operator bool() const
```

Границы Ctags · строки 204–204

```
204 Возвращает data_
```

<a id="sym-1637627"></a>

## boost::dll::experimental::imported_class::get_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 207 · function

```
const std::type_info & boost::dll::experimental::imported_class::get_type_info()
```

Границы Ctags · строки 207–207

```
207 Возвращает ti_
```

<a id="sym-1637628"></a>

## boost::dll::experimental::imported_class::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 219 · function

```
const detail::mem_fn_call_proxy<T,Signature> boost::dll::experimental::imported_class::call(const std::string & name)
```

AST · строки 219–222

```
221 Возвращает detail::mem_fn_call_proxy<T, Signature>(data_.get(), name, lib_)
```

<a id="sym-1637629"></a>

## boost::dll::experimental::imported_class::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 232 · function

```
const detail::mem_fn_call_proxy<Tin,Signature> boost::dll::experimental::imported_class::call(const std::string & name)
```

AST · строки 232–235

```
234 Возвращает detail::mem_fn_call_proxy<Tin, Signature>(data_.get(), name, lib_)
```

<a id="sym-1637630"></a>

## boost::dll::experimental::imported_class::operator ->*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 239 · function

```
const detail::mem_fn_call_proxy<Tin,boost::dll::experimental::detail::mangled_library_mem_fn<Tin,T2>> boost::dll::experimental::imported_class::operator ->*(detail::mangled_library_mem_fn<Tin,T2> & mn)
```

AST · строки 239–242

```
241 Возвращает detail::mem_fn_call_proxy<Tin, boost::dll::experimental::detail::mangled_library_mem_fn<Tin, T2>>(data_.get(), mn)
```

<a id="sym-1637631"></a>

## boost::dll::experimental::imported_class::import

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 247 · function

```
boost::dll::experimental::detail::mangled_import_type<boost::dll::experimental::detail::sequence<T,Args...>>::type boost::dll::experimental::imported_class::import(const std::string & name)
```

AST · строки 247–250

```
249 Возвращает boost::dll::experimental::import_mangled<T, Args...>(lib_, name)
```

<a id="sym-1637632"></a>

## boost::dll::experimental::imported_class::make_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 258 · function

```
std::unique_ptr<T,detail::deleter<T>> boost::dll::experimental::imported_class::make_data(const smart_library & lib,Args...args)
```

AST · строки 258–280

```
260 Объявляет — constructor<T(Args...)> ctor = lib.get_constructor<T(Args...)>();
261 Объявляет — destructor<T> dtor = lib.get_destructor <T>();
263 Если (!ctor.has_allocating() || !dtor.has_deleting())
265   Объявляет — std::error_code ec = std::make_error_code( std::errc::bad_file_descriptor );
270   Вызывает boost::throw_exception( boost::dll::fs::system_error( ec, "boost::dll::detail::make_data() failed: no allocating ctor or dtor was found" ) )
277 Возвращает std::unique_ptr<T, detail::deleter<T>> ( ctor.call_allocating(static_cast<Args>(args)...), detail::deleter<T>(dtor, false /* not deleting dtor*/))
```

<a id="sym-1637633"></a>

## boost::dll::experimental::imported_class::make_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 285 · function

```
std::unique_ptr<T,detail::deleter<T>> boost::dll::experimental::imported_class::make_data(const smart_library & lib,std::size_t size,Args...args)
```

AST · строки 285–312

```
287 Объявляет — constructor<T(Args...)> ctor = lib.get_constructor<T(Args...)>();
288 Объявляет — destructor<T> dtor = lib.get_destructor <T>();
290 Если (!ctor.has_standard() || !dtor.has_standard())
292   Объявляет — std::error_code ec = std::make_error_code( std::errc::bad_file_descriptor );
297   Вызывает boost::throw_exception( boost::dll::fs::system_error( ec, "boost::dll::detail::make_data() failed: no regular ctor or dtor was found" ) )
304 Объявляет — T *data = reinterpret_cast<T*>(new char[size]);
306 Вызывает ctor.call_standard(data, static_cast<Args>(args)...)
308 Возвращает std::unique_ptr<T, detail::deleter<T>> ( reinterpret_cast<T*>(data), detail::deleter<T>(dtor, false /* not deleting dtor*/))
```

<a id="sym-1637634"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 317 · function

```
boost::dll::experimental::imported_class::imported_class(detail::sequence<Args...> *,const smart_library & lib,Args...args)
```

AST · строки 317–325

```
318 Инициализирует — : lib_(lib), data_(make_data<Args...>(lib_, static_cast<Args>(args)...)), is_allocating_(false), size_(0), ti_(lib.get_type_info<T>())
323 Пустое тело функции.
```

<a id="sym-1637635"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 329 · function

```
boost::dll::experimental::imported_class::imported_class(detail::sequence<Args...> *,const smart_library & lib,std::size_t size,Args...args)
```

AST · строки 329–337

```
330 Инициализирует — : lib_(lib), data_(make_data<Args...>(lib_, size, static_cast<Args>(args)...)), is_allocating_(true), size_(size), ti_(lib.get_type_info<T>())
335 Пустое тело функции.
```

<a id="sym-1637636"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 341 · function

```
boost::dll::experimental::imported_class::imported_class(detail::sequence<Args...> *,smart_library && lib,Args...args)
```

AST · строки 341–349

```
342 Инициализирует — : lib_(std::move(lib)), data_(make_data<Args...>(lib_, static_cast<Args>(args)...)), is_allocating_(false), size_(0), ti_(lib.get_type_info<T>())
347 Пустое тело функции.
```

<a id="sym-1637637"></a>

## boost::dll::experimental::imported_class::imported_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 353 · function

```
boost::dll::experimental::imported_class::imported_class(detail::sequence<Args...> *,smart_library && lib,std::size_t size,Args...args)
```

AST · строки 353–361

```
354 Инициализирует — : lib_(std::move(lib)), data_(make_data<Args...>(lib_, size, static_cast<Args>(args)...)), is_allocating_(true), size_(size), ti_(lib.get_type_info<T>())
359 Пустое тело функции.
```

<a id="sym-1637638"></a>

## boost::dll::experimental::boost::dll::experimental::imported_class::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 364 · function

```
imported_class<T> boost::dll::experimental::boost::dll::experimental::imported_class::copy() const
```

Границы Ctags · строки 364–370

```
366 Если (this->is_allocating_)
367   Возвращает imported_class<T>::template make<const T&>(lib_, *data_)
368 Иначе
369   Возвращает imported_class<T>::template make<const T&>(lib_, size_, *data_)
```

<a id="sym-1637639"></a>

## boost::dll::experimental::boost::dll::experimental::imported_class::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 373 · function

```
imported_class<T> boost::dll::experimental::boost::dll::experimental::imported_class::move()
```

Границы Ctags · строки 373–379

```
375 Если (this->is_allocating_)
376   Возвращает imported_class<T>::template make<T&&>(lib_, *data_)
377 Иначе
378   Возвращает imported_class<T>::template make<T&&>(lib_, size_, *data_)
```

<a id="sym-1637640"></a>

## boost::dll::experimental::boost::dll::experimental::imported_class::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 382 · function

```
void boost::dll::experimental::boost::dll::experimental::imported_class::copy_assign(const imported_class<T> & lhs) const
```

Границы Ctags · строки 382–385

```
384 Вызывает this->call<T&(const T&)>("operator=")(*lhs.data_)
```

<a id="sym-1637641"></a>

## boost::dll::experimental::boost::dll::experimental::imported_class::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 388 · function

```
void boost::dll::experimental::boost::dll::experimental::imported_class::move_assign(imported_class<T> & lhs)
```

Границы Ctags · строки 388–391

```
390 Вызывает this->call<T&(T&&)>("operator=")(static_cast<T&&>(*lhs.data_))
```

<a id="sym-1637642"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 425 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library lib,std::size_t size,Args...args)
```

AST · строки 425–428

```
427 Возвращает imported_class<T>::template make<Args...>(std::move(lib), size, static_cast<Args>(args)...)
```

<a id="sym-1637643"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 432 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library lib,Args...args)
```

AST · строки 432–435

```
434 Возвращает imported_class<T>::template make<Args...>(std::move(lib), static_cast<Args>(args)...)
```

<a id="sym-1637644"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 439 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library lib,const std::string & alias_name,Args...args)
```

AST · строки 439–443

```
441 Вызывает lib.add_type_alias<T>(alias_name)
442 Возвращает imported_class<T>::template make<Args...>(std::move(lib), static_cast<Args>(args)...)
```

<a id="sym-1637645"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 447 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library lib,std::size_t size,const std::string & alias_name,Args...args)
```

AST · строки 447–451

```
449 Вызывает lib.add_type_alias<T>(alias_name)
450 Возвращает imported_class<T>::template make<Args...>(std::move(lib), size, static_cast<Args>(args)...)
```

<a id="sym-1637646"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 455 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library lib,const std::string & alias_name,std::size_t size,Args...args)
```

AST · строки 455–459

```
457 Вызывает lib.add_type_alias<T>(alias_name)
458 Возвращает imported_class<T>::template make<Args...>(std::move(lib), size, static_cast<Args>(args)...)
```

<a id="sym-1637647"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 467 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library & lib,Args...args)
```

AST · строки 467–470

```
469 Возвращает imported_class<T>::template make<Args...>(lib, static_cast<Args>(args)...)
```

<a id="sym-1637648"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 476 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library & lib,const std::string & alias_name,Args...args)
```

AST · строки 476–480

```
478 Вызывает lib.add_type_alias<T>(alias_name)
479 Возвращает imported_class<T>::template make<Args...>(lib, static_cast<Args>(args)...)
```

<a id="sym-1637649"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 486 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library & lib,std::size_t size,Args...args)
```

AST · строки 486–489

```
488 Возвращает imported_class<T>::template make<Args...>(lib, size, static_cast<Args>(args)...)
```

<a id="sym-1637650"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 495 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library & lib,std::size_t size,const std::string & alias_name,Args...args)
```

AST · строки 495–499

```
497 Вызывает lib.add_type_alias<T>(alias_name)
498 Возвращает imported_class<T>::template make<Args...>(lib, size, static_cast<Args>(args)...)
```

<a id="sym-1637651"></a>

## boost::dll::experimental::import_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_class.hpp, строка 505 · function

```
imported_class<T> boost::dll::experimental::import_class(smart_library & lib,const std::string & alias_name,std::size_t size,Args...args)
```

AST · строки 505–509

```
507 Вызывает lib.add_type_alias<T>(alias_name)
508 Возвращает imported_class<T>::template make<Args...>(lib, size, static_cast<Args>(args)...)
```

<a id="sym-1637652"></a>

## boost::dll::experimental::detail::mangled_library_function::mangled_library_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 45 · function

```
boost::dll::experimental::detail::mangled_library_function::mangled_library_function(const boost::dll::detail::shared_ptr<shared_library> & lib,Ts * ...func_ptr)
```

AST · строки 45–48

```
46 Инициализирует — : lib_(lib) , f_(func_ptr...)
48 Пустое тело функции.
```

<a id="sym-1637653"></a>

## boost::dll::experimental::detail::mangled_library_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 60 · function

```
decltype(f_ (static_cast<Args &&> (args)...)) boost::dll::experimental::detail::mangled_library_function::operator ()(Args &&...args) const
```

AST · строки 60–64

```
63 Возвращает f_(static_cast<Args&&>(args)...)
```

<a id="sym-1637654"></a>

## boost::dll::experimental::detail::mangled_library_mem_fn::mangled_library_mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 79 · function

```
boost::dll::experimental::detail::mangled_library_mem_fn::mangled_library_mem_fn(const boost::dll::detail::shared_ptr<shared_library> & lib,typename Ts::mem_fn...func_ptr)
```

AST · строки 79–82

```
80 Инициализирует — : lib_(lib) , f_(func_ptr...)
82 Пустое тело функции.
```

<a id="sym-1637655"></a>

## boost::dll::experimental::detail::mangled_library_mem_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 85 · function

```
decltype(f_ (cl,static_cast<Args &&> (args)...)) boost::dll::experimental::detail::mangled_library_mem_fn::operator ()(ClassIn * cl,Args &&...args) const
```

AST · строки 85–89

```
88 Возвращает f_(cl, static_cast<Args&&>(args)...)
```

<a id="sym-1637656"></a>

## boost::dll::experimental::detail::mangled_import_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 109 · function

```
type boost::dll::experimental::detail::mangled_import_type::make(const boost::dll::experimental::smart_library & p,const std::string & name)
```

AST · строки 109–116

```
113 Возвращает type( boost::dll::detail::make_shared<shared_library>(p.shared_lib()), std::addressof(p.get_function<Args>(name))...)
```

<a id="sym-1637657"></a>

## boost::dll::experimental::detail::mangled_import_type::make_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 127 · function

```
type boost::dll::experimental::detail::mangled_import_type::make_impl(const boost::dll::experimental::smart_library & p,const std::string & name,sequence<ArgsIn...> *)
```

AST · строки 127–134

```
132 Возвращает type(boost::dll::detail::make_shared<shared_library>(p.shared_lib()), p.get_mem_fn<typename ArgsIn::class_type, typename ArgsIn::func_type>(name)...)
```

<a id="sym-1637658"></a>

## boost::dll::experimental::detail::mangled_import_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 136 · function

```
type boost::dll::experimental::detail::mangled_import_type::make(const boost::dll::experimental::smart_library & p,const std::string & name)
```

AST · строки 136–141

```
140 Возвращает make_impl(p, name, static_cast<actual_sequence*>(nullptr))
```

<a id="sym-1637659"></a>

## boost::dll::experimental::detail::mangled_import_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 150 · function

```
type boost::dll::experimental::detail::mangled_import_type::make(const boost::dll::experimental::smart_library & p,const std::string & name)
```

AST · строки 150–157

```
154 Возвращает type( boost::dll::detail::make_shared<shared_library>(p.shared_lib()), std::addressof(p.get_variable<T>(name)))
```

<a id="sym-1637660"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 231 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(const boost::dll::fs::path & lib,const char * name,load_mode::type mode=load_mode::default_mode)
```

AST · строки 231–238

```
234 Операция — typedef typename boost::dll::experimental::detail::mangled_import_type< boost::dll::experimental::detail::sequence<Args...>> type;
237 Возвращает type::make(boost::dll::experimental::smart_library{lib, mode}, name)
```

<a id="sym-1637661"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 244 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(const boost::dll::fs::path & lib,const std::string & name,load_mode::type mode=load_mode::default_mode)
```

AST · строки 244–248

```
247 Возвращает boost::dll::experimental::import_mangled<Args...>(lib, name.c_str(), mode)
```

<a id="sym-1637662"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 252 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(const smart_library & lib,const char * name)
```

AST · строки 252–256

```
253 Операция — typedef typename boost::dll::experimental::detail::mangled_import_type<detail::sequence<Args...>> type;
255 Возвращает type::make(lib, name)
```

<a id="sym-1637663"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 260 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(const smart_library & lib,const std::string & name)
```

AST · строки 260–262

```
261 Возвращает boost::dll::experimental::import_mangled<Args...>(lib, name.c_str())
```

<a id="sym-1637664"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 266 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(smart_library && lib,const char * name)
```

AST · строки 266–269

```
267 Операция — typedef typename boost::dll::experimental::detail::mangled_import_type<detail::sequence<Args...>> type;
268 Возвращает type::make(std::move(lib), name)
```

<a id="sym-1637665"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 273 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(smart_library && lib,const std::string & name)
```

AST · строки 273–275

```
274 Возвращает boost::dll::experimental::import_mangled<Args...>(std::move(lib), name.c_str())
```

<a id="sym-1637666"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 279 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(const shared_library & lib,const char * name)
```

AST · строки 279–285

```
280 Операция — typedef typename boost::dll::experimental::detail::mangled_import_type<detail::sequence<Args...>> type;
281 Возвращает type::make( boost::dll::detail::make_shared<boost::dll::experimental::smart_library>(lib), name )
```

<a id="sym-1637667"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 289 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(const shared_library & lib,const std::string & name)
```

AST · строки 289–291

```
290 Возвращает boost::dll::experimental::import_mangled<Args...>(lib, name.c_str())
```

<a id="sym-1637668"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 295 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(shared_library && lib,const char * name)
```

AST · строки 295–301

```
296 Операция — typedef typename boost::dll::experimental::detail::mangled_import_type<detail::sequence<Args...>> type;
297 Возвращает type::make( boost::dll::experimental::smart_library{std::move(lib)}, name )
```

<a id="sym-1637669"></a>

## boost::dll::experimental::import_mangled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/import_mangled.hpp, строка 305 · function

```
BOOST_DLL_MANGLED_IMPORT_RESULT_TYPE boost::dll::experimental::import_mangled(shared_library && lib,const std::string & name)
```

AST · строки 305–307

```
306 Возвращает boost::dll::experimental::import_mangled<Args...>(std::move(lib), name.c_str())
```

<a id="sym-1637670"></a>

## boost::dll::library_info::throw_if_in_32bit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 53 · function

```
void boost::dll::library_info::throw_if_in_32bit_impl(std::true_type)
```

AST · строки 53–55

```
54 Вызывает boost::throw_exception(std::runtime_error("Not native format: 64bit binary"))
```

<a id="sym-1637671"></a>

## boost::dll::library_info::throw_if_in_32bit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 57 · function

```
void boost::dll::library_info::throw_if_in_32bit_impl(std::false_type)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1637672"></a>

## boost::dll::library_info::throw_if_in_32bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 60 · function

```
void boost::dll::library_info::throw_if_in_32bit()
```

AST · строки 60–62

```
61 Вызывает throw_if_in_32bit_impl( std::integral_constant<bool, (sizeof(void*) == 4)>() )
```

<a id="sym-1637673"></a>

## boost::dll::library_info::throw_if_in_windows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 64 · function

```
void boost::dll::library_info::throw_if_in_windows()
```

AST · строки 64–68

```
65 Ветка препроцессора — #if BOOST_OS_WINDOWS
66   Вызывает boost::throw_exception(std::runtime_error("Not native format: not a PE binary"))
```

<a id="sym-1637674"></a>

## boost::dll::library_info::throw_if_in_linux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 70 · function

```
void boost::dll::library_info::throw_if_in_linux()
```

AST · строки 70–74

```
71 Ветка препроцессора — #if !BOOST_OS_WINDOWS && !BOOST_OS_MACOS && !BOOST_OS_IOS
72   Вызывает boost::throw_exception(std::runtime_error("Not native format: not an ELF binary"))
```

<a id="sym-1637675"></a>

## boost::dll::library_info::throw_if_in_macos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 76 · function

```
void boost::dll::library_info::throw_if_in_macos()
```

AST · строки 76–80

```
77 Ветка препроцессора — #if BOOST_OS_MACOS || BOOST_OS_IOS
78   Вызывает boost::throw_exception(std::runtime_error("Not native format: not an Mach-O binary"))
```

<a id="sym-1637676"></a>

## boost::dll::library_info::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 82 · function

```
void boost::dll::library_info::init(bool throw_if_not_native)
```

AST · строки 82–110

```
83 Если (boost::dll::detail::elf_info32::parsing_supported(f_))
84   Если (throw_if_not_native)
84     Вызывает throw_if_in_windows()
84     Вызывает throw_if_in_macos()
86   Записывает в fmt_ значение fmt_elf_info32
87 Иначе
87   Если (boost::dll::detail::elf_info64::parsing_supported(f_))
88     Если (throw_if_not_native)
88       Вызывает throw_if_in_windows()
88       Вызывает throw_if_in_macos()
88       Вызывает throw_if_in_32bit()
90     Записывает в fmt_ значение fmt_elf_info64
91   Иначе
91     Если (boost::dll::detail::pe_info32::parsing_supported(f_))
92       Если (throw_if_not_native)
92         Вызывает throw_if_in_linux()
92         Вызывает throw_if_in_macos()
94       Записывает в fmt_ значение fmt_pe_info32
95     Иначе
95       Если (boost::dll::detail::pe_info64::parsing_supported(f_))
96         Если (throw_if_not_native)
96           Вызывает throw_if_in_linux()
96           Вызывает throw_if_in_macos()
96           Вызывает throw_if_in_32bit()
98         Записывает в fmt_ значение fmt_pe_info64
99       Иначе
99         Если (boost::dll::detail::macho_info32::parsing_supported(f_))
100           Если (throw_if_not_native)
100             Вызывает throw_if_in_linux()
100             Вызывает throw_if_in_windows()
102           Записывает в fmt_ значение fmt_macho_info32
103         Иначе
103           Если (boost::dll::detail::macho_info64::parsing_supported(f_))
104             Если (throw_if_not_native)
104               Вызывает throw_if_in_linux()
104               Вызывает throw_if_in_windows()
104               Вызывает throw_if_in_32bit()
106             Записывает в fmt_ значение fmt_macho_info64
107           Иначе
108             Вызывает boost::throw_exception(std::runtime_error("Unsupported binary format"))
```

<a id="sym-1637677"></a>

## boost::dll::library_info::library_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 121 · function

```
boost::dll::library_info::library_info(const boost::dll::fs::path & library_path,bool throw_if_not_native_format=true)
```

Границы Ctags · строки 121–142

```
135 Вызывает f_.exceptions( std::ios_base::failbit | std::ifstream::badbit | std::ifstream::eofbit )
141 Вызывает init(throw_if_not_native_format)
```

<a id="sym-1637678"></a>

## boost::dll::library_info::sections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 148 · function

```
std::vector<std::string> boost::dll::library_info::sections()
```

AST с фрагментами · строки 148–159

```
149 Выбор ветви — switch (fmt_)
150   Ветка fmt_elf_info32
150     Возвращает boost::dll::detail::elf_info32::sections(f_)
151   Ветка fmt_elf_info64
151     Возвращает boost::dll::detail::elf_info64::sections(f_)
152   Ветка fmt_pe_info32
152     Возвращает boost::dll::detail::pe_info32::sections(f_)
153   Ветка fmt_pe_info64
153     Возвращает boost::dll::detail::pe_info64::sections(f_)
154   Ветка fmt_macho_info32
154     Возвращает boost::dll::detail::macho_info32::sections(f_)
155   Ветка fmt_macho_info64
155     Возвращает boost::dll::detail::macho_info64::sections(f_)
156 Операция — ;
157 Вызывает BOOST_ASSERT(false)
158 Объявляет — BOOST_UNREACHABLE_RETURN(std::vector<std::string>())
```

<a id="sym-1637679"></a>

## boost::dll::library_info::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 165 · function

```
std::vector<std::string> boost::dll::library_info::symbols()
```

AST с фрагментами · строки 165–176

```
166 Выбор ветви — switch (fmt_)
167   Ветка fmt_elf_info32
167     Возвращает boost::dll::detail::elf_info32::symbols(f_)
168   Ветка fmt_elf_info64
168     Возвращает boost::dll::detail::elf_info64::symbols(f_)
169   Ветка fmt_pe_info32
169     Возвращает boost::dll::detail::pe_info32::symbols(f_)
170   Ветка fmt_pe_info64
170     Возвращает boost::dll::detail::pe_info64::symbols(f_)
171   Ветка fmt_macho_info32
171     Возвращает boost::dll::detail::macho_info32::symbols(f_)
172   Ветка fmt_macho_info64
172     Возвращает boost::dll::detail::macho_info64::symbols(f_)
173 Операция — ;
174 Вызывает BOOST_ASSERT(false)
175 Объявляет — BOOST_UNREACHABLE_RETURN(std::vector<std::string>())
```

<a id="sym-1637680"></a>

## boost::dll::library_info::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 183 · function

```
std::vector<std::string> boost::dll::library_info::symbols(const char * section_name)
```

AST с фрагментами · строки 183–194

```
184 Выбор ветви — switch (fmt_)
185   Ветка fmt_elf_info32
185     Возвращает boost::dll::detail::elf_info32::symbols(f_, section_name)
186   Ветка fmt_elf_info64
186     Возвращает boost::dll::detail::elf_info64::symbols(f_, section_name)
187   Ветка fmt_pe_info32
187     Возвращает boost::dll::detail::pe_info32::symbols(f_, section_name)
188   Ветка fmt_pe_info64
188     Возвращает boost::dll::detail::pe_info64::symbols(f_, section_name)
189   Ветка fmt_macho_info32
189     Возвращает boost::dll::detail::macho_info32::symbols(f_, section_name)
190   Ветка fmt_macho_info64
190     Возвращает boost::dll::detail::macho_info64::symbols(f_, section_name)
191 Операция — ;
192 Вызывает BOOST_ASSERT(false)
193 Объявляет — BOOST_UNREACHABLE_RETURN(std::vector<std::string>())
```

<a id="sym-1637681"></a>

## boost::dll::library_info::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/library_info.hpp, строка 198 · function

```
std::vector<std::string> boost::dll::library_info::symbols(const std::string & section_name)
```

AST с фрагментами · строки 198–209

```
199 Выбор ветви — switch (fmt_)
200   Ветка fmt_elf_info32
200     Возвращает boost::dll::detail::elf_info32::symbols(f_, section_name.c_str())
201   Ветка fmt_elf_info64
201     Возвращает boost::dll::detail::elf_info64::symbols(f_, section_name.c_str())
202   Ветка fmt_pe_info32
202     Возвращает boost::dll::detail::pe_info32::symbols(f_, section_name.c_str())
203   Ветка fmt_pe_info64
203     Возвращает boost::dll::detail::pe_info64::symbols(f_, section_name.c_str())
204   Ветка fmt_macho_info32
204     Возвращает boost::dll::detail::macho_info32::symbols(f_, section_name.c_str())
205   Ветка fmt_macho_info64
205     Возвращает boost::dll::detail::macho_info64::symbols(f_, section_name.c_str())
206 Операция — ;
207 Вызывает BOOST_ASSERT(false)
208 Объявляет — BOOST_UNREACHABLE_RETURN(std::vector<std::string>())
```

<a id="sym-1637682"></a>

## boost::dll::detail::program_location_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/runtime_symbol_info.hpp, строка 36 · function

```
boost::dll::fs::path boost::dll::detail::program_location_impl(std::error_code & ec)
```

Возвращает результат boost::dll::detail::path_from_handle с аргументами NULL, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает boost::dll::detail::path_from_handle(NULL, ec)
```

<a id="sym-1637683"></a>

## boost::dll::symbol_location_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/runtime_symbol_info.hpp, строка 59 · function

```
boost::dll::fs::path boost::dll::symbol_location_ptr(T ptr_to_symbol,std::error_code & ec)
```

AST · строки 59–98

```
60 Операция — static_assert(std::is_pointer<T>::value, "boost::dll::symbol_location_ptr works only with pointers! `ptr_to_symbol` must be a pointer");
61 Объявляет — boost::dll::fs::path ret;
62 Если (!ptr_to_symbol)
63   Записывает в ec значение std::make_error_code( std::errc::bad_address )
67   Возвращает ret
69 Вызывает ec.clear()
71 Объявляет — const void* ptr = boost::dll::detail::aggressive_ptr_cast<const void*>(ptr_to_symbol);
73 Ветка препроцессора — #if BOOST_OS_WINDOWS
74   Объявляет — boost::winapi::MEMORY_BASIC_INFORMATION_ mbi;
75   Если (!boost::winapi::VirtualQuery(ptr, &mbi, sizeof(mbi)))
76     Записывает в ec значение boost::dll::detail::last_error_code()
77     Возвращает ret
80   Возвращает boost::dll::detail::path_from_handle(reinterpret_cast<boost::winapi::HMODULE_>(mbi.AllocationBase), ec)
81   Ветка препроцессора — #else
82     Объявляет — Dl_info info;
85     Объявляет — const int res = dladdr(const_cast<void*>(ptr), &info);
87     Если (res)
88       Записывает в ret значение info.dli_fname
89     Иначе
90       Вызывает boost::dll::detail::reset_dlerror()
91       Записывает в ec значение std::make_error_code( std::errc::bad_address )
96     Возвращает ret
```

<a id="sym-1637684"></a>

## boost::dll::symbol_location_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/runtime_symbol_info.hpp, строка 102 · function

```
boost::dll::fs::path boost::dll::symbol_location_ptr(T ptr_to_symbol)
```

AST · строки 102–112

```
103 Объявляет — boost::dll::fs::path ret;
104 Объявляет — std::error_code ec;
105 Записывает в ret значение boost::dll::symbol_location_ptr(ptr_to_symbol, ec)
107 Если (ec)
108   Вызывает boost::dll::detail::report_error(ec, "boost::dll::symbol_location_ptr(T ptr_to_symbol) failed")
111 Возвращает ret
```

<a id="sym-1637685"></a>

## boost::dll::symbol_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/runtime_symbol_info.hpp, строка 138 · function

```
boost::dll::fs::path boost::dll::symbol_location(const T & symbol,std::error_code & ec)
```

AST · строки 138–144

```
139 Вызывает ec.clear()
140 Возвращает boost::dll::symbol_location_ptr( boost::dll::detail::aggressive_ptr_cast<const void*>(std::addressof(symbol)), ec )
```

<a id="sym-1637686"></a>

## boost::dll::symbol_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/runtime_symbol_info.hpp, строка 150 · function

```
boost::dll::fs::path boost::dll::symbol_location(const T & symbol,const char * =0)
```

AST · строки 150–169

```
157 Объявляет — boost::dll::fs::path ret;
158 Объявляет — std::error_code ec;
159 Записывает в ret значение boost::dll::symbol_location_ptr( boost::dll::detail::aggressive_ptr_cast<const void*>(std::addressof(symbol)), ec )
164 Если (ec)
165   Вызывает boost::dll::detail::report_error(ec, "boost::dll::symbol_location(const T& symbol) failed")
168 Возвращает ret
```

<a id="sym-1637687"></a>

## boost::dll::__anona83636ef0111::this_line_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/runtime_symbol_info.hpp, строка 186 · function

```
boost::dll::fs::path boost::dll::__anona83636ef0111::this_line_location(std::error_code & ec)
```

AST · строки 186–190

```
187 Операция — typedef boost::dll::fs::path(func_t)(std::error_code& );
188 Объявляет — func_t& f = this_line_location;
189 Возвращает boost::dll::symbol_location(f, ec)
```

<a id="sym-1637688"></a>

## boost::dll::__anona83636ef0111::this_line_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/runtime_symbol_info.hpp, строка 193 · function

```
boost::dll::fs::path boost::dll::__anona83636ef0111::this_line_location()
```

AST · строки 193–203

```
194 Объявляет — boost::dll::fs::path ret;
195 Объявляет — std::error_code ec;
196 Записывает в ret значение this_line_location(ec)
198 Если (ec)
199   Вызывает boost::dll::detail::report_error(ec, "boost::dll::this_line_location() failed")
202 Возвращает ret
```

<a id="sym-1637689"></a>

## boost::dll::program_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/runtime_symbol_info.hpp, строка 219 · function

```
boost::dll::fs::path boost::dll::program_location(std::error_code & ec)
```

AST · строки 219–222

```
220 Вызывает ec.clear()
221 Возвращает boost::dll::detail::program_location_impl(ec)
```

<a id="sym-1637690"></a>

## boost::dll::program_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/runtime_symbol_info.hpp, строка 225 · function

```
boost::dll::fs::path boost::dll::program_location()
```

AST · строки 225–235

```
226 Объявляет — boost::dll::fs::path ret;
227 Объявляет — std::error_code ec;
228 Записывает в ret значение boost::dll::detail::program_location_impl(ec)
230 Если (ec)
231   Вызывает boost::dll::detail::report_error(ec, "boost::dll::program_location() failed")
234 Возвращает ret
```

<a id="sym-1637691"></a>

## boost::dll::shared_library::shared_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 69 · prototype

```
boost::dll::shared_library::shared_library()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637692"></a>

## boost::dll::shared_library::shared_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 79 · function

```
boost::dll::shared_library::shared_library(const shared_library & lib)
```

AST · строки 79–83

```
80 Инициализирует — : base_t()
82 Вызывает assign(lib)
```

<a id="sym-1637693"></a>

## boost::dll::shared_library::shared_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 94 · function

```
boost::dll::shared_library::shared_library(const shared_library & lib,std::error_code & ec)
```

AST · строки 94–98

```
95 Инициализирует — : base_t()
97 Вызывает assign(lib, ec)
```

<a id="sym-1637694"></a>

## boost::dll::shared_library::shared_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 107 · function

```
boost::dll::shared_library::shared_library(shared_library && lib)
```

AST · строки 107–109

```
108 Инициализирует — : base_t(std::move(lib))
109 Пустое тело функции.
```

<a id="sym-1637695"></a>

## boost::dll::shared_library::shared_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 119 · function

```
boost::dll::shared_library::shared_library(const boost::dll::fs::path & lib_path,load_mode::type mode=load_mode::default_mode)
```

Передаёт управление shared_library::load с аргументами lib_path, mode. Сам вызов записан как отдельная инструкция.

AST · строки 119–121

```
120 Вызывает shared_library::load(lib_path, mode)
```

<a id="sym-1637696"></a>

## boost::dll::shared_library::shared_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 132 · function

```
boost::dll::shared_library::shared_library(const boost::dll::fs::path & lib_path,std::error_code & ec,load_mode::type mode=load_mode::default_mode)
```

Передаёт управление shared_library::load с аргументами lib_path, mode, ec. Сам вызов записан как отдельная инструкция.

AST · строки 132–134

```
133 Вызывает shared_library::load(lib_path, mode, ec)
```

<a id="sym-1637697"></a>

## boost::dll::shared_library::shared_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 137 · function

```
boost::dll::shared_library::shared_library(const boost::dll::fs::path & lib_path,load_mode::type mode,std::error_code & ec)
```

Передаёт управление shared_library::load с аргументами lib_path, mode, ec. Сам вызов записан как отдельная инструкция.

AST · строки 137–139

```
138 Вызывает shared_library::load(lib_path, mode, ec)
```

<a id="sym-1637698"></a>

## boost::dll::shared_library::shared_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 146 · function

```
boost::dll::shared_library::shared_library(native_handle_t handle)
```

AST · строки 146–148

```
147 Инициализирует — : base_t(handle)
148 Пустое тело функции.
```

<a id="sym-1637699"></a>

## boost::dll::shared_library::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 157 · function

```
shared_library & boost::dll::shared_library::operator =(const shared_library & lib)
```

Границы Ctags · строки 157–165

```
158 Объявляет — std::error_code ec;
159 Вызывает assign(lib, ec)
160 Если (ec)
161   Вызывает boost::dll::detail::report_error(ec, "boost::dll::shared_library::operator= failed")
164 Возвращает *this
```

<a id="sym-1637700"></a>

## boost::dll::shared_library::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 174 · function

```
shared_library & boost::dll::shared_library::operator =(shared_library && lib)
```

Границы Ctags · строки 174–180

```
175 Если (lib.native() != native())
176   Вызывает swap(lib)
179 Возвращает *this
```

<a id="sym-1637701"></a>

## boost::dll::shared_library::~shared_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 189 · prototype

```
boost::dll::shared_library::~shared_library()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637702"></a>

## boost::dll::shared_library::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 199 · function

```
shared_library & boost::dll::shared_library::assign(const shared_library & lib,std::error_code & ec)
```

Границы Ctags · строки 199–223

```
200 Вызывает ec.clear()
202 Если (native() == lib.native())
203   Возвращает *this
206 Если (!lib)
207   Вызывает unload()
208   Возвращает *this
211 Объявляет — boost::dll::fs::path loc = lib.location(ec);
212 Если (ec)
213   Возвращает *this
216 Объявляет — shared_library copy(loc, ec);
217 Если (ec)
218   Возвращает *this
221 Вызывает swap(copy)
222 Возвращает *this
```

<a id="sym-1637703"></a>

## boost::dll::shared_library::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 232 · function

```
shared_library & boost::dll::shared_library::assign(const shared_library & lib)
```

Границы Ctags · строки 232–240

```
233 Объявляет — std::error_code ec;
234 Вызывает assign(lib, ec)
235 Если (ec)
236   Вызывает boost::dll::detail::report_error(ec, "boost::dll::shared_library::assign() failed")
239 Возвращает *this
```

<a id="sym-1637704"></a>

## boost::dll::shared_library::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 254 · function

```
void boost::dll::shared_library::load(const boost::dll::fs::path & lib_path,load_mode::type mode=load_mode::default_mode)
```

AST · строки 254–262

```
255 Объявляет — std::error_code ec;
257 Вызывает base_t::load(lib_path, mode, ec)
259 Если (ec)
260   Вызывает boost::dll::detail::report_error(ec, "boost::dll::shared_library::load() failed")
```

<a id="sym-1637705"></a>

## boost::dll::shared_library::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 276 · function

```
void boost::dll::shared_library::load(const boost::dll::fs::path & lib_path,std::error_code & ec,load_mode::type mode=load_mode::default_mode)
```

AST · строки 276–279

```
277 Вызывает ec.clear()
278 Вызывает base_t::load(lib_path, mode, ec)
```

<a id="sym-1637706"></a>

## boost::dll::shared_library::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 282 · function

```
void boost::dll::shared_library::load(const boost::dll::fs::path & lib_path,load_mode::type mode,std::error_code & ec)
```

AST · строки 282–285

```
283 Вызывает ec.clear()
284 Вызывает base_t::load(lib_path, mode, ec)
```

<a id="sym-1637707"></a>

## boost::dll::shared_library::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 295 · function

```
void boost::dll::shared_library::unload()
```

Передаёт управление base_t::unload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 295–297

```
296 Вызывает base_t::unload()
```

<a id="sym-1637708"></a>

## boost::dll::shared_library::is_loaded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 305 · function

```
bool boost::dll::shared_library::is_loaded() const
```

Возвращает результат base_t::is_loaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–307

```
306 Возвращает base_t::is_loaded()
```

<a id="sym-1637709"></a>

## boost::dll::shared_library::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 315 · function

```
boost::dll::shared_library::operator bool() const
```

Возвращает результат is_loaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 315–317

```
316 Возвращает is_loaded()
```

<a id="sym-1637710"></a>

## boost::dll::shared_library::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 326 · function

```
bool boost::dll::shared_library::has(const char * symbol_name) const
```

AST · строки 326–329

```
327 Объявляет — std::error_code ec;
328 Возвращает is_loaded() && !!base_t::symbol_addr(symbol_name, ec) && !ec
```

<a id="sym-1637711"></a>

## boost::dll::shared_library::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 332 · function

```
bool boost::dll::shared_library::has(const std::string & symbol_name) const
```

AST · строки 332–334

```
333 Возвращает has(symbol_name.c_str())
```

<a id="sym-1637712"></a>

## boost::dll::shared_library::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 353 · function

```
std::enable_if<std::is_member_pointer<T>::value||std::is_reference<T>::value,T>::type boost::dll::shared_library::get(const std::string & symbol_name) const
```

AST · строки 353–355

```
354 Возвращает get<T>(symbol_name.c_str())
```

<a id="sym-1637713"></a>

## boost::dll::shared_library::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 359 · function

```
std::enable_if<!(std::is_member_pointer<T>::value||std::is_reference<T>::value),T &>::type boost::dll::shared_library::get(const std::string & symbol_name) const
```

AST · строки 359–361

```
360 Возвращает get<T>(symbol_name.c_str())
```

<a id="sym-1637714"></a>

## boost::dll::shared_library::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 365 · function

```
std::enable_if<std::is_member_pointer<T>::value||std::is_reference<T>::value,T>::type boost::dll::shared_library::get(const char * symbol_name) const
```

AST · строки 365–369

```
366 Возвращает boost::dll::detail::aggressive_ptr_cast<T>( get_void(symbol_name) )
```

<a id="sym-1637715"></a>

## boost::dll::shared_library::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 373 · function

```
std::enable_if<!(std::is_member_pointer<T>::value||std::is_reference<T>::value),T &>::type boost::dll::shared_library::get(const char * symbol_name) const
```

AST · строки 373–377

```
374 Возвращает *boost::dll::detail::aggressive_ptr_cast<T*>( get_void(symbol_name) )
```

<a id="sym-1637716"></a>

## boost::dll::shared_library::get_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 392 · function

```
T & boost::dll::shared_library::get_alias(const char * alias_name) const
```

Границы Ctags · строки 392–394

```
393 Возвращает *get<T*>(alias_name)
```

<a id="sym-1637717"></a>

## boost::dll::shared_library::get_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 398 · function

```
T & boost::dll::shared_library::get_alias(const std::string & alias_name) const
```

Границы Ctags · строки 398–400

```
399 Возвращает *get<T*>(alias_name.c_str())
```

<a id="sym-1637718"></a>

## boost::dll::shared_library::get_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 406 · function

```
void * boost::dll::shared_library::get_void(const char * sb) const
```

AST · строки 406–428

```
407 Объявляет — std::error_code ec;
409 Если (!is_loaded())
410   Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
415   Вызывает boost::throw_exception( boost::dll::fs::system_error( ec, "boost::dll::shared_library::get() failed: no library was loaded" ) )
422 Объявляет — void* const ret = base_t::symbol_addr(sb, ec);
423 Если (ec || !ret)
424   Вызывает boost::dll::detail::report_error(ec, "boost::dll::shared_library::get() failed")
427 Возвращает ret
```

<a id="sym-1637719"></a>

## boost::dll::shared_library::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 438 · function

```
native_handle_t boost::dll::shared_library::native() const
```

Возвращает результат base_t::native без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–440

```
439 Возвращает base_t::native()
```

<a id="sym-1637720"></a>

## boost::dll::shared_library::location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 454 · function

```
boost::dll::fs::path boost::dll::shared_library::location() const
```

AST · строки 454–475

```
455 Объявляет — std::error_code ec;
456 Если (!is_loaded())
457   Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
461   Вызывает boost::throw_exception( boost::dll::fs::system_error( ec, "boost::dll::shared_library::location() failed (no library was loaded)" ) )
468 Объявляет — boost::dll::fs::path full_path = base_t::full_module_path(ec);
470 Если (ec)
471   Вызывает boost::dll::detail::report_error(ec, "boost::dll::shared_library::location() failed")
474 Возвращает full_path
```

<a id="sym-1637721"></a>

## boost::dll::shared_library::location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 490 · function

```
boost::dll::fs::path boost::dll::shared_library::location(std::error_code & ec) const
```

AST · строки 490–501

```
491 Если (!is_loaded())
492   Записывает в ec значение std::make_error_code( std::errc::bad_file_descriptor )
496   Возвращает boost::dll::fs::path()
499 Вызывает ec.clear()
500 Возвращает base_t::full_module_path(ec)
```

<a id="sym-1637722"></a>

## boost::dll::shared_library::suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 509 · function

```
boost::dll::fs::path boost::dll::shared_library::suffix()
```

Возвращает результат base_t::suffix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–511

```
510 Возвращает base_t::suffix()
```

<a id="sym-1637723"></a>

## boost::dll::shared_library::decorate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 532 · function

```
boost::dll::fs::path boost::dll::shared_library::decorate(const boost::dll::fs::path & sl)
```

Возвращает результат base_t::decorate с аргументами sl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–534

```
533 Возвращает base_t::decorate(sl)
```

<a id="sym-1637724"></a>

## boost::dll::shared_library::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 542 · function

```
void boost::dll::shared_library::swap(shared_library & rhs)
```

Передаёт управление base_t::swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 542–544

```
543 Вызывает base_t::swap(rhs)
```

<a id="sym-1637725"></a>

## boost::dll::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 550 · function

```
bool boost::dll::operator ==(const shared_library & lhs,const shared_library & rhs)
```

AST · строки 550–552

```
551 Возвращает lhs.native() == rhs.native()
```

<a id="sym-1637726"></a>

## boost::dll::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 555 · function

```
bool boost::dll::operator !=(const shared_library & lhs,const shared_library & rhs)
```

AST · строки 555–557

```
556 Возвращает lhs.native() != rhs.native()
```

<a id="sym-1637727"></a>

## boost::dll::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 560 · function

```
bool boost::dll::operator <(const shared_library & lhs,const shared_library & rhs)
```

AST · строки 560–562

```
561 Возвращает lhs.native() < rhs.native()
```

<a id="sym-1637728"></a>

## boost::dll::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library.hpp, строка 565 · function

```
void boost::dll::swap(shared_library & lhs,shared_library & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 565–567

```
566 Вызывает lhs.swap(rhs)
```

<a id="sym-1637729"></a>

## boost::dll::load_mode::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library_load_mode.hpp, строка 210 · function

```
BOOST_CONSTEXPR type boost::dll::load_mode::operator |(type left,type right)
```

AST · строки 210–214

```
211 Возвращает static_cast<type>( static_cast<unsigned int>(left) | static_cast<unsigned int>(right) )
```

<a id="sym-1637730"></a>

## boost::dll::load_mode::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library_load_mode.hpp, строка 215 · function

```
BOOST_CXX14_CONSTEXPR type & boost::dll::load_mode::operator |=(type & left,type right)
```

Границы Ctags · строки 215–218

```
216 Записывает в left значение left | right
217 Возвращает left
```

<a id="sym-1637731"></a>

## boost::dll::load_mode::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library_load_mode.hpp, строка 220 · function

```
BOOST_CONSTEXPR type boost::dll::load_mode::operator &(type left,type right)
```

AST · строки 220–224

```
221 Возвращает static_cast<type>( static_cast<unsigned int>(left) & static_cast<unsigned int>(right) )
```

<a id="sym-1637732"></a>

## boost::dll::load_mode::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library_load_mode.hpp, строка 225 · function

```
BOOST_CXX14_CONSTEXPR type & boost::dll::load_mode::operator &=(type & left,type right)
```

Границы Ctags · строки 225–228

```
226 Записывает в left значение left & right
227 Возвращает left
```

<a id="sym-1637733"></a>

## boost::dll::load_mode::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library_load_mode.hpp, строка 230 · function

```
BOOST_CONSTEXPR type boost::dll::load_mode::operator ^(type left,type right)
```

AST · строки 230–234

```
231 Возвращает static_cast<type>( static_cast<unsigned int>(left) ^ static_cast<unsigned int>(right) )
```

<a id="sym-1637734"></a>

## boost::dll::load_mode::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library_load_mode.hpp, строка 235 · function

```
BOOST_CXX14_CONSTEXPR type & boost::dll::load_mode::operator ^=(type & left,type right)
```

Границы Ctags · строки 235–238

```
236 Записывает в left значение left ^ right
237 Возвращает left
```

<a id="sym-1637735"></a>

## boost::dll::load_mode::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/shared_library_load_mode.hpp, строка 240 · function

```
BOOST_CONSTEXPR type boost::dll::load_mode::operator ~(type left)
```

AST · строки 240–244

```
241 Возвращает static_cast<type>( ~static_cast<unsigned int>(left) )
```

<a id="sym-1637736"></a>

## boost::dll::experimental::smart_library::shared_lib

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 83 · function

```
const shared_library & boost::dll::experimental::smart_library::shared_lib() const
```

Границы Ctags · строки 83–83

```
83 Возвращает lib_
```

<a id="sym-1637737"></a>

## boost::dll::experimental::smart_library::symbol_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 91 · function

```
const mangled_storage & boost::dll::experimental::smart_library::symbol_storage() const
```

Границы Ctags · строки 91–91

```
91 Возвращает storage_
```

<a id="sym-1637738"></a>

## boost::dll::experimental::smart_library::symbol_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 94 · function

```
mangled_storage & boost::dll::experimental::smart_library::symbol_storage()
```

Границы Ctags · строки 94–94

```
94 Возвращает storage_
```

<a id="sym-1637739"></a>

## boost::dll::experimental::smart_library::smart_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 97 · prototype

```
boost::dll::experimental::smart_library::smart_library()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637740"></a>

## boost::dll::experimental::smart_library::smart_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 100 · function

```
boost::dll::experimental::smart_library::smart_library(const boost::dll::fs::path & lib_path,load_mode::type mode=load_mode::default_mode)
```

AST · строки 100–103

```
101 Вызывает lib_.load(lib_path, mode)
102 Вызывает storage_.load(lib_path)
```

<a id="sym-1637741"></a>

## boost::dll::experimental::smart_library::smart_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 106 · function

```
boost::dll::experimental::smart_library::smart_library(const boost::dll::fs::path & lib_path,boost::dll::fs::error_code & ec,load_mode::type mode=load_mode::default_mode)
```

Передаёт управление load с аргументами lib_path, mode, ec. Сам вызов записан как отдельная инструкция.

AST · строки 106–108

```
107 Вызывает load(lib_path, mode, ec)
```

<a id="sym-1637742"></a>

## boost::dll::experimental::smart_library::smart_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 111 · function

```
boost::dll::experimental::smart_library::smart_library(const boost::dll::fs::path & lib_path,load_mode::type mode,boost::dll::fs::error_code & ec)
```

Передаёт управление load с аргументами lib_path, mode, ec. Сам вызов записан как отдельная инструкция.

AST · строки 111–113

```
112 Вызывает load(lib_path, mode, ec)
```

<a id="sym-1637743"></a>

## boost::dll::experimental::smart_library::smart_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 121 · prototype

```
boost::dll::experimental::smart_library::smart_library(const smart_library & lib)
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637744"></a>

## boost::dll::experimental::smart_library::smart_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 129 · prototype

```
boost::dll::experimental::smart_library::smart_library(smart_library && lib)
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637745"></a>

## boost::dll::experimental::smart_library::smart_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 138 · function

```
boost::dll::experimental::smart_library::smart_library(const shared_library & lib)
```

AST · строки 138–142

```
139 Инициализирует — : lib_(lib)
141 Вызывает storage_.load(lib.location())
```

<a id="sym-1637746"></a>

## boost::dll::experimental::smart_library::smart_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 150 · function

```
boost::dll::experimental::smart_library::smart_library(shared_library && lib)
```

AST · строки 150–154

```
151 Инициализирует — : lib_(std::move(lib))
153 Вызывает storage_.load(lib.location())
```

<a id="sym-1637747"></a>

## boost::dll::experimental::smart_library::~smart_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 164 · prototype

```
boost::dll::experimental::smart_library::~smart_library()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1637748"></a>

## boost::dll::experimental::smart_library::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 167 · function

```
void boost::dll::experimental::smart_library::load(const boost::dll::fs::path & lib_path,load_mode::type mode=load_mode::default_mode)
```

AST · строки 167–175

```
168 Объявляет — boost::dll::fs::error_code ec;
169 Вызывает storage_.load(lib_path)
170 Вызывает lib_.load(lib_path, mode, ec)
172 Если (ec)
173   Вызывает boost::dll::detail::report_error(ec, "load() failed")
```

<a id="sym-1637749"></a>

## boost::dll::experimental::smart_library::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 178 · function

```
void boost::dll::experimental::smart_library::load(const boost::dll::fs::path & lib_path,boost::dll::fs::error_code & ec,load_mode::type mode=load_mode::default_mode)
```

AST · строки 178–182

```
179 Вызывает ec.clear()
180 Вызывает storage_.load(lib_path)
181 Вызывает lib_.load(lib_path, mode, ec)
```

<a id="sym-1637750"></a>

## boost::dll::experimental::smart_library::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 185 · function

```
void boost::dll::experimental::smart_library::load(const boost::dll::fs::path & lib_path,load_mode::type mode,boost::dll::fs::error_code & ec)
```

AST · строки 185–189

```
186 Вызывает ec.clear()
187 Вызывает storage_.load(lib_path)
188 Вызывает lib_.load(lib_path, mode, ec)
```

<a id="sym-1637751"></a>

## boost::dll::experimental::smart_library::get_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 205 · function

```
T & boost::dll::experimental::smart_library::get_variable(const std::string & name) const
```

Границы Ctags · строки 205–207

```
206 Возвращает lib_.get<T>(storage_.get_variable<T>(name))
```

<a id="sym-1637752"></a>

## boost::dll::experimental::smart_library::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 231 · function

```
Func & boost::dll::experimental::smart_library::get_function(const std::string & name) const
```

Границы Ctags · строки 231–233

```
232 Возвращает lib_.get<Func>(storage_.get_function<Func>(name))
```

<a id="sym-1637753"></a>

## boost::dll::experimental::smart_library::get_mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 260 · function

```
boost::dll::detail::get_mem_fn_type<Class,Func>::mem_fn boost::dll::experimental::smart_library::get_mem_fn(const std::string & name) const
```

AST · строки 260–264

```
261 Возвращает lib_.get<typename boost::dll::detail::get_mem_fn_type<Class, Func>::mem_fn>( storage_.get_mem_fn<Class, Func>(name) )
```

<a id="sym-1637754"></a>

## boost::dll::experimental::smart_library::get_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 283 · function

```
constructor<Signature> boost::dll::experimental::smart_library::get_constructor() const
```

AST · строки 283–285

```
284 Возвращает boost::dll::detail::load_ctor<Signature>(lib_, storage_.get_constructor<Signature>())
```

<a id="sym-1637755"></a>

## boost::dll::experimental::smart_library::get_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 305 · function

```
destructor<Class> boost::dll::experimental::smart_library::get_destructor() const
```

AST · строки 305–307

```
306 Возвращает boost::dll::detail::load_dtor<Class>(lib_, storage_.get_destructor<Class>())
```

<a id="sym-1637756"></a>

## boost::dll::experimental::smart_library::get_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 326 · function

```
const std::type_info & boost::dll::experimental::smart_library::get_type_info() const
```

Границы Ctags · строки 326–329

```
328 Возвращает boost::dll::detail::load_type_info<Class>(lib_, storage_)
```

<a id="sym-1637757"></a>

## boost::dll::experimental::smart_library::add_type_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 351 · function

```
void boost::dll::experimental::smart_library::add_type_alias(const std::string & name)
```

AST · строки 351–353

```
352 Вызывает this->storage_.add_alias<Alias>(name)
```

<a id="sym-1637758"></a>

## boost::dll::experimental::smart_library::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 356 · function

```
void boost::dll::experimental::smart_library::unload()
```

AST · строки 356–359

```
357 Вызывает storage_.clear()
358 Вызывает lib_.unload()
```

<a id="sym-1637759"></a>

## boost::dll::experimental::smart_library::is_loaded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 362 · function

```
bool boost::dll::experimental::smart_library::is_loaded() const
```

Возвращает результат lib_.is_loaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–364

```
363 Возвращает lib_.is_loaded()
```

<a id="sym-1637760"></a>

## boost::dll::experimental::smart_library::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 367 · function

```
boost::dll::experimental::smart_library::operator bool() const
```

Возвращает результат is_loaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 367–369

```
368 Возвращает is_loaded()
```

<a id="sym-1637761"></a>

## boost::dll::experimental::smart_library::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 372 · function

```
bool boost::dll::experimental::smart_library::has(const char * symbol_name) const
```

Возвращает результат lib_.has с аргументами symbol_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–374

```
373 Возвращает lib_.has(symbol_name)
```

<a id="sym-1637762"></a>

## boost::dll::experimental::smart_library::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 377 · function

```
bool boost::dll::experimental::smart_library::has(const std::string & symbol_name) const
```

Возвращает результат lib_.has с аргументами symbol_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–379

```
378 Возвращает lib_.has(symbol_name)
```

<a id="sym-1637763"></a>

## boost::dll::experimental::smart_library::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 382 · function

```
smart_library & boost::dll::experimental::smart_library::assign(const smart_library & lib)
```

Границы Ctags · строки 382–386

```
383 Вызывает lib_.assign(lib.lib_)
384 Вызывает storage_.assign(lib.storage_)
385 Возвращает *this
```

<a id="sym-1637764"></a>

## boost::dll::experimental::smart_library::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 389 · function

```
void boost::dll::experimental::smart_library::swap(smart_library & rhs)
```

AST · строки 389–392

```
390 Вызывает lib_.swap(rhs.lib_)
391 Вызывает storage_.swap(rhs.storage_)
```

<a id="sym-1637765"></a>

## boost::dll::experimental::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 396 · function

```
bool boost::dll::experimental::operator ==(const smart_library & lhs,const smart_library & rhs)
```

AST · строки 396–398

```
397 Возвращает lhs.shared_lib().native() == rhs.shared_lib().native()
```

<a id="sym-1637766"></a>

## boost::dll::experimental::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 401 · function

```
bool boost::dll::experimental::operator !=(const smart_library & lhs,const smart_library & rhs)
```

AST · строки 401–403

```
402 Возвращает lhs.shared_lib().native() != rhs.shared_lib().native()
```

<a id="sym-1637767"></a>

## boost::dll::experimental::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 406 · function

```
bool boost::dll::experimental::operator <(const smart_library & lhs,const smart_library & rhs)
```

AST · строки 406–408

```
407 Возвращает lhs.shared_lib().native() < rhs.shared_lib().native()
```

<a id="sym-1637768"></a>

## boost::dll::experimental::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 411 · function

```
void boost::dll::experimental::swap(smart_library & lhs,smart_library & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 411–413

```
412 Вызывает lhs.swap(rhs)
```

<a id="sym-1637769"></a>

## boost::dll::experimental::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 432 · prototype

```
void boost::dll::experimental::get(const smart_library & sm,const std::string & name)
```

Комментарий исходника

```
Helper functions for overloads.

Gets either a variable, function or member-function, depending on the signature.

@code
smart_library sm("lib.so");
get<int>(sm, "space::value"); //import a variable
get<void(int)>(sm, "space::func"); //import a function
get<some_class, void(int)>(sm, "space::class_::mem_fn"); //import a member function
@endcode

@param sm A reference to the @ref smart_library
@param name The name of the entity to import
```

<a id="sym-1637770"></a>

## boost::dll::experimental::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 436 · function

```
std::enable_if<std::is_object<T>::value,T &>::type boost::dll::experimental::get(const smart_library & sm,const std::string & name)
```

AST · строки 436–440

```
439 Возвращает sm.get_variable<T>(name)
```

<a id="sym-1637771"></a>

## boost::dll::experimental::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 443 · function

```
std::enable_if<std::is_function<T>::value,T &>::type boost::dll::experimental::get(const smart_library & sm,const std::string & name)
```

AST · строки 443–446

```
445 Возвращает sm.get_function<T>(name)
```

<a id="sym-1637772"></a>

## boost::dll::experimental::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dll/smart_library.hpp, строка 449 · function

```
detail::get_mem_fn_type<Class,Signature>::mem_fn boost::dll::experimental::get(const smart_library & sm,const std::string & name)
```

AST · строки 449–452

```
451 Возвращает sm.get_mem_fn<Class, Signature>(name)
```

<a id="sym-1637773"></a>

## boost::detail::make_non_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/config.hpp, строка 26 · function

```
T boost::detail::make_non_const(T t)
```

AST · строки 26–26

```
26 Возвращает t
```

<a id="sym-1637774"></a>

## boost::detail::dynamic_bitset_impl::object_representation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 47 · function

```
const unsigned char * boost::detail::dynamic_bitset_impl::object_representation(T * p)
```

AST · строки 47–50

```
49 Возвращает static_cast<const unsigned char *>(static_cast<const void *>(p))
```

<a id="sym-1637775"></a>

## boost::detail::dynamic_bitset_impl::shifter::left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 55 · function

```
void boost::detail::dynamic_bitset_impl::shifter::left_shift(T & v)
```

AST · строки 55–58

```
56 Операция — amount >= width ? (v = 0) : (v >>= BOOST_DYNAMIC_BITSET_WRAP_CONSTANT(amount))
```

<a id="sym-1637776"></a>

## boost::detail::dynamic_bitset_impl::value_to_type::value_to_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 82 · function

```
boost::detail::dynamic_bitset_impl::value_to_type::value_to_type()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1637777"></a>

## boost::detail::dynamic_bitset_impl::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 119 · function

```
BOOST_FORCEINLINE std::size_t boost::detail::dynamic_bitset_impl::popcount(ValueType value)
```

Границы Ctags · строки 119–127

```
121 Объявляет — std::size_t num = 0u;
122 Цикл с условием — while (value)
123   Обновляет num операцией += с count_table<>::table[value & ((1u<<table_width) - 1)]
124   Обновляет value операцией >>= с table_width
126 Возвращает num
```

<a id="sym-1637778"></a>

## boost::detail::dynamic_bitset_impl::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 133 · function

```
BOOST_FORCEINLINE std::size_t boost::detail::dynamic_bitset_impl::popcount(unsigned short value)
```

Границы Ctags · строки 133–136

```
135 Возвращает static_cast<std::size_t>(__popcnt16(value))
```

<a id="sym-1637779"></a>

## boost::detail::dynamic_bitset_impl::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 139 · function

```
BOOST_FORCEINLINE std::size_t boost::detail::dynamic_bitset_impl::popcount(unsigned int value)
```

Границы Ctags · строки 139–142

```
141 Возвращает static_cast<std::size_t>(__popcnt(value))
```

<a id="sym-1637780"></a>

## boost::detail::dynamic_bitset_impl::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 145 · function

```
BOOST_FORCEINLINE std::size_t boost::detail::dynamic_bitset_impl::popcount(unsigned __int64 value)
```

Границы Ctags · строки 145–152

```
147 Ветка препроцессора — #if defined(_M_X64)
148   Возвращает static_cast<std::size_t>(__popcnt64(value))
149   Ветка препроцессора — #else
150     Возвращает static_cast<std::size_t>(__popcnt(static_cast< unsigned int >(value))) + static_cast<std::size_t>(__popcnt(static_cast< unsigned int >(value >> 32)))
```

<a id="sym-1637781"></a>

## boost::detail::dynamic_bitset_impl::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 158 · function

```
BOOST_FORCEINLINE std::size_t boost::detail::dynamic_bitset_impl::popcount(unsigned short value)
```

Границы Ctags · строки 158–161

```
160 Возвращает static_cast<unsigned int>(__builtin_popcount(static_cast<unsigned int>(value)))
```

<a id="sym-1637782"></a>

## boost::detail::dynamic_bitset_impl::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 164 · function

```
BOOST_FORCEINLINE std::size_t boost::detail::dynamic_bitset_impl::popcount(unsigned int value)
```

Границы Ctags · строки 164–167

```
166 Возвращает static_cast<unsigned int>(__builtin_popcount(value))
```

<a id="sym-1637783"></a>

## boost::detail::dynamic_bitset_impl::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 170 · function

```
BOOST_FORCEINLINE std::size_t boost::detail::dynamic_bitset_impl::popcount(unsigned long value)
```

Границы Ctags · строки 170–173

```
172 Возвращает static_cast<unsigned int>(__builtin_popcountl(value))
```

<a id="sym-1637784"></a>

## boost::detail::dynamic_bitset_impl::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 176 · function

```
BOOST_FORCEINLINE std::size_t boost::detail::dynamic_bitset_impl::popcount(boost::ulong_long_type value)
```

Границы Ctags · строки 176–179

```
178 Возвращает static_cast<unsigned int>(__builtin_popcountll(value))
```

<a id="sym-1637785"></a>

## boost::detail::dynamic_bitset_impl::do_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 186 · function

```
std::size_t boost::detail::dynamic_bitset_impl::do_count(Iterator first,std::size_t length,ValueType,value_to_type<access_by_blocks> *)
```

AST · строки 186–202

```
189 Объявляет — std::size_t num1 = 0u, num2 = 0u;
190 Цикл с условием — while (length >= 2u)
191   Обновляет num1 операцией += с popcount<ValueType>(*first)
192   Операция — ++first
193   Обновляет num2 операцией += с popcount<ValueType>(*first)
194   Операция — ++first
195   Обновляет length операцией -= с 2u
198 Если (length > 0u)
199   Обновляет num1 операцией += с popcount<ValueType>(*first)
201 Возвращает num1 + num2
```

<a id="sym-1637786"></a>

## boost::detail::dynamic_bitset_impl::do_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 207 · function

```
std::size_t boost::detail::dynamic_bitset_impl::do_count(Iterator first,std::size_t length,int,value_to_type<access_by_bytes> *)
```

AST · строки 207–220

```
211 Если (length > 0u)
212   Объявляет — const byte_type* p = object_representation(&*first);
213   Обновляет length операцией *= с sizeof(*first)
215   Возвращает do_count(p, length, static_cast<byte_type>(0u), static_cast< value_to_type<access_by_blocks>* >(0))
219 Возвращает 0u
```

<a id="sym-1637787"></a>

## boost::detail::dynamic_bitset_impl::vector_max_size_workaround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 234 · function

```
T::size_type boost::detail::dynamic_bitset_impl::vector_max_size_workaround(const T & v)
```

AST · строки 234–247

```
237 Операция — typedef typename T::allocator_type allocator_type;
239 Объявляет — const allocator_type& alloc = v.get_allocator();
241 Объявляет — typename boost::allocator_size_type<allocator_type>::type alloc_max = boost::allocator_max_size(alloc);
244 Объявляет — const typename T::size_type container_max = v.max_size();
246 Возвращает alloc_max < container_max ? alloc_max : container_max
```

<a id="sym-1637788"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 272 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(bool)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637789"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 273 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(char)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637790"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 276 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(wchar_t)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637791"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 279 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(signed char)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637792"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 280 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(short int)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637793"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 281 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(int)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637794"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 282 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(long int)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637795"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 284 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637796"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 285 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637797"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 286 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637798"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 287 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(unsigned long)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637799"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 290 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(::boost::long_long_type)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637800"></a>

## boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/dynamic_bitset.hpp, строка 291 · prototype

```
boost::detail::dynamic_bitset_impl::BOOST_dynamic_bitset_is_numeric(::boost::ulong_long_type)
```

[Одноимённые определения макроса](macros.md#macro-156)

<a id="sym-1637801"></a>

## boost::detail::lowest_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/detail/lowest_bit.hpp, строка 24 · function

```
int boost::detail::lowest_bit(T x)
```

AST · строки 24–33

```
26 Вызывает BOOST_ASSERT(x >= 1)
31 Возвращает boost::integer_log2<T>( x - ( x & (x-1) ) )
```

<a id="sym-1637802"></a>

## boost::dynamic_bitset::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 78 · prototype

```
boost::dynamic_bitset::BOOST_STATIC_CONSTANT(block_width_type,bits_per_block=(std::numeric_limits<Block>::digits))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1637803"></a>

## boost::dynamic_bitset::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 79 · prototype

```
boost::dynamic_bitset::BOOST_STATIC_CONSTANT(size_type,npos=static_cast<size_type> (-1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1637804"></a>

## boost::dynamic_bitset::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 92 · function

```
boost::dynamic_bitset::reference::reference(block_type & b,block_width_type pos)
```

AST · строки 92–97

```
93 Инициализирует — :m_block(b), m_mask( (assert(pos < bits_per_block), block_type(1) << pos ) )
97 Пустое тело функции.
```

<a id="sym-1637805"></a>

## boost::dynamic_bitset::reference::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 99 · prototype

```
void boost::dynamic_bitset::reference::operator &()
```

Реализация для этой записи пока не установлена.

<a id="sym-1637806"></a>

## boost::dynamic_bitset::reference::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 105 · function

```
boost::dynamic_bitset::reference::operator bool() const
```

Границы Ctags · строки 105–105

```
105 Возвращает (m_block & m_mask) != 0
```

<a id="sym-1637807"></a>

## boost::dynamic_bitset::reference::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 106 · function

```
bool boost::dynamic_bitset::reference::operator ~() const
```

AST · строки 106–106

```
106 Возвращает (m_block & m_mask) == 0
```

<a id="sym-1637808"></a>

## boost::dynamic_bitset::reference::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 108 · function

```
reference & boost::dynamic_bitset::reference::flip()
```

Границы Ctags · строки 108–108

```
108 Вызывает do_flip()
108 Возвращает *this
```

<a id="sym-1637809"></a>

## boost::dynamic_bitset::reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 110 · function

```
reference & boost::dynamic_bitset::reference::operator =(bool x)
```

Границы Ctags · строки 110–110

```
110 Вызывает do_assign(x)
110 Возвращает *this
```

<a id="sym-1637810"></a>

## boost::dynamic_bitset::reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 111 · function

```
reference & boost::dynamic_bitset::reference::operator =(const reference & rhs)
```

Границы Ctags · строки 111–111

```
111 Вызывает do_assign(rhs)
111 Возвращает *this
```

<a id="sym-1637811"></a>

## boost::dynamic_bitset::reference::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 113 · function

```
reference & boost::dynamic_bitset::reference::operator |=(bool x)
```

Границы Ctags · строки 113–113

```
113 Если (x)
113   Вызывает do_set()
113 Возвращает *this
```

<a id="sym-1637812"></a>

## boost::dynamic_bitset::reference::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 114 · function

```
reference & boost::dynamic_bitset::reference::operator &=(bool x)
```

Границы Ctags · строки 114–114

```
114 Если (!x)
114   Вызывает do_reset()
114 Возвращает *this
```

<a id="sym-1637813"></a>

## boost::dynamic_bitset::reference::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 115 · function

```
reference & boost::dynamic_bitset::reference::operator ^=(bool x)
```

Границы Ctags · строки 115–115

```
115 Если (x)
115   Вызывает do_flip()
115 Возвращает *this
```

<a id="sym-1637814"></a>

## boost::dynamic_bitset::reference::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 116 · function

```
reference & boost::dynamic_bitset::reference::operator -=(bool x)
```

Границы Ctags · строки 116–116

```
116 Если (x)
116   Вызывает do_reset()
116 Возвращает *this
```

<a id="sym-1637815"></a>

## boost::dynamic_bitset::reference::do_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 122 · function

```
void boost::dynamic_bitset::reference::do_set()
```

AST · строки 122–122

```
122 Обновляет m_block операцией |= с m_mask
```

<a id="sym-1637816"></a>

## boost::dynamic_bitset::reference::do_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 123 · function

```
void boost::dynamic_bitset::reference::do_reset()
```

AST · строки 123–123

```
123 Обновляет m_block операцией &= с ~m_mask
```

<a id="sym-1637817"></a>

## boost::dynamic_bitset::reference::do_flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 124 · function

```
void boost::dynamic_bitset::reference::do_flip()
```

AST · строки 124–124

```
124 Обновляет m_block операцией ^= с m_mask
```

<a id="sym-1637818"></a>

## boost::dynamic_bitset::reference::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 125 · function

```
void boost::dynamic_bitset::reference::do_assign(bool x)
```

AST · строки 125–125

```
125 Операция — x? do_set() : do_reset()
```

<a id="sym-1637819"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 131 · function

```
boost::dynamic_bitset::dynamic_bitset()
```

AST · строки 131–131

```
131 Инициализирует — : m_num_bits(0)
131 Пустое тело функции.
```

<a id="sym-1637820"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 134 · prototype

```
boost::dynamic_bitset::dynamic_bitset(const Allocator & alloc)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637930)

<a id="sym-1637821"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 137 · prototype

```
boost::dynamic_bitset::dynamic_bitset(size_type num_bits,unsigned long value=0,const Allocator & alloc=Allocator ())
```

[Разбор связанной реализации](symbols-1638.md#sym-1637931)

<a id="sym-1637822"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 153 · function

```
boost::dynamic_bitset::dynamic_bitset(const std::basic_string<CharT,Traits,Alloc> & s,typename std::basic_string<CharT,Traits,Alloc>::size_type pos,typename std::basic_string<CharT,Traits,Alloc>::size_type n,size_type num_bits=npos,const Allocator & alloc=Allocator ())
```

AST · строки 153–163

```
159 Инициализирует — :m_bits(alloc), m_num_bits(0)
162 Вызывает init_from_string(s, pos, n, num_bits)
```

<a id="sym-1637823"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 167 · function

```
boost::dynamic_bitset::dynamic_bitset(const std::basic_string<CharT,Traits,Alloc> & s,typename std::basic_string<CharT,Traits,Alloc>::size_type pos=0)
```

AST · строки 167–175

```
170 Инициализирует — :m_bits(Allocator()), m_num_bits(0)
173 Вызывает init_from_string(s, pos, (std::basic_string<CharT, Traits, Alloc>::npos), npos)
```

<a id="sym-1637824"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 180 · function

```
boost::dynamic_bitset::dynamic_bitset(BlockInputIterator first,BlockInputIterator last,const Allocator & alloc=Allocator ())
```

AST · строки 180–193

```
183 Инициализирует — :m_bits(alloc), m_num_bits(0)
186 Объявляет — using boost::detail::dynamic_bitset_impl::value_to_type;
187 Объявляет — using boost::detail::dynamic_bitset_impl::is_numeric;
189 Объявляет — const value_to_type< is_numeric<BlockInputIterator>::value> selector;
192 Вызывает dispatch_init(first, last, selector)
```

<a id="sym-1637825"></a>

## boost::dynamic_bitset::dispatch_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 196 · function

```
void boost::dynamic_bitset::dispatch_init(T num_bits,unsigned long value,detail::dynamic_bitset_impl::value_to_type<true>)
```

AST · строки 196–200

```
199 Вызывает init_from_unsigned_long(static_cast<size_type>(num_bits), value)
```

<a id="sym-1637826"></a>

## boost::dynamic_bitset::dispatch_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 203 · function

```
void boost::dynamic_bitset::dispatch_init(T first,T last,detail::dynamic_bitset_impl::value_to_type<false>)
```

Передаёт управление init_from_block_range с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 203–207

```
206 Вызывает init_from_block_range(first, last)
```

<a id="sym-1637827"></a>

## boost::dynamic_bitset::init_from_block_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 210 · function

```
void boost::dynamic_bitset::init_from_block_range(BlockIter first,BlockIter last)
```

AST · строки 210–215

```
212 Вызывает assert(m_bits.size() == 0)
213 Вызывает m_bits.insert(m_bits.end(), first, last)
214 Записывает в m_num_bits значение m_bits.size() * bits_per_block
```

<a id="sym-1637828"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 218 · prototype

```
boost::dynamic_bitset::dynamic_bitset(const dynamic_bitset & b)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637932)

Комментарий исходника

```
copy constructor
```

<a id="sym-1637829"></a>

## boost::dynamic_bitset::~dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 220 · prototype

```
boost::dynamic_bitset::~dynamic_bitset()
```

[Разбор связанной реализации](symbols-1638.md#sym-1637933)

<a id="sym-1637830"></a>

## boost::dynamic_bitset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 222 · prototype

```
void boost::dynamic_bitset::swap(dynamic_bitset & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637831"></a>

## boost::dynamic_bitset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 223 · prototype

```
dynamic_bitset & boost::dynamic_bitset::operator =(const dynamic_bitset & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637832"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 226 · prototype

```
boost::dynamic_bitset::dynamic_bitset(dynamic_bitset && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637833"></a>

## boost::dynamic_bitset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 227 · prototype

```
dynamic_bitset & boost::dynamic_bitset::operator =(dynamic_bitset && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637834"></a>

## boost::dynamic_bitset::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 230 · prototype

```
allocator_type boost::dynamic_bitset::get_allocator() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637938)

<a id="sym-1637835"></a>

## boost::dynamic_bitset::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 233 · prototype

```
void boost::dynamic_bitset::resize(size_type num_bits,bool value=false)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637939)

Комментарий исходника

```
size changing operations
```

<a id="sym-1637836"></a>

## boost::dynamic_bitset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 234 · prototype

```
void boost::dynamic_bitset::clear()
```

[Разбор связанной реализации](symbols-1638.md#sym-1637940)

<a id="sym-1637837"></a>

## boost::dynamic_bitset::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 235 · prototype

```
void boost::dynamic_bitset::push_back(bool bit)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637941)

<a id="sym-1637838"></a>

## boost::dynamic_bitset::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 236 · prototype

```
void boost::dynamic_bitset::pop_back()
```

[Разбор связанной реализации](symbols-1638.md#sym-1637942)

<a id="sym-1637839"></a>

## boost::dynamic_bitset::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 237 · prototype

```
void boost::dynamic_bitset::append(Block block)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637943)

<a id="sym-1637840"></a>

## boost::dynamic_bitset::m_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 240 · function

```
void boost::dynamic_bitset::m_append(BlockInputIterator first,BlockInputIterator last,std::input_iterator_tag)
```

AST · строки 240–244

```
242 Объявляет — std::vector<Block, Allocator> v(first, last);
243 Вызывает m_append(v.begin(), v.end(), std::random_access_iterator_tag())
```

<a id="sym-1637841"></a>

## boost::dynamic_bitset::m_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 246 · function

```
void boost::dynamic_bitset::m_append(BlockInputIterator first,BlockInputIterator last,std::forward_iterator_tag)
```

AST · строки 246–265

```
248 Вызывает assert(first != last)
249 Объявляет — block_width_type r = count_extra_bits();
250 Объявляет — std::size_t d = std::distance(first, last);
251 Вызывает m_bits.reserve(num_blocks() + d)
252 Если (r == 0)
253   Цикл — for( ; first != last; ++first)
254     Вызывает m_bits.push_back(*first)
256 Иначе
257   Обновляет m_highest_block() операцией |= с (*first << r)
258   Тело цикла — do
259     Объявляет — Block b = *first >> (bits_per_block - r);
260     Операция — ++first
261     Вызывает m_bits.push_back(b | (first==last? 0 : *first << r))
258   Условие продолжения — (first != last)
264 Обновляет m_num_bits операцией += с bits_per_block * d
```

<a id="sym-1637842"></a>

## boost::dynamic_bitset::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 267 · function

```
void boost::dynamic_bitset::append(BlockInputIterator first,BlockInputIterator last)
```

AST · строки 267–273

```
269 Если (first != last)
270   Объявляет — typename std::iterator_traits<BlockInputIterator>::iterator_category cat;
271   Вызывает m_append(first, last, cat)
```

<a id="sym-1637843"></a>

## boost::dynamic_bitset::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 277 · prototype

```
dynamic_bitset & boost::dynamic_bitset::operator &=(const dynamic_bitset & b)
```

Комментарий исходника

```
bitset operations
```

<a id="sym-1637844"></a>

## boost::dynamic_bitset::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 278 · prototype

```
dynamic_bitset & boost::dynamic_bitset::operator |=(const dynamic_bitset & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637845"></a>

## boost::dynamic_bitset::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 279 · prototype

```
dynamic_bitset & boost::dynamic_bitset::operator ^=(const dynamic_bitset & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637846"></a>

## boost::dynamic_bitset::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 280 · prototype

```
dynamic_bitset & boost::dynamic_bitset::operator -=(const dynamic_bitset & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637847"></a>

## boost::dynamic_bitset::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 281 · prototype

```
dynamic_bitset & boost::dynamic_bitset::operator <<=(size_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637848"></a>

## boost::dynamic_bitset::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 282 · prototype

```
dynamic_bitset & boost::dynamic_bitset::operator >>=(size_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637849"></a>

## boost::dynamic_bitset::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 283 · prototype

```
dynamic_bitset boost::dynamic_bitset::operator <<(size_type n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1637850"></a>

## boost::dynamic_bitset::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 284 · prototype

```
dynamic_bitset boost::dynamic_bitset::operator >>(size_type n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1637851"></a>

## boost::dynamic_bitset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 287 · prototype

```
dynamic_bitset & boost::dynamic_bitset::set(size_type n,size_type len,bool val)
```

Употребления имени в той же области · [строка 464](symbols-1638.md#sym-1637903) · [строка 1150](symbols-1638.md#sym-1637965)

Комментарий исходника

```
basic bit operations
```

<a id="sym-1637852"></a>

## boost::dynamic_bitset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 288 · prototype

```
dynamic_bitset & boost::dynamic_bitset::set(size_type n,bool val=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-1638.md#sym-1637903) · [строка 1150](symbols-1638.md#sym-1637965)

<a id="sym-1637853"></a>

## boost::dynamic_bitset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 289 · prototype

```
dynamic_bitset & boost::dynamic_bitset::set()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-1638.md#sym-1637903) · [строка 1150](symbols-1638.md#sym-1637965)

<a id="sym-1637854"></a>

## boost::dynamic_bitset::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 290 · prototype

```
dynamic_bitset & boost::dynamic_bitset::reset(size_type n,size_type len)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 915](symbols-1638.md#sym-1637948) · [строка 962](symbols-1638.md#sym-1637949) · [строка 1042](symbols-1638.md#sym-1637953)

<a id="sym-1637855"></a>

## boost::dynamic_bitset::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 291 · prototype

```
dynamic_bitset & boost::dynamic_bitset::reset(size_type n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 915](symbols-1638.md#sym-1637948) · [строка 962](symbols-1638.md#sym-1637949) · [строка 1042](symbols-1638.md#sym-1637953)

<a id="sym-1637856"></a>

## boost::dynamic_bitset::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 292 · prototype

```
dynamic_bitset & boost::dynamic_bitset::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 915](symbols-1638.md#sym-1637948) · [строка 962](symbols-1638.md#sym-1637949) · [строка 1042](symbols-1638.md#sym-1637953)

<a id="sym-1637857"></a>

## boost::dynamic_bitset::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 293 · prototype

```
dynamic_bitset & boost::dynamic_bitset::flip(size_type n,size_type len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637858"></a>

## boost::dynamic_bitset::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 294 · prototype

```
dynamic_bitset & boost::dynamic_bitset::flip(size_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637859"></a>

## boost::dynamic_bitset::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 295 · prototype

```
dynamic_bitset & boost::dynamic_bitset::flip()
```

Реализация для этой записи пока не установлена.

<a id="sym-1637860"></a>

## boost::dynamic_bitset::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 296 · prototype

```
reference boost::dynamic_bitset::at(size_type n)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637962)

<a id="sym-1637861"></a>

## boost::dynamic_bitset::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 297 · prototype

```
bool boost::dynamic_bitset::at(size_type n) const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637963)

<a id="sym-1637862"></a>

## boost::dynamic_bitset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 298 · prototype

```
bool boost::dynamic_bitset::test(size_type n) const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637964)

<a id="sym-1637863"></a>

## boost::dynamic_bitset::test_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 299 · prototype

```
bool boost::dynamic_bitset::test_set(size_type n,bool val=true)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637965)

<a id="sym-1637864"></a>

## boost::dynamic_bitset::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 300 · prototype

```
bool boost::dynamic_bitset::all() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637966)

<a id="sym-1637865"></a>

## boost::dynamic_bitset::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 301 · prototype

```
bool boost::dynamic_bitset::any() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637967)

<a id="sym-1637866"></a>

## boost::dynamic_bitset::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 302 · prototype

```
bool boost::dynamic_bitset::none() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637968)

<a id="sym-1637867"></a>

## boost::dynamic_bitset::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 303 · prototype

```
dynamic_bitset boost::dynamic_bitset::operator ~() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1637868"></a>

## boost::dynamic_bitset::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 304 · prototype

```
size_type boost::dynamic_bitset::count() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637970)

<a id="sym-1637869"></a>

## boost::dynamic_bitset::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 307 · function

```
reference boost::dynamic_bitset::operator [](size_type pos)
```

AST · строки 307–309

```
308 Возвращает reference(m_bits[block_index(pos)], bit_index(pos))
```

<a id="sym-1637870"></a>

## boost::dynamic_bitset::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 310 · function

```
bool boost::dynamic_bitset::operator [](size_type pos) const
```

Возвращает результат test с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает test(pos)
```

<a id="sym-1637871"></a>

## boost::dynamic_bitset::to_ulong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 312 · prototype

```
unsigned long boost::dynamic_bitset::to_ulong() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637975)

<a id="sym-1637872"></a>

## boost::dynamic_bitset::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 314 · prototype

```
size_type boost::dynamic_bitset::size() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637976)

<a id="sym-1637873"></a>

## boost::dynamic_bitset::num_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 315 · prototype

```
size_type boost::dynamic_bitset::num_blocks() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637977)

<a id="sym-1637874"></a>

## boost::dynamic_bitset::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 316 · prototype

```
size_type boost::dynamic_bitset::max_size() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637978)

<a id="sym-1637875"></a>

## boost::dynamic_bitset::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 317 · prototype

```
bool boost::dynamic_bitset::empty() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637979)

<a id="sym-1637876"></a>

## boost::dynamic_bitset::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 318 · prototype

```
size_type boost::dynamic_bitset::capacity() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637980)

<a id="sym-1637877"></a>

## boost::dynamic_bitset::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 319 · prototype

```
void boost::dynamic_bitset::reserve(size_type num_bits)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637981)

<a id="sym-1637878"></a>

## boost::dynamic_bitset::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 320 · prototype

```
void boost::dynamic_bitset::shrink_to_fit()
```

[Разбор связанной реализации](symbols-1638.md#sym-1637982)

<a id="sym-1637879"></a>

## boost::dynamic_bitset::is_subset_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 322 · prototype

```
bool boost::dynamic_bitset::is_subset_of(const dynamic_bitset & a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1637880"></a>

## boost::dynamic_bitset::is_proper_subset_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 323 · prototype

```
bool boost::dynamic_bitset::is_proper_subset_of(const dynamic_bitset & a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1637881"></a>

## boost::dynamic_bitset::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 324 · prototype

```
bool boost::dynamic_bitset::intersects(const dynamic_bitset & a) const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637985)

<a id="sym-1637882"></a>

## boost::dynamic_bitset::find_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 327 · prototype

```
size_type boost::dynamic_bitset::find_first() const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637987)

Комментарий исходника

```
lookup
```

<a id="sym-1637883"></a>

## boost::dynamic_bitset::find_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 328 · prototype

```
size_type boost::dynamic_bitset::find_first(size_type pos) const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637988)

<a id="sym-1637884"></a>

## boost::dynamic_bitset::find_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 329 · prototype

```
size_type boost::dynamic_bitset::find_next(size_type pos) const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637989)

<a id="sym-1637885"></a>

## boost::dynamic_bitset::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 373 · prototype

```
boost::dynamic_bitset::BOOST_STATIC_CONSTANT(block_width_type,ulong_width=std::numeric_limits<unsigned long>::digits)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1637886"></a>

## boost::dynamic_bitset::range_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 375 · prototype

```
dynamic_bitset & boost::dynamic_bitset::range_operation(size_type pos,size_type len,Block (* partial_block_operation)(Block,size_type,size_type),Block (* full_block_operation)(Block))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1028](symbols-1638.md#sym-1637952) · [строка 1060](symbols-1638.md#sym-1637955) · [строка 1091](symbols-1638.md#sym-1637958)

<a id="sym-1637887"></a>

## boost::dynamic_bitset::m_zero_unused_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 378 · prototype

```
void boost::dynamic_bitset::m_zero_unused_bits()
```

[Разбор связанной реализации](symbols-1639.md#sym-1638014)

<a id="sym-1637888"></a>

## boost::dynamic_bitset::m_check_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 379 · prototype

```
bool boost::dynamic_bitset::m_check_invariants() const
```

[Разбор связанной реализации](symbols-1639.md#sym-1638015)

<a id="sym-1637889"></a>

## boost::dynamic_bitset::m_not_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 381 · function

```
bool boost::dynamic_bitset::m_not_empty(Block x)
```

AST · строки 381–381

```
381 Возвращает x != Block(0)
```

<a id="sym-1637890"></a>

## boost::dynamic_bitset::m_do_find_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 382 · prototype

```
size_type boost::dynamic_bitset::m_do_find_from(size_type first_block) const
```

[Разбор связанной реализации](symbols-1638.md#sym-1637986)

<a id="sym-1637891"></a>

## boost::dynamic_bitset::count_extra_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 384 · function

```
block_width_type boost::dynamic_bitset::count_extra_bits() const
```

AST · строки 384–384

```
384 Возвращает bit_index(size())
```

<a id="sym-1637892"></a>

## boost::dynamic_bitset::block_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 385 · function

```
size_type boost::dynamic_bitset::block_index(size_type pos)
```

AST · строки 385–385

```
385 Возвращает pos / bits_per_block
```

<a id="sym-1637893"></a>

## boost::dynamic_bitset::bit_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 386 · function

```
block_width_type boost::dynamic_bitset::bit_index(size_type pos)
```

AST · строки 386–386

```
386 Возвращает static_cast<block_width_type>(pos % bits_per_block)
```

<a id="sym-1637894"></a>

## boost::dynamic_bitset::bit_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 387 · function

```
Block boost::dynamic_bitset::bit_mask(size_type pos)
```

AST · строки 387–387

```
387 Возвращает Block(1) << bit_index(pos)
```

<a id="sym-1637895"></a>

## boost::dynamic_bitset::bit_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 388 · function

```
Block boost::dynamic_bitset::bit_mask(size_type first,size_type last)
```

AST · строки 388–395

```
390 Объявляет — Block res = (last == bits_per_block - 1) ? detail::dynamic_bitset_impl::max_limit<Block>::value : ((Block(1) << (last + 1)) - 1);
393 Обновляет res операцией ^= с (Block(1) << first) - 1
394 Возвращает res
```

<a id="sym-1637896"></a>

## boost::dynamic_bitset::set_block_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 396 · function

```
Block boost::dynamic_bitset::set_block_bits(Block block,size_type first,size_type last,bool val)
```

AST · строки 396–403

```
399 Если (val)
400   Возвращает block | bit_mask(first, last)
401 Иначе
402   Возвращает block & static_cast<Block>(~bit_mask(first, last))
```

<a id="sym-1637897"></a>

## boost::dynamic_bitset::set_block_partial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 406 · function

```
Block boost::dynamic_bitset::set_block_partial(Block block,size_type first,size_type last)
```

Возвращает результат set_block_bits с аргументами block, first, last, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–410

```
409 Возвращает set_block_bits(block, first, last, true)
```

<a id="sym-1637898"></a>

## boost::dynamic_bitset::set_block_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 411 · function

```
Block boost::dynamic_bitset::set_block_full(Block)
```

Границы Ctags · строки 411–414

```
413 Возвращает detail::dynamic_bitset_impl::max_limit<Block>::value
```

<a id="sym-1637899"></a>

## boost::dynamic_bitset::reset_block_partial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 415 · function

```
Block boost::dynamic_bitset::reset_block_partial(Block block,size_type first,size_type last)
```

Возвращает результат set_block_bits с аргументами block, first, last, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–419

```
418 Возвращает set_block_bits(block, first, last, false)
```

<a id="sym-1637900"></a>

## boost::dynamic_bitset::reset_block_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 420 · function

```
Block boost::dynamic_bitset::reset_block_full(Block)
```

Границы Ctags · строки 420–423

```
422 Возвращает 0
```

<a id="sym-1637901"></a>

## boost::dynamic_bitset::flip_block_partial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 424 · function

```
Block boost::dynamic_bitset::flip_block_partial(Block block,size_type first,size_type last)
```

AST · строки 424–428

```
427 Возвращает block ^ bit_mask(first, last)
```

<a id="sym-1637902"></a>

## boost::dynamic_bitset::flip_block_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 429 · function

```
Block boost::dynamic_bitset::flip_block_full(Block block)
```

AST · строки 429–432

```
431 Возвращает ~block
```

<a id="sym-1637903"></a>

## boost::dynamic_bitset::init_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 435 · function

```
void boost::dynamic_bitset::init_from_string(const std::basic_string<CharT,Traits,Alloc> & s,typename std::basic_string<CharT,Traits,Alloc>::size_type pos,typename std::basic_string<CharT,Traits,Alloc>::size_type n,size_type num_bits)
```

AST · строки 435–468

```
440 Вызывает assert(pos <= s.size())
442 Операция — typedef typename std::basic_string<CharT, Traits, Alloc> StrT;
443 Операция — typedef typename StrT::traits_type Tr;
445 Объявляет — const typename StrT::size_type rlen = (std::min)(n, s.size() - pos);
446 Объявляет — const size_type sz = ( num_bits != npos? num_bits : rlen);
447 Вызывает m_bits.resize(calc_num_blocks(sz))
448 Записывает в m_num_bits значение sz
451 Вызывает BOOST_DYNAMIC_BITSET_CTYPE_FACET(CharT, fac, std::locale())
452 Объявляет — const CharT one = BOOST_DYNAMIC_BITSET_WIDEN_CHAR(fac, '1');
454 Объявляет — const size_type m = num_bits < rlen ? num_bits : rlen;
455 Объявляет — typename StrT::size_type i = 0;
456 Цикл — for( ; i < m; ++i)
458   Объявляет — const CharT c = s[(pos + m - 1) - i];
460   Вызывает assert( Tr::eq(c, one) || Tr::eq(c, BOOST_DYNAMIC_BITSET_WIDEN_CHAR(fac, '0')) )
463   Если (Tr::eq(c, one))
464     Вызывает set(i)
```

<a id="sym-1637904"></a>

## boost::dynamic_bitset::init_from_unsigned_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 470 · function

```
void boost::dynamic_bitset::init_from_unsigned_long(size_type num_bits,unsigned long value)
```

AST · строки 470–499

```
475 Вызывает assert(m_bits.size() == 0)
477 Вызывает m_bits.resize(calc_num_blocks(num_bits))
478 Записывает в m_num_bits значение num_bits
480 Операция — typedef unsigned long num_type;
481 Операция — typedef boost::detail::dynamic_bitset_impl ::shifter<num_type, bits_per_block, ulong_width> shifter;
489 Если (num_bits < static_cast<size_type>(ulong_width))
490   Объявляет — const num_type mask = (num_type(1) << num_bits) - 1;
491   Обновляет value операцией &= с mask
494 Объявляет — typename buffer_type::iterator it = m_bits.begin();
495 Цикл — for( ; value; shifter::left_shift(value), ++it)
496   Записывает в *it значение static_cast<block_type>(value)
```

<a id="sym-1637905"></a>

## boost::dynamic_bitset::calc_num_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 506 · prototype

```
size_type boost::dynamic_bitset::calc_num_blocks(size_type num_bits)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638010)

<a id="sym-1637906"></a>

## boost::dynamic_bitset::m_highest_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 508 · prototype

```
Block & boost::dynamic_bitset::m_highest_block()
```

[Разбор связанной реализации](symbols-1639.md#sym-1638011)

<a id="sym-1637907"></a>

## boost::dynamic_bitset::m_highest_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 509 · prototype

```
const Block & boost::dynamic_bitset::m_highest_block() const
```

[Разбор связанной реализации](symbols-1639.md#sym-1638012)

<a id="sym-1637908"></a>

## boost::dynamic_bitset::bit_appender::bit_appender

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 533 · prototype

```
boost::dynamic_bitset::bit_appender::bit_appender(const bit_appender &)
```

Комментарий исходника

```
not implemented
```

<a id="sym-1637909"></a>

## boost::dynamic_bitset::bit_appender::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 534 · prototype

```
bit_appender & boost::dynamic_bitset::bit_appender::operator =(const bit_appender &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637910"></a>

## boost::dynamic_bitset::bit_appender::bit_appender

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 537 · function

```
boost::dynamic_bitset::bit_appender::bit_appender(dynamic_bitset & r)
```

AST · строки 537–537

```
537 Инициализирует — : bs(r), n(0), mask(0), current(0)
537 Пустое тело функции.
```

<a id="sym-1637911"></a>

## boost::dynamic_bitset::bit_appender::~bit_appender

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 538 · function

```
boost::dynamic_bitset::bit_appender::~bit_appender()
```

AST · строки 538–548

```
542 Вызывает std::reverse(bs.m_bits.begin(), bs.m_bits.end())
543 Объявляет — const block_width_type offs = bit_index(n);
544 Если (offs)
545   Обновляет bs операцией >>= с (bits_per_block - offs)
546 Вызывает bs.resize(n)
547 Вызывает assert(bs.m_check_invariants())
```

<a id="sym-1637912"></a>

## boost::dynamic_bitset::bit_appender::do_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 549 · function

```
void boost::dynamic_bitset::bit_appender::do_append(bool value)
```

AST · строки 549–562

```
551 Если (mask == 0)
552   Вызывает bs.append(Block(0))
553   Записывает в current значение &bs.m_highest_block()
554   Записывает в mask значение Block(1) << (bits_per_block - 1)
557 Если (value)
558   Обновляет *current операцией |= с mask
560 Обновляет mask операцией /= с 2
561 Операция — ++n
```

<a id="sym-1637913"></a>

## boost::dynamic_bitset::bit_appender::get_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 563 · function

```
size_type boost::dynamic_bitset::bit_appender::get_count() const
```

AST · строки 563–563

```
563 Возвращает n
```

<a id="sym-1637914"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 588 · prototype

```
bool boost::operator !=(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637991)

Комментарий исходника

```
comparison
```

<a id="sym-1637915"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 592 · prototype

```
bool boost::operator <=(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637994)

<a id="sym-1637916"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 596 · prototype

```
bool boost::operator >(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637995)

<a id="sym-1637917"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 600 · prototype

```
bool boost::operator >=(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637996)

<a id="sym-1637918"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 606 · prototype

```
std::ostream & boost::operator <<(std::ostream & os,const dynamic_bitset<Block,Allocator> & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637919"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 610 · prototype

```
std::istream & boost::operator >>(std::istream & is,dynamic_bitset<Block,Allocator> & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637920"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 614 · prototype

```
std::basic_ostream<CharT,Traits> & boost::operator <<(std::basic_ostream<CharT,Traits> & os,const dynamic_bitset<Block,Allocator> & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637921"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 619 · prototype

```
std::basic_istream<CharT,Traits> & boost::operator >>(std::basic_istream<CharT,Traits> & is,dynamic_bitset<Block,Allocator> & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1637922"></a>

## boost::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 626 · prototype

```
dynamic_bitset<Block,Allocator> boost::operator &(const dynamic_bitset<Block,Allocator> & b1,const dynamic_bitset<Block,Allocator> & b2)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638005)

<a id="sym-1637923"></a>

## boost::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 631 · prototype

```
dynamic_bitset<Block,Allocator> boost::operator |(const dynamic_bitset<Block,Allocator> & b1,const dynamic_bitset<Block,Allocator> & b2)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638006)

<a id="sym-1637924"></a>

## boost::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 636 · prototype

```
dynamic_bitset<Block,Allocator> boost::operator ^(const dynamic_bitset<Block,Allocator> & b1,const dynamic_bitset<Block,Allocator> & b2)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638007)

<a id="sym-1637925"></a>

## boost::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 641 · prototype

```
dynamic_bitset<Block,Allocator> boost::operator -(const dynamic_bitset<Block,Allocator> & b1,const dynamic_bitset<Block,Allocator> & b2)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638008)

<a id="sym-1637926"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 646 · prototype

```
void boost::swap(dynamic_bitset<Block,Allocator> & b1,dynamic_bitset<Block,Allocator> & b2)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638009)

Комментарий исходника

```
namespace scope swap
```

<a id="sym-1637927"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 652 · prototype

```
void boost::to_string(const dynamic_bitset<Block,Allocator> & b,stringT & s)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637972)

<a id="sym-1637928"></a>

## boost::to_block_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 656 · prototype

```
void boost::to_block_range(const dynamic_bitset<Block,Allocator> & b,BlockOutputIterator result)
```

[Разбор связанной реализации](symbols-1638.md#sym-1637974)

<a id="sym-1637929"></a>

## boost::from_block_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 662 · function

```
void boost::from_block_range(BlockIterator first,BlockIterator last,dynamic_bitset<B,A> & result)
```

AST · строки 662–667

```
666 Вызывает std::copy (first, last, result.m_bits.begin())
```

<a id="sym-1637930"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 677 · function

```
boost::dynamic_bitset::dynamic_bitset(const Allocator & alloc)
```

AST · строки 677–681

```
678 Инициализирует — : m_bits(alloc), m_num_bits(0)
679 Пустое тело функции.
```

<a id="sym-1637931"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 685 · function

```
boost::dynamic_bitset::dynamic_bitset(size_type num_bits,unsigned long value,const Allocator & alloc)
```

AST · строки 685–690

```
686 Инициализирует — : m_bits(alloc), m_num_bits(0)
689 Вызывает init_from_unsigned_long(num_bits, value)
```

<a id="sym-1637932"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 695 · function

```
boost::dynamic_bitset::dynamic_bitset(const dynamic_bitset & b)
```

AST · строки 695–699

```
696 Инициализирует — : m_bits(b.m_bits), m_num_bits(b.m_num_bits)
697 Пустое тело функции.
```

<a id="sym-1637933"></a>

## boost::dynamic_bitset::~dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 703 · function

```
boost::dynamic_bitset::~dynamic_bitset()
```

AST · строки 703–706

```
705 Вызывает assert(m_check_invariants())
```

<a id="sym-1637934"></a>

## boost::dynamic_bitset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 710 · function

```
void boost::dynamic_bitset::swap(dynamic_bitset<Block,Allocator> & b)
```

AST · строки 710–714

```
712 Вызывает std::swap(m_bits, b.m_bits)
713 Вызывает std::swap(m_num_bits, b.m_num_bits)
```

<a id="sym-1637935"></a>

## boost::dynamic_bitset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 718 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::operator =(const dynamic_bitset<Block,Allocator> & b)
```

AST · строки 718–723

```
720 Записывает в m_bits значение b.m_bits
721 Записывает в m_num_bits значение b.m_num_bits
722 Возвращает *this
```

<a id="sym-1637936"></a>

## boost::dynamic_bitset::dynamic_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 729 · function

```
boost::dynamic_bitset::dynamic_bitset(dynamic_bitset<Block,Allocator> && b)
```

AST · строки 729–735

```
730 Инициализирует — : m_bits(boost::move(b.m_bits)), m_num_bits(boost::move(b.m_num_bits))
733 Вызывает assert((b.m_bits = buffer_type(get_allocator())).empty())
734 Записывает в b.m_num_bits значение 0
```

<a id="sym-1637937"></a>

## boost::dynamic_bitset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 739 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::operator =(dynamic_bitset<Block,Allocator> && b)
```

AST · строки 739–749

```
741 Если (boost::addressof(b) == this)
741   Возвращает *this
743 Записывает в m_bits значение boost::move(b.m_bits)
744 Записывает в m_num_bits значение boost::move(b.m_num_bits)
746 Вызывает assert((b.m_bits = buffer_type(get_allocator())).empty())
747 Записывает в b.m_num_bits значение 0
748 Возвращает *this
```

<a id="sym-1637938"></a>

## boost::dynamic_bitset::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 755 · function

```
dynamic_bitset<Block,Allocator>::allocator_type boost::dynamic_bitset::get_allocator() const
```

Возвращает результат m_bits.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает m_bits.get_allocator()
```

<a id="sym-1637939"></a>

## boost::dynamic_bitset::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 765 · function

```
void boost::dynamic_bitset::resize(size_type num_bits,bool value)
```

AST · строки 765–803

```
768 Объявляет — const size_type old_num_blocks = num_blocks();
769 Объявляет — const size_type required_blocks = calc_num_blocks(num_bits);
771 Объявляет — const block_type v = value? detail::dynamic_bitset_impl::max_limit<Block>::value : Block(0);
773 Если (required_blocks != old_num_blocks)
774   Вызывает m_bits.resize(required_blocks, v)
788 Если (value && (num_bits > m_num_bits))
790   Объявляет — const block_width_type extra_bits = count_extra_bits();
791   Если (extra_bits)
792     Вызывает assert(old_num_blocks >= 1 && old_num_blocks <= m_bits.size())
795     Обновляет m_bits[old_num_blocks - 1] операцией |= с (v << extra_bits)
800 Записывает в m_num_bits значение num_bits
801 Вызывает m_zero_unused_bits()
```

<a id="sym-1637940"></a>

## boost::dynamic_bitset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 807 · function

```
void boost::dynamic_bitset::clear()
```

AST · строки 807–811

```
809 Вызывает m_bits.clear()
810 Записывает в m_num_bits значение 0
```

<a id="sym-1637941"></a>

## boost::dynamic_bitset::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 816 · function

```
void boost::dynamic_bitset::push_back(bool bit)
```

AST · строки 816–820

```
818 Объявляет — const size_type sz = size();
819 Вызывает resize(sz + 1, bit)
```

<a id="sym-1637942"></a>

## boost::dynamic_bitset::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 824 · function

```
void boost::dynamic_bitset::pop_back()
```

AST · строки 824–835

```
826 Объявляет — const size_type old_num_blocks = num_blocks();
827 Объявляет — const size_type required_blocks = calc_num_blocks(m_num_bits - 1);
829 Если (required_blocks != old_num_blocks)
830   Вызывает m_bits.pop_back()
833 Операция — --m_num_bits
834 Вызывает m_zero_unused_bits()
```

<a id="sym-1637943"></a>

## boost::dynamic_bitset::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 840 · function

```
void boost::dynamic_bitset::append(Block value)
```

AST · строки 840–856

```
842 Объявляет — const block_width_type r = count_extra_bits();
844 Если (r == 0)
846   Вызывает m_bits.push_back(value)
848 Иначе
849   Вызывает m_bits.push_back(value >> (bits_per_block - r))
850   Обновляет m_bits[m_bits.size() - 2] операцией |= с (value << r)
853 Обновляет m_num_bits операцией += с bits_per_block
854 Вызывает assert(m_check_invariants())
```

<a id="sym-1637944"></a>

## boost::dynamic_bitset::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 863 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::operator &=(const dynamic_bitset & rhs)
```

AST · строки 863–869

```
865 Вызывает assert(size() == rhs.size())
866 Цикл — for (size_type i = 0; i < num_blocks(); ++i)
867   Обновляет m_bits[i] операцией &= с rhs.m_bits[i]
868 Возвращает *this
```

<a id="sym-1637945"></a>

## boost::dynamic_bitset::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 873 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::operator |=(const dynamic_bitset & rhs)
```

AST · строки 873–880

```
875 Вызывает assert(size() == rhs.size())
876 Цикл — for (size_type i = 0; i < num_blocks(); ++i)
877   Обновляет m_bits[i] операцией |= с rhs.m_bits[i]
879 Возвращает *this
```

<a id="sym-1637946"></a>

## boost::dynamic_bitset::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 884 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::operator ^=(const dynamic_bitset & rhs)
```

AST · строки 884–891

```
886 Вызывает assert(size() == rhs.size())
887 Цикл — for (size_type i = 0; i < this->num_blocks(); ++i)
888   Обновляет m_bits[i] операцией ^= с rhs.m_bits[i]
890 Возвращает *this
```

<a id="sym-1637947"></a>

## boost::dynamic_bitset::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 895 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::operator -=(const dynamic_bitset & rhs)
```

AST · строки 895–902

```
897 Вызывает assert(size() == rhs.size())
898 Цикл — for (size_type i = 0; i < num_blocks(); ++i)
899   Обновляет m_bits[i] операцией &= с ~rhs.m_bits[i]
901 Возвращает *this
```

<a id="sym-1637948"></a>

## boost::dynamic_bitset::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 912 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::operator <<=(size_type n)
```

AST · строки 912–952

```
914 Если (n >= m_num_bits)
915   Возвращает reset()
917 Если (n > 0)
919   Объявляет — size_type const last = num_blocks() - 1;
920   Объявляет — size_type const div = n / bits_per_block;
921   Объявляет — block_width_type const r = bit_index(n);
922   Объявляет — block_type * const b = &m_bits[0];
924   Если (r != 0)
926     Объявляет — block_width_type const rs = bits_per_block - r;
928     Цикл — for (size_type i = last-div; i>0; --i)
929       Записывает в b[i+div] значение (b[i] << r) | (b[i-1] >> rs)
931     Записывает в b[div] значение b[0] << r
934   Иначе
935     Цикл — for (size_type i = last-div; i>0; --i)
936       Записывает в b[i+div] значение b[i]
938     Записывает в b[div] значение b[0]
942   Вызывает std::fill_n(m_bits.begin(), div, static_cast<block_type>(0))
945   Вызывает m_zero_unused_bits()
949 Возвращает *this
```

<a id="sym-1637949"></a>

## boost::dynamic_bitset::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 960 · function

```
dynamic_bitset<B,A> & boost::dynamic_bitset::operator >>=(size_type n)
```

Границы Ctags · строки 960–999

```
961 Если (n >= m_num_bits)
962   Возвращает reset()
965 Если (n>0)
967   Объявляет — size_type const last = num_blocks() - 1;
968   Объявляет — size_type const div = n / bits_per_block;
969   Объявляет — block_width_type const r = bit_index(n);
970   Объявляет — block_type * const b = &m_bits[0];
973   Если (r != 0)
975     Объявляет — block_width_type const ls = bits_per_block - r;
977     Цикл — for (size_type i = div; i < last; ++i)
978       Записывает в b[i-div] значение (b[i] >> r) | (b[i+1] << ls)
981     Записывает в b[last-div] значение b[last] >> r
984   Иначе
985     Цикл — for (size_type i = div; i <= last; ++i)
986       Записывает в b[i-div] значение b[i]
995   Вызывает std::fill_n(m_bits.begin() + (num_blocks()-div), div, static_cast<block_type>(0))
998 Возвращает *this
```

<a id="sym-1637950"></a>

## boost::dynamic_bitset::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1004 · function

```
dynamic_bitset<Block,Allocator> boost::dynamic_bitset::operator <<(size_type n) const
```

AST · строки 1004–1008

```
1006 Объявляет — dynamic_bitset r(*this);
1007 Возвращает r <<= n
```

<a id="sym-1637951"></a>

## boost::dynamic_bitset::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1012 · function

```
dynamic_bitset<Block,Allocator> boost::dynamic_bitset::operator >>(size_type n) const
```

AST · строки 1012–1016

```
1014 Объявляет — dynamic_bitset r(*this);
1015 Возвращает r >>= n
```

<a id="sym-1637952"></a>

## boost::dynamic_bitset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1024 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::set(size_type pos,size_type len,bool val)
```

AST · строки 1024–1031

```
1027 Если (val)
1028   Возвращает range_operation(pos, len, set_block_partial, set_block_full)
1029 Иначе
1030   Возвращает range_operation(pos, len, reset_block_partial, reset_block_full)
```

<a id="sym-1637953"></a>

## boost::dynamic_bitset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1035 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::set(size_type pos,bool val)
```

AST · строки 1035–1045

```
1037 Вызывает assert(pos < m_num_bits)
1039 Если (val)
1040   Обновляет m_bits[block_index(pos)] операцией |= с bit_mask(pos)
1041 Иначе
1042   Вызывает reset(pos)
1044 Возвращает *this
```

<a id="sym-1637954"></a>

## boost::dynamic_bitset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1049 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::set()
```

AST · строки 1049–1054

```
1051 Вызывает std::fill(m_bits.begin(), m_bits.end(), detail::dynamic_bitset_impl::max_limit<Block>::value)
1052 Вызывает m_zero_unused_bits()
1053 Возвращает *this
```

<a id="sym-1637955"></a>

## boost::dynamic_bitset::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1058 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::reset(size_type pos,size_type len)
```

Возвращает результат range_operation с аргументами pos, len, reset_block_partial, reset_block_full. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1061

```
1060 Возвращает range_operation(pos, len, reset_block_partial, reset_block_full)
```

<a id="sym-1637956"></a>

## boost::dynamic_bitset::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1065 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::reset(size_type pos)
```

AST с фрагментами · строки 1065–1077

```
1067 Вызывает assert(pos < m_num_bits)
1068 Ветка препроцессора — #if defined __MWERKS__ && BOOST_WORKAROUND(__MWERKS__, <= 0x3003) // 8.x
1071   Обновляет m_bits[block_index(pos)] операцией |= с bit_mask(pos)
1072   Обновляет m_bits[block_index(pos)] операцией ^= с bit_mask(pos)
1073   Ветка препроцессора — #else
1074     Обновляет m_bits[block_index(pos)] операцией &= с ~bit_mask(pos)
1076 Возвращает *this
```

<a id="sym-1637957"></a>

## boost::dynamic_bitset::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1081 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::reset()
```

AST · строки 1081–1085

```
1083 Вызывает std::fill(m_bits.begin(), m_bits.end(), Block(0))
1084 Возвращает *this
```

<a id="sym-1637958"></a>

## boost::dynamic_bitset::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1089 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::flip(size_type pos,size_type len)
```

Возвращает результат range_operation с аргументами pos, len, flip_block_partial, flip_block_full. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1092

```
1091 Возвращает range_operation(pos, len, flip_block_partial, flip_block_full)
```

<a id="sym-1637959"></a>

## boost::dynamic_bitset::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1096 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::flip(size_type pos)
```

AST · строки 1096–1101

```
1098 Вызывает assert(pos < m_num_bits)
1099 Обновляет m_bits[block_index(pos)] операцией ^= с bit_mask(pos)
1100 Возвращает *this
```

<a id="sym-1637960"></a>

## boost::dynamic_bitset::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1105 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::flip()
```

AST · строки 1105–1111

```
1107 Цикл — for (size_type i = 0; i < num_blocks(); ++i)
1108   Записывает в m_bits[i] значение ~m_bits[i]
1109 Вызывает m_zero_unused_bits()
1110 Возвращает *this
```

<a id="sym-1637961"></a>

## boost::dynamic_bitset::m_unchecked_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1114 · function

```
bool boost::dynamic_bitset::m_unchecked_test(size_type pos) const
```

AST · строки 1114–1117

```
1116 Возвращает (m_bits[block_index(pos)] & bit_mask(pos)) != 0
```

<a id="sym-1637962"></a>

## boost::dynamic_bitset::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1121 · function

```
dynamic_bitset<Block,Allocator>::reference boost::dynamic_bitset::at(size_type pos)
```

AST · строки 1121–1127

```
1123 Если (pos >= m_num_bits)
1124   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("boost::dynamic_bitset::at out_of_range"))
1126 Возвращает (*this)[pos]
```

<a id="sym-1637963"></a>

## boost::dynamic_bitset::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1130 · function

```
bool boost::dynamic_bitset::at(size_type pos) const
```

AST · строки 1130–1136

```
1132 Если (pos >= m_num_bits)
1133   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("boost::dynamic_bitset::at out_of_range"))
1135 Возвращает (*this)[pos]
```

<a id="sym-1637964"></a>

## boost::dynamic_bitset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1139 · function

```
bool boost::dynamic_bitset::test(size_type pos) const
```

AST · строки 1139–1143

```
1141 Вызывает assert(pos < m_num_bits)
1142 Возвращает m_unchecked_test(pos)
```

<a id="sym-1637965"></a>

## boost::dynamic_bitset::test_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1146 · function

```
bool boost::dynamic_bitset::test_set(size_type pos,bool val)
```

AST · строки 1146–1153

```
1148 Объявляет — bool const b = test(pos);
1149 Если (b != val)
1150   Вызывает set(pos, val)
1152 Возвращает b
```

<a id="sym-1637966"></a>

## boost::dynamic_bitset::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1156 · function

```
bool boost::dynamic_bitset::all() const
```

AST · строки 1156–1183

```
1158 Если (empty())
1159   Возвращает true
1162 Объявляет — const block_width_type extra_bits = count_extra_bits();
1163 Объявляет — block_type const all_ones = detail::dynamic_bitset_impl::max_limit<Block>::value;
1165 Если (extra_bits == 0)
1166   Цикл — for (size_type i = 0, e = num_blocks(); i < e; ++i)
1167     Если (m_bits[i] != all_ones)
1168       Возвращает false
1171 Иначе
1172   Цикл — for (size_type i = 0, e = num_blocks() - 1; i < e; ++i)
1173     Если (m_bits[i] != all_ones)
1174       Возвращает false
1177   Объявляет — const block_type mask = (block_type(1) << extra_bits) - 1;
1178   Если (m_highest_block() != mask)
1179     Возвращает false
1182 Возвращает true
```

<a id="sym-1637967"></a>

## boost::dynamic_bitset::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1186 · function

```
bool boost::dynamic_bitset::any() const
```

AST · строки 1186–1192

```
1188 Цикл — for (size_type i = 0; i < num_blocks(); ++i)
1189   Если (m_bits[i])
1190     Возвращает true
1191 Возвращает false
```

<a id="sym-1637968"></a>

## boost::dynamic_bitset::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1195 · function

```
bool boost::dynamic_bitset::none() const
```

AST · строки 1195–1198

```
1197 Возвращает !any()
```

<a id="sym-1637969"></a>

## boost::dynamic_bitset::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1202 · function

```
dynamic_bitset<Block,Allocator> boost::dynamic_bitset::operator ~() const
```

AST · строки 1202–1207

```
1204 Объявляет — dynamic_bitset b(*this);
1205 Вызывает b.flip()
1206 Возвращает b
```

<a id="sym-1637970"></a>

## boost::dynamic_bitset::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1211 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::count() const
```

AST с фрагментами · строки 1211–1248

```
1213 Объявляет — using detail::dynamic_bitset_impl::table_width;
1214 Объявляет — using detail::dynamic_bitset_impl::access_by_bytes;
1215 Объявляет — using detail::dynamic_bitset_impl::access_by_blocks;
1216 Объявляет — using detail::dynamic_bitset_impl::value_to_type;
1218 Ветка препроцессора — #if BOOST_WORKAROUND(__GNUC__, == 4) && (__GNUC_MINOR__ == 3) && (__GNUC_PATCHLEVEL__ == 3)
1221   Операция — enum { no_padding = bits_per_block == CHAR_BIT * sizeof(Block) }
1222   Ветка препроцессора — #else
1225     Операция — enum { no_padding = dynamic_bitset<Block, Allocator>::bits_per_block == CHAR_BIT * sizeof(Block) }
1230 Операция — enum { enough_table_width = table_width >= CHAR_BIT }
1232 Ветка препроцессора — #if ((defined(BOOST_MSVC) && (BOOST_MSVC >= 1600)) || (defined(__clang__) && defined(__c2__)) || (defined(BOOST_INTEL) && defined(_MSC_VER))) && (defined(_M_IX86) || defined(_M_X64))
1234   Операция — enum { uneffective_popcount = sizeof(Block) < sizeof(unsigned short) }
1235   Ветка препроцессора — #elif defined(BOOST_GCC) || defined(__clang__) || (defined(BOOST_INTEL) && defined(__GNUC__))
1237     Операция — enum { uneffective_popcount = sizeof(Block) < sizeof(unsigned int) }
1238     Ветка препроцессора — #else
1239       Операция — enum { uneffective_popcount = true }
1242 Операция — enum { mode = (no_padding && enough_table_width && uneffective_popcount) ? access_by_bytes : access_by_blocks }
1246 Возвращает do_count(m_bits.begin(), num_blocks(), Block(0), static_cast<value_to_type<(bool)mode> *>(0))
```

<a id="sym-1637971"></a>

## boost::to_string_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1256 · function

```
void boost::to_string_helper(const dynamic_bitset<B,A> & b,stringT & s,bool dump_all)
```

AST · строки 1256–1282

```
1259 Операция — typedef typename stringT::traits_type Tr;
1260 Операция — typedef typename stringT::value_type Ch;
1262 Вызывает BOOST_DYNAMIC_BITSET_CTYPE_FACET(Ch, fac, std::locale())
1263 Объявляет — const Ch zero = BOOST_DYNAMIC_BITSET_WIDEN_CHAR(fac, '0');
1264 Объявляет — const Ch one = BOOST_DYNAMIC_BITSET_WIDEN_CHAR(fac, '1');
1269 Операция — typedef typename dynamic_bitset<B, A>::size_type size_type;
1271 Объявляет — const size_type len = dump_all? dynamic_bitset<B, A>::bits_per_block * b.num_blocks(): b.size();
1274 Вызывает s.assign (len, zero)
1276 Цикл — for (size_type i = 0; i < len; ++i)
1277   Если (b.m_unchecked_test(i))
1278     Вызывает Tr::assign(s[len - 1 - i], one)
```

<a id="sym-1637972"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1292 · function

```
void boost::to_string(const dynamic_bitset<Block,Allocator> & b,stringT & s)
```

Передаёт управление to_string_helper с аргументами b, s, false. Сам вызов записан как отдельная инструкция.

AST · строки 1292–1295

```
1294 Вызывает to_string_helper(b, s, false)
```

<a id="sym-1637973"></a>

## boost::dump_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1304 · function

```
void boost::dump_to_string(const dynamic_bitset<B,A> & b,stringT & s)
```

Передаёт управление to_string_helper с аргументами b, s, true /* =dump_all*/. Сам вызов записан как отдельная инструкция.

AST · строки 1304–1307

```
1306 Вызывает to_string_helper(b, s, true /* =dump_all*/)
```

<a id="sym-1637974"></a>

## boost::to_block_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1311 · function

```
void boost::to_block_range(const dynamic_bitset<Block,Allocator> & b,BlockOutputIterator result)
```

AST · строки 1311–1317

```
1316 Вызывает std::copy(b.m_bits.begin(), b.m_bits.end(), result)
```

<a id="sym-1637975"></a>

## boost::dynamic_bitset::to_ulong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1321 · function

```
unsigned long boost::dynamic_bitset::to_ulong() const
```

AST · строки 1321–1351

```
1324 Если (m_num_bits == 0)
1325   Возвращает 0
1329 Если (find_first(ulong_width) != npos)
1330   Вызывает BOOST_THROW_EXCEPTION(std::overflow_error("boost::dynamic_bitset::to_ulong overflow"))
1335 Операция — typedef unsigned long result_type;
1337 Объявляет — const size_type maximum_size = (std::min)(m_num_bits, static_cast<size_type>(ulong_width));
1340 Объявляет — const size_type last_block = block_index( maximum_size - 1 );
1342 Вызывает assert((last_block * bits_per_block) < static_cast<size_type>(ulong_width))
1344 Объявляет — result_type result = 0;
1345 Цикл — for (size_type i = 0; i <= last_block; ++i)
1346   Объявляет — const size_type offset = i * bits_per_block;
1347   Обновляет result операцией |= с (static_cast<result_type>(m_bits[i]) << offset)
1350 Возвращает result
```

<a id="sym-1637976"></a>

## boost::dynamic_bitset::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1355 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::size() const
```

AST · строки 1355–1358

```
1357 Возвращает m_num_bits
```

<a id="sym-1637977"></a>

## boost::dynamic_bitset::num_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1362 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::num_blocks() const
```

Возвращает результат m_bits.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1362–1365

```
1364 Возвращает m_bits.size()
```

<a id="sym-1637978"></a>

## boost::dynamic_bitset::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1369 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::max_size() const
```

AST · строки 1369–1387

```
1381 Объявляет — const size_type m = detail::dynamic_bitset_impl:: vector_max_size_workaround(m_bits);
1384 Возвращает m <= (size_type(-1)/bits_per_block) ? m * bits_per_block : size_type(-1)
```

<a id="sym-1637979"></a>

## boost::dynamic_bitset::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1390 · function

```
bool boost::dynamic_bitset::empty() const
```

AST · строки 1390–1393

```
1392 Возвращает size() == 0
```

<a id="sym-1637980"></a>

## boost::dynamic_bitset::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1397 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::capacity() const
```

AST · строки 1397–1400

```
1399 Возвращает m_bits.capacity() * bits_per_block
```

<a id="sym-1637981"></a>

## boost::dynamic_bitset::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1403 · function

```
void boost::dynamic_bitset::reserve(size_type num_bits)
```

AST · строки 1403–1406

```
1405 Вызывает m_bits.reserve(calc_num_blocks(num_bits))
```

<a id="sym-1637982"></a>

## boost::dynamic_bitset::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1409 · function

```
void boost::dynamic_bitset::shrink_to_fit()
```

AST · строки 1409–1414

```
1411 Если (m_bits.size() < m_bits.capacity())
1412   Вызывает buffer_type(m_bits).swap(m_bits)
```

<a id="sym-1637983"></a>

## boost::dynamic_bitset::is_subset_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1418 · function

```
bool boost::dynamic_bitset::is_subset_of(const dynamic_bitset<Block,Allocator> & a) const
```

AST · строки 1418–1425

```
1420 Вызывает assert(size() == a.size())
1421 Цикл — for (size_type i = 0; i < num_blocks(); ++i)
1422   Если (m_bits[i] & ~a.m_bits[i])
1423     Возвращает false
1424 Возвращает true
```

<a id="sym-1637984"></a>

## boost::dynamic_bitset::is_proper_subset_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1429 · function

```
bool boost::dynamic_bitset::is_proper_subset_of(const dynamic_bitset<Block,Allocator> & a) const
```

AST · строки 1429–1445

```
1431 Вызывает assert(size() == a.size())
1432 Вызывает assert(num_blocks() == a.num_blocks())
1434 Объявляет — bool proper = false;
1435 Цикл — for (size_type i = 0; i < num_blocks(); ++i)
1436   Объявляет — const Block & bt = m_bits[i];
1437   Объявляет — const Block & ba = a.m_bits[i];
1439   Если (bt & ~ba)
1440     Возвращает false
1441   Если (ba & ~bt)
1442     Записывает в proper значение true
1444 Возвращает proper
```

<a id="sym-1637985"></a>

## boost::dynamic_bitset::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1448 · function

```
bool boost::dynamic_bitset::intersects(const dynamic_bitset & b) const
```

AST · строки 1448–1458

```
1450 Объявляет — size_type common_blocks = num_blocks() < b.num_blocks() ? num_blocks() : b.num_blocks();
1453 Цикл — for(size_type i = 0; i < common_blocks; ++i)
1454   Если (m_bits[i] & b.m_bits[i])
1455     Возвращает true
1457 Возвращает false
```

<a id="sym-1637986"></a>

## boost::dynamic_bitset::m_do_find_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1469 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::m_do_find_from(size_type first_block) const
```

AST · строки 1469–1479

```
1472 Объявляет — size_type i = std::distance(m_bits.begin(), std::find_if(m_bits.begin() + first_block, m_bits.end(), m_not_empty) );
1475 Если (i >= num_blocks())
1476   Возвращает npos
1478 Возвращает i * bits_per_block + static_cast<size_type>(detail::lowest_bit(m_bits[i]))
```

<a id="sym-1637987"></a>

## boost::dynamic_bitset::find_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1484 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::find_first() const
```

Возвращает результат m_do_find_from с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1484–1487

```
1486 Возвращает m_do_find_from(0)
```

<a id="sym-1637988"></a>

## boost::dynamic_bitset::find_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1491 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::find_first(size_type pos) const
```

AST · строки 1491–1506

```
1493 Объявляет — const size_type sz = size();
1494 Если (pos >= sz)
1494   Возвращает npos
1496 Объявляет — const size_type blk = block_index(pos);
1497 Объявляет — const block_width_type ind = bit_index(pos);
1500 Объявляет — const Block fore = m_bits[blk] >> ind;
1502 Возвращает fore? pos + static_cast<size_type>(detail::lowest_bit(fore)) : m_do_find_from(blk + 1)
```

<a id="sym-1637989"></a>

## boost::dynamic_bitset::find_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1511 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::find_next(size_type pos) const
```

AST · строки 1511–1515

```
1513 Если (pos == npos)
1513   Возвращает npos
1514 Возвращает find_first(pos + 1)
```

<a id="sym-1637990"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1523 · function

```
bool boost::operator ==(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

AST · строки 1523–1528

```
1526 Возвращает (a.m_num_bits == b.m_num_bits) && (a.m_bits == b.m_bits)
```

<a id="sym-1637991"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1531 · function

```
bool boost::operator !=(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

AST · строки 1531–1535

```
1534 Возвращает !(a == b)
```

<a id="sym-1637992"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1538 · function

```
bool boost::operator <(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

AST с фрагментами · строки 1538–1584

```
1543 Операция — typedef BOOST_DEDUCED_TYPENAME dynamic_bitset<Block, Allocator>::size_type size_type;
1545 Объявляет — size_type asize(a.size());
1546 Объявляет — size_type bsize(b.size());
1548 Если (!bsize)
1550   Возвращает false
1552 Иначе
1552   Если (!asize)
1554     Возвращает true
1556   Иначе
1556     Если (asize == bsize)
1558       Цикл — for (size_type ii = a.num_blocks(); ii > 0; --ii)
1560         Объявляет — size_type i = ii-1;
1561         Если (a.m_bits[i] < b.m_bits[i])
1562           Возвращает true
1563         Иначе
1563           Если (a.m_bits[i] > b.m_bits[i])
1564             Возвращает false
1566       Возвращает false
1568     Иначе
1571       Объявляет — size_type leqsize(std::min BOOST_PREVENT_MACRO_SUBSTITUTION(asize,bsize));
1573       Цикл — for (size_type ii = 0; ii < leqsize; ++ii,--asize,--bsize)
1575         Объявляет — size_type i = asize-1;
1576         Объявляет — size_type j = bsize-1;
1577         Если (a[i] < b[j])
1578           Возвращает true
1579         Иначе
1579           Если (a[i] > b[j])
1580             Возвращает false
1582       Возвращает (a.size() < b.size())
```

<a id="sym-1637993"></a>

## boost::oplessthan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1587 · function

```
bool boost::oplessthan(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

AST с фрагментами · строки 1587–1630

```
1592 Операция — typedef BOOST_DEDUCED_TYPENAME dynamic_bitset<Block, Allocator>::size_type size_type;
1594 Объявляет — size_type asize(a.num_blocks());
1595 Объявляет — size_type bsize(b.num_blocks());
1596 Вызывает assert(asize == 3)
1597 Вызывает assert(bsize == 4)
1599 Если (!bsize)
1601   Возвращает false
1603 Иначе
1603   Если (!asize)
1605     Возвращает true
1607   Иначе
1610     Объявляет — size_type leqsize(std::min BOOST_PREVENT_MACRO_SUBSTITUTION(asize,bsize));
1611     Вызывает assert(leqsize == 3)
1619     Цикл — for (size_type ii = 0; ii < leqsize; ++ii,--asize,--bsize)
1621       Объявляет — size_type i = asize-1;
1622       Объявляет — size_type j = bsize-1;
1623       Если (a.m_bits[i] < b.m_bits[j])
1624         Возвращает true
1625       Иначе
1625         Если (a.m_bits[i] > b.m_bits[j])
1626           Возвращает false
1628     Возвращает (a.num_blocks() < b.num_blocks())
```

<a id="sym-1637994"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1633 · function

```
bool boost::operator <=(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

AST · строки 1633–1637

```
1636 Возвращает !(a > b)
```

<a id="sym-1637995"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1640 · function

```
bool boost::operator >(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 1640–1644

```
1643 Возвращает b < a
```

<a id="sym-1637996"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1647 · function

```
bool boost::operator >=(const dynamic_bitset<Block,Allocator> & a,const dynamic_bitset<Block,Allocator> & b)
```

AST · строки 1647–1651

```
1650 Возвращает !(a < b)
```

<a id="sym-1637997"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1657 · function

```
std::size_t boost::hash_value(const dynamic_bitset<Block,Allocator> & a)
```

AST · строки 1657–1662

```
1659 Объявляет — std::size_t res = hash_value(a.m_num_bits);
1660 Вызывает boost::hash_combine(res, a.m_bits)
1661 Возвращает res
```

<a id="sym-1637998"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1670 · function

```
std::ostream & boost::operator <<(std::ostream & os,const dynamic_bitset<Block,Alloc> & b)
```

AST · строки 1670–1734

```
1677 Объявляет — using namespace std;
1679 Объявляет — const ios::iostate ok = ios::goodbit;
1680 Объявляет — ios::iostate err = ok;
1682 Если (os.opfx())
1685   Операция — typedef typename dynamic_bitset<Block, Alloc>::size_type bitsetsize_type;
1687   Объявляет — const bitsetsize_type sz = b.size();
1688   Объявляет — std::streambuf * buf = os.rdbuf();
1689   Объявляет — size_t npad = os.width() <= 0 // careful: os.width() is signed (and can be < 0) || (bitsetsize_type) os.width() <= sz? 0 : os.width() - sz;
1692   Объявляет — const char fill_char = os.fill();
1693   Объявляет — const ios::fmtflags adjustfield = os.flags() & ios::adjustfield;
1696   Если (adjustfield != ios::left)
1697     Цикл — for (; 0 < npad; --npad)
1698       Если (fill_char != buf->sputc(fill_char))
1699         Обновляет err операцией |= с ios::failbit
1700         Выходит из ближайшего цикла или switch — break;
1704   Если (err == ok)
1706     Цикл — for (bitsetsize_type i = b.size(); 0 < i; --i)
1707       Объявляет — const char dig = b.test(i-1)? '1' : '0';
1708       Если (EOF == buf->sputc(dig))
1709         Обновляет err операцией |= с ios::failbit
1710         Выходит из ближайшего цикла или switch — break;
1715   Если (err == ok)
1717     Цикл — for (; 0 < npad; --npad)
1718       Если (fill_char != buf->sputc(fill_char))
1719         Обновляет err операцией |= с ios::failbit
1720         Выходит из ближайшего цикла или switch — break;
1725   Вызывает os.osfx()
1726   Вызывает os.width(0)
1730 Если (err != ok)
1731   Вызывает os.setstate(err)
1732 Возвращает os
```

<a id="sym-1637999"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1739 · function

```
std::basic_ostream<Ch,Tr> & boost::operator <<(std::basic_ostream<Ch,Tr> & os,const dynamic_bitset<Block,Alloc> & b)
```

AST с фрагментами · строки 1739–1816

```
1743 Объявляет — using namespace std;
1745 Объявляет — const ios_base::iostate ok = ios_base::goodbit;
1746 Объявляет — ios_base::iostate err = ok;
1748 Объявляет — typename basic_ostream<Ch, Tr>::sentry cerberos(os);
1749 Если (cerberos)
1751   Вызывает BOOST_DYNAMIC_BITSET_CTYPE_FACET(Ch, fac, os.getloc())
1752   Объявляет — const Ch zero = BOOST_DYNAMIC_BITSET_WIDEN_CHAR(fac, '0');
1753   Объявляет — const Ch one = BOOST_DYNAMIC_BITSET_WIDEN_CHAR(fac, '1');
1755   Операция — BOOST_TRY { typedef typename dynamic_bitset<Block, Alloc>::size_type bitset_size_type; typedef basic_streambuf<Ch, Tr> buffer_type
1760   Объявляет — buffer_type * buf = os.rdbuf();
1762   Объявляет — const bitset_size_type width = (os.width() <= 0) ? 0 : static_cast<bitset_size_type>(os.width());
1763   Объявляет — streamsize npad = (width <= b.size()) ? 0 : width - b.size();
1765   Объявляет — const Ch fill_char = os.fill();
1766   Объявляет — const ios_base::fmtflags adjustfield = os.flags() & ios_base::adjustfield;
1769   Если (adjustfield != ios_base::left)
1770     Цикл — for (; 0 < npad; --npad)
1771       Если (Tr::eq_int_type(Tr::eof(), buf->sputc(fill_char)))
1772         Обновляет err операцией |= с ios_base::failbit
1773         Выходит из ближайшего цикла или switch — break;
1777   Если (err == ok)
1779     Цикл — for (bitset_size_type i = b.size(); 0 < i; --i)
1780       Объявляет — typename buffer_type::int_type ret = buf->sputc(b.test(i-1)? one : zero);
1782       Если (Tr::eq_int_type(Tr::eof(), ret))
1783         Обновляет err операцией |= с ios_base::failbit
1784         Выходит из ближайшего цикла или switch — break;
1789   Если (err == ok)
1791     Цикл — for (; 0 < npad; --npad)
1792       Если (Tr::eq_int_type(Tr::eof(), buf->sputc(fill_char)))
1793         Обновляет err операцией |= с ios_base::failbit
1794         Выходит из ближайшего цикла или switch — break;
1800   Вызывает os.width(0)
1802 Вложенное определение — BOOST_CATCH (...) { // see std 27.6.1.1/4
1804 Вложенное определение — BOOST_CATCH (...) { rethrow = true; }
1804 Объявляет — BOOST_CATCH_END if (rethrow)
1807 Операция — BOOST_RETHROW
```

<a id="sym-1638000"></a>

## boost::pseudo_sentry::pseudo_sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1828 · function

```
boost::pseudo_sentry::pseudo_sentry(std::istream & r)
```

AST · строки 1828–1828

```
1828 Инициализирует — : m_r(r), m_ok(r.ipfx(0))
1828 Пустое тело функции.
```

