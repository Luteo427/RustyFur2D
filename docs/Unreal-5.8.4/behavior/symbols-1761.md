# Записи 1760001–1761000

[По модулям](README.md) · [Предыдущий том](symbols-1760.md) · [Следующий том](symbols-1762.md)

<a id="sym-1760001"></a>

## boost::tuples::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 163 · function

```
bool boost::tuples::operator >=(const cons<T1,T2> & lhs,const cons<S1,S2> & rhs)
```

AST · строки 163–169

```
166 Вызывает BOOST_STATIC_ASSERT(length<T2>::value == length<S2>::value)
168 Возвращает detail::gte(lhs, rhs)
```

<a id="sym-1760002"></a>

## boost::tuples::detail::format_info::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 49 · prototype

```
boost::tuples::detail::format_info::BOOST_STATIC_CONSTANT(int,number_of_manipulators=delimiter+1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760003"></a>

## boost::tuples::detail::format_info::get_stream_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 52 · function

```
int boost::tuples::detail::format_info::get_stream_index(int m)
```

AST · строки 52–58

```
54 Объявляет — static const int stream_index[number_of_manipulators] = { std::ios::xalloc(), std::ios::xalloc(), std::ios::xalloc() };
57 Возвращает stream_index[m]
```

<a id="sym-1760004"></a>

## boost::tuples::detail::format_info::format_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 60 · prototype

```
boost::tuples::detail::format_info::format_info(const format_info &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760005"></a>

## boost::tuples::detail::format_info::format_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 61 · prototype

```
boost::tuples::detail::format_info::format_info()
```

Реализация для этой записи пока не установлена.

<a id="sym-1760006"></a>

## boost::tuples::detail::format_info::get_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 67 · function

```
CharType boost::tuples::detail::format_info::get_manipulator(std::basic_ios<CharType,CharTrait> & i,manipulator_type m)
```

AST · строки 67–83

```
73 Объявляет — CharType c = static_cast<CharType>(i.iword(get_stream_index(m)) );
75 Если (!c)
76   Выбор ветви — switch(m)
77     Ветка detail::format_info::open
77       Записывает в c значение i.widen('(')
77       Выходит из ближайшего цикла или switch — break;
78     Ветка detail::format_info::close
78       Записывает в c значение i.widen(')')
78       Выходит из ближайшего цикла или switch — break;
79     Ветка detail::format_info::delimiter
79       Записывает в c значение i.widen(' ')
79       Выходит из ближайшего цикла или switch — break;
82 Возвращает c
```

<a id="sym-1760007"></a>

## boost::tuples::detail::format_info::set_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 87 · function

```
void boost::tuples::detail::format_info::set_manipulator(std::basic_ios<CharType,CharTrait> & i,manipulator_type m,CharType c)
```

AST · строки 87–94

```
93 Записывает в i.iword(get_stream_index(m)) значение static_cast<long>(c)
```

<a id="sym-1760008"></a>

## boost::tuples::tuple_manipulator::tuple_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 104 · function

```
boost::tuples::tuple_manipulator::tuple_manipulator(detail::format_info::manipulator_type m,CharType c=CharType ())
```

AST · строки 104–106

```
106 Инициализирует — : mt(m), f_c(c)
106 Пустое тело функции.
```

<a id="sym-1760009"></a>

## boost::tuples::tuple_manipulator::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 109 · function

```
void boost::tuples::tuple_manipulator::set(std::basic_ios<CharType,CharTrait> & io) const
```

Передаёт управление detail::format_info::set_manipulator с аргументами io, mt, f_c. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает detail::format_info::set_manipulator(io, mt, f_c)
```

<a id="sym-1760010"></a>

## boost::tuples::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 117 · function

```
std::basic_ostream<CharType,CharTrait> & boost::tuples::operator <<(std::basic_ostream<CharType,CharTrait> & o,const tuple_manipulator<CharType> & m)
```

AST · строки 117–120

```
118 Вызывает m.set(o)
119 Возвращает o
```

<a id="sym-1760011"></a>

## boost::tuples::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 124 · function

```
std::basic_istream<CharType,CharTrait> & boost::tuples::operator >>(std::basic_istream<CharType,CharTrait> & i,const tuple_manipulator<CharType> & m)
```

AST · строки 124–127

```
125 Вызывает m.set(i)
126 Возвращает i
```

<a id="sym-1760012"></a>

## boost::tuples::set_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 131 · function

```
tuple_manipulator<CharType> boost::tuples::set_open(const CharType c)
```

AST · строки 131–133

```
132 Возвращает tuple_manipulator<CharType>(detail::format_info::open, c)
```

<a id="sym-1760013"></a>

## boost::tuples::set_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 136 · function

```
tuple_manipulator<CharType> boost::tuples::set_close(const CharType c)
```

AST · строки 136–138

```
137 Возвращает tuple_manipulator<CharType>(detail::format_info::close, c)
```

<a id="sym-1760014"></a>

## boost::tuples::set_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 141 · function

```
tuple_manipulator<CharType> boost::tuples::set_delimiter(const CharType c)
```

AST · строки 141–143

```
142 Возвращает tuple_manipulator<CharType>(detail::format_info::delimiter, c)
```

<a id="sym-1760015"></a>

## boost::tuples::detail::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 162 · function

```
std::basic_ostream<CharType,CharTrait> & boost::tuples::detail::print(std::basic_ostream<CharType,CharTrait> & o,const cons<T1,null_type> & t)
```

AST · строки 162–164

```
163 Возвращает o << t.head
```

<a id="sym-1760016"></a>

## boost::tuples::detail::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 169 · function

```
std::basic_ostream<CharType,CharTrait> & boost::tuples::detail::print(std::basic_ostream<CharType,CharTrait> & o,const null_type &)
```

AST · строки 169–171

```
170 Возвращает o
```

<a id="sym-1760017"></a>

## boost::tuples::detail::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 175 · function

```
std::basic_ostream<CharType,CharTrait> & boost::tuples::detail::print(std::basic_ostream<CharType,CharTrait> & o,const cons<T1,T2> & t)
```

AST · строки 175–184

```
177 Объявляет — const CharType d = format_info::get_manipulator(o, format_info::delimiter);
179 Операция — o << t.head
181 Операция — o << d
183 Возвращает print(o, t.tail)
```

<a id="sym-1760018"></a>

## boost::tuples::detail::handle_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 187 · function

```
bool boost::tuples::detail::handle_width(std::basic_ostream<CharT,Traits> & o,const T & t)
```

AST · строки 187–201

```
188 Объявляет — std::streamsize width = o.width();
189 Если (width == 0)
189   Возвращает false
191 Объявляет — std::basic_ostringstream<CharT, Traits> ss;
193 Вызывает ss.copyfmt(o)
194 Вызывает ss.tie(0)
195 Вызывает ss.width(0)
197 Операция — ss << t
198 Операция — o << ss.str()
200 Возвращает true
```

<a id="sym-1760019"></a>

## boost::tuples::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 209 · function

```
std::basic_ostream<CharType,CharTrait> & boost::tuples::operator <<(std::basic_ostream<CharType,CharTrait> & o,const null_type & t)
```

AST · строки 209–223

```
211 Если (!o.good() )
211   Возвращает o
212 Если (detail::handle_width(o, t))
212   Возвращает o
214 Объявляет — const CharType l = detail::format_info::get_manipulator(o, detail::format_info::open);
216 Объявляет — const CharType r = detail::format_info::get_manipulator(o, detail::format_info::close);
219 Операция — o << l
220 Операция — o << r
222 Возвращает o
```

<a id="sym-1760020"></a>

## boost::tuples::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 227 · function

```
std::basic_ostream<CharType,CharTrait> & boost::tuples::operator <<(std::basic_ostream<CharType,CharTrait> & o,const cons<T1,T2> & t)
```

AST · строки 227–244

```
229 Если (!o.good() )
229   Возвращает o
230 Если (detail::handle_width(o, t))
230   Возвращает o
232 Объявляет — const CharType l = detail::format_info::get_manipulator(o, detail::format_info::open);
234 Объявляет — const CharType r = detail::format_info::get_manipulator(o, detail::format_info::close);
237 Операция — o << l
239 Вызывает detail::print(o, t)
241 Операция — o << r
243 Возвращает o
```

<a id="sym-1760021"></a>

## boost::tuples::detail::extract_and_check_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 255 · function

```
std::basic_istream<CharType,CharTrait> & boost::tuples::detail::extract_and_check_delimiter(std::basic_istream<CharType,CharTrait> & is,format_info::manipulator_type del)
```

AST · строки 255–279

```
258 Объявляет — const CharType d = format_info::get_manipulator(is, del);
260 Ветка препроцессора — #if defined (BOOST_NO_STD_LOCALE)
261   Объявляет — const bool is_delimiter = !isspace(d);
262   Ветка препроцессора — #elif defined ( BOOST_BORLANDC )
263     Объявляет — const bool is_delimiter = !std::use_facet< std::ctype< CharType > > (is.getloc() ).is( std::ctype_base::space, d);
265     Ветка препроцессора — #else
266       Объявляет — const bool is_delimiter = (!std::isspace(d, is.getloc()) );
269 Объявляет — CharType c;
270 Если (is_delimiter)
271   Операция — is >> c
272   Если (is.good() && c!=d)
273     Вызывает is.setstate(std::ios::failbit)
275 Иначе
276   Операция — is >> std::ws
278 Возвращает is
```

<a id="sym-1760022"></a>

## boost::tuples::detail::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 284 · function

```
std::basic_istream<CharType,CharTrait> & boost::tuples::detail::read(std::basic_istream<CharType,CharTrait> & is,cons<T1,null_type> & t1)
```

AST · строки 284–289

```
286 Если (!is.good())
286   Возвращает is
288 Возвращает is >> t1.head
```

<a id="sym-1760023"></a>

## boost::tuples::detail::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 293 · function

```
std::basic_istream<CharType,CharTrait> & boost::tuples::detail::read(std::basic_istream<CharType,CharTrait> & is,cons<T1,T2> & t1)
```

AST · строки 293–303

```
295 Если (!is.good())
295   Возвращает is
297 Операция — is >> t1.head
300 Вызывает extract_and_check_delimiter(is, format_info::delimiter)
302 Возвращает read(is, t1.tail)
```

<a id="sym-1760024"></a>

## boost::tuples::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 310 · function

```
std::basic_istream<CharType,CharTrait> & boost::tuples::operator >>(std::basic_istream<CharType,CharTrait> & is,null_type &)
```

AST · строки 310–318

```
312 Если (!is.good() )
312   Возвращает is
314 Вызывает detail::extract_and_check_delimiter(is, detail::format_info::open)
315 Вызывает detail::extract_and_check_delimiter(is, detail::format_info::close)
317 Возвращает is
```

<a id="sym-1760025"></a>

## boost::tuples::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_io.hpp, строка 322 · function

```
std::basic_istream<CharType,CharTrait> & boost::tuples::operator >>(std::basic_istream<CharType,CharTrait> & is,cons<T1,T2> & t1)
```

AST · строки 322–333

```
324 Если (!is.good() )
324   Возвращает is
326 Вызывает detail::extract_and_check_delimiter(is, detail::format_info::open)
328 Вызывает detail::read(is, t1)
330 Вызывает detail::extract_and_check_delimiter(is, detail::format_info::close)
332 Возвращает is
```

<a id="sym-1760026"></a>

## boost::type_erasure::detail::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 146 · function

```
T boost::type_erasure::detail::make(T *)
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает T()
```

<a id="sym-1760027"></a>

## boost::type_erasure::detail::check_overload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 156 · prototype

```
yes boost::type_erasure::detail::check_overload(const Op *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760028"></a>

## boost::type_erasure::detail::check_overload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 157 · prototype

```
no boost::type_erasure::detail::check_overload(const void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760029"></a>

## boost::type_erasure::detail::make_fallback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 164 · function

```
fallback boost::type_erasure::detail::make_fallback(T &&,boost::mpl::false_)
```

Возвращает результат fallback без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает fallback()
```

<a id="sym-1760030"></a>

## boost::type_erasure::detail::make_fallback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 170 · function

```
T && boost::type_erasure::detail::make_fallback(T && arg,boost::mpl::true_)
```

Границы Ctags · строки 170–173

```
172 Возвращает std::forward<T>(arg)
```

<a id="sym-1760031"></a>

## boost::type_erasure::detail::make_fallback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 178 · function

```
fallback boost::type_erasure::detail::make_fallback(const T &,boost::mpl::false_)
```

Возвращает результат fallback без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает fallback()
```

<a id="sym-1760032"></a>

## boost::type_erasure::detail::make_fallback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 184 · function

```
const T & boost::type_erasure::detail::make_fallback(const T & arg,boost::mpl::true_)
```

Границы Ctags · строки 184–187

```
186 Возвращает arg
```

<a id="sym-1760033"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 318 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control()
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760034"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 319 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control(any_constructor_control &)
```

Явное объявление · строки 319–319

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760035"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 320 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control(any_constructor_control &&)
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760036"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 321 · function

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control const & other)
```

Границы Ctags · строки 321–321

```
321 Записывает в static_cast<Base&>(*this) значение static_cast<Base const&>(other)
321 Возвращает *this
```

<a id="sym-1760037"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 322 · function

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control & other)
```

Границы Ctags · строки 322–322

```
322 Записывает в static_cast<Base&>(*this) значение static_cast<Base&>(other)
322 Возвращает *this
```

<a id="sym-1760038"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 323 · prototype

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control &&)
```

Явное объявление · строки 323–323

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1760039"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 337 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control()
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760040"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 338 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control(any_constructor_control &)
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760041"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 339 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control(any_constructor_control &&)
```

Явное объявление · строки 339–339

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1760042"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 340 · function

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control const & other)
```

Границы Ctags · строки 340–340

```
340 Записывает в static_cast<Base&>(*this) значение static_cast<Base const&>(other)
340 Возвращает *this
```

<a id="sym-1760043"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 341 · function

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control & other)
```

Границы Ctags · строки 341–341

```
341 Записывает в static_cast<Base&>(*this) значение static_cast<Base&>(other)
341 Возвращает *this
```

<a id="sym-1760044"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 342 · prototype

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control &&)
```

Явное объявление · строки 342–342

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1760045"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 356 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control()
```

Явное объявление · строки 356–356

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760046"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 357 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control(any_constructor_control const &)
```

Явное объявление · строки 357–357

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1760047"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 358 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control(any_constructor_control &&)
```

Явное объявление · строки 358–358

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760048"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 359 · function

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control const & other)
```

Границы Ctags · строки 359–359

```
359 Записывает в static_cast<Base&>(*this) значение static_cast<Base const&>(other)
359 Возвращает *this
```

<a id="sym-1760049"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 360 · function

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control & other)
```

Границы Ctags · строки 360–360

```
360 Записывает в static_cast<Base&>(*this) значение static_cast<Base&>(other)
360 Возвращает *this
```

<a id="sym-1760050"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 361 · prototype

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control &&)
```

Явное объявление · строки 361–361

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1760051"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 375 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control()
```

Явное объявление · строки 375–375

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760052"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 376 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control(any_constructor_control const &)
```

Явное объявление · строки 376–376

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1760053"></a>

## boost::type_erasure::any_constructor_control::any_constructor_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 377 · prototype

```
boost::type_erasure::any_constructor_control::any_constructor_control(any_constructor_control &&)
```

Явное объявление · строки 377–377

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1760054"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 378 · function

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control const & other)
```

Границы Ctags · строки 378–378

```
378 Записывает в static_cast<Base&>(*this) значение static_cast<Base const&>(other)
378 Возвращает *this
```

<a id="sym-1760055"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 379 · function

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control & other)
```

Границы Ctags · строки 379–379

```
379 Записывает в static_cast<Base&>(*this) значение static_cast<Base&>(other)
379 Возвращает *this
```

<a id="sym-1760056"></a>

## boost::type_erasure::any_constructor_control::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 380 · prototype

```
any_constructor_control & boost::type_erasure::any_constructor_control::operator =(any_constructor_control &&)
```

Явное объявление · строки 380–380

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1760057"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 398 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(const::boost::type_erasure::detail::storage & data_arg,const _boost_type_erasure_table_type & table_arg)
```

AST · строки 398–401

```
399 Инициализирует — : _boost_type_erasure_table(table_arg), _boost_type_erasure_data(data_arg)
401 Пустое тело функции.
```

<a id="sym-1760058"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 402 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(::boost::type_erasure::detail::storage && data_arg,const _boost_type_erasure_table_type & table_arg)
```

AST · строки 402–405

```
403 Инициализирует — : _boost_type_erasure_table(table_arg), _boost_type_erasure_data(data_arg)
405 Пустое тело функции.
```

<a id="sym-1760059"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 407 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl()
```

AST · строки 407–411

```
409 Вызывает BOOST_MPL_ASSERT((::boost::type_erasure::is_relaxed<Concept>))
410 Записывает в _boost_type_erasure_data.data значение 0
```

<a id="sym-1760060"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 420 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(U && data_arg)
```

AST · строки 420–428

```
421 Инициализирует — : _boost_type_erasure_table(( BOOST_TYPE_ERASURE_INSTANTIATE1(Concept, T, ::boost::decay_t<U>), ::boost::type_erasure::make_binding< ::boost::mpl::map1< ::boost::mpl::pair<T, ::boost::decay_t<U> > > >() )), _boost_type_erasure_data(std::forward<U>(data_arg))
428 Пустое тело функции.
```

<a id="sym-1760061"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 436 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(U && data_arg,const static_binding<Map> & b)
```

AST · строки 436–445

```
437 Инициализирует — : _boost_type_erasure_table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), b )), _boost_type_erasure_data(std::forward<U>(data_arg))
443 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, ::boost::decay_t<U> >))
```

<a id="sym-1760062"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 460 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(U && other)
```

AST · строки 460–482

```
461 Инициализирует — : _boost_type_erasure_table( ::boost::type_erasure::detail::access::table(other), typename ::boost::mpl::if_c< ::boost::is_same<T, ::boost::type_erasure::detail::safe_placeholder_t<U> >::value, #ifndef BOOST_TYPE_ERASURE_USE_MP11 ::boost::type_erasure::detail::substitution_map< ::boost::mpl::map0<> >, #else ::boost::type_erasure::detail::make_identity_placeholder_map<Concept>, #endif ::boost::mpl::map1< ::boost::mpl::pair< T, ::boost::type_erasure::detail::safe_placeholder_t<U> > > >::type() ), _boost_type_erasure_data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? other._boost_type_erasure_deduce_constructor(std::forward<U>(other)) : 0 ), std::forward<U>(other)) )
482 Пустое тело функции.
```

<a id="sym-1760063"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 488 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(U && other,const binding<Concept> & binding_arg)
```

AST · строки 488–495

```
489 Инициализирует — : _boost_type_erasure_table(binding_arg), _boost_type_erasure_data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? other._boost_type_erasure_deduce_constructor(std::forward<U>(other)) : 0 ), std::forward<U>(other)) )
495 Пустое тело функции.
```

<a id="sym-1760064"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 504 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(U && other,const static_binding<Map> & binding_arg)
```

AST · строки 504–511

```
505 Инициализирует — : _boost_type_erasure_table(::boost::type_erasure::detail::access::table(other), binding_arg), _boost_type_erasure_data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? other._boost_type_erasure_deduce_constructor(std::forward<U>(other)) : 0 ), std::forward<U>(other)) )
511 Пустое тело функции.
```

<a id="sym-1760065"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 514 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(const any_constructor_impl & other)
```

AST · строки 514–524

```
515 Инициализирует — : _boost_type_erasure_table( ::boost::type_erasure::detail::access::table(other) ), _boost_type_erasure_data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? other._boost_type_erasure_deduce_constructor( static_cast<typename _boost_type_erasure_base::_boost_type_erasure_derived_type const&>(other)) : 0 ), other) )
524 Пустое тело функции.
```

<a id="sym-1760066"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 525 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(any_constructor_impl & other)
```

AST · строки 525–535

```
526 Инициализирует — : _boost_type_erasure_table( ::boost::type_erasure::detail::access::table(other) ), _boost_type_erasure_data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? other._boost_type_erasure_deduce_constructor( static_cast<typename _boost_type_erasure_base::_boost_type_erasure_derived_type &>(other)) : 0 ), other) )
535 Пустое тело функции.
```

<a id="sym-1760067"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 536 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(any_constructor_impl && other)
```

AST · строки 536–546

```
537 Инициализирует — : _boost_type_erasure_table( ::boost::type_erasure::detail::access::table(other) ), _boost_type_erasure_data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? other._boost_type_erasure_deduce_constructor( static_cast<typename _boost_type_erasure_base::_boost_type_erasure_derived_type &&>(other)) : 0 ), std::move(other)) )
546 Пустое тело функции.
```

<a id="sym-1760068"></a>

## boost::type_erasure::any_constructor_impl::_boost_type_erasure_extract_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 549 · function

```
const _boost_type_erasure_table_type & boost::type_erasure::any_constructor_impl::_boost_type_erasure_extract_table(::boost::type_erasure::constructible<R (A...)> *,U &&...u)
```

Границы Ctags · строки 549–554

```
553 Возвращает *::boost::type_erasure::detail::extract_table(static_cast<void(*)(A...)>(0), u...)
```

<a id="sym-1760069"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 561 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(U &&...u)
```

AST · строки 561–576

```
562 Инициализирует — : _boost_type_erasure_table( _boost_type_erasure_extract_table( false? this->_boost_type_erasure_deduce_constructor(std::forward<U>(u)...) : 0, std::forward<U>(u)... ) ), _boost_type_erasure_data( ::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(std::forward<U>(u)...) : 0 ), std::forward<U>(u)... ) )
576 Пустое тело функции.
```

<a id="sym-1760070"></a>

## boost::type_erasure::any_constructor_impl::any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 582 · function

```
boost::type_erasure::any_constructor_impl::any_constructor_impl(const binding<Concept> & binding_arg,U &&...u)
```

AST · строки 582–593

```
583 Инициализирует — : _boost_type_erasure_table(binding_arg), _boost_type_erasure_data( ::boost::type_erasure::call( binding_arg, ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(std::forward<U>(u)...) : 0 ), std::forward<U>(u)... ) )
593 Пустое тело функции.
```

<a id="sym-1760071"></a>

## boost::type_erasure::any_constructor_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 598 · function

```
any_constructor_impl & boost::type_erasure::any_constructor_impl::operator =(const any_constructor_impl & other)
```

Границы Ctags · строки 598–603

```
600 Вызывает static_cast<typename _boost_type_erasure_base::_boost_type_erasure_derived_type*>(this)->_boost_type_erasure_resolve_assign( static_cast<const typename _boost_type_erasure_base::_boost_type_erasure_derived_type&>(other))
602 Возвращает *this
```

<a id="sym-1760072"></a>

## boost::type_erasure::any_constructor_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 605 · function

```
any_constructor_impl & boost::type_erasure::any_constructor_impl::operator =(any_constructor_impl & other)
```

Границы Ctags · строки 605–610

```
607 Вызывает static_cast<typename _boost_type_erasure_base::_boost_type_erasure_derived_type*>(this)->_boost_type_erasure_resolve_assign( static_cast<typename _boost_type_erasure_base::_boost_type_erasure_derived_type&>(other))
609 Возвращает *this
```

<a id="sym-1760073"></a>

## boost::type_erasure::any_constructor_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 612 · function

```
any_constructor_impl & boost::type_erasure::any_constructor_impl::operator =(any_constructor_impl && other)
```

Границы Ctags · строки 612–617

```
614 Вызывает static_cast<typename _boost_type_erasure_base::_boost_type_erasure_derived_type*>(this)->_boost_type_erasure_resolve_assign( static_cast<typename _boost_type_erasure_base::_boost_type_erasure_derived_type&&>(other))
616 Возвращает *this
```

<a id="sym-1760074"></a>

## boost::type_erasure::any_constructor_impl::~any_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 619 · function

```
boost::type_erasure::any_constructor_impl::~any_constructor_impl()
```

AST · строки 619–624

```
621 Вызывает _boost_type_erasure_table.template find< ::boost::type_erasure::destructible<T> >()(_boost_type_erasure_data)
```

<a id="sym-1760075"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 698 · function

```
boost::type_erasure::any::any(const::boost::type_erasure::detail::storage & data_arg,const table_type & table_arg)
```

AST · строки 698–701

```
699 Инициализирует — : table(table_arg), data(data_arg)
701 Пустое тело функции.
```

<a id="sym-1760076"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 704 · function

```
boost::type_erasure::any::any(::boost::type_erasure::detail::storage && data_arg,const table_type & table_arg)
```

AST · строки 704–707

```
705 Инициализирует — : table(table_arg), data(data_arg)
707 Пустое тело функции.
```

<a id="sym-1760077"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 728 · function

```
boost::type_erasure::any::any()
```

AST · строки 728–732

```
730 Вызывает BOOST_MPL_ASSERT((::boost::type_erasure::is_relaxed<Concept>))
731 Записывает в data.data значение 0
```

<a id="sym-1760078"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 737 · function

```
boost::type_erasure::any::any(const U & data_arg)
```

AST · строки 737–745

```
738 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE1(Concept, T, U), ::boost::type_erasure::make_binding< ::boost::mpl::map1< ::boost::mpl::pair<T, U> > >() )), data(data_arg)
745 Пустое тело функции.
```

<a id="sym-1760079"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 747 · function

```
boost::type_erasure::any::any(const U & data_arg,const static_binding<Map> & binding_arg)
```

AST · строки 747–756

```
748 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(data_arg)
754 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U>))
```

<a id="sym-1760080"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 778 · function

```
boost::type_erasure::any::any(U && data_arg)
```

AST · строки 778–786

```
779 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE1(Concept, T, typename ::boost::remove_cv<typename ::boost::remove_reference<U>::type>::type), ::boost::type_erasure::make_binding< ::boost::mpl::map1< ::boost::mpl::pair<T, typename ::boost::remove_cv<typename ::boost::remove_reference<U>::type>::type> > >() )), data(std::forward<U>(data_arg))
786 Пустое тело функции.
```

<a id="sym-1760081"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 807 · function

```
boost::type_erasure::any::any(U && data_arg,const static_binding<Map> & binding_arg)
```

AST · строки 807–816

```
808 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(std::forward<U>(data_arg))
814 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, typename ::boost::remove_cv<typename ::boost::remove_reference<U>::type>::type>))
```

<a id="sym-1760082"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 823 · function

```
boost::type_erasure::any::any(U * data_arg)
```

AST · строки 823–831

```
824 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE1(Concept, T, U*), ::boost::type_erasure::make_binding< ::boost::mpl::map1< ::boost::mpl::pair<T, U*> > >() )), data(data_arg)
831 Пустое тело функции.
```

<a id="sym-1760083"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 834 · function

```
boost::type_erasure::any::any(U * data_arg,const static_binding<Map> & binding_arg)
```

AST · строки 834–843

```
835 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(data_arg)
841 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U*>))
```

<a id="sym-1760084"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 855 · function

```
boost::type_erasure::any::any(const any & other)
```

AST · строки 855–858

```
856 Инициализирует — : table(other.table), data(::boost::type_erasure::call(constructible<T(const T&)>(), other))
858 Пустое тело функции.
```

<a id="sym-1760085"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 875 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other)
```

AST · строки 875–894

```
876 Инициализирует — : table( ::boost::type_erasure::detail::access::table(other), ::boost::mpl::map1< ::boost::mpl::pair< T, typename ::boost::remove_const< typename ::boost::remove_reference<Tag2>::type >::type > >() ), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
894 Пустое тело функции.
```

<a id="sym-1760086"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 914 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other,const static_binding<Map> & binding_arg)
```

AST · строки 914–923

```
915 Инициализирует — : table(::boost::type_erasure::detail::access::table(other), binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
923 Пустое тело функции.
```

<a id="sym-1760087"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 943 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other,const binding<Concept> & binding_arg)
```

AST · строки 943–952

```
944 Инициализирует — : table(binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
952 Пустое тело функции.
```

<a id="sym-1760088"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 976 · prototype

```
boost::type_erasure::any::any(U &&...arg)
```

Комментарий исходника

```
Calls a constructor of the contained type.  The bindings
will be deduced from the arguments.

\param arg The arguments to be passed to the underlying constructor.

\pre @c Concept must contain an instance of @ref constructible which
     can be called with these arguments.
\pre At least one of the arguments must by an @ref any with the
     same @c Concept as this.
\pre The bindings of all the arguments that are @ref any's, must
     be the same.

\throws std::bad_alloc or whatever that the
        constructor of the contained type throws.

\note This constructor is never chosen if any other constructor
      can be called instead.
```

<a id="sym-1760089"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 994 · function

```
boost::type_erasure::any::any(const binding<Concept> & binding_arg,U &&...arg)
```

AST · строки 994–1001

```
995 Инициализирует — : table(binding_arg), data( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(arg...) : 0 )(arg...) )
1001 Пустое тело функции.
```

<a id="sym-1760090"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1005 · function

```
boost::type_erasure::any::any(any && other)
```

AST · строки 1005–1012

```
1006 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(std::move(other)) : 0 ), std::move(other)) )
1012 Пустое тело функции.
```

<a id="sym-1760091"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1013 · function

```
boost::type_erasure::any::any(any & other)
```

AST · строки 1013–1020

```
1014 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1020 Пустое тело функции.
```

<a id="sym-1760092"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1022 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other)
```

AST · строки 1022–1039

```
1023 Инициализирует — : table( ::boost::type_erasure::detail::access::table(other), ::boost::mpl::map1< ::boost::mpl::pair< T, typename ::boost::remove_const< typename ::boost::remove_reference<Tag2>::type >::type > >() ), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? other._boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1039 Пустое тело функции.
```

<a id="sym-1760093"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1041 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other)
```

AST · строки 1041–1058

```
1042 Инициализирует — : table( ::boost::type_erasure::detail::access::table(other), ::boost::mpl::map1< ::boost::mpl::pair< T, typename ::boost::remove_const< typename ::boost::remove_reference<Tag2>::type >::type > >() ), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? other._boost_type_erasure_deduce_constructor(std::move(other)) : 0 ), std::move(other)) )
1058 Пустое тело функции.
```

<a id="sym-1760094"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1061 · function

```
boost::type_erasure::any::any(const any<Concept,T &> & other)
```

AST · строки 1061–1068

```
1062 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1068 Пустое тело функции.
```

<a id="sym-1760095"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1069 · function

```
boost::type_erasure::any::any(any<Concept,T &> & other)
```

AST · строки 1069–1076

```
1070 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1076 Пустое тело функции.
```

<a id="sym-1760096"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1078 · function

```
boost::type_erasure::any::any(any<Concept,T &> && other)
```

AST · строки 1078–1085

```
1079 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1085 Пустое тело функции.
```

<a id="sym-1760097"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1087 · function

```
boost::type_erasure::any::any(const any<Concept,const T &> & other)
```

AST · строки 1087–1094

```
1088 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1094 Пустое тело функции.
```

<a id="sym-1760098"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1095 · function

```
boost::type_erasure::any::any(any<Concept,const T &> & other)
```

AST · строки 1095–1102

```
1096 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1102 Пустое тело функции.
```

<a id="sym-1760099"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1104 · function

```
boost::type_erasure::any::any(any<Concept,const T &> && other)
```

AST · строки 1104–1111

```
1105 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1111 Пустое тело функции.
```

<a id="sym-1760100"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1116 · function

```
boost::type_erasure::any::any(U * data_arg,static_binding<Map> & binding_arg)
```

AST · строки 1116–1125

```
1117 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(data_arg)
1123 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U*>))
```

<a id="sym-1760101"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1128 · function

```
boost::type_erasure::any::any(U & data_arg,static_binding<Map> & binding_arg)
```

AST · строки 1128–1137

```
1129 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(data_arg)
1135 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U>))
```

<a id="sym-1760102"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1139 · function

```
boost::type_erasure::any::any(const U & data_arg,static_binding<Map> & binding_arg)
```

AST · строки 1139–1148

```
1140 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(data_arg)
1146 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U>))
```

<a id="sym-1760103"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1150 · function

```
boost::type_erasure::any::any(U & data_arg,const static_binding<Map> & binding_arg)
```

AST · строки 1150–1159

```
1151 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(data_arg)
1157 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U>))
```

<a id="sym-1760104"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1163 · function

```
boost::type_erasure::any::any(U * data_arg,static_binding<Map> && binding_arg)
```

AST · строки 1163–1172

```
1164 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(data_arg)
1170 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U*>))
```

<a id="sym-1760105"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1174 · function

```
boost::type_erasure::any::any(U && data_arg,static_binding<Map> & binding_arg)
```

AST · строки 1174–1183

```
1175 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(data_arg)
1181 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, typename ::boost::remove_cv<typename ::boost::remove_reference<U>::type>::type>))
```

<a id="sym-1760106"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1185 · function

```
boost::type_erasure::any::any(U && data_arg,static_binding<Map> && binding_arg)
```

AST · строки 1185–1194

```
1186 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg )), data(data_arg)
1192 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, typename ::boost::remove_cv<typename ::boost::remove_reference<U>::type>::type>))
```

<a id="sym-1760107"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1197 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other,static_binding<Map> & binding_arg)
```

AST · строки 1197–1206

```
1198 Инициализирует — : table(::boost::type_erasure::detail::access::table(other), binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1206 Пустое тело функции.
```

<a id="sym-1760108"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1208 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other,const static_binding<Map> & binding_arg)
```

AST · строки 1208–1217

```
1209 Инициализирует — : table(::boost::type_erasure::detail::access::table(other), binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1217 Пустое тело функции.
```

<a id="sym-1760109"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1219 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other,static_binding<Map> & binding_arg)
```

AST · строки 1219–1228

```
1220 Инициализирует — : table(::boost::type_erasure::detail::access::table(other), binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1228 Пустое тело функции.
```

<a id="sym-1760110"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1230 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other,binding<Concept> & binding_arg)
```

AST · строки 1230–1239

```
1231 Инициализирует — : table(binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1239 Пустое тело функции.
```

<a id="sym-1760111"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1241 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other,const binding<Concept> & binding_arg)
```

AST · строки 1241–1250

```
1242 Инициализирует — : table(binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1250 Пустое тело функции.
```

<a id="sym-1760112"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1252 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other,binding<Concept> & binding_arg)
```

AST · строки 1252–1261

```
1253 Инициализирует — : table(binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1261 Пустое тело функции.
```

<a id="sym-1760113"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1265 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other,static_binding<Map> && binding_arg)
```

AST · строки 1265–1274

```
1266 Инициализирует — : table(::boost::type_erasure::detail::access::table(other), binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1274 Пустое тело функции.
```

<a id="sym-1760114"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1276 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other,static_binding<Map> && binding_arg)
```

AST · строки 1276–1285

```
1277 Инициализирует — : table(::boost::type_erasure::detail::access::table(other), binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1285 Пустое тело функции.
```

<a id="sym-1760115"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1287 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other,static_binding<Map> && binding_arg)
```

AST · строки 1287–1296

```
1288 Инициализирует — : table(::boost::type_erasure::detail::access::table(other), binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), std::move(other)) )
1296 Пустое тело функции.
```

<a id="sym-1760116"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1298 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other,static_binding<Map> & binding_arg)
```

AST · строки 1298–1307

```
1299 Инициализирует — : table(::boost::type_erasure::detail::access::table(other), binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), std::move(other)) )
1307 Пустое тело функции.
```

<a id="sym-1760117"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1309 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other,const static_binding<Map> & binding_arg)
```

AST · строки 1309–1318

```
1310 Инициализирует — : table(::boost::type_erasure::detail::access::table(other), binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), std::move(other)) )
1318 Пустое тело функции.
```

<a id="sym-1760118"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1320 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other,binding<Concept> && binding_arg)
```

AST · строки 1320–1329

```
1321 Инициализирует — : table(binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1329 Пустое тело функции.
```

<a id="sym-1760119"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1331 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other,binding<Concept> && binding_arg)
```

AST · строки 1331–1340

```
1332 Инициализирует — : table(binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), other) )
1340 Пустое тело функции.
```

<a id="sym-1760120"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1342 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other,binding<Concept> && binding_arg)
```

AST · строки 1342–1351

```
1343 Инициализирует — : table(binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), std::move(other)) )
1351 Пустое тело функции.
```

<a id="sym-1760121"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1353 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other,binding<Concept> & binding_arg)
```

AST · строки 1353–1362

```
1354 Инициализирует — : table(binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), std::move(other)) )
1362 Пустое тело функции.
```

<a id="sym-1760122"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1364 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other,const binding<Concept> & binding_arg)
```

AST · строки 1364–1373

```
1365 Инициализирует — : table(binding_arg), data(::boost::type_erasure::call( constructible< typename ::boost::remove_const< typename boost::remove_reference<Tag2>::type >::type(const typename boost::remove_reference<Tag2>::type&) >(), std::move(other)) )
1373 Пустое тело функции.
```

<a id="sym-1760123"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1379 · function

```
boost::type_erasure::any::any(const any<Concept,Tag2> & other)
```

AST · строки 1379–1386

```
1380 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1386 Пустое тело функции.
```

<a id="sym-1760124"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1388 · function

```
boost::type_erasure::any::any(any<Concept,Tag2> & other)
```

AST · строки 1388–1395

```
1389 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(other) : 0 ), other) )
1395 Пустое тело функции.
```

<a id="sym-1760125"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1399 · function

```
boost::type_erasure::any::any(any<Concept,Tag2> && other)
```

AST · строки 1399–1406

```
1400 Инициализирует — : table(::boost::type_erasure::detail::access::table(other)), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(std::move(other)) : 0 ), std::move(other)) )
1406 Пустое тело функции.
```

<a id="sym-1760126"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1409 · function

```
boost::type_erasure::any::any(const binding<Concept> & binding_arg)
```

AST · строки 1409–1417

```
1410 Инициализирует — : table(binding_arg), data( ::boost::type_erasure::call( binding_arg, ::boost::type_erasure::constructible<T()>() ) )
1417 Пустое тело функции.
```

<a id="sym-1760127"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1418 · function

```
boost::type_erasure::any::any(binding<Concept> & binding_arg)
```

AST · строки 1418–1426

```
1419 Инициализирует — : table(binding_arg), data( ::boost::type_erasure::call( binding_arg, ::boost::type_erasure::constructible<T()>() ) )
1426 Пустое тело функции.
```

<a id="sym-1760128"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1430 · function

```
boost::type_erasure::any::any(binding<Concept> && binding_arg)
```

AST · строки 1430–1438

```
1431 Инициализирует — : table(binding_arg), data( ::boost::type_erasure::call( binding_arg, ::boost::type_erasure::constructible<T()>() ) )
1438 Пустое тело функции.
```

<a id="sym-1760129"></a>

## boost::type_erasure::any::_boost_type_erasure_extract_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1445 · function

```
const table_type & boost::type_erasure::any::_boost_type_erasure_extract_table(::boost::type_erasure::constructible<R (A...)> *,U &&...u)
```

Границы Ctags · строки 1445–1450

```
1449 Возвращает *::boost::type_erasure::detail::extract_table(static_cast<void(*)(A...)>(0), u...)
```

<a id="sym-1760130"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1453 · function

```
boost::type_erasure::any::any(U0 && u0,U1 && u1,U &&...u)
```

AST · строки 1453–1468

```
1454 Инициализирует — : table( _boost_type_erasure_extract_table( false? this->_boost_type_erasure_deduce_constructor(std::forward<U0>(u0), std::forward<U1>(u1), std::forward<U>(u)...) : 0, std::forward<U0>(u0), std::forward<U1>(u1), std::forward<U>(u)... ) ), data( ::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(std::forward<U0>(u0), std::forward<U1>(u1), std::forward<U>(u)...) : 0 ), std::forward<U0>(u0), std::forward<U1>(u1), std::forward<U>(u)... ) )
1468 Пустое тело функции.
```

<a id="sym-1760131"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1471 · function

```
boost::type_erasure::any::any(const binding<Concept> & binding_arg,U0 && u0,U &&...u)
```

AST · строки 1471–1482

```
1472 Инициализирует — : table(binding_arg), data( ::boost::type_erasure::call( binding_arg, ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(std::forward<U0>(u0), std::forward<U>(u)...) : 0 ), std::forward<U0>(u0), std::forward<U>(u)... ) )
1482 Пустое тело функции.
```

<a id="sym-1760132"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1486 · function

```
boost::type_erasure::any::any(binding<Concept> & binding_arg,U0 && u0,U &&...u)
```

AST · строки 1486–1497

```
1487 Инициализирует — : table(binding_arg), data( ::boost::type_erasure::call( binding_arg, ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(std::forward<U0>(u0), std::forward<U>(u)...) : 0 ), std::forward<U0>(u0), std::forward<U>(u)... ) )
1497 Пустое тело функции.
```

<a id="sym-1760133"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1499 · function

```
boost::type_erasure::any::any(binding<Concept> && binding_arg,U0 && u0,U &&...u)
```

AST · строки 1499–1510

```
1500 Инициализирует — : table(binding_arg), data( ::boost::type_erasure::call( binding_arg, ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(std::forward<U0>(u0), std::forward<U>(u)...) : 0 ), std::forward<U0>(u0), std::forward<U>(u)... ) )
1510 Пустое тело функции.
```

<a id="sym-1760134"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1521 · function

```
any & boost::type_erasure::any::operator =(const any & other)
```

Границы Ctags · строки 1521–1525

```
1523 Вызывает _boost_type_erasure_resolve_assign(other)
1524 Возвращает *this
```

<a id="sym-1760135"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1527 · function

```
any & boost::type_erasure::any::operator =(any & other)
```

Границы Ctags · строки 1527–1531

```
1529 Вызывает _boost_type_erasure_resolve_assign(other)
1530 Возвращает *this
```

<a id="sym-1760136"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1537 · function

```
any & boost::type_erasure::any::operator =(U & other)
```

Границы Ctags · строки 1537–1541

```
1539 Вызывает _boost_type_erasure_resolve_assign(other)
1540 Возвращает *this
```

<a id="sym-1760137"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1543 · function

```
any & boost::type_erasure::any::operator =(const U & other)
```

Границы Ctags · строки 1543–1547

```
1545 Вызывает _boost_type_erasure_resolve_assign(other)
1546 Возвращает *this
```

<a id="sym-1760138"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1551 · function

```
any & boost::type_erasure::any::operator =(any && other)
```

Границы Ctags · строки 1551–1555

```
1553 Вызывает _boost_type_erasure_resolve_assign(std::move(other))
1554 Возвращает *this
```

<a id="sym-1760139"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1577 · function

```
any & boost::type_erasure::any::operator =(U && other)
```

Границы Ctags · строки 1577–1581

```
1579 Вызывает _boost_type_erasure_resolve_assign(std::forward<U>(other))
1580 Возвращает *this
```

<a id="sym-1760140"></a>

## boost::type_erasure::any::~any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1588 · function

```
boost::type_erasure::any::~any()
```

AST · строки 1588–1593

```
1590 Вызывает ::boost::type_erasure::detail::access::table(*this).template find< ::boost::type_erasure::destructible<T> >()(::boost::type_erasure::detail::access::data(*this))
```

<a id="sym-1760141"></a>

## boost::type_erasure::any::operator param<Concept,T&>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1598 · function

```
boost::type_erasure::any::operator param<Concept,T&>()
```

Границы Ctags · строки 1598–1603

```
1600 Возвращает param<Concept, T&>( boost::type_erasure::detail::access::data(*this), boost::type_erasure::detail::access::table(*this))
```

<a id="sym-1760142"></a>

## boost::type_erasure::any::operator param<Concept,T&&>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1605 · function

```
boost::type_erasure::any::operator param<Concept,T&&>()
```

Границы Ctags · строки 1605–1609

```
1606 Возвращает param<Concept, T&&>( boost::type_erasure::detail::access::data(*this), boost::type_erasure::detail::access::table(*this))
```

<a id="sym-1760143"></a>

## boost::type_erasure::any::_boost_type_erasure_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1614 · function

```
void boost::type_erasure::any::_boost_type_erasure_swap(any & other)
```

AST · строки 1614–1618

```
1616 Вызывает ::std::swap(data, other.data)
1617 Вызывает ::std::swap(table, other.table)
```

<a id="sym-1760144"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1629 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign(Other && other)
```

AST · строки 1629–1648

```
1631 Вызывает _boost_type_erasure_assign_impl( std::forward<Other>(other), false? this->_boost_type_erasure_deduce_assign( ::boost::type_erasure::detail::make_fallback( std::forward<Other>(other), ::boost::mpl::bool_< sizeof( ::boost::type_erasure::detail::check_overload( ::boost::declval<any&>(). _boost_type_erasure_deduce_assign(std::forward<Other>(other)) ) ) == sizeof(::boost::type_erasure::detail::yes) >() ) ) : 0, ::boost::type_erasure::is_relaxed<Concept>() )
```

<a id="sym-1760145"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1651 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const assignable<T,U> *,::boost::mpl::false_)
```

AST · строки 1651–1657

```
1656 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, std::forward<Other>(other))
```

<a id="sym-1760146"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1660 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const assignable<T,U> *,::boost::mpl::true_)
```

AST · строки 1660–1666

```
1665 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, std::forward<Other>(other))
```

<a id="sym-1760147"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1669 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const void *,::boost::mpl::true_)
```

AST · строки 1669–1676

```
1674 Объявляет — any temp(std::forward<Other>(other));
1675 Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760148"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1680 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign(Other & other)
```

AST · строки 1680–1699

```
1682 Вызывает _boost_type_erasure_assign_impl( other, false? this->_boost_type_erasure_deduce_assign( ::boost::type_erasure::detail::make_fallback( other, ::boost::mpl::bool_< sizeof( ::boost::type_erasure::detail::check_overload( ::boost::declval<any&>(). _boost_type_erasure_deduce_assign(other) ) ) == sizeof(::boost::type_erasure::detail::yes) >() ) ) : 0, ::boost::type_erasure::is_relaxed<Concept>() )
```

<a id="sym-1760149"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1702 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const assignable<T,U> *,::boost::mpl::false_)
```

AST · строки 1702–1708

```
1707 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, other)
```

<a id="sym-1760150"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1711 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const assignable<T,U> *,::boost::mpl::true_)
```

AST · строки 1711–1717

```
1716 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, other)
```

<a id="sym-1760151"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1720 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const void *,::boost::mpl::true_)
```

AST · строки 1720–1727

```
1725 Объявляет — any temp(other);
1726 Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760152"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1731 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign(const any<Concept2,Tag2> & other)
```

Передаёт управление _boost_type_erasure_resolve_assign_any с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1731–1734

```
1733 Вызывает _boost_type_erasure_resolve_assign_any(other)
```

<a id="sym-1760153"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1737 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign(any<Concept2,Tag2> & other)
```

Передаёт управление _boost_type_erasure_resolve_assign_any с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1737–1740

```
1739 Вызывает _boost_type_erasure_resolve_assign_any(other)
```

<a id="sym-1760154"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1744 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign(any<Concept2,Tag2> && other)
```

AST · строки 1744–1747

```
1746 Вызывает _boost_type_erasure_resolve_assign_any(std::move(other))
```

<a id="sym-1760155"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1750 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign_any(Other && other)
```

AST · строки 1750–1782

```
1752 Вызывает _boost_type_erasure_assign_impl( std::forward<Other>(other), false? this->_boost_type_erasure_deduce_assign( ::boost::type_erasure::detail::make_fallback( std::forward<Other>(other), ::boost::mpl::bool_< sizeof( ::boost::type_erasure::detail::check_overload( ::boost::declval<any&>(). _boost_type_erasure_deduce_assign(std::forward<Other>(other)) ) ) == sizeof(::boost::type_erasure::detail::yes) >() ) ) : 0, false? this->_boost_type_erasure_deduce_constructor( ::boost::type_erasure::detail::make_fallback( std::forward<Other>(other), ::boost::mpl::bool_< sizeof( ::boost::type_erasure::detail::check_overload( ::boost::declval<any&>(). _boost_type_erasure_deduce_constructor(std::forward<Other>(other)) ) ) == sizeof(::boost::type_erasure::detail::yes) >() ) ) : 0, ::boost::type_erasure::is_relaxed<Concept>() )
```

<a id="sym-1760156"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1785 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const assignable<T,U> *,const void *,::boost::mpl::false_)
```

AST · строки 1785–1792

```
1791 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, std::forward<Other>(other))
```

<a id="sym-1760157"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1795 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const assignable<T,U> *,const void *,::boost::mpl::true_)
```

AST · строки 1795–1802

```
1801 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, std::forward<Other>(other))
```

<a id="sym-1760158"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1805 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const void *,const constructible<Sig> *,::boost::mpl::true_)
```

AST · строки 1805–1813

```
1811 Объявляет — any temp(std::forward<Other>(other));
1812 Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760159"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1816 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const assignable<T,U> *,const constructible<Sig> *,::boost::mpl::true_)
```

AST · строки 1816–1831

```
1822 Если (::boost::type_erasure::check_match(assignable<T, U>(), *this, other))
1824   Вызывает ::boost::type_erasure::unchecked_call(assignable<T, U>(), *this, std::forward<Other>(other))
1826 Иначе
1828   Объявляет — any temp(std::forward<Other>(other));
1829   Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760160"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1835 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign_any(Other & other)
```

AST · строки 1835–1867

```
1837 Вызывает _boost_type_erasure_assign_impl( other, false? this->_boost_type_erasure_deduce_assign( ::boost::type_erasure::detail::make_fallback( other, ::boost::mpl::bool_< sizeof( ::boost::type_erasure::detail::check_overload( ::boost::declval<any&>(). _boost_type_erasure_deduce_assign(other) ) ) == sizeof(::boost::type_erasure::detail::yes) >() ) ) : 0, false? this->_boost_type_erasure_deduce_constructor( ::boost::type_erasure::detail::make_fallback( other, ::boost::mpl::bool_< sizeof( ::boost::type_erasure::detail::check_overload( ::boost::declval<any&>(). _boost_type_erasure_deduce_constructor(other) ) ) == sizeof(::boost::type_erasure::detail::yes) >() ) ) : 0, ::boost::type_erasure::is_relaxed<Concept>() )
```

<a id="sym-1760161"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1870 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const assignable<T,U> *,const void *,::boost::mpl::false_)
```

AST · строки 1870–1877

```
1876 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, other)
```

<a id="sym-1760162"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1880 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const assignable<T,U> *,const void *,::boost::mpl::true_)
```

AST · строки 1880–1887

```
1886 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, other)
```

<a id="sym-1760163"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1890 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const void *,const constructible<Sig> *,::boost::mpl::true_)
```

AST · строки 1890–1898

```
1896 Объявляет — any temp(other);
1897 Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760164"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1901 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const assignable<T,U> *,const constructible<Sig> *,::boost::mpl::true_)
```

AST · строки 1901–1916

```
1907 Если (::boost::type_erasure::check_match(assignable<T, U>(), *this, other))
1909   Вызывает ::boost::type_erasure::unchecked_call(assignable<T, U>(), *this, other)
1911 Иначе
1913   Объявляет — any temp(other);
1914   Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760165"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1943 · function

```
boost::type_erasure::any::any(const::boost::type_erasure::detail::storage & data_arg,const table_type & table_arg)
```

AST · строки 1943–1947

```
1945 Инициализирует — : data(data_arg), table(table_arg)
1947 Пустое тело функции.
```

<a id="sym-1760166"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1959 · function

```
boost::type_erasure::any::any(U & arg,typename::boost::disable_if<::boost::mpl::or_<::boost::is_const<U>,::boost::type_erasure::detail::is_any<U>>>::type * =0)
```

Границы Ctags · строки 1959–1977

```
1976 Записывает в data.data значение ::boost::addressof(arg)
```

<a id="sym-1760167"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 1992 · function

```
boost::type_erasure::any::any(U & arg,const static_binding<Map> & binding_arg)
```

AST · строки 1992–2001

```
1993 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg ))
1998 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U>))
2000 Записывает в data.data значение ::boost::addressof(arg)
```

<a id="sym-1760168"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2009 · function

```
boost::type_erasure::any::any(const any & other)
```

AST · строки 2009–2012

```
2010 Инициализирует — : data(other.data), table(other.table)
2012 Пустое тело функции.
```

<a id="sym-1760169"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2014 · function

```
boost::type_erasure::any::any(any & other)
```

AST · строки 2014–2017

```
2015 Инициализирует — : data(other.data), table(other.table)
2017 Пустое тело функции.
```

<a id="sym-1760170"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2026 · function

```
boost::type_erasure::any::any(any<Concept,T> & other)
```

AST · строки 2026–2029

```
2027 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(::boost::type_erasure::detail::access::table(other))
2029 Пустое тело функции.
```

<a id="sym-1760171"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2043 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2 &> & other,typename::boost::disable_if<::boost::mpl::or_<::boost::is_same<Concept,Concept2>,::boost::is_const<Tag2>>>::type * =0)
```

AST · строки 2043–2062

```
2053 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table( ::boost::type_erasure::detail::access::table(other), ::boost::mpl::map1< ::boost::mpl::pair< T, Tag2 > >())
2062 Пустое тело функции.
```

<a id="sym-1760172"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2076 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other,typename::boost::disable_if<::boost::mpl::or_<::boost::is_same<Concept,Concept2>,::boost::is_const<typename::boost::remove_reference<Tag2>::type>>>::type * =0)
```

Границы Ctags · строки 2076–2095

```
2095 Пустое тело функции.
```

<a id="sym-1760173"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2112 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2 &> & other,const static_binding<Map> & binding_arg,typename::boost::disable_if<::boost::is_const<Tag2>>::type * =0)
```

AST · строки 2112–2119

```
2117 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(::boost::type_erasure::detail::access::table(other), binding_arg)
2119 Пустое тело функции.
```

<a id="sym-1760174"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2136 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other,const static_binding<Map> & binding_arg,typename::boost::disable_if<::boost::is_const<typename::boost::remove_reference<Tag2>::type>>::type * =0)
```

AST · строки 2136–2145

```
2143 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(::boost::type_erasure::detail::access::table(other), binding_arg)
2145 Пустое тело функции.
```

<a id="sym-1760175"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2160 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2 &> & other,const binding<Concept> & binding_arg,typename::boost::disable_if<::boost::is_const<Tag2>>::type * =0)
```

AST · строки 2160–2169

```
2167 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(binding_arg)
2169 Пустое тело функции.
```

<a id="sym-1760176"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2184 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> & other,const binding<Concept> & binding_arg,typename::boost::disable_if<::boost::is_const<typename::boost::remove_reference<Tag2>::type>>::type * =0)
```

AST · строки 2184–2193

```
2191 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(binding_arg)
2193 Пустое тело функции.
```

<a id="sym-1760177"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2196 · function

```
any & boost::type_erasure::any::operator =(const any & other)
```

Границы Ctags · строки 2196–2200

```
2198 Вызывает _boost_type_erasure_resolve_assign(other)
2199 Возвращает *this
```

<a id="sym-1760178"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2203 · function

```
any & boost::type_erasure::any::operator =(any & other)
```

Границы Ctags · строки 2203–2207

```
2205 Вызывает _boost_type_erasure_resolve_assign(other)
2206 Возвращает *this
```

<a id="sym-1760179"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2211 · function

```
any & boost::type_erasure::any::operator =(any && other)
```

Границы Ctags · строки 2211–2215

```
2213 Вызывает _boost_type_erasure_resolve_assign(std::move(other))
2214 Возвращает *this
```

<a id="sym-1760180"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2232 · function

```
any & boost::type_erasure::any::operator =(U && other)
```

Границы Ctags · строки 2232–2236

```
2234 Вызывает _boost_type_erasure_resolve_assign(std::forward<U>(other))
2235 Возвращает *this
```

<a id="sym-1760181"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2239 · function

```
any & boost::type_erasure::any::operator =(U & other)
```

Границы Ctags · строки 2239–2243

```
2241 Вызывает _boost_type_erasure_resolve_assign(other)
2242 Возвращает *this
```

<a id="sym-1760182"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2246 · function

```
any & boost::type_erasure::any::operator =(const U & other)
```

Границы Ctags · строки 2246–2250

```
2248 Вызывает _boost_type_erasure_resolve_assign(other)
2249 Возвращает *this
```

<a id="sym-1760183"></a>

## boost::type_erasure::any::operator param<Concept,T&>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2255 · function

```
boost::type_erasure::any::operator param<Concept,T&>() const
```

Границы Ctags · строки 2255–2255

```
2255 Возвращает param<Concept, T&>(data, table)
```

<a id="sym-1760184"></a>

## boost::type_erasure::any::_boost_type_erasure_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2260 · function

```
void boost::type_erasure::any::_boost_type_erasure_swap(any & other)
```

AST · строки 2260–2264

```
2262 Вызывает ::std::swap(data, other.data)
2263 Вызывает ::std::swap(table, other.table)
```

<a id="sym-1760185"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2268 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign(Other && other)
```

AST с фрагментами · строки 2268–2295

```
2270 Операция — _boost_type_erasure_assign_impl( std::forward<Other>(other), false? this->_boost_type_erasure_deduce_assign( ::boost::type_erasure::detail::make_fallback( std::forward<Other>(other), ::boost::mpl::bool_< sizeof( ::boost::type_erasure::detail::check_overload( ::boost::declval<any&>(). _boost_type_erasure_deduce_assign(std::forward<Other>(other)) ) ) == sizeof(::boost::type_erasure::detail::yes) >() ) ) : 0, ::boost::mpl::and_< ::boost::type_erasure::is_relaxed<Concept>, ::boost::is_convertible<Other, any> #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1900)) , ::boost::mpl::not_< ::boost::type_erasure::detail::is_rvalue_for_any<Other> >
```

<a id="sym-1760186"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2298 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const assignable<T,U> *,::boost::mpl::false_)
```

AST · строки 2298–2304

```
2303 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, std::forward<Other>(other))
```

<a id="sym-1760187"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2307 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const assignable<T,U> *,::boost::mpl::true_)
```

AST · строки 2307–2318

```
2312 Если (::boost::type_erasure::check_match(assignable<T, U>(), *this, other))
2313   Вызывает ::boost::type_erasure::unchecked_call(assignable<T, U>(), *this, std::forward<Other>(other))
2314 Иначе
2315   Объявляет — any temp(std::forward<Other>(other));
2316   Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760188"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2321 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const void *,::boost::mpl::true_)
```

AST · строки 2321–2328

```
2326 Объявляет — any temp(std::forward<Other>(other));
2327 Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760189"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2332 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign(Other & other)
```

AST · строки 2332–2354

```
2334 Вызывает _boost_type_erasure_assign_impl( other, false? this->_boost_type_erasure_deduce_assign( ::boost::type_erasure::detail::make_fallback( other, ::boost::mpl::bool_< sizeof( ::boost::type_erasure::detail::check_overload( ::boost::declval<any&>(). _boost_type_erasure_deduce_assign(other) ) ) == sizeof(::boost::type_erasure::detail::yes) >() ) ) : 0, ::boost::mpl::and_< ::boost::type_erasure::is_relaxed<Concept>, ::boost::is_convertible<Other&, any> >() )
```

<a id="sym-1760190"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2357 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const assignable<T,U> *,::boost::mpl::false_)
```

AST · строки 2357–2363

```
2362 Вызывает ::boost::type_erasure::call(assignable<T, U>(), *this, other)
```

<a id="sym-1760191"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2366 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const assignable<T,U> *,::boost::mpl::true_)
```

AST · строки 2366–2377

```
2371 Если (::boost::type_erasure::check_match(assignable<T, U>(), *this, other))
2372   Вызывает ::boost::type_erasure::unchecked_call(assignable<T, U>(), *this, other)
2373 Иначе
2374   Объявляет — any temp(other);
2375   Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760192"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2380 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other & other,const void *,::boost::mpl::true_)
```

AST · строки 2380–2387

```
2385 Объявляет — any temp(other);
2386 Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760193"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2412 · function

```
boost::type_erasure::any::any(const::boost::type_erasure::detail::storage & data_arg,const table_type & table_arg)
```

AST · строки 2412–2416

```
2414 Инициализирует — : data(data_arg), table(table_arg)
2416 Пустое тело функции.
```

<a id="sym-1760194"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2428 · function

```
boost::type_erasure::any::any(const U & arg)
```

AST · строки 2428–2437

```
2429 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE1(Concept, T, U), ::boost::type_erasure::make_binding< ::boost::mpl::map1< ::boost::mpl::pair<T, U> > >() ))
2436 Записывает в data.data значение const_cast<void*>(static_cast<const void*>(::boost::addressof(arg)))
```

<a id="sym-1760195"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2452 · function

```
boost::type_erasure::any::any(const U & arg,const static_binding<Map> & binding_arg)
```

AST · строки 2452–2461

```
2453 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg ))
2458 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U>))
2460 Записывает в data.data значение const_cast<void*>(static_cast<const void*>(::boost::addressof(arg)))
```

<a id="sym-1760196"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2469 · function

```
boost::type_erasure::any::any(const any & other)
```

AST · строки 2469–2472

```
2470 Инициализирует — : data(other.data), table(other.table)
2472 Пустое тело функции.
```

<a id="sym-1760197"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2480 · function

```
boost::type_erasure::any::any(const any<Concept,T &> & other)
```

AST · строки 2480–2483

```
2481 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(::boost::type_erasure::detail::access::table(other))
2483 Пустое тело функции.
```

<a id="sym-1760198"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2491 · function

```
boost::type_erasure::any::any(const any<Concept,T> & other)
```

AST · строки 2491–2494

```
2492 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(::boost::type_erasure::detail::access::table(other))
2494 Пустое тело функции.
```

<a id="sym-1760199"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2503 · function

```
boost::type_erasure::any::any(const any<Concept,T &&> & other)
```

AST · строки 2503–2506

```
2504 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(::boost::type_erasure::detail::access::table(other))
2506 Пустое тело функции.
```

<a id="sym-1760200"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2521 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other,typename::boost::disable_if<::boost::is_same<Concept,Concept2>>::type * =0)
```

AST · строки 2521–2537

```
2526 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table( ::boost::type_erasure::detail::access::table(other), ::boost::mpl::map1< ::boost::mpl::pair< T, typename ::boost::remove_const< typename ::boost::remove_reference<Tag2>::type >::type > >())
2537 Пустое тело функции.
```

<a id="sym-1760201"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2554 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other,const static_binding<Map> & binding_arg)
```

AST · строки 2554–2557

```
2555 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(::boost::type_erasure::detail::access::table(other), binding_arg)
2557 Пустое тело функции.
```

<a id="sym-1760202"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2572 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2> & other,const binding<Concept> & binding_arg)
```

AST · строки 2572–2575

```
2573 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(binding_arg)
2575 Пустое тело функции.
```

<a id="sym-1760203"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2585 · function

```
any & boost::type_erasure::any::operator =(const any & other)
```

Границы Ctags · строки 2585–2591

```
2587 Вызывает BOOST_MPL_ASSERT((::boost::type_erasure::is_relaxed<Concept>))
2588 Объявляет — any temp(other);
2589 Вызывает _boost_type_erasure_swap(temp)
2590 Возвращает *this
```

<a id="sym-1760204"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2600 · function

```
any & boost::type_erasure::any::operator =(const U & other)
```

Границы Ctags · строки 2600–2606

```
2602 Вызывает BOOST_MPL_ASSERT((::boost::type_erasure::is_relaxed<Concept>))
2603 Объявляет — any temp(other);
2604 Вызывает _boost_type_erasure_swap(temp)
2605 Возвращает *this
```

<a id="sym-1760205"></a>

## boost::type_erasure::any::operator param<Concept,const T&>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2610 · function

```
boost::type_erasure::any::operator param<Concept,const T&>() const
```

Границы Ctags · строки 2610–2610

```
2610 Возвращает param<Concept, const T&>(data, table)
```

<a id="sym-1760206"></a>

## boost::type_erasure::any::_boost_type_erasure_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2614 · function

```
void boost::type_erasure::any::_boost_type_erasure_swap(any & other)
```

AST · строки 2614–2618

```
2616 Вызывает ::std::swap(data, other.data)
2617 Вызывает ::std::swap(table, other.table)
```

<a id="sym-1760207"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2639 · function

```
boost::type_erasure::any::any(const::boost::type_erasure::detail::storage & data_arg,const table_type & table_arg)
```

AST · строки 2639–2643

```
2641 Инициализирует — : data(data_arg), table(table_arg)
2643 Пустое тело функции.
```

<a id="sym-1760208"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2655 · function

```
boost::type_erasure::any::any(U && arg,typename::boost::disable_if<::boost::mpl::or_<::boost::is_reference<U>,::boost::is_const<U>,::boost::type_erasure::detail::is_any<U>>>::type * =0)
```

Границы Ctags · строки 2655–2674

```
2673 Записывает в data.data значение ::boost::addressof(arg)
```

<a id="sym-1760209"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2689 · function

```
boost::type_erasure::any::any(U && arg,const static_binding<Map> & binding_arg)
```

AST · строки 2689–2698

```
2690 Инициализирует — : table(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), binding_arg ))
2695 Вызывает BOOST_MPL_ASSERT((::boost::is_same< typename ::boost::mpl::at<Map, T>::type, U>))
2697 Записывает в data.data значение ::boost::addressof(arg)
```

<a id="sym-1760210"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2707 · function

```
boost::type_erasure::any::any(any && other)
```

AST · строки 2707–2710

```
2708 Инициализирует — : data(other.data), table(std::move(other.table))
2710 Пустое тело функции.
```

<a id="sym-1760211"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2711 · function

```
boost::type_erasure::any::any(const any & other)
```

AST · строки 2711–2714

```
2712 Инициализирует — : data(other.data), table(other.table)
2714 Пустое тело функции.
```

<a id="sym-1760212"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2723 · function

```
boost::type_erasure::any::any(any<Concept,T> && other)
```

AST · строки 2723–2726

```
2724 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(std::move(::boost::type_erasure::detail::access::table(other)))
2726 Пустое тело функции.
```

<a id="sym-1760213"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2740 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2 &&> && other,typename::boost::disable_if<::boost::mpl::or_<::boost::is_reference<Tag2>,::boost::is_same<Concept,Concept2>,::boost::is_const<Tag2>>>::type * =0)
```

Границы Ctags · строки 2740–2760

```
2760 Пустое тело функции.
```

<a id="sym-1760214"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2774 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other,typename::boost::disable_if<::boost::mpl::or_<::boost::is_same<Concept,Concept2>,::boost::is_const<typename::boost::remove_reference<Tag2>::type>>>::type * =0)
```

Границы Ctags · строки 2774–2793

```
2793 Пустое тело функции.
```

<a id="sym-1760215"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2810 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2 &&> & other,const static_binding<Map> & binding_arg,typename::boost::disable_if<::boost::is_const<Tag2>>::type * =0)
```

AST · строки 2810–2817

```
2815 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(std::move(::boost::type_erasure::detail::access::table(other)), binding_arg)
2817 Пустое тело функции.
```

<a id="sym-1760216"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2834 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other,const static_binding<Map> & binding_arg,typename::boost::disable_if<::boost::is_const<typename::boost::remove_reference<Tag2>::type>>::type * =0)
```

AST · строки 2834–2843

```
2841 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(::boost::type_erasure::detail::access::table(other), binding_arg)
2843 Пустое тело функции.
```

<a id="sym-1760217"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2858 · function

```
boost::type_erasure::any::any(const any<Concept2,Tag2 &&> & other,const binding<Concept> & binding_arg,typename::boost::disable_if<::boost::is_const<Tag2>>::type * =0)
```

AST · строки 2858–2867

```
2865 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(binding_arg)
2867 Пустое тело функции.
```

<a id="sym-1760218"></a>

## boost::type_erasure::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2882 · function

```
boost::type_erasure::any::any(any<Concept2,Tag2> && other,const binding<Concept> & binding_arg,typename::boost::disable_if<::boost::is_const<typename::boost::remove_reference<Tag2>::type>>::type * =0)
```

AST · строки 2882–2891

```
2889 Инициализирует — : data(::boost::type_erasure::detail::access::data(other)), table(binding_arg)
2891 Пустое тело функции.
```

<a id="sym-1760219"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2894 · function

```
any & boost::type_erasure::any::operator =(const any & other)
```

Границы Ctags · строки 2894–2898

```
2896 Вызывает _boost_type_erasure_resolve_assign(other)
2897 Возвращает *this
```

<a id="sym-1760220"></a>

## boost::type_erasure::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2916 · function

```
any & boost::type_erasure::any::operator =(U && other)
```

Границы Ctags · строки 2916–2920

```
2918 Вызывает _boost_type_erasure_resolve_assign(std::forward<U>(other))
2919 Возвращает *this
```

<a id="sym-1760221"></a>

## boost::type_erasure::any::operator param<Concept,T&&>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2924 · function

```
boost::type_erasure::any::operator param<Concept,T&&>() const
```

Границы Ctags · строки 2924–2924

```
2924 Возвращает param<Concept, T&&>(data, table)
```

<a id="sym-1760222"></a>

## boost::type_erasure::any::_boost_type_erasure_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2929 · function

```
void boost::type_erasure::any::_boost_type_erasure_swap(any & other)
```

AST · строки 2929–2933

```
2931 Вызывает ::std::swap(data, other.data)
2932 Вызывает ::std::swap(table, other.table)
```

<a id="sym-1760223"></a>

## boost::type_erasure::any::_boost_type_erasure_resolve_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2936 · function

```
void boost::type_erasure::any::_boost_type_erasure_resolve_assign(Other && other)
```

AST · строки 2936–2958

```
2938 Вызывает _boost_type_erasure_assign_impl( std::forward<Other>(other), false? this->_boost_type_erasure_deduce_assign( ::boost::type_erasure::detail::make_fallback( std::forward<Other>(other), ::boost::mpl::bool_< sizeof( ::boost::type_erasure::detail::check_overload( ::boost::declval<any&>(). _boost_type_erasure_deduce_assign(std::forward<Other>(other)) ) ) == sizeof(::boost::type_erasure::detail::yes) >() ) ) : 0, ::boost::mpl::and_< ::boost::type_erasure::is_relaxed<Concept>, ::boost::is_convertible<Other, any> >() )
```

<a id="sym-1760224"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2961 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const assignable<T,U> *,::boost::mpl::false_)
```

AST · строки 2961–2971

```
2966 Вызывает ::boost::type_erasure::call( assignable<T, U>(), // lose rvalueness of this ::boost::type_erasure::param<Concept, T&>(data, table), std::forward<Other>(other))
```

<a id="sym-1760225"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2974 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const assignable<T,U> *,::boost::mpl::true_)
```

AST · строки 2974–2989

```
2979 Если (::boost::type_erasure::check_match(assignable<T, U>(), *this, other))
2980   Вызывает ::boost::type_erasure::unchecked_call( assignable<T, U>(), // lose rvalueness of this ::boost::type_erasure::param<Concept, T&>(data, table), std::forward<Other>(other))
2985 Иначе
2986   Объявляет — any temp(std::forward<Other>(other));
2987   Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760226"></a>

## boost::type_erasure::any::_boost_type_erasure_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any.hpp, строка 2992 · function

```
void boost::type_erasure::any::_boost_type_erasure_assign_impl(Other && other,const void *,::boost::mpl::true_)
```

AST · строки 2992–2999

```
2997 Объявляет — any temp(std::forward<Other>(other));
2998 Вызывает _boost_type_erasure_swap(temp)
```

<a id="sym-1760227"></a>

## boost::type_erasure::detail::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 35 · function

```
void * boost::type_erasure::detail::get_pointer(::boost::type_erasure::any<Concept,T> & arg)
```

AST · строки 35–38

```
37 Возвращает ::boost::type_erasure::detail::access::data(arg).data
```

<a id="sym-1760228"></a>

## boost::type_erasure::detail::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 41 · function

```
const void * boost::type_erasure::detail::get_pointer(const::boost::type_erasure::any<Concept,T> & arg)
```

AST · строки 41–44

```
43 Возвращает ::boost::type_erasure::detail::access::data(arg).data
```

<a id="sym-1760229"></a>

## boost::type_erasure::detail::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 47 · function

```
void * boost::type_erasure::detail::get_pointer(::boost::type_erasure::any<Concept,T &> & arg)
```

AST · строки 47–50

```
49 Возвращает ::boost::type_erasure::detail::access::data(arg).data
```

<a id="sym-1760230"></a>

## boost::type_erasure::detail::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 53 · function

```
void * boost::type_erasure::detail::get_pointer(const::boost::type_erasure::any<Concept,T &> & arg)
```

AST · строки 53–56

```
55 Возвращает ::boost::type_erasure::detail::access::data(arg).data
```

<a id="sym-1760231"></a>

## boost::type_erasure::detail::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 59 · function

```
const void * boost::type_erasure::detail::get_pointer(::boost::type_erasure::any<Concept,const T &> & arg)
```

AST · строки 59–62

```
61 Возвращает ::boost::type_erasure::detail::access::data(arg).data
```

<a id="sym-1760232"></a>

## boost::type_erasure::detail::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 65 · function

```
const void * boost::type_erasure::detail::get_pointer(const::boost::type_erasure::any<Concept,const T &> & arg)
```

AST · строки 65–68

```
67 Возвращает ::boost::type_erasure::detail::access::data(arg).data
```

<a id="sym-1760233"></a>

## boost::type_erasure::detail::check_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 71 · function

```
bool boost::type_erasure::detail::check_any_cast(const any<Concept,Tag> &,::boost::mpl::true_)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–74

```
73 Возвращает true
```

<a id="sym-1760234"></a>

## boost::type_erasure::detail::check_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 77 · function

```
bool boost::type_erasure::detail::check_any_cast(const any<Concept,Tag> & arg,::boost::mpl::false_)
```

AST · строки 77–84

```
79 Операция — typedef typename ::boost::remove_cv< typename ::boost::remove_reference<Tag>::type >::type tag_type;
82 Возвращает ::boost::type_erasure::detail::access::table(arg) .template find<typeid_<tag_type> >()() == typeid(T)
```

<a id="sym-1760235"></a>

## boost::type_erasure::detail::check_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 87 · function

```
bool boost::type_erasure::detail::check_any_cast(const any<Concept,Tag> & arg)
```

AST · строки 87–91

```
89 Возвращает ::boost::type_erasure::detail::check_any_cast<T>( arg, ::boost::is_void<typename ::boost::remove_reference<T>::type>())
```

<a id="sym-1760236"></a>

## boost::type_erasure::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 119 · function

```
T boost::type_erasure::any_cast(any<Concept,Tag> & arg)
```

AST · строки 119–130

```
121 Если (::boost::type_erasure::detail::check_any_cast<T>(arg))
122   Возвращает *static_cast< typename ::boost::remove_reference< typename ::boost::add_const<T>::type >::type* >(::boost::type_erasure::detail::get_pointer(arg))
127 Иначе
128   Вызывает BOOST_THROW_EXCEPTION(::boost::type_erasure::bad_any_cast())
```

<a id="sym-1760237"></a>

## boost::type_erasure::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 134 · function

```
T boost::type_erasure::any_cast(const any<Concept,Tag> & arg)
```

AST · строки 134–145

```
136 Если (::boost::type_erasure::detail::check_any_cast<T>(arg))
137   Возвращает *static_cast< typename ::boost::remove_reference< typename ::boost::add_const<T>::type >::type* >(::boost::type_erasure::detail::get_pointer(arg))
142 Иначе
143   Вызывает BOOST_THROW_EXCEPTION(::boost::type_erasure::bad_any_cast())
```

<a id="sym-1760238"></a>

## boost::type_erasure::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 149 · function

```
T boost::type_erasure::any_cast(any<Concept,Tag> * arg)
```

AST · строки 149–160

```
151 Вызывает BOOST_MPL_ASSERT((::boost::is_pointer<T>))
152 Если (::boost::type_erasure::detail::check_any_cast< typename ::boost::remove_pointer<T>::type>(*arg))
154   Возвращает static_cast< typename ::boost::remove_pointer<T>::type*>( ::boost::type_erasure::detail::get_pointer(*arg))
157 Иначе
158   Возвращает 0
```

<a id="sym-1760239"></a>

## boost::type_erasure::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/any_cast.hpp, строка 164 · function

```
T boost::type_erasure::any_cast(const any<Concept,Tag> * arg)
```

AST · строки 164–175

```
166 Вызывает BOOST_MPL_ASSERT((::boost::is_pointer<T>))
167 Если (::boost::type_erasure::detail::check_any_cast< typename ::boost::remove_pointer<T>::type>(*arg))
169   Возвращает static_cast< typename ::boost::remove_pointer<T>::type*>( ::boost::type_erasure::detail::get_pointer(*arg))
172 Иначе
173   Возвращает 0
```

<a id="sym-1760240"></a>

## boost::type_erasure::binding::binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 88 · function

```
boost::type_erasure::binding::binding()
```

AST · строки 88–88

```
88 Вызывает BOOST_MPL_ASSERT((::boost::type_erasure::is_relaxed<Concept>))
```

<a id="sym-1760241"></a>

## boost::type_erasure::binding::binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 97 · function

```
boost::type_erasure::binding::binding(const Map &)
```

AST · строки 97–102

```
98 Инициализирует — : impl(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), static_binding<Map>() ))
102 Пустое тело функции.
```

<a id="sym-1760242"></a>

## boost::type_erasure::binding::binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 111 · function

```
boost::type_erasure::binding::binding(const static_binding<Map> &)
```

AST · строки 111–116

```
112 Инициализирует — : impl(( BOOST_TYPE_ERASURE_INSTANTIATE(Concept, Map), static_binding<Map>() ))
116 Пустое тело функции.
```

<a id="sym-1760243"></a>

## boost::type_erasure::binding::binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 128 · function

```
boost::type_erasure::binding::binding(const binding<Concept2> & other,const Map &,typename::boost::enable_if<::boost::mpl::and_<::boost::type_erasure::detail::check_map<Concept,Map>,::boost::type_erasure::is_subconcept<Concept,Concept2,Map>>>::type * =0)
```

AST · строки 128–143

```
138 Инициализирует — : impl( other, static_binding<Map>(), ::boost::type_erasure::detail::can_optimize_conversion<Concept2, Concept, Map>() )
143 Пустое тело функции.
```

<a id="sym-1760244"></a>

## boost::type_erasure::binding::binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 155 · function

```
boost::type_erasure::binding::binding(const binding<Concept2> & other,const static_binding<Map> &,typename::boost::enable_if<::boost::mpl::and_<::boost::type_erasure::detail::check_map<Concept,Map>,::boost::type_erasure::is_subconcept<Concept,Concept2,Map>>>::type * =0)
```

AST · строки 155–170

```
165 Инициализирует — : impl( other, static_binding<Map>(), ::boost::type_erasure::detail::can_optimize_conversion<Concept2, Concept, Map>() )
170 Пустое тело функции.
```

<a id="sym-1760245"></a>

## boost::type_erasure::binding::binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 183 · function

```
boost::type_erasure::binding::binding(const dynamic_binding<Placeholders> & other,const static_binding<Map> &)
```

AST · строки 183–188

```
184 Инициализирует — : impl( other, static_binding<Map>() )
188 Пустое тело функции.
```

<a id="sym-1760246"></a>

## boost::type_erasure::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 196 · function

```
bool boost::type_erasure::operator ==(const binding & lhs,const binding & rhs)
```

AST · строки 196–197

```
197 Возвращает *lhs.impl.table == *rhs.impl.table
```

<a id="sym-1760247"></a>

## boost::type_erasure::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 205 · function

```
bool boost::type_erasure::operator !=(const binding & lhs,const binding & rhs)
```

AST · строки 205–206

```
206 Возвращает !(lhs == rhs)
```

<a id="sym-1760248"></a>

## boost::type_erasure::binding::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 210 · function

```
T::type boost::type_erasure::binding::find() const
```

AST · строки 210–210

```
210 Возвращает impl.table->lookup((T*)0)
```

<a id="sym-1760249"></a>

## boost::type_erasure::binding::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 219 · function

```
boost::type_erasure::binding::impl_type::impl_type()
```

AST · строки 219–229

```
220 Записывает в table значение &::boost::type_erasure::detail::make_vtable_init< typename ::boost::mpl::transform< actual_concept, ::boost::type_erasure::detail::get_null_vtable_entry< ::boost::mpl::_1 > >::type, table_type >::type::value
```

<a id="sym-1760250"></a>

## boost::type_erasure::binding::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 231 · function

```
boost::type_erasure::binding::impl_type::impl_type(const static_binding<Map> &)
```

AST · строки 231–246

```
233 Записывает в table значение &::boost::type_erasure::detail::make_vtable_init< typename ::boost::mpl::transform< actual_concept, ::boost::type_erasure::detail::rebind_placeholders< ::boost::mpl::_1, typename ::boost::type_erasure::detail::add_deductions< Map, placeholder_subs >::type > >::type, table_type >::type::value
```

<a id="sym-1760251"></a>

## boost::type_erasure::binding::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 248 · function

```
boost::type_erasure::binding::impl_type::impl_type(const binding<Concept2> & other,const static_binding<Map> &,boost::mpl::false_)
```

AST · строки 248–259

```
249 Инициализирует — : manager(new table_type)
251 Вызывает manager->template convert_from< typename ::boost::type_erasure::detail::convert_deductions< Map, placeholder_subs, typename binding<Concept2>::placeholder_subs >::type >(*other.impl.table)
258 Записывает в table значение manager.get()
```

<a id="sym-1760252"></a>

## boost::type_erasure::binding::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 261 · function

```
boost::type_erasure::binding::impl_type::impl_type(const dynamic_binding<PlaceholderList> & other,const static_binding<Map> &)
```

AST · строки 261–272

```
262 Инициализирует — : manager(new table_type)
264 Вызывает manager->template convert_from< // FIXME: What do we need to do with deduced placeholder in other typename ::boost::type_erasure::detail::add_deductions< Map, placeholder_subs >::type >(other.impl)
271 Записывает в table значение manager.get()
```

<a id="sym-1760253"></a>

## boost::type_erasure::binding::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding.hpp, строка 274 · function

```
boost::type_erasure::binding::impl_type::impl_type(const binding<Concept2> & other,const static_binding<Map> &,boost::mpl::true_)
```

AST · строки 274–277

```
275 Инициализирует — : table(other.impl.table), manager(other.impl.manager)
277 Пустое тело функции.
```

<a id="sym-1760254"></a>

## boost::type_erasure::binding_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/binding_of.hpp, строка 27 · function

```
const binding<Concept> & boost::type_erasure::binding_of(const any<Concept,T> & arg)
```

Границы Ctags · строки 27–30

```
29 Возвращает ::boost::type_erasure::detail::access::table(arg)
```

<a id="sym-1760255"></a>

## boost::type_erasure::destructible::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/builtin.hpp, строка 48 · function

```
void boost::type_erasure::destructible::value(detail::storage & arg)
```

AST · строки 48–51

```
50 Операция — delete static_cast<T*>(arg.data)
```

<a id="sym-1760256"></a>

## boost::type_erasure::destructible::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/builtin.hpp, строка 53 · function

```
void boost::type_erasure::destructible::apply(detail::storage & arg)
```

AST · строки 53–56

```
55 Операция — delete static_cast<T*>(arg.data)
```

<a id="sym-1760257"></a>

## boost::type_erasure::assignable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/builtin.hpp, строка 80 · prototype

```
void boost::type_erasure::assignable::apply(T & dst,U src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760258"></a>

## boost::type_erasure::assignable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/builtin.hpp, строка 99 · function

```
void boost::type_erasure::assignable::apply(T & dst,U && src)
```

AST · строки 99–99

```
99 Записывает в dst значение std::forward<U>(src)
```

<a id="sym-1760259"></a>

## boost::type_erasure::assignable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/builtin.hpp, строка 108 · function

```
void boost::type_erasure::assignable::apply(T & dst,U & src)
```

Выполняет присваивание dst из src. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в dst значение src
```

<a id="sym-1760260"></a>

## boost::type_erasure::concept_interface::_boost_type_erasure_deduce_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/builtin.hpp, строка 117 · function

```
assignable<T,U> * boost::type_erasure::concept_interface::_boost_type_erasure_deduce_assign(typename::boost::type_erasure::as_param<Base,U>::type)
```

AST · строки 117–121

```
120 Возвращает 0
```

<a id="sym-1760261"></a>

## boost::type_erasure::typeid_::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/builtin.hpp, строка 143 · function

```
const std::type_info & boost::type_erasure::typeid_::value()
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143–146

```
145 Возвращает typeid(T)
```

<a id="sym-1760262"></a>

## boost::type_erasure::typeid_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/builtin.hpp, строка 148 · function

```
const std::type_info & boost::type_erasure::typeid_::apply()
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–151

```
150 Возвращает typeid(T)
```

<a id="sym-1760263"></a>

## boost::type_erasure::detail::null_destroy::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/builtin.hpp, строка 166 · function

```
void boost::type_erasure::detail::null_destroy::value(::boost::type_erasure::detail::storage &)
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-1760264"></a>

## boost::type_erasure::detail::maybe_get_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 67 · function

```
int boost::type_erasure::detail::maybe_get_table(const T & arg,const Table * & table,boost::mpl::true_)
```

AST · строки 67–73

```
69 Если (table == 0)
70   Записывает в table значение &::boost::type_erasure::detail::access::table(arg)
72 Возвращает 0
```

<a id="sym-1760265"></a>

## boost::type_erasure::detail::maybe_get_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 76 · function

```
int boost::type_erasure::detail::maybe_get_table(const T &,const Table * &,boost::mpl::false_)
```

AST · строки 76–76

```
76 Возвращает 0
```

<a id="sym-1760266"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 79 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(any_base<T> & arg,boost::mpl::true_)
```

Границы Ctags · строки 79–82

```
81 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760267"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 86 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(any_base<any<Concept,const T &>> & arg,boost::mpl::true_)
```

AST · строки 86–89

```
88 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760268"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 93 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(const any_base<T> & arg,boost::mpl::true_)
```

AST · строки 93–96

```
95 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760269"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 100 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(const any_base<any<Concept,T &>> & arg,boost::mpl::true_)
```

AST · строки 100–103

```
102 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760270"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 107 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(const any_base<any<Concept,const T &>> & arg,boost::mpl::true_)
```

AST · строки 107–110

```
109 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760271"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 114 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(param<Concept,T> & arg,boost::mpl::true_)
```

AST · строки 114–117

```
116 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760272"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 121 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(param<Concept,const T &> & arg,boost::mpl::true_)
```

AST · строки 121–124

```
123 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760273"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 128 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(const param<Concept,T> & arg,boost::mpl::true_)
```

AST · строки 128–131

```
130 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760274"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 137 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(any_base<any<Concept,const T &>> && arg,boost::mpl::true_)
```

AST · строки 137–140

```
139 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760275"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 144 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(any_base<any<Concept,T &>> && arg,boost::mpl::true_)
```

AST · строки 144–147

```
146 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760276"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 151 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::convert_arg(any_base<any<Concept,T>> && arg,boost::mpl::true_)
```

AST · строки 151–154

```
153 Возвращает ::boost::type_erasure::detail::access::data(std::move(arg))
```

<a id="sym-1760277"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 158 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::convert_arg(any_base<any<Concept,T &&>> & arg,boost::mpl::true_)
```

AST · строки 158–161

```
160 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760278"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 165 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::convert_arg(const any_base<any<Concept,T &&>> & arg,boost::mpl::true_)
```

AST · строки 165–168

```
167 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760279"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 172 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(param<Concept,const T &> && arg,boost::mpl::true_)
```

AST · строки 172–175

```
174 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760280"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 179 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::convert_arg(param<Concept,T &> && arg,boost::mpl::true_)
```

AST · строки 179–182

```
181 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760281"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 186 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::convert_arg(param<Concept,T> && arg,boost::mpl::true_)
```

AST · строки 186–189

```
188 Возвращает ::boost::type_erasure::detail::access::data(std::move(arg))
```

<a id="sym-1760282"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 193 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::convert_arg(param<Concept,T &&> & arg,boost::mpl::true_)
```

AST · строки 193–196

```
195 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760283"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 200 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::convert_arg(const param<Concept,T &&> & arg,boost::mpl::true_)
```

AST · строки 200–203

```
202 Возвращает ::boost::type_erasure::detail::access::data(arg)
```

<a id="sym-1760284"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 206 · function

```
T && boost::type_erasure::detail::convert_arg(T && arg,boost::mpl::false_)
```

Границы Ctags · строки 206–206

```
206 Возвращает std::forward<T>(arg)
```

<a id="sym-1760285"></a>

## boost::type_erasure::detail::convert_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 211 · function

```
T & boost::type_erasure::detail::convert_arg(T & arg,boost::mpl::false_)
```

Границы Ctags · строки 211–211

```
211 Возвращает arg
```

<a id="sym-1760286"></a>

## boost::type_erasure::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 258 · prototype

```
::boost::type_erasure::detail::call_impl<Sig,U...,Concept>::type boost::type_erasure::call(const binding<Concept> & binding_arg,const Op &,U &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760287"></a>

## boost::type_erasure::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 265 · prototype

```
::boost::type_erasure::detail::call_impl<Sig,U...>::type boost::type_erasure::call(const Op &,U &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760288"></a>

## boost::type_erasure::detail::ignore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 298 · function

```
void boost::type_erasure::detail::ignore(const T &...)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1760289"></a>

## boost::type_erasure::detail::extract_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 305 · function

```
const::boost::type_erasure::binding<typename::boost::type_erasure::detail::extract_concept<void (T...),U...>::type> * boost::type_erasure::detail::extract_table(R (*)(T...),const U &...arg)
```

AST · строки 305–319

```
307 Объявляет — const ::boost::type_erasure::binding< typename ::boost::type_erasure::detail::extract_concept< void(T...), U...>::type>* result = 0;
312 Вызывает ignore(::boost::type_erasure::detail::maybe_get_table( arg, result, ::boost::type_erasure::detail::is_placeholder_arg<T>())...)
317 Вызывает BOOST_ASSERT(result != 0)
318 Возвращает result
```

<a id="sym-1760290"></a>

## boost::type_erasure::detail::extract_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 326 · function

```
boost::type_erasure::detail::extract_table(R (*)(T...),const U &...arg)
```

AST · строки 326–340

```
328 Объявляет — const ::boost::type_erasure::binding< ::boost::type_erasure::detail::extract_concept_t< ::boost::mp11::mp_list<T...>, ::boost::mp11::mp_list<U...> > >* result = 0;
333 Вызывает ignore(::boost::type_erasure::detail::maybe_get_table( arg, result, ::boost::type_erasure::detail::is_placeholder_arg<T>())...)
338 Вызывает BOOST_ASSERT(result != 0)
339 Возвращает result
```

<a id="sym-1760291"></a>

## boost::type_erasure::detail::call_impl_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 352 · function

```
R boost::type_erasure::detail::call_impl_dispatch::apply(const::boost::type_erasure::binding<Concept> * table,U...arg)
```

AST · строки 352–358

```
354 Возвращает table->template find<F>()( ::boost::type_erasure::detail::convert_arg( ::std::forward<U>(arg), ::boost::type_erasure::detail::is_placeholder_arg<T>())...)
```

<a id="sym-1760292"></a>

## boost::type_erasure::detail::call_impl_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 366 · function

```
type boost::type_erasure::detail::call_impl_dispatch::apply(const::boost::type_erasure::binding<Concept> * table,U...arg)
```

AST · строки 366–372

```
368 Возвращает type(table->template find<F>()( ::boost::type_erasure::detail::convert_arg( ::std::forward<U>(arg), ::boost::type_erasure::detail::is_placeholder_arg<T>())...), *table)
```

<a id="sym-1760293"></a>

## boost::type_erasure::unchecked_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 432 · function

```
::boost::type_erasure::detail::call_result<Op,void (U &&...),Concept>::type boost::type_erasure::unchecked_call(const::boost::type_erasure::binding<Concept> & table,const Op &,U &&...arg)
```

AST · строки 432–444

```
437 Возвращает ::boost::type_erasure::detail::call_impl< typename ::boost::type_erasure::detail::get_signature<Op>::type, void(U&&...), Concept >::template apply< typename ::boost::type_erasure::detail::adapt_to_vtable<Op>::type >(&table, std::forward<U>(arg)...)
```

<a id="sym-1760294"></a>

## boost::type_erasure::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 452 · function

```
::boost::type_erasure::detail::call_result<Op,void (U &&...),Concept>::type boost::type_erasure::call(const::boost::type_erasure::binding<Concept> & table,const Op & f,U &&...arg)
```

AST · строки 452–459

```
457 Вызывает ::boost::type_erasure::require_match(table, f, std::forward<U>(arg)...)
458 Возвращает ::boost::type_erasure::unchecked_call(table, f, std::forward<U>(arg)...)
```

<a id="sym-1760295"></a>

## boost::type_erasure::unchecked_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 466 · function

```
::boost::type_erasure::detail::call_result<Op,void (U &&...)>::type boost::type_erasure::unchecked_call(const Op &,U &&...arg)
```

AST · строки 466–478

```
470 Возвращает ::boost::type_erasure::detail::call_impl< typename ::boost::type_erasure::detail::get_signature<Op>::type, void(U&&...) >::template apply< typename ::boost::type_erasure::detail::adapt_to_vtable<Op>::type >(::boost::type_erasure::detail::extract_table( static_cast<typename ::boost::type_erasure::detail::get_signature<Op>::type*>(0), arg...), std::forward<U>(arg)...)
```

<a id="sym-1760296"></a>

## boost::type_erasure::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 485 · function

```
::boost::type_erasure::detail::call_result<Op,void (U &&...)>::type boost::type_erasure::call(const Op & f,U &&...arg)
```

AST · строки 485–491

```
489 Вызывает ::boost::type_erasure::require_match(f, std::forward<U>(arg)...)
490 Возвращает ::boost::type_erasure::unchecked_call(f, std::forward<U>(arg)...)
```

<a id="sym-1760297"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 547 · function

```
const::boost::type_erasure::binding<typename::boost::type_erasure::detail::BOOST_PP_CAT (extract_concept,N)<BOOST_PP_ENUM_PARAMS (N,T),BOOST_PP_ENUM_PARAMS (N,U)>::type> * detail::BOOST_PP_CAT(extract_table,N)
```

AST с фрагментами · строки 547–556

```
549 Объявляет — const ::boost::type_erasure::binding< typename ::boost::type_erasure::detail::BOOST_PP_CAT(extract_concept, N)< BOOST_PP_ENUM_PARAMS(N, T), BOOST_PP_ENUM_PARAMS(N, U)>::type>* result = 0;
553 Вызывает BOOST_PP_REPEAT(N, BOOST_TYPE_ERASURE_GET_TABLE, ~) BOOST_ASSERT(result != 0)
555 Возвращает result
```

<a id="sym-1760298"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 573 · prototype

```
meta:struct detail::BOOST_PP_CAT(call_impl,N)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1761.md#sym-1760299) · [вариант 2](symbols-1761.md#sym-1760300)

<a id="sym-1760299"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 581 · function

```
meta:struct detail::BOOST_PP_CAT(call_impl,N)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_PP_IS_ITERATING) → #else
```

Границы Ctags с фрагментами · строки 581–597

```
589 Операция — typedef R type;
590 Операция — template<class F> static R apply(const ::boost::type_erasure::binding<Concept>* table BOOST_PP_ENUM_TRAILING_BINARY_PARAMS(N, U, arg)) { return table->template find<F>()( BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_CONVERT_ARG, ~)); }
```

<a id="sym-1760300"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 605 · function

```
meta:struct detail::BOOST_PP_CAT(call_impl,N)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_PP_IS_ITERATING) → #else
```

Границы Ctags с фрагментами · строки 605–621

```
613 Операция — typedef ::boost::type_erasure::any<Concept, R> type;
614 Операция — template<class F> static type apply(const ::boost::type_erasure::binding<Concept>* table BOOST_PP_ENUM_TRAILING_BINARY_PARAMS(N, U, arg)) { return type(table->template find<F>()( BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_CONVERT_ARG, ~)), *table); }
```

<a id="sym-1760301"></a>

## unchecked_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 667 · function

```
::boost::type_erasure::detail::call_result<Op,void (BOOST_PP_ENUM_BINARY_PARAMS (N,U,RREF u)),Concept>::type unchecked_call(const::boost::type_erasure::binding<Concept> & table,const Op & BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 667–679

```
672 Возвращает ::boost::type_erasure::detail::call_impl< typename ::boost::type_erasure::detail::get_signature<Op>::type, void(BOOST_PP_ENUM_BINARY_PARAMS(N, U, RREF u)), Concept >::template apply< typename ::boost::type_erasure::detail::adapt_to_vtable<Op>::type >(&table BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg))
```

<a id="sym-1760302"></a>

## call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 691 · function

```
::boost::type_erasure::detail::call_result<Op,void (BOOST_PP_ENUM_BINARY_PARAMS (N,U,RREF u)),Concept>::type call(const::boost::type_erasure::binding<Concept> & table,const Op & f BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 691–698

```
696 Фрагмент с неоднозначным синтаксисом — ::boost::type_erasure::require_match(table, f BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg))
696 Операция — ;
697 Возвращает ::boost::type_erasure::unchecked_call(table, f BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg))
```

<a id="sym-1760303"></a>

## unchecked_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 710 · function

```
::boost::type_erasure::detail::call_result<Op,void (BOOST_PP_ENUM_BINARY_PARAMS (N,U,RREF u))>::type unchecked_call(const Op & BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 710–725

```
714 Возвращает ::boost::type_erasure::detail::call_impl< typename ::boost::type_erasure::detail::get_signature<Op>::type, void(BOOST_PP_ENUM_BINARY_PARAMS(N, U, RREF u)) >::template apply< typename ::boost::type_erasure::detail::adapt_to_vtable<Op>::type >( ::boost::type_erasure::detail::BOOST_PP_CAT(extract_table, N)( (typename ::boost::type_erasure::detail::get_signature<Op>::type*)0, BOOST_PP_ENUM_PARAMS(N, arg)) BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg) )
```

<a id="sym-1760304"></a>

## call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/call.hpp, строка 735 · function

```
::boost::type_erasure::detail::call_result<Op,void (BOOST_PP_ENUM_BINARY_PARAMS (N,U,RREF u))>::type call(const Op & f BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 735–741

```
739 Фрагмент с неоднозначным синтаксисом — ::boost::type_erasure::require_match(f BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg))
739 Операция — ;
740 Возвращает ::boost::type_erasure::unchecked_call(f BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg))
```

<a id="sym-1760305"></a>

## boost::type_erasure::callable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 68 · prototype

```
R boost::type_erasure::callable::apply(F & f,T...arg)
```

[Разбор связанной реализации](symbols-1761.md#sym-1760306)

Комментарий исходника

```
@c R is the result type of @c Sig and @c T is the argument
types of @c Sig.
```

<a id="sym-1760306"></a>

## boost::type_erasure::callable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 78 · function

```
R boost::type_erasure::callable::apply(F & f,T...arg)
```

AST · строки 78–81

```
80 Возвращает f(std::forward<T>(arg)...)
```

<a id="sym-1760307"></a>

## boost::type_erasure::callable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 87 · function

```
void boost::type_erasure::callable::apply(F & f,T...arg)
```

AST · строки 87–90

```
89 Вызывает f(std::forward<T>(arg)...)
```

<a id="sym-1760308"></a>

## boost::type_erasure::concept_interface::_boost_type_erasure_deduce_callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 105 · prototype

```
_boost_type_erasure_callable_size boost::type_erasure::concept_interface::_boost_type_erasure_deduce_callable(typename::boost::type_erasure::as_param<Base,T>::type...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760309"></a>

## boost::type_erasure::concept_interface::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 108 · function

```
::boost::type_erasure::rebind_any<Base,R>::type boost::type_erasure::concept_interface::operator ()(typename::boost::type_erasure::as_param<Base,T>::type...arg)
```

AST · строки 108–112

```
110 Возвращает ::boost::type_erasure::call(callable<R(T...), F>(), *this, ::std::forward<typename ::boost::type_erasure::as_param<Base, T>::type>(arg)...)
```

<a id="sym-1760310"></a>

## boost::type_erasure::concept_interface::_boost_type_erasure_deduce_callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 127 · prototype

```
_boost_type_erasure_callable_size boost::type_erasure::concept_interface::_boost_type_erasure_deduce_callable(typename::boost::type_erasure::as_param<Base,T>::type...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1760311"></a>

## boost::type_erasure::concept_interface::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 129 · function

```
::boost::type_erasure::rebind_any<Base,R>::type boost::type_erasure::concept_interface::operator ()(typename::boost::type_erasure::as_param<Base,T>::type...arg) const
```

AST · строки 129–134

```
132 Возвращает ::boost::type_erasure::call(callable<R(T...), const F>(), *this, ::std::forward<typename ::boost::type_erasure::as_param<Base, T>::type>(arg)...)
```

<a id="sym-1760312"></a>

## boost::type_erasure::concept_interface::_boost_type_erasure_deduce_callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 154 · prototype

```
_boost_type_erasure_callable_size boost::type_erasure::concept_interface::_boost_type_erasure_deduce_callable(typename::boost::type_erasure::as_param<Base,T>::type...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760313"></a>

## boost::type_erasure::concept_interface::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 158 · function

```
::boost::type_erasure::rebind_any<Base,R>::type boost::type_erasure::concept_interface::operator ()(typename::boost::type_erasure::as_param<Base,T>::type...arg)
```

AST · строки 158–162

```
160 Возвращает ::boost::type_erasure::call(callable<R(T...), F>(), *this, ::std::forward<typename ::boost::type_erasure::as_param<Base, T>::type>(arg)...)
```

<a id="sym-1760314"></a>

## boost::type_erasure::concept_interface::_boost_type_erasure_deduce_callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 182 · prototype

```
_boost_type_erasure_callable_size boost::type_erasure::concept_interface::_boost_type_erasure_deduce_callable(typename::boost::type_erasure::as_param<Base,T>::type...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1760315"></a>

## boost::type_erasure::concept_interface::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 186 · function

```
::boost::type_erasure::rebind_any<Base,R>::type boost::type_erasure::concept_interface::operator ()(typename::boost::type_erasure::as_param<Base,T>::type...arg) const
```

AST · строки 186–190

```
188 Возвращает ::boost::type_erasure::call(callable<R(T...), const F>(), *this, ::std::forward<typename ::boost::type_erasure::as_param<Base, T>::type>(arg)...)
```

<a id="sym-1760316"></a>

## callable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 241 · function

```
R callable::apply(F & f BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,T,arg))
```

Границы Ctags · строки 241–244

```
243 Возвращает f(BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_FORWARD, (T, arg)))
```

<a id="sym-1760317"></a>

## callable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/callable.hpp, строка 250 · function

```
void callable::apply(F & f BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,T,arg))
```

Границы Ctags · строки 250–253

```
252 Вызывает f(BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_FORWARD, (T, arg)))
```

<a id="sym-1760318"></a>

## boost::type_erasure::detail::maybe_check_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 49 · function

```
bool boost::type_erasure::detail::maybe_check_table(const T & arg,const Table * & table,boost::mpl::true_)
```

AST · строки 49–59

```
51 Если (table == 0)
52   Записывает в table значение &::boost::type_erasure::detail::access::table(arg)
53   Возвращает true
54 Иначе
55   Возвращает table->template find< ::boost::type_erasure::typeid_<P> >()() == ::boost::type_erasure::detail::access::table(arg). template find< ::boost::type_erasure::typeid_<P> >()()
```

<a id="sym-1760319"></a>

## boost::type_erasure::detail::maybe_check_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 62 · function

```
bool boost::type_erasure::detail::maybe_check_table(const T &,const Table * &,boost::mpl::false_)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-1760320"></a>

## boost::type_erasure::check_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 87 · prototype

```
bool boost::type_erasure::check_match(const binding<Concept> & binding_arg,const Op & f,U &&...args)
```

Комментарий исходника

```
If @ref relaxed is in @c Concept, checks whether the
arguments to @c f match the types specified by
@c binding.  If @ref relaxed is not in @c Concept,
returns true.  If @c binding is not specified, it will
be deduced from the arguments.
```

<a id="sym-1760321"></a>

## boost::type_erasure::check_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 93 · prototype

```
bool boost::type_erasure::check_match(const Op & f,U &&...args)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1761.md#sym-1760325) · [вариант 2](symbols-1761.md#sym-1760326)

Комментарий исходника

```
\overload
```

<a id="sym-1760322"></a>

## boost::type_erasure::detail::check_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 102 · function

```
bool boost::type_erasure::detail::check_table(const::boost::type_erasure::binding<Concept> *,R (*)())
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–105

```
104 Возвращает true
```

<a id="sym-1760323"></a>

## boost::type_erasure::detail::check_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 108 · function

```
bool boost::type_erasure::detail::check_table(const::boost::type_erasure::binding<Concept> * t,R (*)(T0,T...),const U0 & arg0,const U &...arg)
```

AST · строки 108–124

```
114 Операция — typedef typename ::boost::remove_cv< typename ::boost::remove_reference<T0>::type >::type t0;
117 Если (!::boost::type_erasure::detail::maybe_check_table<t0>( arg0, t, ::boost::type_erasure::detail::should_check<Concept, t0>()))
121   Возвращает false
123 Возвращает check_table(t, static_cast<void(*)(T...)>(0), arg...)
```

<a id="sym-1760324"></a>

## boost::type_erasure::check_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 129 · function

```
bool boost::type_erasure::check_match(const::boost::type_erasure::binding<Concept> & table,const Op &,U &&...arg)
```

AST · строки 129–139

```
135 Возвращает ::boost::type_erasure::detail::check_table( &table, static_cast<typename ::boost::type_erasure::detail::get_signature<Op>::type*>(0), arg...)
```

<a id="sym-1760325"></a>

## boost::type_erasure::check_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 147 · function

```
bool boost::type_erasure::check_match(const Op &,U &&...arg)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_PP_IS_ITERATING)
#ifndef BOOST_TYPE_ERASURE_CHECK_MATCH_HPP_INCLUDED
#ifdef BOOST_TYPE_ERASURE_DOXYGEN → #else
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
#ifndef BOOST_TYPE_ERASURE_USE_MP11
```

AST · строки 147–157

```
151 Объявляет — const ::boost::type_erasure::binding< typename ::boost::type_erasure::detail::extract_concept< typename ::boost::type_erasure::detail::get_signature<Op>::type, U...>::type>* p = 0;
155 Возвращает ::boost::type_erasure::detail::check_table( p, static_cast<typename ::boost::type_erasure::detail::get_signature<Op>::type*>(0), arg...)
```

<a id="sym-1760326"></a>

## boost::type_erasure::check_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 178 · function

```
bool boost::type_erasure::check_match(const Op &,U &&...arg)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_PP_IS_ITERATING)
#ifndef BOOST_TYPE_ERASURE_CHECK_MATCH_HPP_INCLUDED
#ifdef BOOST_TYPE_ERASURE_DOXYGEN → #else
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
#ifndef BOOST_TYPE_ERASURE_USE_MP11 → #else
```

AST · строки 178–191

```
182 Объявляет — const ::boost::type_erasure::binding< ::boost::type_erasure::detail::extract_concept_t< ::boost::type_erasure::detail::get_args_t< typename ::boost::type_erasure::detail::get_signature<Op>::type >, ::boost::mp11::mp_list< ::boost::remove_reference_t<U>...> > >* p = 0;
189 Возвращает ::boost::type_erasure::detail::check_table( p, static_cast<typename ::boost::type_erasure::detail::get_signature<Op>::type*>(0), arg...)
```

<a id="sym-1760327"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 232 · function

```
bool detail::BOOST_PP_CAT(check_table,N)
```

AST с фрагментами · строки 232–239

```
237 Вызывает BOOST_PP_REPEAT(N, BOOST_TYPE_ERASURE_CHECK_TABLE, ~) return true
```

<a id="sym-1760328"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 244 · prototype

```
meta:struct detail::BOOST_PP_CAT(do_extract_concept,N)
```

[Разбор связанной реализации](symbols-1761.md#sym-1760329)

<a id="sym-1760329"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 251 · function

```
meta:struct detail::BOOST_PP_CAT(do_extract_concept,N)
```

Границы Ctags · строки 251–258

```
258 Пустое тело функции.
```

<a id="sym-1760330"></a>

## check_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 275 · function

```
bool check_match(const::boost::type_erasure::binding<Concept> & table,const Op & BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 275–285

```
281 Возвращает ::boost::type_erasure::detail::BOOST_PP_CAT(check_table, N)( &table, (typename ::boost::type_erasure::detail::get_signature<Op>::type*)0 BOOST_PP_ENUM_TRAILING_PARAMS(N, arg))
```

<a id="sym-1760331"></a>

## check_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/check_match.hpp, строка 293 · function

```
bool check_match(const Op & BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 293–306

```
297 Объявляет — const ::boost::type_erasure::binding< typename ::boost::type_erasure::detail::BOOST_PP_CAT(do_extract_concept, N)< typename ::boost::type_erasure::detail::get_signature<Op>::type, BOOST_PP_ENUM_PARAMS(N, U)>::type>* p = 0;
302 Возвращает ::boost::type_erasure::detail::BOOST_PP_CAT(check_table, N)( p, (typename ::boost::type_erasure::detail::get_signature<Op>::type*)0 BOOST_PP_ENUM_TRAILING_PARAMS(N, arg))
```

<a id="sym-1760332"></a>

## boost::type_erasure::constructible::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/constructible.hpp, строка 72 · function

```
::boost::type_erasure::detail::storage boost::type_erasure::constructible::apply(T...arg)
```

AST · строки 72–77

```
74 Объявляет — ::boost::type_erasure::detail::storage result;
75 Записывает в result.data значение new R(::std::forward<T>(arg)...)
76 Возвращает result
```

<a id="sym-1760333"></a>

## boost::type_erasure::concept_interface::_boost_type_erasure_deduce_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/constructible.hpp, строка 90 · function

```
::boost::type_erasure::constructible<Tag (T...)> * boost::type_erasure::concept_interface::_boost_type_erasure_deduce_constructor(typename::boost::type_erasure::as_param<Base,T>::type...) const
```

AST · строки 90–94

```
93 Возвращает 0
```

<a id="sym-1760334"></a>

## boost::type_erasure::detail::null_construct::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/constructible.hpp, строка 103 · function

```
::boost::type_erasure::detail::storage boost::type_erasure::detail::null_construct::value(T...)
```

AST · строки 103–108

```
105 Объявляет — ::boost::type_erasure::detail::storage result;
106 Записывает в result.data значение 0
107 Возвращает result
```

<a id="sym-1760335"></a>

## constructible::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/constructible.hpp, строка 153 · function

```
::boost::type_erasure::detail::storage constructible::apply(BOOST_PP_ENUM_BINARY_PARAMS (N,T,arg))
```

AST · строки 153–158

```
155 Объявляет — ::boost::type_erasure::detail::storage result;
156 Записывает в result.data значение new R(BOOST_TYPE_ERASURE_FORWARD(N))
157 Возвращает result
```

<a id="sym-1760336"></a>

## detail::null_construct::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/constructible.hpp, строка 183 · function

```
::boost::type_erasure::detail::storage detail::null_construct::value(BOOST_PP_ENUM_PARAMS (N,T))
```

AST · строки 183–188

```
185 Объявляет — ::boost::type_erasure::detail::storage result;
186 Записывает в result.data значение 0
187 Возвращает result
```

<a id="sym-1760337"></a>

## boost::type_erasure::detail::access::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 47 · function

```
const typename Derived::table_type & boost::type_erasure::detail::access::table(const::boost::type_erasure::any_base<Derived> & arg)
```

AST · строки 47–50

```
49 Возвращает static_cast<const Derived&>(arg).table
```

<a id="sym-1760338"></a>

## boost::type_erasure::detail::access::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 53 · function

```
const::boost::type_erasure::binding<Concept> & boost::type_erasure::detail::access::table(const::boost::type_erasure::param<Concept,T> & arg)
```

Возвращает результат table с аргументами arg._impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает table(arg._impl)
```

<a id="sym-1760339"></a>

## boost::type_erasure::detail::access::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 59 · function

```
const::boost::type_erasure::binding<Concept> & boost::type_erasure::detail::access::table(const::boost::type_erasure::param<Concept,T &> & arg)
```

AST · строки 59–62

```
61 Возвращает arg._impl.table
```

<a id="sym-1760340"></a>

## boost::type_erasure::detail::access::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 66 · function

```
const::boost::type_erasure::binding<Concept> & boost::type_erasure::detail::access::table(const::boost::type_erasure::param<Concept,T &&> & arg)
```

AST · строки 66–69

```
68 Возвращает arg._impl.table
```

<a id="sym-1760341"></a>

## boost::type_erasure::detail::access::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 74 · function

```
const typename any<Concept,T>::table_type & boost::type_erasure::detail::access::table(const::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T>> & arg)
```

AST · строки 74–77

```
76 Возвращает static_cast<const ::boost::type_erasure::any<Concept, T>&>(arg)._boost_type_erasure_table
```

<a id="sym-1760342"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 80 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T>> & arg)
```

AST · строки 80–83

```
82 Возвращает static_cast< ::boost::type_erasure::any<Concept, T>&>(arg)._boost_type_erasure_data
```

<a id="sym-1760343"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 86 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(const::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T>> & arg)
```

AST · строки 86–89

```
88 Возвращает static_cast<const ::boost::type_erasure::any<Concept, T>&>(arg)._boost_type_erasure_data
```

<a id="sym-1760344"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 92 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::access::data(::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T>> && arg)
```

AST · строки 92–95

```
94 Возвращает std::move(static_cast< ::boost::type_erasure::any<Concept, T>&&>(arg)._boost_type_erasure_data)
```

<a id="sym-1760345"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 99 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::any_base<Derived> & arg)
```

AST · строки 99–102

```
101 Возвращает static_cast<Derived&>(arg).data
```

<a id="sym-1760346"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 105 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,const T &>> & arg)
```

AST · строки 105–108

```
107 Возвращает static_cast< ::boost::type_erasure::any<Concept, const T&>&>(arg).data
```

<a id="sym-1760347"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 111 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(const::boost::type_erasure::any_base<Derived> & arg)
```

AST · строки 111–114

```
113 Возвращает static_cast<const Derived&>(arg).data
```

<a id="sym-1760348"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 117 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T &>> & arg)
```

AST · строки 117–120

```
119 Возвращает const_cast< ::boost::type_erasure::detail::storage&>(static_cast< ::boost::type_erasure::any<Concept, T&>&>(arg).data)
```

<a id="sym-1760349"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 123 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(const::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T &>> & arg)
```

AST · строки 123–126

```
125 Возвращает const_cast< ::boost::type_erasure::detail::storage&>(static_cast< const ::boost::type_erasure::any<Concept, T&>&>(arg).data)
```

<a id="sym-1760350"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 129 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(const::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,const T &>> & arg)
```

AST · строки 129–132

```
131 Возвращает static_cast<const ::boost::type_erasure::any<Concept, const T&>&>(arg).data
```

<a id="sym-1760351"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 135 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::param<Concept,T> & arg)
```

Возвращает результат data с аргументами arg._impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает data(arg._impl)
```

<a id="sym-1760352"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 141 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::param<Concept,T &> & arg)
```

AST · строки 141–144

```
143 Возвращает arg._impl.data
```

<a id="sym-1760353"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 147 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::param<Concept,const T &> & arg)
```

AST · строки 147–150

```
149 Возвращает arg._impl.data
```

<a id="sym-1760354"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 153 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(const::boost::type_erasure::param<Concept,T> & arg)
```

Возвращает результат data с аргументами arg._impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает data(arg._impl)
```

<a id="sym-1760355"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 159 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(const::boost::type_erasure::param<Concept,T &> & arg)
```

AST · строки 159–162

```
161 Возвращает arg._impl.data
```

<a id="sym-1760356"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 168 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::access::data(::boost::type_erasure::any_base<Derived> && arg)
```

AST · строки 168–171

```
170 Возвращает std::move(static_cast<Derived&>(arg).data)
```

<a id="sym-1760357"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 174 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::access::data(::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T &&>> & arg)
```

AST · строки 174–177

```
176 Возвращает std::move(static_cast< ::boost::type_erasure::any<Concept, T&&>&>(arg).data)
```

<a id="sym-1760358"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 180 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::access::data(::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T &&>> && arg)
```

AST · строки 180–183

```
182 Возвращает std::move(static_cast< ::boost::type_erasure::any<Concept, T&&>&>(arg).data)
```

<a id="sym-1760359"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 186 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::access::data(const::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T &&>> & arg)
```

AST · строки 186–189

```
188 Возвращает std::move(const_cast< ::boost::type_erasure::detail::storage&>(static_cast< const ::boost::type_erasure::any<Concept, T&&>&>(arg).data))
```

<a id="sym-1760360"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 192 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::any_base<::boost::type_erasure::any<Concept,T &>> && arg)
```

AST · строки 192–195

```
194 Возвращает std::move(static_cast< ::boost::type_erasure::any<Concept, T&>&>(arg).data)
```

<a id="sym-1760361"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 199 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::access::data(::boost::type_erasure::param<Concept,T> && arg)
```

AST · строки 199–202

```
201 Возвращает std::move(data(arg._impl))
```

<a id="sym-1760362"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 205 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::access::data(::boost::type_erasure::param<Concept,T &&> && arg)
```

Возвращает результат std::move с аргументами arg._impl.data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает std::move(arg._impl.data)
```

<a id="sym-1760363"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 211 · function

```
::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::param<Concept,T &> && arg)
```

AST · строки 211–214

```
213 Возвращает arg._impl.data
```

<a id="sym-1760364"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 217 · function

```
const::boost::type_erasure::detail::storage & boost::type_erasure::detail::access::data(::boost::type_erasure::param<Concept,const T &> && arg)
```

AST · строки 217–220

```
219 Возвращает arg._impl.data
```

<a id="sym-1760365"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 223 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::access::data(::boost::type_erasure::param<Concept,T &&> & arg)
```

Возвращает результат std::move с аргументами arg._impl.data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает std::move(arg._impl.data)
```

<a id="sym-1760366"></a>

## boost::type_erasure::detail::access::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/access.hpp, строка 229 · function

```
::boost::type_erasure::detail::storage && boost::type_erasure::detail::access::data(const::boost::type_erasure::param<Concept,T &&> & arg)
```

AST · строки 229–232

```
231 Возвращает std::move(const_cast< ::boost::type_erasure::detail::storage&>(arg._impl.data))
```

<a id="sym-1760367"></a>

## boost::type_erasure::detail::vtable_adapter_impl::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/adapt_to_vtable.hpp, строка 183 · function

```
R boost::type_erasure::detail::vtable_adapter_impl::value(T...arg)
```

AST · строки 183–187

```
185 Возвращает PrimitiveConcept::apply( ::boost::type_erasure::detail::extract<U>(std::forward<T>(arg))...)
```

<a id="sym-1760368"></a>

## boost::type_erasure::detail::vtable_adapter_impl::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/adapt_to_vtable.hpp, строка 194 · function

```
::boost::type_erasure::detail::storage boost::type_erasure::detail::vtable_adapter_impl::value(T...arg)
```

AST · строки 194–198

```
196 Возвращает ::boost::type_erasure::detail::storage( PrimitiveConcept::apply(::boost::type_erasure::detail::extract<U>(std::forward<T>(arg))...))
```

<a id="sym-1760369"></a>

## boost::type_erasure::detail::vtable_adapter_impl::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/adapt_to_vtable.hpp, строка 205 · function

```
::boost::type_erasure::detail::storage boost::type_erasure::detail::vtable_adapter_impl::value(T...arg)
```

AST · строки 205–213

```
207 Объявляет — ::boost::type_erasure::detail::storage result;
208 Объявляет — typename ::boost::remove_reference<R2>::type* p = ::boost::addressof( PrimitiveConcept::apply(::boost::type_erasure::detail::extract<U>(std::forward<T>(arg))...));
211 Записывает в result.data значение const_cast<void*>(static_cast<const void*>(p))
212 Возвращает result
```

<a id="sym-1760370"></a>

## boost::type_erasure::detail::vtable_adapter_impl::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/adapt_to_vtable.hpp, строка 220 · function

```
::boost::type_erasure::detail::storage boost::type_erasure::detail::vtable_adapter_impl::value(T...arg)
```

AST · строки 220–227

```
222 Объявляет — ::boost::type_erasure::detail::storage result;
223 Объявляет — R2 tmp = PrimitiveConcept::apply(::boost::type_erasure::detail::extract<U>(std::forward<T>(arg))...);
224 Объявляет — typename ::boost::remove_reference<R2>::type* p = ::boost::addressof(tmp);
225 Записывает в result.data значение const_cast<void*>(static_cast<const void*>(p))
226 Возвращает result
```

<a id="sym-1760371"></a>

## vtable_adapter::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/adapt_to_vtable.hpp, строка 294 · function

```
R vtable_adapter::value(BOOST_PP_ENUM_BINARY_PARAMS (N,T,arg))
```

AST с фрагментами · строки 294–305

```
296 Ветка препроцессора — #if N > 0
297   Операция — typedef typename ::boost::function_traits< typename ::boost::type_erasure::detail::get_signature< PrimitiveConcept >::type > traits;
303 Возвращает PrimitiveConcept::apply( BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_EXTRACT, ~))
```

<a id="sym-1760372"></a>

## vtable_adapter::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/adapt_to_vtable.hpp, строка 313 · function

```
::boost::type_erasure::detail::storage vtable_adapter::value(BOOST_PP_ENUM_BINARY_PARAMS (N,T,arg))
```

AST с фрагментами · строки 313–325

```
315 Ветка препроцессора — #if N > 0
316   Операция — typedef typename ::boost::function_traits< typename ::boost::type_erasure::detail::get_signature< PrimitiveConcept >::type > traits;
322 Возвращает ::boost::type_erasure::detail::storage( PrimitiveConcept::apply( BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_EXTRACT, ~)))
```

<a id="sym-1760373"></a>

## vtable_adapter::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/adapt_to_vtable.hpp, строка 333 · function

```
::boost::type_erasure::detail::storage vtable_adapter::value(BOOST_PP_ENUM_BINARY_PARAMS (N,T,arg))
```

AST с фрагментами · строки 333–346

```
335 Операция — typedef typename ::boost::function_traits< typename ::boost::type_erasure::detail::get_signature< PrimitiveConcept >::type > traits;
340 Объявляет — ::boost::type_erasure::detail::storage result;
341 Объявляет — typename ::boost::remove_reference<typename traits::result_type>::type* p = ::boost::addressof( PrimitiveConcept::apply(BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_EXTRACT, ~)));
344 Записывает в result.data значение const_cast<void*>(static_cast<const void*>(p))
345 Возвращает result
```

<a id="sym-1760374"></a>

## vtable_adapter::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/adapt_to_vtable.hpp, строка 356 · function

```
::boost::type_erasure::detail::storage vtable_adapter::value(BOOST_PP_ENUM_BINARY_PARAMS (N,T,arg))
```

AST с фрагментами · строки 356–370

```
358 Операция — typedef typename ::boost::function_traits< typename ::boost::type_erasure::detail::get_signature< PrimitiveConcept >::type > traits;
363 Объявляет — ::boost::type_erasure::detail::storage result;
364 Объявляет — typename traits::result_type tmp = PrimitiveConcept::apply(BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_EXTRACT, ~));
366 Объявляет — typename ::boost::remove_reference<typename traits::result_type>::type* p = ::boost::addressof(tmp);
368 Записывает в result.data значение const_cast<void*>(static_cast<const void*>(p))
369 Возвращает result
```

<a id="sym-1760375"></a>

## boost::type_erasure::any_base::_boost_type_erasure_deduce_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/any_base.hpp, строка 24 · function

```
void * boost::type_erasure::any_base::_boost_type_erasure_deduce_constructor(...) const
```

AST · строки 24–24

```
24 Возвращает 0
```

<a id="sym-1760376"></a>

## boost::type_erasure::any_base::_boost_type_erasure_deduce_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/any_base.hpp, строка 25 · function

```
void * boost::type_erasure::any_base::_boost_type_erasure_deduce_assign(...)
```

AST · строки 25–25

```
25 Возвращает 0
```

<a id="sym-1760377"></a>

## _boost_type_erasure_extract_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/construct.hpp, строка 38 · function

```
const table_type & _boost_type_erasure_extract_table(::boost::type_erasure::constructible<R (BOOST_PP_ENUM_PARAMS (N,A))> * BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,& u))
```

Границы Ctags · строки 38–45

```
42 Возвращает *::boost::type_erasure::detail::BOOST_PP_CAT(extract_table, N)( (R(*)(BOOST_PP_ENUM_PARAMS(N, A)))0, BOOST_PP_ENUM_PARAMS(N, u))
```

<a id="sym-1760378"></a>

## _boost_type_erasure_extract_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/construct.hpp, строка 123 · function

```
const table_type & _boost_type_erasure_extract_table(::boost::type_erasure::constructible<R (BOOST_PP_ENUM_PARAMS (N,A))> * BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,& u))
```

Границы Ctags · строки 123–130

```
127 Возвращает *::boost::type_erasure::detail::BOOST_PP_CAT(extract_table, N)( (R(*)(BOOST_PP_ENUM_PARAMS(N, A)))0, BOOST_PP_ENUM_PARAMS(N, u))
```

<a id="sym-1760379"></a>

## any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/construct.hpp, строка 133 · function

```
any(BOOST_PP_ENUM_BINARY_PARAMS (N,const U,& u))
```

AST · строки 133–145

```
134 Инициализирует — : table( _boost_type_erasure_extract_table( false? this->_boost_type_erasure_deduce_constructor(BOOST_PP_ENUM_PARAMS(N, u)) : 0 BOOST_PP_ENUM_TRAILING_PARAMS(N, u) ) ), data(::boost::type_erasure::call( ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(BOOST_PP_ENUM_PARAMS(N, u)) : 0 ), BOOST_PP_ENUM_PARAMS(N, u)) )
145 Пустое тело функции.
```

<a id="sym-1760380"></a>

## any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/construct.hpp, строка 148 · function

```
any(BOOST_PP_ENUM_BINARY_PARAMS (N,U,& u))
```

Границы Ctags · строки 148–160

```
160 Пустое тело функции.
```

<a id="sym-1760381"></a>

## any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/construct.hpp, строка 165 · function

```
any(const binding<Concept> & binding_arg BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,const U,& u))
```

AST · строки 165–176

```
166 Инициализирует — : table(binding_arg), data( ::boost::type_erasure::call( binding_arg, ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(BOOST_PP_ENUM_PARAMS(N, u)) : 0 ) BOOST_PP_ENUM_TRAILING_PARAMS(N, u) ) )
176 Пустое тело функции.
```

<a id="sym-1760382"></a>

## any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/construct.hpp, строка 179 · function

```
any(const binding<Concept> & binding_arg BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,& u))
```

AST · строки 179–190

```
180 Инициализирует — : table(binding_arg), data( ::boost::type_erasure::call( binding_arg, ::boost::type_erasure::detail::make( false? this->_boost_type_erasure_deduce_constructor(BOOST_PP_ENUM_PARAMS(N, u)) : 0 ) BOOST_PP_ENUM_TRAILING_PARAMS(N, u) ) )
190 Пустое тело функции.
```

<a id="sym-1760383"></a>

## any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/construct.hpp, строка 194 · function

```
any(binding<Concept> & binding_arg BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,& u))
```

Границы Ctags · строки 194–205

```
205 Пустое тело функции.
```

<a id="sym-1760384"></a>

## boost::type_erasure::detail::dynamic_binding_impl::dynamic_binding_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/dynamic_vtable.hpp, строка 37 · prototype

```
boost::type_erasure::detail::dynamic_binding_impl::dynamic_binding_impl()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760385"></a>

## boost::type_erasure::detail::dynamic_binding_impl::dynamic_binding_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/dynamic_vtable.hpp, строка 38 · function

```
boost::type_erasure::detail::dynamic_binding_impl::dynamic_binding_impl(const std::type_info * t)
```

AST · строки 38–38

```
38 Инициализирует — : type(t)
38 Пустое тело функции.
```

<a id="sym-1760386"></a>

## boost::type_erasure::detail::append_to_key::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/dynamic_vtable.hpp, строка 49 · function

```
void boost::type_erasure::detail::append_to_key::operator ()(P)
```

AST · строки 49–51

```
50 Вызывает key->push_back(static_cast<const dynamic_binding_impl<P>*>(table)->type)
```

<a id="sym-1760387"></a>

## boost::type_erasure::detail::dynamic_vtable::dynamic_vtable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/dynamic_vtable.hpp, строка 58 · prototype

```
boost::type_erasure::detail::dynamic_vtable::dynamic_vtable()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760388"></a>

## boost::type_erasure::detail::dynamic_vtable::dynamic_vtable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/dynamic_vtable.hpp, строка 59 · function

```
boost::type_erasure::detail::dynamic_vtable::dynamic_vtable(typename dynamic_binding_element<P>::type...t)
```

AST · строки 59–59

```
59 Инициализирует — : dynamic_binding_impl<P>(t)...
59 Пустое тело функции.
```

<a id="sym-1760389"></a>

## boost::type_erasure::detail::dynamic_vtable::lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/dynamic_vtable.hpp, строка 61 · function

```
F::type boost::type_erasure::detail::dynamic_vtable::lookup(F *) const
```

AST · строки 61–76

```
62 Объявляет — key_type key;
63 Ветка препроцессора — #ifndef BOOST_TYPE_ERASURE_USE_MP11
64   Операция — typedef typename ::boost::type_erasure::detail::get_placeholders<F, ::boost::mpl::set0<> >::type placeholders;
65   Ветка препроцессора — #else
66     Операция — typedef typename ::boost::type_erasure::detail::get_placeholders<F, ::boost::mp11::mp_list<> >::type placeholders;
68 Операция — typedef typename ::boost::mpl::fold< placeholders, ::boost::mpl::map0<>, ::boost::type_erasure::detail::counting_map_appender >::type placeholder_map;
73 Вызывает key.push_back(&typeid(typename ::boost::type_erasure::detail::rebind_placeholders<F, placeholder_map>::type))
74 Вызывает ::boost::mpl::for_each<placeholders>(append_to_key<dynamic_vtable>{this, &key})
75 Возвращает reinterpret_cast<typename F::type>(lookup_function_impl(key))
```

<a id="sym-1760390"></a>

## boost::type_erasure::detail::dynamic_vtable::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/dynamic_vtable.hpp, строка 78 · function

```
void boost::type_erasure::detail::dynamic_vtable::init()
```

AST с фрагментами · строки 78–80

```
79 Записывает в *this значение dynamic_vtable(&typeid(typename boost::mpl::at<Bindings, P>::type)...)
```

<a id="sym-1760391"></a>

## boost::type_erasure::detail::dynamic_vtable::convert_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/dynamic_vtable.hpp, строка 82 · function

```
void boost::type_erasure::detail::dynamic_vtable::convert_from(const Src & src)
```

AST · строки 82–90

```
83 Ветка препроцессора — #ifndef BOOST_TYPE_ERASURE_USE_MP11
84   Записывает в *this значение dynamic_vtable( (&src.lookup((::boost::type_erasure::typeid_<typename ::boost::mpl::at<Bindings, P>::type>*)0)())...)
86   Ветка препроцессора — #else
87     Записывает в *this значение dynamic_vtable( (&src.lookup((::boost::type_erasure::typeid_< ::boost::mp11::mp_second< ::boost::mp11::mp_map_find<Bindings, P> > >*)0)())...)
```

<a id="sym-1760392"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/extract_concept.hpp, строка 142 · function

```
meta:struct BOOST_PP_CAT(extract_concept,N)
```

Текст тела в диапазоне Ctags · строки 142–149

```
144 Строка реализации — typedef void concept0;
146 Строка реализации — BOOST_PP_REPEAT(N, BOOST_TYPE_ERASURE_EXTRACT_CONCEPT, ~)
148 Строка реализации — typedef BOOST_PP_CAT(concept, N) type;
```

<a id="sym-1760393"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/instantiate.hpp, строка 130 · function

```
meta:struct BOOST_PP_CAT(instantiate_concept,N)
```

Границы Ctags с фрагментами · строки 130–153

```
131 Операция — template<class Concept, class Map> static void apply(Concept *, Map *) { #if N > 0 typedef typename ::boost::type_erasure::detail::normalize_concept< Concept>::type normalized; typedef typename ::boost::type_erasure::detail::get_placeholder_normalization_map< Concept >::type placeholder_subs; typedef typename ::boost::mpl::transform< normalized, ::boost::type_erasure::detail::rebind_placeholders< ::boost::mpl::_1, typename ::boost::type_erasure::detail::add_deductions< Map, placeholder_subs >::type > >::type concept_sequence; #endif BOOST_PP_REPEAT(N, BOOST_TYPE_ERASURE_INSTANTIATE_IMPL, concept_sequence) }
```

<a id="sym-1760394"></a>

## boost::type_erasure::detail::null_throw::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/null.hpp, строка 48 · function

```
R boost::type_erasure::detail::null_throw::value(T...)
```

AST · строки 48–50

```
49 Вызывает BOOST_THROW_EXCEPTION(::boost::type_erasure::bad_function_call())
```

<a id="sym-1760395"></a>

## null_throw::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/null.hpp, строка 67 · function

```
R null_throw::value(BOOST_PP_ENUM_PARAMS (N,T))
```

AST · строки 67–69

```
68 Вызывает BOOST_THROW_EXCEPTION(::boost::type_erasure::bad_function_call())
```

<a id="sym-1760396"></a>

## boost::type_erasure::detail::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 33 · function

```
boost::type_erasure::detail::storage::storage()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1760397"></a>

## boost::type_erasure::detail::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 35 · function

```
boost::type_erasure::detail::storage::storage(storage & other)
```

AST · строки 35–35

```
35 Инициализирует — : data(other.data)
35 Пустое тело функции.
```

<a id="sym-1760398"></a>

## boost::type_erasure::detail::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 36 · function

```
boost::type_erasure::detail::storage::storage(const storage & other)
```

AST · строки 36–36

```
36 Инициализирует — : data(other.data)
36 Пустое тело функции.
```

<a id="sym-1760399"></a>

## boost::type_erasure::detail::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 37 · function

```
boost::type_erasure::detail::storage::storage(storage && other)
```

AST · строки 37–37

```
37 Инициализирует — : data(other.data)
37 Пустое тело функции.
```

<a id="sym-1760400"></a>

## boost::type_erasure::detail::storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 38 · function

```
storage & boost::type_erasure::detail::storage::operator =(const storage & other)
```

Границы Ctags · строки 38–38

```
38 Записывает в data значение other.data
38 Возвращает *this
```

<a id="sym-1760401"></a>

## boost::type_erasure::detail::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 40 · function

```
boost::type_erasure::detail::storage::storage(T && arg)
```

AST · строки 40–40

```
40 Инициализирует — : data(new typename boost::decay<T>::type(std::forward<T>(arg)))
40 Пустое тело функции.
```

<a id="sym-1760402"></a>

## boost::type_erasure::detail::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 43 · function

```
boost::type_erasure::detail::storage::storage(const T & arg)
```

AST · строки 43–43

```
43 Инициализирует — : data(new typename boost::decay<T>::type(arg))
43 Пустое тело функции.
```

<a id="sym-1760403"></a>

## boost::type_erasure::detail::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 52 · function

```
T boost::type_erasure::detail::extract(T arg)
```

AST · строки 52–52

```
52 Возвращает std::forward<T>(arg)
```

<a id="sym-1760404"></a>

## boost::type_erasure::detail::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 57 · function

```
T boost::type_erasure::detail::extract(T arg)
```

AST · строки 57–57

```
57 Возвращает arg
```

<a id="sym-1760405"></a>

## boost::type_erasure::detail::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 62 · function

```
T boost::type_erasure::detail::extract(storage & arg)
```

AST · строки 62–65

```
64 Возвращает *static_cast<typename ::boost::remove_reference<T>::type*>(arg.data)
```

<a id="sym-1760406"></a>

## boost::type_erasure::detail::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 68 · function

```
T boost::type_erasure::detail::extract(const storage & arg)
```

AST · строки 68–71

```
70 Возвращает *static_cast<const typename ::boost::remove_reference<T>::type*>(arg.data)
```

<a id="sym-1760407"></a>

## boost::type_erasure::detail::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/storage.hpp, строка 76 · function

```
T boost::type_erasure::detail::extract(storage && arg)
```

AST · строки 76–79

```
78 Возвращает std::move(*static_cast<typename ::boost::remove_reference<T>::type*>(arg.data))
```

<a id="sym-1760408"></a>

## boost::type_erasure::detail::vtable_entry::vtable_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 92 · prototype

```
boost::type_erasure::detail::vtable_entry::vtable_entry()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760409"></a>

## boost::type_erasure::detail::vtable_entry::vtable_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 93 · function

```
boost::type_erasure::detail::vtable_entry::vtable_entry(typename T::type arg)
```

AST · строки 93–93

```
93 Инициализирует — : value(arg)
93 Пустое тело функции.
```

<a id="sym-1760410"></a>

## boost::type_erasure::detail::compare_vtable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 102 · function

```
bool boost::type_erasure::detail::compare_vtable::apply(const S &,const S &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–105

```
104 Возвращает true
```

<a id="sym-1760411"></a>

## boost::type_erasure::detail::compare_vtable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 111 · function

```
bool boost::type_erasure::detail::compare_vtable::apply(const S & s1,const S & s2)
```

AST · строки 111–116

```
113 Возвращает static_cast<const vtable_entry<T0>&>(s1).value == static_cast<const vtable_entry<T0>&>(s2).value && compare_vtable<T...>::apply(s1, s2)
```

<a id="sym-1760412"></a>

## boost::type_erasure::detail::vtable_storage::vtable_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 122 · prototype

```
boost::type_erasure::detail::vtable_storage::vtable_storage()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760413"></a>

## boost::type_erasure::detail::vtable_storage::vtable_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 124 · function

```
boost::type_erasure::detail::vtable_storage::vtable_storage(typename T::type...arg)
```

AST · строки 124–125

```
125 Инициализирует — : vtable_entry<T>(arg)...
125 Пустое тело функции.
```

<a id="sym-1760414"></a>

## boost::type_erasure::detail::vtable_storage::convert_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 128 · function

```
void boost::type_erasure::detail::vtable_storage::convert_from(const Src & src)
```

AST · строки 128–135

```
130 Записывает в *this значение vtable_storage( src.lookup( (typename ::boost::type_erasure::detail::rebind_placeholders< T, Bindings >::type*)0)...)
```

<a id="sym-1760415"></a>

## boost::type_erasure::detail::vtable_storage::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 137 · function

```
bool boost::type_erasure::detail::vtable_storage::operator ==(const vtable_storage & other) const
```

AST · строки 137–138

```
138 Возвращает compare_vtable<T...>::apply(*this, other)
```

<a id="sym-1760416"></a>

## boost::type_erasure::detail::vtable_storage::lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 141 · function

```
U::type boost::type_erasure::detail::vtable_storage::lookup(U *) const
```

AST · строки 141–144

```
143 Возвращает static_cast<const vtable_entry<U>*>(this)->value
```

<a id="sym-1760417"></a>

## boost::type_erasure::detail::vtable_storage::vtable_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 152 · prototype

```
boost::type_erasure::detail::vtable_storage::vtable_storage()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1760418"></a>

## boost::type_erasure::detail::vtable_storage::convert_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 155 · function

```
void boost::type_erasure::detail::vtable_storage::convert_from(const Src &)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1760419"></a>

## boost::type_erasure::detail::vtable_storage::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 157 · function

```
bool boost::type_erasure::detail::vtable_storage::operator ==(const vtable_storage &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–158

```
158 Возвращает true
```

<a id="sym-1760420"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 248 · function

```
meta:struct BOOST_PP_CAT(vtable_storage,N)
```

Текст тела в диапазоне Ctags · строки 248–260

```
250 Строка реализации — BOOST_PP_REPEAT(N, BOOST_TYPE_ERASURE_VTABLE_ENTRY, ~)
252 Строка реализации — template<class Bindings, class Src>
253 Строка реализации — void convert_from(const Src& BOOST_PP_EXPR_IF(N, src))
255 Строка реализации — BOOST_PP_REPEAT(N, BOOST_TYPE_ERASURE_CONVERT_ELEMENT, ~)
258 Строка реализации — bool operator==(const BOOST_PP_CAT(vtable_storage, N)& BOOST_PP_EXPR_IF(N, other)) const
259 Строка реализации — { return true BOOST_PP_REPEAT(N, BOOST_TYPE_ERASURE_VTABLE_COMPARE, ~); }
```

<a id="sym-1760421"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 274 · function

```
meta:struct BOOST_PP_CAT(vtable_init,N)
```

Границы Ctags · строки 274–277

```
276 Объявляет — static const Table value;
```

<a id="sym-1760422"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/detail/vtable.hpp, строка 280 · prototype

```
const Table BOOST_PP_CAT(vtable_init,N)
```

[Одноимённые определения макроса](macros.md#macro-120)

<a id="sym-1760423"></a>

## boost::type_erasure::detail::dynamic_any_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_any_cast.hpp, строка 87 · function

```
R boost::type_erasure::detail::dynamic_any_cast_impl(Any && arg,const static_binding<Map> & map)
```

Границы Ctags с фрагментами · строки 87–142

```
93 Операция — typedef typename ::boost::remove_const<typename ::boost::remove_reference<Any>::type>::type src_type;
94 Операция — typedef typename ::boost::type_erasure::detail::normalize_concept< typename ::boost::type_erasure::concept_of<src_type>::type >::type normalized;
97 Операция — typedef typename ::boost::mpl::fold< normalized, #ifndef BOOST_TYPE_ERASURE_USE_MP11 ::boost::mpl::set0<>, #else ::boost::mp11::mp_list<>, #endif ::boost::type_erasure::detail::get_placeholders< ::boost::mpl::_2, ::boost::mpl::_1 > >::type placeholders;
109 Ветка препроцессора — #ifndef BOOST_TYPE_ERASURE_USE_MP11
110   Операция — typedef ::boost::type_erasure::detail::substitution_map< ::boost::mpl::map0<> > identity_map;
111   Ветка препроцессора — #else
112     Операция — typedef ::boost::type_erasure::detail::make_identity_placeholder_map<normalized> identity_map;
114 Объявляет — ::boost::type_erasure::dynamic_binding<placeholders> my_binding( ::boost::type_erasure::binding_of(arg), ::boost::type_erasure::make_binding<identity_map>());
117 Операция — typedef typename ::boost::remove_const< typename ::boost::remove_reference< typename ::boost::type_erasure::placeholder_of<R>::type >::type >::type result_placeholder;
122 Объявляет — ::boost::type_erasure::binding< typename ::boost::type_erasure::concept_of<R>::type> new_binding( my_binding, map);
125 Операция — typedef ::boost::type_erasure::any< typename ::boost::type_erasure::concept_of<R>::type, typename ::boost::type_erasure::detail::make_ref_placeholder< result_placeholder, typename ::boost::type_erasure::placeholder_of<src_type>::type, #ifndef BOOST_NO_CXX11_RVALUE_REFERENCES Any #else Any& #endif >::type > result_ref_type;
137 Ветка препроцессора — #ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
138   Возвращает result_ref_type(std::forward<Any>(arg), new_binding)
139   Ветка препроцессора — #else
140     Возвращает result_ref_type(arg, new_binding)
```

<a id="sym-1760424"></a>

## boost::type_erasure::dynamic_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_any_cast.hpp, строка 184 · prototype

```
R boost::type_erasure::dynamic_any_cast(Any && arg)
```

Комментарий исходника

```
Downcasts or crosscasts an @ref any.

\pre @c R and @c Any must both be specializations of @ref any.
\pre PlaceholderMap must be an MPL map with a key
     for every non-deduced placeholder used by R.
     The value associated with each key should
     be the corresponding placeholder in Any.
\pre The concept of Any must include @ref typeid_, for every
     @ref placeholder which is used by R.

The single argument form can only be used when @c R uses
a single non-deduced placeholder.

\throws bad_any_cast if the concepts used by R were
        not previously registered via a call to
        \register_binding.

Example:
\code
// Assume that typeid_<>, copy_constructible<>, and incrementable<>
// have all been registered for int.
any<mpl::vector<typeid_<>, copy_constructible<> > > x(1);
typedef any<
    mpl::vector<
        typeid_<>,
        copy_constructible<>,
        incrementable<>
    >
> incrementable_any;
auto y = dynamic_any_cast<incrementable_any>(x);
++y;
assert(any_cast<int>(y) == 2);
\endcode
```

<a id="sym-1760425"></a>

## boost::type_erasure::dynamic_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_any_cast.hpp, строка 190 · prototype

```
R boost::type_erasure::dynamic_any_cast(Any && arg,const static_binding<Map> &)
```

Комментарий исходника

```
\overload
```

<a id="sym-1760426"></a>

## boost::type_erasure::dynamic_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_any_cast.hpp, строка 195 · function

```
R boost::type_erasure::dynamic_any_cast(const any<Concept,Tag> & arg)
```

AST · строки 195–199

```
197 Возвращает ::boost::type_erasure::detail::dynamic_any_cast_impl<R>(arg, ::boost::type_erasure::make_binding<typename ::boost::type_erasure::detail::make_result_placeholder_map<R, Tag>::type>())
```

<a id="sym-1760427"></a>

## boost::type_erasure::dynamic_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_any_cast.hpp, строка 202 · function

```
R boost::type_erasure::dynamic_any_cast(any<Concept,Tag> & arg)
```

AST · строки 202–206

```
204 Возвращает ::boost::type_erasure::detail::dynamic_any_cast_impl<R>(arg, ::boost::type_erasure::make_binding<typename ::boost::type_erasure::detail::make_result_placeholder_map<R, Tag>::type>())
```

<a id="sym-1760428"></a>

## boost::type_erasure::dynamic_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_any_cast.hpp, строка 210 · function

```
R boost::type_erasure::dynamic_any_cast(any<Concept,Tag> && arg)
```

AST · строки 210–214

```
212 Возвращает ::boost::type_erasure::detail::dynamic_any_cast_impl<R>(::std::move(arg), ::boost::type_erasure::make_binding<typename ::boost::type_erasure::detail::make_result_placeholder_map<R, Tag>::type>())
```

<a id="sym-1760429"></a>

## boost::type_erasure::dynamic_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_any_cast.hpp, строка 218 · function

```
R boost::type_erasure::dynamic_any_cast(const any<Concept,Tag> & arg,const static_binding<Map> & map)
```

AST · строки 218–221

```
220 Возвращает ::boost::type_erasure::detail::dynamic_any_cast_impl<R>(arg, map)
```

<a id="sym-1760430"></a>

## boost::type_erasure::dynamic_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_any_cast.hpp, строка 224 · function

```
R boost::type_erasure::dynamic_any_cast(any<Concept,Tag> & arg,const static_binding<Map> & map)
```

AST · строки 224–227

```
226 Возвращает ::boost::type_erasure::detail::dynamic_any_cast_impl<R>(arg, map)
```

<a id="sym-1760431"></a>

## boost::type_erasure::dynamic_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_any_cast.hpp, строка 231 · function

```
R boost::type_erasure::dynamic_any_cast(any<Concept,Tag> && arg,const static_binding<Map> & map)
```

AST · строки 231–234

```
233 Возвращает ::boost::type_erasure::detail::dynamic_any_cast_impl<R>(::std::move(arg), map)
```

<a id="sym-1760432"></a>

## boost::type_erasure::dynamic_binding::dynamic_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_binding.hpp, строка 28 · function

```
boost::type_erasure::dynamic_binding::dynamic_binding(const static_binding<Map> &)
```

AST · строки 28–31

```
30 Вызывает impl.template init<Map>()
```

<a id="sym-1760433"></a>

## boost::type_erasure::dynamic_binding::dynamic_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/dynamic_binding.hpp, строка 33 · function

```
boost::type_erasure::dynamic_binding::dynamic_binding(const binding<Concept> & other,const static_binding<Map> &)
```

AST · строки 33–36

```
35 Вызывает impl.template convert_from<Map>(*other.impl.table)
```

<a id="sym-1760434"></a>

## boost::type_erasure::bad_function_call::bad_function_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/exception.hpp, строка 31 · function

```
boost::type_erasure::bad_function_call::bad_function_call()
```

AST · строки 31–31

```
31 Инициализирует — : ::std::invalid_argument("bad_function_call")
31 Пустое тело функции.
```

<a id="sym-1760435"></a>

## boost::type_erasure::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/is_empty.hpp, строка 21 · function

```
bool boost::type_erasure::is_empty(const T & arg)
```

AST · строки 21–23

```
22 Возвращает ::boost::type_erasure::detail::access::data(arg).data == 0
```

<a id="sym-1760436"></a>

## boost::type_erasure::dereferenceable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 131 · function

```
R boost::type_erasure::dereferenceable::apply(const T & arg)
```

AST · строки 131–131

```
131 Возвращает *arg
```

<a id="sym-1760437"></a>

## boost::type_erasure::concept_interface::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 139 · function

```
::boost::type_erasure::rebind_any<Base,R>::type boost::type_erasure::concept_interface::operator *() const
```

AST · строки 139–142

```
141 Возвращает ::boost::type_erasure::call(dereferenceable<R, T>(), *this)
```

<a id="sym-1760438"></a>

## boost::type_erasure::equality_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 256 · function

```
bool boost::type_erasure::equality_comparable::apply(const T & lhs,const U & rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 256–256

```
256 Возвращает lhs == rhs
```

<a id="sym-1760439"></a>

## boost::type_erasure::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 264 · function

```
bool boost::type_erasure::operator ==(const typename derived<Base>::type & lhs,typename as_param<Base,const U &>::type rhs)
```

AST · строки 264–272

```
267 Если (::boost::type_erasure::check_match(equality_comparable<T, U>(), lhs, rhs))
268   Возвращает ::boost::type_erasure::unchecked_call(equality_comparable<T, U>(), lhs, rhs)
269 Иначе
270   Возвращает false
```

<a id="sym-1760440"></a>

## boost::type_erasure::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 273 · function

```
bool boost::type_erasure::operator !=(const typename derived<Base>::type & lhs,typename as_param<Base,const U &>::type rhs)
```

AST · строки 273–277

```
276 Возвращает !(lhs == rhs)
```

<a id="sym-1760441"></a>

## boost::type_erasure::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 288 · function

```
bool boost::type_erasure::operator ==(const T & lhs,const typename derived<Base>::type & rhs)
```

AST · строки 288–291

```
290 Возвращает ::boost::type_erasure::call(equality_comparable<T, U>(), lhs, rhs)
```

<a id="sym-1760442"></a>

## boost::type_erasure::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 292 · function

```
bool boost::type_erasure::operator !=(const T & lhs,const typename derived<Base>::type & rhs)
```

AST · строки 292–295

```
294 Возвращает !(lhs == rhs)
```

<a id="sym-1760443"></a>

## boost::type_erasure::less_than_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 303 · function

```
bool boost::type_erasure::less_than_comparable::apply(const T & lhs,const U & rhs)
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.

AST · строки 303–303

```
303 Возвращает lhs < rhs
```

<a id="sym-1760444"></a>

## boost::type_erasure::detail::less_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 309 · function

```
bool boost::type_erasure::detail::less_impl(const F & f,const T & lhs,const U & rhs,::boost::mpl::true_)
```

AST · строки 309–322

```
311 Если (::boost::type_erasure::check_match(f, lhs, rhs))
312   Возвращает ::boost::type_erasure::unchecked_call(f, lhs, rhs)
313 Иначе
314   Возвращает ::boost::type_erasure::typeid_of( static_cast<const typename derived<T>::type&>(lhs) ).before( ::boost::type_erasure::typeid_of( static_cast<const typename derived<U>::type&>(rhs) ) ) != false
```

<a id="sym-1760445"></a>

## boost::type_erasure::detail::less_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 325 · function

```
bool boost::type_erasure::detail::less_impl(const F & f,const T & lhs,const U & rhs,::boost::mpl::false_)
```

AST · строки 325–328

```
327 Возвращает ::boost::type_erasure::call(f, lhs, rhs)
```

<a id="sym-1760446"></a>

## boost::type_erasure::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 337 · function

```
bool boost::type_erasure::operator <(const typename derived<Base>::type & lhs,typename as_param<Base,const T &>::type rhs)
```

AST · строки 337–345

```
340 Возвращает ::boost::type_erasure::detail::less_impl( less_than_comparable<T, T>(), lhs, rhs, ::boost::type_erasure::is_relaxed< typename ::boost::type_erasure::concept_of<Base>::type>())
```

<a id="sym-1760447"></a>

## boost::type_erasure::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 346 · function

```
bool boost::type_erasure::operator >=(const typename derived<Base>::type & lhs,typename as_param<Base,const T &>::type rhs)
```

AST · строки 346–350

```
349 Возвращает !(lhs < rhs)
```

<a id="sym-1760448"></a>

## boost::type_erasure::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 351 · function

```
bool boost::type_erasure::operator >(typename as_param<Base,const T &>::type lhs,const typename derived<Base>::type & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 351–355

```
354 Возвращает rhs < lhs
```

<a id="sym-1760449"></a>

## boost::type_erasure::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 356 · function

```
bool boost::type_erasure::operator <=(typename as_param<Base,const T &>::type lhs,const typename derived<Base>::type & rhs)
```

AST · строки 356–360

```
359 Возвращает !(rhs < lhs)
```

<a id="sym-1760450"></a>

## boost::type_erasure::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 366 · function

```
bool boost::type_erasure::operator <(const typename derived<Base>::type & lhs,typename as_param<Base,const U &>::type rhs)
```

AST · строки 366–370

```
369 Возвращает ::boost::type_erasure::call(less_than_comparable<T, U>(), lhs, rhs)
```

<a id="sym-1760451"></a>

## boost::type_erasure::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 371 · function

```
bool boost::type_erasure::operator >=(const typename derived<Base>::type & lhs,typename as_param<Base,const U &>::type rhs)
```

AST · строки 371–375

```
374 Возвращает !(lhs < rhs)
```

<a id="sym-1760452"></a>

## boost::type_erasure::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 376 · function

```
bool boost::type_erasure::operator >(typename as_param<Base,const U &>::type lhs,const typename derived<Base>::type & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 376–380

```
379 Возвращает rhs < lhs
```

<a id="sym-1760453"></a>

## boost::type_erasure::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 381 · function

```
bool boost::type_erasure::operator <=(typename as_param<Base,const U &>::type lhs,const typename derived<Base>::type & rhs)
```

AST · строки 381–385

```
384 Возвращает !(rhs < lhs)
```

<a id="sym-1760454"></a>

## boost::type_erasure::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 396 · function

```
bool boost::type_erasure::operator <(const T & lhs,const typename derived<Base>::type & rhs)
```

AST · строки 396–399

```
398 Возвращает ::boost::type_erasure::call(less_than_comparable<T, U>(), lhs, rhs)
```

<a id="sym-1760455"></a>

## boost::type_erasure::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 400 · function

```
bool boost::type_erasure::operator >=(const T & lhs,const typename derived<Base>::type & rhs)
```

AST · строки 400–403

```
402 Возвращает !(lhs < rhs)
```

<a id="sym-1760456"></a>

## boost::type_erasure::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 404 · function

```
bool boost::type_erasure::operator >(const typename derived<Base>::type & lhs,const T & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 404–407

```
406 Возвращает rhs < lhs
```

<a id="sym-1760457"></a>

## boost::type_erasure::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 408 · function

```
bool boost::type_erasure::operator <=(const typename derived<Base>::type & lhs,const T & rhs)
```

AST · строки 408–411

```
410 Возвращает !(rhs < lhs)
```

<a id="sym-1760458"></a>

## boost::type_erasure::subscriptable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 419 · function

```
R boost::type_erasure::subscriptable::apply(T & arg,const N & index)
```

Возвращает результат индексирования arg значением index. Проверка допустимости индекса внутри оператора [] зависит от типа arg.

AST · строки 419–419

```
419 Возвращает arg[index]
```

<a id="sym-1760459"></a>

## boost::type_erasure::concept_interface::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 431 · function

```
::boost::type_erasure::rebind_any<Base,R>::type boost::type_erasure::concept_interface::operator [](typename::boost::type_erasure::as_param<Base,const N &>::type index)
```

AST · строки 431–435

```
434 Возвращает ::boost::type_erasure::call(subscriptable<R, T, N>(), *this, index)
```

<a id="sym-1760460"></a>

## boost::type_erasure::concept_interface::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 445 · function

```
::boost::type_erasure::rebind_any<Base,R>::type boost::type_erasure::concept_interface::operator [](typename::boost::type_erasure::as_param<Base,const N &>::type index) const
```

AST · строки 445–449

```
448 Возвращает ::boost::type_erasure::call(subscriptable<R, const T, N>(), *this, index)
```

<a id="sym-1760461"></a>

## boost::type_erasure::ostreamable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 461 · function

```
void boost::type_erasure::ostreamable::apply(Os & out,const T & arg)
```

AST · строки 461–461

```
461 Операция — out << arg
```

<a id="sym-1760462"></a>

## boost::type_erasure::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 470 · function

```
detail::non_const_this_param<Base>::type & boost::type_erasure::operator <<(typename detail::non_const_this_param<Base>::type & lhs,typename::boost::type_erasure::as_param<Base,const T &>::type rhs)
```

AST · строки 470–475

```
473 Вызывает ::boost::type_erasure::call(ostreamable<Os, T>(), lhs, rhs)
474 Возвращает lhs
```

<a id="sym-1760463"></a>

## boost::type_erasure::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 487 · function

```
Os & boost::type_erasure::operator <<(Os & lhs,const typename::boost::type_erasure::derived<Base>::type & rhs)
```

AST · строки 487–492

```
490 Вызывает ::boost::type_erasure::call(ostreamable<Os, T>(), lhs, rhs)
491 Возвращает lhs
```

<a id="sym-1760464"></a>

## boost::type_erasure::istreamable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 504 · function

```
void boost::type_erasure::istreamable::apply(Is & out,T & arg)
```

AST · строки 504–504

```
504 Операция — out >> arg
```

<a id="sym-1760465"></a>

## boost::type_erasure::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 514 · function

```
detail::non_const_this_param<Base>::type & boost::type_erasure::operator >>(typename detail::non_const_this_param<Base>::type & lhs,typename::boost::type_erasure::as_param<Base,T &>::type rhs)
```

AST · строки 514–519

```
517 Вызывает ::boost::type_erasure::call(istreamable<Is, T>(), lhs, rhs)
518 Возвращает lhs
```

<a id="sym-1760466"></a>

## boost::type_erasure::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/operators.hpp, строка 531 · function

```
Is & boost::type_erasure::operator >>(Is & lhs,typename::boost::type_erasure::derived<Base>::type & rhs)
```

AST · строки 531–536

```
534 Вызывает ::boost::type_erasure::call(istreamable<Is, T>(), lhs, rhs)
535 Возвращает lhs
```

<a id="sym-1760467"></a>

## boost::type_erasure::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 131 · function

```
boost::type_erasure::param::param(any<Concept,U> & a,typename boost::enable_if<::boost::type_erasure::detail::placeholder_conversion<U,T>>::type * =0)
```

Границы Ctags · строки 131–139

```
139 Пустое тело функции.
```

<a id="sym-1760468"></a>

## boost::type_erasure::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 141 · function

```
boost::type_erasure::param::param(const any<Concept,U> & a,typename boost::enable_if<::boost::type_erasure::detail::placeholder_conversion<typename::boost::add_const<U>::type,T>>::type * =0)
```

AST · строки 141–152

```
151 Инициализирует — : _impl(a)
152 Пустое тело функции.
```

<a id="sym-1760469"></a>

## boost::type_erasure::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 155 · function

```
boost::type_erasure::param::param(any<Concept,U> && a,typename boost::enable_if<::boost::type_erasure::detail::placeholder_conversion<U &&,T>>::type * =0)
```

Границы Ctags · строки 155–166

```
166 Пустое тело функции.
```

<a id="sym-1760470"></a>

## boost::type_erasure::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 170 · function

```
boost::type_erasure::param::param(const::boost::type_erasure::detail::storage & data,const::boost::type_erasure::binding<Concept> & table)
```

AST · строки 170–173

```
172 Инициализирует — : _impl(data, table)
173 Пустое тело функции.
```

<a id="sym-1760471"></a>

## boost::type_erasure::param::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 176 · function

```
any<Concept,T> boost::type_erasure::param::get() const
```

AST · строки 176–176

```
176 Возвращает _impl
```

<a id="sym-1760472"></a>

## boost::type_erasure::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 194 · function

```
boost::type_erasure::param::param(const::boost::type_erasure::detail::storage & data,const::boost::type_erasure::binding<Concept> & table)
```

AST · строки 194–197

```
196 Инициализирует — : _impl(data, table)
197 Пустое тело функции.
```

<a id="sym-1760473"></a>

## boost::type_erasure::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 199 · function

```
boost::type_erasure::param::param(U & u,typename boost::enable_if<::boost::is_same<U,const any<Concept,T>>>::type * =0)
```

AST · строки 199–199

```
199 Инициализирует — : _impl(u)
199 Пустое тело функции.
```

<a id="sym-1760474"></a>

## boost::type_erasure::param::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 200 · function

```
any<Concept,const T &> boost::type_erasure::param::get() const
```

AST · строки 200–200

```
200 Возвращает _impl
```

<a id="sym-1760475"></a>

## boost::type_erasure::param::_impl_t::_impl_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 203 · function

```
boost::type_erasure::param::_impl_t::_impl_t(const::boost::type_erasure::detail::storage & data_,const::boost::type_erasure::binding<Concept> & table_)
```

AST · строки 203–206

```
205 Инициализирует — : table(table_), data(data_)
206 Пустое тело функции.
```

<a id="sym-1760476"></a>

## boost::type_erasure::param::_impl_t::_impl_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 207 · function

```
boost::type_erasure::param::_impl_t::_impl_t(const any<Concept,T> & u)
```

AST · строки 207–210

```
208 Инициализирует — : table(::boost::type_erasure::detail::access::table(u)), data(::boost::type_erasure::detail::access::data(u))
210 Пустое тело функции.
```

<a id="sym-1760477"></a>

## boost::type_erasure::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 230 · function

```
boost::type_erasure::param::param(const::boost::type_erasure::detail::storage & data,const::boost::type_erasure::binding<Concept> & table)
```

AST · строки 230–233

```
232 Инициализирует — : param<Concept, const T&>(data, table)
233 Пустое тело функции.
```

<a id="sym-1760478"></a>

## boost::type_erasure::param::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 234 · function

```
any<Concept,T &> boost::type_erasure::param::get() const
```

AST · строки 234–239

```
236 Возвращает any<Concept, T&>( ::boost::type_erasure::detail::access::data(this->_impl), ::boost::type_erasure::detail::access::table(this->_impl))
```

<a id="sym-1760479"></a>

## boost::type_erasure::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 255 · function

```
boost::type_erasure::param::param(const::boost::type_erasure::detail::storage & data,const::boost::type_erasure::binding<Concept> & table)
```

AST · строки 255–258

```
257 Инициализирует — : param<Concept, const T&>(data, table)
258 Пустое тело функции.
```

<a id="sym-1760480"></a>

## boost::type_erasure::param::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/param.hpp, строка 259 · function

```
any<Concept,T &&> boost::type_erasure::param::get() const
```

AST · строки 259–264

```
261 Возвращает any<Concept, T&&>( ::boost::type_erasure::detail::access::data(this->_impl), ::boost::type_erasure::detail::access::table(this->_impl))
```

<a id="sym-1760481"></a>

## boost::type_erasure::detail::register_function_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/register_binding.hpp, строка 48 · prototype

```
BOOST_TYPE_ERASURE_DECL void boost::type_erasure::detail::register_function_impl(const key_type & key,value_type fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760482"></a>

## boost::type_erasure::detail::lookup_function_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/register_binding.hpp, строка 49 · prototype

```
BOOST_TYPE_ERASURE_DECL value_type boost::type_erasure::detail::lookup_function_impl(const key_type & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760483"></a>

## boost::type_erasure::detail::append_to_key_static::append_to_key_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/register_binding.hpp, строка 53 · function

```
boost::type_erasure::detail::append_to_key_static::append_to_key_static(key_type * k)
```

AST · строки 53–53

```
53 Инициализирует — : key(k)
53 Пустое тело функции.
```

<a id="sym-1760484"></a>

## boost::type_erasure::detail::append_to_key_static::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/register_binding.hpp, строка 55 · function

```
void boost::type_erasure::detail::append_to_key_static::operator ()(P)
```

AST · строки 55–61

```
56 Ветка препроцессора — #ifndef BOOST_TYPE_ERASURE_USE_MP11
57   Вызывает key->push_back(&typeid(typename ::boost::mpl::at<Map, P>::type))
58   Ветка препроцессора — #else
59     Вызывает key->push_back(&typeid(::boost::mp11::mp_second< ::boost::mp11::mp_map_find<Map, P> >))
```

<a id="sym-1760485"></a>

## boost::type_erasure::detail::register_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/register_binding.hpp, строка 99 · function

```
void boost::type_erasure::detail::register_function::operator ()(F)
```

AST · строки 99–115

```
100 Объявляет — key_type key;
101 Ветка препроцессора — #ifndef BOOST_TYPE_ERASURE_USE_MP11
102   Операция — typedef typename ::boost::type_erasure::detail::get_placeholders<F, ::boost::mpl::set0<> >::type placeholders;
103   Ветка препроцессора — #else
104     Операция — typedef typename ::boost::type_erasure::detail::get_placeholders<F, ::boost::mp11::mp_list<> >::type placeholders;
106 Операция — typedef typename ::boost::mpl::fold< placeholders, ::boost::mpl::map0<>, ::boost::type_erasure::detail::counting_map_appender >::type placeholder_map;
111 Вызывает key.push_back(&typeid(typename ::boost::type_erasure::detail::rebind_placeholders<F, placeholder_map>::type))
112 Вызывает ::boost::mpl::for_each<placeholders>(append_to_key_static<Map>(&key))
113 Объявляет — value_type fn = reinterpret_cast<value_type>(&::boost::type_erasure::detail::rebind_placeholders<F, Map>::type::value);
114 Вызывает ::boost::type_erasure::detail::register_function_impl(key, fn)
```

<a id="sym-1760486"></a>

## boost::type_erasure::register_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/register_binding.hpp, строка 125 · function

```
void boost::type_erasure::register_binding(const static_binding<Map> &)
```

AST · строки 125–138

```
127 Операция — typedef typename ::boost::type_erasure::detail::normalize_concept< Concept >::type normalized;
130 Операция — typedef typename ::boost::mpl::transform<normalized, ::boost::type_erasure::detail::maybe_adapt_to_vtable< ::boost::mpl::_1> >::type actual_concept;
133 Операция — typedef typename ::boost::type_erasure::detail::get_placeholder_normalization_map< Concept >::type placeholder_subs;
136 Операция — typedef typename ::boost::type_erasure::detail::add_deductions<Map, placeholder_subs>::type actual_map;
137 Вызывает ::boost::mpl::for_each<actual_concept>(::boost::type_erasure::detail::register_function<actual_map>())
```

<a id="sym-1760487"></a>

## boost::type_erasure::register_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/register_binding.hpp, строка 144 · function

```
void boost::type_erasure::register_binding()
```

AST с фрагментами · строки 144–176

```
147 Операция — typedef typename ::boost::type_erasure::detail::normalize_concept_impl<Concept>::type normalized;
148 Операция — typedef typename normalized::first basic;
149 Операция — typedef typename ::boost::mpl::fold< basic, #ifndef BOOST_TYPE_ERASURE_USE_MP11 ::boost::mpl::set0<>, #else ::boost::mp11::mp_list<>, #endif ::boost::type_erasure::detail::get_placeholders< ::boost::mpl::_2, ::boost::mpl::_1> >::type all_placeholders;
159 Операция — typedef typename ::boost::mpl::fold< typename normalized::second, ::boost::mpl::set0<>, ::boost::mpl::insert< ::boost::mpl::_1, ::boost::mpl::second< ::boost::mpl::_2> > >::type xtra_deduced;
164 Операция — typedef typename ::boost::mpl::remove_if< all_placeholders, ::boost::mpl::or_< ::boost::type_erasure::detail::is_deduced< ::boost::mpl::_1>, ::boost::mpl::has_key<xtra_deduced, ::boost::mpl::_1> >, ::boost::mpl::back_inserter< ::boost::mpl::vector0<> > >::type unknown_placeholders;
173 Вызывает BOOST_MPL_ASSERT((boost::mpl::equal_to<boost::mpl::size<unknown_placeholders>, boost::mpl::int_<1> >))
174 Вызывает register_binding<Concept>(::boost::type_erasure::make_binding< ::boost::mpl::map< ::boost::mpl::pair<typename ::boost::mpl::front<unknown_placeholders>::type, T> > >())
```

<a id="sym-1760488"></a>

## boost::type_erasure::require_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 55 · prototype

```
void boost::type_erasure::require_match(const binding<Concept> & binding_arg,const Op & f,U &&...args)
```

Комментарий исходника

```
Checks that the actual types stored in all the @ref any
arguments match the types specified by @c binding.  If
they do not match then,
- If @ref relaxed is in @c Concept, throws @ref bad_function_call.
- Otherwise the behavior is undefined.

If @c binding is not specified, it will be deduced from
the arguments.

\post \call<code>(binding, f, args...)</code> is valid.
```

<a id="sym-1760489"></a>

## boost::type_erasure::require_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 61 · prototype

```
void boost::type_erasure::require_match(const Op & f,U &&...args)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1761.md#sym-1760495) · [вариант 2](symbols-1761.md#sym-1760496)

Комментарий исходника

```
\overload
```

<a id="sym-1760490"></a>

## boost::type_erasure::detail::require_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 70 · function

```
void boost::type_erasure::detail::require_match_impl(::boost::mpl::true_,const::boost::type_erasure::binding<Concept> & table,const Op & op,U &&...arg)
```

AST · строки 70–79

```
76 Если (!::boost::type_erasure::check_match(table, op, std::forward<U>(arg)...))
77   Вызывает BOOST_THROW_EXCEPTION(::boost::type_erasure::bad_function_call())
```

<a id="sym-1760491"></a>

## boost::type_erasure::detail::require_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 82 · function

```
void boost::type_erasure::detail::require_match_impl(::boost::mpl::false_,const::boost::type_erasure::binding<Concept> &,const Op &,U &&...)
```

AST · строки 82–87

```
87 Пустое тело функции.
```

<a id="sym-1760492"></a>

## boost::type_erasure::detail::require_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 90 · function

```
void boost::type_erasure::detail::require_match_impl(::boost::mpl::true_,const Op & op,U &&...arg)
```

AST · строки 90–98

```
95 Если (!::boost::type_erasure::check_match(op, ::std::forward<U>(arg)...))
96   Вызывает BOOST_THROW_EXCEPTION(::boost::type_erasure::bad_function_call())
```

<a id="sym-1760493"></a>

## boost::type_erasure::detail::require_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 101 · function

```
void boost::type_erasure::detail::require_match_impl(::boost::mpl::false_,const Op &,U &&...)
```

AST · строки 101–105

```
105 Пустое тело функции.
```

<a id="sym-1760494"></a>

## boost::type_erasure::require_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 110 · function

```
void boost::type_erasure::require_match(const::boost::type_erasure::binding<Concept> & table,const Op & op,U &&...arg)
```

AST · строки 110–117

```
115 Объявляет — ::boost::type_erasure::is_relaxed<Concept> cond;
116 Вызывает ::boost::type_erasure::detail::require_match_impl(cond, table, op, ::std::forward<U>(arg)...)
```

<a id="sym-1760495"></a>

## boost::type_erasure::require_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 122 · function

```
void boost::type_erasure::require_match(const Op & op,U &&...arg)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_PP_IS_ITERATING)
#ifndef BOOST_TYPE_ERASURE_REQUIRE_MATCH_HPP_INCLUDED
#ifdef BOOST_TYPE_ERASURE_DOXYGEN → #else
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
#ifndef BOOST_TYPE_ERASURE_USE_MP11
```

AST · строки 122–132

```
126 Объявляет — ::boost::type_erasure::is_relaxed< typename ::boost::type_erasure::detail::extract_concept< typename ::boost::type_erasure::detail::get_signature<Op>::type, U...>::type > cond;
131 Вызывает ::boost::type_erasure::detail::require_match_impl(cond, op, ::std::forward<U>(arg)...)
```

<a id="sym-1760496"></a>

## boost::type_erasure::require_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 137 · function

```
void boost::type_erasure::require_match(const Op & op,U &&...arg)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_PP_IS_ITERATING)
#ifndef BOOST_TYPE_ERASURE_REQUIRE_MATCH_HPP_INCLUDED
#ifdef BOOST_TYPE_ERASURE_DOXYGEN → #else
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
#ifndef BOOST_TYPE_ERASURE_USE_MP11 → #else
```

AST · строки 137–149

```
141 Операция — ::boost::type_erasure::is_relaxed< ::boost::type_erasure::detail::extract_concept_t< ::boost::type_erasure::detail::get_args_t< typename ::boost::type_erasure::detail::get_signature<Op>::type >, ::boost::mp11::mp_list< ::boost::remove_reference_t<U>...> > > cond
148 Вызывает ::boost::type_erasure::detail::require_match_impl(cond, op, ::std::forward<U>(arg)...)
```

<a id="sym-1760497"></a>

## detail::require_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 188 · function

```
void detail::require_match_impl(::boost::mpl::true_,const::boost::type_erasure::binding<Concept> & table,const Op & op BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 188–198

```
194 Если (!::boost::type_erasure::check_match (table, op BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg)))
196   Вызывает BOOST_THROW_EXCEPTION(::boost::type_erasure::bad_function_call())
```

<a id="sym-1760498"></a>

## detail::require_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 205 · function

```
void detail::require_match_impl(::boost::mpl::false_,const::boost::type_erasure::binding<Concept> &,const Op & BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF BOOST_PP_INTERCEPT))
```

AST · строки 205–210

```
210 Пустое тело функции.
```

<a id="sym-1760499"></a>

## detail::require_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 218 · function

```
void detail::require_match_impl(::boost::mpl::true_,const Op & op BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 218–227

```
223 Если (!::boost::type_erasure::check_match (op BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg)))
225   Вызывает BOOST_THROW_EXCEPTION(::boost::type_erasure::bad_function_call())
```

<a id="sym-1760500"></a>

## detail::require_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 233 · function

```
void detail::require_match_impl(::boost::mpl::false_,const Op & BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF BOOST_PP_INTERCEPT))
```

AST · строки 233–237

```
237 Пустое тело функции.
```

<a id="sym-1760501"></a>

## require_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 248 · function

```
void require_match(const::boost::type_erasure::binding<Concept> & table,const Op & op BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 248–256

```
253 Объявляет — ::boost::type_erasure::is_relaxed<Concept> cond;
254 Фрагмент с неоднозначным синтаксисом — ::boost::type_erasure::detail::require_match_impl (cond, table, op BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg))
255 Операция — ;
```

<a id="sym-1760502"></a>

## require_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/require_match.hpp, строка 264 · function

```
void require_match(const Op & op BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,RREF arg))
```

AST с фрагментами · строки 264–275

```
268 Операция — ::boost::type_erasure::is_relaxed< typename ::boost::type_erasure::detail::BOOST_PP_CAT(do_extract_concept, N)< typename ::boost::type_erasure::detail::get_signature<Op>::type, BOOST_PP_ENUM_PARAMS(N, U)>::type > cond
273 Фрагмент с неоднозначным синтаксисом — ::boost::type_erasure::detail::require_match_impl (cond, op BOOST_TYPE_ERASURE_FORWARD_ARGS(N, U, arg))
274 Операция — ;
```

<a id="sym-1760503"></a>

## boost::type_erasure::make_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/static_binding.hpp, строка 31 · function

```
static_binding<Map> boost::type_erasure::make_binding()
```

AST · строки 31–31

```
31 Возвращает static_binding<Map>()
```

<a id="sym-1760504"></a>

## boost::type_erasure::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 43 · prototype

```
boost::type_erasure::tuple::tuple(U &&...args)
```

[Разбор связанной реализации](symbols-1761.md#sym-1760515)

Комментарий исходника

```
Constructs a tuple.  Each element of @c args will
be used to initialize the corresponding @ref any member.
The @ref binding for the tuple elements is determined
by mapping the placeholders in @c T to the corresponding
types in @c U.
```

<a id="sym-1760505"></a>

## boost::type_erasure::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 50 · prototype

```
any<Concept,TN> & boost::type_erasure::get(tuple<Concept,T...> & arg)
```

Комментарий исходника

```
Returns the Nth @ref any in the tuple.
```

<a id="sym-1760506"></a>

## boost::type_erasure::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 53 · prototype

```
const any<Concept,TN> & boost::type_erasure::get(const tuple<Concept,T...> & arg)
```

Комментарий исходника

```
\overload
```

<a id="sym-1760507"></a>

## boost::type_erasure::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 83 · function

```
boost::type_erasure::cons::cons(const Binding &)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1760508"></a>

## boost::type_erasure::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 92 · function

```
boost::type_erasure::cons::cons(const Binding & b,U0 && u0,U &&...u)
```

AST · строки 92–95

```
93 Инициализирует — : value(std::forward<U0>(u0), b), rest(b, std::forward<U>(u)...)
95 Пустое тело функции.
```

<a id="sym-1760509"></a>

## boost::type_erasure::detail::cons_advance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 106 · function

```
const type & boost::type_erasure::detail::cons_advance::call(const Cons & c)
```

Границы Ctags · строки 106–109

```
108 Возвращает cons_advance<N-1, Cons>::call(c).rest
```

<a id="sym-1760510"></a>

## boost::type_erasure::detail::cons_advance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 116 · function

```
const type & boost::type_erasure::detail::cons_advance::call(const Cons & c)
```

Границы Ctags · строки 116–119

```
118 Возвращает c
```

<a id="sym-1760511"></a>

## boost::type_erasure::tuple_iterator::tuple_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 152 · function

```
boost::type_erasure::tuple_iterator::tuple_iterator(Tuple & t_arg)
```

AST · строки 152–152

```
152 Инициализирует — : t(&t_arg)
152 Пустое тело функции.
```

<a id="sym-1760512"></a>

## boost::type_erasure::tuple_iterator::deref::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 162 · function

```
type boost::type_erasure::tuple_iterator::deref::call(It it)
```

AST · строки 162–165

```
164 Возвращает Tuple::template at<Tuple, mpl::int_<N> >::call(*it.t)
```

<a id="sym-1760513"></a>

## boost::type_erasure::tuple_iterator::advance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 171 · function

```
type boost::type_erasure::tuple_iterator::advance::call(It it)
```

Возвращает результат type с аргументами *it.t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает type(*it.t)
```

<a id="sym-1760514"></a>

## boost::type_erasure::tuple_iterator::distance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 184 · function

```
type boost::type_erasure::tuple_iterator::distance::call(It1,It2)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает type()
```

<a id="sym-1760515"></a>

## boost::type_erasure::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 199 · function

```
boost::type_erasure::tuple::tuple(U &&...args)
```

AST · строки 199–214

```
200 Инициализирует — : impl( ::boost::type_erasure::make_binding< typename ::boost::type_erasure::detail::make_map< ::boost::mpl::pair< typename ::boost::remove_const< typename ::boost::remove_reference<T>::type >::type, typename ::boost::remove_const< typename ::boost::remove_reference<U>::type >::type >... >::type >(), std::forward<U>(args)...)
214 Пустое тело функции.
```

<a id="sym-1760516"></a>

## boost::type_erasure::tuple::begin::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 223 · function

```
type boost::type_erasure::tuple::begin::call(Seq & seq)
```

Возвращает результат type с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает type(seq)
```

<a id="sym-1760517"></a>

## boost::type_erasure::tuple::end::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 232 · function

```
type boost::type_erasure::tuple::end::call(Seq & seq)
```

Возвращает результат type с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает type(seq)
```

<a id="sym-1760518"></a>

## boost::type_erasure::tuple::size::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 238 · function

```
type boost::type_erasure::tuple::size::call(Seq & seq)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает type()
```

<a id="sym-1760519"></a>

## boost::type_erasure::tuple::empty::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 244 · function

```
type boost::type_erasure::tuple::empty::call(Seq & seq)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает type()
```

<a id="sym-1760520"></a>

## boost::type_erasure::tuple::at::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 257 · function

```
type boost::type_erasure::tuple::at::call(Seq & seq)
```

AST · строки 257–265

```
259 Возвращает const_cast<type>( ::boost::type_erasure::detail::cons_advance< N::value, ::boost::type_erasure::cons<Concept, T...> >::call(seq.impl).value )
```

<a id="sym-1760521"></a>

## boost::type_erasure::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 282 · function

```
::boost::type_erasure::detail::cons_advance<N,::boost::type_erasure::cons<Concept,T...>>::type::value_type & boost::type_erasure::get(::boost::type_erasure::tuple<Concept,T...> & t)
```

Границы Ctags · строки 282–294

```
284 Возвращает const_cast< typename ::boost::type_erasure::detail::cons_advance< N, ::boost::type_erasure::cons<Concept, T...> >::type::value_type& >( ::boost::type_erasure::detail::cons_advance<N, ::boost::type_erasure::cons<Concept, T...> >::call(t.impl).value )
```

<a id="sym-1760522"></a>

## boost::type_erasure::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 300 · function

```
boost::type_erasure::get(const::boost::type_erasure::tuple<Concept,T...> & t)
```

Границы Ctags · строки 300–306

```
302 Возвращает ::boost::type_erasure::detail::cons_advance< N, ::boost::type_erasure::cons<Concept, T...> >::call(t.impl).value
```

<a id="sym-1760523"></a>

## boost::type_erasure::tuple_iterator::tuple_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 361 · function

```
boost::type_erasure::tuple_iterator::tuple_iterator(Tuple & t_arg)
```

AST · строки 361–361

```
361 Инициализирует — : t(&t_arg)
361 Пустое тело функции.
```

<a id="sym-1760524"></a>

## boost::type_erasure::tuple_iterator::deref::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 378 · function

```
type boost::type_erasure::tuple_iterator::deref::call(It it)
```

AST · строки 378–384

```
380 Возвращает ::boost::type_erasure::detail::get_impl< It::index::value, Tuple >::call(*it.t)
```

<a id="sym-1760525"></a>

## boost::type_erasure::tuple_iterator::advance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 390 · function

```
type boost::type_erasure::tuple_iterator::advance::call(It it)
```

Возвращает результат type с аргументами *it.t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает type(*it.t)
```

<a id="sym-1760526"></a>

## boost::type_erasure::tuple_iterator::distance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 403 · function

```
type boost::type_erasure::tuple_iterator::distance::call(It1,It2)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает type()
```

<a id="sym-1760527"></a>

## boost::type_erasure::tuple_base::begin::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 421 · function

```
type boost::type_erasure::tuple_base::begin::call(Seq & seq)
```

Возвращает результат type с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает type(seq)
```

<a id="sym-1760528"></a>

## boost::type_erasure::tuple_base::end::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 430 · function

```
type boost::type_erasure::tuple_base::end::call(Seq & seq)
```

Возвращает результат type с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–430

```
430 Возвращает type(seq)
```

<a id="sym-1760529"></a>

## boost::type_erasure::tuple_base::size::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 436 · function

```
type boost::type_erasure::tuple_base::size::call(Seq & seq)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает type()
```

<a id="sym-1760530"></a>

## boost::type_erasure::tuple_base::empty::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 445 · function

```
type boost::type_erasure::tuple_base::empty::call(Seq & seq)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–445

```
445 Возвращает type()
```

<a id="sym-1760531"></a>

## boost::type_erasure::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 475 · function

```
detail::get_impl<N,tuple<Concept BOOST_PP_ENUM_TRAILING_PARAMS (BOOST_TYPE_ERASURE_MAX_TUPLE_SIZE,T)>>::type boost::type_erasure::get(tuple<Concept BOOST_PP_ENUM_TRAILING_PARAMS (BOOST_TYPE_ERASURE_MAX_TUPLE_SIZE,T)> & arg)
```

AST с фрагментами · строки 475–488

```
481 Возвращает detail::get_impl< N, tuple< Concept BOOST_PP_ENUM_TRAILING_PARAMS(BOOST_TYPE_ERASURE_MAX_TUPLE_SIZE, T) > >::call(arg)
```

<a id="sym-1760532"></a>

## boost::type_erasure::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 501 · function

```
detail::get_impl<N,const tuple<Concept BOOST_PP_ENUM_TRAILING_PARAMS (BOOST_TYPE_ERASURE_MAX_TUPLE_SIZE,T)>>::type boost::type_erasure::get(const tuple<Concept BOOST_PP_ENUM_TRAILING_PARAMS (BOOST_TYPE_ERASURE_MAX_TUPLE_SIZE,T)> & arg)
```

AST с фрагментами · строки 501–514

```
507 Возвращает detail::get_impl< N, const tuple< Concept BOOST_PP_ENUM_TRAILING_PARAMS(BOOST_TYPE_ERASURE_MAX_TUPLE_SIZE, T) > >::call(arg)
```

<a id="sym-1760533"></a>

## detail::tuple_storage::tuple_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 563 · function

```
detail::tuple_storage::tuple_storage(const Table & table BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (N,U,& u))
```

AST · строки 563–566

```
565 Инициализирует — : BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_CONSTRUCT, ~)
566 Пустое тело функции.
```

<a id="sym-1760534"></a>

## detail::get_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 584 · function

```
type detail::get_impl::call(Tuple & arg)
```

Возвращает результат arg.impl.BOOST_PP_CAT с аргументами t, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–585

```
585 Возвращает arg.impl.BOOST_PP_CAT(t, N)
```

<a id="sym-1760535"></a>

## detail::get_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 596 · function

```
type detail::get_impl::call(const Tuple & arg)
```

Возвращает результат arg.impl.BOOST_PP_CAT с аргументами t, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–597

```
597 Возвращает arg.impl.BOOST_PP_CAT(t, N)
```

<a id="sym-1760536"></a>

## tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 619 · function

```
BOOST_TYPE_ERASURE_EXPLICIT tuple::tuple(BOOST_PP_ENUM_BINARY_PARAMS (N,U,& u))
```

Границы Ctags · строки 619–628

```
628 Пустое тело функции.
```

<a id="sym-1760537"></a>

## tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/tuple.hpp, строка 632 · function

```
BOOST_TYPE_ERASURE_EXPLICIT tuple::tuple(BOOST_PP_ENUM_BINARY_PARAMS (N,const U,& u))
```

AST · строки 632–641

```
632 Инициализирует — : impl( ::boost::type_erasure::make_binding< ::boost::mpl::map< BOOST_PP_ENUM(N, BOOST_TYPE_ERASURE_PAIR, ~) > >() BOOST_PP_ENUM_TRAILING_PARAMS(N, u) )
641 Пустое тело функции.
```

<a id="sym-1760538"></a>

## boost::type_erasure::typeid_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/typeid_of.hpp, строка 33 · function

```
const std::type_info & boost::type_erasure::typeid_of(const any<Concept,T> & arg)
```

Границы Ctags · строки 33–42

```
35 Возвращает ::boost::type_erasure::detail::access::table(arg).template find< ::boost::type_erasure::typeid_< typename ::boost::remove_cv< typename ::boost::remove_reference<T>::type >::type > >()()
```

<a id="sym-1760539"></a>

## boost::type_erasure::typeid_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/typeid_of.hpp, строка 46 · function

```
const std::type_info & boost::type_erasure::typeid_of(const param<Concept,T> & arg)
```

Границы Ctags · строки 46–55

```
48 Возвращает ::boost::type_erasure::detail::access::table(arg).template find< ::boost::type_erasure::typeid_< typename ::boost::remove_cv< typename ::boost::remove_reference<T>::type >::type > >()()
```

<a id="sym-1760540"></a>

## boost::type_erasure::typeid_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_erasure/typeid_of.hpp, строка 62 · function

```
const std::type_info & boost::type_erasure::typeid_of(const binding<Concept> & binding_arg)
```

Границы Ctags · строки 62–65

```
64 Возвращает binding_arg.template find< ::boost::type_erasure::typeid_<T> >()()
```

<a id="sym-1760541"></a>

## boost::typeindex::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index.hpp, строка 211 · function

```
type_index boost::typeindex::type_id()
```

AST · строки 211–213

```
212 Возвращает type_index::type_id<T>()
```

<a id="sym-1760542"></a>

## boost::typeindex::type_id_with_cvr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index.hpp, строка 231 · function

```
type_index boost::typeindex::type_id_with_cvr()
```

AST · строки 231–233

```
232 Возвращает type_index::type_id_with_cvr<T>()
```

<a id="sym-1760543"></a>

## boost::typeindex::type_id_runtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index.hpp, строка 256 · function

```
type_index boost::typeindex::type_id_runtime(const T & runtime_val)
```

Возвращает результат type_index::type_id_runtime с аргументами runtime_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–258

```
257 Возвращает type_index::type_id_runtime(runtime_val)
```

<a id="sym-1760544"></a>

## boost::typeindex::detail::ctti_data::ctti_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 60 · prototype

```
boost::typeindex::detail::ctti_data::ctti_data()
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1760545"></a>

## boost::typeindex::detail::ctti_data::ctti_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 61 · prototype

```
boost::typeindex::detail::ctti_data::ctti_data(const ctti_data &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1760546"></a>

## boost::typeindex::detail::ctti_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 62 · prototype

```
ctti_data & boost::typeindex::detail::ctti_data::operator =(const ctti_data &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1760547"></a>

## boost::typeindex::ctti_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 69 · function

```
const detail::ctti_data & boost::typeindex::ctti_construct()
```

Границы Ctags · строки 69–81

```
80 Возвращает *reinterpret_cast<const detail::ctti_data*>(boost::detail::ctti<T>::n())
```

<a id="sym-1760548"></a>

## boost::typeindex::ctti_type_index::get_raw_name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 99 · prototype

```
std::size_t boost::typeindex::ctti_type_index::get_raw_name_length() const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760570)

<a id="sym-1760549"></a>

## boost::typeindex::ctti_type_index::ctti_type_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 101 · function

```
BOOST_CXX14_CONSTEXPR boost::typeindex::ctti_type_index::ctti_type_index(const char * data)
```

Границы Ctags · строки 101–103

```
103 Пустое тело функции.
```

<a id="sym-1760550"></a>

## boost::typeindex::ctti_type_index::ctti_type_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 108 · function

```
BOOST_CXX14_CONSTEXPR boost::typeindex::ctti_type_index::ctti_type_index()
```

Границы Ctags · строки 108–110

```
110 Пустое тело функции.
```

<a id="sym-1760551"></a>

## boost::typeindex::ctti_type_index::ctti_type_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 112 · function

```
boost::typeindex::ctti_type_index::ctti_type_index(const type_info_t & data)
```

AST · строки 112–114

```
113 Инициализирует — : data_(reinterpret_cast<const char*>(&data))
114 Пустое тело функции.
```

<a id="sym-1760552"></a>

## boost::typeindex::ctti_type_index::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 116 · prototype

```
const type_info_t & boost::typeindex::ctti_type_index::type_info() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1760553"></a>

## boost::typeindex::ctti_type_index::raw_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 117 · prototype

```
BOOST_CXX14_CONSTEXPR const char * boost::typeindex::ctti_type_index::raw_name() const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760568)

<a id="sym-1760554"></a>

## boost::typeindex::ctti_type_index::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 118 · prototype

```
BOOST_CXX14_CONSTEXPR const char * boost::typeindex::ctti_type_index::name() const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760569)

<a id="sym-1760555"></a>

## boost::typeindex::ctti_type_index::pretty_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 119 · prototype

```
std::string boost::typeindex::ctti_type_index::pretty_name() const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760571)

<a id="sym-1760556"></a>

## boost::typeindex::ctti_type_index::hash_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 120 · prototype

```
std::size_t boost::typeindex::ctti_type_index::hash_code() const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760572)

<a id="sym-1760557"></a>

## boost::typeindex::ctti_type_index::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 122 · prototype

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::ctti_type_index::equal(const ctti_type_index & rhs) const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760563)

<a id="sym-1760558"></a>

## boost::typeindex::ctti_type_index::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 123 · prototype

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::ctti_type_index::before(const ctti_type_index & rhs) const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760564)

<a id="sym-1760559"></a>

## boost::typeindex::ctti_type_index::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 126 · prototype

```
BOOST_CXX14_CONSTEXPR ctti_type_index boost::typeindex::ctti_type_index::type_id()
```

[Разбор связанной реализации](symbols-1761.md#sym-1760565)

<a id="sym-1760560"></a>

## boost::typeindex::ctti_type_index::type_id_with_cvr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 129 · prototype

```
BOOST_CXX14_CONSTEXPR ctti_type_index boost::typeindex::ctti_type_index::type_id_with_cvr()
```

[Разбор связанной реализации](symbols-1761.md#sym-1760566)

<a id="sym-1760561"></a>

## boost::typeindex::ctti_type_index::type_id_runtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 132 · prototype

```
ctti_type_index boost::typeindex::ctti_type_index::type_id_runtime(const T & variable)
```

[Разбор связанной реализации](symbols-1761.md#sym-1760567)

<a id="sym-1760562"></a>

## boost::typeindex::ctti_type_index::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 136 · function

```
const ctti_type_index::type_info_t & boost::typeindex::ctti_type_index::type_info() const
```

Границы Ctags · строки 136–138

```
137 Возвращает *reinterpret_cast<const detail::ctti_data*>(data_)
```

<a id="sym-1760563"></a>

## boost::typeindex::ctti_type_index::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 141 · function

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::ctti_type_index::equal(const ctti_type_index & rhs) const
```

AST · строки 141–145

```
142 Объявляет — const char* const left = raw_name();
143 Объявляет — const char* const right = rhs.raw_name();
144 Возвращает /*left == right ||*/ !boost::typeindex::detail::constexpr_strcmp(left, right)
```

<a id="sym-1760564"></a>

## boost::typeindex::ctti_type_index::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 147 · function

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::ctti_type_index::before(const ctti_type_index & rhs) const
```

AST · строки 147–151

```
148 Объявляет — const char* const left = raw_name();
149 Объявляет — const char* const right = rhs.raw_name();
150 Возвращает /*left != right &&*/ boost::typeindex::detail::constexpr_strcmp(left, right) < 0
```

<a id="sym-1760565"></a>

## boost::typeindex::ctti_type_index::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 155 · function

```
BOOST_CXX14_CONSTEXPR ctti_type_index boost::typeindex::ctti_type_index::type_id()
```

Границы Ctags · строки 155–159

```
156 Операция — typedef typename std::remove_reference<T>::type no_ref_t;
157 Операция — typedef typename std::remove_cv<no_ref_t>::type no_cvr_t;
158 Возвращает ctti_type_index(boost::detail::ctti<no_cvr_t>::n())
```

<a id="sym-1760566"></a>

## boost::typeindex::ctti_type_index::type_id_with_cvr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 164 · function

```
BOOST_CXX14_CONSTEXPR ctti_type_index boost::typeindex::ctti_type_index::type_id_with_cvr()
```

Границы Ctags · строки 164–166

```
165 Возвращает ctti_type_index(boost::detail::ctti<T>::n())
```

<a id="sym-1760567"></a>

## boost::typeindex::ctti_type_index::type_id_runtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 170 · function

```
ctti_type_index boost::typeindex::ctti_type_index::type_id_runtime(const T & variable)
```

Возвращает результат variable.boost_type_index_type_id_runtime_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает variable.boost_type_index_type_id_runtime_()
```

<a id="sym-1760568"></a>

## boost::typeindex::ctti_type_index::raw_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 175 · function

```
BOOST_CXX14_CONSTEXPR const char * boost::typeindex::ctti_type_index::raw_name() const
```

AST · строки 175–177

```
176 Возвращает data_
```

<a id="sym-1760569"></a>

## boost::typeindex::ctti_type_index::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 180 · function

```
BOOST_CXX14_CONSTEXPR const char * boost::typeindex::ctti_type_index::name() const
```

AST · строки 180–182

```
181 Возвращает data_
```

<a id="sym-1760570"></a>

## boost::typeindex::ctti_type_index::get_raw_name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 184 · function

```
std::size_t boost::typeindex::ctti_type_index::get_raw_name_length() const
```

AST · строки 184–186

```
185 Возвращает std::strlen(raw_name() + detail::skip().size_at_end)
```

<a id="sym-1760571"></a>

## boost::typeindex::ctti_type_index::pretty_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 189 · function

```
std::string boost::typeindex::ctti_type_index::pretty_name() const
```

AST · строки 189–193

```
190 Объявляет — std::size_t len = get_raw_name_length();
191 Цикл с условием — while (raw_name()[len - 1] == ' ')
191   Операция — --len
192 Возвращает std::string(raw_name(), len)
```

<a id="sym-1760572"></a>

## boost::typeindex::ctti_type_index::hash_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/ctti_type_index.hpp, строка 196 · function

```
std::size_t boost::typeindex::ctti_type_index::hash_code() const
```

AST · строки 196–198

```
197 Возвращает boost::hash_range(raw_name(), raw_name() + get_raw_name_length())
```

<a id="sym-1760573"></a>

## boost::typeindex::detail::make_ctti_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 50 · function

```
ctti_skip boost::typeindex::detail::make_ctti_skip(std::size_t size_at_begin,std::size_t size_at_end,bool more_at_runtime,const char (& until_runtime)[N])
```

AST · строки 50–56

```
55 Возвращает ctti_skip{size_at_begin, size_at_end, until_runtime, more_at_runtime ? N - 1 : 0}
```

<a id="sym-1760574"></a>

## boost::typeindex::detail::make_ctti_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 59 · function

```
ctti_skip boost::typeindex::detail::make_ctti_skip(std::size_t size_at_begin,std::size_t size_at_end,const char (& until_runtime)[N])
```

AST · строки 59–64

```
63 Возвращает ctti_skip{size_at_begin, size_at_end, until_runtime, N - 1}
```

<a id="sym-1760575"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 69 · function

```
ctti_skip boost::typeindex::detail::skip()
```

AST с фрагментами · строки 69–69

```
69 Возвращает detail::make_ctti_skip
69 Операция — BOOST_TYPE_INDEX_CTTI_USER_DEFINED_PARSING
```

<a id="sym-1760576"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 72 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 40, 10, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает detail::make_ctti_skip(40, 10, "")
```

<a id="sym-1760577"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 75 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 40, 19, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает detail::make_ctti_skip(40, 19, "")
```

<a id="sym-1760578"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 82 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 39, 1, "T = ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает detail::make_ctti_skip(39, 1, "T = ")
```

<a id="sym-1760579"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 86 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 39, 6, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает detail::make_ctti_skip(39, 6, "")
```

<a id="sym-1760580"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 90 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 39, 1, "T = ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает detail::make_ctti_skip(39, 1, "T = ")
```

<a id="sym-1760581"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 94 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 58, 1, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает detail::make_ctti_skip(58, 1, "")
```

<a id="sym-1760582"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 98 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 57, 1, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает detail::make_ctti_skip(57, 1, "")
```

<a id="sym-1760583"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 101 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 81, 1, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает detail::make_ctti_skip(81, 1, "")
```

<a id="sym-1760584"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 104 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 80, 1, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает detail::make_ctti_skip(80, 1, "")
```

<a id="sym-1760585"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 107 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 57, 1, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает detail::make_ctti_skip(57, 1, "")
```

<a id="sym-1760586"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 110 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 57, 1, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает detail::make_ctti_skip(57, 1, "")
```

<a id="sym-1760587"></a>

## boost::typeindex::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 113 · function

```
ctti_skip boost::typeindex::detail::skip()
```

Возвращает результат detail::make_ctti_skip с аргументами 0, 0, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает detail::make_ctti_skip(0, 0, "")
```

<a id="sym-1760588"></a>

## boost::typeindex::detail::assert_compile_time_legths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 117 · function

```
BOOST_CXX14_CONSTEXPR void boost::typeindex::detail::assert_compile_time_legths()
```

AST · строки 117–124

```
118 Операция — static_assert( Condition, "TypeIndex library is misconfigured for your compiler. " "Please define BOOST_TYPE_INDEX_CTTI_USER_DEFINED_PARSING to correct values. See section " "'RTTI emulation limitations' of the documentation for more information." );
```

<a id="sym-1760589"></a>

## boost::typeindex::detail::failed_to_get_function_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 127 · function

```
BOOST_CXX14_CONSTEXPR void boost::typeindex::detail::failed_to_get_function_name()
```

AST · строки 127–135

```
128 Операция — static_assert( sizeof(T) && false, "TypeIndex library could not detect your compiler. " "Please make the BOOST_TYPE_INDEX_FUNCTION_SIGNATURE macro use " "correct compiler macro for getting the whole function name. " "Define BOOST_TYPE_INDEX_CTTI_USER_DEFINED_PARSING to correct value after that." );
```

<a id="sym-1760590"></a>

## boost::typeindex::detail::is_constant_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 138 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FORCEINLINE bool boost::typeindex::detail::is_constant_string(const char * str)
```

AST · строки 138–145

```
139 Цикл с условием — while (BOOST_TYPE_INDEX_DETAIL_IS_CONSTANT(*str))
140   Если (*str == '\0')
141     Возвращает true
142   Операция — ++str
144 Возвращает false
```

<a id="sym-1760591"></a>

## boost::typeindex::detail::constexpr_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 149 · function

```
BOOST_CXX14_CONSTEXPR ForwardIterator1 boost::typeindex::detail::constexpr_search(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2)
```

AST · строки 149–174

```
155 Если (first2 == last2)
156   Возвращает first1
159 Цикл с условием — while (first1 != last1)
160   Объявляет — ForwardIterator1 it1 = first1;
161   Объявляет — ForwardIterator2 it2 = first2;
163   Цикл с условием — while (*it1 == *it2)
164     Операция — ++it1
165     Операция — ++it2
166     Если (it2 == last2)
166       Возвращает first1
167     Если (it1 == last1)
167       Возвращает last1
170   Операция — ++first1
173 Возвращает last1
```

<a id="sym-1760592"></a>

## boost::typeindex::detail::constexpr_strcmp_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 176 · function

```
BOOST_CXX14_CONSTEXPR int boost::typeindex::detail::constexpr_strcmp_loop(const char * v1,const char * v2)
```

AST · строки 176–183

```
177 Цикл с условием — while (*v1 != '\0' && *v1 == *v2)
178   Операция — ++v1
179   Операция — ++v2
182 Возвращает static_cast<int>(*v1) - *v2
```

<a id="sym-1760593"></a>

## boost::typeindex::detail::constexpr_strcmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 185 · function

```
BOOST_CXX14_CONSTEXPR int boost::typeindex::detail::constexpr_strcmp(const char * v1,const char * v2)
```

AST · строки 185–195

```
186 Ветка препроцессора — #if !defined(BOOST_NO_CXX14_CONSTEXPR) && defined(BOOST_TYPE_INDEX_DETAIL_IS_CONSTANT) && defined(BOOST_TYPE_INDEX_DETAIL_BUILTIN_STRCMP)
187   Если (boost::typeindex::detail::is_constant_string(v1) && boost::typeindex::detail::is_constant_string(v2))
188     Возвращает boost::typeindex::detail::constexpr_strcmp_loop(v1, v2)
189   Возвращает BOOST_TYPE_INDEX_DETAIL_BUILTIN_STRCMP(v1, v2)
190   Ветка препроцессора — #elif !defined(BOOST_NO_CXX14_CONSTEXPR)
191     Возвращает boost::typeindex::detail::constexpr_strcmp_loop(v1, v2)
192     Ветка препроцессора — #else
193       Возвращает std::strcmp(v1, v2)
```

<a id="sym-1760594"></a>

## boost::typeindex::detail::skip_begining_runtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 198 · function

```
BOOST_CXX14_CONSTEXPR const char * boost::typeindex::detail::skip_begining_runtime(const char * begin)
```

AST · строки 198–205

```
199 Объявляет — constexpr auto skip_value = detail::skip();
200 Объявляет — const char* const it = detail::constexpr_search( begin, begin + ArrayLength, skip_value.until_runtime, skip_value.until_runtime + skip_value.until_runtime_length );
204 Возвращает (it == begin + ArrayLength ? begin : it + skip_value.until_runtime_length)
```

<a id="sym-1760595"></a>

## boost::typeindex::detail::skip_begining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 208 · function

```
BOOST_CXX14_CONSTEXPR const char * boost::typeindex::detail::skip_begining(const char * begin)
```

AST · строки 208–214

```
209 Вызывает detail::assert_compile_time_legths<(ArrayLength > skip().size_at_begin + skip().size_at_end)>()
210 Возвращает skip().until_runtime_length ? detail::skip_begining_runtime<ArrayLength - skip().size_at_begin>(begin + skip().size_at_begin) : begin + skip().size_at_begin
```

<a id="sym-1760596"></a>

## boost::detail::ctti::s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 269 · function

```
char boost::detail::ctti::s()
```

AST · строки 269–286

```
270 Объявляет — constexpr unsigned int offset = (I >= 10u ? 1u : 0u) + (I >= 100u ? 1u : 0u) + (I >= 1000u ? 1u : 0u) + (I >= 10000u ? 1u : 0u) + (I >= 100000u ? 1u : 0u) + (I >= 1000000u ? 1u : 0u) ;
279 Ветка препроцессора — #if defined(BOOST_TYPE_INDEX_FUNCTION_SIGNATURE)
280   Возвращает BOOST_TYPE_INDEX_FUNCTION_SIGNATURE[I + offset]
281   Ветка препроцессора — #elif defined(__FUNCSIG__)
282     Возвращает __FUNCSIG__[I + offset]
283     Ветка препроцессора — #else
284       Возвращает __PRETTY_FUNCTION__[I + offset]
```

<a id="sym-1760597"></a>

## boost::detail::ctti::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 289 · function

```
const char * boost::detail::ctti::impl(::boost::typeindex::detail::index_seq<Indexes...>)
```

AST · строки 289–291

```
290 Возвращает ::boost::typeindex::detail::cstring<s<Indexes>()...>::data_
```

<a id="sym-1760598"></a>

## boost::detail::ctti::n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/compile_time_type_info.hpp, строка 294 · function

```
const char * boost::detail::ctti::n()
```

AST · строки 294–321

```
295 Ветка препроцессора — #if defined(BOOST_TYPE_INDEX_FUNCTION_SIGNATURE)
296   Объявляет — constexpr unsigned int size = sizeof(BOOST_TYPE_INDEX_FUNCTION_SIGNATURE);
297   Ветка препроцессора — #elif defined(__FUNCSIG__)
298     Объявляет — constexpr unsigned int size = sizeof(__FUNCSIG__);
299     Ветка препроцессора — #elif defined(__PRETTY_FUNCTION__) \
306       Объявляет — constexpr unsigned int size = sizeof(__PRETTY_FUNCTION__);
307       Ветка препроцессора — #else
308         Вызывает boost::typeindex::detail::failed_to_get_function_name<T>()
311 Вызывает boost::typeindex::detail::assert_compile_time_legths< (size > boost::typeindex::detail::skip().size_at_begin + boost::typeindex::detail::skip().size_at_end + sizeof("const *") - 1) >()
314 Операция — static_assert(!boost::typeindex::detail::skip().until_runtime_length, "Skipping for GCC in C++14 mode is unsupported");
316 Операция — typedef typename boost::typeindex::detail::make_index_seq_impl< boost::typeindex::detail::skip().size_at_begin, size - sizeof("const *") + 1 - boost::typeindex::detail::skip().size_at_begin >::type idx_seq;
320 Возвращает impl(idx_seq())
```

<a id="sym-1760599"></a>

## boost::typeindex::detail::ctti_construct_typeid_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/ctti_register_class.hpp, строка 25 · function

```
const ctti_data & boost::typeindex::detail::ctti_construct_typeid_ref(const T *)
```

Границы Ctags · строки 25–27

```
26 Возвращает boost::typeindex::ctti_construct<T>()
```

<a id="sym-1760600"></a>

## boost::typeindex::detail::stl_construct_typeid_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/detail/stl_register_class.hpp, строка 25 · function

```
const stl_type_index::type_info_t & boost::typeindex::detail::stl_construct_typeid_ref(const T *)
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–27

```
26 Возвращает typeid(T)
```

<a id="sym-1760601"></a>

## boost::typeindex::runtime_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/boost_shared_ptr_cast.hpp, строка 41 · function

```
boost::shared_ptr<T> boost::typeindex::runtime_pointer_cast(boost::shared_ptr<U> const & u)
```

AST · строки 41–46

```
42 Объявляет — T* value = detail::runtime_cast_impl<T>(u.get(), std::is_base_of<T, U>());
43 Если (value)
44   Возвращает boost::shared_ptr<T>(u, value)
45 Возвращает boost::shared_ptr<T>()
```

<a id="sym-1760602"></a>

## boost::typeindex::detail::runtime_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/detail/runtime_cast_impl.hpp, строка 33 · function

```
T * boost::typeindex::detail::runtime_cast_impl(U * u,std::integral_constant<bool,true>)
```

AST · строки 33–35

```
34 Возвращает u
```

<a id="sym-1760603"></a>

## boost::typeindex::detail::runtime_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/detail/runtime_cast_impl.hpp, строка 38 · function

```
T const * boost::typeindex::detail::runtime_cast_impl(U const * u,std::integral_constant<bool,true>)
```

AST · строки 38–40

```
39 Возвращает u
```

<a id="sym-1760604"></a>

## boost::typeindex::detail::runtime_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/detail/runtime_cast_impl.hpp, строка 43 · function

```
T * boost::typeindex::detail::runtime_cast_impl(U * u,std::integral_constant<bool,false>)
```

AST · строки 43–47

```
44 Возвращает const_cast<T*>(static_cast<T const*>( u->boost_type_index_find_instance_(boost::typeindex::type_id<T>()) ))
```

<a id="sym-1760605"></a>

## boost::typeindex::detail::runtime_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/detail/runtime_cast_impl.hpp, строка 50 · function

```
T const * boost::typeindex::detail::runtime_cast_impl(U const * u,std::integral_constant<bool,false>)
```

AST · строки 50–52

```
51 Возвращает static_cast<T const*>(u->boost_type_index_find_instance_(boost::typeindex::type_id<T>()))
```

<a id="sym-1760606"></a>

## boost::typeindex::runtime_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/pointer_cast.hpp, строка 31 · function

```
T boost::typeindex::runtime_cast(U * u)
```

AST · строки 31–34

```
32 Операция — typedef typename std::remove_pointer<T>::type impl_type;
33 Возвращает detail::runtime_cast_impl<impl_type>(u, std::is_base_of<T, U>())
```

<a id="sym-1760607"></a>

## boost::typeindex::runtime_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/pointer_cast.hpp, строка 42 · function

```
T boost::typeindex::runtime_cast(U const * u)
```

AST · строки 42–45

```
43 Операция — typedef typename std::remove_pointer<T>::type impl_type;
44 Возвращает detail::runtime_cast_impl<impl_type>(u, std::is_base_of<T, U>())
```

<a id="sym-1760608"></a>

## boost::typeindex::runtime_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/pointer_cast.hpp, строка 55 · function

```
T * boost::typeindex::runtime_pointer_cast(U * u)
```

AST · строки 55–57

```
56 Возвращает detail::runtime_cast_impl<T>(u, std::is_base_of<T, U>())
```

<a id="sym-1760609"></a>

## boost::typeindex::runtime_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/pointer_cast.hpp, строка 67 · function

```
T const * boost::typeindex::runtime_pointer_cast(U const * u)
```

AST · строки 67–69

```
68 Возвращает detail::runtime_cast_impl<T>(u, std::is_base_of<T, U>())
```

<a id="sym-1760610"></a>

## boost::typeindex::runtime_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/reference_cast.hpp, строка 39 · function

```
std::add_lvalue_reference<T>::type boost::typeindex::runtime_cast(U & u)
```

AST · строки 39–46

```
40 Операция — typedef typename std::remove_reference<T>::type impl_type;
41 Объявляет — impl_type* value = detail::runtime_cast_impl<impl_type>( std::addressof(u), std::is_base_of<T, U>());
43 Если (!value)
44   Вызывает BOOST_THROW_EXCEPTION(bad_runtime_cast())
45 Возвращает *value
```

<a id="sym-1760611"></a>

## boost::typeindex::runtime_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/reference_cast.hpp, строка 54 · function

```
std::add_lvalue_reference<const T>::type boost::typeindex::runtime_cast(U const & u)
```

AST · строки 54–61

```
55 Операция — typedef typename std::remove_reference<T>::type impl_type;
56 Объявляет — impl_type* value = detail::runtime_cast_impl<impl_type>( std::addressof(u), std::is_base_of<T, U>());
58 Если (!value)
59   Вызывает BOOST_THROW_EXCEPTION(bad_runtime_cast())
60 Возвращает *value
```

<a id="sym-1760612"></a>

## boost::typeindex::detail::runtime_class_construct_type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/register_runtime_class.hpp, строка 24 · function

```
type_index boost::typeindex::detail::runtime_class_construct_type_id(T const *)
```

AST · строки 24–26

```
25 Возвращает boost::typeindex::type_id<T>()
```

<a id="sym-1760613"></a>

## boost::typeindex::detail::find_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/register_runtime_class.hpp, строка 29 · function

```
const void * boost::typeindex::detail::find_instance(boost::typeindex::type_index const &,const Self *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–31

```
30 Возвращает nullptr
```

<a id="sym-1760614"></a>

## boost::typeindex::detail::find_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/register_runtime_class.hpp, строка 34 · function

```
const void * boost::typeindex::detail::find_instance(boost::typeindex::type_index const & idx,const Self * self)
```

AST · строки 34–40

```
35 Если (const void* ptr = self->Base::boost_type_index_find_instance_(idx))
36   Возвращает ptr
39 Возвращает boost::typeindex::detail::find_instance<OtherBases...>(idx, self)
```

<a id="sym-1760615"></a>

## boost::typeindex::runtime_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/runtime_cast/std_shared_ptr_cast.hpp, строка 36 · function

```
std::shared_ptr<T> boost::typeindex::runtime_pointer_cast(std::shared_ptr<U> const & u)
```

AST · строки 36–41

```
37 Объявляет — T* value = detail::runtime_cast_impl<T>(u.get(), std::is_base_of<T, U>());
38 Если (value)
39   Возвращает std::shared_ptr<T>(u, value)
40 Возвращает std::shared_ptr<T>()
```

<a id="sym-1760616"></a>

## boost::typeindex::stl_type_index::stl_type_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 68 · function

```
boost::typeindex::stl_type_index::stl_type_index()
```

AST · строки 68–70

```
69 Инициализирует — : data_(&typeid(void))
70 Пустое тело функции.
```

<a id="sym-1760617"></a>

## boost::typeindex::stl_type_index::stl_type_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 72 · function

```
boost::typeindex::stl_type_index::stl_type_index(const type_info_t & data)
```

AST · строки 72–74

```
73 Инициализирует — : data_(&data)
74 Пустое тело функции.
```

<a id="sym-1760618"></a>

## boost::typeindex::stl_type_index::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 76 · prototype

```
const type_info_t & boost::typeindex::stl_type_index::type_info() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1760619"></a>

## boost::typeindex::stl_type_index::raw_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 78 · prototype

```
const char * boost::typeindex::stl_type_index::raw_name() const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760629)

<a id="sym-1760620"></a>

## boost::typeindex::stl_type_index::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 79 · prototype

```
const char * boost::typeindex::stl_type_index::name() const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760630)

<a id="sym-1760621"></a>

## boost::typeindex::stl_type_index::pretty_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 80 · prototype

```
std::string boost::typeindex::stl_type_index::pretty_name() const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760631)

<a id="sym-1760622"></a>

## boost::typeindex::stl_type_index::hash_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 82 · prototype

```
std::size_t boost::typeindex::stl_type_index::hash_code() const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760632)

<a id="sym-1760623"></a>

## boost::typeindex::stl_type_index::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 83 · prototype

```
bool boost::typeindex::stl_type_index::equal(const stl_type_index & rhs) const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760633)

<a id="sym-1760624"></a>

## boost::typeindex::stl_type_index::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 84 · prototype

```
bool boost::typeindex::stl_type_index::before(const stl_type_index & rhs) const
```

[Разбор связанной реализации](symbols-1761.md#sym-1760634)

<a id="sym-1760625"></a>

## boost::typeindex::stl_type_index::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 87 · prototype

```
stl_type_index boost::typeindex::stl_type_index::type_id()
```

[Разбор связанной реализации](symbols-1761.md#sym-1760635)

<a id="sym-1760626"></a>

## boost::typeindex::stl_type_index::type_id_with_cvr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 90 · prototype

```
stl_type_index boost::typeindex::stl_type_index::type_id_with_cvr()
```

[Разбор связанной реализации](symbols-1761.md#sym-1760636)

<a id="sym-1760627"></a>

## boost::typeindex::stl_type_index::type_id_runtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 93 · prototype

```
stl_type_index boost::typeindex::stl_type_index::type_id_runtime(const T & value)
```

[Разбор связанной реализации](symbols-1761.md#sym-1760637)

<a id="sym-1760628"></a>

## boost::typeindex::stl_type_index::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 96 · function

```
const stl_type_index::type_info_t & boost::typeindex::stl_type_index::type_info() const
```

Границы Ctags · строки 96–98

```
97 Возвращает *data_
```

<a id="sym-1760629"></a>

## boost::typeindex::stl_type_index::raw_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 101 · function

```
const char * boost::typeindex::stl_type_index::raw_name() const
```

AST · строки 101–107

```
102 Ветка препроцессора — #ifdef _MSC_VER
103   Возвращает data_->raw_name()
104   Ветка препроцессора — #else
105     Возвращает data_->name()
```

<a id="sym-1760630"></a>

## boost::typeindex::stl_type_index::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 109 · function

```
const char * boost::typeindex::stl_type_index::name() const
```

Возвращает результат data_->name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–111

```
110 Возвращает data_->name()
```

<a id="sym-1760631"></a>

## boost::typeindex::stl_type_index::pretty_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 113 · function

```
std::string boost::typeindex::stl_type_index::pretty_name() const
```

AST с фрагментами · строки 113–159

```
114 Объявляет — static const char cvr_saver_name[] = "boost::typeindex::detail::cvr_saver<";
115 Объявляет — static BOOST_CONSTEXPR_OR_CONST std::string::size_type cvr_saver_name_len = sizeof(cvr_saver_name) - 1;
119 Объявляет — const boost::core::scoped_demangled_name demangled_name(data_->name());
121 Объявляет — const char* begin = demangled_name.get();
122 Если (!begin)
123   Вызывает boost::throw_exception(std::runtime_error("Type name demangling failed"))
126 Объявляет — const std::string::size_type len = std::strlen(begin);
127 Объявляет — const char* end = begin + len;
129 Если (len > cvr_saver_name_len)
130   Объявляет — const char* b = std::strstr(begin, cvr_saver_name);
131   Если (b)
132     Обновляет b операцией += с cvr_saver_name_len
135     Цикл с условием — while (*b == ' ')
136       Операция — ++ b
140     Объявляет — const char* e = end - 1;
141     Цикл с условием — while (e > b && *e != '>')
142       Операция — -- e
146     Цикл с условием — while (e > b && *(e - 1) == ' ')
147       Операция — -- e
150     Если (b < e)
152       Записывает в begin значение b
153       Записывает в end значение e
158 Возвращает std::string(begin, end)
```

<a id="sym-1760632"></a>

## boost::typeindex::stl_type_index::hash_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 162 · function

```
std::size_t boost::typeindex::stl_type_index::hash_code() const
```

Возвращает результат data_->hash_code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–164

```
163 Возвращает data_->hash_code()
```

<a id="sym-1760633"></a>

## boost::typeindex::stl_type_index::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 181 · function

```
bool boost::typeindex::stl_type_index::equal(const stl_type_index & rhs) const
```

AST · строки 181–187

```
182 Ветка препроцессора — #ifdef BOOST_TYPE_INDEX_CLASSINFO_COMPARE_BY_NAMES
183   Возвращает raw_name() == rhs.raw_name() || !std::strcmp(raw_name(), rhs.raw_name())
184   Ветка препроцессора — #else
185     Возвращает !!(*data_ == *rhs.data_)
```

<a id="sym-1760634"></a>

## boost::typeindex::stl_type_index::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 189 · function

```
bool boost::typeindex::stl_type_index::before(const stl_type_index & rhs) const
```

AST · строки 189–195

```
190 Ветка препроцессора — #ifdef BOOST_TYPE_INDEX_CLASSINFO_COMPARE_BY_NAMES
191   Возвращает raw_name() != rhs.raw_name() && std::strcmp(raw_name(), rhs.raw_name()) < 0
192   Ветка препроцессора — #else
193     Возвращает !!data_->before(*rhs.data_)
```

<a id="sym-1760635"></a>

## boost::typeindex::stl_type_index::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 201 · function

```
stl_type_index boost::typeindex::stl_type_index::type_id()
```

AST · строки 201–205

```
202 Операция — typedef typename std::remove_reference<T>::type no_ref_t;
203 Операция — typedef typename std::remove_cv<no_ref_t>::type no_cvr_t;
204 Возвращает typeid(no_cvr_t)
```

<a id="sym-1760636"></a>

## boost::typeindex::stl_type_index::type_id_with_cvr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 212 · function

```
stl_type_index boost::typeindex::stl_type_index::type_id_with_cvr()
```

AST · строки 212–220

```
213 Операция — typedef typename std::conditional< std::is_reference<T>::value || std::is_const<T>::value || std::is_volatile<T>::value, detail::cvr_saver<T>, T >::type type;
219 Возвращает typeid(type)
```

<a id="sym-1760637"></a>

## boost::typeindex::stl_type_index::type_id_runtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/stl_type_index.hpp, строка 224 · function

```
stl_type_index boost::typeindex::stl_type_index::type_id_runtime(const T & value)
```

AST · строки 224–230

```
225 Ветка препроцессора — #ifdef BOOST_NO_RTTI
226   Возвращает value.boost_type_index_type_id_runtime_()
227   Ветка препроцессора — #else
228     Возвращает typeid(value)
```

<a id="sym-1760638"></a>

## boost::typeindex::type_index_facade::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 59 · function

```
BOOST_CXX14_CONSTEXPR const Derived & boost::typeindex::type_index_facade::derived() const
```

Границы Ctags · строки 59–61

```
60 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1760639"></a>

## boost::typeindex::type_index_facade::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 68 · function

```
const char * boost::typeindex::type_index_facade::name() const
```

AST · строки 68–70

```
69 Возвращает derived().raw_name()
```

<a id="sym-1760640"></a>

## boost::typeindex::type_index_facade::pretty_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 74 · function

```
std::string boost::typeindex::type_index_facade::pretty_name() const
```

AST · строки 74–76

```
75 Возвращает derived().name()
```

<a id="sym-1760641"></a>

## boost::typeindex::type_index_facade::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 80 · function

```
bool boost::typeindex::type_index_facade::equal(const Derived & rhs) const
```

AST · строки 80–84

```
81 Объявляет — const char* const left = derived().raw_name();
82 Объявляет — const char* const right = rhs.raw_name();
83 Возвращает left == right || !std::strcmp(left, right)
```

<a id="sym-1760642"></a>

## boost::typeindex::type_index_facade::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 88 · function

```
bool boost::typeindex::type_index_facade::before(const Derived & rhs) const
```

AST · строки 88–92

```
89 Объявляет — const char* const left = derived().raw_name();
90 Объявляет — const char* const right = rhs.raw_name();
91 Возвращает left != right && std::strcmp(left, right) < 0
```

<a id="sym-1760643"></a>

## boost::typeindex::type_index_facade::hash_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 98 · function

```
std::size_t boost::typeindex::type_index_facade::hash_code() const
```

AST · строки 98–101

```
99 Объявляет — const char* const name_raw = derived().raw_name();
100 Возвращает boost::hash_range(name_raw, name_raw + std::strlen(name_raw))
```

<a id="sym-1760644"></a>

## boost::typeindex::type_index_facade::raw_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 107 · prototype

```
const char * boost::typeindex::type_index_facade::raw_name() const
```

Комментарий исходника

```
\b Override: This function \b must be redefined in Derived class. Overrides \b must not throw.
\return Pointer to unredable/raw type name.
```

<a id="sym-1760645"></a>

## boost::typeindex::type_index_facade::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 111 · prototype

```
const type_info_t & boost::typeindex::type_index_facade::type_info() const
```

Комментарий исходника

```
\b Override: This function \b may be redefined in Derived class. Overrides \b must not throw.
\return Const reference to underlying low level type_info_t.
```

<a id="sym-1760646"></a>

## boost::typeindex::type_index_facade::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 121 · prototype

```
Derived boost::typeindex::type_index_facade::type_id()
```

Комментарий исходника

```
This is a factory method that is used to create instances of Derived classes.
boost::typeindex::type_id() will call this method, if Derived has same type as boost::typeindex::type_index.

\b Override: This function \b may be redefined and made public in Derived class. Overrides \b must not throw.
Overrides \b must remove const, volatile && and & modifiers from T.
\tparam T Type for which type_index must be created.
\return type_index for type T.
```

<a id="sym-1760647"></a>

## boost::typeindex::type_index_facade::type_id_with_cvr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 131 · prototype

```
Derived boost::typeindex::type_index_facade::type_id_with_cvr()
```

Комментарий исходника

```
This is a factory method that is used to create instances of Derived classes.
boost::typeindex::type_id_with_cvr() will call this method, if Derived has same type as boost::typeindex::type_index.

\b Override: This function \b may be redefined and made public in Derived class. Overrides \b must not throw.
Overrides \b must \b not remove const, volatile && and & modifiers from T.
\tparam T Type for which type_index must be created.
\return type_index for type T.
```

<a id="sym-1760648"></a>

## boost::typeindex::type_index_facade::type_id_runtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 140 · prototype

```
Derived boost::typeindex::type_index_facade::type_id_runtime(const T & variable)
```

Комментарий исходника

```
This is a factory method that is used to create instances of Derived classes.
boost::typeindex::type_id_runtime(const T&) will call this method, if Derived has same type as boost::typeindex::type_index.

\b Override: This function \b may be redefined and made public in Derived class.
\param variable Variable which runtime type will be stored in type_index.
\return type_index with runtime type of variable.
```

<a id="sym-1760649"></a>

## boost::typeindex::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 148 · function

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::operator ==(const type_index_facade<Derived,TypeInfo> & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 148–150

```
149 Возвращает static_cast<Derived const&>(lhs).equal(static_cast<Derived const&>(rhs))
```

<a id="sym-1760650"></a>

## boost::typeindex::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 153 · function

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::operator <(const type_index_facade<Derived,TypeInfo> & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 153–155

```
154 Возвращает static_cast<Derived const&>(lhs).before(static_cast<Derived const&>(rhs))
```

<a id="sym-1760651"></a>

## boost::typeindex::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 160 · function

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::operator >(const type_index_facade<Derived,TypeInfo> & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 160–162

```
161 Возвращает rhs < lhs
```

<a id="sym-1760652"></a>

## boost::typeindex::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 165 · function

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::operator <=(const type_index_facade<Derived,TypeInfo> & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 165–167

```
166 Возвращает !(lhs > rhs)
```

<a id="sym-1760653"></a>

## boost::typeindex::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 170 · function

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::operator >=(const type_index_facade<Derived,TypeInfo> & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 170–172

```
171 Возвращает !(lhs < rhs)
```

<a id="sym-1760654"></a>

## boost::typeindex::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 175 · function

```
BOOST_CXX14_CONSTEXPR bool boost::typeindex::operator !=(const type_index_facade<Derived,TypeInfo> & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 175–177

```
176 Возвращает !(lhs == rhs)
```

<a id="sym-1760655"></a>

## boost::typeindex::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 181 · function

```
bool boost::typeindex::operator ==(const TypeInfo & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 181–183

```
182 Возвращает Derived(lhs) == rhs
```

<a id="sym-1760656"></a>

## boost::typeindex::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 186 · function

```
bool boost::typeindex::operator <(const TypeInfo & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 186–188

```
187 Возвращает Derived(lhs) < rhs
```

<a id="sym-1760657"></a>

## boost::typeindex::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 191 · function

```
bool boost::typeindex::operator >(const TypeInfo & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 191–193

```
192 Возвращает rhs < Derived(lhs)
```

<a id="sym-1760658"></a>

## boost::typeindex::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 196 · function

```
bool boost::typeindex::operator <=(const TypeInfo & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 196–198

```
197 Возвращает !(Derived(lhs) > rhs)
```

<a id="sym-1760659"></a>

## boost::typeindex::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 201 · function

```
bool boost::typeindex::operator >=(const TypeInfo & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 201–203

```
202 Возвращает !(Derived(lhs) < rhs)
```

<a id="sym-1760660"></a>

## boost::typeindex::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 206 · function

```
bool boost::typeindex::operator !=(const TypeInfo & lhs,const type_index_facade<Derived,TypeInfo> & rhs)
```

AST · строки 206–208

```
207 Возвращает !(Derived(lhs) == rhs)
```

<a id="sym-1760661"></a>

## boost::typeindex::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 212 · function

```
bool boost::typeindex::operator ==(const type_index_facade<Derived,TypeInfo> & lhs,const TypeInfo & rhs)
```

AST · строки 212–214

```
213 Возвращает lhs == Derived(rhs)
```

<a id="sym-1760662"></a>

## boost::typeindex::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 217 · function

```
bool boost::typeindex::operator <(const type_index_facade<Derived,TypeInfo> & lhs,const TypeInfo & rhs)
```

AST · строки 217–219

```
218 Возвращает lhs < Derived(rhs)
```

<a id="sym-1760663"></a>

## boost::typeindex::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 222 · function

```
bool boost::typeindex::operator >(const type_index_facade<Derived,TypeInfo> & lhs,const TypeInfo & rhs)
```

AST · строки 222–224

```
223 Возвращает Derived(rhs) < lhs
```

<a id="sym-1760664"></a>

## boost::typeindex::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 227 · function

```
bool boost::typeindex::operator <=(const type_index_facade<Derived,TypeInfo> & lhs,const TypeInfo & rhs)
```

AST · строки 227–229

```
228 Возвращает !(lhs > Derived(rhs))
```

<a id="sym-1760665"></a>

## boost::typeindex::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 232 · function

```
bool boost::typeindex::operator >=(const type_index_facade<Derived,TypeInfo> & lhs,const TypeInfo & rhs)
```

AST · строки 232–234

```
233 Возвращает !(lhs < Derived(rhs))
```

<a id="sym-1760666"></a>

## boost::typeindex::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 237 · function

```
bool boost::typeindex::operator !=(const type_index_facade<Derived,TypeInfo> & lhs,const TypeInfo & rhs)
```

AST · строки 237–239

```
238 Возвращает !(lhs == Derived(rhs))
```

<a id="sym-1760667"></a>

## boost::typeindex::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 261 · function

```
std::basic_ostream<CharT,TriatT> & boost::typeindex::operator <<(std::basic_ostream<CharT,TriatT> & ostr,const type_index_facade<Derived,TypeInfo> & ind)
```

Границы Ctags · строки 261–267

```
265 Операция — ostr << static_cast<Derived const&>(ind).pretty_name()
266 Возвращает ostr
```

<a id="sym-1760668"></a>

## boost::typeindex::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_index/type_index_facade.hpp, строка 273 · function

```
std::size_t boost::typeindex::hash_value(const type_index_facade<Derived,TypeInfo> & lhs)
```

AST · строки 273–275

```
274 Возвращает static_cast<Derived const&>(lhs).hash_code()
```

<a id="sym-1760669"></a>

## boost::detail::aligned_storage::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 29 · prototype

```
boost::detail::aligned_storage::BOOST_STATIC_CONSTANT(std::size_t,alignment_of_max_align=::boost::alignment_of<boost::detail::max_align>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760670"></a>

## boost::detail::aligned_storage::aligned_storage_imp::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 49 · function

```
void * boost::detail::aligned_storage::aligned_storage_imp::address() const
```

AST · строки 49–49

```
49 Возвращает const_cast<aligned_storage_imp*>(this)
```

<a id="sym-1760671"></a>

## boost::detail::aligned_storage::aligned_storage_imp::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 59 · function

```
void * boost::detail::aligned_storage::aligned_storage_imp::address() const
```

AST · строки 59–59

```
59 Возвращает const_cast<aligned_storage_imp*>(this)
```

<a id="sym-1760672"></a>

## boost::detail::aligned_storage::aligned_storage_imp::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 66 · function

```
void * boost::detail::aligned_storage::aligned_storage_imp::address() const
```

AST · строки 66–66

```
66 Возвращает 0
```

<a id="sym-1760673"></a>

## boost::aligned_storage::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 88 · prototype

```
boost::aligned_storage::BOOST_STATIC_CONSTANT(std::size_t,size=size_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760674"></a>

## boost::aligned_storage::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 92 · prototype

```
boost::aligned_storage::BOOST_STATIC_CONSTANT(std::size_t,alignment=(alignment_==std::size_t (-1)?::boost::detail::aligned_storage::alignment_of_max_align:alignment_))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760675"></a>

## boost::aligned_storage::aligned_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 103 · prototype

```
boost::aligned_storage::aligned_storage(const aligned_storage &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760676"></a>

## boost::aligned_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 104 · prototype

```
aligned_storage & boost::aligned_storage::operator =(const aligned_storage &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760677"></a>

## boost::aligned_storage::aligned_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 108 · function

```
boost::aligned_storage::aligned_storage()
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-1760678"></a>

## boost::aligned_storage::~aligned_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 112 · function

```
boost::aligned_storage::~aligned_storage()
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-1760679"></a>

## boost::aligned_storage::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 118 · function

```
void * boost::aligned_storage::address()
```

AST · строки 118–121

```
120 Возвращает static_cast<type*>(this)->address()
```

<a id="sym-1760680"></a>

## boost::aligned_storage::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/aligned_storage.hpp, строка 123 · function

```
const void * boost::aligned_storage::address() const
```

AST · строки 123–126

```
125 Возвращает static_cast<const type*>(this)->address()
```

<a id="sym-1760681"></a>

## boost::detail::alignment_of_hack::alignment_of_hack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/alignment_of.hpp, строка 42 · prototype

```
boost::detail::alignment_of_hack::alignment_of_hack()
```

Реализация для этой записи пока не установлена.

<a id="sym-1760682"></a>

## boost::detail::alignment_logic::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/alignment_of.hpp, строка 51 · prototype

```
boost::detail::alignment_logic::BOOST_STATIC_CONSTANT(std::size_t,value=A<S?A:S)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760683"></a>

## boost::detail::alignment_of_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/alignment_of.hpp, строка 64 · prototype

```
boost::detail::alignment_of_impl::BOOST_STATIC_CONSTANT(std::size_t,value=(::boost::detail::alignment_logic<sizeof (::boost::detail::alignment_of_hack<T>)-sizeof (T),__alignof (T)>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```

With MSVC both the native __alignof operator
and our own logic gets things wrong from time to time :-(
Using a combination of the two seems to make the most of a bad job:
```

<a id="sym-1760684"></a>

## boost::declval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/declval.hpp, строка 40 · prototype

```
add_rvalue_reference<T>::type boost::declval()
```

Реализация для этой записи пока не установлена.

<a id="sym-1760685"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 175 · prototype

```
arithmetic_type<1>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<1>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760686"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 176 · prototype

```
arithmetic_type<2>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<2>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760687"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 178 · prototype

```
arithmetic_type<3>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<3>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760688"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 180 · prototype

```
arithmetic_type<4>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<4>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760689"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 181 · prototype

```
arithmetic_type<5>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<5>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760690"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 182 · prototype

```
arithmetic_type<6>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<6>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760691"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 183 · prototype

```
arithmetic_type<7>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<7>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760692"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 184 · prototype

```
arithmetic_type<8>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<8>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760693"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 185 · prototype

```
arithmetic_type<9>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<9>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760694"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 186 · prototype

```
arithmetic_type<10>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<10>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760695"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 187 · prototype

```
arithmetic_type<11>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<11>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760696"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 188 · prototype

```
arithmetic_type<12>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<12>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760697"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 189 · prototype

```
arithmetic_type<13>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<13>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760698"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 190 · prototype

```
arithmetic_type<14>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<14>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760699"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 191 · prototype

```
arithmetic_type<15>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<15>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760700"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 192 · prototype

```
arithmetic_type<16>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<16>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760701"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 195 · prototype

```
arithmetic_type<17>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<17>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760702"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 199 · prototype

```
arithmetic_type<18>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<18>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760703"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 203 · prototype

```
arithmetic_type<19>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<19>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760704"></a>

## boost::type_traits_detail::common_arithmetic_type::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 204 · prototype

```
arithmetic_type<20>::result_type boost::type_traits_detail::common_arithmetic_type::select(arithmetic_type<20>::type)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1760705"></a>

## boost::type_traits_detail::common_arithmetic_type::cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 207 · prototype

```
bool boost::type_traits_detail::common_arithmetic_type::cond()
```

Реализация для этой записи пока не установлена.

<a id="sym-1760706"></a>

## boost::type_traits_detail::common_arithmetic_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_arithmetic_type.hpp, строка 209 · prototype

```
boost::type_traits_detail::common_arithmetic_type::BOOST_STATIC_CONSTANT(int,selector=sizeof (select (cond ()?T ():U ())))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760707"></a>

## boost::type_traits_detail::ct_class::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_type_impl.hpp, строка 44 · prototype

```
boost::type_traits_detail::ct_class::BOOST_STATIC_CONSTANT(bool,ct=boost::is_class<T>::value||boost::is_union<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760708"></a>

## boost::type_traits_detail::ct_class::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_type_impl.hpp, строка 45 · prototype

```
boost::type_traits_detail::ct_class::BOOST_STATIC_CONSTANT(bool,cu=boost::is_class<U>::value||boost::is_union<U>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760709"></a>

## boost::type_traits_detail::ct_class::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/common_type_impl.hpp, строка 47 · prototype

```
boost::type_traits_detail::ct_class::BOOST_STATIC_CONSTANT(bool,value=ct||cu)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760710"></a>

## boost::type_traits_detail::detail::has_common_pointee::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/composite_pointer_type.hpp, строка 89 · prototype

```
boost::type_traits_detail::detail::has_common_pointee::BOOST_STATIC_CONSTANT(bool,value=(boost::is_same<T2,U2>::value)||boost::is_void<T2>::value||boost::is_void<U2>::value||(boost::is_base_of<T2,U2>::value)||(boost::is_base_of<U2,T2>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760711"></a>

## boost::type_traits::ice_and::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/ice_and.hpp, строка 30 · prototype

```
boost::type_traits::ice_and::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760712"></a>

## boost::type_traits::ice_and::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/ice_and.hpp, строка 36 · prototype

```
boost::type_traits::ice_and::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760713"></a>

## boost::type_traits::ice_eq::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/ice_eq.hpp, строка 26 · prototype

```
boost::type_traits::ice_eq::BOOST_STATIC_CONSTANT(bool,value=(b1==b2))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760714"></a>

## boost::type_traits::ice_ne::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/ice_eq.hpp, строка 32 · prototype

```
boost::type_traits::ice_ne::BOOST_STATIC_CONSTANT(bool,value=(b1!=b2))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760715"></a>

## boost::type_traits::ice_not::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/ice_not.hpp, строка 26 · prototype

```
boost::type_traits::ice_not::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760716"></a>

## boost::type_traits::ice_not::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/ice_not.hpp, строка 32 · prototype

```
boost::type_traits::ice_not::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760717"></a>

## boost::type_traits::ice_or::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/ice_or.hpp, строка 29 · prototype

```
boost::type_traits::ice_or::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760718"></a>

## boost::type_traits::ice_or::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/ice_or.hpp, строка 35 · prototype

```
boost::type_traits::ice_or::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760719"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 40 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760720"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 47 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760721"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 50 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760722"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 54 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760723"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 57 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760724"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 61 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760725"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 64 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760726"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 68 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760727"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 71 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760728"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 75 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760729"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 78 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760730"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 82 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760731"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 85 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760732"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 89 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760733"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 92 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760734"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 96 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760735"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 99 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760736"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 103 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760737"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 106 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760738"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 110 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760739"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 113 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760740"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 117 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760741"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 120 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760742"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 124 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760743"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 127 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760744"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 131 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760745"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 134 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760746"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 138 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760747"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 141 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760748"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 145 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760749"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 148 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760750"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 152 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760751"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 155 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760752"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 159 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760753"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 162 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760754"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 166 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760755"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 169 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760756"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 173 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760757"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 176 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760758"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 180 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760759"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 183 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760760"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 187 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760761"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 190 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760762"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 194 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760763"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 197 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760764"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 201 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760765"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 204 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760766"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 208 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760767"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 211 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760768"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 215 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760769"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 218 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760770"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 222 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760771"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 225 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760772"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 229 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760773"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 232 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760774"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 236 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760775"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 239 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760776"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 243 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760777"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 246 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760778"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 250 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760779"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 253 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760780"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 257 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760781"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 260 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760782"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 264 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760783"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 267 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760784"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 271 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760785"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 274 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760786"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 278 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760787"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 281 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760788"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 285 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760789"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 288 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760790"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 292 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760791"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 295 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760792"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 299 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760793"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 302 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760794"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 306 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760795"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 309 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760796"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 313 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760797"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 316 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760798"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 320 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760799"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 323 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760800"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 327 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760801"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 330 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760802"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 334 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760803"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 337 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760804"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 341 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760805"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 344 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760806"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 348 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760807"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 351 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760808"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 355 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760809"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 358 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760810"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 362 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760811"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 365 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760812"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 369 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760813"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 372 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760814"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 376 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760815"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 379 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760816"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 383 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760817"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 386 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760818"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 390 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760819"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 393 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760820"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 397 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760821"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 400 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760822"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 404 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760823"></a>

## boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 407 · prototype

```
boost::type_traits::is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760824"></a>

## is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 430 · prototype

```
is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760825"></a>

## is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 433 · prototype

```
is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760826"></a>

## is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 437 · prototype

```
is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760827"></a>

## is_function_ptr_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_helper.hpp, строка 440 · prototype

```
is_function_ptr_helper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760828"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 40 · prototype

```
no_type BOOST_TT_DECL boost::type_traits::is_function_ptr_tester(...)
```

Комментарий исходника

```
Note it is acceptable to use ellipsis here, since the argument will
always be a pointer type of some sort (JM 2005/06/04):
```

<a id="sym-1760829"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 47 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1760830"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 50 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760831"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 54 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1760832"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 57 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1760833"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 61 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1760834"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 64 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1760835"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 67 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760836"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 70 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760837"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 74 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760838"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 77 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760839"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 81 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760840"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 84 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760841"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 87 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760842"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 90 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760843"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 94 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760844"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 97 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760845"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 101 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760846"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 104 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760847"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 107 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760848"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 110 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760849"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 114 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760850"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 117 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760851"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 121 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760852"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 124 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760853"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 127 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760854"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 130 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760855"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 134 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760856"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 137 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760857"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 141 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760858"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 144 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760859"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 147 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760860"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 150 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760861"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 154 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760862"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 157 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760863"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 161 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760864"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 164 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760865"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 167 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760866"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 170 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760867"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 174 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760868"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 177 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760869"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 181 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760870"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 184 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760871"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 187 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760872"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 190 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760873"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 194 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760874"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 197 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760875"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 201 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760876"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 204 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760877"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 207 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760878"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 210 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760879"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 214 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760880"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 217 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760881"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 221 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760882"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 224 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760883"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 227 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760884"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 230 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760885"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 234 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760886"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 237 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760887"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 241 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760888"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 244 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760889"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 247 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760890"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 250 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760891"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 254 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760892"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 257 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760893"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 261 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760894"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 264 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760895"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 267 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760896"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 270 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760897"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 274 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760898"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 277 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760899"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 281 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760900"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 284 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760901"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 287 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760902"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 290 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760903"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 294 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760904"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 297 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760905"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 301 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760906"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 304 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760907"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 307 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760908"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 310 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760909"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 314 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760910"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 317 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760911"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 321 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760912"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 324 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760913"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 327 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760914"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 330 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760915"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 334 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760916"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 337 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760917"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 341 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760918"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 344 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760919"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 347 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760920"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 350 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760921"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 354 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760922"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 357 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760923"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 361 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760924"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 364 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760925"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 367 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760926"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 370 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760927"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 374 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760928"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 377 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760929"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 381 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760930"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 384 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760931"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 387 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760932"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 390 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760933"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 394 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760934"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 397 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760935"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 401 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760936"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 404 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760937"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 407 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760938"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 410 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760939"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 414 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760940"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 417 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760941"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 421 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760942"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 424 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760943"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 427 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760944"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 430 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760945"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 434 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760946"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 437 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760947"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 441 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760948"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 444 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760949"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 447 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760950"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 450 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760951"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 454 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760952"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 457 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760953"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 461 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760954"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 464 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760955"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 467 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760956"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 470 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760957"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 474 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760958"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 477 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760959"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 481 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760960"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 484 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760961"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 487 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760962"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 490 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760963"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 494 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760964"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 497 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760965"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 501 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760966"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 504 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760967"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 507 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760968"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 510 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760969"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 514 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760970"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 517 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760971"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 521 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760972"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 524 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760973"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 527 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760974"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 530 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760975"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 534 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760976"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 537 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760977"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 541 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760978"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 544 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760979"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 547 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760980"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 550 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (*)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760981"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 554 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__stdcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760982"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 557 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__vectorcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760983"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 561 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__fastcall *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760984"></a>

## boost::type_traits::is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 564 · prototype

```
yes_type boost::type_traits::is_function_ptr_tester(R (__cdecl *)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760985"></a>

## is_function_ptr_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_function_ptr_tester.hpp, строка 588 · prototype

```
yes_type is_function_ptr_tester(R (*)(BOOST_PP_ENUM_PARAMS (BOOST_PP_COUNTER,T)))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760986"></a>

## boost::type_traits_detail::has_one_operator_call_helper::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_likely_lambda.hpp, строка 48 · prototype

```
boost::true_type boost::type_traits_detail::has_one_operator_call_helper::test(decltype(& Q::operator ()) *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760987"></a>

## boost::type_traits_detail::has_one_operator_call_helper::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_likely_lambda.hpp, строка 49 · prototype

```
boost::false_type boost::type_traits_detail::has_one_operator_call_helper::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760988"></a>

## boost::type_traits_detail::equivalent_function_pointer::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_likely_lambda.hpp, строка 61 · prototype

```
R (*)(Args...) boost::type_traits_detail::equivalent_function_pointer::helper(R (Q::*)(Args...)const)
```

Реализация для этой записи пока не установлена.

<a id="sym-1760989"></a>

## boost::type_traits_detail::equivalent_function_pointer::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_likely_lambda.hpp, строка 63 · prototype

```
R (*)(Args...) boost::type_traits_detail::equivalent_function_pointer::helper(R (Q::*)(Args...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1760990"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 41 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760991"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 49 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760992"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 52 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760993"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 56 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760994"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 58 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760995"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 60 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760996"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 63 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760997"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 65 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760998"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 67 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1760999"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 72 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1761000"></a>

## boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/type_traits/detail/is_mem_fun_pointer_impl.hpp, строка 75 · prototype

```
boost::type_traits::is_mem_fun_pointer_impl::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

