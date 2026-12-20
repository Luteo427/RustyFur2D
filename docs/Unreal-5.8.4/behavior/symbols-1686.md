# Записи 1685001–1686000

[По модулям](README.md) · [Предыдущий том](symbols-1685.md) · [Следующий том](symbols-1687.md)

<a id="sym-1685001"></a>

## boost::aux::match_traits::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/spirit_classic.hpp, строка 92 · function

```
compiled_type boost::aux::match_traits::compile(ExpressionT const & expr)
```

AST · строки 92–92

```
92 Возвращает expr
```

<a id="sym-1685002"></a>

## boost::aux::match_traits::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/spirit_classic.hpp, строка 95 · function

```
bool boost::aux::match_traits::matches(StringT const & str,ExpressionT const & expr)
```

AST · строки 95–101

```
97 Операция — typedef typename StringT::const_iterator const_iterator;
98 Объявляет — spirit::classic::parse_info< const_iterator > info = spirit::classic::parse(str.begin(), str.end(), expr);
100 Возвращает info.full
```

<a id="sym-1685003"></a>

## boost::aux::match_traits::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/spirit_qi.hpp, строка 54 · function

```
compiled_type boost::aux::match_traits::compile(ExpressionT const & expr)
```

AST · строки 54–57

```
56 Возвращает spirit::compile< spirit::qi::domain >(expr)
```

<a id="sym-1685004"></a>

## boost::aux::match_traits::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/spirit_qi.hpp, строка 60 · function

```
bool boost::aux::match_traits::matches(StringT const & str,ExpressionT const & expr)
```

AST · строки 60–65

```
62 Операция — typedef typename StringT::const_iterator const_iterator;
63 Объявляет — const_iterator it = str.begin(), end = str.end();
64 Возвращает (spirit::qi::parse(it, end, expr) && it == end)
```

<a id="sym-1685005"></a>

## boost::aux::match_traits::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/spirit_qi.hpp, строка 73 · function

```
compiled_type boost::aux::match_traits::compile(compiled_type const & expr)
```

AST · строки 73–73

```
73 Возвращает expr
```

<a id="sym-1685006"></a>

## boost::aux::match_traits::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/spirit_qi.hpp, строка 76 · function

```
bool boost::aux::match_traits::matches(StringT const & str,compiled_type const & expr)
```

AST · строки 76–81

```
78 Операция — typedef typename StringT::const_iterator const_iterator;
79 Объявляет — const_iterator it = str.begin(), end = str.end();
80 Возвращает (spirit::qi::parse(it, end, expr) && it == end)
```

<a id="sym-1685007"></a>

## boost::aux::match_traits::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/std_regex.hpp, строка 60 · function

```
compiled_type boost::aux::match_traits::compile(ExpressionT const & expr)
```

AST · строки 60–60

```
60 Возвращает expr
```

<a id="sym-1685008"></a>

## boost::aux::match_traits::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/std_regex.hpp, строка 63 · function

```
bool boost::aux::match_traits::matches(StringT const & str,std::basic_regex<CharT,ReTraitsT> const & expr,std::regex_constants::match_flag_type flags=std::regex_constants::match_default)
```

AST · строки 63–66

```
65 Возвращает std::regex_match(str.begin(), str.end(), expr, flags)
```

<a id="sym-1685009"></a>

## boost::aux::match_traits::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/std_regex.hpp, строка 69 · function

```
bool boost::aux::match_traits::matches(std::basic_string<CharT,StringTraitsT,AllocatorT> const & str,std::basic_regex<CharT,ReTraitsT> const & expr,std::regex_constants::match_flag_type flags=std::regex_constants::match_default)
```

AST · строки 69–73

```
71 Объявляет — const CharT* p = str.c_str();
72 Возвращает std::regex_match(p, p + str.size(), expr, flags)
```

<a id="sym-1685010"></a>

## boost::aux::match_traits::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/xpressive.hpp, строка 51 · function

```
compiled_type boost::aux::match_traits::compile(ExpressionT const & expr)
```

AST · строки 51–51

```
51 Возвращает expr
```

<a id="sym-1685011"></a>

## boost::aux::match_traits::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/xpressive.hpp, строка 54 · function

```
bool boost::aux::match_traits::matches(StringT const & str,xpressive::basic_regex<T> const & expr,xpressive::regex_constants::match_flag_type flags=xpressive::regex_constants::match_default)
```

Возвращает результат xpressive::regex_match с аргументами str, expr, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает xpressive::regex_match(str, expr, flags)
```

<a id="sym-1685012"></a>

## boost::aux::match_traits::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/xpressive.hpp, строка 60 · function

```
bool boost::aux::match_traits::matches(std::basic_string<CharT,TraitsT,AllocatorT> const & str,xpressive::basic_regex<const CharT * > const & expr,xpressive::regex_constants::match_flag_type flags=xpressive::regex_constants::match_default)
```

AST · строки 60–64

```
62 Объявляет — const CharT* p = str.c_str();
63 Возвращает xpressive::regex_match(p, p + str.size(), expr, flags)
```

<a id="sym-1685013"></a>

## boost::trivial::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/trivial.hpp, строка 54 · prototype

```
BOOST_LOG_API const CharT * boost::trivial::to_string(severity_level lvl)
```

Комментарий исходника

```
! Returns stringized enumeration value or \c NULL, if the value is not valid
```

<a id="sym-1685014"></a>

## boost::trivial::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/trivial.hpp, строка 57 · function

```
const char * boost::trivial::to_string(severity_level lvl)
```

AST · строки 57–60

```
59 Возвращает boost::log::trivial::to_string< char >(lvl)
```

<a id="sym-1685015"></a>

## boost::trivial::from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/trivial.hpp, строка 64 · prototype

```
BOOST_LOG_API bool boost::trivial::from_string(const CharT * str,std::size_t len,severity_level & lvl)
```

Комментарий исходника

```
! Parses enumeration value from string and returns \c true on success and \c false otherwise
```

<a id="sym-1685016"></a>

## boost::trivial::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/trivial.hpp, строка 68 · function

```
std::basic_ostream<CharT,TraitsT> & boost::trivial::operator <<(std::basic_ostream<CharT,TraitsT> & strm,severity_level lvl)
```

Границы Ctags · строки 68–77

```
71 Объявляет — const CharT* str = boost::log::trivial::to_string< CharT >(lvl);
72 Если (BOOST_LIKELY(!!str))
73   Операция — strm << str
74 Иначе
75   Операция — strm << static_cast< int >(lvl)
76 Возвращает strm
```

<a id="sym-1685017"></a>

## boost::trivial::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/trivial.hpp, строка 81 · prototype

```
BOOST_LOG_API std::basic_istream<CharT,TraitsT> & boost::trivial::operator >>(std::basic_istream<CharT,TraitsT> & strm,severity_level & lvl)
```

Комментарий исходника

```
! Reads stringized representation of the severity level from the stream
```

<a id="sym-1685018"></a>

## boost::trivial::logger::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/trivial.hpp, строка 105 · prototype

```
BOOST_LOG_API logger_type & boost::trivial::logger::get()
```

Комментарий исходника

```
!
Returns a reference to the trivial logger instance
```

<a id="sym-1685019"></a>

## boost::trivial::logger::registration_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/trivial.hpp, строка 110 · function

```
const char * boost::trivial::logger::registration_file()
```

AST · строки 110–110

```
110 Возвращает __FILE__
```

<a id="sym-1685020"></a>

## boost::trivial::logger::construct_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/trivial.hpp, строка 111 · prototype

```
BOOST_LOG_API logger_type boost::trivial::logger::construct_logger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1685021"></a>

## boost::aux::eh_root::eh_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 66 · function

```
boost::aux::eh_root::eh_root(handler_type const & handler)
```

AST · строки 66–68

```
66 Инициализирует — : m_Handler(handler)
67 Пустое тело функции.
```

<a id="sym-1685022"></a>

## boost::aux::eh_root::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 71 · function

```
void boost::aux::eh_root::operator ()() const
```

AST · строки 71–74

```
73 Выбрасывает исключение — throw;
```

<a id="sym-1685023"></a>

## boost::aux::eh_cons::eh_cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 91 · function

```
boost::aux::eh_cons::eh_cons(handler_type const & handler)
```

AST · строки 91–93

```
91 Инициализирует — : base_type(handler)
92 Пустое тело функции.
```

<a id="sym-1685024"></a>

## boost::aux::eh_cons::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 96 · function

```
void boost::aux::eh_cons::operator ()() const
```

AST · строки 96–106

```
98 Защищённый блок — try
100   Вызывает base_type::operator()()
102   Обработчик исключения — catch (ExceptionT& e)
104     Вызывает this->m_Handler(e)
```

<a id="sym-1685025"></a>

## boost::exception_handler::exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 152 · function

```
boost::exception_handler::exception_handler(handler_type const & handler)
```

AST · строки 152–154

```
152 Инициализирует — : base_type(handler)
153 Пустое тело функции.
```

<a id="sym-1685026"></a>

## boost::exception_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 162 · function

```
void boost::exception_handler::operator ()() const
```

AST · строки 162–165

```
164 Вызывает base_type::operator()()
```

<a id="sym-1685027"></a>

## boost::nothrow_exception_handler::nothrow_exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 196 · function

```
boost::nothrow_exception_handler::nothrow_exception_handler(handler_type const & handler)
```

AST · строки 196–198

```
196 Инициализирует — : base_type(handler)
197 Пустое тело функции.
```

<a id="sym-1685028"></a>

## boost::nothrow_exception_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 207 · function

```
void boost::nothrow_exception_handler::operator ()() const
```

AST · строки 207–217

```
209 Защищённый блок — try
211   Вызывает base_type::operator()()
213   Обработчик исключения — catch (...)
215     Вызывает this->m_Handler()
```

<a id="sym-1685029"></a>

## boost::make_exception_suppressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 223 · function

```
nop boost::make_exception_suppressor()
```

Возвращает результат nop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает nop()
```

<a id="sym-1685030"></a>

## boost::make_exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 234 · function

```
boost::lazy_enable_if_c<aux::has_exception_types<HandlerT>::value,aux::make_self_contained_exception_handler<exception_handler,HandlerT>>::type boost::make_exception_handler(HandlerT const & handler)
```

AST · строки 234–238

```
236 Операция — typedef typename aux::make_self_contained_exception_handler< exception_handler, HandlerT >::type eh_t;
237 Возвращает eh_t(handler)
```

<a id="sym-1685031"></a>

## boost::make_exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/exception_handler.hpp, строка 244 · function

```
boost::lazy_enable_if_c<aux::has_exception_types<HandlerT>::value,aux::make_self_contained_exception_handler<nothrow_exception_handler,HandlerT>>::type boost::make_exception_handler(HandlerT const & handler,std::nothrow_t const &)
```

AST · строки 244–248

```
246 Операция — typedef typename aux::make_self_contained_exception_handler< nothrow_exception_handler, HandlerT >::type eh_t;
247 Возвращает eh_t(handler)
```

<a id="sym-1685032"></a>

## boost::basic_formatting_ostream::sentry::sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 160 · function

```
boost::basic_formatting_ostream::sentry::sentry(basic_formatting_ostream & strm)
```

AST · строки 160–162

```
160 Инициализирует — : base_type(strm.stream())
161 Пустое тело функции.
```

<a id="sym-1685033"></a>

## boost::basic_formatting_ostream::basic_formatting_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 228 · function

```
boost::basic_formatting_ostream::basic_formatting_ostream()
```

AST · строки 228–231

```
228 Инициализирует — : m_stream(&m_streambuf)
230 Вызывает init_stream()
```

<a id="sym-1685034"></a>

## boost::basic_formatting_ostream::basic_formatting_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 240 · function

```
boost::basic_formatting_ostream::basic_formatting_ostream(string_type & str)
```

AST · строки 240–245

```
240 Инициализирует — : m_streambuf(str), m_stream(&m_streambuf)
244 Вызывает init_stream()
```

<a id="sym-1685035"></a>

## boost::basic_formatting_ostream::~basic_formatting_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 250 · function

```
boost::basic_formatting_ostream::~basic_formatting_ostream()
```

AST · строки 250–254

```
252 Если (m_streambuf.storage())
253   Вызывает flush()
```

<a id="sym-1685036"></a>

## boost::basic_formatting_ostream::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 261 · function

```
void boost::basic_formatting_ostream::attach(string_type & str)
```

AST · строки 261–265

```
263 Вызывает m_streambuf.attach(str)
264 Вызывает m_stream.clear(ostream_type::goodbit)
```

<a id="sym-1685037"></a>

## boost::basic_formatting_ostream::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 269 · function

```
void boost::basic_formatting_ostream::detach()
```

AST · строки 269–273

```
271 Вызывает m_streambuf.detach()
272 Вызывает m_stream.clear(ostream_type::badbit)
```

<a id="sym-1685038"></a>

## boost::basic_formatting_ostream::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 278 · function

```
string_type const & boost::basic_formatting_ostream::str() const
```

Границы Ctags · строки 278–286

```
280 Объявляет — string_type* const storage = m_streambuf.storage();
281 Вызывает BOOST_ASSERT(storage != NULL)
283 Вызывает m_streambuf.pubsync()
285 Возвращает *storage
```

<a id="sym-1685039"></a>

## boost::basic_formatting_ostream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 291 · function

```
ostream_type & boost::basic_formatting_ostream::stream()
```

Границы Ctags · строки 291–291

```
291 Возвращает m_stream
```

<a id="sym-1685040"></a>

## boost::basic_formatting_ostream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 296 · function

```
ostream_type const & boost::basic_formatting_ostream::stream() const
```

Границы Ctags · строки 296–296

```
296 Возвращает m_stream
```

<a id="sym-1685041"></a>

## boost::basic_formatting_ostream::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 299 · function

```
fmtflags boost::basic_formatting_ostream::flags() const
```

Возвращает результат m_stream.flags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает m_stream.flags()
```

<a id="sym-1685042"></a>

## boost::basic_formatting_ostream::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 300 · function

```
fmtflags boost::basic_formatting_ostream::flags(fmtflags f)
```

Возвращает результат m_stream.flags с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает m_stream.flags(f)
```

<a id="sym-1685043"></a>

## boost::basic_formatting_ostream::setf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 301 · function

```
fmtflags boost::basic_formatting_ostream::setf(fmtflags f)
```

Возвращает результат m_stream.setf с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает m_stream.setf(f)
```

<a id="sym-1685044"></a>

## boost::basic_formatting_ostream::setf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 302 · function

```
fmtflags boost::basic_formatting_ostream::setf(fmtflags f,fmtflags mask)
```

Возвращает результат m_stream.setf с аргументами f, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает m_stream.setf(f, mask)
```

<a id="sym-1685045"></a>

## boost::basic_formatting_ostream::unsetf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 303 · function

```
void boost::basic_formatting_ostream::unsetf(fmtflags f)
```

Передаёт управление m_stream.unsetf с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 303–303

```
303 Вызывает m_stream.unsetf(f)
```

<a id="sym-1685046"></a>

## boost::basic_formatting_ostream::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 305 · function

```
std::streamsize boost::basic_formatting_ostream::precision() const
```

Возвращает результат m_stream.precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает m_stream.precision()
```

<a id="sym-1685047"></a>

## boost::basic_formatting_ostream::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 306 · function

```
std::streamsize boost::basic_formatting_ostream::precision(std::streamsize p)
```

Возвращает результат m_stream.precision с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает m_stream.precision(p)
```

<a id="sym-1685048"></a>

## boost::basic_formatting_ostream::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 308 · function

```
std::streamsize boost::basic_formatting_ostream::width() const
```

Возвращает результат m_stream.width без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает m_stream.width()
```

<a id="sym-1685049"></a>

## boost::basic_formatting_ostream::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 309 · function

```
std::streamsize boost::basic_formatting_ostream::width(std::streamsize w)
```

Возвращает результат m_stream.width с аргументами w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает m_stream.width(w)
```

<a id="sym-1685050"></a>

## boost::basic_formatting_ostream::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 311 · function

```
std::locale boost::basic_formatting_ostream::getloc() const
```

Возвращает результат m_stream.getloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает m_stream.getloc()
```

<a id="sym-1685051"></a>

## boost::basic_formatting_ostream::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 312 · function

```
std::locale boost::basic_formatting_ostream::imbue(std::locale const & loc)
```

Возвращает результат m_stream.imbue с аргументами loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает m_stream.imbue(loc)
```

<a id="sym-1685052"></a>

## boost::basic_formatting_ostream::xalloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 314 · function

```
int boost::basic_formatting_ostream::xalloc()
```

Возвращает результат ostream_type::xalloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–314

```
314 Возвращает ostream_type::xalloc()
```

<a id="sym-1685053"></a>

## boost::basic_formatting_ostream::iword

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 315 · function

```
long & boost::basic_formatting_ostream::iword(int index)
```

Возвращает результат m_stream.iword с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 315–315

```
315 Возвращает m_stream.iword(index)
```

<a id="sym-1685054"></a>

## boost::basic_formatting_ostream::pword

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 316 · function

```
void * & boost::basic_formatting_ostream::pword(int index)
```

Возвращает результат m_stream.pword с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 316–316

```
316 Возвращает m_stream.pword(index)
```

<a id="sym-1685055"></a>

## boost::basic_formatting_ostream::register_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 318 · function

```
void boost::basic_formatting_ostream::register_callback(event_callback fn,int index)
```

Передаёт управление m_stream.register_callback с аргументами fn, index. Сам вызов записан как отдельная инструкция.

AST · строки 318–318

```
318 Вызывает m_stream.register_callback(fn, index)
```

<a id="sym-1685056"></a>

## boost::basic_formatting_ostream::sync_with_stdio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 320 · function

```
bool boost::basic_formatting_ostream::sync_with_stdio(bool sync=true)
```

Возвращает результат ostream_type::sync_with_stdio с аргументами sync. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает ostream_type::sync_with_stdio(sync)
```

<a id="sym-1685057"></a>

## boost::basic_formatting_ostream::rdstate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 326 · function

```
iostate boost::basic_formatting_ostream::rdstate() const
```

Возвращает результат m_stream.rdstate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает m_stream.rdstate()
```

<a id="sym-1685058"></a>

## boost::basic_formatting_ostream::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 327 · function

```
void boost::basic_formatting_ostream::clear(iostate state=goodbit)
```

Передаёт управление m_stream.clear с аргументами state. Сам вызов записан как отдельная инструкция.

AST · строки 327–327

```
327 Вызывает m_stream.clear(state)
```

<a id="sym-1685059"></a>

## boost::basic_formatting_ostream::setstate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 328 · function

```
void boost::basic_formatting_ostream::setstate(iostate state)
```

Передаёт управление m_stream.setstate с аргументами state. Сам вызов записан как отдельная инструкция.

AST · строки 328–328

```
328 Вызывает m_stream.setstate(state)
```

<a id="sym-1685060"></a>

## boost::basic_formatting_ostream::good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 329 · function

```
bool boost::basic_formatting_ostream::good() const
```

Возвращает результат m_stream.good без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–329

```
329 Возвращает m_stream.good()
```

<a id="sym-1685061"></a>

## boost::basic_formatting_ostream::eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 330 · function

```
bool boost::basic_formatting_ostream::eof() const
```

Возвращает результат m_stream.eof без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–330

```
330 Возвращает m_stream.eof()
```

<a id="sym-1685062"></a>

## boost::basic_formatting_ostream::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 331 · function

```
bool boost::basic_formatting_ostream::fail() const
```

Возвращает результат m_stream.fail без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает m_stream.fail()
```

<a id="sym-1685063"></a>

## boost::basic_formatting_ostream::bad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 332 · function

```
bool boost::basic_formatting_ostream::bad() const
```

Возвращает результат m_stream.bad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–332

```
332 Возвращает m_stream.bad()
```

<a id="sym-1685064"></a>

## boost::basic_formatting_ostream::exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 334 · function

```
iostate boost::basic_formatting_ostream::exceptions() const
```

Возвращает результат m_stream.exceptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает m_stream.exceptions()
```

<a id="sym-1685065"></a>

## boost::basic_formatting_ostream::exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 335 · function

```
void boost::basic_formatting_ostream::exceptions(iostate s)
```

Передаёт управление m_stream.exceptions с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 335–335

```
335 Вызывает m_stream.exceptions(s)
```

<a id="sym-1685066"></a>

## boost::basic_formatting_ostream::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 337 · function

```
ostream_type * boost::basic_formatting_ostream::tie() const
```

Возвращает результат m_stream.tie без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает m_stream.tie()
```

<a id="sym-1685067"></a>

## boost::basic_formatting_ostream::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 338 · function

```
ostream_type * boost::basic_formatting_ostream::tie(ostream_type * strm)
```

Возвращает результат m_stream.tie с аргументами strm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–338

```
338 Возвращает m_stream.tie(strm)
```

<a id="sym-1685068"></a>

## boost::basic_formatting_ostream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 340 · function

```
streambuf_type * boost::basic_formatting_ostream::rdbuf() const
```

Применяет унарный оператор & к m_streambuf и возвращает результат.

AST · строки 340–340

```
340 Возвращает &m_streambuf
```

<a id="sym-1685069"></a>

## boost::basic_formatting_ostream::copyfmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 342 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::copyfmt(std::basic_ios<char_type,traits_type> & rhs)
```

Границы Ctags · строки 342–346

```
344 Вызывает m_stream.copyfmt(rhs)
345 Возвращает *this
```

<a id="sym-1685070"></a>

## boost::basic_formatting_ostream::copyfmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 347 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::copyfmt(basic_formatting_ostream & rhs)
```

Границы Ctags · строки 347–351

```
349 Вызывает m_stream.copyfmt(rhs.stream())
350 Возвращает *this
```

<a id="sym-1685071"></a>

## boost::basic_formatting_ostream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 353 · function

```
char_type boost::basic_formatting_ostream::fill() const
```

Возвращает результат m_stream.fill без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает m_stream.fill()
```

<a id="sym-1685072"></a>

## boost::basic_formatting_ostream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 354 · function

```
char_type boost::basic_formatting_ostream::fill(char_type ch)
```

Возвращает результат m_stream.fill с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–354

```
354 Возвращает m_stream.fill(ch)
```

<a id="sym-1685073"></a>

## boost::basic_formatting_ostream::narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 356 · function

```
char boost::basic_formatting_ostream::narrow(char_type ch,char def) const
```

Возвращает результат m_stream.narrow с аргументами ch, def. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает m_stream.narrow(ch, def)
```

<a id="sym-1685074"></a>

## boost::basic_formatting_ostream::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 357 · function

```
char_type boost::basic_formatting_ostream::widen(char ch) const
```

Возвращает результат m_stream.widen с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает m_stream.widen(ch)
```

<a id="sym-1685075"></a>

## boost::basic_formatting_ostream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 360 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::flush()
```

Границы Ctags · строки 360–364

```
362 Вызывает m_stream.flush()
363 Возвращает *this
```

<a id="sym-1685076"></a>

## boost::basic_formatting_ostream::tellp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 366 · function

```
pos_type boost::basic_formatting_ostream::tellp()
```

Возвращает результат m_stream.tellp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает m_stream.tellp()
```

<a id="sym-1685077"></a>

## boost::basic_formatting_ostream::seekp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 367 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::seekp(pos_type pos)
```

Границы Ctags · строки 367–371

```
369 Вызывает m_stream.seekp(pos)
370 Возвращает *this
```

<a id="sym-1685078"></a>

## boost::basic_formatting_ostream::seekp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 372 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::seekp(off_type off,std::ios_base::seekdir dir)
```

Границы Ctags · строки 372–376

```
374 Вызывает m_stream.seekp(off, dir)
375 Возвращает *this
```

<a id="sym-1685079"></a>

## boost::basic_formatting_ostream::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 378 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::put(char_type c)
```

Границы Ctags · строки 378–382

```
380 Вызывает m_stream.put(c)
381 Возвращает *this
```

<a id="sym-1685080"></a>

## boost::basic_formatting_ostream::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 386 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::basic_formatting_ostream::put(OtherCharT c)
```

AST · строки 386–390

```
388 Вызывает write(&c, 1)
389 Возвращает *this
```

<a id="sym-1685081"></a>

## boost::basic_formatting_ostream::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 392 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::write(const char_type * p,std::streamsize size)
```

Границы Ctags · строки 392–396

```
394 Вызывает m_stream.write(p, size)
395 Возвращает *this
```

<a id="sym-1685082"></a>

## boost::basic_formatting_ostream::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 400 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::basic_formatting_ostream::write(const OtherCharT * p,std::streamsize size)
```

AST · строки 400–416

```
402 Объявляет — sentry guard(*this);
403 Если (!!guard)
405   Вызывает m_stream.flush()
407   Если (!m_streambuf.storage_overflow())
409     Объявляет — string_type* storage = m_streambuf.storage();
410     Если (!aux::code_convert(p, static_cast< std::size_t >(size), *storage, m_streambuf.max_size(), m_stream.getloc()))
411       Вызывает m_streambuf.storage_overflow(true)
415 Возвращает *this
```

<a id="sym-1685083"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 418 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(ios_base_manip manip)
```

Границы Ctags · строки 418–422

```
420 Операция — m_stream << manip
421 Возвращает *this
```

<a id="sym-1685084"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 423 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(basic_ios_manip manip)
```

Границы Ctags · строки 423–427

```
425 Операция — m_stream << manip
426 Возвращает *this
```

<a id="sym-1685085"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 428 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(stream_manip manip)
```

Границы Ctags · строки 428–432

```
430 Операция — m_stream << manip
431 Возвращает *this
```

<a id="sym-1685086"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 434 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(char c)
```

Возвращает результат this->formatted_write с аргументами &c, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 434–437

```
436 Возвращает this->formatted_write(&c, 1)
```

<a id="sym-1685087"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 438 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(const char * p)
```

Границы Ctags · строки 438–441

```
440 Возвращает this->formatted_write(p, static_cast< std::streamsize >(std::char_traits< char >::length(p)))
```

<a id="sym-1685088"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 446 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(wchar_t c)
```

Возвращает результат this->formatted_write с аргументами &c, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 446–449

```
448 Возвращает this->formatted_write(&c, 1)
```

<a id="sym-1685089"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 450 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(const wchar_t * p)
```

Границы Ctags · строки 450–453

```
452 Возвращает this->formatted_write(p, static_cast< std::streamsize >(std::char_traits< wchar_t >::length(p)))
```

<a id="sym-1685090"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 457 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(char16_t c)
```

Возвращает результат this->formatted_write с аргументами &c, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 457–460

```
459 Возвращает this->formatted_write(&c, 1)
```

<a id="sym-1685091"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 461 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(const char16_t * p)
```

Границы Ctags · строки 461–464

```
463 Возвращает this->formatted_write(p, static_cast< std::streamsize >(std::char_traits< char16_t >::length(p)))
```

<a id="sym-1685092"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 467 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(char32_t c)
```

Возвращает результат this->formatted_write с аргументами &c, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 467–470

```
469 Возвращает this->formatted_write(&c, 1)
```

<a id="sym-1685093"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 471 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(const char32_t * p)
```

Границы Ctags · строки 471–474

```
473 Возвращает this->formatted_write(p, static_cast< std::streamsize >(std::char_traits< char32_t >::length(p)))
```

<a id="sym-1685094"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 478 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(bool value)
```

Границы Ctags · строки 478–482

```
480 Операция — m_stream << value
481 Возвращает *this
```

<a id="sym-1685095"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 483 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(signed char value)
```

Границы Ctags · строки 483–487

```
485 Операция — m_stream << value
486 Возвращает *this
```

<a id="sym-1685096"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 488 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(unsigned char value)
```

Границы Ctags · строки 488–492

```
490 Операция — m_stream << value
491 Возвращает *this
```

<a id="sym-1685097"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 493 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(short value)
```

Границы Ctags · строки 493–497

```
495 Операция — m_stream << value
496 Возвращает *this
```

<a id="sym-1685098"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 498 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(unsigned short value)
```

Границы Ctags · строки 498–502

```
500 Операция — m_stream << value
501 Возвращает *this
```

<a id="sym-1685099"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 503 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(int value)
```

Границы Ctags · строки 503–507

```
505 Операция — m_stream << value
506 Возвращает *this
```

<a id="sym-1685100"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 508 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(unsigned int value)
```

Границы Ctags · строки 508–512

```
510 Операция — m_stream << value
511 Возвращает *this
```

<a id="sym-1685101"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 513 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(long value)
```

Границы Ctags · строки 513–517

```
515 Операция — m_stream << value
516 Возвращает *this
```

<a id="sym-1685102"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 518 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(unsigned long value)
```

Границы Ctags · строки 518–522

```
520 Операция — m_stream << value
521 Возвращает *this
```

<a id="sym-1685103"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 524 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(long long value)
```

Границы Ctags · строки 524–528

```
526 Операция — m_stream << value
527 Возвращает *this
```

<a id="sym-1685104"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 529 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(unsigned long long value)
```

Границы Ctags · строки 529–533

```
531 Операция — m_stream << value
532 Возвращает *this
```

<a id="sym-1685105"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 536 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(float value)
```

Границы Ctags · строки 536–540

```
538 Операция — m_stream << value
539 Возвращает *this
```

<a id="sym-1685106"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 541 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(double value)
```

Границы Ctags · строки 541–545

```
543 Операция — m_stream << value
544 Возвращает *this
```

<a id="sym-1685107"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 546 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(long double value)
```

Границы Ctags · строки 546–550

```
548 Операция — m_stream << value
549 Возвращает *this
```

<a id="sym-1685108"></a>

## boost::basic_formatting_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 552 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::operator <<(std::basic_streambuf<char_type,traits_type> * buf)
```

Границы Ctags · строки 552–556

```
554 Операция — m_stream << buf
555 Возвращает *this
```

<a id="sym-1685109"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 560 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,std::basic_string<OtherCharT,OtherTraitsT,OtherAllocatorT> const & str)
```

AST · строки 560–563

```
562 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685110"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 568 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,std::basic_string_view<OtherCharT,OtherTraitsT> const & str)
```

AST · строки 568–571

```
570 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685111"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 576 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,basic_string_literal<OtherCharT,OtherTraitsT> const & str)
```

AST · строки 576–579

```
578 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685112"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 583 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,basic_string_view<OtherCharT,OtherTraitsT> const & str)
```

AST · строки 583–586

```
585 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685113"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 591 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,basic_string_ref<OtherCharT,OtherTraitsT> const & str)
```

AST · строки 591–594

```
593 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685114"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 598 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,std::basic_string<OtherCharT,OtherTraitsT,OtherAllocatorT> & str)
```

AST · строки 598–601

```
600 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685115"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 606 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,std::basic_string_view<OtherCharT,OtherTraitsT> & str)
```

AST · строки 606–609

```
608 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685116"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 614 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,basic_string_literal<OtherCharT,OtherTraitsT> & str)
```

AST · строки 614–617

```
616 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685117"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 621 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,basic_string_view<OtherCharT,OtherTraitsT> & str)
```

AST · строки 621–624

```
623 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685118"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 629 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream & strm,basic_string_ref<OtherCharT,OtherTraitsT> & str)
```

AST · строки 629–632

```
631 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685119"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 637 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,std::basic_string<OtherCharT,OtherTraitsT,OtherAllocatorT> const & str)
```

AST · строки 637–640

```
639 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685120"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 645 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,std::basic_string_view<OtherCharT,OtherTraitsT> const & str)
```

AST · строки 645–648

```
647 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685121"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 653 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,basic_string_literal<OtherCharT,OtherTraitsT> const & str)
```

AST · строки 653–656

```
655 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685122"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 660 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,basic_string_view<OtherCharT,OtherTraitsT> const & str)
```

AST · строки 660–663

```
662 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685123"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 668 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,basic_string_ref<OtherCharT,OtherTraitsT> const & str)
```

AST · строки 668–671

```
670 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685124"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 675 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,std::basic_string<OtherCharT,OtherTraitsT,OtherAllocatorT> & str)
```

AST · строки 675–678

```
677 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685125"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 683 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,std::basic_string_view<OtherCharT,OtherTraitsT> & str)
```

AST · строки 683–686

```
685 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685126"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 691 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,basic_string_literal<OtherCharT,OtherTraitsT> & str)
```

AST · строки 691–694

```
693 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685127"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 698 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,basic_string_view<OtherCharT,OtherTraitsT> & str)
```

AST · строки 698–701

```
700 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685128"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 706 · function

```
aux::enable_if_streamable_char_type<OtherCharT,basic_formatting_ostream &>::type boost::operator <<(basic_formatting_ostream && strm,basic_string_ref<OtherCharT,OtherTraitsT> & str)
```

AST · строки 706–709

```
708 Возвращает strm.formatted_write(str.data(), static_cast< std::streamsize >(str.size()))
```

<a id="sym-1685129"></a>

## boost::basic_formatting_ostream::init_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 713 · function

```
void boost::basic_formatting_ostream::init_stream()
```

AST · строки 713–726

```
715 Вызывает m_stream.exceptions(ostream_type::goodbit)
716 Вызывает m_stream.clear(m_streambuf.storage() ? ostream_type::goodbit : ostream_type::badbit)
717 Вызывает m_stream.flags ( ostream_type::dec | ostream_type::skipws | ostream_type::boolalpha // this differs from the default stream flags but makes logs look better )
723 Вызывает m_stream.width(0)
724 Вызывает m_stream.precision(6)
725 Вызывает m_stream.fill(static_cast< char_type >(' '))
```

<a id="sym-1685130"></a>

## boost::basic_formatting_ostream::formatted_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 729 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::formatted_write(const char_type * p,std::streamsize size)
```

Границы Ctags · строки 729–745

```
731 Объявляет — sentry guard(*this);
732 Если (!!guard)
734   Вызывает m_stream.flush()
736   Если (m_stream.width() <= size)
737     Вызывает m_streambuf.append(p, static_cast< std::size_t >(size))
738   Иначе
739     Вызывает this->aligned_write(p, size)
741   Вызывает m_stream.width(0)
744 Возвращает *this
```

<a id="sym-1685131"></a>

## boost::basic_formatting_ostream::formatted_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 748 · function

```
basic_formatting_ostream & boost::basic_formatting_ostream::formatted_write(const OtherCharT * p,std::streamsize size)
```

Границы Ctags · строки 748–770

```
750 Объявляет — sentry guard(*this);
751 Если (!!guard)
753   Вызывает m_stream.flush()
755   Если (m_stream.width() <= size)
757     Если (!m_streambuf.storage_overflow())
759       Если (!aux::code_convert(p, static_cast< std::size_t >(size), *m_streambuf.storage(), m_streambuf.max_size(), m_stream.getloc()))
760         Вызывает m_streambuf.storage_overflow(true)
763   Иначе
764     Вызывает this->aligned_write(p, size)
766   Вызывает m_stream.width(0)
769 Возвращает *this
```

<a id="sym-1685132"></a>

## boost::basic_formatting_ostream::aligned_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 772 · prototype

```
void boost::basic_formatting_ostream::aligned_write(const char_type * p,std::streamsize size)
```

[Разбор связанной реализации](symbols-1686.md#sym-1685134)

<a id="sym-1685133"></a>

## boost::basic_formatting_ostream::aligned_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 775 · prototype

```
void boost::basic_formatting_ostream::aligned_write(const OtherCharT * p,std::streamsize size)
```

[Разбор связанной реализации](symbols-1686.md#sym-1685135)

<a id="sym-1685134"></a>

## boost::basic_formatting_ostream::aligned_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 855 · function

```
void boost::basic_formatting_ostream::aligned_write(const char_type * p,std::streamsize size)
```

AST · строки 855–870

```
857 Объявляет — typename string_type::size_type const alignment_size = static_cast< typename string_type::size_type >(m_stream.width() - size);
859 Объявляет — const bool align_left = (m_stream.flags() & ostream_type::adjustfield) == ostream_type::left;
860 Если (align_left)
862   Вызывает m_streambuf.append(p, static_cast< std::size_t >(size))
863   Вызывает m_streambuf.append(alignment_size, m_stream.fill())
865 Иначе
867   Вызывает m_streambuf.append(alignment_size, m_stream.fill())
868   Вызывает m_streambuf.append(p, static_cast< std::size_t >(size))
```

<a id="sym-1685135"></a>

## boost::basic_formatting_ostream::aligned_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 874 · function

```
void boost::basic_formatting_ostream::aligned_write(const OtherCharT * p,std::streamsize size)
```

AST · строки 874–898

```
876 Объявляет — string_type* const storage = m_streambuf.storage();
877 Объявляет — typename string_type::size_type const alignment_size = static_cast< typename string_type::size_type >(m_stream.width() - size);
879 Объявляет — const bool align_left = (m_stream.flags() & ostream_type::adjustfield) == ostream_type::left;
880 Если (align_left)
882   Если (!m_streambuf.storage_overflow())
884     Если (!aux::code_convert(p, static_cast< std::size_t >(size), *storage, m_streambuf.max_size(), m_stream.getloc()))
885       Вызывает m_streambuf.storage_overflow(true)
887   Вызывает m_streambuf.append(alignment_size, m_stream.fill())
889 Иначе
891   Вызывает m_streambuf.append(alignment_size, m_stream.fill())
892   Если (!m_streambuf.storage_overflow())
894     Если (!aux::code_convert(p, static_cast< std::size_t >(size), *storage, m_streambuf.max_size(), m_stream.getloc()))
895       Вызывает m_streambuf.storage_overflow(true)
```

<a id="sym-1685136"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 911 · function

```
boost::log::aux::enable_formatting_ostream_generic_operator<StreamT,T,true,StreamT &>::type boost::operator <<(StreamT & strm,T value)
```

AST · строки 911–915

```
913 Операция — strm.stream() << value
914 Возвращает strm
```

<a id="sym-1685137"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 919 · function

```
boost::log::aux::enable_formatting_ostream_generic_operator<StreamT,T,false,StreamT &>::type boost::operator <<(StreamT & strm,T const & value)
```

AST · строки 919–923

```
921 Операция — strm.stream() << value
922 Возвращает strm
```

<a id="sym-1685138"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 927 · function

```
boost::log::aux::enable_formatting_ostream_generic_operator<StreamT,T,false,StreamT &>::type boost::operator <<(StreamT & strm,T & value)
```

AST · строки 927–931

```
929 Операция — strm.stream() << value
930 Возвращает strm
```

<a id="sym-1685139"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 937 · function

```
boost::log::aux::enable_formatting_ostream_generic_operator<StreamT,T,true,StreamT &>::type boost::operator <<(StreamT && strm,T value)
```

AST · строки 937–941

```
939 Операция — strm.stream() << value
940 Возвращает strm
```

<a id="sym-1685140"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 945 · function

```
boost::log::aux::enable_formatting_ostream_generic_operator<StreamT,T,false,StreamT &>::type boost::operator <<(StreamT && strm,T const & value)
```

AST · строки 945–949

```
947 Операция — strm.stream() << value
948 Возвращает strm
```

<a id="sym-1685141"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/formatting_ostream.hpp, строка 953 · function

```
boost::log::aux::enable_formatting_ostream_generic_operator<StreamT,T,false,StreamT &>::type boost::operator <<(StreamT && strm,T & value)
```

AST · строки 953–957

```
955 Операция — strm.stream() << value
956 Возвращает strm
```

<a id="sym-1685142"></a>

## boost::as_action_adapter::as_action_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/as_action.hpp, строка 35 · function

```
boost::as_action_adapter::as_action_adapter()
```

AST · строки 35–36

```
36 Инициализирует — : m_fun(fun)
36 Пустое тело функции.
```

<a id="sym-1685143"></a>

## boost::as_action_adapter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/as_action.hpp, строка 39 · function

```
result_type boost::as_action_adapter::operator () (AttributeT const & attr,ContextT const & ctx,bool & pass) const
```

Возвращает результат m_fun с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает m_fun(attr)
```

<a id="sym-1685144"></a>

## boost::as_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/as_action.hpp, строка 49 · function

```
BOOST_FORCEINLINE as_action_adapter<FunT> boost::as_action(FunT const & fun)
```

AST · строки 49–52

```
51 Возвращает as_action_adapter< FunT >(fun)
```

<a id="sym-1685145"></a>

## boost::begins_with_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/begins_with.hpp, строка 35 · function

```
bool boost::begins_with_fun::operator () (T const & left,U const & right) const
```

AST · строки 35–48

```
37 Операция — typedef typename T::const_iterator left_iterator;
38 Операция — typedef typename U::const_iterator right_iterator;
40 Объявляет — left_iterator left_it = left.begin(), left_end = left.end();
41 Объявляет — right_iterator right_it = right.begin(), right_end = right.end();
42 Цикл — for (; left_it != left_end && right_it != right_end; ++left_it, ++right_it)
44   Если (*left_it != *right_it)
45     Выходит из ближайшего цикла или switch — break;
47 Возвращает right_it == right_end
```

<a id="sym-1685146"></a>

## boost::binder1st::binder1st

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 54 · function

```
boost::binder1st::binder1st(FunT const & fun,typename aux::make_arg_type<FirstArgT>::type arg)
```

AST · строки 54–54

```
54 Инициализирует — : FunT(fun), m_arg(arg)
54 Пустое тело функции.
```

<a id="sym-1685147"></a>

## boost::binder1st::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 56 · function

```
result_type boost::binder1st::operator () () const
```

AST · строки 56–59

```
58 Возвращает FunT::operator()(m_arg)
```

<a id="sym-1685148"></a>

## boost::binder1st::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 62 · function

```
result_type boost::binder1st::operator () (T0 const & arg0) const
```

AST · строки 62–65

```
64 Возвращает FunT::operator()(m_arg, arg0)
```

<a id="sym-1685149"></a>

## boost::binder1st::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 68 · function

```
result_type boost::binder1st::operator () (T0 const & arg0,T1 const & arg1) const
```

AST · строки 68–71

```
70 Возвращает FunT::operator()(m_arg, arg0, arg1)
```

<a id="sym-1685150"></a>

## boost::binder1st::binder1st

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 83 · function

```
boost::binder1st::binder1st(FunT & fun,typename aux::make_arg_type<FirstArgT>::type arg)
```

AST · строки 83–83

```
83 Инициализирует — : m_fun(fun), m_arg(arg)
83 Пустое тело функции.
```

<a id="sym-1685151"></a>

## boost::binder1st::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 85 · function

```
result_type boost::binder1st::operator () () const
```

Возвращает результат m_fun с аргументами m_arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает m_fun(m_arg)
```

<a id="sym-1685152"></a>

## boost::binder1st::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 91 · function

```
result_type boost::binder1st::operator () (T0 const & arg0) const
```

Возвращает результат m_fun с аргументами m_arg, arg0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает m_fun(m_arg, arg0)
```

<a id="sym-1685153"></a>

## boost::binder1st::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 97 · function

```
result_type boost::binder1st::operator () (T0 const & arg0,T1 const & arg1) const
```

Возвращает результат m_fun с аргументами m_arg, arg0, arg1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает m_fun(m_arg, arg0, arg1)
```

<a id="sym-1685154"></a>

## boost::bind1st

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 108 · function

```
BOOST_FORCEINLINE binder1st<FunT,FirstArgT> boost::bind1st(FunT fun,FirstArgT const & arg)
```

AST · строки 108–111

```
110 Возвращает binder1st< FunT, FirstArgT >(fun, arg)
```

<a id="sym-1685155"></a>

## boost::bind1st

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 114 · function

```
BOOST_FORCEINLINE binder1st<FunT,FirstArgT> boost::bind1st(FunT fun,FirstArgT & arg)
```

AST · строки 114–117

```
116 Возвращает binder1st< FunT, FirstArgT >(fun, arg)
```

<a id="sym-1685156"></a>

## boost::binder2nd::binder2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 126 · function

```
boost::binder2nd::binder2nd(FunT const & fun,typename aux::make_arg_type<SecondArgT>::type arg)
```

AST · строки 126–126

```
126 Инициализирует — : FunT(fun), m_arg(arg)
126 Пустое тело функции.
```

<a id="sym-1685157"></a>

## boost::binder2nd::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 129 · function

```
result_type boost::binder2nd::operator () (T const & arg) const
```

AST · строки 129–132

```
131 Возвращает FunT::operator()(arg, m_arg)
```

<a id="sym-1685158"></a>

## boost::binder2nd::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 135 · function

```
result_type boost::binder2nd::operator () (T0 const & arg0,T1 const & arg1) const
```

AST · строки 135–138

```
137 Возвращает FunT::operator()(arg0, m_arg, arg1)
```

<a id="sym-1685159"></a>

## boost::binder2nd::binder2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 150 · function

```
boost::binder2nd::binder2nd(FunT & fun,typename aux::make_arg_type<SecondArgT>::type arg)
```

AST · строки 150–150

```
150 Инициализирует — : m_fun(fun), m_arg(arg)
150 Пустое тело функции.
```

<a id="sym-1685160"></a>

## boost::binder2nd::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 153 · function

```
result_type boost::binder2nd::operator () (T const & arg) const
```

Возвращает результат m_fun с аргументами arg, m_arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает m_fun(arg, m_arg)
```

<a id="sym-1685161"></a>

## boost::binder2nd::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 159 · function

```
result_type boost::binder2nd::operator () (T0 const & arg0,T1 const & arg1) const
```

Возвращает результат m_fun с аргументами arg0, m_arg, arg1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает m_fun(arg0, m_arg, arg1)
```

<a id="sym-1685162"></a>

## boost::bind2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 170 · function

```
BOOST_FORCEINLINE binder2nd<FunT,SecondArgT> boost::bind2nd(FunT fun,SecondArgT const & arg)
```

AST · строки 170–173

```
172 Возвращает binder2nd< FunT, SecondArgT >(fun, arg)
```

<a id="sym-1685163"></a>

## boost::bind2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 176 · function

```
BOOST_FORCEINLINE binder2nd<FunT,SecondArgT> boost::bind2nd(FunT fun,SecondArgT & arg)
```

AST · строки 176–179

```
178 Возвращает binder2nd< FunT, SecondArgT >(fun, arg)
```

<a id="sym-1685164"></a>

## boost::binder3rd::binder3rd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 188 · function

```
boost::binder3rd::binder3rd(FunT const & fun,typename aux::make_arg_type<ThirdArgT>::type arg)
```

AST · строки 188–188

```
188 Инициализирует — : FunT(fun), m_arg(arg)
188 Пустое тело функции.
```

<a id="sym-1685165"></a>

## boost::binder3rd::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 191 · function

```
result_type boost::binder3rd::operator () (T0 const & arg0,T1 const & arg1) const
```

AST · строки 191–194

```
193 Возвращает FunT::operator()(arg0, arg1, m_arg)
```

<a id="sym-1685166"></a>

## boost::binder3rd::binder3rd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 206 · function

```
boost::binder3rd::binder3rd(FunT & fun,typename aux::make_arg_type<ThirdArgT>::type arg)
```

AST · строки 206–206

```
206 Инициализирует — : m_fun(fun), m_arg(arg)
206 Пустое тело функции.
```

<a id="sym-1685167"></a>

## boost::binder3rd::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 209 · function

```
result_type boost::binder3rd::operator () (T0 const & arg0,T1 const & arg1) const
```

Возвращает результат m_fun с аргументами arg0, arg1, m_arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает m_fun(arg0, arg1, m_arg)
```

<a id="sym-1685168"></a>

## boost::bind3rd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 220 · function

```
BOOST_FORCEINLINE binder3rd<FunT,ThirdArgT> boost::bind3rd(FunT fun,ThirdArgT const & arg)
```

AST · строки 220–223

```
222 Возвращает binder3rd< FunT, ThirdArgT >(fun, arg)
```

<a id="sym-1685169"></a>

## boost::bind3rd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind.hpp, строка 226 · function

```
BOOST_FORCEINLINE binder3rd<FunT,ThirdArgT> boost::bind3rd(FunT fun,ThirdArgT & arg)
```

AST · строки 226–229

```
228 Возвращает binder3rd< FunT, ThirdArgT >(fun, arg)
```

<a id="sym-1685170"></a>

## boost::assign_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind_assign.hpp, строка 37 · function

```
void boost::assign_fun::operator () (LeftT & assignee,RightT const & val) const
```

Выполняет присваивание assignee из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в assignee значение val
```

<a id="sym-1685171"></a>

## boost::bind_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind_assign.hpp, строка 44 · function

```
BOOST_FORCEINLINE binder1st<assign_fun,AssigneeT &> boost::bind_assign(AssigneeT & assignee)
```

AST · строки 44–47

```
46 Возвращает binder1st< assign_fun, AssigneeT& >(assign_fun(), assignee)
```

<a id="sym-1685172"></a>

## boost::output_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind_output.hpp, строка 37 · function

```
void boost::output_fun::operator () (StreamT & strm,T const & val) const
```

AST · строки 37–40

```
39 Операция — strm << val
```

<a id="sym-1685173"></a>

## boost::bind_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind_output.hpp, строка 44 · function

```
BOOST_FORCEINLINE binder1st<output_fun,StreamT &> boost::bind_output(StreamT & strm)
```

AST · строки 44–47

```
46 Возвращает binder1st< output_fun, StreamT& >(output_fun(), strm)
```

<a id="sym-1685174"></a>

## boost::to_log_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind_to_log.hpp, строка 39 · function

```
void boost::to_log_fun::operator () (StreamT & strm,T const & val) const
```

AST · строки 39–42

```
41 Операция — strm << boost::log::to_log< TagT >(val)
```

<a id="sym-1685175"></a>

## boost::to_log_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind_to_log.hpp, строка 52 · function

```
void boost::to_log_fun::operator () (StreamT & strm,T const & val) const
```

AST · строки 52–55

```
54 Операция — strm << boost::log::to_log(val)
```

<a id="sym-1685176"></a>

## boost::bind_to_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind_to_log.hpp, строка 59 · function

```
BOOST_FORCEINLINE binder1st<to_log_fun<>,StreamT &> boost::bind_to_log(StreamT & strm)
```

AST · строки 59–62

```
61 Возвращает binder1st< to_log_fun< >, StreamT& >(to_log_fun< >(), strm)
```

<a id="sym-1685177"></a>

## boost::bind_to_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/bind_to_log.hpp, строка 65 · function

```
BOOST_FORCEINLINE binder1st<to_log_fun<TagT>,StreamT &> boost::bind_to_log(StreamT & strm)
```

AST · строки 65–68

```
67 Возвращает binder1st< to_log_fun< TagT >, StreamT& >(to_log_fun< TagT >(), strm)
```

<a id="sym-1685178"></a>

## boost::contains_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/contains.hpp, строка 35 · function

```
bool boost::contains_fun::operator () (T const & left,U const & right) const
```

AST · строки 35–60

```
37 Операция — typedef typename T::const_iterator left_iterator;
38 Операция — typedef typename U::const_iterator right_iterator;
40 Объявляет — typename U::size_type const right_size = right.size();
41 Если (left.size() >= right_size)
43   Объявляет — const left_iterator search_end = left.end() - right_size + 1;
44   Объявляет — const right_iterator right_end = right.end();
45   Цикл — for (left_iterator it = left.begin(); it != search_end; ++it)
47     Объявляет — left_iterator left_it = it;
48     Объявляет — right_iterator right_it = right.begin();
49     Цикл — for (; right_it != right_end; ++left_it, ++right_it)
51       Если (*left_it != *right_it)
52         Выходит из ближайшего цикла или switch — break;
54     Если (right_it == right_end)
55       Возвращает true
59 Возвращает false
```

<a id="sym-1685179"></a>

## boost::ends_with_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/ends_with.hpp, строка 35 · function

```
bool boost::ends_with_fun::operator () (T const & left,U const & right) const
```

AST · строки 35–48

```
37 Операция — typedef typename T::const_reverse_iterator left_iterator;
38 Операция — typedef typename U::const_reverse_iterator right_iterator;
40 Объявляет — left_iterator left_it = left.rbegin(), left_end = left.rend();
41 Объявляет — right_iterator right_it = right.rbegin(), right_end = right.rend();
42 Цикл — for (; left_it != left_end && right_it != right_end; ++left_it, ++right_it)
44   Если (*left_it != *right_it)
45     Выходит из ближайшего цикла или switch — break;
47 Возвращает right_it == right_end
```

<a id="sym-1685180"></a>

## boost::function_reference_wrapper::function_reference_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/fun_ref.hpp, строка 36 · function

```
boost::function_reference_wrapper::function_reference_wrapper(FunT & fun)
```

AST · строки 36–36

```
36 Инициализирует — : m_Fun(fun)
36 Пустое тело функции.
```

<a id="sym-1685181"></a>

## boost::function_reference_wrapper::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/fun_ref.hpp, строка 38 · function

```
result_type boost::function_reference_wrapper::operator () () const
```

Возвращает результат m_Fun без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает m_Fun()
```

<a id="sym-1685182"></a>

## boost::function_reference_wrapper::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/fun_ref.hpp, строка 45 · function

```
result_type boost::function_reference_wrapper::operator () (ArgsT const &...args) const
```

Возвращает результат m_Fun с аргументами args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает m_Fun(args...)
```

<a id="sym-1685183"></a>

## boost::function_reference_wrapper::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/fun_ref.hpp, строка 51 · function

```
result_type boost::function_reference_wrapper::operator () (T const & arg) const
```

Возвращает результат m_Fun с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает m_Fun(arg)
```

<a id="sym-1685184"></a>

## boost::function_reference_wrapper::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/fun_ref.hpp, строка 57 · function

```
result_type boost::function_reference_wrapper::operator () (T1 const & arg1,T2 const & arg2) const
```

Возвращает результат m_Fun с аргументами arg1, arg2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает m_Fun(arg1, arg2)
```

<a id="sym-1685185"></a>

## boost::fun_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/fun_ref.hpp, строка 68 · function

```
BOOST_FORCEINLINE function_reference_wrapper<FunT> boost::fun_ref(FunT & fun)
```

AST · строки 68–71

```
70 Возвращает function_reference_wrapper< FunT >(fun)
```

<a id="sym-1685186"></a>

## boost::in_range_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/in_range.hpp, строка 39 · function

```
bool boost::in_range_fun::operator () (T const & value,std::pair<U,U> const & rng) const
```

AST · строки 39–42

```
41 Возвращает op(value, rng, integral_constant< bool, is_integral< T >::value && is_integral< U >::value >())
```

<a id="sym-1685187"></a>

## boost::in_range_fun::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/in_range.hpp, строка 46 · function

```
bool boost::in_range_fun::op(T const & value,std::pair<U,U> const & rng,false_type)
```

AST · строки 46–49

```
48 Возвращает (value >= rng.first && value < rng.second)
```

<a id="sym-1685188"></a>

## boost::in_range_fun::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/in_range.hpp, строка 51 · function

```
bool boost::in_range_fun::op(T const & value,std::pair<U,U> const & rng,true_type)
```

AST · строки 51–56

```
53 Операция — typedef typename aux::make_common_integral_type< T, U >::type common_integral_type;
54 Возвращает (static_cast< common_integral_type >(value) >= static_cast< common_integral_type >(rng.first)) && (static_cast< common_integral_type >(value) < static_cast< common_integral_type >(rng.second))
```

<a id="sym-1685189"></a>

## boost::equal_to::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 74 · function

```
bool boost::equal_to::operator () (T const & left,U const & right) const
```

AST · строки 74–77

```
76 Возвращает op(left, right, integral_constant< bool, is_integral< T >::value && is_integral< U >::value >())
```

<a id="sym-1685190"></a>

## boost::equal_to::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 81 · function

```
bool boost::equal_to::op(T const & left,U const & right,false_type)
```

AST · строки 81–84

```
83 Возвращает (left == right)
```

<a id="sym-1685191"></a>

## boost::equal_to::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 86 · function

```
bool boost::equal_to::op(T const & left,U const & right,true_type)
```

AST · строки 86–90

```
88 Операция — typedef typename aux::make_common_integral_type< T, U >::type common_integral_type;
89 Возвращает static_cast< common_integral_type >(left) == static_cast< common_integral_type >(right)
```

<a id="sym-1685192"></a>

## boost::not_equal_to::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 99 · function

```
bool boost::not_equal_to::operator () (T const & left,U const & right) const
```

AST · строки 99–102

```
101 Возвращает op(left, right, integral_constant< bool, is_integral< T >::value && is_integral< U >::value >())
```

<a id="sym-1685193"></a>

## boost::not_equal_to::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 106 · function

```
bool boost::not_equal_to::op(T const & left,U const & right,false_type)
```

AST · строки 106–109

```
108 Возвращает (left != right)
```

<a id="sym-1685194"></a>

## boost::not_equal_to::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 111 · function

```
bool boost::not_equal_to::op(T const & left,U const & right,true_type)
```

AST · строки 111–115

```
113 Операция — typedef typename aux::make_common_integral_type< T, U >::type common_integral_type;
114 Возвращает static_cast< common_integral_type >(left) != static_cast< common_integral_type >(right)
```

<a id="sym-1685195"></a>

## boost::less::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 124 · function

```
bool boost::less::operator () (T const & left,U const & right) const
```

AST · строки 124–127

```
126 Возвращает op(left, right, integral_constant< bool, is_integral< T >::value && is_integral< U >::value >())
```

<a id="sym-1685196"></a>

## boost::less::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 131 · function

```
bool boost::less::op(T const & left,U const & right,false_type)
```

AST · строки 131–134

```
133 Возвращает (left < right)
```

<a id="sym-1685197"></a>

## boost::less::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 136 · function

```
bool boost::less::op(T const & left,U const & right,true_type)
```

AST · строки 136–140

```
138 Операция — typedef typename aux::make_common_integral_type< T, U >::type common_integral_type;
139 Возвращает static_cast< common_integral_type >(left) < static_cast< common_integral_type >(right)
```

<a id="sym-1685198"></a>

## boost::greater::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 149 · function

```
bool boost::greater::operator () (T const & left,U const & right) const
```

AST · строки 149–152

```
151 Возвращает op(left, right, integral_constant< bool, is_integral< T >::value && is_integral< U >::value >())
```

<a id="sym-1685199"></a>

## boost::greater::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 156 · function

```
bool boost::greater::op(T const & left,U const & right,false_type)
```

AST · строки 156–159

```
158 Возвращает (left > right)
```

<a id="sym-1685200"></a>

## boost::greater::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 161 · function

```
bool boost::greater::op(T const & left,U const & right,true_type)
```

AST · строки 161–165

```
163 Операция — typedef typename aux::make_common_integral_type< T, U >::type common_integral_type;
164 Возвращает static_cast< common_integral_type >(left) > static_cast< common_integral_type >(right)
```

<a id="sym-1685201"></a>

## boost::less_equal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 174 · function

```
bool boost::less_equal::operator () (T const & left,U const & right) const
```

AST · строки 174–177

```
176 Возвращает op(left, right, integral_constant< bool, is_integral< T >::value && is_integral< U >::value >())
```

<a id="sym-1685202"></a>

## boost::less_equal::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 181 · function

```
bool boost::less_equal::op(T const & left,U const & right,false_type)
```

AST · строки 181–184

```
183 Возвращает (left <= right)
```

<a id="sym-1685203"></a>

## boost::less_equal::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 186 · function

```
bool boost::less_equal::op(T const & left,U const & right,true_type)
```

AST · строки 186–190

```
188 Операция — typedef typename aux::make_common_integral_type< T, U >::type common_integral_type;
189 Возвращает static_cast< common_integral_type >(left) <= static_cast< common_integral_type >(right)
```

<a id="sym-1685204"></a>

## boost::greater_equal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 199 · function

```
bool boost::greater_equal::operator () (T const & left,U const & right) const
```

AST · строки 199–202

```
201 Возвращает op(left, right, integral_constant< bool, is_integral< T >::value && is_integral< U >::value >())
```

<a id="sym-1685205"></a>

## boost::greater_equal::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 206 · function

```
bool boost::greater_equal::op(T const & left,U const & right,false_type)
```

AST · строки 206–209

```
208 Возвращает (left >= right)
```

<a id="sym-1685206"></a>

## boost::greater_equal::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/logical.hpp, строка 211 · function

```
bool boost::greater_equal::op(T const & left,U const & right,true_type)
```

AST · строки 211–215

```
213 Операция — typedef typename aux::make_common_integral_type< T, U >::type common_integral_type;
214 Возвращает static_cast< common_integral_type >(left) >= static_cast< common_integral_type >(right)
```

<a id="sym-1685207"></a>

## boost::matches_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/matches.hpp, строка 47 · function

```
bool boost::matches_fun::operator () (StringT const & str,ExpressionT const & expr) const
```

AST · строки 47–51

```
49 Операция — typedef aux::match_traits< ExpressionT > impl;
50 Возвращает impl::matches(str, expr)
```

<a id="sym-1685208"></a>

## boost::matches_fun::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/matches.hpp, строка 53 · function

```
bool boost::matches_fun::operator () (StringT const & str,ExpressionT const & expr,ArgT const & arg) const
```

AST · строки 53–57

```
55 Операция — typedef aux::match_traits< ExpressionT > impl;
56 Возвращает impl::matches(str, expr, arg)
```

<a id="sym-1685209"></a>

## boost::nop::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/nop.hpp, строка 34 · function

```
void boost::nop::operator () () const
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1685210"></a>

## boost::nop::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/nop.hpp, строка 38 · function

```
void boost::nop::operator () (ArgsT const &...) const
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1685211"></a>

## boost::nop::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/nop.hpp, строка 41 · function

```
void boost::nop::operator () (T const &) const
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1685212"></a>

## boost::nop::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/nop.hpp, строка 43 · function

```
void boost::nop::operator () (T1 const &,T2 const &) const
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1685213"></a>

## boost::nop::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/nop.hpp, строка 45 · function

```
void boost::nop::operator () (T1 const &,T2 const &,T3 const &) const
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1685214"></a>

## boost::save_result_wrapper::save_result_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/save_result.hpp, строка 35 · function

```
boost::save_result_wrapper::save_result_wrapper(FunT fun,AssigneeT & assignee)
```

AST · строки 35–35

```
35 Инициализирует — : m_fun(fun), m_assignee(assignee)
35 Пустое тело функции.
```

<a id="sym-1685215"></a>

## boost::save_result_wrapper::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/save_result.hpp, строка 38 · function

```
result_type boost::save_result_wrapper::operator () (ArgT const & arg) const
```

AST · строки 38–41

```
40 Записывает в m_assignee значение m_fun(arg)
```

<a id="sym-1685216"></a>

## boost::save_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/functional/save_result.hpp, строка 49 · function

```
BOOST_FORCEINLINE save_result_wrapper<FunT,AssigneeT> boost::save_result(FunT const & fun,AssigneeT & assignee)
```

AST · строки 49–52

```
51 Возвращает save_result_wrapper< FunT, AssigneeT >(fun, assignee)
```

<a id="sym-1685217"></a>

## boost::ipc::object_name::object_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 97 · function

```
boost::ipc::object_name::object_name()
```

Границы Ctags · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-1685218"></a>

## boost::ipc::object_name::object_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 104 · function

```
boost::ipc::object_name::object_name(BOOST_RV_REF (object_name)that)
```

Передаёт управление m_name.swap с аргументами that.m_name. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 104–107

```
106 Вызывает m_name.swap(that.m_name)
```

<a id="sym-1685219"></a>

## boost::ipc::object_name::object_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 112 · function

```
boost::ipc::object_name::object_name(object_name const & that)
```

AST · строки 112–114

```
112 Инициализирует — : m_name(that.m_name)
113 Пустое тело функции.
```

<a id="sym-1685220"></a>

## boost::ipc::object_name::from_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 121 · function

```
object_name boost::ipc::object_name::from_native(const char * str)
```

AST · строки 121–126

```
123 Объявляет — object_name name;
124 Записывает в name.m_name значение str
125 Возвращает name
```

<a id="sym-1685221"></a>

## boost::ipc::object_name::from_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 133 · function

```
object_name boost::ipc::object_name::from_native(std::string const & str)
```

AST · строки 133–138

```
135 Объявляет — object_name name;
136 Записывает в name.m_name значение str
137 Возвращает name
```

<a id="sym-1685222"></a>

## boost::ipc::object_name::object_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 145 · prototype

```
BOOST_LOG_API boost::ipc::object_name::object_name(scope ns,const char * str)
```

Комментарий исходника

```
!
Constructor from the object name
\param ns The scope of the object name
\param str The object name, must not be NULL.
```

<a id="sym-1685223"></a>

## boost::ipc::object_name::object_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 152 · prototype

```
BOOST_LOG_API boost::ipc::object_name::object_name(scope ns,std::string const & str)
```

Комментарий исходника

```
!
Constructor from the object name
\param ns The scope of the object name
\param str The object name
```

<a id="sym-1685224"></a>

## boost::ipc::object_name::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 157 · function

```
object_name & boost::ipc::object_name::operator =(BOOST_RV_REF (object_name)that)
```

Границы Ctags · строки 157–162

```
159 Вызывает m_name.clear()
160 Вызывает m_name.swap(that.m_name)
161 Возвращает *this
```

<a id="sym-1685225"></a>

## boost::ipc::object_name::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 167 · function

```
object_name & boost::ipc::object_name::operator =(BOOST_COPY_ASSIGN_REF (object_name)that)
```

Границы Ctags · строки 167–171

```
169 Записывает в m_name значение that.m_name
170 Возвращает *this
```

<a id="sym-1685226"></a>

## boost::ipc::object_name::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 176 · function

```
bool boost::ipc::object_name::empty() const
```

Возвращает результат m_name.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–176

```
176 Возвращает m_name.empty()
```

<a id="sym-1685227"></a>

## boost::ipc::object_name::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 181 · function

```
std::size_t boost::ipc::object_name::size() const
```

Возвращает результат m_name.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181–181

```
181 Возвращает m_name.size()
```

<a id="sym-1685228"></a>

## boost::ipc::object_name::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 186 · function

```
const char * boost::ipc::object_name::c_str() const
```

Возвращает результат m_name.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–186

```
186 Возвращает m_name.c_str()
```

<a id="sym-1685229"></a>

## boost::ipc::object_name::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 191 · function

```
void boost::ipc::object_name::swap(object_name & that)
```

Передаёт управление m_name.swap с аргументами that.m_name. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает m_name.swap(that.m_name)
```

<a id="sym-1685230"></a>

## boost::ipc::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 196 · function

```
void boost::ipc::swap(object_name & left,object_name & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 196–199

```
198 Вызывает left.swap(right)
```

<a id="sym-1685231"></a>

## boost::ipc::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 204 · function

```
std::string boost::ipc::to_string(object_name const & name)
```

Границы Ctags · строки 204–207

```
206 Возвращает name.m_name
```

<a id="sym-1685232"></a>

## boost::ipc::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 212 · function

```
bool boost::ipc::operator ==(object_name const & left,object_name const & right)
```

Результат определяет оператор == для левого операнда left.m_name и правого операнда right.m_name.

Границы Ctags · строки 212–215

```
214 Возвращает left.m_name == right.m_name
```

<a id="sym-1685233"></a>

## boost::ipc::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 219 · function

```
bool boost::ipc::operator !=(object_name const & left,object_name const & right)
```

Результат определяет оператор != для левого операнда left.m_name и правого операнда right.m_name.

Границы Ctags · строки 219–222

```
221 Возвращает left.m_name != right.m_name
```

<a id="sym-1685234"></a>

## boost::ipc::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 226 · function

```
bool boost::ipc::operator <(object_name const & left,object_name const & right)
```

Результат определяет оператор < для левого операнда left.m_name и правого операнда right.m_name.

Границы Ctags · строки 226–229

```
228 Возвращает left.m_name < right.m_name
```

<a id="sym-1685235"></a>

## boost::ipc::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 233 · function

```
bool boost::ipc::operator >(object_name const & left,object_name const & right)
```

Результат определяет оператор > для левого операнда left.m_name и правого операнда right.m_name.

Границы Ctags · строки 233–236

```
235 Возвращает left.m_name > right.m_name
```

<a id="sym-1685236"></a>

## boost::ipc::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 240 · function

```
bool boost::ipc::operator <=(object_name const & left,object_name const & right)
```

Результат определяет оператор <= для левого операнда left.m_name и правого операнда right.m_name.

Границы Ctags · строки 240–243

```
242 Возвращает left.m_name <= right.m_name
```

<a id="sym-1685237"></a>

## boost::ipc::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 247 · function

```
bool boost::ipc::operator >=(object_name const & left,object_name const & right)
```

Результат определяет оператор >= для левого операнда left.m_name и правого операнда right.m_name.

Границы Ctags · строки 247–250

```
249 Возвращает left.m_name >= right.m_name
```

<a id="sym-1685238"></a>

## boost::ipc::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/object_name.hpp, строка 256 · function

```
std::basic_ostream<CharT,TraitsT> & boost::ipc::operator <<(std::basic_ostream<CharT,TraitsT> & strm,object_name const & name)
```

AST · строки 256–260

```
258 Операция — strm << name.c_str()
259 Возвращает strm
```

<a id="sym-1685239"></a>

## boost::ipc::reliable_message_queue::reliable_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 149 · function

```
BOOST_CONSTEXPR boost::ipc::reliable_message_queue::reliable_message_queue()
```

Границы Ctags · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-1685240"></a>

## boost::ipc::reliable_message_queue::reliable_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 166 · function

```
boost::ipc::reliable_message_queue::reliable_message_queue(open_mode::create_only_tag,object_name const & name,uint32_t capacity,size_type block_size,overflow_policy oflow_policy=block_on_overflow,permissions const & perms=permissions ())
```

AST · строки 166–178

```
174 Инициализирует — : m_impl(NULL)
177 Вызывает this->create(name, capacity, block_size, oflow_policy, perms)
```

<a id="sym-1685241"></a>

## boost::ipc::reliable_message_queue::reliable_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 195 · function

```
boost::ipc::reliable_message_queue::reliable_message_queue(open_mode::open_or_create_tag,object_name const & name,uint32_t capacity,size_type block_size,overflow_policy oflow_policy=block_on_overflow,permissions const & perms=permissions ())
```

AST · строки 195–207

```
203 Инициализирует — : m_impl(NULL)
206 Вызывает this->open_or_create(name, capacity, block_size, oflow_policy, perms)
```

<a id="sym-1685242"></a>

## boost::ipc::reliable_message_queue::reliable_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 222 · function

```
boost::ipc::reliable_message_queue::reliable_message_queue(open_mode::open_only_tag,object_name const & name,overflow_policy oflow_policy=block_on_overflow,permissions const & perms=permissions ())
```

AST · строки 222–232

```
228 Инициализирует — : m_impl(NULL)
231 Вызывает this->open(name, oflow_policy, perms)
```

<a id="sym-1685243"></a>

## boost::ipc::reliable_message_queue::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 252 · function

```
boost::ipc::reliable_message_queue::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL(reliable_message_queue,construct)
```

Передаёт управление this->close без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 252–264

```
263 Вызывает this->close()
```

<a id="sym-1685244"></a>

## boost::ipc::reliable_message_queue::reliable_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 273 · function

```
boost::ipc::reliable_message_queue::reliable_message_queue(BOOST_RV_REF (reliable_message_queue)that)
```

Выполняет присваивание that.m_impl из NULL. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 273–277

```
276 Записывает в that.m_impl значение NULL
```

<a id="sym-1685245"></a>

## boost::ipc::reliable_message_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 289 · function

```
reliable_message_queue & boost::ipc::reliable_message_queue::operator =(BOOST_RV_REF (reliable_message_queue)that)
```

Границы Ctags · строки 289–294

```
291 Объявляет — reliable_message_queue other(static_cast< BOOST_RV_REF(reliable_message_queue) >(that));
292 Вызывает this->swap(other)
293 Возвращает *this
```

<a id="sym-1685246"></a>

## boost::ipc::reliable_message_queue::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 301 · function

```
void boost::ipc::reliable_message_queue::swap(reliable_message_queue & that)
```

AST · строки 301–306

```
303 Объявляет — implementation* p = m_impl;
304 Записывает в m_impl значение that.m_impl
305 Записывает в that.m_impl значение p
```

<a id="sym-1685247"></a>

## boost::ipc::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 309 · function

```
void boost::ipc::swap(reliable_message_queue & a,reliable_message_queue & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 309–312

```
311 Вызывает a.swap(b)
```

<a id="sym-1685248"></a>

## boost::ipc::reliable_message_queue::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 327 · prototype

```
BOOST_LOG_API void boost::ipc::reliable_message_queue::create(object_name const & name,uint32_t capacity,size_type block_size,overflow_policy oflow_policy=block_on_overflow,permissions const & perms=permissions ())
```

Комментарий исходника

```
!
The method creates the message queue to be associated with the object. After the call,
the object will be in running state if a message queue is successfully created.

\pre <tt>is_open() == false</tt>
\post <tt>is_open() == true</tt>

\param name Name of the message queue to be associated with.
\param capacity Maximum number of allocation blocks the queue can hold.
\param block_size Size in bytes of allocation block. Must be a power of 2.
\param oflow_policy Queue behavior policy in case of overflow.
\param perms Access permissions for the associated message queue.
```

<a id="sym-1685249"></a>

## boost::ipc::reliable_message_queue::open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 352 · prototype

```
BOOST_LOG_API void boost::ipc::reliable_message_queue::open_or_create(object_name const & name,uint32_t capacity,size_type block_size,overflow_policy oflow_policy=block_on_overflow,permissions const & perms=permissions ())
```

Комментарий исходника

```
!
The method creates or opens the message queue to be associated with the object.
After the call, the object will be in running state if a message queue is successfully
created or opened. If the message queue that is identified by the name already exists then
the other queue parameters are ignored. The actual queue parameters can be obtained
with accessors from this object after this method returns.

\pre <tt>is_open() == false</tt>
\post <tt>is_open() == true</tt>

\param name Name of the message queue to be associated with.
\param capacity Maximum number of allocation blocks the queue can hold.
\param block_size Size in bytes of allocation block. Must be a power of 2.
\param oflow_policy Queue behavior policy in case of overflow.
\param perms Access permissions for the associated message queue.
```

<a id="sym-1685250"></a>

## boost::ipc::reliable_message_queue::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 375 · prototype

```
BOOST_LOG_API void boost::ipc::reliable_message_queue::open(object_name const & name,overflow_policy oflow_policy=block_on_overflow,permissions const & perms=permissions ())
```

Комментарий исходника

```
!
The method opens the existing message queue to be associated with the object.
After the call, the object will be in running state if a message queue is successfully
opened.

\pre <tt>is_open() == false</tt>
\post <tt>is_open() == true</tt>

\param name Name of the message queue to be associated with.
\param oflow_policy Queue behavior policy in case of overflow.
\param perms Access permissions for the associated message queue. The permissions will only be used
             if the queue implementation has to create system objects while operating.
             This parameter is currently not used on POSIX systems.
```

<a id="sym-1685251"></a>

## boost::ipc::reliable_message_queue::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 387 · function

```
bool boost::ipc::reliable_message_queue::is_open() const
```

Результат определяет оператор != для левого операнда m_impl и правого операнда NULL.

AST · строки 387–390

```
389 Возвращает m_impl != NULL
```

<a id="sym-1685252"></a>

## boost::ipc::reliable_message_queue::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 398 · prototype

```
BOOST_LOG_API void boost::ipc::reliable_message_queue::clear()
```

Комментарий исходника

```
!
This method empties the associated message queue. Concurrent calls to this method, <tt>send()</tt>,
<tt>try_send()</tt>, <tt>receive()</tt>, <tt>try_receive()</tt>, and <tt>stop_local()</tt> are allowed.

\pre <tt>is_open() == true</tt>
```

<a id="sym-1685253"></a>

## boost::ipc::reliable_message_queue::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 407 · prototype

```
BOOST_LOG_API object_name const & boost::ipc::reliable_message_queue::name() const
```

Комментарий исходника

```
!
The method returns the name of the associated message queue.

\pre <tt>is_open() == true</tt>

\return Name of the associated message queue
```

<a id="sym-1685254"></a>

## boost::ipc::reliable_message_queue::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 419 · prototype

```
BOOST_LOG_API uint32_t boost::ipc::reliable_message_queue::capacity() const
```

Комментарий исходника

```
!
The method returns the maximum number of allocation blocks the associated message queue
can hold. Note that the returned value may be different from the corresponding
value passed to the constructor or <tt>open_or_create()</tt>, for the message queue may
not have been created by this object.

\pre <tt>is_open() == true</tt>

\return Maximum number of allocation blocks the associated message queue can hold.
```

<a id="sym-1685255"></a>

## boost::ipc::reliable_message_queue::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 432 · prototype

```
BOOST_LOG_API size_type boost::ipc::reliable_message_queue::block_size() const
```

Комментарий исходника

```
!
The method returns the allocation block size, in bytes. Each message in the
associated message queue consumes an integer number of allocation blocks.
Note that the returned value may be different from the corresponding value passed
to the constructor or <tt>open_or_create()</tt>, for the message queue may not
have been created by this object.

\pre <tt>is_open() == true</tt>

\return Allocation block size, in bytes.
```

<a id="sym-1685256"></a>

## boost::ipc::reliable_message_queue::stop_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 451 · prototype

```
BOOST_LOG_API void boost::ipc::reliable_message_queue::stop_local()
```

Комментарий исходника

```
!
The method wakes up all threads that are blocked in calls to <tt>send()</tt> or
<tt>receive()</tt>. Those calls would then return <tt>operation_result::aborted</tt>.
Note that, the method does not block until the woken-up threads have actually
returned from <tt>send()</tt> or <tt>receive()</tt>. Other means is needed to ensure
that calls to <tt>send()</tt> or <tt>receive()</tt> have returned, e.g., joining the
threads that might be blocking on the calls.

The method also puts the object in stopped state. When in stopped state, calls to
<tt>send()</tt> or <tt>receive()</tt> will return immediately with return value
<tt>operation_result::aborted</tt> when they would otherwise block in running state.

Concurrent calls to this method, <tt>send()</tt>, <tt>try_send()</tt>, <tt>receive()</tt>,
<tt>try_receive()</tt>, and <tt>clear()</tt> are allowed.

\pre <tt>is_open() == true</tt>
```

<a id="sym-1685257"></a>

## boost::ipc::reliable_message_queue::reset_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 459 · prototype

```
BOOST_LOG_API void boost::ipc::reliable_message_queue::reset_local()
```

Комментарий исходника

```
!
The method puts the object in running state where calls to <tt>send()</tt> or
<tt>receive()</tt> may block. This method is not thread-safe.

\pre <tt>is_open() == true</tt>
```

<a id="sym-1685258"></a>

## boost::ipc::reliable_message_queue::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 473 · function

```
void boost::ipc::reliable_message_queue::close()
```

Границы Ctags · строки 473–477

```
475 Если (is_open())
476   Вызывает do_close()
```

<a id="sym-1685259"></a>

## boost::ipc::reliable_message_queue::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 506 · prototype

```
BOOST_LOG_API operation_result boost::ipc::reliable_message_queue::send(void const * message_data,size_type message_size)
```

Комментарий исходника

```
!
The method sends a message to the associated message queue. When the object is in
running state and the queue has no free space for the message, the method either blocks
or throws an exception, depending on the overflow policy that was specified on the queue
opening/creation. If blocking policy is in effect, the blocking can be interrupted by
calling <tt>stop_local()</tt>, in which case the method returns \c operation_result::aborted.
When the object is already in the stopped state, the method does not block but returns
immediately with return value \c operation_result::aborted.

It is possible to send an empty message by passing \c 0 to the parameter \c message_size.

Concurrent calls to <tt>send()</tt>, <tt>try_send()</tt>, <tt>receive()</tt>, <tt>try_receive()</tt>,
<tt>stop_local()</tt>, and <tt>clear()</tt> are allowed.

\pre <tt>is_open() == true</tt>

\param message_data The message data to send. Ignored when \c message_size is \c 0.
\param message_size Size of the message data in bytes. If the size is larger than
                    the associated message queue capacity, an <tt>std::logic_error</tt> exception is thrown.

\retval operation_result::succeeded if the operation is successful
\retval operation_result::no_space if \c overflow_policy::fail_on_overflow is in effect and the queue is full
\retval operation_result::aborted if the call was interrupted by <tt>stop_local()</tt>

<b>Throws:</b> <tt>std::logic_error</tt> in case if the message size exceeds the queue
               capacity, <tt>system_error</tt> in case if a native OS method fails.
```

<a id="sym-1685260"></a>

## boost::ipc::reliable_message_queue::try_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 530 · prototype

```
BOOST_LOG_API bool boost::ipc::reliable_message_queue::try_send(void const * message_data,size_type message_size)
```

Комментарий исходника

```
!
The method performs an attempt to send a message to the associated message queue.
The method is non-blocking, and always returns immediately.
<tt>boost::system::system_error</tt> is thrown for errors resulting from native
operating system calls. Note that it is possible to send an empty message by passing
\c 0 to the parameter \c message_size. Concurrent calls to <tt>send()</tt>,
<tt>try_send()</tt>, <tt>receive()</tt>, <tt>try_receive()</tt>, <tt>stop_local()</tt>,
and <tt>clear()</tt> are allowed.

\pre <tt>is_open() == true</tt>

\param message_data The message data to send. Ignored when \c message_size is \c 0.
\param message_size Size of the message data in bytes. If the size is larger than the
                    maximum size allowed by the associated message queue, an
                    <tt>std::logic_error</tt> exception is thrown.

\return \c true if the message is successfully sent, and \c false otherwise (e.g.,
        when the queue is full).

<b>Throws:</b> <tt>std::logic_error</tt> in case if the message size exceeds the queue
               capacity, <tt>system_error</tt> in case if a native OS method fails.
```

<a id="sym-1685261"></a>

## boost::ipc::reliable_message_queue::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 551 · function

```
operation_result boost::ipc::reliable_message_queue::receive(void * buffer,size_type buffer_size,size_type & message_size)
```

AST · строки 551–557

```
553 Объявляет — fixed_buffer_state state = { static_cast< uint8_t* >(buffer), buffer_size };
554 Объявляет — operation_result result = do_receive(&reliable_message_queue::fixed_buffer_receive_handler, &state);
555 Записывает в message_size значение buffer_size - state.size
556 Возвращает result
```

<a id="sym-1685262"></a>

## boost::ipc::reliable_message_queue::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 583 · function

```
aux::enable_if_byte<ElementT,operation_result>::type boost::ipc::reliable_message_queue::receive(ElementT (& buffer)[SizeV],size_type & message_size)
```

Возвращает результат receive с аргументами buffer, SizeV, message_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает receive(buffer, SizeV, message_size)
```

<a id="sym-1685263"></a>

## boost::ipc::reliable_message_queue::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 613 · function

```
aux::enable_if_byte<typename ContainerT::value_type,operation_result>::type boost::ipc::reliable_message_queue::receive(ContainerT & container)
```

Возвращает результат do_receive с аргументами &reliable_message_queue::container_receive_handler< ContainerT >, &container. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает do_receive(&reliable_message_queue::container_receive_handler< ContainerT >, &container)
```

<a id="sym-1685264"></a>

## boost::ipc::reliable_message_queue::try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 634 · function

```
bool boost::ipc::reliable_message_queue::try_receive(void * buffer,size_type buffer_size,size_type & message_size)
```

AST · строки 634–640

```
636 Объявляет — fixed_buffer_state state = { static_cast< uint8_t* >(buffer), buffer_size };
637 Объявляет — bool result = do_try_receive(&reliable_message_queue::fixed_buffer_receive_handler, &state);
638 Записывает в message_size значение buffer_size - state.size
639 Возвращает result
```

<a id="sym-1685265"></a>

## boost::ipc::reliable_message_queue::try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 663 · function

```
aux::enable_if_byte<ElementT,bool>::type boost::ipc::reliable_message_queue::try_receive(ElementT (& buffer)[SizeV],size_type & message_size)
```

Возвращает результат try_receive с аргументами buffer, SizeV, message_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает try_receive(buffer, SizeV, message_size)
```

<a id="sym-1685266"></a>

## boost::ipc::reliable_message_queue::try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 690 · function

```
aux::enable_if_byte<typename ContainerT::value_type,bool>::type boost::ipc::reliable_message_queue::try_receive(ContainerT & container)
```

Возвращает результат do_try_receive с аргументами &reliable_message_queue::container_receive_handler< ContainerT >, &container. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает do_try_receive(&reliable_message_queue::container_receive_handler< ContainerT >, &container)
```

<a id="sym-1685267"></a>

## boost::ipc::reliable_message_queue::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 714 · prototype

```
BOOST_LOG_API void boost::ipc::reliable_message_queue::remove(object_name const & name)
```

Комментарий исходника

```
!
The method frees system-wide resources, associated with the interprocess queue with the supplied name.
The queue referred to by the specified name must not be opened in any process at the point of this call.
After this call succeeds a new queue with the specified name can be created.

This call can be useful to recover from an earlier process misbehavior (e.g. a crash without properly
closing the message queue). In this case resources allocated for the interprocess queue may remain
allocated after the last process closed the queue, which in turn may prevent creating a new queue with
the same name. By calling this method before creating a queue the application can attempt to ensure
it starts with a clean slate.

On some platforms resources associated with the queue are automatically reclaimed by the operating system
when the last process using those resources terminates (even if it terminates abnormally). On these
platforms this call may be a no-op. However, portable code should still call this method at appropriate
places to ensure compatibility with other platforms and future library versions, which may change implementation
of the queue.

\param name Name of the message queue to be removed.
```

<a id="sym-1685268"></a>

## boost::ipc::reliable_message_queue::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 720 · function

```
void boost::ipc::reliable_message_queue::construct(ArgsT const & args)
```

AST · строки 720–724

```
722 Записывает в m_impl значение NULL
723 Вызывает construct_dispatch(args[keywords::open_mode], args)
```

<a id="sym-1685269"></a>

## boost::ipc::reliable_message_queue::construct_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 728 · function

```
void boost::ipc::reliable_message_queue::construct_dispatch(open_mode::create_only_tag,ArgsT const & args)
```

AST · строки 728–731

```
730 Вызывает this->create(args[keywords::name], args[keywords::capacity], args[keywords::block_size], args[keywords::overflow_policy | block_on_overflow], args[keywords::permissions | permissions()])
```

<a id="sym-1685270"></a>

## boost::ipc::reliable_message_queue::construct_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 735 · function

```
void boost::ipc::reliable_message_queue::construct_dispatch(open_mode::open_or_create_tag,ArgsT const & args)
```

AST · строки 735–738

```
737 Вызывает this->open_or_create(args[keywords::name], args[keywords::capacity], args[keywords::block_size], args[keywords::overflow_policy | block_on_overflow], args[keywords::permissions | permissions()])
```

<a id="sym-1685271"></a>

## boost::ipc::reliable_message_queue::construct_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 742 · function

```
void boost::ipc::reliable_message_queue::construct_dispatch(open_mode::open_only_tag,ArgsT const & args)
```

AST · строки 742–745

```
744 Вызывает this->open(args[keywords::name], args[keywords::overflow_policy | block_on_overflow], args[keywords::permissions | permissions()])
```

<a id="sym-1685272"></a>

## boost::ipc::reliable_message_queue::do_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 748 · prototype

```
BOOST_LOG_API void boost::ipc::reliable_message_queue::do_close()
```

Комментарий исходника

```
! Closes the message queue, if it's open
```

<a id="sym-1685273"></a>

## boost::ipc::reliable_message_queue::do_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 751 · prototype

```
BOOST_LOG_API operation_result boost::ipc::reliable_message_queue::do_receive(receive_handler handler,void * state)
```

Комментарий исходника

```
! Receives the message from the queue and calls the handler to place the data in the user's storage
```

<a id="sym-1685274"></a>

## boost::ipc::reliable_message_queue::do_try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 753 · prototype

```
BOOST_LOG_API bool boost::ipc::reliable_message_queue::do_try_receive(receive_handler handler,void * state)
```

Комментарий исходника

```
! Attempts to receives the message from the queue and calls the handler to place the data in the user's storage
```

<a id="sym-1685275"></a>

## boost::ipc::reliable_message_queue::fixed_buffer_receive_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 756 · prototype

```
BOOST_LOG_API void boost::ipc::reliable_message_queue::fixed_buffer_receive_handler(void * state,const void * data,size_type size)
```

Комментарий исходника

```
! Fixed buffer receive handler
```

<a id="sym-1685276"></a>

## boost::ipc::reliable_message_queue::container_receive_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/ipc/reliable_message_queue.hpp, строка 759 · function

```
void boost::ipc::reliable_message_queue::container_receive_handler(void * state,const void * data,size_type size)
```

AST · строки 759–768

```
761 Объявляет — ContainerT* const container = static_cast< ContainerT* >(state);
762 Вызывает container->insert ( container->end(), static_cast< typename ContainerT::value_type const* >(data), static_cast< typename ContainerT::value_type const* >(data) + size )
```

<a id="sym-1685277"></a>

## boost::add_value_manip::add_value_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 84 · function

```
boost::add_value_manip::add_value_manip(attribute_name const & name,reference_type value)
```

AST · строки 84–86

```
84 Инициализирует — : m_value(static_cast< lvalue_reference_type >(value)), m_name(name)
85 Пустое тело функции.
```

<a id="sym-1685278"></a>

## boost::add_value_manip::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 89 · function

```
attribute_name boost::add_value_manip::get_name() const
```

AST · строки 89–89

```
89 Возвращает m_name
```

<a id="sym-1685279"></a>

## boost::add_value_manip::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 91 · function

```
get_value_result_type boost::add_value_manip::get_value() const
```

AST · строки 91–91

```
91 Возвращает static_cast< get_value_result_type >(m_value)
```

<a id="sym-1685280"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 96 · function

```
basic_record_ostream<CharT> & boost::operator <<(basic_record_ostream<CharT> & strm,add_value_manip<RefT> const & manip)
```

Границы Ctags · строки 96–102

```
98 Операция — typedef typename aux::make_embedded_string_type< typename add_value_manip< RefT >::value_type >::type value_type;
99 Объявляет — attribute_value value(new attributes::attribute_value_impl< value_type >(manip.get_value()));
100 Вызывает strm.get_record().attribute_values().insert(manip.get_name(), value)
101 Возвращает strm
```

<a id="sym-1685281"></a>

## boost::add_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 108 · function

```
add_value_manip<T &&> boost::add_value(attribute_name const & name,T && value)
```

AST · строки 108–111

```
110 Возвращает add_value_manip< T&& >(name, static_cast< T&& >(value))
```

<a id="sym-1685282"></a>

## boost::add_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 116 · function

```
add_value_manip<typename DescriptorT::value_type &&> boost::add_value(expressions::attribute_keyword<DescriptorT,ActorT> const &,typename DescriptorT::value_type && value)
```

AST · строки 116–120

```
118 Операция — typedef typename DescriptorT::value_type value_type;
119 Возвращает add_value_manip< value_type&& >(DescriptorT::get_name(), static_cast< value_type&& >(value))
```

<a id="sym-1685283"></a>

## boost::add_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 125 · function

```
add_value_manip<typename DescriptorT::value_type &> boost::add_value(expressions::attribute_keyword<DescriptorT,ActorT> const &,typename DescriptorT::value_type & value)
```

AST · строки 125–128

```
127 Возвращает add_value_manip< typename DescriptorT::value_type& >(DescriptorT::get_name(), value)
```

<a id="sym-1685284"></a>

## boost::add_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 133 · function

```
add_value_manip<typename DescriptorT::value_type const &> boost::add_value(expressions::attribute_keyword<DescriptorT,ActorT> const &,typename DescriptorT::value_type const & value)
```

AST · строки 133–136

```
135 Возвращает add_value_manip< typename DescriptorT::value_type const& >(DescriptorT::get_name(), value)
```

<a id="sym-1685285"></a>

## boost::add_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 141 · function

```
add_value_manip<T const &> boost::add_value(attribute_name const & name,T const & value)
```

AST · строки 141–144

```
143 Возвращает add_value_manip< T const& >(name, value)
```

<a id="sym-1685286"></a>

## boost::add_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/add_value.hpp, строка 148 · function

```
add_value_manip<typename DescriptorT::value_type const &> boost::add_value(expressions::attribute_keyword<DescriptorT,ActorT> const &,typename DescriptorT::value_type const & value)
```

AST · строки 148–151

```
150 Возвращает add_value_manip< typename DescriptorT::value_type const& >(DescriptorT::get_name(), value)
```

<a id="sym-1685287"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/auto_newline.hpp, строка 41 · function

```
basic_formatting_ostream<CharT,TraitsT,AllocatorT> & boost::operator <<(basic_formatting_ostream<CharT,TraitsT,AllocatorT> & strm,auto_newline_manip)
```

Границы Ctags · строки 41–58

```
43 Операция — typedef basic_formatting_ostream< CharT, TraitsT, AllocatorT > stream_type;
44 Операция — typedef typename stream_type::char_type char_type;
45 Операция — typedef typename stream_type::string_type string_type;
46 Если (BOOST_LIKELY(strm.good()))
48   Объявляет — string_type* str = strm.rdbuf()->storage();
49   Если (BOOST_LIKELY(!!str))
51     Вызывает strm.rdbuf()->pubsync()
52     Если (str->empty() || *str->rbegin() != static_cast< char_type >('\n'))
53       Вызывает strm.rdbuf()->push_back(static_cast< char_type >('\n'))
57 Возвращает strm
```

<a id="sym-1685288"></a>

## boost::aux::dump_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 35 · function

```
BOOST_FORCEINLINE void boost::aux::dump_data(const void * data,std::size_t size,std::basic_ostream<char> & strm)
```

AST · строки 35–38

```
37 Вызывает (dump_data_char)(data, size, strm)
```

<a id="sym-1685289"></a>

## boost::aux::dump_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 42 · function

```
BOOST_FORCEINLINE void boost::aux::dump_data(const void * data,std::size_t size,std::basic_ostream<wchar_t> & strm)
```

AST · строки 42–45

```
44 Вызывает (dump_data_wchar)(data, size, strm)
```

<a id="sym-1685290"></a>

## boost::aux::dump_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 50 · function

```
BOOST_FORCEINLINE void boost::aux::dump_data(const void * data,std::size_t size,std::basic_ostream<char16_t> & strm)
```

AST · строки 50–53

```
52 Вызывает (dump_data_char16)(data, size, strm)
```

<a id="sym-1685291"></a>

## boost::aux::dump_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 59 · function

```
BOOST_FORCEINLINE void boost::aux::dump_data(const void * data,std::size_t size,std::basic_ostream<char32_t> & strm)
```

AST · строки 59–62

```
61 Вызывает (dump_data_char32)(data, size, strm)
```

<a id="sym-1685292"></a>

## boost::dump_manip::dump_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 120 · function

```
boost::dump_manip::dump_manip(const void * data,std::size_t size)
```

AST · строки 120–120

```
120 Инициализирует — : m_data(data), m_size(size)
120 Пустое тело функции.
```

<a id="sym-1685293"></a>

## boost::dump_manip::dump_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 121 · function

```
boost::dump_manip::dump_manip(dump_manip const & that)
```

AST · строки 121–121

```
121 Инициализирует — : m_data(that.m_data), m_size(that.m_size)
121 Пустое тело функции.
```

<a id="sym-1685294"></a>

## boost::dump_manip::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 123 · function

```
const void * boost::dump_manip::get_data() const
```

AST · строки 123–123

```
123 Возвращает m_data
```

<a id="sym-1685295"></a>

## boost::dump_manip::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 124 · function

```
std::size_t boost::dump_manip::get_size() const
```

AST · строки 124–124

```
124 Возвращает m_size
```

<a id="sym-1685296"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 129 · function

```
std::basic_ostream<CharT,TraitsT> & boost::operator <<(std::basic_ostream<CharT,TraitsT> & strm,dump_manip const & manip)
```

Границы Ctags · строки 129–135

```
131 Если (BOOST_LIKELY(strm.good()))
132   Вызывает aux::dump_data(manip.get_data(), manip.get_size(), strm)
134 Возвращает strm
```

<a id="sym-1685297"></a>

## boost::bounded_dump_manip::bounded_dump_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 148 · function

```
boost::bounded_dump_manip::bounded_dump_manip(const void * data,std::size_t size,std::size_t max_size)
```

AST · строки 148–148

```
148 Инициализирует — : dump_manip(data, size), m_max_size(max_size)
148 Пустое тело функции.
```

<a id="sym-1685298"></a>

## boost::bounded_dump_manip::bounded_dump_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 149 · function

```
boost::bounded_dump_manip::bounded_dump_manip(bounded_dump_manip const & that)
```

AST · строки 149–149

```
149 Инициализирует — : dump_manip(static_cast< dump_manip const& >(that)), m_max_size(that.m_max_size)
149 Пустое тело функции.
```

<a id="sym-1685299"></a>

## boost::bounded_dump_manip::get_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 151 · function

```
std::size_t boost::bounded_dump_manip::get_max_size() const
```

AST · строки 151–151

```
151 Возвращает m_max_size
```

<a id="sym-1685300"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 156 · function

```
std::basic_ostream<CharT,TraitsT> & boost::operator <<(std::basic_ostream<CharT,TraitsT> & strm,bounded_dump_manip const & manip)
```

Границы Ctags · строки 156–173

```
158 Если (BOOST_LIKELY(strm.good()))
160   Объявляет — const std::size_t size = manip.get_size(), max_size = manip.get_max_size();
161   Если (max_size >= size)
163     Вызывает aux::dump_data(manip.get_data(), size, strm)
165   Иначе
167     Вызывает aux::dump_data(manip.get_data(), max_size, strm)
168     Операция — strm << " and " << (size - max_size) << " bytes more"
172 Возвращает strm
```

<a id="sym-1685301"></a>

## boost::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 182 · function

```
aux::enable_dump<T,dump_manip>::type boost::dump(T * data,std::size_t size)
```

AST · строки 182–185

```
184 Возвращает dump_manip((const void*)data, size)
```

<a id="sym-1685302"></a>

## boost::dump_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 194 · function

```
dump_manip boost::dump_elements(T * data,std::size_t count)
```

AST · строки 194–197

```
196 Возвращает dump_manip((const void*)data, count * sizeof(T))
```

<a id="sym-1685303"></a>

## boost::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 207 · function

```
aux::enable_dump<T,bounded_dump_manip>::type boost::dump(T * data,std::size_t size,std::size_t max_size)
```

AST · строки 207–210

```
209 Возвращает bounded_dump_manip((const void*)data, size, max_size)
```

<a id="sym-1685304"></a>

## boost::dump_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/dump.hpp, строка 220 · function

```
bounded_dump_manip boost::dump_elements(T * data,std::size_t count,std::size_t max_count)
```

AST · строки 220–223

```
222 Возвращает bounded_dump_manip((const void*)data, count * sizeof(T), max_count * sizeof(T))
```

<a id="sym-1685305"></a>

## boost::invoke_manipulator::invoke_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/invoke.hpp, строка 47 · function

```
boost::invoke_manipulator::invoke_manipulator(FunctionT const & func)
```

AST · строки 47–50

```
47 Инициализирует — : m_function(func)
49 Пустое тело функции.
```

<a id="sym-1685306"></a>

## boost::invoke_manipulator::invoke_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/invoke.hpp, строка 54 · function

```
boost::invoke_manipulator::invoke_manipulator(FunctionT && func)
```

AST · строки 54–57

```
54 Инициализирует — : m_function(static_cast< FunctionT&& >(func))
56 Пустое тело функции.
```

<a id="sym-1685307"></a>

## boost::invoke_manipulator::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/invoke.hpp, строка 62 · function

```
void boost::invoke_manipulator::output(StreamT & stream) const
```

Передаёт управление m_function с аргументами stream. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает m_function(stream)
```

<a id="sym-1685308"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/invoke.hpp, строка 72 · function

```
boost::enable_if_c<log::aux::is_ostream<StreamT>::value,StreamT &>::type boost::operator <<(StreamT & stream,invoke_manipulator<FunctionT> const & manip)
```

AST · строки 72–76

```
74 Вызывает manip.output(stream)
75 Возвращает stream
```

<a id="sym-1685309"></a>

## boost::invoke_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/invoke.hpp, строка 89 · function

```
invoke_manipulator<typename boost::remove_cv<typename boost::remove_reference<FunctionT>::type>::type> boost::invoke_manip(FunctionT && func)
```

AST · строки 89–96

```
91 Возвращает invoke_manipulator< typename boost::remove_cv< typename boost::remove_reference< FunctionT >::type >::type >(static_cast< FunctionT&& >(func))
```

<a id="sym-1685310"></a>

## boost::invoke_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/invoke.hpp, строка 104 · function

```
auto boost::invoke_manip(FunctionT && func,Arg0 && arg0,Args &&...args)
```

AST с фрагментами · строки 104–122

```
106 Возвращает boost::log::invoke_manip ( #if !defined(BOOST_LOG_NO_CXX20_PACK_EXPANSION_IN_LAMBDA_INIT_CAPTURE) [func = static_cast< FunctionT&& >(func), arg0 = static_cast< Arg0&& >(arg0), ...args = static_cast< Args&& >(args)](auto& stream) mutable #else [func, arg0, args...](auto& stream) mutable #endif { #if !defined(BOOST_MSVC) || BOOST_MSVC >= 1910 static_cast< FunctionT&& >(func)(stream, static_cast< Arg0&& >(arg0), static_cast< Args&& >(args)...); #else // MSVC 19.0 (VS 14.0) ICEs if we use perfect forwarding here func(stream, arg0, args...); #endif } )
```

<a id="sym-1685311"></a>

## boost::invoke_manip::__anon6d01beee0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/invoke.hpp, строка 113 · function

```
boost::invoke_manip::__anon6d01beee0102(auto& stream)
```

Тело лямбды · строки 113–120

```
114 Ветка препроцессора — #if !defined(BOOST_MSVC) || BOOST_MSVC >= 1910
115   Вызывает static_cast< FunctionT&& >(func)(stream, static_cast< Arg0&& >(arg0), static_cast< Args&& >(args)...)
116   Ветка препроцессора — #else
118     Вызывает func(stream, arg0, args...)
```

<a id="sym-1685312"></a>

## boost::invoke_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/invoke.hpp, строка 131 · function

```
invoke_manipulator<typename boost::remove_cv<FunctionT>::type> boost::invoke_manip(FunctionT const & func)
```

AST · строки 131–134

```
133 Возвращает invoke_manipulator< typename boost::remove_cv< FunctionT >::type >(func)
```

<a id="sym-1685313"></a>

## boost::invoke_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/invoke.hpp, строка 150 · prototype

```
invoke_manipulator<unspecified> boost::invoke_manip(FunctionT && func,Args &&...args)
```

Комментарий исходника

```
!
Invoke manipulator generator function.

\param func User-defined function to invoke on output. The function must be callable with a reference to the output stream as the first argument, followed by \a args.
\param args Additional arguments to pass to \a func.
\returns Manipulator to be inserted into the stream.

\note \a args are only supported since C++14.
```

<a id="sym-1685314"></a>

## boost::optional_manipulator::optional_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 60 · function

```
boost::optional_manipulator::optional_manipulator(stored_optional_type opt,stored_none_type none)
```

AST · строки 60–64

```
60 Инициализирует — : m_optional(opt), m_none(none)
63 Пустое тело функции.
```

<a id="sym-1685315"></a>

## boost::optional_manipulator::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 68 · function

```
void boost::optional_manipulator::output(StreamT & stream) const
```

AST · строки 68–74

```
70 Если (!!m_optional)
71   Операция — stream << *m_optional
72 Иначе
73   Операция — stream << m_none
```

<a id="sym-1685316"></a>

## boost::optional_manipulator::optional_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 95 · function

```
boost::optional_manipulator::optional_manipulator(stored_optional_type opt)
```

AST · строки 95–98

```
95 Инициализирует — : m_optional(opt)
97 Пустое тело функции.
```

<a id="sym-1685317"></a>

## boost::optional_manipulator::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 102 · function

```
void boost::optional_manipulator::output(StreamT & stream) const
```

AST · строки 102–106

```
104 Если (!!m_optional)
105   Операция — stream << *m_optional
```

<a id="sym-1685318"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 113 · function

```
boost::enable_if_c<log::aux::is_ostream<StreamT>::value,StreamT &>::type boost::operator <<(StreamT & strm,optional_manipulator<OptionalT,NoneT> const & manip)
```

AST · строки 113–117

```
115 Вызывает manip.output(strm)
116 Возвращает strm
```

<a id="sym-1685319"></a>

## boost::optional_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 132 · function

```
boost::enable_if_c<is_scalar<OptionalT>::value && is_scalar<NoneT>::value,optional_manipulator<OptionalT,NoneT>>::type boost::optional_manip(OptionalT opt,NoneT none)
```

AST · строки 132–135

```
134 Возвращает optional_manipulator< OptionalT, NoneT >(opt, none)
```

<a id="sym-1685320"></a>

## boost::optional_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 150 · function

```
boost::enable_if_c<is_scalar<OptionalT>::value &&!is_scalar<NoneT>::value,optional_manipulator<OptionalT,NoneT>>::type boost::optional_manip(OptionalT opt,NoneT const & none)
```

AST · строки 150–153

```
152 Возвращает optional_manipulator< OptionalT, NoneT >(opt, none)
```

<a id="sym-1685321"></a>

## boost::optional_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 168 · function

```
boost::enable_if_c<is_scalar<OptionalT>::value,optional_manipulator<OptionalT,NoneElementT * >>::type boost::optional_manip(OptionalT opt,NoneElementT (& none)[N])
```

AST · строки 168–171

```
170 Возвращает optional_manipulator< OptionalT, NoneElementT* >(opt, none)
```

<a id="sym-1685322"></a>

## boost::optional_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 186 · function

```
boost::optional_manip(OptionalT const & opt,NoneT none)
```

AST · строки 186–189

```
188 Возвращает optional_manipulator< OptionalT, NoneT >(opt, none)
```

<a id="sym-1685323"></a>

## boost::optional_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 204 · function

```
boost::optional_manip(OptionalT const & opt,NoneT const & none)
```

AST · строки 204–207

```
206 Возвращает optional_manipulator< OptionalT, NoneT >(opt, none)
```

<a id="sym-1685324"></a>

## boost::optional_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 222 · function

```
boost::enable_if_c<!is_scalar<OptionalT>::value &&!is_array<OptionalT>::value,optional_manipulator<OptionalT,NoneElementT * >>::type boost::optional_manip(OptionalT const & opt,NoneElementT (& none)[N])
```

AST · строки 222–225

```
224 Возвращает optional_manipulator< OptionalT, NoneElementT* >(opt, none)
```

<a id="sym-1685325"></a>

## boost::optional_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 239 · function

```
boost::enable_if_c<is_scalar<OptionalT>::value,optional_manipulator<OptionalT,void>>::type boost::optional_manip(OptionalT opt)
```

AST · строки 239–242

```
241 Возвращает optional_manipulator< OptionalT, void >(opt)
```

<a id="sym-1685326"></a>

## boost::optional_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/optional.hpp, строка 256 · function

```
boost::enable_if_c<!is_scalar<OptionalT>::value &&!is_array<OptionalT>::value,optional_manipulator<OptionalT,void>>::type boost::optional_manip(OptionalT const & opt)
```

AST · строки 256–259

```
258 Возвращает optional_manipulator< OptionalT, void >(opt)
```

<a id="sym-1685327"></a>

## boost::range_manipulator::range_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/range.hpp, строка 56 · function

```
boost::range_manipulator::range_manipulator(RangeT const & range,stored_delimiter_type delimiter)
```

AST · строки 56–60

```
56 Инициализирует — : m_range(range), m_delimiter(delimiter)
59 Пустое тело функции.
```

<a id="sym-1685328"></a>

## boost::range_manipulator::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/range.hpp, строка 64 · function

```
void boost::range_manipulator::output(StreamT & stream) const
```

AST · строки 64–79

```
66 Операция — typedef typename boost::range_const_iterator< RangeT >::type const_iterator;
67 Объявляет — const_iterator it = boost::begin(m_range);
68 Объявляет — const const_iterator end = boost::end(m_range);
69 Если (BOOST_LIKELY(it != end))
71   Операция — stream << *it
73   Цикл — for (++it; it != end; ++it)
75     Операция — stream << m_delimiter
76     Операция — stream << *it
```

<a id="sym-1685329"></a>

## boost::range_manipulator::range_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/range.hpp, строка 93 · function

```
boost::range_manipulator::range_manipulator(RangeT const & range)
```

AST · строки 93–96

```
93 Инициализирует — : m_range(range)
95 Пустое тело функции.
```

<a id="sym-1685330"></a>

## boost::range_manipulator::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/range.hpp, строка 100 · function

```
void boost::range_manipulator::output(StreamT & stream) const
```

AST · строки 100–109

```
102 Операция — typedef typename boost::range_const_iterator< RangeT >::type const_iterator;
103 Объявляет — const_iterator it = boost::begin(m_range);
104 Объявляет — const const_iterator end = boost::end(m_range);
105 Цикл — for (; it != end; ++it)
107   Операция — stream << *it
```

<a id="sym-1685331"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/range.hpp, строка 116 · function

```
boost::enable_if_c<log::aux::is_ostream<StreamT>::value,StreamT &>::type boost::operator <<(StreamT & strm,range_manipulator<RangeT,DelimiterT> const & manip)
```

AST · строки 116–122

```
118 Если (BOOST_LIKELY(strm.good()))
119   Вызывает manip.output(strm)
121 Возвращает strm
```

<a id="sym-1685332"></a>

## boost::range_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/range.hpp, строка 137 · function

```
boost::enable_if_c<is_scalar<DelimiterT>::value,range_manipulator<RangeT,DelimiterT>>::type boost::range_manip(RangeT const & range,DelimiterT delimiter)
```

AST · строки 137–140

```
139 Возвращает range_manipulator< RangeT, DelimiterT >(range, delimiter)
```

<a id="sym-1685333"></a>

## boost::range_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/range.hpp, строка 155 · function

```
boost::disable_if_c<is_scalar<DelimiterT>::value,range_manipulator<RangeT,DelimiterT>>::type boost::range_manip(RangeT const & range,DelimiterT const & delimiter)
```

AST · строки 155–158

```
157 Возвращает range_manipulator< RangeT, DelimiterT >(range, delimiter)
```

<a id="sym-1685334"></a>

## boost::range_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/range.hpp, строка 170 · function

```
range_manipulator<RangeT,DelimiterElementT * > boost::range_manip(RangeT const & range,DelimiterElementT (& delimiter)[N])
```

AST · строки 170–173

```
172 Возвращает range_manipulator< RangeT, DelimiterElementT* >(range, delimiter)
```

<a id="sym-1685335"></a>

## boost::range_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/range.hpp, строка 184 · function

```
range_manipulator<RangeT,void> boost::range_manip(RangeT const & range)
```

AST · строки 184–187

```
186 Возвращает range_manipulator< RangeT, void >(range)
```

<a id="sym-1685336"></a>

## boost::to_log_manip::to_log_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/to_log.hpp, строка 50 · function

```
boost::to_log_manip::to_log_manip(value_type const & value)
```

AST · строки 50–50

```
50 Инициализирует — : m_value(value)
50 Пустое тело функции.
```

<a id="sym-1685337"></a>

## boost::to_log_manip::to_log_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/to_log.hpp, строка 51 · function

```
boost::to_log_manip::to_log_manip(to_log_manip const & that)
```

AST · строки 51–51

```
51 Инициализирует — : m_value(that.m_value)
51 Пустое тело функции.
```

<a id="sym-1685338"></a>

## boost::to_log_manip::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/to_log.hpp, строка 53 · function

```
value_type const & boost::to_log_manip::get() const
```

Границы Ctags · строки 53–53

```
53 Возвращает m_value
```

<a id="sym-1685339"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/to_log.hpp, строка 57 · function

```
enable_if_c<log::aux::is_ostream<StreamT>::value,StreamT &>::type boost::operator <<(StreamT & strm,to_log_manip<T,TagT> manip)
```

AST · строки 57–61

```
59 Операция — strm << manip.get()
60 Возвращает strm
```

<a id="sym-1685340"></a>

## boost::to_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/to_log.hpp, строка 64 · function

```
to_log_manip<T> boost::to_log(T const & value)
```

AST · строки 64–67

```
66 Возвращает to_log_manip< T >(value)
```

<a id="sym-1685341"></a>

## boost::to_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/to_log.hpp, строка 70 · function

```
to_log_manip<T,TagT> boost::to_log(T const & value)
```

AST · строки 70–73

```
72 Возвращает to_log_manip< T, TagT >(value)
```

<a id="sym-1685342"></a>

## boost::tuple_manipulator::output_visitor::output_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 55 · function

```
boost::tuple_manipulator::output_visitor::output_visitor(StreamT & stream,stored_delimiter_type delimiter)
```

AST · строки 55–59

```
55 Инициализирует — : m_stream(stream), m_delimiter(delimiter)
58 Пустое тело функции.
```

<a id="sym-1685343"></a>

## boost::tuple_manipulator::output_visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 62 · function

```
result_type boost::tuple_manipulator::output_visitor::operator () (boost::true_type,T const & elem) const
```

AST · строки 62–66

```
64 Операция — m_stream << m_delimiter
65 Возвращает operator()(boost::false_type(), elem)
```

<a id="sym-1685344"></a>

## boost::tuple_manipulator::output_visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 69 · function

```
result_type boost::tuple_manipulator::output_visitor::operator () (boost::false_type,T const & elem) const
```

AST · строки 69–73

```
71 Операция — m_stream << elem
72 Возвращает result_type()
```

<a id="sym-1685345"></a>

## boost::tuple_manipulator::tuple_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 86 · function

```
boost::tuple_manipulator::tuple_manipulator(TupleT const & tuple,stored_delimiter_type delimiter)
```

AST · строки 86–90

```
86 Инициализирует — : m_tuple(tuple), m_delimiter(delimiter)
89 Пустое тело функции.
```

<a id="sym-1685346"></a>

## boost::tuple_manipulator::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 94 · function

```
void boost::tuple_manipulator::output(StreamT & stream) const
```

AST · строки 94–97

```
96 Вызывает boost::fusion::fold(m_tuple, boost::false_type(), output_visitor< StreamT >(stream, m_delimiter))
```

<a id="sym-1685347"></a>

## boost::tuple_manipulator::output_visitor::output_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 112 · function

```
boost::tuple_manipulator::output_visitor::output_visitor(StreamT & stream)
```

AST · строки 112–115

```
112 Инициализирует — : m_stream(stream)
114 Пустое тело функции.
```

<a id="sym-1685348"></a>

## boost::tuple_manipulator::output_visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 118 · function

```
result_type boost::tuple_manipulator::output_visitor::operator () (T const & elem) const
```

AST · строки 118–121

```
120 Операция — m_stream << elem
```

<a id="sym-1685349"></a>

## boost::tuple_manipulator::tuple_manipulator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 132 · function

```
boost::tuple_manipulator::tuple_manipulator(TupleT const & tuple)
```

AST · строки 132–135

```
132 Инициализирует — : m_tuple(tuple)
134 Пустое тело функции.
```

<a id="sym-1685350"></a>

## boost::tuple_manipulator::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 139 · function

```
void boost::tuple_manipulator::output(StreamT & stream) const
```

AST · строки 139–142

```
141 Вызывает boost::fusion::for_each(m_tuple, output_visitor< StreamT >(stream))
```

<a id="sym-1685351"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 149 · function

```
boost::enable_if_c<log::aux::is_ostream<StreamT>::value,StreamT &>::type boost::operator <<(StreamT & strm,tuple_manipulator<TupleT,DelimiterT> const & manip)
```

AST · строки 149–155

```
151 Если (BOOST_LIKELY(strm.good()))
152   Вызывает manip.output(strm)
154 Возвращает strm
```

<a id="sym-1685352"></a>

## boost::tuple_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 170 · function

```
boost::enable_if_c<is_scalar<DelimiterT>::value,tuple_manipulator<TupleT,DelimiterT>>::type boost::tuple_manip(TupleT const & tuple,DelimiterT delimiter)
```

AST · строки 170–173

```
172 Возвращает tuple_manipulator< TupleT, DelimiterT >(tuple, delimiter)
```

<a id="sym-1685353"></a>

## boost::tuple_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 188 · function

```
boost::disable_if_c<is_scalar<DelimiterT>::value,tuple_manipulator<TupleT,DelimiterT>>::type boost::tuple_manip(TupleT const & tuple,DelimiterT const & delimiter)
```

AST · строки 188–191

```
190 Возвращает tuple_manipulator< TupleT, DelimiterT >(tuple, delimiter)
```

<a id="sym-1685354"></a>

## boost::tuple_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 203 · function

```
tuple_manipulator<TupleT,DelimiterElementT * > boost::tuple_manip(TupleT const & tuple,DelimiterElementT (& delimiter)[N])
```

AST · строки 203–206

```
205 Возвращает tuple_manipulator< TupleT, DelimiterElementT* >(tuple, delimiter)
```

<a id="sym-1685355"></a>

## boost::tuple_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/manipulators/tuple.hpp, строка 217 · function

```
tuple_manipulator<TupleT,void> boost::tuple_manip(TupleT const & tuple)
```

AST · строки 217–220

```
219 Возвращает tuple_manipulator< TupleT, void >(tuple)
```

<a id="sym-1685356"></a>

## boost::aux::once_block_sentry::once_block_sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/once_block.hpp, строка 79 · function

```
boost::aux::once_block_sentry::once_block_sentry(once_block_flag & f)
```

AST · строки 79–81

```
79 Инициализирует — : m_flag(f)
80 Пустое тело функции.
```

<a id="sym-1685357"></a>

## boost::aux::once_block_sentry::~once_block_sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/once_block.hpp, строка 83 · function

```
boost::aux::once_block_sentry::~once_block_sentry()
```

AST · строки 83–87

```
85 Если (BOOST_UNLIKELY(m_flag.status != once_block_flag::initialized))
86   Вызывает rollback()
```

<a id="sym-1685358"></a>

## boost::aux::once_block_sentry::executed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/once_block.hpp, строка 89 · function

```
bool boost::aux::once_block_sentry::executed() const
```

AST · строки 89–92

```
91 Возвращает (m_flag.status == once_block_flag::initialized || enter_once_block())
```

<a id="sym-1685359"></a>

## boost::aux::once_block_sentry::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/once_block.hpp, строка 94 · prototype

```
BOOST_LOG_API void boost::aux::once_block_sentry::commit()
```

[Разбор связанной реализации](symbols-1686.md#sym-1685364)

<a id="sym-1685360"></a>

## boost::aux::once_block_sentry::enter_once_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/once_block.hpp, строка 97 · prototype

```
BOOST_LOG_API bool boost::aux::once_block_sentry::enter_once_block() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1685361"></a>

## boost::aux::once_block_sentry::rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/once_block.hpp, строка 98 · prototype

```
BOOST_LOG_API void boost::aux::once_block_sentry::rollback()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 86](symbols-1686.md#sym-1685357)

<a id="sym-1685362"></a>

## boost::aux::once_block_sentry::once_block_sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/once_block.hpp, строка 132 · function

```
boost::aux::once_block_sentry::once_block_sentry(once_block_flag & f)
```

AST · строки 132–134

```
132 Инициализирует — : m_flag(f)
133 Пустое тело функции.
```

<a id="sym-1685363"></a>

## boost::aux::once_block_sentry::executed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/once_block.hpp, строка 136 · function

```
bool boost::aux::once_block_sentry::executed() const
```

AST · строки 136–139

```
138 Возвращает m_flag.status
```

<a id="sym-1685364"></a>

## boost::aux::once_block_sentry::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/once_block.hpp, строка 141 · function

```
void boost::aux::once_block_sentry::commit()
```

Выполняет присваивание m_flag.status из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 141–144

```
143 Записывает в m_flag.status значение true
```

<a id="sym-1685365"></a>

## boost::permissions::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 88 · function

```
boost::permissions::permissions()
```

Передаёт управление set_default без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 88–91

```
90 Вызывает set_default()
```

<a id="sym-1685366"></a>

## boost::permissions::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 96 · function

```
boost::permissions::permissions(permissions const & that)
```

AST · строки 96–98

```
96 Инициализирует — : m_perms(that.m_perms)
97 Пустое тело функции.
```

<a id="sym-1685367"></a>

## boost::permissions::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 103 · function

```
permissions & boost::permissions::operator =(permissions const & that)
```

Границы Ctags · строки 103–107

```
105 Записывает в m_perms значение that.m_perms
106 Возвращает *this
```

<a id="sym-1685368"></a>

## boost::permissions::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 112 · function

```
boost::permissions::permissions(native_type perms)
```

AST · строки 112–114

```
112 Инициализирует — : m_perms(perms)
113 Пустое тело функции.
```

<a id="sym-1685369"></a>

## boost::permissions::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 117 · function

```
boost::permissions::permissions(boost::winapi::_SECURITY_ATTRIBUTES * perms)
```

AST · строки 117–119

```
117 Инициализирует — : m_perms(reinterpret_cast< native_type >(perms))
118 Пустое тело функции.
```

<a id="sym-1685370"></a>

## boost::permissions::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 125 · prototype

```
BOOST_LOG_API boost::permissions::permissions(boost::interprocess::permissions const & perms)
```

Комментарий исходника

```
!
Initializing constructor.
```

<a id="sym-1685371"></a>

## boost::permissions::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 131 · function

```
boost::permissions::permissions(permissions && that)
```

AST · строки 131–134

```
131 Инициализирует — : m_perms(that.m_perms)
133 Вызывает that.set_default()
```

<a id="sym-1685372"></a>

## boost::permissions::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 139 · function

```
permissions & boost::permissions::operator =(permissions && that)
```

Границы Ctags · строки 139–144

```
141 Записывает в m_perms значение that.m_perms
142 Вызывает that.set_default()
143 Возвращает *this
```

<a id="sym-1685373"></a>

## boost::permissions::set_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 150 · function

```
void boost::permissions::set_native(native_type perms)
```

Выполняет присваивание m_perms из perms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в m_perms значение perms
```

<a id="sym-1685374"></a>

## boost::permissions::get_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 158 · function

```
native_type boost::permissions::get_native() const
```

AST · строки 158–161

```
160 Возвращает m_perms
```

<a id="sym-1685375"></a>

## boost::permissions::set_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 167 · function

```
void boost::permissions::set_default()
```

Границы Ctags · строки 167–174

```
169 Ветка препроцессора — #if defined(BOOST_WINDOWS)
170   Записывает в m_perms значение 0
171   Ветка препроцессора — #else
172     Записывает в m_perms значение 0644
```

<a id="sym-1685376"></a>

## boost::permissions::set_unrestricted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 180 · function

```
void boost::permissions::set_unrestricted()
```

AST · строки 180–187

```
182 Ветка препроцессора — #if defined(BOOST_WINDOWS)
183   Записывает в m_perms значение get_unrestricted_security_attributes()
184   Ветка препроцессора — #else
185     Записывает в m_perms значение 0666
```

<a id="sym-1685377"></a>

## boost::permissions::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 194 · function

```
void boost::permissions::swap(permissions & that)
```

AST · строки 194–199

```
196 Объявляет — native_type perms = m_perms;
197 Записывает в m_perms значение that.m_perms
198 Записывает в that.m_perms значение perms
```

<a id="sym-1685378"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 202 · function

```
void boost::swap(permissions & a,permissions & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 202–205

```
204 Вызывает a.swap(b)
```

<a id="sym-1685379"></a>

## boost::permissions::get_unrestricted_security_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/permissions.hpp, строка 209 · prototype

```
BOOST_LOG_API native_type boost::permissions::get_unrestricted_security_attributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1685380"></a>

## boost::abstract_ordering::abstract_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 65 · function

```
boost::abstract_ordering::abstract_ordering()
```

AST · строки 65–67

```
65 Инициализирует — : FunT()
66 Пустое тело функции.
```

<a id="sym-1685381"></a>

## boost::abstract_ordering::abstract_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 71 · function

```
boost::abstract_ordering::abstract_ordering(FunT const & fun)
```

AST · строки 71–73

```
71 Инициализирует — : FunT(fun)
72 Пустое тело функции.
```

<a id="sym-1685382"></a>

## boost::abstract_ordering::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 78 · function

```
result_type boost::abstract_ordering::operator () (record_view const & left,record_view const & right) const
```

AST · строки 78–83

```
82 Возвращает FunT::operator() (static_cast< const void* >(&left.attribute_values()), static_cast< const void* >(&right.attribute_values()))
```

<a id="sym-1685383"></a>

## boost::attribute_value_ordering::l2_visitor::l2_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 111 · function

```
boost::attribute_value_ordering::l2_visitor::l2_visitor(FunT const & fun,LeftT const & left,bool & result)
```

AST · строки 111–114

```
111 Инициализирует — : m_fun(fun), m_left(left), m_result(result)
113 Пустое тело функции.
```

<a id="sym-1685384"></a>

## boost::attribute_value_ordering::l2_visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 117 · function

```
result_type boost::attribute_value_ordering::l2_visitor::operator () (RightT const & right) const
```

AST · строки 117–120

```
119 Записывает в m_result значение m_fun(m_left, right)
```

<a id="sym-1685385"></a>

## boost::attribute_value_ordering::l1_visitor::l1_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 134 · function

```
boost::attribute_value_ordering::l1_visitor::l1_visitor(attribute_value_ordering const & owner,record_view const & right,bool & result)
```

AST · строки 134–137

```
134 Инициализирует — : m_owner(owner), m_right(right), m_result(result)
136 Пустое тело функции.
```

<a id="sym-1685386"></a>

## boost::attribute_value_ordering::l1_visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 140 · function

```
result_type boost::attribute_value_ordering::l1_visitor::operator () (LeftT const & left) const
```

AST · строки 140–143

```
142 Вызывает boost::log::visit< value_type >(m_owner.m_name, m_right, l2_visitor< LeftT >(static_cast< FunT const& >(m_owner), left, m_result))
```

<a id="sym-1685387"></a>

## boost::attribute_value_ordering::attribute_value_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 162 · function

```
boost::attribute_value_ordering::attribute_value_ordering(attribute_name const & name,FunT const & fun=FunT ())
```

AST · строки 162–166

```
162 Инициализирует — : FunT(fun), m_name(name)
165 Пустое тело функции.
```

<a id="sym-1685388"></a>

## boost::attribute_value_ordering::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 171 · function

```
result_type boost::attribute_value_ordering::operator () (record_view const & left,record_view const & right) const
```

AST · строки 171–179

```
173 Объявляет — bool result = false;
174 Если (!boost::log::visit< value_type >(m_name, left, l1_visitor(*this, right, result)))
176   Возвращает !boost::log::visit< value_type >(m_name, right, nop())
178 Возвращает result
```

<a id="sym-1685389"></a>

## boost::make_attr_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 186 · function

```
attribute_value_ordering<ValueT,FunT> boost::make_attr_ordering(attribute_name const & name,FunT const & fun)
```

AST · строки 186–190

```
188 Операция — typedef attribute_value_ordering< ValueT, FunT > ordering_t;
189 Возвращает ordering_t(name, fun)
```

<a id="sym-1685390"></a>

## boost::make_attr_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/record_ordering.hpp, строка 215 · function

```
aux::make_attr_ordering_type<FunT>::type boost::make_attr_ordering(attribute_name const & name,FunT const & fun)
```

AST · строки 215–219

```
217 Операция — typedef typename aux::make_attr_ordering_type< FunT >::type ordering_t;
218 Возвращает ordering_t(name, fun)
```

<a id="sym-1685391"></a>

## boost::add_common_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/common_attributes.hpp, строка 51 · function

```
BOOST_LOG_OPEN_NAMESPACE void boost::add_common_attributes()
```

AST · строки 51–68

```
53 Объявляет — shared_ptr< core > pCore = core::get();
54 Вызывает pCore->add_global_attribute( aux::default_attribute_names::line_id(), attributes::counter< unsigned int >(1))
57 Вызывает pCore->add_global_attribute( aux::default_attribute_names::timestamp(), attributes::local_clock())
60 Вызывает pCore->add_global_attribute( aux::default_attribute_names::process_id(), attributes::current_process_id())
63 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
64   Вызывает pCore->add_global_attribute( aux::default_attribute_names::thread_id(), attributes::current_thread_id())
```

<a id="sym-1685392"></a>

## boost::aux::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 61 · function

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::basic_text_ostream_backend<CharT>>> boost::aux::add_console_log(std::basic_ostream<CharT> & strm,ArgsT const & args)
```

AST с фрагментами · строки 61–82

```
63 Объявляет — shared_ptr< std::basic_ostream< CharT > > pStream(&strm, boost::null_deleter());
65 Операция — typedef sinks::basic_text_ostream_backend< CharT > backend_t;
66 Объявляет — shared_ptr< backend_t > pBackend = boost::make_shared< backend_t >(args);
68 Вызывает pBackend->add_stream(pStream)
70 Операция — typedef BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL< backend_t > sink_t;
71 Объявляет — shared_ptr< sink_t > pSink = boost::make_shared< sink_t >(pBackend);
73 Вызывает aux::setup_filter(*pSink, args, typename is_void< typename parameter::binding< ArgsT, keywords::tag::filter, void >::type >::type())
76 Вызывает aux::setup_formatter(*pSink, args, typename is_void< typename parameter::binding< ArgsT, keywords::tag::format, void >::type >::type())
79 Вызывает core::get()->add_sink(pSink)
81 Возвращает pSink
```

<a id="sym-1685393"></a>

## boost::aux::default_console_stream::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 91 · function

```
std::ostream & boost::aux::default_console_stream::get()
```

Границы Ctags · строки 91–91

```
91 Возвращает std::clog
```

<a id="sym-1685394"></a>

## boost::aux::default_console_stream::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 99 · function

```
std::wostream & boost::aux::default_console_stream::get()
```

Границы Ctags · строки 99–99

```
99 Возвращает std::wclog
```

<a id="sym-1685395"></a>

## boost::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 112 · function

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::basic_text_ostream_backend<CharT>>> boost::add_console_log()
```

AST · строки 112–116

```
114 Возвращает aux::add_console_log( aux::default_console_stream< CharT >::get(), log::aux::empty_arg_list())
```

<a id="sym-1685396"></a>

## boost::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 124 · function

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::basic_text_ostream_backend<CharT>>> boost::add_console_log(std::basic_ostream<CharT> & strm)
```

AST · строки 124–127

```
126 Возвращает aux::add_console_log(strm, log::aux::empty_arg_list())
```

<a id="sym-1685397"></a>

## boost::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 134 · function

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::basic_text_ostream_backend<CharT>>> boost::add_console_log(std::basic_ostream<CharT> & strm,ArgT1 const & arg1)
```

Возвращает результат aux::add_console_log с аргументами strm, arg1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает aux::add_console_log(strm, arg1)
```

<a id="sym-1685398"></a>

## boost::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 144 · function

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::basic_text_ostream_backend<CharT>>> boost::add_console_log(std::basic_ostream<CharT> & strm,ArgT1 const & arg1,ArgT2 const & arg2)
```

AST · строки 144–147

```
146 Возвращает aux::add_console_log(strm, (arg1, arg2))
```

<a id="sym-1685399"></a>

## boost::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 154 · function

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::basic_text_ostream_backend<CharT>>> boost::add_console_log(std::basic_ostream<CharT> & strm,ArgT1 const & arg1,ArgT2 const & arg2,ArgT3 const & arg3)
```

AST · строки 154–157

```
156 Возвращает aux::add_console_log(strm, (arg1, arg2, arg3))
```

<a id="sym-1685400"></a>

## boost::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 164 · function

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::basic_text_ostream_backend<CharT>>> boost::add_console_log(std::basic_ostream<CharT> & strm,ArgT1 const & arg1,ArgT2 const & arg2,ArgT3 const & arg3,ArgT3 const & arg4)
```

AST · строки 164–167

```
166 Возвращает aux::add_console_log(strm, (arg1, arg2, arg3, arg4))
```

<a id="sym-1685401"></a>

## boost::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 192 · prototype

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::basic_text_ostream_backend<CharT>>> boost::add_console_log(std::basic_ostream<CharT> & strm,ArgsT...const & args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 242](symbols-1686.md#sym-1685404)

<a id="sym-1685402"></a>

## boost::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 205 · prototype

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::basic_text_ostream_backend<CharT>>> boost::add_console_log(ArgsT...const & args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 242](symbols-1686.md#sym-1685404)

<a id="sym-1685403"></a>

## boost::add_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 222 · function

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::text_ostream_backend>> boost::add_console_log()
```

Возвращает результат add_console_log с аргументами std::clog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает add_console_log(std::clog)
```

<a id="sym-1685404"></a>

## boost::wadd_console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/console.hpp, строка 240 · function

```
shared_ptr<BOOST_LOG_CONSOLE_SINK_FRONTEND_INTERNAL<sinks::wtext_ostream_backend>> boost::wadd_console_log()
```

Возвращает результат add_console_log с аргументами std::wclog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает add_console_log(std::wclog)
```

<a id="sym-1685405"></a>

## boost::aux::setup_file_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/file.hpp, строка 65 · function

```
shared_ptr<sinks::file::collector> boost::aux::setup_file_collector(ArgsT const &,boost::true_type)
```

AST · строки 65–68

```
67 Возвращает shared_ptr< sinks::file::collector >()
```

<a id="sym-1685406"></a>

## boost::aux::setup_file_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/file.hpp, строка 70 · function

```
shared_ptr<sinks::file::collector> boost::aux::setup_file_collector(ArgsT const & args,boost::false_type)
```

Возвращает результат sinks::file::make_collector с аргументами args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает sinks::file::make_collector(args)
```

<a id="sym-1685407"></a>

## boost::aux::add_file_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/file.hpp, строка 77 · function

```
shared_ptr<BOOST_LOG_FILE_SINK_FRONTEND_INTERNAL<sinks::text_file_backend>> boost::aux::add_file_log(ArgsT const & args)
```

AST с фрагментами · строки 77–102

```
79 Операция — typedef sinks::text_file_backend backend_t;
80 Объявляет — shared_ptr< backend_t > pBackend = boost::make_shared< backend_t >(args);
82 Объявляет — shared_ptr< sinks::file::collector > pCollector = aux::setup_file_collector(args, typename is_void< typename parameter::binding< ArgsT, keywords::tag::target, void >::type >::type());
84 Если (pCollector)
86   Вызывает pBackend->set_file_collector(pCollector)
87   Вызывает pBackend->scan_for_files(args[keywords::scan_method | sinks::file::scan_matching])
90 Объявляет — shared_ptr< BOOST_LOG_FILE_SINK_FRONTEND_INTERNAL< backend_t > > pSink = boost::make_shared< BOOST_LOG_FILE_SINK_FRONTEND_INTERNAL< backend_t > >(pBackend);
93 Вызывает aux::setup_filter(*pSink, args, typename is_void< typename parameter::binding< ArgsT, keywords::tag::filter, void >::type >::type())
96 Вызывает aux::setup_formatter(*pSink, args, typename is_void< typename parameter::binding< ArgsT, keywords::tag::format, void >::type >::type())
99 Вызывает core::get()->add_sink(pSink)
101 Возвращает pSink
```

<a id="sym-1685408"></a>

## boost::aux::file_name_param_traits::wrap_add_file_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/file.hpp, строка 108 · function

```
shared_ptr<BOOST_LOG_FILE_SINK_FRONTEND_INTERNAL<sinks::text_file_backend>> boost::aux::file_name_param_traits::wrap_add_file_log(T const & file_name_arg)
```

Возвращает результат aux::add_file_log с аргументами file_name_arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает aux::add_file_log(file_name_arg)
```

<a id="sym-1685409"></a>

## boost::aux::file_name_param_traits::wrap_add_file_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/file.hpp, строка 114 · function

```
shared_ptr<BOOST_LOG_FILE_SINK_FRONTEND_INTERNAL<sinks::text_file_backend>> boost::aux::file_name_param_traits::wrap_add_file_log(T const & file_name_arg,ArgsT const & args)
```

AST · строки 114–117

```
116 Возвращает aux::add_file_log((args, file_name_arg))
```

<a id="sym-1685410"></a>

## boost::aux::file_name_param_traits::wrap_add_file_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/file.hpp, строка 123 · function

```
shared_ptr<BOOST_LOG_FILE_SINK_FRONTEND_INTERNAL<sinks::text_file_backend>> boost::aux::file_name_param_traits::wrap_add_file_log(T const & file_name_arg)
```

Возвращает результат aux::add_file_log с аргументами keywords::file_name = file_name_arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает aux::add_file_log(keywords::file_name = file_name_arg)
```

<a id="sym-1685411"></a>

## boost::aux::file_name_param_traits::wrap_add_file_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/file.hpp, строка 129 · function

```
shared_ptr<BOOST_LOG_FILE_SINK_FRONTEND_INTERNAL<sinks::text_file_backend>> boost::aux::file_name_param_traits::wrap_add_file_log(T const & file_name_arg,ArgsT const & args)
```

AST · строки 129–132

```
131 Возвращает aux::add_file_log((args, (keywords::file_name = file_name_arg)))
```

<a id="sym-1685412"></a>

## boost::filter_factory::filter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 59 · function

```
boost::filter_factory::filter_factory()
```

Границы Ctags · строки 59–64

```
64 Пустое тело функции.
```

<a id="sym-1685413"></a>

## boost::filter_factory::on_exists_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 69 · function

```
filter boost::filter_factory::on_exists_test(attribute_name const & name)
```

AST · строки 69–72

```
71 Возвращает filter(expressions::has_attr(name))
```

<a id="sym-1685414"></a>

## boost::filter_factory::on_equality_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 77 · function

```
filter boost::filter_factory::on_equality_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 77–81

```
79 Вызывает BOOST_LOG_THROW_DESCR_PARAMS(parse_error, "The equality attribute value relation is not supported", (name))
80 Вызывает BOOST_LOG_UNREACHABLE_RETURN(filter())
```

<a id="sym-1685415"></a>

## boost::filter_factory::on_inequality_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 85 · function

```
filter boost::filter_factory::on_inequality_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 85–89

```
87 Вызывает BOOST_LOG_THROW_DESCR_PARAMS(parse_error, "The inequality attribute value relation is not supported", (name))
88 Вызывает BOOST_LOG_UNREACHABLE_RETURN(filter())
```

<a id="sym-1685416"></a>

## boost::filter_factory::on_less_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 93 · function

```
filter boost::filter_factory::on_less_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 93–97

```
95 Вызывает BOOST_LOG_THROW_DESCR_PARAMS(parse_error, "The less attribute value relation is not supported", (name))
96 Вызывает BOOST_LOG_UNREACHABLE_RETURN(filter())
```

<a id="sym-1685417"></a>

## boost::filter_factory::on_greater_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 101 · function

```
filter boost::filter_factory::on_greater_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 101–105

```
103 Вызывает BOOST_LOG_THROW_DESCR_PARAMS(parse_error, "The greater attribute value relation is not supported", (name))
104 Вызывает BOOST_LOG_UNREACHABLE_RETURN(filter())
```

<a id="sym-1685418"></a>

## boost::filter_factory::on_less_or_equal_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 109 · function

```
filter boost::filter_factory::on_less_or_equal_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 109–113

```
111 Вызывает BOOST_LOG_THROW_DESCR_PARAMS(parse_error, "The less-or-equal attribute value relation is not supported", (name))
112 Вызывает BOOST_LOG_UNREACHABLE_RETURN(filter())
```

<a id="sym-1685419"></a>

## boost::filter_factory::on_greater_or_equal_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 117 · function

```
filter boost::filter_factory::on_greater_or_equal_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 117–121

```
119 Вызывает BOOST_LOG_THROW_DESCR_PARAMS(parse_error, "The greater-or-equal attribute value relation is not supported", (name))
120 Вызывает BOOST_LOG_UNREACHABLE_RETURN(filter())
```

<a id="sym-1685420"></a>

## boost::filter_factory::on_custom_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 126 · function

```
filter boost::filter_factory::on_custom_relation(attribute_name const & name,string_type const & rel,string_type const & arg)
```

AST · строки 126–130

```
128 Вызывает BOOST_LOG_THROW_DESCR_PARAMS(parse_error, "The custom attribute value relation \"" + boost::log::aux::to_narrow(rel) + "\" is not supported", (name))
129 Вызывает BOOST_LOG_UNREACHABLE_RETURN(filter())
```

<a id="sym-1685421"></a>

## boost::basic_filter_factory::on_exists_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 158 · function

```
filter boost::basic_filter_factory::on_exists_test(attribute_name const & name)
```

AST · строки 158–161

```
160 Возвращает filter(expressions::has_attr< value_type >(name))
```

<a id="sym-1685422"></a>

## boost::basic_filter_factory::on_equality_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 166 · function

```
filter boost::basic_filter_factory::on_equality_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 166–169

```
168 Возвращает filter(expressions::attr< value_type >(name) == parse_argument(arg))
```

<a id="sym-1685423"></a>

## boost::basic_filter_factory::on_inequality_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 173 · function

```
filter boost::basic_filter_factory::on_inequality_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 173–176

```
175 Возвращает filter(expressions::attr< value_type >(name) != parse_argument(arg))
```

<a id="sym-1685424"></a>

## boost::basic_filter_factory::on_less_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 180 · function

```
filter boost::basic_filter_factory::on_less_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 180–183

```
182 Возвращает filter(expressions::attr< value_type >(name) < parse_argument(arg))
```

<a id="sym-1685425"></a>

## boost::basic_filter_factory::on_greater_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 187 · function

```
filter boost::basic_filter_factory::on_greater_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 187–190

```
189 Возвращает filter(expressions::attr< value_type >(name) > parse_argument(arg))
```

<a id="sym-1685426"></a>

## boost::basic_filter_factory::on_less_or_equal_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 194 · function

```
filter boost::basic_filter_factory::on_less_or_equal_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 194–197

```
196 Возвращает filter(expressions::attr< value_type >(name) <= parse_argument(arg))
```

<a id="sym-1685427"></a>

## boost::basic_filter_factory::on_greater_or_equal_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 201 · function

```
filter boost::basic_filter_factory::on_greater_or_equal_relation(attribute_name const & name,string_type const & arg)
```

AST · строки 201–204

```
203 Возвращает filter(expressions::attr< value_type >(name) >= parse_argument(arg))
```

<a id="sym-1685428"></a>

## boost::basic_filter_factory::on_custom_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 209 · function

```
filter boost::basic_filter_factory::on_custom_relation(attribute_name const & name,string_type const & rel,string_type const & arg)
```

AST · строки 209–213

```
211 Вызывает BOOST_LOG_THROW_DESCR_PARAMS(parse_error, "The custom attribute value relation \"" + boost::log::aux::to_narrow(rel) + "\" is not supported", (name))
212 Вызывает BOOST_LOG_UNREACHABLE_RETURN(filter())
```

<a id="sym-1685429"></a>

## boost::basic_filter_factory::parse_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 218 · function

```
value_type boost::basic_filter_factory::parse_argument(string_type const & arg)
```

AST · строки 218–226

```
220 Объявляет — std::basic_istringstream< typename base_type::char_type > strm(arg);
221 Объявляет — value_type val{};
222 Операция — strm >> val
223 Если (BOOST_UNLIKELY((strm.rdstate() & (std::ios_base::badbit | std::ios_base::failbit)) != 0))
224   Вызывает BOOST_LOG_THROW_DESCR(parse_error, "Failed to parse argument value from \"" + boost::log::aux::to_narrow(arg) + "\"")
225 Возвращает val
```

<a id="sym-1685430"></a>

## boost::register_filter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 238 · prototype

```
BOOST_LOG_SETUP_API void boost::register_filter_factory(attribute_name const & name,shared_ptr<filter_factory<CharT>> const & factory)
```

Комментарий исходника

```
!
The function registers a filter factory object for the specified attribute name. The factory will be
used to construct a filter during parsing the filter string.

\pre <tt>name != NULL && factory != NULL</tt>, <tt>name</tt> points to a zero-terminated string
\param name Attribute name to associate the factory with
\param factory The filter factory
```

<a id="sym-1685431"></a>

## boost::register_filter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 252 · function

```
boost::enable_if_c<is_base_and_derived<filter_factory<typename FactoryT::char_type>,FactoryT>::value>::type boost::register_filter_factory(attribute_name const & name,shared_ptr<FactoryT> const & factory)
```

AST · строки 252–256

```
254 Операция — typedef filter_factory< typename FactoryT::char_type > factory_base;
255 Вызывает register_filter_factory(name, boost::static_pointer_cast< factory_base >(factory))
```

<a id="sym-1685432"></a>

## boost::register_simple_filter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 267 · function

```
void boost::register_simple_filter_factory(attribute_name const & name)
```

AST · строки 267–272

```
269 Объявляет — shared_ptr< filter_factory< CharT > > factory = boost::make_shared< basic_filter_factory< CharT, AttributeValueT > >();
271 Вызывает register_filter_factory(name, factory)
```

<a id="sym-1685433"></a>

## boost::register_simple_filter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 283 · function

```
void boost::register_simple_filter_factory(attribute_name const & name)
```

AST · строки 283–286

```
285 Вызывает register_simple_filter_factory< AttributeValueT, char >(name)
```

<a id="sym-1685434"></a>

## boost::register_simple_filter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 297 · function

```
void boost::register_simple_filter_factory(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword)
```

AST · строки 297–300

```
299 Вызывает register_simple_filter_factory< typename DescriptorT::value_type, CharT >(keyword.get_name())
```

<a id="sym-1685435"></a>

## boost::parse_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 313 · prototype

```
BOOST_LOG_SETUP_API filter boost::parse_filter(const CharT * begin,const CharT * end)
```

Комментарий исходника

```
!
The function parses a filter from the sequence of characters

\pre <tt>begin <= end</tt>, both pointers must not be \c NULL
\param begin Pointer to the first character of the sequence
\param end Pointer to the after-the-last character of the sequence
\return A function object that can be used as a filter.

\b Throws: An <tt>std::exception</tt>-based exception, if a filter cannot be recognized in the character sequence.
```

<a id="sym-1685436"></a>

## boost::parse_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 324 · function

```
filter boost::parse_filter(std::basic_string<CharT,TraitsT,AllocatorT> const & str)
```

AST · строки 324–328

```
326 Объявляет — const CharT* p = str.c_str();
327 Возвращает parse_filter(p, p + str.size())
```

<a id="sym-1685437"></a>

## boost::parse_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/filter_parser.hpp, строка 340 · function

```
filter boost::parse_filter(const CharT * str)
```

AST · строки 340–343

```
342 Возвращает parse_filter(str, str + std::char_traits< CharT >::length(str))
```

<a id="sym-1685438"></a>

## boost::formatter_factory::formatter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/formatter_parser.hpp, строка 63 · function

```
boost::formatter_factory::formatter_factory()
```

Границы Ctags · строки 63–68

```
68 Пустое тело функции.
```

<a id="sym-1685439"></a>

## boost::formatter_factory::create_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/formatter_parser.hpp, строка 76 · prototype

```
formatter_type boost::formatter_factory::create_formatter(attribute_name const & name,args_map const & args)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1685440"></a>

## boost::basic_formatter_factory::create_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/formatter_parser.hpp, строка 106 · function

```
formatter_type boost::basic_formatter_factory::create_formatter(attribute_name const & name,args_map const & args)
```

AST · строки 106–109

```
108 Возвращает formatter_type(expressions::stream << expressions::attr< value_type >(name))
```

<a id="sym-1685441"></a>

## boost::register_formatter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/formatter_parser.hpp, строка 124 · prototype

```
BOOST_LOG_SETUP_API void boost::register_formatter_factory(attribute_name const & attr_name,shared_ptr<formatter_factory<CharT>> const & factory)
```

Комментарий исходника

```
!
\brief The function registers a user-defined formatter factory

The function registers a user-defined formatter factory. The registered factory function will be
called when the formatter parser detects the specified attribute name in the formatter string.

\pre <tt>!!attr_name && !!factory</tt>.

\param attr_name Attribute name
\param factory Pointer to the formatter factory
```

<a id="sym-1685442"></a>

## boost::register_formatter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/formatter_parser.hpp, строка 141 · function

```
boost::enable_if_c<is_base_and_derived<formatter_factory<typename FactoryT::char_type>,FactoryT>::value>::type boost::register_formatter_factory(attribute_name const & attr_name,shared_ptr<FactoryT> const & factory)
```

AST · строки 141–145

```
143 Операция — typedef formatter_factory< typename FactoryT::char_type > factory_base;
144 Вызывает register_formatter_factory(attr_name, boost::static_pointer_cast< factory_base >(factory))
```

<a id="sym-1685443"></a>

## boost::register_simple_formatter_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/formatter_parser.hpp, строка 160 · function

```
void boost::register_simple_formatter_factory(attribute_name const & attr_name)
```

AST · строки 160–165

```
162 Объявляет — shared_ptr< formatter_factory< CharT > > factory = boost::make_shared< basic_formatter_factory< CharT, AttributeValueT > >();
164 Вызывает register_formatter_factory(attr_name, factory)
```

<a id="sym-1685444"></a>

## boost::parse_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/formatter_parser.hpp, строка 178 · prototype

```
BOOST_LOG_SETUP_API basic_formatter<CharT> boost::parse_formatter(const CharT * begin,const CharT * end)
```

Комментарий исходника

```
!
The function parses a formatter from the sequence of characters

\pre <tt>begin <= end</tt>, both pointers must not be NULL
\param begin Pointer to the first character of the sequence
\param end Pointer to the after-the-last character of the sequence
\return The parsed formatter.

\b Throws: An <tt>std::exception</tt>-based exception, if a formatter cannot be recognized in the character sequence.
```

<a id="sym-1685445"></a>

## boost::parse_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/formatter_parser.hpp, строка 189 · function

```
basic_formatter<CharT> boost::parse_formatter(std::basic_string<CharT,TraitsT,AllocatorT> const & str)
```

AST · строки 189–193

```
191 Объявляет — const CharT* p = str.c_str();
192 Возвращает parse_formatter(p, p + str.size())
```

<a id="sym-1685446"></a>

## boost::parse_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/formatter_parser.hpp, строка 205 · function

```
basic_formatter<CharT> boost::parse_formatter(const CharT * str)
```

AST · строки 205–208

```
207 Возвращает parse_formatter(str, str + std::char_traits< CharT >::length(str))
```

<a id="sym-1685447"></a>

## boost::init_from_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/from_settings.hpp, строка 44 · prototype

```
BOOST_LOG_OPEN_NAMESPACE BOOST_LOG_SETUP_API void boost::init_from_settings(basic_settings_section<CharT> const & setts)
```

Комментарий исходника

```
!
The function initializes the logging library from a settings container

\param setts Library settings container

\b Throws: An <tt>std::exception</tt>-based exception if the provided settings are not valid.
```

<a id="sym-1685448"></a>

## boost::sink_factory::sink_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/from_settings.hpp, строка 63 · function

```
boost::sink_factory::sink_factory()
```

Границы Ctags · строки 63–68

```
68 Пустое тело функции.
```

<a id="sym-1685449"></a>

## boost::sink_factory::create_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/from_settings.hpp, строка 75 · prototype

```
shared_ptr<sinks::sink> boost::sink_factory::create_sink(settings_section const & settings)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1685450"></a>

## boost::register_sink_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/from_settings.hpp, строка 95 · prototype

```
BOOST_LOG_SETUP_API void boost::register_sink_factory(const char * sink_name,shared_ptr<sink_factory<CharT>> const & factory)
```

Комментарий исходника

```
!
\brief The function registers a factory for a custom sink

The function registers a factory for a sink. The factory will be called to create sink
instance when the parser discovers the specified sink type in the settings file. The
factory must accept a map of parameters [parameter name -> parameter value] that it
may use to initialize the sink. The factory must return a non-NULL pointer to the
constructed sink instance.

\param sink_name The custom sink name. Must point to a zero-terminated sequence of characters,
                 must not be NULL.
\param factory Pointer to the custom sink factory. Must not be NULL.
```

<a id="sym-1685451"></a>

## boost::register_sink_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/from_settings.hpp, строка 110 · function

```
void boost::register_sink_factory(std::string const & sink_name,shared_ptr<sink_factory<CharT>> const & factory)
```

AST · строки 110–113

```
112 Вызывает register_sink_factory(sink_name.c_str(), factory)
```

<a id="sym-1685452"></a>

## boost::register_sink_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/from_settings.hpp, строка 131 · function

```
boost::enable_if_c<is_base_and_derived<sink_factory<typename FactoryT::char_type>,FactoryT>::value>::type boost::register_sink_factory(const char * sink_name,shared_ptr<FactoryT> const & factory)
```

AST · строки 131–135

```
133 Операция — typedef sink_factory< typename FactoryT::char_type > factory_base;
134 Вызывает register_sink_factory(sink_name, boost::static_pointer_cast< factory_base >(factory))
```

<a id="sym-1685453"></a>

## boost::register_sink_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/from_settings.hpp, строка 152 · function

```
boost::enable_if_c<is_base_and_derived<sink_factory<typename FactoryT::char_type>,FactoryT>::value>::type boost::register_sink_factory(std::string const & sink_name,shared_ptr<FactoryT> const & factory)
```

AST · строки 152–156

```
154 Операция — typedef sink_factory< typename FactoryT::char_type > factory_base;
155 Вызывает register_sink_factory(sink_name.c_str(), boost::static_pointer_cast< factory_base >(factory))
```

<a id="sym-1685454"></a>

## boost::init_from_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/from_stream.hpp, строка 39 · prototype

```
BOOST_LOG_OPEN_NAMESPACE BOOST_LOG_SETUP_API void boost::init_from_stream(std::basic_istream<CharT> & strm)
```

Комментарий исходника

```
!
The function initializes the logging library from a stream containing logging settings

\param strm Stream, that provides library settings

\b Throws: An <tt>std::exception</tt>-based exception if the read data cannot be interpreted as the library settings
```

<a id="sym-1685455"></a>

## boost::basic_settings_section::ref::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 129 · function

```
boost::basic_settings_section::ref::ref(section_type & section,std::string const & section_name)
```

AST · строки 129–133

```
129 Инициализирует — : m_section(section), m_path(section_name)
132 Пустое тело функции.
```

<a id="sym-1685456"></a>

## boost::basic_settings_section::ref::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 134 · function

```
boost::basic_settings_section::ref::ref(section_type & section,const char * section_name)
```

AST · строки 134–138

```
134 Инициализирует — : m_section(section), m_path(section_name)
137 Пустое тело функции.
```

<a id="sym-1685457"></a>

## boost::basic_settings_section::ref::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 140 · function

```
ref & boost::basic_settings_section::ref::operator [] (std::string const & param_name)
```

Границы Ctags · строки 140–144

```
142 Обновляет m_path операцией /= с param_name
143 Возвращает *this
```

<a id="sym-1685458"></a>

## boost::basic_settings_section::ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 146 · function

```
ref & boost::basic_settings_section::ref::operator =(string_type const & value)
```

Границы Ctags · строки 146–151

```
148 Вызывает BOOST_ASSERT(m_section.m_ptree != NULL)
149 Вызывает m_section.m_ptree->put(m_path, value)
150 Возвращает *this
```

<a id="sym-1685459"></a>

## boost::basic_settings_section::ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 154 · function

```
ref & boost::basic_settings_section::ref::operator =(ref<V> const & value)
```

Границы Ctags · строки 154–168

```
156 Вызывает BOOST_ASSERT(m_section.m_ptree != NULL)
157 Объявляет — optional< string_type > val = value.get();
158 Если (!!val)
160   Вызывает m_section.m_ptree->put(m_path, val)
162 Иначе
162   Если (optional< property_tree_type& > node = m_section.m_ptree->get_child_optional(m_path))
164     Вызывает node.put_value(string_type())
167 Возвращает *this
```

<a id="sym-1685460"></a>

## boost::basic_settings_section::ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 171 · function

```
ref & boost::basic_settings_section::ref::operator =(T const & value)
```

Границы Ctags · строки 171–176

```
173 Вызывает BOOST_ASSERT(m_section.m_ptree != NULL)
174 Вызывает m_section.m_ptree->put(m_path, value)
175 Возвращает *this
```

<a id="sym-1685461"></a>

## boost::basic_settings_section::ref::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 185 · function

```
std::string boost::basic_settings_section::ref::get_name() const
```

Возвращает результат m_path.dump без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает m_path.dump()
```

<a id="sym-1685462"></a>

## boost::basic_settings_section::ref::operator optional<string_type>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 190 · function

```
boost::basic_settings_section::ref::operator optional<string_type>() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–193

```
192 Возвращает get()
```

<a id="sym-1685463"></a>

## boost::basic_settings_section::ref::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 195 · function

```
optional<string_type> boost::basic_settings_section::ref::get() const
```

AST · строки 195–201

```
197 Если (m_section.m_ptree)
198   Возвращает m_section.m_ptree->template get_optional< string_type >(m_path)
199 Иначе
200   Возвращает optional< string_type >()
```

<a id="sym-1685464"></a>

## boost::basic_settings_section::ref::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 204 · function

```
optional<T> boost::basic_settings_section::ref::get() const
```

AST · строки 204–210

```
206 Если (m_section.m_ptree)
207   Возвращает m_section.m_ptree->template get_optional< T >(m_path)
208 Иначе
209   Возвращает optional< T >()
```

<a id="sym-1685465"></a>

## boost::basic_settings_section::ref::operator section_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 212 · function

```
boost::basic_settings_section::ref::operator section_type() const
```

Возвращает результат get_section без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 212–215

```
214 Возвращает get_section()
```

<a id="sym-1685466"></a>

## boost::basic_settings_section::ref::get_section

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 217 · function

```
section_type boost::basic_settings_section::ref::get_section() const
```

AST · строки 217–223

```
219 Если (m_section.m_ptree)
220   Возвращает section_type(m_section.m_ptree->get_child_optional(m_path).get_ptr())
221 Иначе
222   Возвращает section_type()
```

<a id="sym-1685467"></a>

## boost::basic_settings_section::ref::or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 228 · function

```
BOOST_LOG_TYPEOF (property_tree_type ().get (typename property_tree_type::path_type (),def_value)) boost::basic_settings_section::ref::or_default(T const & def_value) const
```

AST · строки 228–234

```
230 Если (m_section.m_ptree)
231   Возвращает m_section.m_ptree->get(m_path, def_value)
232 Иначе
233   Возвращает def_value
```

<a id="sym-1685468"></a>

## boost::basic_settings_section::ref::property_tree_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 238 · function

```
boost::basic_settings_section::ref::property_tree_type()
```

Границы Ctags · строки 238–244

```
240 Если (m_section.m_ptree)
241   Возвращает m_section.m_ptree->get(m_path, def_value)
242 Иначе
243   Возвращает def_value
```

<a id="sym-1685469"></a>

## boost::basic_settings_section::ref::or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 248 · function

```
T boost::basic_settings_section::ref::or_default(T const & def_value) const
```

AST · строки 248–254

```
250 Если (m_section.m_ptree)
251   Возвращает m_section.m_ptree->get(m_path, def_value)
252 Иначе
253   Возвращает def_value
```

<a id="sym-1685470"></a>

## boost::basic_settings_section::ref::or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 258 · function

```
boost::enable_if_c<boost::property_tree::detail::is_character<T>::value,std::basic_string<T>>::type boost::basic_settings_section::ref::or_default(const T * def_value) const
```

AST · строки 258–264

```
260 Если (m_section.m_ptree)
261   Возвращает m_section.m_ptree->get(m_path, def_value)
262 Иначе
263   Возвращает def_value
```

<a id="sym-1685471"></a>

## boost::basic_settings_section::ref::or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 266 · function

```
string_type boost::basic_settings_section::ref::or_default(string_type const & def_value) const
```

AST · строки 266–269

```
268 Возвращает get().get_value_or(def_value)
```

<a id="sym-1685472"></a>

## boost::basic_settings_section::ref::or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 270 · function

```
string_type boost::basic_settings_section::ref::or_default(typename string_type::value_type const * def_value) const
```

AST · строки 270–276

```
272 Если (optional< string_type > val = get())
273   Возвращает val.get()
274 Иначе
275   Возвращает def_value
```

<a id="sym-1685473"></a>

## boost::basic_settings_section::iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 300 · function

```
boost::basic_settings_section::iter::iter()
```

AST · строки 300–302

```
302 Инициализирует — : iterator_adaptor_(that.base())
302 Пустое тело функции.
```

<a id="sym-1685474"></a>

## boost::basic_settings_section::iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 303 · function

```
boost::basic_settings_section::iter::iter(base_iterator_type const & it)
```

AST · строки 303–303

```
303 Инициализирует — : iterator_adaptor_(it)
303 Пустое тело функции.
```

<a id="sym-1685475"></a>

## boost::basic_settings_section::iter::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 306 · function

```
std::string const & boost::basic_settings_section::iter::get_name() const
```

Границы Ctags · строки 306–309

```
308 Возвращает this->base()->first
```

<a id="sym-1685476"></a>

## boost::basic_settings_section::iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 312 · function

```
reference boost::basic_settings_section::iter::dereference() const
```

AST · строки 312–315

```
314 Возвращает reference(const_cast< property_tree_type* >(&this->base()->second))
```

<a id="sym-1685477"></a>

## boost::basic_settings_section::basic_settings_section

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 357 · function

```
boost::basic_settings_section::basic_settings_section()
```

Границы Ctags · строки 357–359

```
358 Пустое тело функции.
```

<a id="sym-1685478"></a>

## boost::basic_settings_section::basic_settings_section

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 364 · function

```
boost::basic_settings_section::basic_settings_section(basic_settings_section const & that)
```

AST · строки 364–366

```
364 Инициализирует — : m_ptree(that.m_ptree)
365 Пустое тело функции.
```

<a id="sym-1685479"></a>

## boost::basic_settings_section::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 381 · function

```
iterator boost::basic_settings_section::begin()
```

AST · строки 381–387

```
383 Если (m_ptree)
384   Возвращает iterator(m_ptree->begin())
385 Иначе
386   Возвращает iterator()
```

<a id="sym-1685480"></a>

## boost::basic_settings_section::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 392 · function

```
iterator boost::basic_settings_section::end()
```

AST · строки 392–398

```
394 Если (m_ptree)
395   Возвращает iterator(m_ptree->end())
396 Иначе
397   Возвращает iterator()
```

<a id="sym-1685481"></a>

## boost::basic_settings_section::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 403 · function

```
const_iterator boost::basic_settings_section::begin() const
```

AST · строки 403–409

```
405 Если (m_ptree)
406   Возвращает const_iterator(m_ptree->begin())
407 Иначе
408   Возвращает const_iterator()
```

<a id="sym-1685482"></a>

## boost::basic_settings_section::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 414 · function

```
const_iterator boost::basic_settings_section::end() const
```

AST · строки 414–420

```
416 Если (m_ptree)
417   Возвращает const_iterator(m_ptree->end())
418 Иначе
419   Возвращает const_iterator()
```

<a id="sym-1685483"></a>

## boost::basic_settings_section::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 425 · function

```
reverse_iterator boost::basic_settings_section::rbegin()
```

AST · строки 425–425

```
425 Возвращает reverse_iterator(begin())
```

<a id="sym-1685484"></a>

## boost::basic_settings_section::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 430 · function

```
reverse_iterator boost::basic_settings_section::rend()
```

AST · строки 430–430

```
430 Возвращает reverse_iterator(end())
```

<a id="sym-1685485"></a>

## boost::basic_settings_section::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 435 · function

```
const_reverse_iterator boost::basic_settings_section::rbegin() const
```

AST · строки 435–435

```
435 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1685486"></a>

## boost::basic_settings_section::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 440 · function

```
const_reverse_iterator boost::basic_settings_section::rend() const
```

AST · строки 440–440

```
440 Возвращает const_reverse_iterator(end())
```

<a id="sym-1685487"></a>

## boost::basic_settings_section::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 445 · function

```
bool boost::basic_settings_section::empty() const
```

AST · строки 445–445

```
445 Возвращает m_ptree == NULL || m_ptree->empty()
```

<a id="sym-1685488"></a>

## boost::basic_settings_section::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 454 · function

```
reference boost::basic_settings_section::operator [] (std::string const & section_name)
```

Возвращает результат reference с аргументами *this, section_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–454

```
454 Возвращает reference(*this, section_name)
```

<a id="sym-1685489"></a>

## boost::basic_settings_section::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 462 · function

```
const_reference boost::basic_settings_section::operator [] (std::string const & section_name) const
```

Возвращает результат const_reference с аргументами *this, section_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает const_reference(*this, section_name)
```

<a id="sym-1685490"></a>

## boost::basic_settings_section::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 471 · function

```
reference boost::basic_settings_section::operator [] (const char * section_name)
```

Возвращает результат reference с аргументами *this, section_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает reference(*this, section_name)
```

<a id="sym-1685491"></a>

## boost::basic_settings_section::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 479 · function

```
const_reference boost::basic_settings_section::operator [] (const char * section_name) const
```

Возвращает результат const_reference с аргументами *this, section_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает const_reference(*this, section_name)
```

<a id="sym-1685492"></a>

## boost::basic_settings_section::property_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 484 · function

```
property_tree_type const & boost::basic_settings_section::property_tree() const
```

Границы Ctags · строки 484–484

```
484 Возвращает *m_ptree
```

<a id="sym-1685493"></a>

## boost::basic_settings_section::property_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 488 · function

```
property_tree_type & boost::basic_settings_section::property_tree()
```

Границы Ctags · строки 488–488

```
488 Возвращает *m_ptree
```

<a id="sym-1685494"></a>

## boost::basic_settings_section::has_section

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 495 · function

```
bool boost::basic_settings_section::has_section(string_type const & section_name) const
```

AST · строки 495–498

```
497 Возвращает m_ptree != NULL && !!m_ptree->get_child_optional(section_name)
```

<a id="sym-1685495"></a>

## boost::basic_settings_section::has_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 505 · function

```
bool boost::basic_settings_section::has_parameter(string_type const & section_name,string_type const & param_name) const
```

AST · строки 505–515

```
507 Если (m_ptree)
509   Объявляет — optional< property_tree_type& > section = m_ptree->get_child_optional(section_name);
510   Если (!!section)
511     Возвращает (section->find(param_name) != section->not_found())
514 Возвращает false
```

<a id="sym-1685496"></a>

## boost::basic_settings_section::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 520 · function

```
void boost::basic_settings_section::swap(basic_settings_section & that)
```

AST · строки 520–525

```
522 Объявляет — property_tree_type* const p = m_ptree;
523 Записывает в m_ptree значение that.m_ptree
524 Записывает в that.m_ptree значение p
```

<a id="sym-1685497"></a>

## boost::basic_settings_section::basic_settings_section

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 528 · function

```
boost::basic_settings_section::basic_settings_section(property_tree_type * tree)
```

AST · строки 528–530

```
528 Инициализирует — : m_ptree(tree)
529 Пустое тело функции.
```

<a id="sym-1685498"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 534 · function

```
void boost::swap(basic_settings_section<CharT> & left,basic_settings_section<CharT> & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 534–537

```
536 Вызывает left.swap(right)
```

<a id="sym-1685499"></a>

## boost::basic_settings::basic_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 572 · function

```
boost::basic_settings::basic_settings()
```

AST · строки 572–574

```
572 Инициализирует — : section(new property_tree_type())
573 Пустое тело функции.
```

<a id="sym-1685500"></a>

## boost::basic_settings::basic_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 579 · function

```
boost::basic_settings::basic_settings(basic_settings const & that)
```

AST · строки 579–582

```
579 Инициализирует — : section(that.m_ptree ? new property_tree_type(*that.m_ptree) : static_cast< property_tree_type* >(NULL))
581 Пустое тело функции.
```

<a id="sym-1685501"></a>

## boost::basic_settings::basic_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 587 · function

```
boost::basic_settings::basic_settings(BOOST_RV_REF (this_type)that)
```

Передаёт управление this->swap с аргументами that. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 587–590

```
589 Вызывает this->swap(that)
```

<a id="sym-1685502"></a>

## boost::basic_settings::basic_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 594 · function

```
boost::basic_settings::basic_settings(property_tree_type const & tree)
```

AST · строки 594–596

```
594 Инициализирует — : section(new property_tree_type(tree))
595 Пустое тело функции.
```

<a id="sym-1685503"></a>

## boost::basic_settings::~basic_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 601 · function

```
boost::basic_settings::~basic_settings()
```

AST · строки 601–604

```
603 Операция — delete this->m_ptree
```

<a id="sym-1685504"></a>

## boost::basic_settings::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 609 · function

```
basic_settings & boost::basic_settings::operator =(BOOST_COPY_ASSIGN_REF (basic_settings)that)
```

Границы Ctags · строки 609–617

```
611 Если (this != &that)
613   Объявляет — basic_settings tmp = that;
614   Вызывает this->swap(tmp)
616 Возвращает *this
```

<a id="sym-1685505"></a>

## boost::basic_settings::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings.hpp, строка 621 · function

```
basic_settings & boost::basic_settings::operator =(BOOST_RV_REF (basic_settings)that)
```

Границы Ctags · строки 621–625

```
623 Вызывает this->swap(that)
624 Возвращает *this
```

<a id="sym-1685506"></a>

## boost::parse_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/setup/settings_parser.hpp, строка 39 · prototype

```
BOOST_LOG_OPEN_NAMESPACE BOOST_LOG_SETUP_API basic_settings<CharT> boost::parse_settings(std::basic_istream<CharT> & strm)
```

Комментарий исходника

```
!
The function parses library settings from an input stream

\param strm Stream, that provides library settings

\b Throws: An <tt>std::exception</tt>-based exception if the read data cannot be interpreted as the library settings
```

<a id="sym-1685507"></a>

## boost::basic_string_literal::basic_string_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 89 · function

```
BOOST_CONSTEXPR boost::basic_string_literal::basic_string_literal()
```

Границы Ctags · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1685508"></a>

## boost::basic_string_literal::basic_string_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 98 · function

```
BOOST_CONSTEXPR boost::basic_string_literal::basic_string_literal(T (& p)[LenV],typename boost::enable_if_c<is_same<T,const value_type>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

Границы Ctags · строки 98–105

```
104 Пустое тело функции.
```

<a id="sym-1685509"></a>

## boost::basic_string_literal::basic_string_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 113 · function

```
BOOST_CONSTEXPR boost::basic_string_literal::basic_string_literal(basic_string_literal const & that)
```

Границы Ctags · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1685510"></a>

## boost::basic_string_literal::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 121 · function

```
BOOST_CXX14_CONSTEXPR this_type & boost::basic_string_literal::operator =(this_type const & that)
```

Возвращает результат assign с аргументами that. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–124

```
123 Возвращает assign(that)
```

<a id="sym-1685511"></a>

## boost::basic_string_literal::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 141 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<is_same<T,const value_type>::value,this_type &>::type boost::basic_string_literal::operator =(T (& p)[LenV])
```

Возвращает результат assign с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает assign(p)
```

<a id="sym-1685512"></a>

## boost::basic_string_literal::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 152 · function

```
bool boost::basic_string_literal::operator ==(this_type const & that) const
```

AST · строки 152–155

```
154 Возвращает (compare_internal(m_pStart, m_Len, that.m_pStart, that.m_Len) == 0)
```

<a id="sym-1685513"></a>

## boost::basic_string_literal::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 162 · function

```
bool boost::basic_string_literal::operator ==(const_pointer str) const
```

AST · строки 162–165

```
164 Возвращает (compare_internal(m_pStart, m_Len, str, traits_type::length(str)) == 0)
```

<a id="sym-1685514"></a>

## boost::basic_string_literal::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 172 · function

```
bool boost::basic_string_literal::operator ==(string_type const & that) const
```

AST · строки 172–175

```
174 Возвращает (compare_internal(m_pStart, m_Len, that.c_str(), that.size()) == 0)
```

<a id="sym-1685515"></a>

## boost::basic_string_literal::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 183 · function

```
bool boost::basic_string_literal::operator !=(this_type const & that) const
```

AST · строки 183–186

```
185 Возвращает (compare_internal(m_pStart, m_Len, that.m_pStart, that.m_Len) != 0)
```

<a id="sym-1685516"></a>

## boost::basic_string_literal::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 193 · function

```
bool boost::basic_string_literal::operator !=(const_pointer str) const
```

AST · строки 193–196

```
195 Возвращает (compare_internal(m_pStart, m_Len, str, traits_type::length(str)) != 0)
```

<a id="sym-1685517"></a>

## boost::basic_string_literal::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 203 · function

```
bool boost::basic_string_literal::operator !=(string_type const & that) const
```

AST · строки 203–206

```
205 Возвращает (compare_internal(m_pStart, m_Len, that.c_str(), that.size()) != 0)
```

<a id="sym-1685518"></a>

## boost::basic_string_literal::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 214 · function

```
bool boost::basic_string_literal::operator <(this_type const & that) const
```

AST · строки 214–217

```
216 Возвращает (compare_internal(m_pStart, m_Len, that.m_pStart, that.m_Len) < 0)
```

<a id="sym-1685519"></a>

## boost::basic_string_literal::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 224 · function

```
bool boost::basic_string_literal::operator <(const_pointer str) const
```

AST · строки 224–227

```
226 Возвращает (compare_internal(m_pStart, m_Len, str, traits_type::length(str)) < 0)
```

<a id="sym-1685520"></a>

## boost::basic_string_literal::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 234 · function

```
bool boost::basic_string_literal::operator <(string_type const & that) const
```

AST · строки 234–237

```
236 Возвращает (compare_internal(m_pStart, m_Len, that.c_str(), that.size()) < 0)
```

<a id="sym-1685521"></a>

## boost::basic_string_literal::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 245 · function

```
bool boost::basic_string_literal::operator <=(this_type const & that) const
```

AST · строки 245–248

```
247 Возвращает (compare_internal(m_pStart, m_Len, that.m_pStart, that.m_Len) <= 0)
```

<a id="sym-1685522"></a>

## boost::basic_string_literal::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 255 · function

```
bool boost::basic_string_literal::operator <=(const_pointer str) const
```

AST · строки 255–258

```
257 Возвращает (compare_internal(m_pStart, m_Len, str, traits_type::length(str)) <= 0)
```

<a id="sym-1685523"></a>

## boost::basic_string_literal::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 265 · function

```
bool boost::basic_string_literal::operator <=(string_type const & that) const
```

AST · строки 265–268

```
267 Возвращает (compare_internal(m_pStart, m_Len, that.c_str(), that.size()) <= 0)
```

<a id="sym-1685524"></a>

## boost::basic_string_literal::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 276 · function

```
bool boost::basic_string_literal::operator >(this_type const & that) const
```

AST · строки 276–279

```
278 Возвращает (compare_internal(m_pStart, m_Len, that.m_pStart, that.m_Len) > 0)
```

<a id="sym-1685525"></a>

## boost::basic_string_literal::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 286 · function

```
bool boost::basic_string_literal::operator >(const_pointer str) const
```

AST · строки 286–289

```
288 Возвращает (compare_internal(m_pStart, m_Len, str, traits_type::length(str)) > 0)
```

<a id="sym-1685526"></a>

## boost::basic_string_literal::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 296 · function

```
bool boost::basic_string_literal::operator >(string_type const & that) const
```

AST · строки 296–299

```
298 Возвращает (compare_internal(m_pStart, m_Len, that.c_str(), that.size()) > 0)
```

<a id="sym-1685527"></a>

## boost::basic_string_literal::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 307 · function

```
bool boost::basic_string_literal::operator >=(this_type const & that) const
```

AST · строки 307–310

```
309 Возвращает (compare_internal(m_pStart, m_Len, that.m_pStart, that.m_Len) >= 0)
```

<a id="sym-1685528"></a>

## boost::basic_string_literal::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 317 · function

```
bool boost::basic_string_literal::operator >=(const_pointer str) const
```

AST · строки 317–320

```
319 Возвращает (compare_internal(m_pStart, m_Len, str, traits_type::length(str)) >= 0)
```

<a id="sym-1685529"></a>

## boost::basic_string_literal::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 327 · function

```
bool boost::basic_string_literal::operator >=(string_type const & that) const
```

AST · строки 327–330

```
329 Возвращает (compare_internal(m_pStart, m_Len, that.c_str(), that.size()) >= 0)
```

<a id="sym-1685530"></a>

## boost::basic_string_literal::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 339 · function

```
BOOST_CONSTEXPR const_reference boost::basic_string_literal::operator [] (size_type i) const
```

Возвращает результат индексирования m_pStart значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_pStart.

AST · строки 339–342

```
341 Возвращает m_pStart[i]
```

<a id="sym-1685531"></a>

## boost::basic_string_literal::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 351 · function

```
const_reference boost::basic_string_literal::at(size_type i) const
```

AST · строки 351–356

```
353 Если (BOOST_UNLIKELY(i >= m_Len))
354   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("basic_string_literal::at: the index value is out of range"))
355 Возвращает m_pStart[i]
```

<a id="sym-1685532"></a>

## boost::basic_string_literal::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 361 · function

```
BOOST_CONSTEXPR const_pointer boost::basic_string_literal::c_str() const
```

AST · строки 361–361

```
361 Возвращает m_pStart
```

<a id="sym-1685533"></a>

## boost::basic_string_literal::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 365 · function

```
BOOST_CONSTEXPR const_pointer boost::basic_string_literal::data() const
```

AST · строки 365–365

```
365 Возвращает m_pStart
```

<a id="sym-1685534"></a>

## boost::basic_string_literal::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 369 · function

```
BOOST_CONSTEXPR size_type boost::basic_string_literal::size() const
```

Границы Ctags · строки 369–369

```
369 Возвращает m_Len
```

<a id="sym-1685535"></a>

## boost::basic_string_literal::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 373 · function

```
BOOST_CONSTEXPR size_type boost::basic_string_literal::length() const
```

Границы Ctags · строки 373–373

```
373 Возвращает m_Len
```

<a id="sym-1685536"></a>

## boost::basic_string_literal::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 378 · function

```
BOOST_CONSTEXPR bool boost::basic_string_literal::empty() const
```

Границы Ctags · строки 378–381

```
380 Возвращает (m_Len == 0)
```

<a id="sym-1685537"></a>

## boost::basic_string_literal::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 386 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_literal::begin() const
```

AST · строки 386–386

```
386 Возвращает m_pStart
```

<a id="sym-1685538"></a>

## boost::basic_string_literal::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 390 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_literal::end() const
```

AST · строки 390–390

```
390 Возвращает m_pStart + m_Len
```

<a id="sym-1685539"></a>

## boost::basic_string_literal::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 394 · function

```
const_reverse_iterator boost::basic_string_literal::rbegin() const
```

AST · строки 394–394

```
394 Возвращает const_reverse_iterator(end())
```

<a id="sym-1685540"></a>

## boost::basic_string_literal::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 398 · function

```
const_reverse_iterator boost::basic_string_literal::rend() const
```

Границы Ctags · строки 398–398

```
398 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1685541"></a>

## boost::basic_string_literal::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 403 · function

```
string_type boost::basic_string_literal::str() const
```

Возвращает результат string_type с аргументами m_pStart, m_Len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает string_type(m_pStart, m_Len)
```

<a id="sym-1685542"></a>

## boost::basic_string_literal::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 413 · function

```
BOOST_CXX14_CONSTEXPR void boost::basic_string_literal::clear()
```

Границы Ctags · строки 413–417

```
415 Записывает в m_pStart значение g_EmptyString
416 Записывает в m_Len значение 0
```

<a id="sym-1685543"></a>

## boost::basic_string_literal::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 421 · function

```
BOOST_CXX14_CONSTEXPR void boost::basic_string_literal::swap(this_type & that)
```

Границы Ctags · строки 421–430

```
423 Объявляет — const_pointer p = m_pStart;
424 Записывает в m_pStart значение that.m_pStart
425 Записывает в that.m_pStart значение p
427 Объявляет — size_type l = m_Len;
428 Записывает в m_Len значение that.m_Len
429 Записывает в that.m_Len значение l
```

<a id="sym-1685544"></a>

## boost::basic_string_literal::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 438 · function

```
BOOST_CXX14_CONSTEXPR this_type & boost::basic_string_literal::assign(this_type const & that)
```

Границы Ctags · строки 438–443

```
440 Записывает в m_pStart значение that.m_pStart
441 Записывает в m_Len значение that.m_Len
442 Возвращает *this
```

<a id="sym-1685545"></a>

## boost::basic_string_literal::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 460 · function

```
BOOST_CXX14_CONSTEXPR typename boost::enable_if_c<is_same<T,const value_type>::value,this_type &>::type boost::basic_string_literal::assign(T (& p)[LenV])
```

Границы Ctags · строки 460–465

```
462 Записывает в m_pStart значение p
463 Записывает в m_Len значение LenV - 1
464 Возвращает *this
```

<a id="sym-1685546"></a>

## boost::basic_string_literal::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 479 · function

```
size_type boost::basic_string_literal::copy(value_type * str,size_type n,size_type pos=0) const
```

AST · строки 479–489

```
481 Если (BOOST_UNLIKELY(pos > m_Len))
482   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("basic_string_literal::copy: the position is out of range"))
484 Объявляет — size_type len = m_Len - pos;
485 Если (len > n)
486   Записывает в len значение n
487 Вызывает traits_type::copy(str, m_pStart + pos, len)
488 Возвращает len
```

<a id="sym-1685547"></a>

## boost::basic_string_literal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 504 · function

```
int boost::basic_string_literal::compare(size_type pos,size_type n,const_pointer str,size_type len) const
```

AST · строки 504–515

```
506 Если (BOOST_UNLIKELY(pos > m_Len))
507   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("basic_string_literal::compare: the position is out of range"))
509 Объявляет — size_type compare_size = m_Len - pos;
510 Если (compare_size > len)
511   Записывает в compare_size значение len
512 Если (compare_size > n)
513   Записывает в compare_size значение n
514 Возвращает compare_internal(m_pStart + pos, compare_size, str, compare_size)
```

<a id="sym-1685548"></a>

## boost::basic_string_literal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 528 · function

```
int boost::basic_string_literal::compare(size_type pos,size_type n,const_pointer str) const
```

AST · строки 528–531

```
530 Возвращает compare(pos, n, str, traits_type::length(str))
```

<a id="sym-1685549"></a>

## boost::basic_string_literal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 544 · function

```
int boost::basic_string_literal::compare(size_type pos,size_type n,this_type const & that) const
```

AST · строки 544–547

```
546 Возвращает compare(pos, n, that.c_str(), that.size())
```

<a id="sym-1685550"></a>

## boost::basic_string_literal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 556 · function

```
int boost::basic_string_literal::compare(const_pointer str,size_type len) const
```

Возвращает результат compare с аргументами 0, m_Len, str, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает compare(0, m_Len, str, len)
```

<a id="sym-1685551"></a>

## boost::basic_string_literal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 567 · function

```
int boost::basic_string_literal::compare(const_pointer str) const
```

AST · строки 567–570

```
569 Возвращает compare(0, m_Len, str, traits_type::length(str))
```

<a id="sym-1685552"></a>

## boost::basic_string_literal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 578 · function

```
int boost::basic_string_literal::compare(this_type const & that) const
```

AST · строки 578–581

```
580 Возвращает compare(0, m_Len, that.c_str(), that.size())
```

<a id="sym-1685553"></a>

## boost::basic_string_literal::compare_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 586 · function

```
int boost::basic_string_literal::compare_internal(const_pointer pLeft,size_type LeftLen,const_pointer pRight,size_type RightLen)
```

AST · строки 586–595

```
588 Если (pLeft != pRight)
590   Объявляет — const int result = traits_type::compare(pLeft, pRight, (LeftLen < RightLen ? LeftLen : RightLen));
591   Если (result != 0)
592     Возвращает result
594 Возвращает LeftLen < RightLen ? -1 : (LeftLen > RightLen ? 1 : 0)
```

<a id="sym-1685554"></a>

## boost::aux::insert_fill_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 612 · function

```
void boost::aux::insert_fill_chars(std::basic_ostream<CharT,TraitsT> & strm,std::size_t n)
```

AST · строки 612–623

```
614 Операция — enum { chunk_size = 8 }
615 Объявляет — CharT fill_chars[chunk_size];
616 Объявляет — const CharT filler = strm.fill();
617 Цикл — for (unsigned int i = 0; i < chunk_size; ++i)
618   Записывает в fill_chars[i] значение filler
619 Цикл — for (; n >= chunk_size && strm.good(); n -= chunk_size)
620   Вызывает strm.write(fill_chars, static_cast< std::size_t >(chunk_size))
621 Если (n > 0 && strm.good())
622   Вызывает strm.write(fill_chars, n)
```

<a id="sym-1685555"></a>

## boost::aux::insert_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 626 · function

```
void boost::aux::insert_aligned(std::basic_ostream<CharT,TraitsT> & strm,const CharT * p,std::size_t size)
```

AST · строки 626–642

```
628 Объявляет — const std::size_t alignment_size = static_cast< std::size_t >(strm.width()) - size;
629 Объявляет — const bool align_left = (strm.flags() & std::basic_ostream< CharT, TraitsT >::adjustfield) == std::basic_ostream< CharT, TraitsT >::left;
630 Если (align_left)
632   Вызывает strm.write(p, size)
633   Если (strm.good())
634     Вызывает aux::insert_fill_chars(strm, alignment_size)
636 Иначе
638   Вызывает aux::insert_fill_chars(strm, alignment_size)
639   Если (strm.good())
640     Вызывает strm.write(p, size)
```

<a id="sym-1685556"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 648 · function

```
std::basic_ostream<CharT,StrmTraitsT> & boost::operator <<(std::basic_ostream<CharT,StrmTraitsT> & strm,basic_string_literal<CharT,LitTraitsT> const & lit)
```

Границы Ctags · строки 648–662

```
651 Если (strm.good())
653   Объявляет — const std::size_t size = lit.size();
654   Объявляет — const std::size_t w = static_cast< std::size_t >(strm.width());
655   Если (w <= size)
656     Вызывает strm.write(lit.c_str(), static_cast< std::streamsize >(size))
657   Иначе
658     Вызывает aux::insert_aligned(strm, lit.c_str(), lit.size())
659   Вызывает strm.width(0)
661 Возвращает strm
```

<a id="sym-1685557"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 666 · function

```
BOOST_CXX14_CONSTEXPR void boost::swap(basic_string_literal<CharT,TraitsT> & left,basic_string_literal<CharT,TraitsT> & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 666–669

```
668 Вызывает left.swap(right)
```

<a id="sym-1685558"></a>

## boost::str_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 683 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<is_same<T,const char>::value,string_literal>::type boost::str_literal(T (& p)[LenV])
```

Возвращает результат string_literal с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 683–686

```
685 Возвращает string_literal(p)
```

<a id="sym-1685559"></a>

## boost::str_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/string_literal.hpp, строка 697 · function

```
BOOST_CONSTEXPR typename boost::enable_if_c<is_same<T,const wchar_t>::value,wstring_literal>::type boost::str_literal(T (& p)[LenV])
```

Возвращает результат wstring_literal с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 697–700

```
699 Возвращает wstring_literal(p)
```

<a id="sym-1685560"></a>

## boost::dynamic_type_dispatcher::callback_impl::callback_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/dynamic_type_dispatcher.hpp, строка 62 · function

```
boost::dynamic_type_dispatcher::callback_impl::callback_impl(VisitorT const & visitor)
```

AST · строки 62–75

```
62 Инициализирует — : m_Visitor(visitor)
64 Записывает в this->m_pVisitor значение (void*)boost::addressof(m_Visitor)
65 Операция — typedef void (*trampoline_t)(void*, T const&);
66 Операция — static_assert(sizeof(trampoline_t) == sizeof(void*), "Boost.Log: Unsupported platform, the size of a function pointer differs from the size of a pointer");
67 Объявляет — union { void* as_pvoid; trampoline_t as_trampoline; } caster;
73 Записывает в caster.as_trampoline значение (trampoline_t)&callback_base::trampoline< VisitorT, T >
74 Записывает в this->m_pTrampoline значение caster.as_pvoid
```

<a id="sym-1685561"></a>

## boost::dynamic_type_dispatcher::dynamic_type_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/dynamic_type_dispatcher.hpp, строка 87 · function

```
boost::dynamic_type_dispatcher::dynamic_type_dispatcher()
```

AST · строки 87–89

```
87 Инициализирует — : type_dispatcher(&dynamic_type_dispatcher::get_callback)
88 Пустое тело функции.
```

<a id="sym-1685562"></a>

## boost::dynamic_type_dispatcher::dynamic_type_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/dynamic_type_dispatcher.hpp, строка 94 · function

```
boost::dynamic_type_dispatcher::dynamic_type_dispatcher(dynamic_type_dispatcher const & that)
```

AST · строки 94–98

```
94 Инициализирует — : type_dispatcher(static_cast< type_dispatcher const& >(that)), m_DispatchingMap(that.m_DispatchingMap)
97 Пустое тело функции.
```

<a id="sym-1685563"></a>

## boost::dynamic_type_dispatcher::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/dynamic_type_dispatcher.hpp, строка 103 · function

```
dynamic_type_dispatcher & boost::dynamic_type_dispatcher::operator =(dynamic_type_dispatcher const & that)
```

Границы Ctags · строки 103–107

```
105 Записывает в m_DispatchingMap значение that.m_DispatchingMap
106 Возвращает *this
```

<a id="sym-1685564"></a>

## boost::dynamic_type_dispatcher::register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/dynamic_type_dispatcher.hpp, строка 115 · function

```
void boost::dynamic_type_dispatcher::register_type(VisitorT const & visitor)
```

AST · строки 115–122

```
117 Объявляет — boost::shared_ptr< callback_base > p( boost::make_shared< callback_impl< T, VisitorT > >(boost::cref(visitor)));
120 Объявляет — typeindex::type_index wrapper(typeindex::type_id< T >());
121 Вызывает m_DispatchingMap[wrapper].swap(p)
```

<a id="sym-1685565"></a>

## boost::dynamic_type_dispatcher::registered_types_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/dynamic_type_dispatcher.hpp, строка 127 · function

```
dispatching_map::size_type boost::dynamic_type_dispatcher::registered_types_count() const
```

Возвращает результат m_DispatchingMap.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает m_DispatchingMap.size()
```

<a id="sym-1685566"></a>

## boost::dynamic_type_dispatcher::get_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/dynamic_type_dispatcher.hpp, строка 134 · function

```
callback_base boost::dynamic_type_dispatcher::get_callback(type_dispatcher * p,typeindex::type_index type)
```

AST · строки 134–142

```
136 Объявляет — dynamic_type_dispatcher* const self = static_cast< dynamic_type_dispatcher* >(p);
137 Объявляет — dispatching_map::iterator it = self->m_DispatchingMap.find(type);
138 Если (it != self->m_DispatchingMap.end())
139   Возвращает *it->second
140 Иначе
141   Возвращает callback_base()
```

<a id="sym-1685567"></a>

## boost::aux::dispatching_map_order::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 51 · function

```
result_type boost::aux::dispatching_map_order::operator () (first_argument_type const & left,second_argument_type const & right) const
```

AST · строки 51–54

```
53 Возвращает (left.first < right.first)
```

<a id="sym-1685568"></a>

## boost::aux::dispatching_map_initializer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 62 · function

```
BOOST_FORCEINLINE void boost::aux::dispatching_map_initializer::init(IteratorT *,IteratorT *,std::pair<typeindex::type_index,void * > *)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1685569"></a>

## boost::aux::dispatching_map_initializer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 67 · function

```
BOOST_FORCEINLINE void boost::aux::dispatching_map_initializer::init(BeginIteratorT *,EndIteratorT * end,std::pair<typeindex::type_index,void * > * p)
```

AST · строки 67–74

```
69 Операция — typedef typename mpl::deref< BeginIteratorT >::type type;
70 Вызывает do_init(static_cast< type* >(0), p)
72 Операция — typedef typename mpl::next< BeginIteratorT >::type next_iterator_type;
73 Вызывает init(static_cast< next_iterator_type* >(0), end, p + 1)
```

<a id="sym-1685570"></a>

## boost::aux::dispatching_map_initializer::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 78 · function

```
BOOST_FORCEINLINE void boost::aux::dispatching_map_initializer::do_init(T *,std::pair<typeindex::type_index,void * > * p)
```

AST · строки 78–92

```
80 Записывает в p->first значение typeindex::type_id< T >()
82 Операция — typedef void (*trampoline_t)(void*, T const&);
83 Операция — static_assert(sizeof(trampoline_t) == sizeof(void*), "Boost.Log: Unsupported platform, the size of a function pointer differs from the size of a pointer");
84 Объявляет — union { void* as_pvoid; trampoline_t as_trampoline; } caster;
90 Записывает в caster.as_trampoline значение (trampoline_t)&type_dispatcher::callback_base::trampoline< VisitorT, T >
91 Записывает в p->second значение caster.as_pvoid
```

<a id="sym-1685571"></a>

## boost::aux::type_sequence_dispatcher_base::type_sequence_dispatcher_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 113 · function

```
boost::aux::type_sequence_dispatcher_base::type_sequence_dispatcher_base(const dispatching_map_element_type * disp_map,std::size_t disp_map_size,void * visitor)
```

AST · строки 113–119

```
113 Инициализирует — : type_dispatcher(&type_sequence_dispatcher_base::get_callback), m_dispatching_map_begin(disp_map), m_dispatching_map_size(disp_map_size), m_visitor(visitor)
118 Пустое тело функции.
```

<a id="sym-1685572"></a>

## boost::aux::type_sequence_dispatcher_base::get_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 123 · function

```
callback_base boost::aux::type_sequence_dispatcher_base::get_callback(type_dispatcher * p,typeindex::type_index type)
```

AST · строки 123–140

```
125 Объявляет — type_sequence_dispatcher_base* const self = static_cast< type_sequence_dispatcher_base* >(p);
126 Объявляет — const dispatching_map_element_type* begin = self->m_dispatching_map_begin;
127 Объявляет — const dispatching_map_element_type* end = begin + self->m_dispatching_map_size;
128 Объявляет — const dispatching_map_element_type* it = std::lower_bound ( begin, end, dispatching_map_element_type(type, (void*)0), dispatching_map_order() );
136 Если (it != end && it->first == type)
137   Возвращает callback_base(self->m_visitor, it->second)
138 Иначе
139   Возвращает callback_base()
```

<a id="sym-1685573"></a>

## boost::aux::type_sequence_dispatcher::type_sequence_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 165 · function

```
boost::aux::type_sequence_dispatcher::type_sequence_dispatcher(VisitorT & visitor)
```

AST · строки 165–168

```
165 Инициализирует — : type_sequence_dispatcher_base(get_dispatching_map< VisitorT >(), dispatching_map_size, (void*)boost::addressof(visitor))
167 Пустое тело функции.
```

<a id="sym-1685574"></a>

## boost::aux::type_sequence_dispatcher::get_dispatching_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 173 · function

```
const dispatching_map_element_type * boost::aux::type_sequence_dispatcher::get_dispatching_map()
```

AST · строки 173–193

```
175 Объявляет — static const dispatching_map_element_type* pinstance = NULL;
177 Вложенное определение — BOOST_LOG_ONCE_BLOCK()
192 Возвращает pinstance
```

<a id="sym-1685575"></a>

## boost::aux::single_type_dispatcher_base::single_type_dispatcher_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 212 · function

```
boost::aux::single_type_dispatcher_base::single_type_dispatcher_base(typeindex::type_index type,callback_base const & cb)
```

AST · строки 212–217

```
212 Инициализирует — : type_dispatcher(&single_type_dispatcher_base::get_callback), m_type(type), m_callback(cb)
216 Пустое тело функции.
```

<a id="sym-1685576"></a>

## boost::aux::single_type_dispatcher_base::get_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 221 · function

```
callback_base boost::aux::single_type_dispatcher_base::get_callback(type_dispatcher * p,typeindex::type_index type)
```

AST · строки 221–228

```
223 Объявляет — single_type_dispatcher_base* const self = static_cast< single_type_dispatcher_base* >(p);
224 Если (type == self->m_type)
225   Возвращает self->m_callback
226 Иначе
227   Возвращает callback_base()
```

<a id="sym-1685577"></a>

## boost::aux::single_type_dispatcher::single_type_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 246 · function

```
boost::aux::single_type_dispatcher::single_type_dispatcher(VisitorT & visitor)
```

AST · строки 246–249

```
246 Инициализирует — : single_type_dispatcher_base(typeindex::type_id< T >(), callback_base((void*)boost::addressof(visitor), (trampoline_t)&callback_base::trampoline< VisitorT, T >))
248 Пустое тело функции.
```

<a id="sym-1685578"></a>

## boost::static_type_dispatcher::static_type_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/static_type_dispatcher.hpp, строка 299 · function

```
boost::static_type_dispatcher::static_type_dispatcher(ReceiverT & receiver)
```

AST · строки 299–302

```
299 Инициализирует — : base_type(receiver)
301 Пустое тело функции.
```

<a id="sym-1685579"></a>

## boost::type_dispatcher::callback_base::callback_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/type_dispatcher.hpp, строка 51 · function

```
boost::type_dispatcher::callback_base::callback_base(void * visitor=0,void * tramp=0)
```

AST · строки 51–55

```
51 Инициализирует — : m_pVisitor(visitor), m_pTrampoline(tramp)
54 Пустое тело функции.
```

<a id="sym-1685580"></a>

## boost::type_dispatcher::callback_base::callback_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/type_dispatcher.hpp, строка 57 · function

```
boost::type_dispatcher::callback_base::callback_base(void * visitor,void (* tramp)(void *,ValueT const &))
```

AST · строки 57–70

```
57 Инициализирует — : m_pVisitor(visitor)
60 Операция — typedef void (*trampoline_t)(void*, ValueT const&);
61 Операция — static_assert(sizeof(trampoline_t) == sizeof(void*), "Boost.Log: Unsupported platform, the size of a function pointer differs from the size of a pointer");
62 Объявляет — union { void* as_pvoid; trampoline_t as_trampoline; } caster;
68 Записывает в caster.as_trampoline значение tramp
69 Записывает в m_pTrampoline значение caster.as_pvoid
```

<a id="sym-1685581"></a>

## boost::type_dispatcher::callback_base::trampoline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/type_dispatcher.hpp, строка 73 · function

```
void boost::type_dispatcher::callback_base::trampoline(void * visitor,T const & value)
```

AST · строки 73–76

```
75 Вызывает (*static_cast< VisitorT* >(visitor))(value)
```

<a id="sym-1685582"></a>

## boost::type_dispatcher::callback::callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/type_dispatcher.hpp, строка 93 · function

```
boost::type_dispatcher::callback::callback()
```

Границы Ctags · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-1685583"></a>

## boost::type_dispatcher::callback::callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/type_dispatcher.hpp, строка 96 · function

```
boost::type_dispatcher::callback::callback(callback_base const & base)
```

AST · строки 96–98

```
96 Инициализирует — : callback_base(base)
97 Пустое тело функции.
```

<a id="sym-1685584"></a>

## boost::type_dispatcher::callback::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/type_dispatcher.hpp, строка 100 · function

```
void boost::type_dispatcher::callback::operator () (T const & value) const
```

AST · строки 100–111

```
102 Операция — static_assert(sizeof(trampoline_t) == sizeof(void*), "Boost.Log: Unsupported platform, the size of a function pointer differs from the size of a pointer");
103 Объявляет — union { void* as_pvoid; trampoline_t as_trampoline; } caster;
109 Записывает в caster.as_pvoid значение this->m_pTrampoline
110 Вызывает (caster.as_trampoline)(this->m_pVisitor, value)
```

<a id="sym-1685585"></a>

## boost::type_dispatcher::type_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/type_dispatcher.hpp, строка 159 · function

```
boost::type_dispatcher::type_dispatcher(get_callback_impl_type get_callback_impl)
```

AST · строки 159–161

```
159 Инициализирует — : m_get_callback_impl(get_callback_impl)
160 Пустое тело функции.
```

<a id="sym-1685586"></a>

## boost::type_dispatcher::get_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/type_dispatch/type_dispatcher.hpp, строка 175 · function

```
callback<T> boost::type_dispatcher::get_callback()
```

AST · строки 175–178

```
177 Возвращает callback< T >((this->m_get_callback_impl)(this, typeindex::type_id< T >()))
```

<a id="sym-1685587"></a>

## boost::aux::no_unused_warnings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/unused_variable.hpp, строка 38 · function

```
BOOST_FORCEINLINE void boost::aux::no_unused_warnings(T const &)
```

Границы Ctags · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1685588"></a>

## boost::aux::vistation_invoker::vistation_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 65 · function

```
boost::aux::vistation_invoker::vistation_invoker(VisitableT & visitable,result_type const & def_val)
```

AST · строки 65–67

```
65 Инициализирует — : m_visitable(visitable), m_def_val(def_val)
66 Пустое тело функции.
```

<a id="sym-1685589"></a>

## boost::aux::vistation_invoker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 70 · function

```
result_type boost::aux::vistation_invoker::operator () (ArgT const & arg) const
```

AST · строки 70–73

```
72 Возвращает m_visitable.apply_visitor_or_default(binder1st< FunT, ArgT const& >(FunT(), arg), m_def_val)
```

<a id="sym-1685590"></a>

## boost::aux::singular_ref_compatibility_traits::is_compatible::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 86 · prototype

```
boost::aux::singular_ref_compatibility_traits::is_compatible::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1685591"></a>

## boost::aux::singular_ref_compatibility_traits::is_compatible::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 91 · prototype

```
boost::aux::singular_ref_compatibility_traits::is_compatible::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1685592"></a>

## boost::aux::singular_ref::singular_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 115 · function

```
BOOST_CONSTEXPR boost::aux::singular_ref::singular_ref()
```

Границы Ctags · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-1685593"></a>

## boost::aux::singular_ref::singular_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 120 · function

```
boost::aux::singular_ref::singular_ref(const value_type * p)
```

AST · строки 120–122

```
120 Инициализирует — : m_ptr(p)
121 Пустое тело функции.
```

<a id="sym-1685594"></a>

## boost::aux::singular_ref::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 126 · function

```
const value_type * boost::aux::singular_ref::operator ->() const
```

AST · строки 126–130

```
128 Вызывает BOOST_ASSERT(m_ptr != NULL)
129 Возвращает m_ptr
```

<a id="sym-1685595"></a>

## boost::aux::singular_ref::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 133 · function

```
const value_type * boost::aux::singular_ref::get_ptr() const
```

AST · строки 133–136

```
135 Возвращает m_ptr
```

<a id="sym-1685596"></a>

## boost::aux::singular_ref::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 140 · function

```
boost::enable_if_c<compatibility_traits::is_compatible<value_type,U>::value,const U * >::type boost::aux::singular_ref::get_ptr() const
```

AST · строки 140–143

```
142 Возвращает m_ptr
```

<a id="sym-1685597"></a>

## boost::aux::singular_ref::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 146 · function

```
value_type const & boost::aux::singular_ref::operator *() const
```

Границы Ctags · строки 146–150

```
148 Вызывает BOOST_ASSERT(m_ptr != NULL)
149 Возвращает *m_ptr
```

<a id="sym-1685598"></a>

## boost::aux::singular_ref::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 153 · function

```
value_type const & boost::aux::singular_ref::get() const
```

Границы Ctags · строки 153–157

```
155 Вызывает BOOST_ASSERT(m_ptr != NULL)
156 Возвращает *m_ptr
```

<a id="sym-1685599"></a>

## boost::aux::singular_ref::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 161 · function

```
boost::enable_if_c<compatibility_traits::is_compatible<value_type,U>::value,U const &>::type boost::aux::singular_ref::get() const
```

Границы Ctags · строки 161–165

```
163 Вызывает BOOST_ASSERT(m_ptr != NULL)
164 Возвращает *m_ptr
```

<a id="sym-1685600"></a>

## boost::aux::singular_ref::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 169 · function

```
void boost::aux::singular_ref::reset()
```

Выполняет присваивание m_ptr из NULL. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 169–172

```
171 Записывает в m_ptr значение NULL
```

<a id="sym-1685601"></a>

## boost::aux::singular_ref::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 175 · function

```
BOOST_CONSTEXPR unsigned int boost::aux::singular_ref::which()
```

AST · строки 175–178

```
177 Возвращает 0u
```

<a id="sym-1685602"></a>

## boost::aux::singular_ref::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 181 · function

```
void boost::aux::singular_ref::swap(singular_ref & that)
```

AST · строки 181–186

```
183 Объявляет — const void* p = m_ptr;
184 Записывает в m_ptr значение that.m_ptr
185 Записывает в that.m_ptr значение p
```

<a id="sym-1685603"></a>

## boost::aux::singular_ref::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 190 · function

```
VisitorT::result_type boost::aux::singular_ref::apply_visitor(VisitorT visitor) const
```

AST · строки 190–194

```
192 Вызывает BOOST_ASSERT(m_ptr != NULL)
193 Возвращает visitor(*m_ptr)
```

<a id="sym-1685604"></a>

## boost::aux::singular_ref::apply_visitor_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 198 · function

```
boost::enable_if_c<is_void<typename VisitorT::result_type>::value,bool>::type boost::aux::singular_ref::apply_visitor_optional(VisitorT visitor) const
```

AST · строки 198–207

```
200 Если (m_ptr)
202   Вызывает visitor(*m_ptr)
203   Возвращает true
205 Иначе
206   Возвращает false
```

<a id="sym-1685605"></a>

## boost::aux::singular_ref::apply_visitor_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 211 · function

```
boost::disable_if_c<is_void<typename VisitorT::result_type>::value,optional<typename VisitorT::result_type>>::type boost::aux::singular_ref::apply_visitor_optional(VisitorT visitor) const
```

AST · строки 211–218

```
213 Операция — typedef optional< typename VisitorT::result_type > result_type;
214 Если (m_ptr)
215   Возвращает result_type(visitor(*m_ptr))
216 Иначе
217   Возвращает result_type()
```

<a id="sym-1685606"></a>

## boost::aux::singular_ref::apply_visitor_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 222 · function

```
VisitorT::result_type boost::aux::singular_ref::apply_visitor_or_default(VisitorT visitor,DefaultT & def_val) const
```

AST · строки 222–228

```
224 Если (m_ptr)
225   Возвращает visitor(*m_ptr)
226 Иначе
227   Возвращает def_val
```

<a id="sym-1685607"></a>

## boost::aux::singular_ref::apply_visitor_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 232 · function

```
VisitorT::result_type boost::aux::singular_ref::apply_visitor_or_default(VisitorT visitor,DefaultT const & def_val) const
```

AST · строки 232–238

```
234 Если (m_ptr)
235   Возвращает visitor(*m_ptr)
236 Иначе
237   Возвращает def_val
```

<a id="sym-1685608"></a>

## boost::aux::variant_ref_compatibility_traits::is_compatible::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 247 · prototype

```
boost::aux::variant_ref_compatibility_traits::is_compatible::BOOST_STATIC_CONSTANT(bool,value=(mpl::contains<T,U>::type::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1685609"></a>

## boost::aux::variant_ref::variant_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 273 · function

```
BOOST_CONSTEXPR boost::aux::variant_ref::variant_ref()
```

Границы Ctags · строки 273–275

```
274 Пустое тело функции.
```

<a id="sym-1685610"></a>

## boost::aux::variant_ref::variant_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 279 · function

```
boost::aux::variant_ref::variant_ref(const U * p)
```

AST · строки 279–281

```
279 Инициализирует — : m_ptr(p), m_type_idx(mpl::index_of< value_type, U >::type::value)
280 Пустое тело функции.
```

<a id="sym-1685611"></a>

## boost::aux::variant_ref::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 285 · function

```
void boost::aux::variant_ref::reset()
```

Границы Ctags · строки 285–289

```
287 Записывает в m_ptr значение NULL
288 Записывает в m_type_idx значение 0
```

<a id="sym-1685612"></a>

## boost::aux::variant_ref::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 293 · function

```
boost::enable_if_c<compatibility_traits::is_compatible<value_type,U>::value,const U * >::type boost::aux::variant_ref::get_ptr() const
```

AST · строки 293–299

```
295 Если (m_type_idx == static_cast< unsigned int >(mpl::index_of< value_type, U >::type::value))
296   Возвращает static_cast< const U* >(m_ptr)
297 Иначе
298   Возвращает NULL
```

<a id="sym-1685613"></a>

## boost::aux::variant_ref::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 303 · function

```
boost::enable_if_c<compatibility_traits::is_compatible<value_type,U>::value,U const &>::type boost::aux::variant_ref::get() const
```

Границы Ctags · строки 303–308

```
305 Объявляет — const U* const p = get_ptr< U >();
306 Вызывает BOOST_ASSERT(p != NULL)
307 Возвращает *p
```

<a id="sym-1685614"></a>

## boost::aux::variant_ref::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 311 · function

```
unsigned int boost::aux::variant_ref::which() const
```

Границы Ctags · строки 311–314

```
313 Возвращает m_type_idx
```

<a id="sym-1685615"></a>

## boost::aux::variant_ref::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 317 · function

```
void boost::aux::variant_ref::swap(variant_ref & that)
```

AST · строки 317–325

```
319 Объявляет — const void* p = m_ptr;
320 Записывает в m_ptr значение that.m_ptr
321 Записывает в that.m_ptr значение p
322 Объявляет — unsigned int type_idx = m_type_idx;
323 Записывает в m_type_idx значение that.m_type_idx
324 Записывает в that.m_type_idx значение type_idx
```

<a id="sym-1685616"></a>

## boost::aux::variant_ref::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 329 · function

```
VisitorT::result_type boost::aux::variant_ref::apply_visitor(VisitorT visitor) const
```

AST · строки 329–333

```
331 Вызывает BOOST_ASSERT(m_ptr != NULL)
332 Возвращает do_apply_visitor(visitor)
```

<a id="sym-1685617"></a>

## boost::aux::variant_ref::apply_visitor_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 337 · function

```
boost::enable_if_c<is_void<typename VisitorT::result_type>::value,bool>::type boost::aux::variant_ref::apply_visitor_optional(VisitorT visitor) const
```

AST · строки 337–346

```
339 Если (m_ptr)
341   Вызывает do_apply_visitor(visitor)
342   Возвращает true
344 Иначе
345   Возвращает false
```

<a id="sym-1685618"></a>

## boost::aux::variant_ref::apply_visitor_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 350 · function

```
boost::disable_if_c<is_void<typename VisitorT::result_type>::value,optional<typename VisitorT::result_type>>::type boost::aux::variant_ref::apply_visitor_optional(VisitorT visitor) const
```

AST · строки 350–357

```
352 Операция — typedef optional< typename VisitorT::result_type > result_type;
353 Если (m_ptr)
354   Возвращает result_type(do_apply_visitor(visitor))
355 Иначе
356   Возвращает result_type()
```

<a id="sym-1685619"></a>

## boost::aux::variant_ref::apply_visitor_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 361 · function

```
VisitorT::result_type boost::aux::variant_ref::apply_visitor_or_default(VisitorT visitor,DefaultT & def_val) const
```

AST · строки 361–367

```
363 Если (m_ptr)
364   Возвращает do_apply_visitor(visitor)
365 Иначе
366   Возвращает def_val
```

<a id="sym-1685620"></a>

## boost::aux::variant_ref::apply_visitor_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 371 · function

```
VisitorT::result_type boost::aux::variant_ref::apply_visitor_or_default(VisitorT visitor,DefaultT const & def_val) const
```

AST · строки 371–377

```
373 Если (m_ptr)
374   Возвращает do_apply_visitor(visitor)
375 Иначе
376   Возвращает def_val
```

<a id="sym-1685621"></a>

## boost::aux::variant_ref::do_apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 381 · function

```
VisitorT::result_type boost::aux::variant_ref::do_apply_visitor(VisitorT & visitor) const
```

AST · строки 381–385

```
383 Вызывает BOOST_ASSERT(m_type_idx < static_cast< unsigned int >(mpl::size< value_type >::value))
384 Возвращает apply_visitor_dispatch< value_type, VisitorT >::call(m_ptr, m_type_idx, visitor)
```

<a id="sym-1685622"></a>

## boost::value_ref::BOOST_DEFAULTED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 450 · function

```
boost::value_ref::BOOST_DEFAULTED_FUNCTION(BOOST_CONSTEXPR value_ref (),BOOST_NOEXCEPT{})
```

AST · строки 450–466

```
450 Пустое тело функции.
```

<a id="sym-1685623"></a>

## boost::value_ref::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 484 · function

```
bool boost::value_ref::empty() const
```

Возвращает результат применения оператора ! к this->m_ptr.

Границы Ctags · строки 484–487

```
486 Возвращает !this->m_ptr
```

<a id="sym-1685624"></a>

## boost::value_ref::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 492 · function

```
void boost::value_ref::swap(value_ref & that)
```

Передаёт управление base_type::swap с аргументами that. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает base_type::swap(that)
```

<a id="sym-1685625"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 500 · function

```
void boost::swap(value_ref<T,TagT> & left,value_ref<T,TagT> & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает left.swap(right)
```

<a id="sym-1685626"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 507 · function

```
std::basic_ostream<CharT,TraitsT> & boost::operator <<(std::basic_ostream<CharT,TraitsT> & strm,value_ref<T,TagT> const & val)
```

Границы Ctags · строки 507–512

```
509 Если (!!val)
510   Вызывает val.apply_visitor(boost::log::bind_output(strm))
511 Возвращает strm
```

<a id="sym-1685627"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 516 · function

```
basic_formatting_ostream<CharT,TraitsT,AllocatorT> & boost::operator <<(basic_formatting_ostream<CharT,TraitsT,AllocatorT> & strm,value_ref<T,TagT> const & val)
```

Границы Ctags · строки 516–521

```
518 Если (!!val)
519   Вызывает val.apply_visitor(boost::log::bind_to_log< TagT >(strm))
520 Возвращает strm
```

<a id="sym-1685628"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 525 · function

```
bool boost::operator ==(value_ref<T,TagT> const & left,U const & right)
```

AST · строки 525–528

```
527 Возвращает left.apply_visitor_or_default(binder2nd< equal_to, U const& >(equal_to(), right), false)
```

<a id="sym-1685629"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 531 · function

```
bool boost::operator ==(U const & left,value_ref<T,TagT> const & right)
```

AST · строки 531–534

```
533 Возвращает right.apply_visitor_or_default(binder1st< equal_to, U const& >(equal_to(), left), false)
```

<a id="sym-1685630"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 537 · function

```
bool boost::operator ==(value_ref<T1,TagT1> const & left,value_ref<T2,TagT2> const & right)
```

AST · строки 537–542

```
539 Если (!left && !right)
540   Возвращает true
541 Возвращает left.apply_visitor_or_default(aux::vistation_invoker< value_ref< T2, TagT2 >, equal_to >(right, false), false)
```

<a id="sym-1685631"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 546 · function

```
bool boost::operator !=(value_ref<T,TagT> const & left,U const & right)
```

AST · строки 546–549

```
548 Возвращает left.apply_visitor_or_default(binder2nd< not_equal_to, U const& >(not_equal_to(), right), false)
```

<a id="sym-1685632"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 552 · function

```
bool boost::operator !=(U const & left,value_ref<T,TagT> const & right)
```

AST · строки 552–555

```
554 Возвращает right.apply_visitor_or_default(binder1st< not_equal_to, U const& >(not_equal_to(), left), false)
```

<a id="sym-1685633"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 558 · function

```
bool boost::operator !=(value_ref<T1,TagT1> const & left,value_ref<T2,TagT2> const & right)
```

AST · строки 558–563

```
560 Если (!left && !right)
561   Возвращает false
562 Возвращает left.apply_visitor_or_default(aux::vistation_invoker< value_ref< T2, TagT2 >, not_equal_to >(right, false), false)
```

<a id="sym-1685634"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 567 · function

```
bool boost::operator <(value_ref<T,TagT> const & left,U const & right)
```

AST · строки 567–570

```
569 Возвращает left.apply_visitor_or_default(binder2nd< less, U const& >(less(), right), false)
```

<a id="sym-1685635"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 573 · function

```
bool boost::operator <(U const & left,value_ref<T,TagT> const & right)
```

AST · строки 573–576

```
575 Возвращает right.apply_visitor_or_default(binder1st< less, U const& >(less(), left), false)
```

<a id="sym-1685636"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 579 · function

```
bool boost::operator <(value_ref<T1,TagT1> const & left,value_ref<T2,TagT2> const & right)
```

AST · строки 579–582

```
581 Возвращает left.apply_visitor_or_default(aux::vistation_invoker< value_ref< T2, TagT2 >, less >(right, false), false)
```

<a id="sym-1685637"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 586 · function

```
bool boost::operator >(value_ref<T,TagT> const & left,U const & right)
```

AST · строки 586–589

```
588 Возвращает left.apply_visitor_or_default(binder2nd< greater, U const& >(greater(), right), false)
```

<a id="sym-1685638"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 592 · function

```
bool boost::operator >(U const & left,value_ref<T,TagT> const & right)
```

AST · строки 592–595

```
594 Возвращает right.apply_visitor_or_default(binder1st< greater, U const& >(greater(), left), false)
```

<a id="sym-1685639"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 598 · function

```
bool boost::operator >(value_ref<T1,TagT1> const & left,value_ref<T2,TagT2> const & right)
```

AST · строки 598–601

```
600 Возвращает left.apply_visitor_or_default(aux::vistation_invoker< value_ref< T2, TagT2 >, greater >(right, false), false)
```

<a id="sym-1685640"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 605 · function

```
bool boost::operator <=(value_ref<T,TagT> const & left,U const & right)
```

AST · строки 605–608

```
607 Возвращает left.apply_visitor_or_default(binder2nd< less_equal, U const& >(less_equal(), right), false)
```

<a id="sym-1685641"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 611 · function

```
bool boost::operator <=(U const & left,value_ref<T,TagT> const & right)
```

AST · строки 611–614

```
613 Возвращает right.apply_visitor_or_default(binder1st< less_equal, U const& >(less_equal(), left), false)
```

<a id="sym-1685642"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 617 · function

```
bool boost::operator <=(value_ref<T1,TagT1> const & left,value_ref<T2,TagT2> const & right)
```

AST · строки 617–622

```
619 Если (!left && !right)
620   Возвращает true
621 Возвращает left.apply_visitor_or_default(aux::vistation_invoker< value_ref< T2, TagT2 >, less_equal >(right, false), false)
```

<a id="sym-1685643"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 626 · function

```
bool boost::operator >=(value_ref<T,TagT> const & left,U const & right)
```

AST · строки 626–629

```
628 Возвращает left.apply_visitor_or_default(binder2nd< greater_equal, U const& >(greater_equal(), right), false)
```

<a id="sym-1685644"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 632 · function

```
bool boost::operator >=(U const & left,value_ref<T,TagT> const & right)
```

AST · строки 632–635

```
634 Возвращает right.apply_visitor_or_default(binder1st< greater_equal, U const& >(greater_equal(), left), false)
```

<a id="sym-1685645"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/utility/value_ref.hpp, строка 638 · function

```
bool boost::operator >=(value_ref<T1,TagT1> const & left,value_ref<T2,TagT2> const & right)
```

AST · строки 638–643

```
640 Если (!left && !right)
641   Возвращает true
642 Возвращает left.apply_visitor_or_default(aux::vistation_invoker< value_ref< T2, TagT2 >, greater_equal >(right, false), false)
```

<a id="sym-1685646"></a>

## boost::logic::indeterminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 63 · prototype

```
BOOST_CONSTEXPR bool boost::logic::indeterminate(tribool x,detail::indeterminate_t dummy=detail::indeterminate_t ())
```

[Разбор связанной реализации](symbols-1686.md#sym-1685653)

<a id="sym-1685647"></a>

## boost::logic::tribool::dummy::nonnull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 78 · function

```
void boost::logic::tribool::dummy::nonnull()
```

Границы Ctags · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1685648"></a>

## boost::logic::tribool::tribool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 90 · function

```
BOOST_CONSTEXPR boost::logic::tribool::tribool()
```

Границы Ctags · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1685649"></a>

## boost::logic::tribool::tribool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 98 · function

```
BOOST_CONSTEXPR boost::logic::tribool::tribool(bool initial_value)
```

Границы Ctags · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1685650"></a>

## boost::logic::tribool::tribool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 105 · function

```
BOOST_CONSTEXPR boost::logic::tribool::tribool(indeterminate_keyword_t)
```

Границы Ctags · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1685651"></a>

## boost::logic::tribool::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 116 · function

```
BOOST_CONSTEXPR boost::logic::tribool::operator bool() const
```

Результат определяет оператор == для левого операнда value и правого операнда true_value.

Границы Ctags · строки 116–119

```
118 Возвращает value == true_value
```

<a id="sym-1685652"></a>

## boost::logic::tribool::operator safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 123 · function

```
BOOST_CONSTEXPR boost::logic::tribool::operator safe_bool() const
```

Границы Ctags · строки 123–126

```
125 Возвращает value == true_value? &dummy::nonnull : 0
```

<a id="sym-1685653"></a>

## boost::logic::indeterminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 139 · function

```
BOOST_CONSTEXPR bool boost::logic::indeterminate(tribool x,detail::indeterminate_t)
```

Результат определяет оператор == для левого операнда x.value и правого операнда tribool::indeterminate_value.

Границы Ctags · строки 139–142

```
141 Возвращает x.value == tribool::indeterminate_value
```

<a id="sym-1685654"></a>

## boost::logic::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 172 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator !(tribool x)
```

Границы Ctags · строки 172–177

```
174 Возвращает x.value == tribool::false_value? tribool(true) :x.value == tribool::true_value? tribool(false) :tribool(indeterminate)
```

<a id="sym-1685655"></a>

## boost::logic::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 212 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator &&(tribool x,tribool y)
```

Границы Ctags · строки 212–218

```
214 Возвращает (static_cast<bool>(!x) || static_cast<bool>(!y)) ? tribool(false) : ((static_cast<bool>(x) && static_cast<bool>(y)) ? tribool(true) : indeterminate)
```

<a id="sym-1685656"></a>

## boost::logic::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 223 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator &&(tribool x,bool y)
```

Границы Ctags · строки 223–224

```
224 Возвращает y? x : tribool(false)
```

<a id="sym-1685657"></a>

## boost::logic::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 229 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator &&(bool x,tribool y)
```

Границы Ctags · строки 229–230

```
230 Возвращает x? y : tribool(false)
```

<a id="sym-1685658"></a>

## boost::logic::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 235 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator &&(indeterminate_keyword_t,tribool x)
```

Границы Ctags · строки 235–236

```
236 Возвращает !x? tribool(false) : tribool(indeterminate)
```

<a id="sym-1685659"></a>

## boost::logic::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 241 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator &&(tribool x,indeterminate_keyword_t)
```

Границы Ctags · строки 241–242

```
242 Возвращает !x? tribool(false) : tribool(indeterminate)
```

<a id="sym-1685660"></a>

## boost::logic::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 277 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ||(tribool x,tribool y)
```

Границы Ctags · строки 277–283

```
279 Возвращает (static_cast<bool>(!x) && static_cast<bool>(!y)) ? tribool(false) : ((static_cast<bool>(x) || static_cast<bool>(y)) ? tribool(true) : tribool(indeterminate))
```

<a id="sym-1685661"></a>

## boost::logic::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 288 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ||(tribool x,bool y)
```

Границы Ctags · строки 288–289

```
289 Возвращает y? tribool(true) : x
```

<a id="sym-1685662"></a>

## boost::logic::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 294 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ||(bool x,tribool y)
```

Границы Ctags · строки 294–295

```
295 Возвращает x? tribool(true) : y
```

<a id="sym-1685663"></a>

## boost::logic::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 300 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ||(indeterminate_keyword_t,tribool x)
```

Границы Ctags · строки 300–301

```
301 Возвращает x? tribool(true) : tribool(indeterminate)
```

<a id="sym-1685664"></a>

## boost::logic::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 306 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ||(tribool x,indeterminate_keyword_t)
```

Границы Ctags · строки 306–307

```
307 Возвращает x? tribool(true) : tribool(indeterminate)
```

<a id="sym-1685665"></a>

## boost::logic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 343 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ==(tribool x,tribool y)
```

Границы Ctags · строки 343–349

```
345 Возвращает (indeterminate(x) || indeterminate(y)) ? indeterminate : ((x && y) || (!x && !y))
```

<a id="sym-1685666"></a>

## boost::logic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 354 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ==(tribool x,bool y)
```

Границы Ctags · строки 354–354

```
354 Возвращает x == tribool(y)
```

<a id="sym-1685667"></a>

## boost::logic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 359 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ==(bool x,tribool y)
```

Границы Ctags · строки 359–359

```
359 Возвращает tribool(x) == y
```

<a id="sym-1685668"></a>

## boost::logic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 364 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ==(indeterminate_keyword_t,tribool x)
```

Границы Ctags · строки 364–365

```
365 Возвращает tribool(indeterminate) == x
```

<a id="sym-1685669"></a>

## boost::logic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 370 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator ==(tribool x,indeterminate_keyword_t)
```

Границы Ctags · строки 370–371

```
371 Возвращает tribool(indeterminate) == x
```

<a id="sym-1685670"></a>

## boost::logic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 406 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator !=(tribool x,tribool y)
```

Границы Ctags · строки 406–412

```
408 Возвращает (indeterminate(x) || indeterminate(y)) ? indeterminate : !((x && y) || (!x && !y))
```

<a id="sym-1685671"></a>

## boost::logic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 417 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator !=(tribool x,bool y)
```

Границы Ctags · строки 417–417

```
417 Возвращает x != tribool(y)
```

<a id="sym-1685672"></a>

## boost::logic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 422 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator !=(bool x,tribool y)
```

Границы Ctags · строки 422–422

```
422 Возвращает tribool(x) != y
```

<a id="sym-1685673"></a>

## boost::logic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 427 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator !=(indeterminate_keyword_t,tribool x)
```

Границы Ctags · строки 427–428

```
428 Возвращает tribool(indeterminate) != x
```

<a id="sym-1685674"></a>

## boost::logic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool.hpp, строка 433 · function

```
BOOST_CONSTEXPR tribool boost::logic::operator !=(tribool x,indeterminate_keyword_t)
```

Границы Ctags · строки 433–434

```
434 Возвращает x != tribool(indeterminate)
```

<a id="sym-1685675"></a>

## boost::logic::default_false_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 36 · prototype

```
std::basic_string<T> boost::logic::default_false_name()
```

Комментарий исходника

```
\brief Returns a string containing the default name for the \c
false value of a tribool with the given character type T.

This function only exists when the C++ standard library
implementation does not support locales.
```

<a id="sym-1685676"></a>

## boost::logic::default_false_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 45 · function

```
std::basic_string<char> boost::logic::default_false_name()
```

AST · строки 45–46

```
46 Возвращает "false"
```

<a id="sym-1685677"></a>

## boost::logic::default_false_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 56 · function

```
std::basic_string<wchar_t> boost::logic::default_false_name()
```

AST · строки 56–57

```
57 Возвращает L"false"
```

<a id="sym-1685678"></a>

## boost::logic::default_true_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 67 · prototype

```
std::basic_string<T> boost::logic::default_true_name()
```

Комментарий исходника

```
\brief Returns a string containing the default name for the \c true
value of a tribool with the given character type T.

This function only exists when the C++ standard library
implementation does not support locales.
```

<a id="sym-1685679"></a>

## boost::logic::default_true_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 76 · function

```
std::basic_string<char> boost::logic::default_true_name()
```

AST · строки 76–77

```
77 Возвращает "true"
```

<a id="sym-1685680"></a>

## boost::logic::default_true_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 87 · function

```
std::basic_string<wchar_t> boost::logic::default_true_name()
```

AST · строки 87–88

```
88 Возвращает L"true"
```

<a id="sym-1685681"></a>

## boost::logic::get_default_indeterminate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 100 · prototype

```
std::basic_string<T> boost::logic::get_default_indeterminate_name()
```

Комментарий исходника

```
\brief Returns a string containing the default name for the indeterminate
value of a tribool with the given character type T.

This routine is used by the input and output streaming operators
for tribool when there is no locale support or the stream's locale
does not contain the indeterminate_name facet.
```

<a id="sym-1685682"></a>

## boost::logic::get_default_indeterminate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 104 · function

```
std::basic_string<char> boost::logic::get_default_indeterminate_name()
```

AST · строки 104–105

```
105 Возвращает "indeterminate"
```

<a id="sym-1685683"></a>

## boost::logic::get_default_indeterminate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 110 · function

```
std::basic_string<wchar_t> boost::logic::get_default_indeterminate_name()
```

AST · строки 110–111

```
111 Возвращает L"indeterminate"
```

<a id="sym-1685684"></a>

## boost::logic::indeterminate_name::indeterminate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 134 · function

```
boost::logic::indeterminate_name::indeterminate_name()
```

AST · строки 134–134

```
134 Инициализирует — : name_(get_default_indeterminate_name<CharT>())
134 Пустое тело функции.
```

<a id="sym-1685685"></a>

## boost::logic::indeterminate_name::indeterminate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 137 · function

```
boost::logic::indeterminate_name::indeterminate_name(const string_type & initial_name)
```

AST · строки 137–138

```
138 Инициализирует — : name_(initial_name)
138 Пустое тело функции.
```

<a id="sym-1685686"></a>

## boost::logic::indeterminate_name::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 141 · function

```
string_type boost::logic::indeterminate_name::name() const
```

AST · строки 141–141

```
141 Возвращает name_
```

<a id="sym-1685687"></a>

## boost::logic::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 173 · function

```
std::basic_ostream<CharT,Traits> & boost::logic::operator <<(std::basic_ostream<CharT,Traits> & out,tribool x)
```

AST · строки 173–198

```
175 Если (!indeterminate(x))
176   Операция — out << static_cast<bool>(x)
177 Иначе
178   Объявляет — typename std::basic_ostream<CharT, Traits>::sentry cerberus(out);
179   Если (cerberus)
180     Если (out.flags() & std::ios_base::boolalpha)
181       Ветка препроцессора — #ifndef BOOST_NO_STD_LOCALE
182         Если (BOOST_HAS_FACET(indeterminate_name<CharT>, out.getloc()))
183           Объявляет — const indeterminate_name<CharT>& facet = BOOST_USE_FACET(indeterminate_name<CharT>, out.getloc());
185           Операция — out << facet.name()
186         Иначе
187           Операция — out << get_default_indeterminate_name<CharT>()
189         Ветка препроцессора — #else
190           Операция — out << get_default_indeterminate_name<CharT>()
193     Иначе
194       Операция — out << 2
197 Возвращает out
```

<a id="sym-1685688"></a>

## boost::logic::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 216 · function

```
std::basic_ostream<CharT,Traits> & boost::logic::operator <<(std::basic_ostream<CharT,Traits> & out,bool (*)(tribool,detail::indeterminate_t))
```

AST · строки 216–218

```
218 Возвращает out << tribool(indeterminate)
```

<a id="sym-1685689"></a>

## boost::logic::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/logic/tribool_io.hpp, строка 251 · function

```
std::basic_istream<CharT,Traits> & boost::logic::operator >>(std::basic_istream<CharT,Traits> & in,tribool & x)
```

AST · строки 251–339

```
253 Если (in.flags() & std::ios_base::boolalpha)
254   Объявляет — typename std::basic_istream<CharT, Traits>::sentry cerberus(in);
255   Если (cerberus)
256     Операция — typedef std::basic_string<CharT> string_type;
258     Ветка препроцессора — #ifndef BOOST_NO_STD_LOCALE
259       Объявляет — const std::numpunct<CharT>& numpunct_facet = BOOST_USE_FACET(std::numpunct<CharT>, in.getloc());
262       Объявляет — string_type falsename = numpunct_facet.falsename();
263       Объявляет — string_type truename = numpunct_facet.truename();
265       Объявляет — string_type othername;
266       Если (BOOST_HAS_FACET(indeterminate_name<CharT>, in.getloc()))
267         Записывает в othername значение BOOST_USE_FACET(indeterminate_name<CharT>, in.getloc()).name()
269       Иначе
270         Записывает в othername значение get_default_indeterminate_name<CharT>()
272       Ветка препроцессора — #else
273         Объявляет — string_type falsename = default_false_name<CharT>();
274         Объявляет — string_type truename = default_true_name<CharT>();
275         Объявляет — string_type othername = get_default_indeterminate_name<CharT>();
278     Объявляет — typename string_type::size_type pos = 0;
279     Объявляет — bool falsename_ok = true, truename_ok = true, othername_ok = true;
282     Цикл с условием — while ((falsename_ok && pos < falsename.size()) || (truename_ok && pos < truename.size()) || (othername_ok && pos < othername.size()))
285       Объявляет — typename Traits::int_type c = in.get();
286       Если (c == Traits::eof())
287         Возвращает in
289       Объявляет — bool matched = false;
290       Если (falsename_ok && pos < falsename.size())
291         Если (Traits::eq(Traits::to_char_type(c), falsename[pos]))
292           Записывает в matched значение true
293         Иначе
294           Записывает в falsename_ok значение false
297       Если (truename_ok && pos < truename.size())
298         Если (Traits::eq(Traits::to_char_type(c), truename[pos]))
299           Записывает в matched значение true
300         Иначе
301           Записывает в truename_ok значение false
304       Если (othername_ok && pos < othername.size())
305         Если (Traits::eq(Traits::to_char_type(c), othername[pos]))
306           Записывает в matched значение true
307         Иначе
308           Записывает в othername_ok значение false
311       Если (matched)
311         Операция — ++pos
312       Если (pos > falsename.size())
312         Записывает в falsename_ok значение false
313       Если (pos > truename.size())
313         Записывает в truename_ok значение false
314       Если (pos > othername.size())
314         Записывает в othername_ok значение false
317     Если (pos == 0)
318       Вызывает in.setstate(std::ios_base::failbit)
319     Иначе
320       Если (falsename_ok)
320         Записывает в x значение false
321       Иначе
321         Если (truename_ok)
321           Записывает в x значение true
322         Иначе
322           Если (othername_ok)
322             Записывает в x значение indeterminate
323           Иначе
323             Вызывает in.setstate(std::ios_base::failbit)
326 Иначе
327   Объявляет — long value;
328   Если (in >> value)
329     Выбор ветви — switch (value)
330       Ветка 0
330         Записывает в x значение false
330         Выходит из ближайшего цикла или switch — break;
331       Ветка 1
331         Записывает в x значение true
331         Выходит из ближайшего цикла или switch — break;
332       Ветка 2
332         Записывает в x значение indeterminate
332         Выходит из ближайшего цикла или switch — break;
333       Ветка default
333         Вызывает in.setstate(std::ios_base::failbit)
333         Выходит из ближайшего цикла или switch — break;
338 Возвращает in
```

<a id="sym-1685690"></a>

## boost::make_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/make_default.hpp, строка 37 · function

```
T boost::make_default()
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает T()
```

<a id="sym-1685691"></a>

## boost::math::detail::big_digamma_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_digamma.hpp, строка 18 · function

```
T boost::math::detail::big_digamma_helper(T x)
```

AST · строки 18–281

```
20 Объявляет — static const T P[61] = { BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6660133691143982067148122682345055274952e81), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6365271516829242456324234577164675383137e81), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2991038873096202943405966144203628966976e81), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9211116495503170498076013367421231351115e80), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2090792764676090716286400360584443891749e80), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3730037777359591428226035156377978092809e79), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5446396536956682043376492370432031543834e78), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6692523966335177847425047827449069256345e77), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7062543624100864681625612653756619116848e76), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6499914905966283735005256964443226879158e75), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5280364564853225211197557708655426736091e74), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3823205608981176913075543599005095206953e73), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2486733714214237704739129972671154532415e72), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1462562139602039577983434547171318011675e71), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7821169065036815012381267259559910324285e69), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3820552182348155468636157988764435365078e68), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1711618296983598244658239925535632505062e67), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7056661618357643731419080738521475204245e65), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2685246896473614017356264531791459936036e64), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9455168125599643085283071944864977592391e62), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3087541626972538362237309145177486236219e61), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9367928873352980208052601301625005737407e59), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2645306130689794942883818547314327466007e58), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6961815141171454309161007351079576190079e56), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1709637824471794552313802669803885946843e55), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3921553258481531526663112728778759311158e53), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.8409006354449988687714450897575728228696e51), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1686755204461325935742097669030363344927e50), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3166653542877070999007425197729038754254e48), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5566029092358215049069560272835654229637e46), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9161766287916328133080586672953875116242e44), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1412317772330871298317974693514430627922000), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 20387991986727877473732570146112459874790), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 275557928713904105182512535678580359839.3), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 3485719851040516559072031256589598330.723), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 41247046743564028399938106707656877.40859), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 456274078125709314602601667471879.0147312), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 4714450683242899367025707077155.310613012), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 45453933537925041680009544258.75073849996), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 408437900487067278846361972.302331241052), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 3415719344386166273085838.705771571751035), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 26541502879185876562320.93134691487351145), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 191261415065918713661.1571433274648417668), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1275349770108718421.645275944284937551702), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 7849171120971773.318910987434906905704272), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 44455946386549.80866460312682983576538056), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 230920362395.3198137186361608905136598046), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1095700096.240863858624279930600654130254), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 4727085.467506050153744334085516289728134), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 18440.75118859447173303252421991479005424), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 64.62515887799460295677071749181651317052), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.201851568864688406206528472883512147547), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.0005565091674187978029138500039504078098143), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1338097668312907986354698683493366559613e-5), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.276308225077464312820179030238305271638e-8), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4801582970473168520375942100071070575043e-11), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6829184144212920949740376186058541800175e-14), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7634080076358511276617829524639455399182e-17), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6290035083727140966418512608156646142409e-20), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.339652245667538733044036638506893821352e-23), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9017518064256388530773585529891677854909e-27) };
83 Объявляет — static const T Q[61] = { BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1386831185456898357379390197203894063459e81), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6467076379487574703291056110838151259438e81), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1394967823848615838336194279565285465161e82), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1872927317344192945218570366455046340458e82), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1772461045338946243584650759986310355937e82), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1267294892200258648315971144069595555118e82), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7157764838362416821508872117623058626589e81), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.329447266909948668265277828268378274513e81), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1264376077317689779509250183194342571207e81), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4118230304191980787640446056583623228873e80), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1154393529762694616405952270558316515261e80), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.281655612889423906125295485693696744275e79), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6037483524928743102724159846414025482077e78), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1145927995397835468123576831800276999614e78), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1938624296151985600348534009382865995154e77), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.293980925856227626211879961219188406675e76), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4015574518216966910319562902099567437832e75), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4961475457509727343545565970423431880907e74), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5565482348278933960215521991000378896338e73), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5686112924615820754631098622770303094938e72), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5305988545844796293285410303747469932856e71), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4533363413802585060568537458067343491358e70), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3553932059473516064068322757331575565718e69), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2561198565218704414618802902533972354203e68), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1699519313292900324098102065697454295572e67), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1039830160862334505389615281373574959236e66), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5873082967977428281000961954715372504986e64), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3065255179030575882202133042549783442446e63), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1479494813481364701208655943688307245459e62), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6608150467921598615495180659808895663164e60), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2732535313770902021791888953487787496976e59), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1046402297662493314531194338414508049069e58), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3711375077192882936085049147920021549622e56), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1219154482883895482637944309702972234576e55), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3708359374149458741391374452286837880162e53), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1044095509971707189716913168889769471468e52), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.271951506225063286130946773813524945052e50), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6548016291215163843464133978454065823866e48), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1456062447610542135403751730809295219344e47), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2986690175077969760978388356833006028929e45), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 5643149706574013350061247429006443326844000), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 98047545414467090421964387960743688053480), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1563378767746846395507385099301468978550), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 22823360528584500077862274918382796495), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 304215527004115213046601295970388750), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 3690289075895685793844344966820325), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 40584512015702371433911456606050), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 402834190897282802772754873905), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 3589522158493606918146495750), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 28530557707503483723634725), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 200714561335055753000730), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1237953783437761888641), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 6614698701445762950), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 30155495647727505), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 114953256021450), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 356398020013), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 863113950), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1531345), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1770), BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1) };
146 Объявляет — static const T PD[60] = { BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6365271516829242456324234577164675383137e81), 2*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2991038873096202943405966144203628966976e81), 3*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9211116495503170498076013367421231351115e80), 4*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2090792764676090716286400360584443891749e80), 5*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3730037777359591428226035156377978092809e79), 6*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5446396536956682043376492370432031543834e78), 7*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6692523966335177847425047827449069256345e77), 8*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7062543624100864681625612653756619116848e76), 9*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6499914905966283735005256964443226879158e75), 10*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5280364564853225211197557708655426736091e74), 11*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3823205608981176913075543599005095206953e73), 12*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2486733714214237704739129972671154532415e72), 13*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1462562139602039577983434547171318011675e71), 14*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7821169065036815012381267259559910324285e69), 15*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3820552182348155468636157988764435365078e68), 16*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1711618296983598244658239925535632505062e67), 17*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7056661618357643731419080738521475204245e65), 18*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2685246896473614017356264531791459936036e64), 19*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9455168125599643085283071944864977592391e62), 20*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3087541626972538362237309145177486236219e61), 21*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9367928873352980208052601301625005737407e59), 22*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2645306130689794942883818547314327466007e58), 23*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6961815141171454309161007351079576190079e56), 24*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1709637824471794552313802669803885946843e55), 25*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3921553258481531526663112728778759311158e53), 26*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.8409006354449988687714450897575728228696e51), 27*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1686755204461325935742097669030363344927e50), 28*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3166653542877070999007425197729038754254e48), 29*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5566029092358215049069560272835654229637e46), 30*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9161766287916328133080586672953875116242e44), 31*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1412317772330871298317974693514430627922000), 32*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 20387991986727877473732570146112459874790), 33*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 275557928713904105182512535678580359839.3), 34*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 3485719851040516559072031256589598330.723), 35*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 41247046743564028399938106707656877.40859), 36*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 456274078125709314602601667471879.0147312), 37*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 4714450683242899367025707077155.310613012), 38*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 45453933537925041680009544258.75073849996), 39*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 408437900487067278846361972.302331241052), 40*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 3415719344386166273085838.705771571751035), 41*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 26541502879185876562320.93134691487351145), 42*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 191261415065918713661.1571433274648417668), 43*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1275349770108718421.645275944284937551702), 44*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 7849171120971773.318910987434906905704272), 45*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 44455946386549.80866460312682983576538056), 46*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 230920362395.3198137186361608905136598046), 47*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1095700096.240863858624279930600654130254), 48*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 4727085.467506050153744334085516289728134), 49*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 18440.75118859447173303252421991479005424), 50*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 64.62515887799460295677071749181651317052), 51*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.201851568864688406206528472883512147547), 52*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.0005565091674187978029138500039504078098143), 53*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1338097668312907986354698683493366559613e-5), 54*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.276308225077464312820179030238305271638e-8), 55*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4801582970473168520375942100071070575043e-11), 56*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6829184144212920949740376186058541800175e-14), 57*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7634080076358511276617829524639455399182e-17), 58*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6290035083727140966418512608156646142409e-20), 59*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.339652245667538733044036638506893821352e-23), 60*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.9017518064256388530773585529891677854909e-27) };
208 Объявляет — static const T QD[60] = { BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1386831185456898357379390197203894063459e81), 2*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6467076379487574703291056110838151259438e81), 3*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1394967823848615838336194279565285465161e82), 4*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1872927317344192945218570366455046340458e82), 5*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1772461045338946243584650759986310355937e82), 6*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1267294892200258648315971144069595555118e82), 7*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.7157764838362416821508872117623058626589e81), 8*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.329447266909948668265277828268378274513e81), 9*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1264376077317689779509250183194342571207e81), 10*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4118230304191980787640446056583623228873e80), 11*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1154393529762694616405952270558316515261e80), 12*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.281655612889423906125295485693696744275e79), 13*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6037483524928743102724159846414025482077e78), 14*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1145927995397835468123576831800276999614e78), 15*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1938624296151985600348534009382865995154e77), 16*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.293980925856227626211879961219188406675e76), 17*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4015574518216966910319562902099567437832e75), 18*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4961475457509727343545565970423431880907e74), 19*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5565482348278933960215521991000378896338e73), 20*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5686112924615820754631098622770303094938e72), 21*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5305988545844796293285410303747469932856e71), 22*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.4533363413802585060568537458067343491358e70), 23*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3553932059473516064068322757331575565718e69), 24*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2561198565218704414618802902533972354203e68), 25*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1699519313292900324098102065697454295572e67), 26*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1039830160862334505389615281373574959236e66), 27*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.5873082967977428281000961954715372504986e64), 28*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3065255179030575882202133042549783442446e63), 29*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1479494813481364701208655943688307245459e62), 30*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6608150467921598615495180659808895663164e60), 31*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2732535313770902021791888953487787496976e59), 32*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1046402297662493314531194338414508049069e58), 33*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3711375077192882936085049147920021549622e56), 34*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1219154482883895482637944309702972234576e55), 35*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.3708359374149458741391374452286837880162e53), 36*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1044095509971707189716913168889769471468e52), 37*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.271951506225063286130946773813524945052e50), 38*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.6548016291215163843464133978454065823866e48), 39*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.1456062447610542135403751730809295219344e47), 40*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 0.2986690175077969760978388356833006028929e45), 41*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 5643149706574013350061247429006443326844000), 42*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 98047545414467090421964387960743688053480), 43*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1563378767746846395507385099301468978550), 44*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 22823360528584500077862274918382796495), 45*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 304215527004115213046601295970388750), 46*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 3690289075895685793844344966820325), 47*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 40584512015702371433911456606050), 48*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 402834190897282802772754873905), 49*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 3589522158493606918146495750), 50*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 28530557707503483723634725), 51*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 200714561335055753000730), 52*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1237953783437761888641), 53*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 6614698701445762950), 54*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 30155495647727505), 55*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 114953256021450), 56*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 356398020013), 57*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 863113950), 58*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1531345), 59*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1770), 60*BOOST_MATH_BIG_CONSTANT(T, boost::math::tools::numeric_traits<T>::digits, 1) };
270 Объявляет — static const double g = 63.192152;
272 Объявляет — T zgh = x + g - 0.5;
274 Объявляет — T result = (x - 0.5) / zgh;
275 Обновляет result операцией += с log(zgh)
276 Обновляет result операцией += с tools::evaluate_polynomial(PD, x) / tools::evaluate_polynomial(P, x)
277 Обновляет result операцией -= с tools::evaluate_polynomial(QD, x) / tools::evaluate_polynomial(Q, x)
278 Обновляет result операцией -= с 1
280 Возвращает result
```

<a id="sym-1685692"></a>

## boost::math::detail::big_digamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_digamma.hpp, строка 284 · function

```
T boost::math::detail::big_digamma(T x)
```

AST с фрагментами · строки 284–293

```
286 Объявляет — BOOST_MATH_STD_USING if(x < 0)
290 Возвращает big_digamma_helper(static_cast<T>(1-x)) + constants::pi<T>() / tan(constants::pi<T>() * (1-x))
292 Возвращает big_digamma_helper(x)
```

<a id="sym-1685693"></a>

## boost::math::lanczos::lanczos22UDT::lanczos_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 32 · function

```
T boost::math::lanczos::lanczos22UDT::lanczos_sum(const T & z)
```

AST · строки 32–84

```
34 Вызывает lanczos_initializer<lanczos22UDT, T>::force_instantiate()
35 Объявляет — static const T num[22] = { static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 46198410803245094237463011094.12173081986)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 43735859291852324413622037436.321513777)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 19716607234435171720534556386.97481377748)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 5629401471315018442177955161.245623932129)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1142024910634417138386281569.245580222392)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 175048529315951173131586747.695329230778)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 21044290245653709191654675.41581372963167)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 2033001410561031998451380.335553678782601)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 160394318862140953773928.8736211601848891)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 10444944438396359705707.48957290388740896)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 565075825801617290121.1466393747967538948)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 25475874292116227538.99448534450411942597)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 957135055846602154.6720835535232270205725)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 29874506304047462.23662392445173880821515)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 769651310384737.2749087590725764959689181)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 16193289100889.15989633624378404096011797)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 273781151680.6807433264462376754578933261)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 3630485900.32917021712188739762161583295)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 36374352.05577334277856865691538582936484)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 258945.7742115532455441786924971194951043)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1167.501919472435718934219997431551246996)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 2.50662827463100050241576528481104525333)) };
59 Объявляет — static const T denom[22] = { static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 2432902008176640000.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 8752948036761600000.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 13803759753640704000.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 12870931245150988800.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 8037811822645051776.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 3599979517947607200.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1206647803780373360.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 311333643161390640.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 63030812099294896.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 10142299865511450.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1307535010540395.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 135585182899530.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 11310276995381.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 756111184500.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 40171771630.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1672280820.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 53327946.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1256850.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 20615.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 210.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1.0)) };
83 Возвращает boost::math::tools::evaluate_rational(num, denom, z)
```

<a id="sym-1685694"></a>

## boost::math::lanczos::lanczos22UDT::lanczos_sum_expG_scaled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 87 · function

```
T boost::math::lanczos::lanczos22UDT::lanczos_sum_expG_scaled(const T & z)
```

AST · строки 87–139

```
89 Вызывает lanczos_initializer<lanczos22UDT, T>::force_instantiate()
90 Объявляет — static const T num[22] = { static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 6939996264376682180.277485395074954356211)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 6570067992110214451.87201438870245659384)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 2961859037444440551.986724631496417064121)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 845657339772791245.3541226499766163431651)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 171556737035449095.2475716923888737881837)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 26296059072490867.7822441885603400926007)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 3161305619652108.433798300149816829198706)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 305400596026022.4774396904484542582526472)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 24094681058862.55120507202622377623528108)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1569055604375.919477574824168939428328839)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 84886558909.02047889339710230696942513159)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 3827024985.166751989686050643579753162298)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 143782298.9273215199098728674282885500522)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 4487794.24541641841336786238909171265944)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 115618.2025760830513505888216285273541959)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 2432.580773108508276957461757328744780439)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 41.12782532742893597168530008461874360191)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.5453771709477689805460179187388702295792)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.005464211062612080347167337964166505282809)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.388992321263586767037090706042788910953e-4)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.1753839324538447655939518484052327068859e-6)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.3765495513732730583386223384116545391759e-9)) };
114 Объявляет — static const T denom[22] = { static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 2432902008176640000.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 8752948036761600000.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 13803759753640704000.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 12870931245150988800.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 8037811822645051776.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 3599979517947607200.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1206647803780373360.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 311333643161390640.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 63030812099294896.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 10142299865511450.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1307535010540395.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 135585182899530.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 11310276995381.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 756111184500.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 40171771630.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1672280820.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 53327946.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1256850.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 20615.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 210.0)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1.0)) };
138 Возвращает boost::math::tools::evaluate_rational(num, denom, z)
```

<a id="sym-1685695"></a>

## boost::math::lanczos::lanczos22UDT::lanczos_sum_near_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 143 · function

```
T boost::math::lanczos::lanczos22UDT::lanczos_sum_near_1(const T & dz)
```

AST · строки 143–175

```
145 Вызывает lanczos_initializer<lanczos22UDT, T>::force_instantiate()
146 Объявляет — static const T d[21] = { static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 8.318998691953337183034781139546384476554)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -63.15415991415959158214140353299240638675)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 217.3108224383632868591462242669081540163)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -448.5134281386108366899784093610397354889)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 619.2903759363285456927248474593012711346)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -604.1630177420625418522025080080444177046)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 428.8166750424646119935047118287362193314)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -224.6988753721310913866347429589434550302)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 87.32181627555510833499451817622786940961)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -25.07866854821128965662498003029199058098)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 5.264398125689025351448861011657789005392)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -0.792518936256495243383586076579921559914)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.08317448364744713773350272460937904691566)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -0.005845345166274053157781068150827567998882)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.0002599412126352082483326238522490030412391)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -0.6748102079670763884917431338234783496303e-5)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.908824383434109002762325095643458603605e-7)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -0.5299325929309389890892469299969669579725e-9)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.994306085859549890267983602248532869362e-12)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -0.3499893692975262747371544905820891835298e-15)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.7260746353663365145454867069182884694961e-20)), };
169 Объявляет — T result = 0;
170 Цикл — for(unsigned k = 1; k <= sizeof(d)/sizeof(d[0]); ++k)
172   Обновляет result операцией += с (-d[k-1]*dz)/(k*dz + k*k)
174 Возвращает result
```

<a id="sym-1685696"></a>

## boost::math::lanczos::lanczos22UDT::lanczos_sum_near_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 178 · function

```
T boost::math::lanczos::lanczos22UDT::lanczos_sum_near_2(const T & dz)
```

AST · строки 178–210

```
180 Объявляет — static const T d[21] = { static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 75.39272007105208086018421070699575462226)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -572.3481967049935412452681346759966390319)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 1969.426202741555335078065370698955484358)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -4064.74968778032030891520063865996757519)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 5612.452614138013929794736248384309574814)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -5475.357667500026172903620177988213902339)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 3886.243614216111328329547926490398103492)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -2036.382026072125407192448069428134470564)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 791.3727954936062108045551843636692287652)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -227.2808432388436552794021219198885223122)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 47.70974355562144229897637024320739257284)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -7.182373807798293545187073539819697141572)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.7537866989631514559601547530490976100468)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -0.05297470142240154822658739758236594717787)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.00235577330936380542539812701472320434133)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -0.6115613067659273118098229498679502138802e-4)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.8236417010170941915758315020695551724181e-6)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -0.4802628430993048190311242611330072198089e-8)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.9011113376981524418952720279739624707342e-11)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, -0.3171854152689711198382455703658589996796e-14)), static_cast<T>(BOOST_MATH_BIG_CONSTANT(T, 120, 0.6580207998808093935798753964580596673177e-19)), };
203 Объявляет — T result = 0;
204 Объявляет — T z = dz + 2;
205 Цикл — for(unsigned k = 1; k <= sizeof(d)/sizeof(d[0]); ++k)
207   Обновляет result операцией += с (-d[k-1]*dz)/(z + k*z + k*k - 1)
209 Возвращает result
```

<a id="sym-1685697"></a>

## boost::math::lanczos::lanczos22UDT::g

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 212 · function

```
double boost::math::lanczos::lanczos22UDT::g()
```

AST · строки 212–212

```
212 Возвращает 22.61890999999999962710717227309942245483
```

<a id="sym-1685698"></a>

## boost::math::lanczos::lanczos31UDT::lanczos_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 222 · function

```
T boost::math::lanczos::lanczos31UDT::lanczos_sum(const T & z)
```

AST · строки 222–292

```
224 Вызывает lanczos_initializer<lanczos31UDT, T>::force_instantiate()
225 Объявляет — static const T num[31] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.2579646553333513328235723061836959833277e46)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.2444796504337453845497419271639377138264e46)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.1119885499016017172212179730662673475329e46)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.3301983829072723658949204487793889113715e45)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.7041171040503851585152895336505379417066e44)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.1156687509001223855125097826246939403504e44)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1522559363393940883866575697565974893306000)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 164914363507650839510801418717701057005700)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 14978522943127593263654178827041568394060)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1156707153701375383907746879648168666774)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 76739431129980851159755403434593664173.2)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4407916278928188620282281495575981079.306)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 220487883931812802092792125175269667.3004)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 9644828280794966468052381443992828.433924)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 369996467042247229310044531282837.6549068)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 12468380890717344610932904378961.13494291)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 369289245210898235894444657859.0529720075)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 9607992460262594951559461829.34885209022)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 219225935074853412540086410.981421315799)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4374309943598658046326340.720767382079549)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 76008779092264509404014.10530947173485581)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1143503533822162444712.335663112617754987)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 14779233719977576920.37884890049671578409)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 162409028440678302.9992838032166348069916)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1496561553388385.733407609544964535634135)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 11347624460661.81008311053190661436107043)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 68944915931.32004991941950530448472223832)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 322701221.6391432296123937035480931903651)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1092364.213992634267819050120261755371294)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2380.151399852411512711176940867823024864)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2.506628274631000502415765284811045253007)), };
258 Объявляет — static const T denom[31] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.8841761993739701954543616e31)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.3502799997985980526649278464e32)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.622621928420356134910574592e32)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 66951000306085302338993639424000)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 49361465831621147825759587123200)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 26751280755793398822580822142976)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 11139316913434780466101123891200)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 3674201658710345201899117607040)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 981347603630155088295475765440)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 215760462268683520394805979744)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 39539238727270799376544542000)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 6097272817323042122728617800)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 796974693974455191377937300)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 88776380550648116217781890)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 8459574446076318147830625)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 691254538651580660999025)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 48487623689430693038025)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2918939500751087661105)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 150566737512021319125)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 6634460278534540725)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 248526574856284725)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 7860403394108265)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 207912996295875)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4539323721075)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 80328850875)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1122686019)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 11921175)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 90335)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 435)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1)), };
291 Возвращает boost::math::tools::evaluate_rational(num, denom, z, 31)
```

<a id="sym-1685699"></a>

## boost::math::lanczos::lanczos31UDT::lanczos_sum_expG_scaled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 295 · function

```
T boost::math::lanczos::lanczos31UDT::lanczos_sum_expG_scaled(const T & z)
```

AST · строки 295–365

```
297 Вызывает lanczos_initializer<lanczos31UDT, T>::force_instantiate()
298 Объявляет — static const T num[31] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 30137154810677525966583148469478.52374216)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 28561746428637727032849890123131.36314653)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 13083250730789213354063781611435.74046294)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 3857598154697777600846539129354.783647)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 822596651552555685068015316144.0952185852)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 135131964033213842052904200372.039133532)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 17787555889683709693655685146.19771358863)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1926639793777927562221423874.149673297196)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 174989113988888477076973808.6991839697774)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 13513425905835560387095425.01158383184045)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 896521313378762433091075.1446749283094845)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 51496223433749515758124.71524415105430686)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2575886794780078381228.37205955912263407)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 112677328855422964200.4155776009524490958)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4322545967487943330.625233358130724324796)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 145663957202380774.0362027607207590519723)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4314283729473470.686566233465428332496534)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 112246988185485.8877916434026906290603878)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2561143864972.040563435178307062626388193)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 51103611767.9626550674442537989885239605)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 887985348.0369447209508500133077232094491)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 13359172.3954672607019822025834072685839)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 172660.8841147568768783928167105965064459)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1897.370795407433013556725714874693719617)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 17.48383210090980598861217644749573257178)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.1325705316732132940835251054350153028901)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.0008054605783673449641889260501816356090452)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.377001130700104515644336869896819162464e-5)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.1276172868883867038813825443204454996531e-7)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.2780651912081116274907381023821492811093e-10)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.2928410648650955854121639682890739211234e-13)), };
331 Объявляет — static const T denom[31] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.8841761993739701954543616e31)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.3502799997985980526649278464e32)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.622621928420356134910574592e32)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 66951000306085302338993639424000)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 49361465831621147825759587123200)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 26751280755793398822580822142976)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 11139316913434780466101123891200)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 3674201658710345201899117607040)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 981347603630155088295475765440)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 215760462268683520394805979744)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 39539238727270799376544542000)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 6097272817323042122728617800)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 796974693974455191377937300)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 88776380550648116217781890)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 8459574446076318147830625)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 691254538651580660999025)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 48487623689430693038025)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2918939500751087661105)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 150566737512021319125)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 6634460278534540725)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 248526574856284725)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 7860403394108265)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 207912996295875)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4539323721075)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 80328850875)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1122686019)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 11921175)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 90335)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 435)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1)), };
364 Возвращает boost::math::tools::evaluate_rational(num, denom, z, 31)
```

<a id="sym-1685700"></a>

## boost::math::lanczos::lanczos31UDT::lanczos_sum_near_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 369 · function

```
T boost::math::lanczos::lanczos31UDT::lanczos_sum_near_1(const T & dz)
```

AST · строки 369–410

```
371 Вызывает lanczos_initializer<lanczos31UDT, T>::force_instantiate()
372 Объявляет — static const T d[30] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 11.80038544942943603508206880307972596807)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -130.6355975335626214564236363322099481079)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 676.2177719145993049893392276809256538927)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -2174.724497783850503069990936574060452057)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4869.877180638131076410069103742986502022)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -8065.744271864238179992762265472478229172)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 10245.03825618572106228191509520638651539)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -10212.83902362683215459850403668669647192)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 8110.289185383288952562767679576754140336)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -5179.310892558291062401828964000776095156)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2673.987492589052370230989109591011091273)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1118.342574651205183051884250033505609141)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 378.5812742511620662650096436471920295596)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -103.3725999812126067084828735543906768961)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 22.62913974335996321848099677797888917792)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -3.936414819950859548507275533569588041446)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.5376818198843817355682124535902641644854)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.0567827903603478957483409124122554243201)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.004545544993648879420352693271088478106482)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.0002689795568951033950042375135970897959935)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.1139493459006846530734617710847103572122e-4)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.3316581197839213921885210451302820192794e-6)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.6285613334898374028443777562554713906213e-8)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.7222145115734409070310317999856424167091e-10)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.4562976983547274766890241815002584238219e-12)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.1380593023819058919640038942493212141072e-14)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.1629663871586410129307496385264268190679e-17)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.5429994291916548849493889660077076739993e-21)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.2922682842441892106795386303084661338957e-25)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.8456967065309046044689041041336866118459e-31)), };
404 Объявляет — T result = 0;
405 Цикл — for(unsigned k = 1; k <= sizeof(d)/sizeof(d[0]); ++k)
407   Обновляет result операцией += с (-d[k-1]*dz)/(k*dz + k*k)
409 Возвращает result
```

<a id="sym-1685701"></a>

## boost::math::lanczos::lanczos31UDT::lanczos_sum_near_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 413 · function

```
T boost::math::lanczos::lanczos31UDT::lanczos_sum_near_2(const T & dz)
```

AST · строки 413–455

```
415 Вызывает lanczos_initializer<lanczos31UDT, T>::force_instantiate()
416 Объявляет — static const T d[30] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 147.9979641587472136175636384176549713358)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1638.404318611773924210055619836375434296)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 8480.981744216135641122944743711911653273)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -27274.93942104458448200467097634494071176)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 61076.98019918759324489193232276937262854)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -101158.8762737154296509560513952101409264)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 128491.1252383947174824913796141607174379)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -128087.2892038336581928787480535905496026)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 101717.5492545853663296795562084430123258)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -64957.8330410311808907869707511362206858)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 33536.59139229792478811870738772305570317)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -14026.01847115365926835980820243003785821)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4748.087094096186515212209389240715050212)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1296.477510211815971152205100242259733245)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 283.8099337545793198947620951499958085157)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -49.36969067101255103452092297769364837753)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 6.743492833270653628580811118017061581404)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.7121578704864048548351804794951487823626)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.0570092738016915476694118877057948681298)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.003373485297696102660302960722607722438643)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.0001429128843527532859999752593761934089751)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.41595867130858508233493767243236888636e-5)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.7883284669307241040059778207492255409785e-7)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.905786322462384670803148223703187214379e-9)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.5722790216999820323272452464661250331451e-11)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.1731510870832349779315841757234562309727e-13)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.2043890314358438601429048378015983874378e-16)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.6810185176079344204740000170500311171065e-20)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.3665567641131713928114853776588342403919e-24)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.1060655106553177007425710511436497259484e-29)), };
448 Объявляет — T result = 0;
449 Объявляет — T z = dz + 2;
450 Цикл — for(unsigned k = 1; k <= sizeof(d)/sizeof(d[0]); ++k)
452   Обновляет result операцией += с (-d[k-1]*dz)/(z + k*z + k*k - 1)
454 Возвращает result
```

<a id="sym-1685702"></a>

## boost::math::lanczos::lanczos31UDT::g

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 457 · function

```
double boost::math::lanczos::lanczos31UDT::g()
```

AST · строки 457–457

```
457 Возвращает 32.08066999999999779902282170951366424561
```

<a id="sym-1685703"></a>

## boost::math::lanczos::lanczos61UDT::lanczos_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 468 · function

```
T boost::math::lanczos::lanczos61UDT::lanczos_sum(const T & z)
```

AST · строки 468–541

```
470 Вызывает lanczos_initializer<lanczos61UDT, T>::force_instantiate()
471 Объявляет — using namespace boost;
472 Объявляет — static const T d[61] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2.50662827463100050241576528481104525300698674060993831662992357634229365460784197494659584)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 13349415823254323512107320481.3495396037261649201426994438803767191136434970492309775123879)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -300542621510568204264185787475.230003734889859348050696493467253861933279360152095861484548)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 3273919938390136737194044982676.40271056035622723775417608127544182097346526115858803376474)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -22989594065095806099337396006399.5874206181563663855129141706748733174902067950115092492439)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 116970582893952893160414263796102.542775878583510989850142808618916073286745084692189044738)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -459561969036479455224850813196807.283291532483532558959779434457349912822256480548436066098)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1450959909778264914956547227964788.89797179379520834974601372820249784303794436366366810477)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -3782846865486775046285288437885921.41537699732805465141128848354901016102326190612528503251)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 8305043213936355459145388670886540.09976337905520168067329932809302445437208115570138102767)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -15580988484396722546934484726970745.4927787160273626078250810989811865283255762028143642311)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 25262722284076250779006793435537600.0822901485517345545978818780090308947301031347345640449)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -35714428027687018805443603728757116.5304655170478705341887572982734901197345415291580897698)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 44334726194692443174715432419157343.2294160783772787096321009453791271387235388689346602833)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -48599573547617297831555162417695106.187829304963846482633791012658974681648157963911491985)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 47258466493366798944386359199482189.0753349196625125615316002614813737880755896979754845101)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -40913448215392412059728312039233342.142914753896559359297977982314043378636755884088383226)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 31626312914486892948769164616982902.7262756989418188077611392594232674722318027323102462687)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -21878079174441332123064991795834438.4699982361692990285700077902601657354101259411789722708)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 13567268503974326527361474986354265.3136632133935430378937191911532112778452274286122946396)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -7551494211746723529747611556474669.62996644923557605747803028485900789337467673523741066527)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 3775516572689476384052312341432597.70584966904950490541958869730702790312581801585742038997)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1696271471453637244930364711513292.79902955514107737992185368006225264329876265486853482449)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 684857608019352767999083000986166.20765273693720041519286231015176745354062413008561259139)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -248397566275708464679881624417990.410438107634139924805871051723444048539177890346227250473)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 80880368999557992138783568858556.1512378233079327986518410244522800950609595592170022878937)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -23618197945394013802495450485616.9025005749893350650829964098117490779655546610665927669729)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 6176884636893816103087134481332.06708966653493024119556843727320635285468825056891248447124)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1444348683723439589948246285262.64080678953468490544615312565485170860503207005915261691108)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 301342031656979076702313946827.961658905182634508217626783081241074250132289461989777865387)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -55959656587719766738301589651.3940625826610668990368881615587469329021742236397809951765678)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 9223339169004064297247180402.36227016155682738556103138196079389248843082157924368301293963)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1344882881571942601385730283.42710150182526891377514071881534880944872423492272147871101373)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 172841913316760599352601139.54409257740173055624405575900164401527761357324625574736896079)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -19496120443876233531343952.3802212016691702737346568192063937387825469602063310488794471653)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1920907372583710284097959.44121420322495784420169085871802458519363819782779653621724219067)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -164429314798240461613359.399597503536657962383155875723527581699785846599051112719962464604)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 12154026644351189572525.1452249886865981747374191977801688548318519692423556934568426042152)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -770443988366210815096.519382051977221101156336663806705367929328924137169970381042234329058)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 41558909851418707920.4696085656889424895313728719601503526476333404973280596225722152966128)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1890879946549708819.24562220042687554209318172044783707920086716716717574156283898330017796)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 71844996557297623.9583461685535340440524052492427928388171299145330229958643439878608673403)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -2253785109518255.55600197759875781765803818232939130127735487613049577235879610065545755637)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 57616883849355.997562563968344493719962252675875692642406455612671495250543228005045106721)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1182495730353.08218118278997948852215670614084013289033222774171548915344541249351599628436)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 19148649358.6196967288062261380599423925174178776792840639099120170800869284300966978300613)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -239779605.891370259668403359614360511661030470269478602533200704639655585967442891496784613)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2267583.00284368310957842936892685032434505866445291643236133553754152047677944820353796872)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -15749.490806784673108773558070497383604733010677027764233749920147549999361110299643477893)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 77.7059495149052727171505425584459982871343274332635726864135949842508025564999785370162956)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.261619987273930331397625130282851629108569607193781378836014468617185550622160348688297247)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.000572252321659691600529444769356185993188551770817110673186068921175991328434642504616377475)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.765167220661540041663007112207436426423746402583423562585653954743978584117929356523307954e-6)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.579179571056209077507916813937971472839851499147582627425979879366849876944438724610663401e-9)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.224804733043915149719206760378355636826808754704148660354494460792713189958510735070096991e-12)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.392711975389579343321746945135488409914483448652884894759297584020979857734289645857714768e-16)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.258603588346412049542768766878162221817684639789901440429511261589010049357907537684380983e-20)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.499992460848751668441190360024540741752242879565548017176883304716370989218399797418478685e-25)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.196211614533318174187346267877390498735734213905206562766348625767919122511096089367364025e-30)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.874722648949676363732094858062907290148733370978226751462386623191111439121706262759209573e-37)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.163907874717737848669759890242660846846105433791283903651924563157080252845636658802930428e-44)), };
535 Объявляет — T result = d[0];
536 Цикл — for(unsigned k = 1; k < sizeof(d)/sizeof(d[0]); ++k)
538   Обновляет result операцией += с d[k]/(z+(k-1))
540 Возвращает result
```

<a id="sym-1685704"></a>

## boost::math::lanczos::lanczos61UDT::lanczos_sum_expG_scaled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 544 · function

```
T boost::math::lanczos::lanczos61UDT::lanczos_sum_expG_scaled(const T & z)
```

AST · строки 544–617

```
546 Вызывает lanczos_initializer<lanczos61UDT, T>::force_instantiate()
547 Объявляет — using namespace boost;
548 Объявляет — static const T d[61] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.901751806425638853077358552989167785490911341809902155556127108480303870921448984935411583e-27)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4.80241125306810017699523302110401965428995345115391817406006361151407344955277298373661032)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -108.119283021710869401330097315436214587270846871451487282117128515476478251641970487922552)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1177.78262074811362219818923738088833932279000985161077740440010901595132448469513438139561)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -8270.43570321334374279057432173814835581983913167617217749736484999327758232081395983082867)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 42079.807161997077661752306902088979258826568702655699995911391774839958572703348502730394)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -165326.003834443330215001219988296482004968548294447320869281647211603153902436231468280089)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 521978.361504895300685499370463597042533432134369277742485307843747923127933979566742421213)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1360867.51629992863544553419296636395576666570468519805449755596254912681418267100657262281)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2987713.73338656161102517003716335104823650191612448011720936412226357385029800040631754755)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -5605212.64915921452169919008770165304171481697939254152852673009005154549681704553438450709)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 9088186.58332916818449459635132673652700922052988327069535513580836143146727832380184335474)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -12848155.5543636394746355365819800465364996596310467415907815393346205151090486190421959769)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 15949281.2867656960575878805158849857756293807220033618942867694361569866468996967761600898)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -17483546.9948295433308250581770557182576171673272450149400973735206019559576269174369907171)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 17001087.8599749419660906448951424280111036786456594738278573653160553115681287326064596964)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -14718487.0643665950346574802384331125115747311674609017568623694516187494204567579595827859)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 11377468.7255609717716845971105161298889777425898291183866813269222281486121330837791392732)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -7870571.64253038587947746661946939286858490057774448573157856145556080330153403858747655263)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4880783.08440908743641723492059912671377140680710345996273343885045364205895751515063844239)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -2716626.7992639625103140035635916455652302249897918893040695025407382316653674141983775542)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1358230.46602865696544327299659410214201327791319846880787515156343361311278133805428800255)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -610228.440751458395860905749312275043435828322076830117123636938979942213530882048883969802)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 246375.416501158654327780901087115642493055617468601787093268312234390446439555559050129729)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -89360.2599028475206119333931211015869139511677735549267100272095432140508089207221096740632)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 29096.4637987498328341260960356772198979319790332957125131055960448759586930781530063775634)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -8496.57401431514433694413130585404918350686834939156759654375188338156288564260152505382438)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2222.11523574301594407443285016240908726891841242444092960094015874546135316534057865883047)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -519.599993280949289705514822058693289933461756514489674453254304308040888101533569480646682)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 108.406868361306987817730701109400305482972790224573776407166683184990131682003417239181112)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -20.1313142142558596796857948064047373605439974799116521459977609253211918146595346493447238)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 3.31806787671783168020012913552384112429614503798293169239082032849759155847394955909684383)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.483817477111537877685595212919784447924875428848331771524426361483392903320495411973587861)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.0621793463102927384924303843912913542297042029136293808338022462765755471002366206711862637)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.00701366932085103924241526535768453911099671087892444015581511551813219720807206445462785293)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.000691040514756294308758606917671220770856269030526647010461217455799229645004351524024364997)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.591529398871361458428147660822525365922497109038495896497692806150033516658042357799869656e-4)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.437237367535177689875119370170434437030440227275583289093139147244747901678407875809020739e-5)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.277164853397051135996651958345647824709602266382721185838782221179129726200661453504250697e-6)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.149506899012035980148891401548317536032574502641368034781671941165064546410613201579653674e-7)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.68023824066463262779882895193964639544061678698791279217407325790147925675797085217462974e-9)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.258460163734186329938721529982859244969655253624066115559707985878606277800329299821882688e-10)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.810792256024669306744649981276512583535251727474303382740940985102669076169168931092026491e-12)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.207274966207031327521921078048021807442500113231320959236850963529304158700096495799022922e-13)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.425399199286327802950259994834798737777721414442095221716122926637623478450472871269742436e-15)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.688866766744198529064607574117697940084548375790020728788313274612845280173338912495478431e-17)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.862599751805643281578607291655858333628582704771553874199104377131082877406179933909898885e-19)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.815756005678735657200275584442908437977926312650210429668619446123450972547018343768177988e-21)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.566583084099007858124915716926967268295318152203932871370429534546567151650626184750291695e-23)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.279544761599725082805446124351997692260093135930731230328454667675190245860598623539891708e-25)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.941169851584987983984201821679114408126982142904386301937192011680047611188837432096199601e-28)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.205866011331040736302780507155525142187875191518455173304638008169488993406425201915370746e-30)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.27526655245712584371295491216289353976964567057707464008951584303679019796521332324352501e-33)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.208358067979444305082929004102609366169534624348056112144990933897581971394396210379638792e-36)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.808728107661779323263133007119729988596844663194254976820030366188579170595441991680169012e-40)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.141276924383478964519776436955079978012672985961918248012931336621229652792338950573694356e-43)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.930318449287651389310440021745842417218125582685428432576258687100661462527604238849332053e-48)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.179870748819321661641184169834635133045197146966203370650788171790610563029431722308057539e-52)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.705865243912790337263229413370018392321238639017433365017168104310561824133229343750737083e-58)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.3146787805734405996448268100558028857930560442377698646099945108125281507396722995748398e-64)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.589653534231618730406843260601322236697428143603814281282790370329151249078338470962782338e-72)), };
611 Объявляет — T result = d[0];
612 Цикл — for(unsigned k = 1; k < sizeof(d)/sizeof(d[0]); ++k)
614   Обновляет result операцией += с d[k]/(z+(k-1))
616 Возвращает result
```

<a id="sym-1685705"></a>

## boost::math::lanczos::lanczos61UDT::lanczos_sum_near_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 620 · function

```
T boost::math::lanczos::lanczos61UDT::lanczos_sum_near_1(const T & dz)
```

AST · строки 620–692

```
622 Вызывает lanczos_initializer<lanczos61UDT, T>::force_instantiate()
623 Объявляет — using namespace boost;
624 Объявляет — static const T d[60] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 23.2463658527729692390378860713647146932236940604550445351214987229819352880524561852919518)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -523.358012551815715084547614110229469295755088686612838322817729744722233637819564673967396)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 5701.12892340421080714956066268650092612647620400476183901625272640935853188559347587495571)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -40033.5506451901904954336453419007623117537868026994808919201793803506999271787018654246699)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 203689.884259074923009439144410340256983393397995558814367995938668111650624499963153485034)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -800270.648969745331278757692597096167418585957703057412758177038340791380011708874081291202)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 2526668.23380061659863999395867315313385499515711742092815402701950519696944982260718031476)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -6587362.57559198722630391278043503867973853468105110382293763174847657538179665571836023631)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 14462211.3454541602975917764900442754186801975533106565506542322063393991552960595701762805)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -27132375.1879227404375395522940895789625516798992585980380939378508607160857820002128106898)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 43991923.8735251977856804364757478459275087361742168436524951824945035673768875988985478116)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -62192284.0030124679010201921841372967696262036115679150017649233887633598058364494608060812)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 77203473.0770033513405070667417251568915937590689150831268228886281254637715669678358204991)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -84630180.2217173903516348977915150565994784278120192219937728967986198118628659866582594874)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 82294807.2253549409847505891112074804416229757832871133388349982640444405470371147991706317)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -71245738.2484649177928765605893043553453557808557887270209768163561363857395639001251515788)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 55073334.3180266913441333534260714059077572215147571872597651029894142803987981342430068594)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -38097984.1648990787690036742690550656061009857688125101191167768314179751258568264424911474)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 23625729.5032184580395130592017474282828236643586203914515183078852982915252442161768527976)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -13149998.4348054726172055622442157883429575511528431835657668083088902165366619827169829685)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 6574597.77221556423683199818131482663205682902023554728024972161230111356285973623550338976)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -2953848.1483469149918109110050192571921018042012905892107136410603990336401921230407043408)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1192595.29584357246380113611351829515963605337523874715861849584306265512819543347806085356)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -432553.812019608638388918135375154289816441900572658692369491476137741687213006403648722272)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 140843.215385933866391177743292449477205328233960902455943995092958295858485718885800427129)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -41128.186992679630058614841985110676526199977321524879849001760603476646382839182691529968)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 10756.2849191854701631989789887757784944313743544315113894758328432005767448056040879337769)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -2515.15559672041299884426826962296210458052543246529646213159169885444118227871246315458787)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 524.750087004805200600237632074908875763734578390662349666321453103782638818305404274166951)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -97.4468596421732493988298219295878130651986131393383646674144877163795143930682205035917965)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 16.0613108128210806736384551896802799172445298357754547684100294231532127326987175444453058)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -2.34194813526540240672426202485306862230641838409943369059203455578340880900483887447559874)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.300982934748016059399829007219431333744032924923669397318820178988611410275964499475465815)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.033950095985367909789000959795708551814461844488183964432565731809399824963680858993718525)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.00334502394288921146242772614150438404658527112198421937945605441697314216921393987758378122)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.000286333429067523984607730553301991502191011265745476190940771685897687956262049750683013485)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.211647426149364947402896718485536530479491688838087899435991994237067890628274492042231115e-4)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.134163345121302758109675190598169832775248626443483098532368562186356128620805552609175683e-5)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.723697303042715085329782938306424498336642078597508935450663080894255773653328980495047891e-7)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.329273487343139063533251321553223583999676337945788660475231347828772272134656322947906888e-8)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.12510922551028971731767784013117088894558604838820475961392154031378891971216135267744134e-9)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.392468958215589939603666430583400537413757786057185505426804034745840192914621891690369903e-11)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.100332717101049934370760667782927946803279422001380028508200697081188326364078428184546051e-12)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.205917088291197705194762747639836655808855850989058813560983717575008725393428497910009756e-14)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.333450178247893143608439314203175490705783992567107481617660357577257627854979230819461489e-16)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.417546693906616047110563550428133589051498362676394888715581845170969319500638944065594319e-18)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.394871691642184410859178529844325390739857256666676534513661579365702353214518478078730801e-20)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.274258012587811199757875927548699264063511843669070634471054184977334027224611843434000922e-22)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.135315354265459854889496635967343027244391821142592599244505313738163473730636430399785048e-24)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.455579032003288910408487905303223613382276173706542364543918076752861628464036586507967767e-27)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.99650703862462739161520123768147312466695159780582506041370833824093136783202694548427718e-30)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.1332444609228706921659395801935919548447859029572115502899861345555006827214220195650058e-32)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.100856999148765307000182397631280249632761913433008379786888200467467364474581430670889392e-35)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.39146979455613683472384690509165395074425354524713697428673406058157887065953366609738731e-39)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.683859606707931248105140296850112494069265272540298100341919970496564103098283709868586478e-43)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.450326344248604222735147147805963966503893913752040066400766411031387063854141246972061792e-47)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.870675378039492904184581895322153006461319724931909799151743284769901586333730037761678891e-52)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.341678395249272265744518787745356400350877656459401143889000625280131819505857966769964401e-57)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.152322191370871666358069530949353871960316638394428595988162174042653299702098929238880862e-63)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.285425405297633795767452984791738825078111150078605004958179057245980222485147999495352632e-71)), };
686 Объявляет — T result = 0;
687 Цикл — for(unsigned k = 1; k <= sizeof(d)/sizeof(d[0]); ++k)
689   Обновляет result операцией += с (-d[k-1]*dz)/(k*dz + k*k)
691 Возвращает result
```

<a id="sym-1685706"></a>

## boost::math::lanczos::lanczos61UDT::lanczos_sum_near_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 695 · function

```
T boost::math::lanczos::lanczos61UDT::lanczos_sum_near_2(const T & dz)
```

AST · строки 695–768

```
697 Вызывает lanczos_initializer<lanczos61UDT, T>::force_instantiate()
698 Объявляет — using namespace boost;
699 Объявляет — static const T d[60] = { static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 557.56438192770795764344217888434355281097193198928944200046501607026919782564033547346298)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -12552.748616427645475141433405567201788681683808077269330800392600825597799119572762385222)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 136741.650054039199076788077149441364242294724343897779563222338447737802381279007988884806)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -960205.223613240309942047656967301131022760634321049075674684679438471862998829007639437133)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 4885504.47588736223774859617054275229642041717942140469884121916073195308537421162982679289)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -19194501.738192166918904824982935279260356575935661514109550613809352009246483412530545583)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 60602169.8633537742937457094837494059849674261357199218329545854990149896822944801504450843)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -157997975.522506767297528502540724511908584668874487506510120462561270100749019845014382885)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 346876323.86092543685419723290495817330608574729543216092477261152247521712190505658568876)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -650770365.471136883718747607976242475416651908858429752332176373467422603953536408709972919)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1055146856.05909309330903130910708372830487315684258450293308627289334336871273080305128138)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1491682726.25614447429071368736790697283307005456720192465860871846879804207692411263924608)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1851726287.94866167094858600116562210167031458934987154557042242638980748286188183300900268)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -2029855953.68334371445800569238095379629407314338521720558391277508374519526853827142679839)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1973842002.53354868177824629525448788555435194808657489238517523691040148611221295436287925)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -1708829941.98209573247426625323314413060108441455314880934710595647408841619484540679859098)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 1320934627.12433688699625456833930317624783222321555050330381730035733198249283009357314954)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -913780636.858542526294419197161614811332299249415125108737474024007693329922089123296358727)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 566663423.929632170286007468016419798879660054391183200464733820209439185545886930103546787)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -315402880.436816230388857961460509181823167373029384218959199936902955049832392362044305869)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 157691811.550465734461741500275930418786875005567018699867961482249002625886064187146134966)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -70848085.5705405970640618473551954585013808128304384354476488268600720054598122945113512731)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 28604413.4050137708444142264980840059788755325900041515286382001704951527733220637586013815)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -10374808.7067303054787164054055989420809074792801592763124972441820101840292558840131568633)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 3378126.32016207486657791623723515804931231041318964254116390764473281291389374196880720069)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -986460.090390653140964189383080344920103075349535669020623874668558777188889544398718979744)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 257989.631187387317948158483575125380011593209850756066176921901006833159795100137743395985)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -60326.0391159227288325790327830741260824763549807922845004854215660451399733578621565837087)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 12586.1375399649496159880821645216260841794563919652590583420570326276086323953958907053394)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -2337.26417330316922535871922886167444795452055677161063205953141105726549966801856628447293)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 385.230745012608736644117458716226876976056390433401632749144285378123105481506733917763829)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -56.1716559403731491675970177460841997333796694857076749852739159067307309470690838101179615)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 7.21907953468550196348585224042498727840087634483369357697580053424523903859773769748599575)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.814293485887386870805786409956942772883474224091975496298369877683530509729332902182019049)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.0802304419995150047616460464220884371214157889148846405799324851793571580868840034085001373)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.00686771095380619535195996193943858680694970000948742557733102777115482017857981277171196115)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.000507636621977556438232617777542864427109623356049335590894564220687567763620803789858345916)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.32179095465362720747836116655088181481893063531138957363431280817392443948706754917605911e-4)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.173578890579848508947329833426585354230744194615295570820295052665075101971588563893718407e-5)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.789762880006288893888161070734302768702358633525134582027140158619195373770299678322596835e-7)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.300074637200885066788470310738617992259402710843493097610337134266720909870967550606601658e-8)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.941337297619721713151110244242536308266701344868601679868536153775533330272973088246835359e-10)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.24064815013182536657310186836079333949814111498828401548170442715552017773994482539471456e-11)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.493892399304811910466345686492277504628763169549384435563232052965821874553923373100791477e-13)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.799780678476644196901221989475355609743387528732994566453160178199295104357319723742820593e-15)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.100148627870893347527249092785257443532967736956154251497569191947184705954310833302770086e-16)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.947100256812658897084619699699028861352615460106539259289295071616221848196411749449858071e-19)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.657808193528898116367845405906343884364280888644748907819280236995018351085371701094007759e-21)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.324554050057463845012469010247790763753999056976705084126950591088538742509983426730851614e-23)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.10927068902162908990029309141242256163212535730975970310918370355165185052827948996110107e-25)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.239012340507870646690121104637467232366271566488184795459093215303237974655782634371712486e-28)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.31958700972990573259359660326375143524864710953063781494908314884519046349402409667329667e-31)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.241905641292988284384362036555782113275737930713192053073501265726048089991747342247551645e-34)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.93894080230619233745797029179332447129464915420290457418429337322820997038069119047864035e-38)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.164023814025085488413251990798690797467351995518990067783355251949198292596815470576539877e-41)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.108010831192689925518484618970761942019888832176355541674171850211917230280206410356465451e-45)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.208831600642796805563854019033577205240227465154130766898180386564934443551840379116390645e-50)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.819516067465171848863933747691434138146789031214932473898084756489529673230665363014007306e-56)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, 0.365344970579318347488211604761724311582675708113250505307342682118101409913523622073678179e-62)), static_cast<T>(BOOST_MATH_HUGE_CONSTANT(T, 150, -0.684593199208628857931267904308244537968349564351534581234005234847904343404822808648361291e-70)), };
761 Объявляет — T result = 0;
762 Объявляет — T z = dz + 2;
763 Цикл — for(unsigned k = 1; k <= sizeof(d)/sizeof(d[0]); ++k)
765   Обновляет result операцией += с (-d[k-1]*dz)/(z + k*z + k*k - 1)
767 Возвращает result
```

<a id="sym-1685707"></a>

## boost::math::lanczos::lanczos61UDT::g

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/detail/big_lanczos.hpp, строка 770 · function

```
double boost::math::lanczos::lanczos61UDT::g()
```

AST · строки 770–770

```
770 Возвращает 63.19215200000000010049916454590857028961181640625
```

<a id="sym-1685708"></a>

## fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 41 · function

```
mpfr_class fabs(const mpfr_class & v)
```

Возвращает результат abs с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает abs(v)
```

<a id="sym-1685709"></a>

## fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 46 · function

```
mpfr_class fabs(const __gmp_expr<T,U> & v)
```

AST · строки 46–49

```
48 Возвращает abs(static_cast<mpfr_class>(v))
```

<a id="sym-1685710"></a>

## pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 51 · function

```
mpfr_class pow(const mpfr_class & b,const mpfr_class & e)
```

AST · строки 51–56

```
53 Объявляет — mpfr_class result;
54 Вызывает mpfr_pow(result.__get_mp(), b.__get_mp(), e.__get_mp(), GMP_RNDN)
55 Возвращает result
```

<a id="sym-1685711"></a>

## ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 64 · function

```
mpfr_class ldexp(const mpfr_class & v,int e)
```

AST · строки 64–70

```
67 Объявляет — mpfr_class result(v);
68 Вызывает mpfr_set_exp(result.__get_mp(), e)
69 Возвращает result
```

<a id="sym-1685712"></a>

## ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 72 · function

```
mpfr_class ldexp(const __gmp_expr<T,U> & v,int e)
```

AST · строки 72–75

```
74 Возвращает ldexp(static_cast<mpfr_class>(v), e)
```

<a id="sym-1685713"></a>

## frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 77 · function

```
mpfr_class frexp(const mpfr_class & v,int * expon)
```

AST · строки 77–84

```
79 Объявляет — int e = mpfr_get_exp(v.__get_mp());
80 Объявляет — mpfr_class result(v);
81 Вызывает mpfr_set_exp(result.__get_mp(), 0)
82 Записывает в *expon значение e
83 Возвращает result
```

<a id="sym-1685714"></a>

## frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 86 · function

```
mpfr_class frexp(const __gmp_expr<T,U> & v,int * expon)
```

AST · строки 86–89

```
88 Возвращает frexp(static_cast<mpfr_class>(v), expon)
```

<a id="sym-1685715"></a>

## fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 91 · function

```
mpfr_class fmod(const mpfr_class & v1,const mpfr_class & v2)
```

AST · строки 91–99

```
93 Объявляет — mpfr_class n;
94 Если (v1 < 0)
95   Записывает в n значение ceil(v1 / v2)
96 Иначе
97   Записывает в n значение floor(v1 / v2)
98 Возвращает v1 - n * v2
```

<a id="sym-1685716"></a>

## fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 101 · function

```
mpfr_class fmod(const __gmp_expr<T,U> & v1,const __gmp_expr<V,W> & v2)
```

AST · строки 101–104

```
103 Возвращает fmod(static_cast<mpfr_class>(v1), static_cast<mpfr_class>(v2))
```

<a id="sym-1685717"></a>

## modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 107 · function

```
mpfr_class modf(const mpfr_class & v,long long * ipart,const Policy & pol)
```

AST · строки 107–111

```
109 Записывает в *ipart значение lltrunc(v, pol)
110 Возвращает v - boost::math::tools::real_cast<mpfr_class>(*ipart)
```

<a id="sym-1685718"></a>

## modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 113 · function

```
mpfr_class modf(const __gmp_expr<T,U> & v,long long * ipart,const Policy & pol)
```

AST · строки 113–116

```
115 Возвращает modf(static_cast<mpfr_class>(v), ipart, pol)
```

<a id="sym-1685719"></a>

## iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 119 · function

```
int iround(mpfr_class const & x,const Policy &)
```

AST с фрагментами · строки 119–122

```
121 Возвращает boost::math::tools::real_cast<int>(boost::math::round(x, typename boost::math::policies::normalise<Policy, boost::math::policies::rounding_error< boost::math::policies::throw_on_error> >::type()))
```

<a id="sym-1685720"></a>

## iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 124 · function

```
int iround(__gmp_expr<T,U> const & x,const Policy & pol)
```

AST · строки 124–127

```
126 Возвращает iround(static_cast<mpfr_class>(x), pol)
```

<a id="sym-1685721"></a>

## lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 130 · function

```
long lround(mpfr_class const & x,const Policy &)
```

AST с фрагментами · строки 130–133

```
132 Возвращает boost::math::tools::real_cast<long>(boost::math::round(x, typename boost::math::policies::normalise<Policy, boost::math::policies::rounding_error< boost::math::policies::throw_on_error> >::type()))
```

<a id="sym-1685722"></a>

## lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 135 · function

```
long lround(__gmp_expr<T,U> const & x,const Policy & pol)
```

AST · строки 135–138

```
137 Возвращает lround(static_cast<mpfr_class>(x), pol)
```

<a id="sym-1685723"></a>

## llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 141 · function

```
long long llround(mpfr_class const & x,const Policy &)
```

AST с фрагментами · строки 141–144

```
143 Возвращает boost::math::tools::real_cast<long long>(boost::math::round(x, typename boost::math::policies::normalise<Policy, boost::math::policies::rounding_error< boost::math::policies::throw_on_error> >::type()))
```

<a id="sym-1685724"></a>

## llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 146 · function

```
long long llround(__gmp_expr<T,U> const & x,const Policy & pol)
```

AST · строки 146–149

```
148 Возвращает llround(static_cast<mpfr_class>(x), pol)
```

<a id="sym-1685725"></a>

## itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 152 · function

```
int itrunc(mpfr_class const & x,const Policy &)
```

AST с фрагментами · строки 152–155

```
154 Возвращает boost::math::tools::real_cast<int>(boost::math::trunc(x, typename boost::math::policies::normalise<Policy, boost::math::policies::rounding_error< boost::math::policies::throw_on_error> >::type()))
```

<a id="sym-1685726"></a>

## itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 157 · function

```
int itrunc(__gmp_expr<T,U> const & x,const Policy & pol)
```

AST · строки 157–160

```
159 Возвращает itrunc(static_cast<mpfr_class>(x), pol)
```

<a id="sym-1685727"></a>

## ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 163 · function

```
long ltrunc(mpfr_class const & x,const Policy &)
```

AST с фрагментами · строки 163–166

```
165 Возвращает boost::math::tools::real_cast<long>(boost::math::trunc(x, typename boost::math::policies::normalise<Policy, boost::math::policies::rounding_error< boost::math::policies::throw_on_error> >::type()))
```

<a id="sym-1685728"></a>

## ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 168 · function

```
long ltrunc(__gmp_expr<T,U> const & x,const Policy & pol)
```

AST · строки 168–171

```
170 Возвращает ltrunc(static_cast<mpfr_class>(x), pol)
```

<a id="sym-1685729"></a>

## lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 174 · function

```
long long lltrunc(mpfr_class const & x,const Policy &)
```

AST с фрагментами · строки 174–177

```
176 Возвращает boost::math::tools::real_cast<long long>(boost::math::trunc(x, typename boost::math::policies::normalise<Policy, boost::math::policies::rounding_error< boost::math::policies::throw_on_error> >::type()))
```

<a id="sym-1685730"></a>

## lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 179 · function

```
long long lltrunc(__gmp_expr<T,U> const & x,const Policy & pol)
```

AST · строки 179–182

```
181 Возвращает lltrunc(static_cast<mpfr_class>(x), pol)
```

<a id="sym-1685731"></a>

## boost::math::lanczos::mpfr_lanczos::lanczos_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 207 · function

```
mpfr_class boost::math::lanczos::mpfr_lanczos::lanczos_sum(const mpfr_class & z)
```

AST · строки 207–218

```
209 Объявляет — unsigned long p = z.get_dprec();
210 Если (p <= 72)
211   Возвращает lanczos13UDT::lanczos_sum(z)
212 Иначе
212   Если (p <= 120)
213     Возвращает lanczos22UDT::lanczos_sum(z)
214   Иначе
214     Если (p <= 170)
215       Возвращает lanczos31UDT::lanczos_sum(z)
216     Иначе
217       Возвращает lanczos61UDT::lanczos_sum(z)
```

<a id="sym-1685732"></a>

## boost::math::lanczos::mpfr_lanczos::lanczos_sum_expG_scaled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 219 · function

```
mpfr_class boost::math::lanczos::mpfr_lanczos::lanczos_sum_expG_scaled(const mpfr_class & z)
```

AST · строки 219–230

```
221 Объявляет — unsigned long p = z.get_dprec();
222 Если (p <= 72)
223   Возвращает lanczos13UDT::lanczos_sum_expG_scaled(z)
224 Иначе
224   Если (p <= 120)
225     Возвращает lanczos22UDT::lanczos_sum_expG_scaled(z)
226   Иначе
226     Если (p <= 170)
227       Возвращает lanczos31UDT::lanczos_sum_expG_scaled(z)
228     Иначе
229       Возвращает lanczos61UDT::lanczos_sum_expG_scaled(z)
```

<a id="sym-1685733"></a>

## boost::math::lanczos::mpfr_lanczos::lanczos_sum_near_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 231 · function

```
mpfr_class boost::math::lanczos::mpfr_lanczos::lanczos_sum_near_1(const mpfr_class & z)
```

AST · строки 231–242

```
233 Объявляет — unsigned long p = z.get_dprec();
234 Если (p <= 72)
235   Возвращает lanczos13UDT::lanczos_sum_near_1(z)
236 Иначе
236   Если (p <= 120)
237     Возвращает lanczos22UDT::lanczos_sum_near_1(z)
238   Иначе
238     Если (p <= 170)
239       Возвращает lanczos31UDT::lanczos_sum_near_1(z)
240     Иначе
241       Возвращает lanczos61UDT::lanczos_sum_near_1(z)
```

<a id="sym-1685734"></a>

## boost::math::lanczos::mpfr_lanczos::lanczos_sum_near_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 243 · function

```
mpfr_class boost::math::lanczos::mpfr_lanczos::lanczos_sum_near_2(const mpfr_class & z)
```

AST · строки 243–254

```
245 Объявляет — unsigned long p = z.get_dprec();
246 Если (p <= 72)
247   Возвращает lanczos13UDT::lanczos_sum_near_2(z)
248 Иначе
248   Если (p <= 120)
249     Возвращает lanczos22UDT::lanczos_sum_near_2(z)
250   Иначе
250     Если (p <= 170)
251       Возвращает lanczos31UDT::lanczos_sum_near_2(z)
252     Иначе
253       Возвращает lanczos61UDT::lanczos_sum_near_2(z)
```

<a id="sym-1685735"></a>

## boost::math::lanczos::mpfr_lanczos::g

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 255 · function

```
mpfr_class boost::math::lanczos::mpfr_lanczos::g()
```

AST · строки 255–266

```
257 Объявляет — unsigned long p = mpfr_class::get_dprec();
258 Если (p <= 72)
259   Возвращает lanczos13UDT::g()
260 Иначе
260   Если (p <= 120)
261     Возвращает lanczos22UDT::g()
262   Иначе
262     Если (p <= 170)
263       Возвращает lanczos31UDT::g()
264     Иначе
265       Возвращает lanczos61UDT::g()
```

<a id="sym-1685736"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 300 · function

```
int boost::math::tools::digits(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr_class))
```

Возвращает результат mpfr_class::get_dprec без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает mpfr_class::get_dprec()
```

<a id="sym-1685737"></a>

## boost::math::tools::detail::convert_to_long_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 308 · function

```
void boost::math::tools::detail::convert_to_long_result(mpfr_class const & r,Integer & result)
```

AST · строки 308–321

```
310 Записывает в result значение 0
311 Объявляет — I last_result(0);
312 Объявляет — mpfr_class t(r);
313 Объявляет — double term;
314 Тело цикла — do
316   Записывает в term значение real_cast<double>(t)
317   Записывает в last_result значение result
318   Обновляет result операцией += с static_cast<I>(term)
319   Обновляет t операцией -= с term
314 Условие продолжения — (result != last_result)
```

<a id="sym-1685738"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 326 · function

```
mpfr_class boost::math::tools::real_cast(long long t)
```

AST · строки 326–343

```
328 Объявляет — mpfr_class result;
329 Объявляет — int expon = 0;
330 Объявляет — int sign = 1;
331 Если (t < 0)
333   Записывает в sign значение -1
334   Записывает в t значение -t
336 Цикл с условием — while(t)
338   Обновляет result операцией += с ldexp(static_cast<double>(t & 0xffffL), expon)
339   Обновляет expon операцией += с 32
340   Обновляет t операцией >>= с 32
342 Возвращает result * sign
```

<a id="sym-1685739"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 345 · function

```
unsigned boost::math::tools::real_cast(mpfr_class t)
```

Возвращает результат t.get_ui без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает t.get_ui()
```

<a id="sym-1685740"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 350 · function

```
int boost::math::tools::real_cast(mpfr_class t)
```

Возвращает результат t.get_si без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает t.get_si()
```

<a id="sym-1685741"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 355 · function

```
double boost::math::tools::real_cast(mpfr_class t)
```

Возвращает результат t.get_d без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает t.get_d()
```

<a id="sym-1685742"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 360 · function

```
float boost::math::tools::real_cast(mpfr_class t)
```

AST · строки 360–363

```
362 Возвращает static_cast<float>(t.get_d())
```

<a id="sym-1685743"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 365 · function

```
long boost::math::tools::real_cast(mpfr_class t)
```

AST · строки 365–370

```
367 Объявляет — long result;
368 Вызывает detail::convert_to_long_result(t, result)
369 Возвращает result
```

<a id="sym-1685744"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 372 · function

```
long long boost::math::tools::real_cast(mpfr_class t)
```

AST · строки 372–377

```
374 Объявляет — long long result;
375 Вызывает detail::convert_to_long_result(t, result)
376 Возвращает result
```

<a id="sym-1685745"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 380 · function

```
mpfr_class boost::math::tools::max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr_class))
```

AST · строки 380–391

```
382 Объявляет — static bool has_init = false;
383 Объявляет — static mpfr_class val;
384 Если (!has_init)
386   Записывает в val значение 0.5
387   Вызывает mpfr_set_exp(val.__get_mp(), mpfr_get_emax())
388   Записывает в has_init значение true
390 Возвращает val
```

<a id="sym-1685746"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 394 · function

```
mpfr_class boost::math::tools::min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr_class))
```

AST · строки 394–405

```
396 Объявляет — static bool has_init = false;
397 Объявляет — static mpfr_class val;
398 Если (!has_init)
400   Записывает в val значение 0.5
401   Вызывает mpfr_set_exp(val.__get_mp(), mpfr_get_emin())
402   Записывает в has_init значение true
404 Возвращает val
```

<a id="sym-1685747"></a>

## boost::math::tools::log_max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 408 · function

```
mpfr_class boost::math::tools::log_max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr_class))
```

AST · строки 408–418

```
410 Объявляет — static bool has_init = false;
411 Объявляет — static mpfr_class val = max_value<mpfr_class>();
412 Если (!has_init)
414   Записывает в val значение log(val)
415   Записывает в has_init значение true
417 Возвращает val
```

<a id="sym-1685748"></a>

## boost::math::tools::log_min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 421 · function

```
mpfr_class boost::math::tools::log_min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr_class))
```

AST · строки 421–431

```
423 Объявляет — static bool has_init = false;
424 Объявляет — static mpfr_class val = max_value<mpfr_class>();
425 Если (!has_init)
427   Записывает в val значение log(val)
428   Записывает в has_init значение true
430 Возвращает val
```

<a id="sym-1685749"></a>

## boost::math::tools::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 434 · function

```
mpfr_class boost::math::tools::epsilon(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr_class))
```

AST · строки 434–437

```
436 Возвращает ldexp(mpfr_class(1), 1-boost::math::policies::digits<mpfr_class, boost::math::policies::policy<> >())
```

<a id="sym-1685750"></a>

## boost::math::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 452 · function

```
mpfr_class boost::math::skewness(const extreme_value_distribution<mpfr_class,Policy> &)
```

AST · строки 452–463

```
458 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
459   Операция — static_assert(sizeof(Policy) == 0, "mpfr skewness can not be calculated in standalone mode");
462 Возвращает static_cast<mpfr_class>("1.1395470994046486574927930193898461120875997958366")
```

<a id="sym-1685751"></a>

## boost::math::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 466 · function

```
mpfr_class boost::math::skewness(const rayleigh_distribution<mpfr_class,Policy> &)
```

AST · строки 466–476

```
469 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
470   Операция — static_assert(sizeof(Policy) == 0, "mpfr skewness can not be calculated in standalone mode");
473 Возвращает static_cast<mpfr_class>("0.63111065781893713819189935154422777984404221106391")
```

<a id="sym-1685752"></a>

## boost::math::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 479 · function

```
mpfr_class boost::math::kurtosis(const rayleigh_distribution<mpfr_class,Policy> &)
```

AST · строки 479–490

```
482 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
483   Операция — static_assert(sizeof(Policy) == 0, "mpfr kurtosis can not be calculated in standalone mode");
486 Возвращает static_cast<mpfr_class>("3.2450893006876380628486604106197544154170667057995")
```

<a id="sym-1685753"></a>

## boost::math::kurtosis_excess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 493 · function

```
mpfr_class boost::math::kurtosis_excess(const rayleigh_distribution<mpfr_class,Policy> &)
```

AST · строки 493–504

```
497 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
498   Операция — static_assert(sizeof(Policy) == 0, "mpfr excess kurtosis can not be calculated in standalone mode");
501 Возвращает static_cast<mpfr_class>("0.2450893006876380628486604106197544154170667057995")
```

<a id="sym-1685754"></a>

## boost::math::detail::digamma_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 512 · function

```
mpfr_class boost::math::detail::digamma_imp(mpfr_class x,const std::integral_constant<int,0> *,const Policy & pol)
```

AST с фрагментами · строки 512–546

```
518 Объявляет — BOOST_MATH_STD_USING // ADL of std functions. mpfr_class result = 0;
524 Если (x < 0)
527   Записывает в x значение 1 - x
529   Объявляет — mpfr_class remainder = x - floor(x);
531   Если (remainder > 0.5)
533     Обновляет remainder операцией -= с 1
538   Если (remainder == 0)
540     Возвращает policies::raise_pole_error<mpfr_class>("boost::math::digamma<%1%>(%1%)", nullptr, (1-x), pol)
542   Записывает в result значение constants::pi<mpfr_class>() / tan(constants::pi<mpfr_class>() * remainder)
544 Обновляет result операцией += с big_digamma(x)
545 Возвращает result
```

<a id="sym-1685755"></a>

## boost::math::detail::erf_inv_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 552 · function

```
mpfr_class boost::math::detail::erf_inv_imp(const mpfr_class & p,const mpfr_class & q,const Policy &,const std::integral_constant<int,64> *)
```

AST с фрагментами · строки 552–806

```
554 Объявляет — BOOST_MATH_STD_USING // for ADL of std names. mpfr_class result = 0;
558 Если (p <= 0.5)
572   Объявляет — static const float Y = 0.0891314744949340820313f;
573   Объявляет — static const mpfr_class P[] = { -0.000508781949658280665617, -0.00836874819741736770379, 0.0334806625409744615033, -0.0126926147662974029034, -0.0365637971411762664006, 0.0219878681111168899165, 0.00822687874676915743155, -0.00538772965071242932965 };
583   Объявляет — static const mpfr_class Q[] = { 1, -0.970005043303290640362, -1.56574558234175846809, 1.56221558398423026363, 0.662328840472002992063, -0.71228902341542847553, -0.0527396382340099713954, 0.0795283687341571680018, -0.00233393759374190016776, 0.000886216390456424707504 };
595   Объявляет — mpfr_class g = p * (p + 10);
596   Объявляет — mpfr_class r = tools::evaluate_polynomial(P, p) / tools::evaluate_polynomial(Q, p);
597   Записывает в result значение g * Y + g * r
599 Иначе
599   Если (q >= 0.25)
613     Объявляет — static const float Y = 2.249481201171875f;
614     Объявляет — static const mpfr_class P[] = { -0.202433508355938759655, 0.105264680699391713268, 8.37050328343119927838, 17.6447298408374015486, -18.8510648058714251895, -44.6382324441786960818, 17.445385985570866523, 21.1294655448340526258, -3.67192254707729348546 };
625     Объявляет — static const mpfr_class Q[] = { 1, 6.24264124854247537712, 3.9713437953343869095, -28.6608180499800029974, -20.1432634680485188801, 48.5609213108739935468, 10.8268667355460159008, -22.6436933413139721736, 1.72114765761200282724 };
636     Объявляет — mpfr_class g = sqrt(-2 * log(q));
637     Объявляет — mpfr_class xs = q - 0.25;
638     Объявляет — mpfr_class r = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
639     Записывает в result значение g / (Y + r)
641   Иначе
662     Объявляет — mpfr_class x = sqrt(-log(q));
663     Если (x < 3)
666       Объявляет — static const float Y = 0.807220458984375f;
667       Объявляет — static const mpfr_class P[] = { -0.131102781679951906451, -0.163794047193317060787, 0.117030156341995252019, 0.387079738972604337464, 0.337785538912035898924, 0.142869534408157156766, 0.0290157910005329060432, 0.00214558995388805277169, -0.679465575181126350155e-6, 0.285225331782217055858e-7, -0.681149956853776992068e-9 };
680       Объявляет — static const mpfr_class Q[] = { 1, 3.46625407242567245975, 5.38168345707006855425, 4.77846592945843778382, 2.59301921623620271374, 0.848854343457902036425, 0.152264338295331783612, 0.01105924229346489121 };
690       Объявляет — mpfr_class xs = x - 1.125;
691       Объявляет — mpfr_class R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
692       Записывает в result значение Y * x + R * x
694     Иначе
694       Если (x < 6)
697         Объявляет — static const float Y = 0.93995571136474609375f;
698         Объявляет — static const mpfr_class P[] = { -0.0350353787183177984712, -0.00222426529213447927281, 0.0185573306514231072324, 0.00950804701325919603619, 0.00187123492819559223345, 0.000157544617424960554631, 0.460469890584317994083e-5, -0.230404776911882601748e-9, 0.266339227425782031962e-11 };
709         Объявляет — static const mpfr_class Q[] = { 1, 1.3653349817554063097, 0.762059164553623404043, 0.220091105764131249824, 0.0341589143670947727934, 0.00263861676657015992959, 0.764675292302794483503e-4 };
718         Объявляет — mpfr_class xs = x - 3;
719         Объявляет — mpfr_class R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
720         Записывает в result значение Y * x + R * x
722       Иначе
722         Если (x < 18)
725           Объявляет — static const float Y = 0.98362827301025390625f;
726           Объявляет — static const mpfr_class P[] = { -0.0167431005076633737133, -0.00112951438745580278863, 0.00105628862152492910091, 0.000209386317487588078668, 0.149624783758342370182e-4, 0.449696789927706453732e-6, 0.462596163522878599135e-8, -0.281128735628831791805e-13, 0.99055709973310326855e-16 };
737           Объявляет — static const mpfr_class Q[] = { 1, 0.591429344886417493481, 0.138151865749083321638, 0.0160746087093676504695, 0.000964011807005165528527, 0.275335474764726041141e-4, 0.282243172016108031869e-6 };
746           Объявляет — mpfr_class xs = x - 6;
747           Объявляет — mpfr_class R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
748           Записывает в result значение Y * x + R * x
750         Иначе
750           Если (x < 44)
753             Объявляет — static const float Y = 0.99714565277099609375f;
754             Объявляет — static const mpfr_class P[] = { -0.0024978212791898131227, -0.779190719229053954292e-5, 0.254723037413027451751e-4, 0.162397777342510920873e-5, 0.396341011304801168516e-7, 0.411632831190944208473e-9, 0.145596286718675035587e-11, -0.116765012397184275695e-17 };
764             Объявляет — static const mpfr_class Q[] = { 1, 0.207123112214422517181, 0.0169410838120975906478, 0.000690538265622684595676, 0.145007359818232637924e-4, 0.144437756628144157666e-6, 0.509761276599778486139e-9 };
773             Объявляет — mpfr_class xs = x - 18;
774             Объявляет — mpfr_class R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
775             Записывает в result значение Y * x + R * x
777           Иначе
780             Объявляет — static const float Y = 0.99941349029541015625f;
781             Объявляет — static const mpfr_class P[] = { -0.000539042911019078575891, -0.28398759004727721098e-6, 0.899465114892291446442e-6, 0.229345859265920864296e-7, 0.225561444863500149219e-9, 0.947846627503022684216e-12, 0.135880130108924861008e-14, -0.348890393399948882918e-21 };
791             Объявляет — static const mpfr_class Q[] = { 1, 0.0845746234001899436914, 0.00282092984726264681981, 0.468292921940894236786e-4, 0.399968812193862100054e-6, 0.161809290887904476097e-8, 0.231558608310259605225e-11 };
800             Объявляет — mpfr_class xs = x - 44;
801             Объявляет — mpfr_class R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
802             Записывает в result значение Y * x + R * x
805 Возвращает result
```

<a id="sym-1685756"></a>

## boost::math::detail::bessel_i0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 808 · function

```
mpfr_class boost::math::detail::bessel_i0(mpfr_class x)
```

AST с фрагментами · строки 808–885

```
810 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
811   Операция — static_assert(sizeof(x) == 0, "mpfr bessel_i0 can not be calculated in standalone mode");
814 Объявляет — static const mpfr_class P1[] = { static_cast<mpfr_class>("-2.2335582639474375249e+15"), static_cast<mpfr_class>("-5.5050369673018427753e+14"), static_cast<mpfr_class>("-3.2940087627407749166e+13"), static_cast<mpfr_class>("-8.4925101247114157499e+11"), static_cast<mpfr_class>("-1.1912746104985237192e+10"), static_cast<mpfr_class>("-1.0313066708737980747e+08"), static_cast<mpfr_class>("-5.9545626019847898221e+05"), static_cast<mpfr_class>("-2.4125195876041896775e+03"), static_cast<mpfr_class>("-7.0935347449210549190e+00"), static_cast<mpfr_class>("-1.5453977791786851041e-02"), static_cast<mpfr_class>("-2.5172644670688975051e-05"), static_cast<mpfr_class>("-3.0517226450451067446e-08"), static_cast<mpfr_class>("-2.6843448573468483278e-11"), static_cast<mpfr_class>("-1.5982226675653184646e-14"), static_cast<mpfr_class>("-5.2487866627945699800e-18"), };
831 Объявляет — static const mpfr_class Q1[] = { static_cast<mpfr_class>("-2.2335582639474375245e+15"), static_cast<mpfr_class>("7.8858692566751002988e+12"), static_cast<mpfr_class>("-1.2207067397808979846e+10"), static_cast<mpfr_class>("1.0377081058062166144e+07"), static_cast<mpfr_class>("-4.8527560179962773045e+03"), static_cast<mpfr_class>("1.0"), };
839 Объявляет — static const mpfr_class P2[] = { static_cast<mpfr_class>("-2.2210262233306573296e-04"), static_cast<mpfr_class>("1.3067392038106924055e-02"), static_cast<mpfr_class>("-4.4700805721174453923e-01"), static_cast<mpfr_class>("5.5674518371240761397e+00"), static_cast<mpfr_class>("-2.3517945679239481621e+01"), static_cast<mpfr_class>("3.1611322818701131207e+01"), static_cast<mpfr_class>("-9.6090021968656180000e+00"), };
848 Объявляет — static const mpfr_class Q2[] = { static_cast<mpfr_class>("-5.5194330231005480228e-04"), static_cast<mpfr_class>("3.2547697594819615062e-02"), static_cast<mpfr_class>("-1.1151759188741312645e+00"), static_cast<mpfr_class>("1.3982595353892851542e+01"), static_cast<mpfr_class>("-6.0228002066743340583e+01"), static_cast<mpfr_class>("8.5539563258012929600e+01"), static_cast<mpfr_class>("-3.1446690275135491500e+01"), static_cast<mpfr_class>("1.0"), };
858 Объявляет — mpfr_class value, factor, r;
860 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::tools;
863 Если (x < 0)
865   Записывает в x значение -x
867 Если (x == 0)
869   Возвращает static_cast<mpfr_class>(1)
871 Если (x <= 15)
873   Объявляет — mpfr_class y = x * x;
874   Записывает в value значение evaluate_polynomial(P1, y) / evaluate_polynomial(Q1, y)
876 Иначе
878   Объявляет — mpfr_class y = 1 / x - mpfr_class(1) / 15;
879   Записывает в r значение evaluate_polynomial(P2, y) / evaluate_polynomial(Q2, y)
880   Записывает в factor значение exp(x) / sqrt(x)
881   Записывает в value значение factor * r
884 Возвращает value
```

<a id="sym-1685757"></a>

## boost::math::detail::bessel_i1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpfr.hpp, строка 887 · function

```
mpfr_class boost::math::detail::bessel_i1(mpfr_class x)
```

AST с фрагментами · строки 887–963

```
889 Объявляет — static const mpfr_class P1[] = { static_cast<mpfr_class>("-1.4577180278143463643e+15"), static_cast<mpfr_class>("-1.7732037840791591320e+14"), static_cast<mpfr_class>("-6.9876779648010090070e+12"), static_cast<mpfr_class>("-1.3357437682275493024e+11"), static_cast<mpfr_class>("-1.4828267606612366099e+09"), static_cast<mpfr_class>("-1.0588550724769347106e+07"), static_cast<mpfr_class>("-5.1894091982308017540e+04"), static_cast<mpfr_class>("-1.8225946631657315931e+02"), static_cast<mpfr_class>("-4.7207090827310162436e-01"), static_cast<mpfr_class>("-9.1746443287817501309e-04"), static_cast<mpfr_class>("-1.3466829827635152875e-06"), static_cast<mpfr_class>("-1.4831904935994647675e-09"), static_cast<mpfr_class>("-1.1928788903603238754e-12"), static_cast<mpfr_class>("-6.5245515583151902910e-16"), static_cast<mpfr_class>("-1.9705291802535139930e-19"), };
906 Объявляет — static const mpfr_class Q1[] = { static_cast<mpfr_class>("-2.9154360556286927285e+15"), static_cast<mpfr_class>("9.7887501377547640438e+12"), static_cast<mpfr_class>("-1.4386907088588283434e+10"), static_cast<mpfr_class>("1.1594225856856884006e+07"), static_cast<mpfr_class>("-5.1326864679904189920e+03"), static_cast<mpfr_class>("1.0"), };
914 Объявляет — static const mpfr_class P2[] = { static_cast<mpfr_class>("1.4582087408985668208e-05"), static_cast<mpfr_class>("-8.9359825138577646443e-04"), static_cast<mpfr_class>("2.9204895411257790122e-02"), static_cast<mpfr_class>("-3.4198728018058047439e-01"), static_cast<mpfr_class>("1.3960118277609544334e+00"), static_cast<mpfr_class>("-1.9746376087200685843e+00"), static_cast<mpfr_class>("8.5591872901933459000e-01"), static_cast<mpfr_class>("-6.0437159056137599999e-02"), };
924 Объявляет — static const mpfr_class Q2[] = { static_cast<mpfr_class>("3.7510433111922824643e-05"), static_cast<mpfr_class>("-2.2835624489492512649e-03"), static_cast<mpfr_class>("7.4212010813186530069e-02"), static_cast<mpfr_class>("-8.5017476463217924408e-01"), static_cast<mpfr_class>("3.2593714889036996297e+00"), static_cast<mpfr_class>("-3.8806586721556593450e+00"), static_cast<mpfr_class>("1.0"), };
933 Объявляет — mpfr_class value, factor, r, w;
935 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::tools;
938 Записывает в w значение abs(x)
939 Если (x == 0)
941   Возвращает static_cast<mpfr_class>(0)
943 Если (w <= 15)
945   Объявляет — mpfr_class y = x * x;
946   Записывает в r значение evaluate_polynomial(P1, y) / evaluate_polynomial(Q1, y)
947   Записывает в factor значение w
948   Записывает в value значение factor * r
950 Иначе
952   Объявляет — mpfr_class y = 1 / w - mpfr_class(1) / 15;
953   Записывает в r значение evaluate_polynomial(P2, y) / evaluate_polynomial(Q2, y)
954   Записывает в factor значение exp(w) / sqrt(w)
955   Записывает в value значение factor * r
958 Если (x < 0)
960   Обновляет value операцией *= с -value
962 Возвращает value
```

<a id="sym-1685758"></a>

## mpfr::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 46 · function

```
mpreal mpfr::operator +(const mpreal & r,const T & t)
```

AST · строки 46–46

```
46 Возвращает r + mpreal(t)
```

<a id="sym-1685759"></a>

## mpfr::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 48 · function

```
mpreal mpfr::operator -(const mpreal & r,const T & t)
```

AST · строки 48–48

```
48 Возвращает r - mpreal(t)
```

<a id="sym-1685760"></a>

## mpfr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 50 · function

```
mpreal mpfr::operator *(const mpreal & r,const T & t)
```

AST · строки 50–50

```
50 Возвращает r * mpreal(t)
```

<a id="sym-1685761"></a>

## mpfr::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 52 · function

```
mpreal mpfr::operator /(const mpreal & r,const T & t)
```

AST · строки 52–52

```
52 Возвращает r / mpreal(t)
```

<a id="sym-1685762"></a>

## mpfr::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 55 · function

```
mpreal mpfr::operator +(const T & t,const mpreal & r)
```

AST · строки 55–55

```
55 Возвращает mpreal(t) + r
```

<a id="sym-1685763"></a>

## mpfr::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 57 · function

```
mpreal mpfr::operator -(const T & t,const mpreal & r)
```

AST · строки 57–57

```
57 Возвращает mpreal(t) - r
```

<a id="sym-1685764"></a>

## mpfr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 59 · function

```
mpreal mpfr::operator *(const T & t,const mpreal & r)
```

AST · строки 59–59

```
59 Возвращает mpreal(t) * r
```

<a id="sym-1685765"></a>

## mpfr::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 61 · function

```
mpreal mpfr::operator /(const T & t,const mpreal & r)
```

AST · строки 61–61

```
61 Возвращает mpreal(t) / r
```

<a id="sym-1685766"></a>

## mpfr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 64 · function

```
bool mpfr::operator ==(const mpreal & r,const T & t)
```

AST · строки 64–64

```
64 Возвращает r == mpreal(t)
```

<a id="sym-1685767"></a>

## mpfr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 66 · function

```
bool mpfr::operator !=(const mpreal & r,const T & t)
```

AST · строки 66–66

```
66 Возвращает r != mpreal(t)
```

<a id="sym-1685768"></a>

## mpfr::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 68 · function

```
bool mpfr::operator <=(const mpreal & r,const T & t)
```

AST · строки 68–68

```
68 Возвращает r <= mpreal(t)
```

<a id="sym-1685769"></a>

## mpfr::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 70 · function

```
bool mpfr::operator >=(const mpreal & r,const T & t)
```

AST · строки 70–70

```
70 Возвращает r >= mpreal(t)
```

<a id="sym-1685770"></a>

## mpfr::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 72 · function

```
bool mpfr::operator <(const mpreal & r,const T & t)
```

AST · строки 72–72

```
72 Возвращает r < mpreal(t)
```

<a id="sym-1685771"></a>

## mpfr::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 74 · function

```
bool mpfr::operator >(const mpreal & r,const T & t)
```

AST · строки 74–74

```
74 Возвращает r > mpreal(t)
```

<a id="sym-1685772"></a>

## mpfr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 77 · function

```
bool mpfr::operator ==(const T & t,const mpreal & r)
```

AST · строки 77–77

```
77 Возвращает mpreal(t) == r
```

<a id="sym-1685773"></a>

## mpfr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 79 · function

```
bool mpfr::operator !=(const T & t,const mpreal & r)
```

AST · строки 79–79

```
79 Возвращает mpreal(t) != r
```

<a id="sym-1685774"></a>

## mpfr::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 81 · function

```
bool mpfr::operator <=(const T & t,const mpreal & r)
```

AST · строки 81–81

```
81 Возвращает mpreal(t) <= r
```

<a id="sym-1685775"></a>

## mpfr::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 83 · function

```
bool mpfr::operator >=(const T & t,const mpreal & r)
```

AST · строки 83–83

```
83 Возвращает mpreal(t) >= r
```

<a id="sym-1685776"></a>

## mpfr::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 85 · function

```
bool mpfr::operator <(const T & t,const mpreal & r)
```

AST · строки 85–85

```
85 Возвращает mpreal(t) < r
```

<a id="sym-1685777"></a>

## mpfr::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 87 · function

```
bool mpfr::operator >(const T & t,const mpreal & r)
```

AST · строки 87–87

```
87 Возвращает mpreal(t) > r
```

<a id="sym-1685778"></a>

## mpfr::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 101 · function

```
mpfr::mpreal mpfr::ldexp(const mpfr::mpreal & v,int e)
```

AST · строки 101–104

```
103 Возвращает mpfr::ldexp(v, static_cast<mp_exp_t>(e))
```

<a id="sym-1685779"></a>

## mpfr::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 106 · function

```
mpfr::mpreal mpfr::frexp(const mpfr::mpreal & v,int * expon)
```

AST · строки 106–112

```
108 Объявляет — mp_exp_t e;
109 Объявляет — mpfr::mpreal r = mpfr::frexp(v, &e);
110 Записывает в *expon значение e
111 Возвращает r
```

<a id="sym-1685780"></a>

## mpfr::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 115 · function

```
mpfr::mpreal mpfr::fmod(const mpfr::mpreal & v1,const mpfr::mpreal & v2)
```

AST · строки 115–123

```
117 Объявляет — mpfr::mpreal n;
118 Если (v1 < 0)
119   Записывает в n значение ceil(v1 / v2)
120 Иначе
121   Записывает в n значение floor(v1 / v2)
122 Возвращает v1 - n * v2
```

<a id="sym-1685781"></a>

## mpfr::modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 127 · function

```
mpfr::mpreal mpfr::modf(const mpfr::mpreal & v,long long * ipart,const Policy & pol)
```

AST · строки 127–131

```
129 Записывает в *ipart значение lltrunc(v, pol)
130 Возвращает v - boost::math::tools::real_cast<mpfr::mpreal>(*ipart)
```

<a id="sym-1685782"></a>

## mpfr::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 133 · function

```
int mpfr::iround(mpfr::mpreal const & x,const Policy & pol)
```

AST · строки 133–136

```
135 Возвращает boost::math::tools::real_cast<int>(boost::math::round(x, pol))
```

<a id="sym-1685783"></a>

## mpfr::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 139 · function

```
long mpfr::lround(mpfr::mpreal const & x,const Policy & pol)
```

AST · строки 139–142

```
141 Возвращает boost::math::tools::real_cast<long>(boost::math::round(x, pol))
```

<a id="sym-1685784"></a>

## mpfr::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 145 · function

```
long long mpfr::llround(mpfr::mpreal const & x,const Policy & pol)
```

AST · строки 145–148

```
147 Возвращает boost::math::tools::real_cast<long long>(boost::math::round(x, pol))
```

<a id="sym-1685785"></a>

## mpfr::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 151 · function

```
int mpfr::itrunc(mpfr::mpreal const & x,const Policy & pol)
```

AST · строки 151–154

```
153 Возвращает boost::math::tools::real_cast<int>(boost::math::trunc(x, pol))
```

<a id="sym-1685786"></a>

## mpfr::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 157 · function

```
long mpfr::ltrunc(mpfr::mpreal const & x,const Policy & pol)
```

AST · строки 157–160

```
159 Возвращает boost::math::tools::real_cast<long>(boost::math::trunc(x, pol))
```

<a id="sym-1685787"></a>

## mpfr::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 163 · function

```
long long mpfr::lltrunc(mpfr::mpreal const & x,const Policy & pol)
```

AST · строки 163–166

```
165 Возвращает boost::math::tools::real_cast<long long>(boost::math::trunc(x, pol))
```

<a id="sym-1685788"></a>

## boost::math::lanczos::mpreal_lanczos::lanczos_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 186 · function

```
mpfr::mpreal boost::math::lanczos::mpreal_lanczos::lanczos_sum(const mpfr::mpreal & z)
```

AST · строки 186–197

```
188 Объявляет — unsigned long p = z.get_default_prec();
189 Если (p <= 72)
190   Возвращает lanczos13UDT::lanczos_sum(z)
191 Иначе
191   Если (p <= 120)
192     Возвращает lanczos22UDT::lanczos_sum(z)
193   Иначе
193     Если (p <= 170)
194       Возвращает lanczos31UDT::lanczos_sum(z)
195     Иначе
196       Возвращает lanczos61UDT::lanczos_sum(z)
```

<a id="sym-1685789"></a>

## boost::math::lanczos::mpreal_lanczos::lanczos_sum_expG_scaled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 198 · function

```
mpfr::mpreal boost::math::lanczos::mpreal_lanczos::lanczos_sum_expG_scaled(const mpfr::mpreal & z)
```

AST · строки 198–209

```
200 Объявляет — unsigned long p = z.get_default_prec();
201 Если (p <= 72)
202   Возвращает lanczos13UDT::lanczos_sum_expG_scaled(z)
203 Иначе
203   Если (p <= 120)
204     Возвращает lanczos22UDT::lanczos_sum_expG_scaled(z)
205   Иначе
205     Если (p <= 170)
206       Возвращает lanczos31UDT::lanczos_sum_expG_scaled(z)
207     Иначе
208       Возвращает lanczos61UDT::lanczos_sum_expG_scaled(z)
```

<a id="sym-1685790"></a>

## boost::math::lanczos::mpreal_lanczos::lanczos_sum_near_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 210 · function

```
mpfr::mpreal boost::math::lanczos::mpreal_lanczos::lanczos_sum_near_1(const mpfr::mpreal & z)
```

AST · строки 210–221

```
212 Объявляет — unsigned long p = z.get_default_prec();
213 Если (p <= 72)
214   Возвращает lanczos13UDT::lanczos_sum_near_1(z)
215 Иначе
215   Если (p <= 120)
216     Возвращает lanczos22UDT::lanczos_sum_near_1(z)
217   Иначе
217     Если (p <= 170)
218       Возвращает lanczos31UDT::lanczos_sum_near_1(z)
219     Иначе
220       Возвращает lanczos61UDT::lanczos_sum_near_1(z)
```

<a id="sym-1685791"></a>

## boost::math::lanczos::mpreal_lanczos::lanczos_sum_near_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 222 · function

```
mpfr::mpreal boost::math::lanczos::mpreal_lanczos::lanczos_sum_near_2(const mpfr::mpreal & z)
```

AST · строки 222–233

```
224 Объявляет — unsigned long p = z.get_default_prec();
225 Если (p <= 72)
226   Возвращает lanczos13UDT::lanczos_sum_near_2(z)
227 Иначе
227   Если (p <= 120)
228     Возвращает lanczos22UDT::lanczos_sum_near_2(z)
229   Иначе
229     Если (p <= 170)
230       Возвращает lanczos31UDT::lanczos_sum_near_2(z)
231     Иначе
232       Возвращает lanczos61UDT::lanczos_sum_near_2(z)
```

<a id="sym-1685792"></a>

## boost::math::lanczos::mpreal_lanczos::g

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 234 · function

```
mpfr::mpreal boost::math::lanczos::mpreal_lanczos::g()
```

AST · строки 234–245

```
236 Объявляет — unsigned long p = mpfr::mpreal::get_default_prec();
237 Если (p <= 72)
238   Возвращает lanczos13UDT::g()
239 Иначе
239   Если (p <= 120)
240     Возвращает lanczos22UDT::g()
241   Иначе
241     Если (p <= 170)
242       Возвращает lanczos31UDT::g()
243     Иначе
244       Возвращает lanczos61UDT::g()
```

<a id="sym-1685793"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 260 · function

```
int boost::math::tools::digits(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr::mpreal))
```

Возвращает результат mpfr::mpreal::get_default_prec без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает mpfr::mpreal::get_default_prec()
```

<a id="sym-1685794"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 286 · function

```
mpfr::mpreal boost::math::tools::real_cast(long long t)
```

AST · строки 286–303

```
288 Объявляет — mpfr::mpreal result;
289 Объявляет — int expon = 0;
290 Объявляет — int sign = 1;
291 Если (t < 0)
293   Записывает в sign значение -1
294   Записывает в t значение -t
296 Цикл с условием — while(t)
298   Обновляет result операцией += с ldexp(static_cast<double>(t & 0xffffL), expon)
299   Обновляет expon операцией += с 32
300   Обновляет t операцией >>= с 32
302 Возвращает result * sign
```

<a id="sym-1685795"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 334 · function

```
long long boost::math::tools::real_cast(mpfr::mpreal t)
```

AST · строки 334–339

```
336 Объявляет — long long result;
337 Вызывает detail::convert_to_long_result(t, result)
338 Возвращает result
```

<a id="sym-1685796"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 342 · function

```
mpfr::mpreal boost::math::tools::max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr::mpreal))
```

AST · строки 342–352

```
344 Объявляет — static bool has_init = false;
345 Объявляет — static mpfr::mpreal val(0.5);
346 Если (!has_init)
348   Записывает в val значение ldexp(val, mpfr_get_emax())
349   Записывает в has_init значение true
351 Возвращает val
```

<a id="sym-1685797"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 355 · function

```
mpfr::mpreal boost::math::tools::min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr::mpreal))
```

AST · строки 355–365

```
357 Объявляет — static bool has_init = false;
358 Объявляет — static mpfr::mpreal val(0.5);
359 Если (!has_init)
361   Записывает в val значение ldexp(val, mpfr_get_emin())
362   Записывает в has_init значение true
364 Возвращает val
```

<a id="sym-1685798"></a>

## boost::math::tools::log_max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 368 · function

```
mpfr::mpreal boost::math::tools::log_max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr::mpreal))
```

AST · строки 368–378

```
370 Объявляет — static bool has_init = false;
371 Объявляет — static mpfr::mpreal val = max_value<mpfr::mpreal>();
372 Если (!has_init)
374   Записывает в val значение log(val)
375   Записывает в has_init значение true
377 Возвращает val
```

<a id="sym-1685799"></a>

## boost::math::tools::log_min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 381 · function

```
mpfr::mpreal boost::math::tools::log_min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr::mpreal))
```

AST · строки 381–391

```
383 Объявляет — static bool has_init = false;
384 Объявляет — static mpfr::mpreal val = max_value<mpfr::mpreal>();
385 Если (!has_init)
387   Записывает в val значение log(val)
388   Записывает в has_init значение true
390 Возвращает val
```

<a id="sym-1685800"></a>

## boost::math::tools::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 394 · function

```
mpfr::mpreal boost::math::tools::epsilon(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (mpfr::mpreal))
```

AST · строки 394–397

```
396 Возвращает ldexp(mpfr::mpreal(1), 1-boost::math::policies::digits<mpfr::mpreal, boost::math::policies::policy<> >())
```

<a id="sym-1685801"></a>

## boost::math::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 402 · function

```
mpfr::mpreal boost::math::skewness(const extreme_value_distribution<mpfr::mpreal,Policy> &)
```

AST · строки 402–413

```
408 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
409   Операция — static_assert(sizeof(Policy) == 0, "mpreal skewness can not be calculated in standalone mode");
412 Возвращает boost::lexical_cast<mpfr::mpreal>("1.1395470994046486574927930193898461120875997958366")
```

<a id="sym-1685802"></a>

## boost::math::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 416 · function

```
mpfr::mpreal boost::math::skewness(const rayleigh_distribution<mpfr::mpreal,Policy> &)
```

AST · строки 416–426

```
419 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
420   Операция — static_assert(sizeof(Policy) == 0, "mpreal skewness can not be calculated in standalone mode");
423 Возвращает boost::lexical_cast<mpfr::mpreal>("0.63111065781893713819189935154422777984404221106391")
```

<a id="sym-1685803"></a>

## boost::math::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 429 · function

```
mpfr::mpreal boost::math::kurtosis(const rayleigh_distribution<mpfr::mpreal,Policy> &)
```

AST · строки 429–440

```
432 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
433   Операция — static_assert(sizeof(Policy) == 0, "mpreal kurtosis can not be calculated in standalone mode");
436 Возвращает boost::lexical_cast<mpfr::mpreal>("3.2450893006876380628486604106197544154170667057995")
```

<a id="sym-1685804"></a>

## boost::math::kurtosis_excess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 443 · function

```
mpfr::mpreal boost::math::kurtosis_excess(const rayleigh_distribution<mpfr::mpreal,Policy> &)
```

AST · строки 443–454

```
447 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
448   Операция — static_assert(sizeof(Policy) == 0, "mpreal excess kurtosis can not be calculated in standalone mode");
451 Возвращает boost::lexical_cast<mpfr::mpreal>("0.2450893006876380628486604106197544154170667057995")
```

<a id="sym-1685805"></a>

## boost::math::detail::digamma_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 462 · function

```
mpfr::mpreal boost::math::detail::digamma_imp(mpfr::mpreal x,const std::integral_constant<int,0> *,const Policy & pol)
```

AST с фрагментами · строки 462–496

```
468 Объявляет — BOOST_MATH_STD_USING // ADL of std functions. mpfr::mpreal result = 0;
474 Если (x < 0)
477   Записывает в x значение 1 - x
479   Объявляет — mpfr::mpreal remainder = x - floor(x);
481   Если (remainder > 0.5)
483     Обновляет remainder операцией -= с 1
488   Если (remainder == 0)
490     Возвращает policies::raise_pole_error<mpfr::mpreal>("boost::math::digamma<%1%>(%1%)", nullptr, (1-x), pol)
492   Записывает в result значение constants::pi<mpfr::mpreal>() / tan(constants::pi<mpfr::mpreal>() * remainder)
494 Обновляет result операцией += с big_digamma(x)
495 Возвращает result
```

<a id="sym-1685806"></a>

## boost::math::detail::erf_inv_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 502 · function

```
mpfr::mpreal boost::math::detail::erf_inv_imp(const mpfr::mpreal & p,const mpfr::mpreal & q,const Policy &,const std::integral_constant<int,64> *)
```

AST с фрагментами · строки 502–756

```
504 Объявляет — BOOST_MATH_STD_USING // for ADL of std names. mpfr::mpreal result = 0;
508 Если (p <= 0.5)
522   Объявляет — static const float Y = 0.0891314744949340820313f;
523   Объявляет — static const mpfr::mpreal P[] = { -0.000508781949658280665617, -0.00836874819741736770379, 0.0334806625409744615033, -0.0126926147662974029034, -0.0365637971411762664006, 0.0219878681111168899165, 0.00822687874676915743155, -0.00538772965071242932965 };
533   Объявляет — static const mpfr::mpreal Q[] = { 1, -0.970005043303290640362, -1.56574558234175846809, 1.56221558398423026363, 0.662328840472002992063, -0.71228902341542847553, -0.0527396382340099713954, 0.0795283687341571680018, -0.00233393759374190016776, 0.000886216390456424707504 };
545   Объявляет — mpfr::mpreal g = p * (p + 10);
546   Объявляет — mpfr::mpreal r = tools::evaluate_polynomial(P, p) / tools::evaluate_polynomial(Q, p);
547   Записывает в result значение g * Y + g * r
549 Иначе
549   Если (q >= 0.25)
563     Объявляет — static const float Y = 2.249481201171875f;
564     Объявляет — static const mpfr::mpreal P[] = { -0.202433508355938759655, 0.105264680699391713268, 8.37050328343119927838, 17.6447298408374015486, -18.8510648058714251895, -44.6382324441786960818, 17.445385985570866523, 21.1294655448340526258, -3.67192254707729348546 };
575     Объявляет — static const mpfr::mpreal Q[] = { 1, 6.24264124854247537712, 3.9713437953343869095, -28.6608180499800029974, -20.1432634680485188801, 48.5609213108739935468, 10.8268667355460159008, -22.6436933413139721736, 1.72114765761200282724 };
586     Объявляет — mpfr::mpreal g = sqrt(-2 * log(q));
587     Объявляет — mpfr::mpreal xs = q - 0.25;
588     Объявляет — mpfr::mpreal r = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
589     Записывает в result значение g / (Y + r)
591   Иначе
612     Объявляет — mpfr::mpreal x = sqrt(-log(q));
613     Если (x < 3)
616       Объявляет — static const float Y = 0.807220458984375f;
617       Объявляет — static const mpfr::mpreal P[] = { -0.131102781679951906451, -0.163794047193317060787, 0.117030156341995252019, 0.387079738972604337464, 0.337785538912035898924, 0.142869534408157156766, 0.0290157910005329060432, 0.00214558995388805277169, -0.679465575181126350155e-6, 0.285225331782217055858e-7, -0.681149956853776992068e-9 };
630       Объявляет — static const mpfr::mpreal Q[] = { 1, 3.46625407242567245975, 5.38168345707006855425, 4.77846592945843778382, 2.59301921623620271374, 0.848854343457902036425, 0.152264338295331783612, 0.01105924229346489121 };
640       Объявляет — mpfr::mpreal xs = x - 1.125;
641       Объявляет — mpfr::mpreal R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
642       Записывает в result значение Y * x + R * x
644     Иначе
644       Если (x < 6)
647         Объявляет — static const float Y = 0.93995571136474609375f;
648         Объявляет — static const mpfr::mpreal P[] = { -0.0350353787183177984712, -0.00222426529213447927281, 0.0185573306514231072324, 0.00950804701325919603619, 0.00187123492819559223345, 0.000157544617424960554631, 0.460469890584317994083e-5, -0.230404776911882601748e-9, 0.266339227425782031962e-11 };
659         Объявляет — static const mpfr::mpreal Q[] = { 1, 1.3653349817554063097, 0.762059164553623404043, 0.220091105764131249824, 0.0341589143670947727934, 0.00263861676657015992959, 0.764675292302794483503e-4 };
668         Объявляет — mpfr::mpreal xs = x - 3;
669         Объявляет — mpfr::mpreal R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
670         Записывает в result значение Y * x + R * x
672       Иначе
672         Если (x < 18)
675           Объявляет — static const float Y = 0.98362827301025390625f;
676           Объявляет — static const mpfr::mpreal P[] = { -0.0167431005076633737133, -0.00112951438745580278863, 0.00105628862152492910091, 0.000209386317487588078668, 0.149624783758342370182e-4, 0.449696789927706453732e-6, 0.462596163522878599135e-8, -0.281128735628831791805e-13, 0.99055709973310326855e-16 };
687           Объявляет — static const mpfr::mpreal Q[] = { 1, 0.591429344886417493481, 0.138151865749083321638, 0.0160746087093676504695, 0.000964011807005165528527, 0.275335474764726041141e-4, 0.282243172016108031869e-6 };
696           Объявляет — mpfr::mpreal xs = x - 6;
697           Объявляет — mpfr::mpreal R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
698           Записывает в result значение Y * x + R * x
700         Иначе
700           Если (x < 44)
703             Объявляет — static const float Y = 0.99714565277099609375f;
704             Объявляет — static const mpfr::mpreal P[] = { -0.0024978212791898131227, -0.779190719229053954292e-5, 0.254723037413027451751e-4, 0.162397777342510920873e-5, 0.396341011304801168516e-7, 0.411632831190944208473e-9, 0.145596286718675035587e-11, -0.116765012397184275695e-17 };
714             Объявляет — static const mpfr::mpreal Q[] = { 1, 0.207123112214422517181, 0.0169410838120975906478, 0.000690538265622684595676, 0.145007359818232637924e-4, 0.144437756628144157666e-6, 0.509761276599778486139e-9 };
723             Объявляет — mpfr::mpreal xs = x - 18;
724             Объявляет — mpfr::mpreal R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
725             Записывает в result значение Y * x + R * x
727           Иначе
730             Объявляет — static const float Y = 0.99941349029541015625f;
731             Объявляет — static const mpfr::mpreal P[] = { -0.000539042911019078575891, -0.28398759004727721098e-6, 0.899465114892291446442e-6, 0.229345859265920864296e-7, 0.225561444863500149219e-9, 0.947846627503022684216e-12, 0.135880130108924861008e-14, -0.348890393399948882918e-21 };
741             Объявляет — static const mpfr::mpreal Q[] = { 1, 0.0845746234001899436914, 0.00282092984726264681981, 0.468292921940894236786e-4, 0.399968812193862100054e-6, 0.161809290887904476097e-8, 0.231558608310259605225e-11 };
750             Объявляет — mpfr::mpreal xs = x - 44;
751             Объявляет — mpfr::mpreal R = tools::evaluate_polynomial(P, xs) / tools::evaluate_polynomial(Q, xs);
752             Записывает в result значение Y * x + R * x
755 Возвращает result
```

<a id="sym-1685807"></a>

## boost::math::detail::bessel_i0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 758 · function

```
mpfr::mpreal boost::math::detail::bessel_i0(mpfr::mpreal x)
```

AST с фрагментами · строки 758–835

```
760 Ветка препроцессора — #ifdef BOOST_MATH_STANDALONE
761   Операция — static_assert(sizeof(x) == 0, "mpreal bessel_i0 can not be calculated in standalone mode");
764 Объявляет — static const mpfr::mpreal P1[] = { boost::lexical_cast<mpfr::mpreal>("-2.2335582639474375249e+15"), boost::lexical_cast<mpfr::mpreal>("-5.5050369673018427753e+14"), boost::lexical_cast<mpfr::mpreal>("-3.2940087627407749166e+13"), boost::lexical_cast<mpfr::mpreal>("-8.4925101247114157499e+11"), boost::lexical_cast<mpfr::mpreal>("-1.1912746104985237192e+10"), boost::lexical_cast<mpfr::mpreal>("-1.0313066708737980747e+08"), boost::lexical_cast<mpfr::mpreal>("-5.9545626019847898221e+05"), boost::lexical_cast<mpfr::mpreal>("-2.4125195876041896775e+03"), boost::lexical_cast<mpfr::mpreal>("-7.0935347449210549190e+00"), boost::lexical_cast<mpfr::mpreal>("-1.5453977791786851041e-02"), boost::lexical_cast<mpfr::mpreal>("-2.5172644670688975051e-05"), boost::lexical_cast<mpfr::mpreal>("-3.0517226450451067446e-08"), boost::lexical_cast<mpfr::mpreal>("-2.6843448573468483278e-11"), boost::lexical_cast<mpfr::mpreal>("-1.5982226675653184646e-14"), boost::lexical_cast<mpfr::mpreal>("-5.2487866627945699800e-18"), };
781 Объявляет — static const mpfr::mpreal Q1[] = { boost::lexical_cast<mpfr::mpreal>("-2.2335582639474375245e+15"), boost::lexical_cast<mpfr::mpreal>("7.8858692566751002988e+12"), boost::lexical_cast<mpfr::mpreal>("-1.2207067397808979846e+10"), boost::lexical_cast<mpfr::mpreal>("1.0377081058062166144e+07"), boost::lexical_cast<mpfr::mpreal>("-4.8527560179962773045e+03"), boost::lexical_cast<mpfr::mpreal>("1.0"), };
789 Объявляет — static const mpfr::mpreal P2[] = { boost::lexical_cast<mpfr::mpreal>("-2.2210262233306573296e-04"), boost::lexical_cast<mpfr::mpreal>("1.3067392038106924055e-02"), boost::lexical_cast<mpfr::mpreal>("-4.4700805721174453923e-01"), boost::lexical_cast<mpfr::mpreal>("5.5674518371240761397e+00"), boost::lexical_cast<mpfr::mpreal>("-2.3517945679239481621e+01"), boost::lexical_cast<mpfr::mpreal>("3.1611322818701131207e+01"), boost::lexical_cast<mpfr::mpreal>("-9.6090021968656180000e+00"), };
798 Объявляет — static const mpfr::mpreal Q2[] = { boost::lexical_cast<mpfr::mpreal>("-5.5194330231005480228e-04"), boost::lexical_cast<mpfr::mpreal>("3.2547697594819615062e-02"), boost::lexical_cast<mpfr::mpreal>("-1.1151759188741312645e+00"), boost::lexical_cast<mpfr::mpreal>("1.3982595353892851542e+01"), boost::lexical_cast<mpfr::mpreal>("-6.0228002066743340583e+01"), boost::lexical_cast<mpfr::mpreal>("8.5539563258012929600e+01"), boost::lexical_cast<mpfr::mpreal>("-3.1446690275135491500e+01"), boost::lexical_cast<mpfr::mpreal>("1.0"), };
808 Объявляет — mpfr::mpreal value, factor, r;
810 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::tools;
813 Если (x < 0)
815   Записывает в x значение -x
817 Если (x == 0)
819   Возвращает static_cast<mpfr::mpreal>(1)
821 Если (x <= 15)
823   Объявляет — mpfr::mpreal y = x * x;
824   Записывает в value значение evaluate_polynomial(P1, y) / evaluate_polynomial(Q1, y)
826 Иначе
828   Объявляет — mpfr::mpreal y = 1 / x - mpfr::mpreal(1) / 15;
829   Записывает в r значение evaluate_polynomial(P2, y) / evaluate_polynomial(Q2, y)
830   Записывает в factor значение exp(x) / sqrt(x)
831   Записывает в value значение factor * r
834 Возвращает value
```

<a id="sym-1685808"></a>

## boost::math::detail::bessel_i1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/mpreal.hpp, строка 837 · function

```
mpfr::mpreal boost::math::detail::bessel_i1(mpfr::mpreal x)
```

AST с фрагментами · строки 837–913

```
839 Объявляет — static const mpfr::mpreal P1[] = { static_cast<mpfr::mpreal>("-1.4577180278143463643e+15"), static_cast<mpfr::mpreal>("-1.7732037840791591320e+14"), static_cast<mpfr::mpreal>("-6.9876779648010090070e+12"), static_cast<mpfr::mpreal>("-1.3357437682275493024e+11"), static_cast<mpfr::mpreal>("-1.4828267606612366099e+09"), static_cast<mpfr::mpreal>("-1.0588550724769347106e+07"), static_cast<mpfr::mpreal>("-5.1894091982308017540e+04"), static_cast<mpfr::mpreal>("-1.8225946631657315931e+02"), static_cast<mpfr::mpreal>("-4.7207090827310162436e-01"), static_cast<mpfr::mpreal>("-9.1746443287817501309e-04"), static_cast<mpfr::mpreal>("-1.3466829827635152875e-06"), static_cast<mpfr::mpreal>("-1.4831904935994647675e-09"), static_cast<mpfr::mpreal>("-1.1928788903603238754e-12"), static_cast<mpfr::mpreal>("-6.5245515583151902910e-16"), static_cast<mpfr::mpreal>("-1.9705291802535139930e-19"), };
856 Объявляет — static const mpfr::mpreal Q1[] = { static_cast<mpfr::mpreal>("-2.9154360556286927285e+15"), static_cast<mpfr::mpreal>("9.7887501377547640438e+12"), static_cast<mpfr::mpreal>("-1.4386907088588283434e+10"), static_cast<mpfr::mpreal>("1.1594225856856884006e+07"), static_cast<mpfr::mpreal>("-5.1326864679904189920e+03"), static_cast<mpfr::mpreal>("1.0"), };
864 Объявляет — static const mpfr::mpreal P2[] = { static_cast<mpfr::mpreal>("1.4582087408985668208e-05"), static_cast<mpfr::mpreal>("-8.9359825138577646443e-04"), static_cast<mpfr::mpreal>("2.9204895411257790122e-02"), static_cast<mpfr::mpreal>("-3.4198728018058047439e-01"), static_cast<mpfr::mpreal>("1.3960118277609544334e+00"), static_cast<mpfr::mpreal>("-1.9746376087200685843e+00"), static_cast<mpfr::mpreal>("8.5591872901933459000e-01"), static_cast<mpfr::mpreal>("-6.0437159056137599999e-02"), };
874 Объявляет — static const mpfr::mpreal Q2[] = { static_cast<mpfr::mpreal>("3.7510433111922824643e-05"), static_cast<mpfr::mpreal>("-2.2835624489492512649e-03"), static_cast<mpfr::mpreal>("7.4212010813186530069e-02"), static_cast<mpfr::mpreal>("-8.5017476463217924408e-01"), static_cast<mpfr::mpreal>("3.2593714889036996297e+00"), static_cast<mpfr::mpreal>("-3.8806586721556593450e+00"), static_cast<mpfr::mpreal>("1.0"), };
883 Объявляет — mpfr::mpreal value, factor, r, w;
885 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::tools;
888 Записывает в w значение abs(x)
889 Если (x == 0)
891   Возвращает static_cast<mpfr::mpreal>(0)
893 Если (w <= 15)
895   Объявляет — mpfr::mpreal y = x * x;
896   Записывает в r значение evaluate_polynomial(P1, y) / evaluate_polynomial(Q1, y)
897   Записывает в factor значение w
898   Записывает в value значение factor * r
900 Иначе
902   Объявляет — mpfr::mpreal y = 1 / w - mpfr::mpreal(1) / 15;
903   Записывает в r значение evaluate_polynomial(P2, y) / evaluate_polynomial(Q2, y)
904   Записывает в factor значение exp(w) / sqrt(w)
905   Записывает в value значение factor * r
908 Если (x < 0)
910   Обновляет value операцией *= с -value
912 Возвращает value
```

<a id="sym-1685809"></a>

## boost::math::ntl::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 31 · prototype

```
RR boost::math::ntl::ldexp(RR r,int exp)
```

[Разбор связанной реализации](symbols-1686.md#sym-1685884)

<a id="sym-1685810"></a>

## boost::math::ntl::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 32 · prototype

```
RR boost::math::ntl::frexp(RR r,int * exp)
```

[Разбор связанной реализации](symbols-1686.md#sym-1685883)

<a id="sym-1685811"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 38 · function

```
boost::math::ntl::RR::RR()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1685812"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 39 · function

```
boost::math::ntl::RR::RR(const::NTL::RR & c)
```

AST · строки 39–39

```
39 Инициализирует — : m_value(c)
39 Пустое тело функции.
```

<a id="sym-1685813"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 40 · function

```
boost::math::ntl::RR::RR(char c)
```

Выполняет присваивание m_value из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в m_value значение c
```

<a id="sym-1685814"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 44 · function

```
boost::math::ntl::RR::RR(wchar_t c)
```

Выполняет присваивание m_value из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в m_value значение c
```

<a id="sym-1685815"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 48 · function

```
boost::math::ntl::RR::RR(unsigned char c)
```

Выполняет присваивание m_value из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в m_value значение c
```

<a id="sym-1685816"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 52 · function

```
boost::math::ntl::RR::RR(signed char c)
```

Выполняет присваивание m_value из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в m_value значение c
```

<a id="sym-1685817"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 56 · function

```
boost::math::ntl::RR::RR(unsigned short c)
```

Выполняет присваивание m_value из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в m_value значение c
```

<a id="sym-1685818"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 60 · function

```
boost::math::ntl::RR::RR(short c)
```

Выполняет присваивание m_value из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в m_value значение c
```

<a id="sym-1685819"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 64 · function

```
boost::math::ntl::RR::RR(unsigned int c)
```

Передаёт управление assign_large_int с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает assign_large_int(c)
```

<a id="sym-1685820"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 68 · function

```
boost::math::ntl::RR::RR(int c)
```

Передаёт управление assign_large_int с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает assign_large_int(c)
```

<a id="sym-1685821"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 72 · function

```
boost::math::ntl::RR::RR(unsigned long c)
```

Передаёт управление assign_large_int с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает assign_large_int(c)
```

<a id="sym-1685822"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 76 · function

```
boost::math::ntl::RR::RR(long c)
```

Передаёт управление assign_large_int с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает assign_large_int(c)
```

<a id="sym-1685823"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 80 · function

```
boost::math::ntl::RR::RR(unsigned long long c)
```

Передаёт управление assign_large_int с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает assign_large_int(c)
```

<a id="sym-1685824"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 84 · function

```
boost::math::ntl::RR::RR(long long c)
```

Передаёт управление assign_large_int с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает assign_large_int(c)
```

<a id="sym-1685825"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 88 · function

```
boost::math::ntl::RR::RR(float c)
```

Выполняет присваивание m_value из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в m_value значение c
```

<a id="sym-1685826"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 92 · function

```
boost::math::ntl::RR::RR(double c)
```

Выполняет присваивание m_value из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в m_value значение c
```

<a id="sym-1685827"></a>

## boost::math::ntl::RR::RR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 96 · function

```
boost::math::ntl::RR::RR(long double c)
```

Передаёт управление assign_large_real с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает assign_large_real(c)
```

<a id="sym-1685828"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 102 · function

```
RR & boost::math::ntl::RR::operator =(char c)
```

Границы Ctags · строки 102–102

```
102 Записывает в m_value значение c
102 Возвращает *this
```

<a id="sym-1685829"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 103 · function

```
RR & boost::math::ntl::RR::operator =(unsigned char c)
```

Границы Ctags · строки 103–103

```
103 Записывает в m_value значение c
103 Возвращает *this
```

<a id="sym-1685830"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 104 · function

```
RR & boost::math::ntl::RR::operator =(signed char c)
```

Границы Ctags · строки 104–104

```
104 Записывает в m_value значение c
104 Возвращает *this
```

<a id="sym-1685831"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 105 · function

```
RR & boost::math::ntl::RR::operator =(wchar_t c)
```

Границы Ctags · строки 105–105

```
105 Записывает в m_value значение c
105 Возвращает *this
```

<a id="sym-1685832"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 106 · function

```
RR & boost::math::ntl::RR::operator =(short c)
```

Границы Ctags · строки 106–106

```
106 Записывает в m_value значение c
106 Возвращает *this
```

<a id="sym-1685833"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 107 · function

```
RR & boost::math::ntl::RR::operator =(unsigned short c)
```

Границы Ctags · строки 107–107

```
107 Записывает в m_value значение c
107 Возвращает *this
```

<a id="sym-1685834"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 108 · function

```
RR & boost::math::ntl::RR::operator =(int c)
```

Границы Ctags · строки 108–108

```
108 Вызывает assign_large_int(c)
108 Возвращает *this
```

<a id="sym-1685835"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 109 · function

```
RR & boost::math::ntl::RR::operator =(unsigned int c)
```

Границы Ctags · строки 109–109

```
109 Вызывает assign_large_int(c)
109 Возвращает *this
```

<a id="sym-1685836"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 110 · function

```
RR & boost::math::ntl::RR::operator =(long c)
```

Границы Ctags · строки 110–110

```
110 Вызывает assign_large_int(c)
110 Возвращает *this
```

<a id="sym-1685837"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 111 · function

```
RR & boost::math::ntl::RR::operator =(unsigned long c)
```

Границы Ctags · строки 111–111

```
111 Вызывает assign_large_int(c)
111 Возвращает *this
```

<a id="sym-1685838"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 112 · function

```
RR & boost::math::ntl::RR::operator =(long long c)
```

Границы Ctags · строки 112–112

```
112 Вызывает assign_large_int(c)
112 Возвращает *this
```

<a id="sym-1685839"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 113 · function

```
RR & boost::math::ntl::RR::operator =(unsigned long long c)
```

Границы Ctags · строки 113–113

```
113 Вызывает assign_large_int(c)
113 Возвращает *this
```

<a id="sym-1685840"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 114 · function

```
RR & boost::math::ntl::RR::operator =(float c)
```

Границы Ctags · строки 114–114

```
114 Записывает в m_value значение c
114 Возвращает *this
```

<a id="sym-1685841"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 115 · function

```
RR & boost::math::ntl::RR::operator =(double c)
```

Границы Ctags · строки 115–115

```
115 Записывает в m_value значение c
115 Возвращает *this
```

<a id="sym-1685842"></a>

## boost::math::ntl::RR::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 116 · function

```
RR & boost::math::ntl::RR::operator =(long double c)
```

Границы Ctags · строки 116–116

```
116 Вызывает assign_large_real(c)
116 Возвращает *this
```

<a id="sym-1685843"></a>

## boost::math::ntl::RR::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 119 · function

```
NTL::RR & boost::math::ntl::RR::value()
```

Границы Ctags · строки 119–119

```
119 Возвращает m_value
```

<a id="sym-1685844"></a>

## boost::math::ntl::RR::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 120 · function

```
NTL::RR const & boost::math::ntl::RR::value() const
```

Границы Ctags · строки 120–120

```
120 Возвращает m_value
```

<a id="sym-1685845"></a>

## boost::math::ntl::RR::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 123 · function

```
RR & boost::math::ntl::RR::operator +=(const RR & other)
```

Границы Ctags · строки 123–124

```
124 Обновляет m_value операцией += с other.value()
124 Возвращает *this
```

<a id="sym-1685846"></a>

## boost::math::ntl::RR::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 125 · function

```
RR & boost::math::ntl::RR::operator -=(const RR & other)
```

Границы Ctags · строки 125–126

```
126 Обновляет m_value операцией -= с other.value()
126 Возвращает *this
```

<a id="sym-1685847"></a>

## boost::math::ntl::RR::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 127 · function

```
RR & boost::math::ntl::RR::operator *=(const RR & other)
```

Границы Ctags · строки 127–128

```
128 Обновляет m_value операцией *= с other.value()
128 Возвращает *this
```

<a id="sym-1685848"></a>

## boost::math::ntl::RR::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 129 · function

```
RR & boost::math::ntl::RR::operator /=(const RR & other)
```

Границы Ctags · строки 129–130

```
130 Обновляет m_value операцией /= с other.value()
130 Возвращает *this
```

<a id="sym-1685849"></a>

## boost::math::ntl::RR::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 131 · function

```
RR boost::math::ntl::RR::operator -() const
```

AST · строки 131–132

```
132 Возвращает -m_value
```

<a id="sym-1685850"></a>

## boost::math::ntl::RR::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 133 · function

```
RR const & boost::math::ntl::RR::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 133–134

```
134 Возвращает *this
```

<a id="sym-1685851"></a>

## boost::math::ntl::RR::mantissa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 137 · function

```
const::NTL::ZZ & boost::math::ntl::RR::mantissa() const
```

Возвращает результат m_value.mantissa без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–138

```
138 Возвращает m_value.mantissa()
```

<a id="sym-1685852"></a>

## boost::math::ntl::RR::exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 139 · function

```
long boost::math::ntl::RR::exponent() const
```

Возвращает результат m_value.exponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–140

```
140 Возвращает m_value.exponent()
```

<a id="sym-1685853"></a>

## boost::math::ntl::RR::SetPrecision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 142 · function

```
void boost::math::ntl::RR::SetPrecision(long p)
```

AST · строки 142–143

```
143 Вызывает ::NTL::RR::SetPrecision(p)
```

<a id="sym-1685854"></a>

## boost::math::ntl::RR::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 145 · function

```
long boost::math::ntl::RR::precision()
```

AST · строки 145–146

```
146 Возвращает ::NTL::RR::precision()
```

<a id="sym-1685855"></a>

## boost::math::ntl::RR::SetOutputPrecision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 148 · function

```
void boost::math::ntl::RR::SetOutputPrecision(long p)
```

AST · строки 148–149

```
149 Вызывает ::NTL::RR::SetOutputPrecision(p)
```

<a id="sym-1685856"></a>

## boost::math::ntl::RR::OutputPrecision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 150 · function

```
long boost::math::ntl::RR::OutputPrecision()
```

AST · строки 150–151

```
151 Возвращает ::NTL::RR::OutputPrecision()
```

<a id="sym-1685857"></a>

## boost::math::ntl::RR::assign_large_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 158 · function

```
void boost::math::ntl::RR::assign_large_real(const V & a)
```

AST · строки 158–196

```
160 Объявляет — using std::frexp;
161 Объявляет — using std::ldexp;
162 Объявляет — using std::floor;
163 Если (a == 0)
164   Вызывает clear(m_value)
165   Завершает вызов без значения
168 Если (a == 1)
169   Вызывает NTL::set(m_value)
170   Завершает вызов без значения
173 Если (!(boost::math::isfinite)(a))
175   Выбрасывает исключение — throw std::overflow_error("Cannot construct an instance of NTL::RR with an infinite value.");
178 Объявляет — int e;
179 Объявляет — long double f, term;
180 Объявляет — ::NTL::RR t;
181 Вызывает clear(m_value)
183 Записывает в f значение frexp(a, &e)
185 Цикл с условием — while(f)
188   Записывает в f значение ldexp(f, 30)
189   Записывает в term значение floor(f)
190   Обновляет e операцией -= с 30
191   Вызывает conv(t.x, (int)term)
192   Записывает в t.e значение e
193   Обновляет m_value операцией += с t
194   Обновляет f операцией -= с term
```

<a id="sym-1685858"></a>

## boost::math::ntl::RR::assign_large_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 199 · function

```
void boost::math::ntl::RR::assign_large_int(V a)
```

AST · строки 199–223

```
201 Ветка препроцессора — #ifdef _MSC_VER
202   Операция — #pragma warning(push)
203   Операция — #pragma warning(disable:4146)
205 Вызывает clear(m_value)
206 Объявляет — int exp = 0;
207 Объявляет — NTL::RR t;
208 Объявляет — bool neg = a < V(0) ? true : false;
209 Если (neg)
210   Записывает в a значение -a
211 Цикл с условием — while(a)
213   Записывает в t значение static_cast<double>(a & 0xffff)
214   Обновляет m_value операцией += с ldexp(RR(t), exp).value()
215   Обновляет a операцией >>= с 16
216   Обновляет exp операцией += с 16
218 Если (neg)
219   Записывает в m_value значение -m_value
220 Ветка препроцессора — #ifdef _MSC_VER
221   Операция — #pragma warning(pop)
```

<a id="sym-1685859"></a>

## boost::math::ntl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 227 · function

```
RR boost::math::ntl::operator +(const RR & a,const RR & b)
```

AST · строки 227–232

```
229 Объявляет — RR result(a);
230 Обновляет result операцией += с b
231 Возвращает result
```

<a id="sym-1685860"></a>

## boost::math::ntl::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 233 · function

```
RR boost::math::ntl::operator -(const RR & a,const RR & b)
```

AST · строки 233–238

```
235 Объявляет — RR result(a);
236 Обновляет result операцией -= с b
237 Возвращает result
```

<a id="sym-1685861"></a>

## boost::math::ntl::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 239 · function

```
RR boost::math::ntl::operator *(const RR & a,const RR & b)
```

AST · строки 239–244

```
241 Объявляет — RR result(a);
242 Обновляет result операцией *= с b
243 Возвращает result
```

<a id="sym-1685862"></a>

## boost::math::ntl::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 245 · function

```
RR boost::math::ntl::operator /(const RR & a,const RR & b)
```

AST · строки 245–250

```
247 Объявляет — RR result(a);
248 Обновляет result операцией /= с b
249 Возвращает result
```

<a id="sym-1685863"></a>

## boost::math::ntl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 253 · function

```
bool boost::math::ntl::operator ==(const RR & a,const RR & b)
```

AST · строки 253–254

```
254 Возвращает a.value() == b.value() ? true : false
```

<a id="sym-1685864"></a>

## boost::math::ntl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 255 · function

```
bool boost::math::ntl::operator !=(const RR & a,const RR & b)
```

AST · строки 255–256

```
256 Возвращает a.value() != b.value() ? true : false
```

<a id="sym-1685865"></a>

## boost::math::ntl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 257 · function

```
bool boost::math::ntl::operator <(const RR & a,const RR & b)
```

AST · строки 257–258

```
258 Возвращает a.value() < b.value() ? true : false
```

<a id="sym-1685866"></a>

## boost::math::ntl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 259 · function

```
bool boost::math::ntl::operator <=(const RR & a,const RR & b)
```

AST · строки 259–260

```
260 Возвращает a.value() <= b.value() ? true : false
```

<a id="sym-1685867"></a>

## boost::math::ntl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 261 · function

```
bool boost::math::ntl::operator >(const RR & a,const RR & b)
```

AST · строки 261–262

```
262 Возвращает a.value() > b.value() ? true : false
```

<a id="sym-1685868"></a>

## boost::math::ntl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 263 · function

```
bool boost::math::ntl::operator >=(const RR & a,const RR & b)
```

AST · строки 263–264

```
264 Возвращает a.value() >= b.value() ? true : false
```

<a id="sym-1685869"></a>

## boost::math::ntl::cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 305 · function

```
RR boost::math::ntl::cos(RR a)
```

AST · строки 305–306

```
306 Возвращает ::NTL::cos(a.value())
```

<a id="sym-1685870"></a>

## boost::math::ntl::ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 315 · function

```
RR boost::math::ntl::ceil(RR a)
```

AST · строки 315–316

```
316 Возвращает ::NTL::ceil(a.value())
```

<a id="sym-1685871"></a>

## boost::math::ntl::exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 323 · function

```
RR boost::math::ntl::exp(RR a)
```

AST · строки 323–324

```
324 Возвращает ::NTL::exp(a.value())
```

<a id="sym-1685872"></a>

## boost::math::ntl::fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 325 · function

```
RR boost::math::ntl::fabs(RR a)
```

AST · строки 325–326

```
326 Возвращает ::NTL::fabs(a.value())
```

<a id="sym-1685873"></a>

## boost::math::ntl::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 327 · function

```
RR boost::math::ntl::abs(RR a)
```

AST · строки 327–328

```
328 Возвращает ::NTL::abs(a.value())
```

<a id="sym-1685874"></a>

## boost::math::ntl::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 329 · function

```
RR boost::math::ntl::floor(RR a)
```

AST · строки 329–330

```
330 Возвращает ::NTL::floor(a.value())
```

<a id="sym-1685875"></a>

## boost::math::ntl::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 344 · function

```
RR boost::math::ntl::log(RR a)
```

AST · строки 344–345

```
345 Возвращает ::NTL::log(a.value())
```

<a id="sym-1685876"></a>

## boost::math::ntl::log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 346 · function

```
RR boost::math::ntl::log10(RR a)
```

AST · строки 346–347

```
347 Возвращает ::NTL::log10(a.value())
```

<a id="sym-1685877"></a>

## boost::math::ntl::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 352 · function

```
RR boost::math::ntl::pow(RR a,RR b)
```

AST · строки 352–353

```
353 Возвращает ::NTL::pow(a.value(), b.value())
```

<a id="sym-1685878"></a>

## boost::math::ntl::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 354 · function

```
RR boost::math::ntl::pow(RR a,int b)
```

AST · строки 354–355

```
355 Возвращает ::NTL::power(a.value(), b)
```

<a id="sym-1685879"></a>

## boost::math::ntl::sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 356 · function

```
RR boost::math::ntl::sin(RR a)
```

AST · строки 356–357

```
357 Возвращает ::NTL::sin(a.value())
```

<a id="sym-1685880"></a>

## boost::math::ntl::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 362 · function

```
RR boost::math::ntl::sqrt(RR a)
```

AST · строки 362–363

```
363 Возвращает ::NTL::sqrt(a.value())
```

<a id="sym-1685881"></a>

## boost::math::ntl::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 368 · function

```
RR boost::math::ntl::pow(const RR & r,long l)
```

AST · строки 368–371

```
370 Возвращает ::NTL::power(r.value(), l)
```

<a id="sym-1685882"></a>

## boost::math::ntl::tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 372 · function

```
RR boost::math::ntl::tan(const RR & a)
```

AST · строки 372–375

```
374 Возвращает sin(a)/cos(a)
```

<a id="sym-1685883"></a>

## boost::math::ntl::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 376 · function

```
RR boost::math::ntl::frexp(RR r,int * exp)
```

AST · строки 376–393

```
378 Записывает в *exp значение r.value().e
379 Записывает в r.value().e значение 0
380 Цикл с условием — while(r >= 1)
382   Обновляет *exp операцией += с 1
383   Обновляет r.value().e операцией -= с 1
385 Цикл с условием — while(r < 0.5)
387   Обновляет *exp операцией -= с 1
388   Обновляет r.value().e операцией += с 1
390 Вызывает BOOST_MATH_ASSERT(r < 1)
391 Вызывает BOOST_MATH_ASSERT(r >= 0.5)
392 Возвращает r
```

<a id="sym-1685884"></a>

## boost::math::ntl::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 394 · function

```
RR boost::math::ntl::ldexp(RR r,int exp)
```

AST · строки 394–398

```
396 Обновляет r.value().e операцией += с exp
397 Возвращает r
```

<a id="sym-1685885"></a>

## boost::math::ntl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 402 · function

```
std::basic_ostream<charT,traits> & boost::math::ntl::operator <<(std::basic_ostream<charT,traits> & os,const RR & a)
```

Границы Ctags · строки 402–405

```
404 Возвращает os << a.value()
```

<a id="sym-1685886"></a>

## boost::math::ntl::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 407 · function

```
std::basic_istream<charT,traits> & boost::math::ntl::operator >>(std::basic_istream<charT,traits> & is,RR & a)
```

Границы Ctags · строки 407–413

```
409 Объявляет — ::NTL::RR v;
410 Операция — is >> v
411 Записывает в a значение v
412 Возвращает is
```

<a id="sym-1685887"></a>

## boost::math::lanczos::ntl_lanczos::lanczos_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 421 · function

```
ntl::RR boost::math::lanczos::ntl_lanczos::lanczos_sum(const ntl::RR & z)
```

AST · строки 421–432

```
423 Объявляет — unsigned long p = ntl::RR::precision();
424 Если (p <= 72)
425   Возвращает lanczos13UDT::lanczos_sum(z)
426 Иначе
426   Если (p <= 120)
427     Возвращает lanczos22UDT::lanczos_sum(z)
428   Иначе
428     Если (p <= 170)
429       Возвращает lanczos31UDT::lanczos_sum(z)
430     Иначе
431       Возвращает lanczos61UDT::lanczos_sum(z)
```

<a id="sym-1685888"></a>

## boost::math::lanczos::ntl_lanczos::lanczos_sum_expG_scaled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 433 · function

```
ntl::RR boost::math::lanczos::ntl_lanczos::lanczos_sum_expG_scaled(const ntl::RR & z)
```

AST · строки 433–444

```
435 Объявляет — unsigned long p = ntl::RR::precision();
436 Если (p <= 72)
437   Возвращает lanczos13UDT::lanczos_sum_expG_scaled(z)
438 Иначе
438   Если (p <= 120)
439     Возвращает lanczos22UDT::lanczos_sum_expG_scaled(z)
440   Иначе
440     Если (p <= 170)
441       Возвращает lanczos31UDT::lanczos_sum_expG_scaled(z)
442     Иначе
443       Возвращает lanczos61UDT::lanczos_sum_expG_scaled(z)
```

<a id="sym-1685889"></a>

## boost::math::lanczos::ntl_lanczos::lanczos_sum_near_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 445 · function

```
ntl::RR boost::math::lanczos::ntl_lanczos::lanczos_sum_near_1(const ntl::RR & z)
```

AST · строки 445–456

```
447 Объявляет — unsigned long p = ntl::RR::precision();
448 Если (p <= 72)
449   Возвращает lanczos13UDT::lanczos_sum_near_1(z)
450 Иначе
450   Если (p <= 120)
451     Возвращает lanczos22UDT::lanczos_sum_near_1(z)
452   Иначе
452     Если (p <= 170)
453       Возвращает lanczos31UDT::lanczos_sum_near_1(z)
454     Иначе
455       Возвращает lanczos61UDT::lanczos_sum_near_1(z)
```

<a id="sym-1685890"></a>

## boost::math::lanczos::ntl_lanczos::lanczos_sum_near_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 457 · function

```
ntl::RR boost::math::lanczos::ntl_lanczos::lanczos_sum_near_2(const ntl::RR & z)
```

AST · строки 457–468

```
459 Объявляет — unsigned long p = ntl::RR::precision();
460 Если (p <= 72)
461   Возвращает lanczos13UDT::lanczos_sum_near_2(z)
462 Иначе
462   Если (p <= 120)
463     Возвращает lanczos22UDT::lanczos_sum_near_2(z)
464   Иначе
464     Если (p <= 170)
465       Возвращает lanczos31UDT::lanczos_sum_near_2(z)
466     Иначе
467       Возвращает lanczos61UDT::lanczos_sum_near_2(z)
```

<a id="sym-1685891"></a>

## boost::math::lanczos::ntl_lanczos::g

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 469 · function

```
ntl::RR boost::math::lanczos::ntl_lanczos::g()
```

AST · строки 469–480

```
471 Объявляет — unsigned long p = ntl::RR::precision();
472 Если (p <= 72)
473   Возвращает lanczos13UDT::g()
474 Иначе
474   Если (p <= 120)
475     Возвращает lanczos22UDT::g()
476   Иначе
476     Если (p <= 170)
477       Возвращает lanczos31UDT::g()
478     Иначе
479       Возвращает lanczos61UDT::g()
```

<a id="sym-1685892"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 495 · function

```
int boost::math::tools::digits(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (boost::math::ntl::RR))
```

AST · строки 495–498

```
497 Возвращает ::NTL::RR::precision()
```

<a id="sym-1685893"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 501 · function

```
float boost::math::tools::real_cast(boost::math::ntl::RR t)
```

AST · строки 501–506

```
503 Объявляет — double r;
504 Вызывает conv(r, t.value())
505 Возвращает static_cast<float>(r)
```

<a id="sym-1685894"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 508 · function

```
double boost::math::tools::real_cast(boost::math::ntl::RR t)
```

AST · строки 508–513

```
510 Объявляет — double r;
511 Вызывает conv(r, t.value())
512 Возвращает r
```

<a id="sym-1685895"></a>

## boost::math::tools::detail::convert_to_long_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 518 · function

```
void boost::math::tools::detail::convert_to_long_result(NTL::RR const & r,Integer & result)
```

AST · строки 518–531

```
520 Записывает в result значение 0
521 Объявляет — I last_result(0);
522 Объявляет — NTL::RR t(r);
523 Объявляет — double term;
524 Тело цикла — do
526   Вызывает conv(term, t)
527   Записывает в last_result значение result
528   Обновляет result операцией += с static_cast<I>(term)
529   Обновляет t операцией -= с term
524 Условие продолжения — (result != last_result)
```

<a id="sym-1685896"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 536 · function

```
long double boost::math::tools::real_cast(boost::math::ntl::RR t)
```

AST · строки 536–541

```
538 Объявляет — long double result(0);
539 Вызывает detail::convert_to_long_result(t.value(), result)
540 Возвращает result
```

<a id="sym-1685897"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 543 · function

```
boost::math::ntl::RR boost::math::tools::real_cast(boost::math::ntl::RR t)
```

AST · строки 543–546

```
545 Возвращает t
```

<a id="sym-1685898"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 548 · function

```
unsigned boost::math::tools::real_cast(boost::math::ntl::RR t)
```

AST · строки 548–553

```
550 Объявляет — unsigned result;
551 Вызывает detail::convert_to_long_result(t.value(), result)
552 Возвращает result
```

<a id="sym-1685899"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 555 · function

```
int boost::math::tools::real_cast(boost::math::ntl::RR t)
```

AST · строки 555–560

```
557 Объявляет — int result;
558 Вызывает detail::convert_to_long_result(t.value(), result)
559 Возвращает result
```

<a id="sym-1685900"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 562 · function

```
long boost::math::tools::real_cast(boost::math::ntl::RR t)
```

AST · строки 562–567

```
564 Объявляет — long result;
565 Вызывает detail::convert_to_long_result(t.value(), result)
566 Возвращает result
```

<a id="sym-1685901"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 569 · function

```
long long boost::math::tools::real_cast(boost::math::ntl::RR t)
```

AST · строки 569–574

```
571 Объявляет — long long result;
572 Вызывает detail::convert_to_long_result(t.value(), result)
573 Возвращает result
```

<a id="sym-1685902"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 577 · function

```
boost::math::ntl::RR boost::math::tools::max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (boost::math::ntl::RR))
```

AST · строки 577–588

```
579 Объявляет — static bool has_init = false;
580 Объявляет — static NTL::RR val;
581 Если (!has_init)
583   Записывает в val значение 1
584   Записывает в val.e значение NTL_OVFBND-20
585   Записывает в has_init значение true
587 Возвращает val
```

<a id="sym-1685903"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 591 · function

```
boost::math::ntl::RR boost::math::tools::min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (boost::math::ntl::RR))
```

AST · строки 591–602

```
593 Объявляет — static bool has_init = false;
594 Объявляет — static NTL::RR val;
595 Если (!has_init)
597   Записывает в val значение 1
598   Записывает в val.e значение -NTL_OVFBND+20
599   Записывает в has_init значение true
601 Возвращает val
```

<a id="sym-1685904"></a>

## boost::math::tools::log_max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 605 · function

```
boost::math::ntl::RR boost::math::tools::log_max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (boost::math::ntl::RR))
```

AST · строки 605–617

```
607 Объявляет — static bool has_init = false;
608 Объявляет — static NTL::RR val;
609 Если (!has_init)
611   Записывает в val значение 1
612   Записывает в val.e значение NTL_OVFBND-20
613   Записывает в val значение log(val)
614   Записывает в has_init значение true
616 Возвращает val
```

<a id="sym-1685905"></a>

## boost::math::tools::log_min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 620 · function

```
boost::math::ntl::RR boost::math::tools::log_min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (boost::math::ntl::RR))
```

AST · строки 620–632

```
622 Объявляет — static bool has_init = false;
623 Объявляет — static NTL::RR val;
624 Если (!has_init)
626   Записывает в val значение 1
627   Записывает в val.e значение -NTL_OVFBND+20
628   Записывает в val значение log(val)
629   Записывает в has_init значение true
631 Возвращает val
```

<a id="sym-1685906"></a>

## boost::math::tools::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 635 · function

```
boost::math::ntl::RR boost::math::tools::epsilon(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (boost::math::ntl::RR))
```

AST · строки 635–638

```
637 Возвращает ldexp(boost::math::ntl::RR(1), 1-boost::math::policies::digits<boost::math::ntl::RR, boost::math::policies::policy<> >())
```

<a id="sym-1685907"></a>

## boost::math::constants::pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 648 · function

```
boost::math::ntl::RR boost::math::constants::pi(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (boost::math::ntl::RR))
```

AST · строки 648–653

```
650 Объявляет — NTL::RR result;
651 Вызывает ComputePi(result)
652 Возвращает result
```

<a id="sym-1685908"></a>

## boost::math::constants::e

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 654 · function

```
boost::math::ntl::RR boost::math::constants::e(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (boost::math::ntl::RR))
```

AST · строки 654–659

```
656 Объявляет — NTL::RR result;
657 Записывает в result значение 1
658 Возвращает exp(result)
```

<a id="sym-1685909"></a>

## boost::math::ntl::asin_root::asin_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 675 · function

```
boost::math::ntl::asin_root::asin_root(RR const & target)
```

AST · строки 675–675

```
675 Инициализирует — : t(target)
675 Пустое тело функции.
```

<a id="sym-1685910"></a>

## boost::math::ntl::asin_root::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 677 · function

```
boost::math::tuple<RR,RR,RR> boost::math::ntl::asin_root::operator ()(RR const & p)
```

AST · строки 677–684

```
679 Объявляет — RR f0 = sin(p);
680 Объявляет — RR f1 = cos(p);
681 Объявляет — RR f2 = -f0;
682 Обновляет f0 операцией -= с t
683 Возвращает boost::math::make_tuple(f0, f1, f2)
```

<a id="sym-1685911"></a>

## boost::math::ntl::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 689 · function

```
RR boost::math::ntl::asin(RR z)
```

AST · строки 689–699

```
691 Объявляет — double r;
692 Вызывает conv(r, z.value())
693 Возвращает boost::math::tools::halley_iterate( asin_root(z), RR(std::asin(r)), RR(-boost::math::constants::pi<RR>()/2), RR(boost::math::constants::pi<RR>()/2), NTL::RR::precision())
```

<a id="sym-1685912"></a>

## boost::math::ntl::acos_root::acos_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 703 · function

```
boost::math::ntl::acos_root::acos_root(RR const & target)
```

AST · строки 703–703

```
703 Инициализирует — : t(target)
703 Пустое тело функции.
```

<a id="sym-1685913"></a>

## boost::math::ntl::acos_root::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 705 · function

```
boost::math::tuple<RR,RR,RR> boost::math::ntl::acos_root::operator ()(RR const & p)
```

AST · строки 705–712

```
707 Объявляет — RR f0 = cos(p);
708 Объявляет — RR f1 = -sin(p);
709 Объявляет — RR f2 = -f0;
710 Обновляет f0 операцией -= с t
711 Возвращает boost::math::make_tuple(f0, f1, f2)
```

<a id="sym-1685914"></a>

## boost::math::ntl::acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 717 · function

```
RR boost::math::ntl::acos(RR z)
```

AST · строки 717–727

```
719 Объявляет — double r;
720 Вызывает conv(r, z.value())
721 Возвращает boost::math::tools::halley_iterate( acos_root(z), RR(std::acos(r)), RR(-boost::math::constants::pi<RR>()/2), RR(boost::math::constants::pi<RR>()/2), NTL::RR::precision())
```

<a id="sym-1685915"></a>

## boost::math::ntl::atan_root::atan_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 731 · function

```
boost::math::ntl::atan_root::atan_root(RR const & target)
```

AST · строки 731–731

```
731 Инициализирует — : t(target)
731 Пустое тело функции.
```

<a id="sym-1685916"></a>

## boost::math::ntl::atan_root::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 733 · function

```
boost::math::tuple<RR,RR,RR> boost::math::ntl::atan_root::operator ()(RR const & p)
```

AST · строки 733–741

```
735 Объявляет — RR c = cos(p);
736 Объявляет — RR ta = tan(p);
737 Объявляет — RR f0 = ta - t;
738 Объявляет — RR f1 = 1 / (c * c);
739 Объявляет — RR f2 = 2 * ta / (c * c);
740 Возвращает boost::math::make_tuple(f0, f1, f2)
```

<a id="sym-1685917"></a>

## boost::math::ntl::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 746 · function

```
RR boost::math::ntl::atan(RR z)
```

AST · строки 746–756

```
748 Объявляет — double r;
749 Вызывает conv(r, z.value())
750 Возвращает boost::math::tools::halley_iterate( atan_root(z), RR(std::atan(r)), -boost::math::constants::pi<RR>()/2, boost::math::constants::pi<RR>()/2, NTL::RR::precision())
```

<a id="sym-1685918"></a>

## boost::math::ntl::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 758 · function

```
RR boost::math::ntl::atan2(RR y,RR x)
```

AST · строки 758–767

```
760 Если (x > 0)
761   Возвращает atan(y / x)
762 Если (x < 0)
764   Возвращает y < 0 ? atan(y / x) - boost::math::constants::pi<RR>() : atan(y / x) + boost::math::constants::pi<RR>()
766 Возвращает y < 0 ? -boost::math::constants::half_pi<RR>() : boost::math::constants::half_pi<RR>()
```

<a id="sym-1685919"></a>

## boost::math::ntl::sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 769 · function

```
RR boost::math::ntl::sinh(RR z)
```

AST · строки 769–772

```
771 Возвращает (expm1(z.value()) - expm1(-z.value())) / 2
```

<a id="sym-1685920"></a>

## boost::math::ntl::cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 774 · function

```
RR boost::math::ntl::cosh(RR z)
```

AST · строки 774–777

```
776 Возвращает (exp(z) + exp(-z)) / 2
```

<a id="sym-1685921"></a>

## boost::math::ntl::tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 779 · function

```
RR boost::math::ntl::tanh(RR z)
```

AST · строки 779–782

```
781 Возвращает sinh(z) / cosh(z)
```

<a id="sym-1685922"></a>

## boost::math::ntl::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 784 · function

```
RR boost::math::ntl::fmod(RR x,RR y)
```

AST · строки 784–790

```
788 Объявляет — RR factor = floor(x/y);
789 Возвращает x - factor * y
```

<a id="sym-1685923"></a>

## boost::math::ntl::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 793 · function

```
int boost::math::ntl::iround(RR const & x,const Policy & pol)
```

AST · строки 793–796

```
795 Возвращает tools::real_cast<int>(round(x, pol))
```

<a id="sym-1685924"></a>

## boost::math::ntl::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 799 · function

```
long boost::math::ntl::lround(RR const & x,const Policy & pol)
```

AST · строки 799–802

```
801 Возвращает tools::real_cast<long>(round(x, pol))
```

<a id="sym-1685925"></a>

## boost::math::ntl::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 805 · function

```
long long boost::math::ntl::llround(RR const & x,const Policy & pol)
```

AST · строки 805–808

```
807 Возвращает tools::real_cast<long long>(round(x, pol))
```

<a id="sym-1685926"></a>

## boost::math::ntl::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 811 · function

```
int boost::math::ntl::itrunc(RR const & x,const Policy & pol)
```

AST · строки 811–814

```
813 Возвращает tools::real_cast<int>(trunc(x, pol))
```

<a id="sym-1685927"></a>

## boost::math::ntl::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 817 · function

```
long boost::math::ntl::ltrunc(RR const & x,const Policy & pol)
```

AST · строки 817–820

```
819 Возвращает tools::real_cast<long>(trunc(x, pol))
```

<a id="sym-1685928"></a>

## boost::math::ntl::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 823 · function

```
long long boost::math::ntl::lltrunc(RR const & x,const Policy & pol)
```

AST · строки 823–826

```
825 Возвращает tools::real_cast<long long>(trunc(x, pol))
```

<a id="sym-1685929"></a>

## boost::math::detail::digamma_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/bindings/rr.hpp, строка 833 · function

```
ntl::RR boost::math::detail::digamma_imp(ntl::RR x,const std::integral_constant<int,0> *,const Policy & pol)
```

AST с фрагментами · строки 833–867

```
839 Объявляет — BOOST_MATH_STD_USING // ADL of std functions. ntl::RR result = 0;
845 Если (x < 0)
848   Записывает в x значение 1 - x
850   Объявляет — ntl::RR remainder = x - floor(x);
852   Если (remainder > 0.5)
854     Обновляет remainder операцией -= с 1
859   Если (remainder == 0)
861     Возвращает policies::raise_pole_error<ntl::RR>("boost::math::digamma<%1%>(%1%)", nullptr, (1-x), pol)
863   Записывает в result значение constants::pi<ntl::RR>() / tan(constants::pi<ntl::RR>() * remainder)
865 Обновляет result операцией += с big_digamma(x)
866 Возвращает result
```

<a id="sym-1685930"></a>

## boost::math::ccmath::detail::abs_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/abs.hpp, строка 26 · function

```
T boost::math::ccmath::detail::abs_impl(T x)
```

AST · строки 26–43

```
28 Если ((boost::math::ccmath::isnan)(x))
30   Возвращает std::numeric_limits<T>::quiet_NaN()
32 Иначе
32   Если (x == static_cast<T>(-0))
34     Возвращает static_cast<T>(0)
37 Если (std::is_integral_v<T>)
39   Вызывает BOOST_MATH_ASSERT(x != (std::numeric_limits<T>::min)())
42 Возвращает x >= 0 ? x : -x
```

<a id="sym-1685931"></a>

## boost::math::ccmath::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/abs.hpp, строка 48 · function

```
T boost::math::ccmath::abs(T x)
```

AST · строки 48–59

```
50 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
52   Возвращает detail::abs_impl<T>(x)
54 Иначе
56   Объявляет — using std::abs;
57   Возвращает abs(x)
```

<a id="sym-1685932"></a>

## boost::math::ccmath::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/abs.hpp, строка 64 · function

```
T boost::math::ccmath::abs(T x)
```

AST · строки 64–75

```
66 Если (std::is_convertible_v<T, int>)
68   Возвращает detail::abs_impl<int>(static_cast<int>(x))
70 Иначе
72   Операция — static_assert(sizeof(T) == 0, "Taking the absolute value of an unsigned value not convertible to int is UB.");
73   Возвращает T(0)
```

<a id="sym-1685933"></a>

## boost::math::ccmath::labs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/abs.hpp, строка 77 · function

```
long int boost::math::ccmath::labs(long int j)
```

Возвращает результат boost::math::ccmath::abs с аргументами j. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает boost::math::ccmath::abs(j)
```

<a id="sym-1685934"></a>

## boost::math::ccmath::llabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/abs.hpp, строка 82 · function

```
long long int boost::math::ccmath::llabs(long long int j)
```

Возвращает результат boost::math::ccmath::abs с аргументами j. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает boost::math::ccmath::abs(j)
```

<a id="sym-1685935"></a>

## boost::math::ccmath::detail::ceil_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ceil.hpp, строка 25 · function

```
T boost::math::ccmath::detail::ceil_impl(T arg)
```

AST · строки 25–37

```
27 Объявляет — T result = boost::math::ccmath::floor(arg);
29 Если (result == arg)
31   Возвращает result
33 Иначе
35   Возвращает result + 1
```

<a id="sym-1685936"></a>

## boost::math::ccmath::ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ceil.hpp, строка 42 · function

```
Real boost::math::ccmath::ceil(Real arg)
```

AST · строки 42–56

```
44 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
46   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? arg : boost::math::ccmath::isinf(arg) ? arg : boost::math::ccmath::isnan(arg) ? arg : boost::math::ccmath::detail::ceil_impl(arg)
51 Иначе
53   Объявляет — using std::ceil;
54   Возвращает ceil(arg)
```

<a id="sym-1685937"></a>

## boost::math::ccmath::ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ceil.hpp, строка 59 · function

```
double boost::math::ccmath::ceil(Z arg)
```

AST · строки 59–62

```
61 Возвращает boost::math::ccmath::ceil(static_cast<double>(arg))
```

<a id="sym-1685938"></a>

## boost::math::ccmath::ceilf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ceil.hpp, строка 64 · function

```
float boost::math::ccmath::ceilf(float arg)
```

Возвращает результат boost::math::ccmath::ceil с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает boost::math::ccmath::ceil(arg)
```

<a id="sym-1685939"></a>

## boost::math::ccmath::ceill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ceil.hpp, строка 70 · function

```
long double boost::math::ccmath::ceill(long double arg)
```

Возвращает результат boost::math::ccmath::ceil с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает boost::math::ccmath::ceil(arg)
```

<a id="sym-1685940"></a>

## boost::math::ccmath::detail::copysign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/copysign.hpp, строка 24 · function

```
T boost::math::ccmath::detail::copysign_impl(const T mag,const T sgn)
```

AST · строки 24–34

```
26 Если (boost::math::ccmath::signbit(sgn))
28   Возвращает -boost::math::ccmath::abs(mag)
30 Иначе
32   Возвращает boost::math::ccmath::abs(mag)
```

<a id="sym-1685941"></a>

## boost::math::ccmath::copysign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/copysign.hpp, строка 39 · function

```
Real boost::math::ccmath::copysign(Real mag,Real sgn)
```

AST · строки 39–50

```
41 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(mag))
43   Возвращает boost::math::ccmath::detail::copysign_impl(mag, sgn)
45 Иначе
47   Объявляет — using std::copysign;
48   Возвращает copysign(mag, sgn)
```

<a id="sym-1685942"></a>

## boost::math::ccmath::copysign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/copysign.hpp, строка 53 · function

```
auto boost::math::ccmath::copysign(T1 mag,T2 sgn)
```

AST · строки 53–65

```
55 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(mag))
57   Операция — using promoted_type = boost::math::tools::promote_args_t<T1, T2>;
58   Возвращает boost::math::ccmath::copysign(static_cast<promoted_type>(mag), static_cast<promoted_type>(sgn))
60 Иначе
62   Объявляет — using std::copysign;
63   Возвращает copysign(mag, sgn)
```

<a id="sym-1685943"></a>

## boost::math::ccmath::copysignf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/copysign.hpp, строка 67 · function

```
float boost::math::ccmath::copysignf(float mag,float sgn)
```

Возвращает результат boost::math::ccmath::copysign с аргументами mag, sgn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает boost::math::ccmath::copysign(mag, sgn)
```

<a id="sym-1685944"></a>

## boost::math::ccmath::copysignl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/copysign.hpp, строка 73 · function

```
long double boost::math::ccmath::copysignl(long double mag,long double sgn)
```

Возвращает результат boost::math::ccmath::copysign с аргументами mag, sgn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает boost::math::ccmath::copysign(mag, sgn)
```

<a id="sym-1685945"></a>

## boost::math::ccmath::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/detail/swap.hpp, строка 12 · function

```
void boost::math::ccmath::detail::swap(T & x,T & y)
```

AST · строки 12–17

```
14 Объявляет — T temp = x;
15 Записывает в x значение y
16 Записывает в y значение temp
```

<a id="sym-1685946"></a>

## boost::math::ccmath::detail::div_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/div.hpp, строка 22 · function

```
ReturnType boost::math::ccmath::detail::div_impl(const Z x,const Z y)
```

AST · строки 22–32

```
26 Объявляет — ReturnType ans {0, 0};
28 Записывает в ans.quot значение x / y
29 Записывает в ans.rem значение x % y
31 Возвращает ans
```

<a id="sym-1685947"></a>

## boost::math::ccmath::div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/div.hpp, строка 45 · function

```
auto boost::math::ccmath::div(Z x,Z y)
```

AST · строки 45–67

```
47 Если (std::is_same_v<Z, int>)
49   Возвращает detail::div_impl<std::div_t>(x, y)
51 Иначе
51   Если (std::is_same_v<Z, long>)
53     Возвращает detail::div_impl<std::ldiv_t>(x, y)
55   Иначе
55     Если (std::is_same_v<Z, long long>)
57       Возвращает detail::div_impl<std::lldiv_t>(x, y)
59     Иначе
59       Если (std::is_same_v<Z, std::intmax_t>)
61         Возвращает detail::div_impl<std::imaxdiv_t>(x, y)
63       Иначе
65         Возвращает detail::div_impl<boost::math::ccmath::div_t<Z>>(x, y)
```

<a id="sym-1685948"></a>

## boost::math::ccmath::ldiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/div.hpp, строка 69 · function

```
std::ldiv_t boost::math::ccmath::ldiv(long x,long y)
```

AST · строки 69–72

```
71 Возвращает detail::div_impl<std::ldiv_t>(x, y)
```

<a id="sym-1685949"></a>

## boost::math::ccmath::lldiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/div.hpp, строка 74 · function

```
std::lldiv_t boost::math::ccmath::lldiv(long long x,long long y)
```

AST · строки 74–77

```
76 Возвращает detail::div_impl<std::lldiv_t>(x, y)
```

<a id="sym-1685950"></a>

## boost::math::ccmath::imaxdiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/div.hpp, строка 79 · function

```
std::imaxdiv_t boost::math::ccmath::imaxdiv(std::intmax_t x,std::intmax_t y)
```

AST · строки 79–82

```
81 Возвращает detail::div_impl<std::imaxdiv_t>(x, y)
```

<a id="sym-1685951"></a>

## boost::math::ccmath::fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fabs.hpp, строка 22 · function

```
auto boost::math::ccmath::fabs(T x)
```

Возвращает результат boost::math::ccmath::abs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает boost::math::ccmath::abs(x)
```

<a id="sym-1685952"></a>

## boost::math::ccmath::fabsf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fabs.hpp, строка 27 · function

```
float boost::math::ccmath::fabsf(float x)
```

Возвращает результат boost::math::ccmath::abs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает boost::math::ccmath::abs(x)
```

<a id="sym-1685953"></a>

## boost::math::ccmath::fabsl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fabs.hpp, строка 33 · function

```
long double boost::math::ccmath::fabsl(long double x)
```

Возвращает результат boost::math::ccmath::abs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает boost::math::ccmath::abs(x)
```

<a id="sym-1685954"></a>

## boost::math::ccmath::detail::fdim_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fdim.hpp, строка 23 · function

```
T boost::math::ccmath::detail::fdim_impl(const T x,const T y)
```

AST · строки 23–37

```
25 Если (x <= y)
27   Возвращает 0
29 Иначе
29   Если ((y < 0) && (x > (std::numeric_limits<T>::max)() + y))
31     Возвращает std::numeric_limits<T>::infinity()
33   Иначе
35     Возвращает x - y
```

<a id="sym-1685955"></a>

## boost::math::ccmath::fdim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fdim.hpp, строка 42 · function

```
Real boost::math::ccmath::fdim(Real x,Real y)
```

AST · строки 42–62

```
44 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
46   Если (boost::math::ccmath::isnan(x))
48     Возвращает x
50   Иначе
50     Если (boost::math::ccmath::isnan(y))
52       Возвращает y
55   Возвращает boost::math::ccmath::detail::fdim_impl(x, y)
57 Иначе
59   Объявляет — using std::fdim;
60   Возвращает fdim(x, y)
```

<a id="sym-1685956"></a>

## boost::math::ccmath::fdim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fdim.hpp, строка 65 · function

```
auto boost::math::ccmath::fdim(T1 x,T2 y)
```

AST · строки 65–77

```
67 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
69   Операция — using promoted_type = boost::math::tools::promote_args_t<T1, T2>;
70   Возвращает boost::math::ccmath::fdim(promoted_type(x), promoted_type(y))
72 Иначе
74   Объявляет — using std::fdim;
75   Возвращает fdim(x, y)
```

<a id="sym-1685957"></a>

## boost::math::ccmath::fdimf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fdim.hpp, строка 79 · function

```
float boost::math::ccmath::fdimf(float x,float y)
```

Возвращает результат boost::math::ccmath::fdim с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает boost::math::ccmath::fdim(x, y)
```

<a id="sym-1685958"></a>

## boost::math::ccmath::fdiml

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fdim.hpp, строка 85 · function

```
long double boost::math::ccmath::fdiml(long double x,long double y)
```

Возвращает результат boost::math::ccmath::fdim с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает boost::math::ccmath::fdim(x, y)
```

<a id="sym-1685959"></a>

## boost::math::ccmath::detail::floor_pos_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/floor.hpp, строка 25 · function

```
T boost::math::ccmath::detail::floor_pos_impl(T arg)
```

AST · строки 25–53

```
27 Объявляет — constexpr auto max_comp_val = T(1) / std::numeric_limits<T>::epsilon();
29 Если (arg >= max_comp_val)
31   Возвращает arg
34 Объявляет — T result = 1;
36 Если (result <= arg)
38   Цикл с условием — while(result < arg)
40     Обновляет result операцией *= с 2
42   Цикл с условием — while(result > arg)
44     Операция — --result
47   Возвращает result
49 Иначе
51   Возвращает T(0)
```

<a id="sym-1685960"></a>

## boost::math::ccmath::detail::floor_neg_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/floor.hpp, строка 56 · function

```
T boost::math::ccmath::detail::floor_neg_impl(T arg)
```

AST · строки 56–77

```
58 Объявляет — T result = -1;
60 Если (result > arg)
62   Цикл с условием — while(result > arg)
64     Обновляет result операцией *= с 2
66   Цикл с условием — while(result < arg)
68     Операция — ++result
70   Если (result != arg)
72     Операция — --result
76 Возвращает result
```

<a id="sym-1685961"></a>

## boost::math::ccmath::detail::floor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/floor.hpp, строка 80 · function

```
T boost::math::ccmath::detail::floor_impl(T arg)
```

AST · строки 80–90

```
82 Если (arg > 0)
84   Возвращает floor_pos_impl(arg)
86 Иначе
88   Возвращает floor_neg_impl(arg)
```

<a id="sym-1685962"></a>

## boost::math::ccmath::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/floor.hpp, строка 95 · function

```
Real boost::math::ccmath::floor(Real arg)
```

AST · строки 95–109

```
97 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
99   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? arg : boost::math::ccmath::isinf(arg) ? arg : boost::math::ccmath::isnan(arg) ? arg : boost::math::ccmath::detail::floor_impl(arg)
104 Иначе
106   Объявляет — using std::floor;
107   Возвращает floor(arg)
```

<a id="sym-1685963"></a>

## boost::math::ccmath::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/floor.hpp, строка 112 · function

```
double boost::math::ccmath::floor(Z arg)
```

AST · строки 112–115

```
114 Возвращает boost::math::ccmath::floor(static_cast<double>(arg))
```

<a id="sym-1685964"></a>

## boost::math::ccmath::floorf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/floor.hpp, строка 117 · function

```
float boost::math::ccmath::floorf(float arg)
```

Возвращает результат boost::math::ccmath::floor с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает boost::math::ccmath::floor(arg)
```

<a id="sym-1685965"></a>

## boost::math::ccmath::floorl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/floor.hpp, строка 123 · function

```
long double boost::math::ccmath::floorl(long double arg)
```

Возвращает результат boost::math::ccmath::floor с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает boost::math::ccmath::floor(arg)
```

<a id="sym-1685966"></a>

## boost::math::ccmath::detail::fma_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fma.hpp, строка 23 · function

```
T boost::math::ccmath::detail::fma_imp(const T x,const T y,const T z)
```

AST · строки 23–42

```
25 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__) && !defined(__INTEL_COMPILER) && !defined(__INTEL_LLVM_COMPILER)
26   Если (std::is_same_v<T, float>)
28     Возвращает __builtin_fmaf(x, y, z)
30   Иначе
30     Если (std::is_same_v<T, double>)
32       Возвращает __builtin_fma(x, y, z)
34     Иначе
34       Если (std::is_same_v<T, long double>)
36         Возвращает __builtin_fmal(x, y, z)
41 Возвращает (x * y) + z
```

<a id="sym-1685967"></a>

## boost::math::ccmath::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fma.hpp, строка 47 · function

```
Real boost::math::ccmath::fma(Real x,Real y,Real z)
```

AST · строки 47–79

```
49 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
51   Если (x == 0 && boost::math::ccmath::isinf(y))
53     Возвращает std::numeric_limits<Real>::quiet_NaN()
55   Иначе
55     Если (y == 0 && boost::math::ccmath::isinf(x))
57       Возвращает std::numeric_limits<Real>::quiet_NaN()
59     Иначе
59       Если (boost::math::ccmath::isnan(x))
61         Возвращает std::numeric_limits<Real>::quiet_NaN()
63       Иначе
63         Если (boost::math::ccmath::isnan(y))
65           Возвращает std::numeric_limits<Real>::quiet_NaN()
67         Иначе
67           Если (boost::math::ccmath::isnan(z))
69             Возвращает std::numeric_limits<Real>::quiet_NaN()
72   Возвращает boost::math::ccmath::detail::fma_imp(x, y, z)
74 Иначе
76   Объявляет — using std::fma;
77   Возвращает fma(x, y, z)
```

<a id="sym-1685968"></a>

## boost::math::ccmath::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fma.hpp, строка 82 · function

```
auto boost::math::ccmath::fma(T1 x,T2 y,T3 z)
```

AST с фрагментами · строки 82–114

```
84 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
88   Объявляет — constexpr auto T1p = std::numeric_limits<T1>::epsilon() > 0 ? std::numeric_limits<T1>::epsilon() : 1;
89   Объявляет — constexpr auto T2p = std::numeric_limits<T2>::epsilon() > 0 ? std::numeric_limits<T2>::epsilon() : 1;
90   Объявляет — constexpr auto T3p = std::numeric_limits<T3>::epsilon() > 0 ? std::numeric_limits<T3>::epsilon() : 1;
92   Фрагмент с неоднозначным синтаксисом — using promoted_type =
93   Ветка препроцессора — #ifndef BOOST_MATH_NO_LONG_DOUBLE_MATH_FUNCTIONS
94     Операция — std::conditional_t<T1p <= LDBL_EPSILON && T1p <= T2p, T1, std::conditional_t<T2p <= LDBL_EPSILON && T2p <= T1p, T2, std::conditional_t<T3p <= LDBL_EPSILON && T3p <= T2p, T3, #endif std::conditional_t<T1p <= DBL_EPSILON && T1p <= T2p, T1, std::conditional_t<T2p <= DBL_EPSILON && T2p <= T1p, T2, std::conditional_t<T3p <= DBL_EPSILON && T3p <= T2p, T3, double #ifndef BOOST_MATH_NO_LONG_DOUBLE_MATH_FUNCTIONS >>>>>>
103     Ветка препроцессора — #else
104       Фрагмент с неоднозначным синтаксисом — >>>
104       Операция — ;
107   Возвращает boost::math::ccmath::fma(promoted_type(x), promoted_type(y), promoted_type(z))
109 Иначе
111   Объявляет — using std::fma;
112   Возвращает fma(x, y, z)
```

<a id="sym-1685969"></a>

## boost::math::ccmath::fmaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fma.hpp, строка 116 · function

```
float boost::math::ccmath::fmaf(float x,float y,float z)
```

Возвращает результат boost::math::ccmath::fma с аргументами x, y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает boost::math::ccmath::fma(x, y, z)
```

<a id="sym-1685970"></a>

## boost::math::ccmath::fmal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fma.hpp, строка 122 · function

```
long double boost::math::ccmath::fmal(long double x,long double y,long double z)
```

Возвращает результат boost::math::ccmath::fma с аргументами x, y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает boost::math::ccmath::fma(x, y, z)
```

<a id="sym-1685971"></a>

## boost::math::ccmath::detail::fmax_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmax.hpp, строка 23 · function

```
T boost::math::ccmath::detail::fmax_impl(const T x,const T y)
```

AST · строки 23–33

```
25 Если (x > y)
27   Возвращает x
29 Иначе
31   Возвращает y
```

<a id="sym-1685972"></a>

## boost::math::ccmath::fmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmax.hpp, строка 38 · function

```
Real boost::math::ccmath::fmax(Real x,Real y)
```

AST · строки 38–58

```
40 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
42   Если (boost::math::ccmath::isnan(x))
44     Возвращает y
46   Иначе
46     Если (boost::math::ccmath::isnan(y))
48       Возвращает x
51   Возвращает boost::math::ccmath::detail::fmax_impl(x, y)
53 Иначе
55   Объявляет — using std::fmax;
56   Возвращает fmax(x, y)
```

<a id="sym-1685973"></a>

## boost::math::ccmath::fmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmax.hpp, строка 61 · function

```
auto boost::math::ccmath::fmax(T1 x,T2 y)
```

AST · строки 61–73

```
63 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
65   Операция — using promoted_type = boost::math::tools::promote_args_t<T1, T2>;
66   Возвращает boost::math::ccmath::fmax(static_cast<promoted_type>(x), static_cast<promoted_type>(y))
68 Иначе
70   Объявляет — using std::fmax;
71   Возвращает fmax(x, y)
```

<a id="sym-1685974"></a>

## boost::math::ccmath::fmaxf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmax.hpp, строка 75 · function

```
float boost::math::ccmath::fmaxf(float x,float y)
```

Возвращает результат boost::math::ccmath::fmax с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает boost::math::ccmath::fmax(x, y)
```

<a id="sym-1685975"></a>

## boost::math::ccmath::fmaxl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmax.hpp, строка 81 · function

```
long double boost::math::ccmath::fmaxl(long double x,long double y)
```

Возвращает результат boost::math::ccmath::fmax с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает boost::math::ccmath::fmax(x, y)
```

<a id="sym-1685976"></a>

## boost::math::ccmath::detail::fmin_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmin.hpp, строка 23 · function

```
T boost::math::ccmath::detail::fmin_impl(const T x,const T y)
```

AST · строки 23–33

```
25 Если (x < y)
27   Возвращает x
29 Иначе
31   Возвращает y
```

<a id="sym-1685977"></a>

## boost::math::ccmath::fmin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmin.hpp, строка 38 · function

```
Real boost::math::ccmath::fmin(Real x,Real y)
```

AST · строки 38–58

```
40 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
42   Если (boost::math::ccmath::isnan(x))
44     Возвращает y
46   Иначе
46     Если (boost::math::ccmath::isnan(y))
48       Возвращает x
51   Возвращает boost::math::ccmath::detail::fmin_impl(x, y)
53 Иначе
55   Объявляет — using std::fmin;
56   Возвращает fmin(x, y)
```

<a id="sym-1685978"></a>

## boost::math::ccmath::fmin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmin.hpp, строка 61 · function

```
auto boost::math::ccmath::fmin(T1 x,T2 y)
```

AST · строки 61–73

```
63 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
65   Операция — using promoted_type = boost::math::tools::promote_args_t<T1, T2>;
66   Возвращает boost::math::ccmath::fmin(static_cast<promoted_type>(x), static_cast<promoted_type>(y))
68 Иначе
70   Объявляет — using std::fmin;
71   Возвращает fmin(x, y)
```

<a id="sym-1685979"></a>

## boost::math::ccmath::fminf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmin.hpp, строка 75 · function

```
float boost::math::ccmath::fminf(float x,float y)
```

Возвращает результат boost::math::ccmath::fmin с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает boost::math::ccmath::fmin(x, y)
```

<a id="sym-1685980"></a>

## boost::math::ccmath::fminl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmin.hpp, строка 81 · function

```
long double boost::math::ccmath::fminl(long double x,long double y)
```

Возвращает результат boost::math::ccmath::fmin с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает boost::math::ccmath::fmin(x, y)
```

<a id="sym-1685981"></a>

## boost::math::ccmath::detail::fmod_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmod.hpp, строка 27 · function

```
T boost::math::ccmath::detail::fmod_impl(T x,T y)
```

AST · строки 27–42

```
29 Если (x == y)
31   Возвращает static_cast<T>(0)
33 Иначе
35   Цикл с условием — while (x >= y)
37     Обновляет x операцией -= с y
40   Возвращает static_cast<T>(x)
```

<a id="sym-1685982"></a>

## boost::math::ccmath::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmod.hpp, строка 47 · function

```
Real boost::math::ccmath::fmod(Real x,Real y)
```

AST · строки 47–83

```
49 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
51   Если (boost::math::ccmath::abs(x) == static_cast<Real>(0) && y != static_cast<Real>(0))
53     Возвращает x
55   Иначе
55     Если (boost::math::ccmath::isinf(x) && !boost::math::ccmath::isnan(y))
57       Возвращает std::numeric_limits<Real>::quiet_NaN()
59     Иначе
59       Если (boost::math::ccmath::abs(y) == static_cast<Real>(0) && !boost::math::ccmath::isnan(x))
61         Возвращает std::numeric_limits<Real>::quiet_NaN()
63       Иначе
63         Если (boost::math::ccmath::isinf(y) && boost::math::ccmath::isfinite(x))
65           Возвращает x
67         Иначе
67           Если (boost::math::ccmath::isnan(x))
69             Возвращает x
71           Иначе
71             Если (boost::math::ccmath::isnan(y))
73               Возвращает y
76   Возвращает boost::math::ccmath::detail::fmod_impl<Real>(x, y)
78 Иначе
80   Объявляет — using std::fmod;
81   Возвращает fmod(x, y)
```

<a id="sym-1685983"></a>

## boost::math::ccmath::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmod.hpp, строка 86 · function

```
auto boost::math::ccmath::fmod(T1 x,T2 y)
```

AST · строки 86–98

```
88 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
90   Операция — using promoted_type = boost::math::tools::promote_args_t<T1, T2>;
91   Возвращает boost::math::ccmath::fmod(promoted_type(x), promoted_type(y))
93 Иначе
95   Объявляет — using std::fmod;
96   Возвращает fmod(x, y)
```

<a id="sym-1685984"></a>

## boost::math::ccmath::fmodf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmod.hpp, строка 100 · function

```
float boost::math::ccmath::fmodf(float x,float y)
```

Возвращает результат boost::math::ccmath::fmod с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает boost::math::ccmath::fmod(x, y)
```

<a id="sym-1685985"></a>

## boost::math::ccmath::fmodl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fmod.hpp, строка 106 · function

```
long double boost::math::ccmath::fmodl(long double x,long double y)
```

Возвращает результат boost::math::ccmath::fmod с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает boost::math::ccmath::fmod(x, y)
```

<a id="sym-1685986"></a>

## boost::math::ccmath::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fpclassify.hpp, строка 24 · function

```
int fpclassify boost::math::ccmath::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T x)
```

AST · строки 24–38

```
26 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
28   Возвращает (boost::math::ccmath::isnan)(x) ? FP_NAN : (boost::math::ccmath::isinf)(x) ? FP_INFINITE : boost::math::ccmath::abs(x) == T(0) ? FP_ZERO : boost::math::ccmath::abs(x) > 0 && boost::math::ccmath::abs(x) < (std::numeric_limits<T>::min)() ? FP_SUBNORMAL : FP_NORMAL
33 Иначе
35   Объявляет — using boost::math::fpclassify;
36   Возвращает (fpclassify)(x)
```

<a id="sym-1685987"></a>

## boost::math::ccmath::fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/fpclassify.hpp, строка 41 · function

```
int boost::math::ccmath::fpclassify(Z x)
```

AST · строки 41–44

```
43 Возвращает boost::math::ccmath::fpclassify(static_cast<double>(x))
```

<a id="sym-1685988"></a>

## boost::math::ccmath::detail::frexp_zero_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/frexp.hpp, строка 26 · function

```
Real boost::math::ccmath::detail::frexp_zero_impl(Real arg,int * exp)
```

AST · строки 26–30

```
28 Записывает в *exp значение 0
29 Возвращает arg
```

<a id="sym-1685989"></a>

## boost::math::ccmath::detail::frexp_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/frexp.hpp, строка 33 · function

```
Real boost::math::ccmath::detail::frexp_impl(Real arg,int * exp)
```

AST · строки 33–59

```
35 Объявляет — const bool negative_arg = (arg < Real(0));
37 Объявляет — Real f = negative_arg ? -arg : arg;
38 Объявляет — int e2 = 0;
39 Объявляет — constexpr Real two_pow_32 = Real(4294967296);
41 Цикл с условием — while (f >= two_pow_32)
43   Записывает в f значение f / two_pow_32
44   Обновляет e2 операцией += с 32
47 Цикл с условием — while(f >= Real(1))
49   Записывает в f значение f / Real(2)
50   Операция — ++e2
53 Если (exp != nullptr)
55   Записывает в *exp значение e2
58 Возвращает !negative_arg ? f : -f
```

<a id="sym-1685990"></a>

## boost::math::ccmath::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/frexp.hpp, строка 64 · function

```
Real boost::math::ccmath::frexp(Real arg,int * exp)
```

AST · строки 64–79

```
66 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
68   Возвращает arg == Real(0) ? detail::frexp_zero_impl(arg, exp) : arg == Real(-0) ? detail::frexp_zero_impl(arg, exp) : boost::math::ccmath::isinf(arg) ? detail::frexp_zero_impl(arg, exp) : boost::math::ccmath::isnan(arg) ? detail::frexp_zero_impl(arg, exp) : boost::math::ccmath::detail::frexp_impl(arg, exp)
74 Иначе
76   Объявляет — using std::frexp;
77   Возвращает frexp(arg, exp)
```

<a id="sym-1685991"></a>

## boost::math::ccmath::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/frexp.hpp, строка 82 · function

```
double boost::math::ccmath::frexp(Z arg,int * exp)
```

AST · строки 82–85

```
84 Возвращает boost::math::ccmath::frexp(static_cast<double>(arg), exp)
```

<a id="sym-1685992"></a>

## boost::math::ccmath::frexpf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/frexp.hpp, строка 87 · function

```
float boost::math::ccmath::frexpf(float arg,int * exp)
```

Возвращает результат boost::math::ccmath::frexp с аргументами arg, exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает boost::math::ccmath::frexp(arg, exp)
```

<a id="sym-1685993"></a>

## boost::math::ccmath::frexpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/frexp.hpp, строка 93 · function

```
long double boost::math::ccmath::frexpl(long double arg,int * exp)
```

Возвращает результат boost::math::ccmath::frexp с аргументами arg, exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает boost::math::ccmath::frexp(arg, exp)
```

<a id="sym-1685994"></a>

## boost::math::ccmath::detail::hypot_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/hypot.hpp, строка 30 · function

```
T boost::math::ccmath::detail::hypot_impl(T x,T y)
```

AST · строки 30–47

```
32 Записывает в x значение boost::math::ccmath::abs(x)
33 Записывает в y значение boost::math::ccmath::abs(y)
35 Если (y > x)
37   Вызывает boost::math::ccmath::detail::swap(x, y)
40 Если (x * std::numeric_limits<T>::epsilon() >= y)
42   Возвращает x
45 Объявляет — T rat = y / x;
46 Возвращает x * boost::math::ccmath::sqrt(1 + rat * rat)
```

<a id="sym-1685995"></a>

## boost::math::ccmath::hypot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/hypot.hpp, строка 52 · function

```
Real boost::math::ccmath::hypot(Real x,Real y)
```

AST · строки 52–85

```
54 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
56   Если (boost::math::ccmath::abs(x) == static_cast<Real>(0))
58     Возвращает boost::math::ccmath::abs(y)
60   Иначе
60     Если (boost::math::ccmath::abs(y) == static_cast<Real>(0))
62       Возвращает boost::math::ccmath::abs(x)
65     Иначе
65       Если (boost::math::ccmath::isinf(x) || boost::math::ccmath::isinf(y))
67         Возвращает std::numeric_limits<Real>::infinity()
69       Иначе
69         Если (boost::math::ccmath::isnan(x))
71           Возвращает x
73         Иначе
73           Если (boost::math::ccmath::isnan(y))
75             Возвращает y
78   Возвращает boost::math::ccmath::detail::hypot_impl(x, y)
80 Иначе
82   Объявляет — using std::hypot;
83   Возвращает hypot(x, y)
```

<a id="sym-1685996"></a>

## boost::math::ccmath::hypot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/hypot.hpp, строка 88 · function

```
auto boost::math::ccmath::hypot(T1 x,T2 y)
```

AST · строки 88–100

```
90 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
92   Операция — using promoted_type = boost::math::tools::promote_args_t<T1, T2>;
93   Возвращает boost::math::ccmath::hypot(static_cast<promoted_type>(x), static_cast<promoted_type>(y))
95 Иначе
97   Объявляет — using std::hypot;
98   Возвращает hypot(x, y)
```

<a id="sym-1685997"></a>

## boost::math::ccmath::hypotf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/hypot.hpp, строка 102 · function

```
float boost::math::ccmath::hypotf(float x,float y)
```

Возвращает результат boost::math::ccmath::hypot с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает boost::math::ccmath::hypot(x, y)
```

<a id="sym-1685998"></a>

## boost::math::ccmath::hypotl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/hypot.hpp, строка 108 · function

```
long double boost::math::ccmath::hypotl(long double x,long double y)
```

Возвращает результат boost::math::ccmath::hypot с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает boost::math::ccmath::hypot(x, y)
```

<a id="sym-1685999"></a>

## boost::math::ccmath::ilogb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ilogb.hpp, строка 24 · function

```
int boost::math::ccmath::ilogb(Real arg)
```

AST · строки 24–38

```
26 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
28   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? FP_ILOGB0 : boost::math::ccmath::isinf(arg) ? INT_MAX : boost::math::ccmath::isnan(arg) ? FP_ILOGBNAN : static_cast<int>(boost::math::ccmath::logb(arg))
33 Иначе
35   Объявляет — using std::ilogb;
36   Возвращает ilogb(arg)
```

<a id="sym-1686000"></a>

## boost::math::ccmath::ilogb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ilogb.hpp, строка 41 · function

```
int boost::math::ccmath::ilogb(Z arg)
```

AST · строки 41–44

```
43 Возвращает boost::math::ccmath::ilogb(static_cast<double>(arg))
```

