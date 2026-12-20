# Записи 1705001–1706000

[По модулям](README.md) · [Предыдущий том](symbols-1705.md) · [Следующий том](symbols-1707.md)

<a id="sym-1705001"></a>

## boost::mysql::field_view::impl_t::impl_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/field_view.hpp, строка 592 · function

```
BOOST_CXX14_CONSTEXPR boost::mysql::field_view::impl_t::impl_t(time v)
```

Границы Ctags · строки 592–592

```
592 Пустое тело функции.
```

<a id="sym-1705002"></a>

## boost::mysql::field_view::impl_t::impl_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/field_view.hpp, строка 593 · function

```
BOOST_CXX14_CONSTEXPR boost::mysql::field_view::impl_t::impl_t(detail::string_view_offset v,bool is_blob)
```

Границы Ctags · строки 593–596

```
595 Пустое тело функции.
```

<a id="sym-1705003"></a>

## boost::mysql::field_view::impl_t::impl_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/field_view.hpp, строка 597 · function

```
BOOST_CXX14_CONSTEXPR boost::mysql::field_view::impl_t::impl_t(const detail::field_impl * v)
```

Границы Ctags · строки 597–600

```
599 Пустое тело функции.
```

<a id="sym-1705004"></a>

## boost::mysql::field_view::is_field_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/field_view.hpp, строка 603 · function

```
BOOST_CXX14_CONSTEXPR bool boost::mysql::field_view::is_field_ptr() const
```

Результат определяет оператор == для левого операнда impl_.ikind и правого операнда internal_kind::field_ptr.

AST · строки 603–606

```
605 Возвращает impl_.ikind == internal_kind::field_ptr
```

<a id="sym-1705005"></a>

## boost::mysql::field_view::check_kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/field_view.hpp, строка 607 · prototype

```
BOOST_CXX14_CONSTEXPR void boost::mysql::field_view::check_kind(internal_kind expected) const
```

[Разбор связанной реализации](symbols-1706.md#sym-1705116)

<a id="sym-1705006"></a>

## boost::mysql::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/field_view.hpp, строка 622 · prototype

```
BOOST_MYSQL_DECL std::ostream & boost::mysql::operator <<(std::ostream & os,const field_view & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705007"></a>

## boost::mysql::formattable_ref::formattable_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 129 · function

```
boost::mysql::formattable_ref::formattable_ref(Formattable && value)
```

AST · строки 129–132

```
130 Инициализирует — : impl_(detail::make_formattable_ref(std::forward<Formattable>(value)))
131 Пустое тело функции.
```

<a id="sym-1705008"></a>

## boost::mysql::format_arg::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 169 · function

```
boost::mysql::format_arg::format_arg(string_view name,formattable_ref value)
```

AST · строки 169–172

```
170 Инициализирует — : impl_{name, detail::access::get_impl(value)}
171 Пустое тело функции.
```

<a id="sym-1705009"></a>

## boost::mysql::format_context_base::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 207 · prototype

```
BOOST_MYSQL_DECL void boost::mysql::format_context_base::format_arg(detail::formattable_ref_impl arg,string_view format_spec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 276](symbols-1706.md#sym-1705014)

<a id="sym-1705010"></a>

## boost::mysql::format_context_base::format_context_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 210 · function

```
boost::mysql::format_context_base::format_context_base(detail::output_string_ref out,format_options opts,error_code ec={})
```

AST · строки 210–213

```
211 Инициализирует — : impl_{out, opts, ec}
212 Пустое тело функции.
```

<a id="sym-1705011"></a>

## boost::mysql::format_context_base::format_context_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 215 · function

```
boost::mysql::format_context_base::format_context_base(detail::output_string_ref out,const format_context_base & rhs)
```

AST · строки 215–218

```
216 Инициализирует — : impl_{out, rhs.impl_.opts, rhs.impl_.ec}
217 Пустое тело функции.
```

<a id="sym-1705012"></a>

## boost::mysql::format_context_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 220 · function

```
void boost::mysql::format_context_base::assign(const format_context_base & rhs)
```

AST · строки 220–225

```
223 Записывает в impl_.opts значение rhs.impl_.opts
224 Записывает в impl_.ec значение rhs.impl_.ec
```

<a id="sym-1705013"></a>

## boost::mysql::format_context_base::append_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 244 · function

```
format_context_base & boost::mysql::format_context_base::append_raw(constant_string_view sql)
```

Границы Ctags · строки 244–248

```
246 Вызывает impl_.output.append(sql.get())
247 Возвращает *this
```

<a id="sym-1705014"></a>

## boost::mysql::format_context_base::append_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 271 · function

```
format_context_base & boost::mysql::format_context_base::append_value(formattable_ref value,constant_string_view format_specifiers=string_view ())
```

Границы Ctags · строки 271–278

```
276 Вызывает format_arg(detail::access::get_impl(value), format_specifiers.get())
277 Возвращает *this
```

<a id="sym-1705015"></a>

## boost::mysql::format_context_base::add_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 294 · function

```
void boost::mysql::format_context_base::add_error(error_code ec)
```

AST · строки 294–298

```
296 Если (!impl_.ec)
297   Записывает в impl_.ec значение ec
```

<a id="sym-1705016"></a>

## boost::mysql::format_context_base::error_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 306 · function

```
error_code boost::mysql::format_context_base::error_state() const
```

AST · строки 306–306

```
306 Возвращает impl_.ec
```

<a id="sym-1705017"></a>

## boost::mysql::format_context_base::format_opts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 314 · function

```
format_options boost::mysql::format_context_base::format_opts() const
```

AST · строки 314–314

```
314 Возвращает impl_.opts
```

<a id="sym-1705018"></a>

## boost::mysql::basic_format_context::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 332 · function

```
detail::output_string_ref boost::mysql::basic_format_context::ref()
```

Возвращает результат detail::output_string_ref::create с аргументами output_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–332

```
332 Возвращает detail::output_string_ref::create(output_)
```

<a id="sym-1705019"></a>

## boost::mysql::basic_format_context::basic_format_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 345 · function

```
boost::mysql::basic_format_context::basic_format_context(format_options opts)
```

AST · строки 345–351

```
349 Инициализирует — : format_context_base(ref(), opts)
350 Пустое тело функции.
```

<a id="sym-1705020"></a>

## boost::mysql::basic_format_context::basic_format_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 365 · function

```
boost::mysql::basic_format_context::basic_format_context(format_options opts,OutputString && storage)
```

Передаёт управление output_.clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 365–372

```
371 Вызывает output_.clear()
```

<a id="sym-1705021"></a>

## boost::mysql::basic_format_context::basic_format_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 375 · prototype

```
boost::mysql::basic_format_context::basic_format_context(const basic_format_context &)
```

Явное объявление · строки 375–375

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1705022"></a>

## boost::mysql::basic_format_context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 376 · prototype

```
basic_format_context & boost::mysql::basic_format_context::operator =(const basic_format_context &)
```

Явное объявление · строки 376–376

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1705023"></a>

## boost::mysql::basic_format_context::basic_format_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 389 · function

```
boost::mysql::basic_format_context::basic_format_context(basic_format_context && rhs)
```

Границы Ctags · строки 389–395

```
394 Пустое тело функции.
```

<a id="sym-1705024"></a>

## boost::mysql::basic_format_context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 407 · function

```
basic_format_context & boost::mysql::basic_format_context::operator =(basic_format_context && rhs)
```

Границы Ctags · строки 407–415

```
412 Записывает в output_ значение std::move(rhs.output_)
413 Вызывает assign(rhs)
414 Возвращает *this
```

<a id="sym-1705025"></a>

## boost::mysql::basic_format_context::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 432 · function

```
system::result<OutputString> boost::mysql::basic_format_context::get()
```

Границы Ctags · строки 432–441

```
437 Объявляет — auto ec = error_state();
438 Если (ec)
439   Возвращает ec
440 Возвращает std::move(output_)
```

<a id="sym-1705026"></a>

## boost::mysql::format_sql_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 489 · function

```
void boost::mysql::format_sql_to(format_context_base & ctx,constant_string_view format_str,Formattable &&...args)
```

AST с фрагментами · строки 489–496

```
491 Объявляет — std::initializer_list<format_arg> args_il{ {string_view(), std::forward<Formattable>(args)} ... };
495 Вызывает detail::vformat_sql_to(ctx, format_str, args_il)
```

<a id="sym-1705027"></a>

## boost::mysql::format_sql_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 504 · function

```
void boost::mysql::format_sql_to(format_context_base & ctx,constant_string_view format_str,std::initializer_list<format_arg> args)
```

Передаёт управление detail::vformat_sql_to с аргументами ctx, format_str, args. Сам вызов записан как отдельная инструкция.

AST · строки 504–511

```
510 Вызывает detail::vformat_sql_to(ctx, format_str, args)
```

<a id="sym-1705028"></a>

## boost::mysql::format_sql

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 546 · prototype

```
std::string boost::mysql::format_sql(format_options opts,constant_string_view format_str,Formattable &&...args)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705131)

Комментарий исходника

```
\brief Composes a SQL query client-side.
\details
Parses `format_str` as a format string, substituting replacement fields (like `{}`, `{1}` or `{name}`)
by formatted arguments, extracted from `args`. `opts` is using to parse the string and format string
arguments.
\n
Formatting is performed as if \ref format_context::append_raw and \ref format_context::append_value
were called on a context created by this function.
\n

\par Exception safety
Strong guarantee. Memory allocations may throw. `boost::system::system_error` is thrown if an error
is found while formatting. See below for more info.

\par Errors
\li \ref client_errc::invalid_encoding if `args` contains a string with byte sequences
    that can't be decoded with the current character set.
\li \ref client_errc::unformattable_value if `args` contains a floating-point value
    that is NaN or infinity.
\li \ref client_errc::format_string_invalid_specifier if a replacement field includes
         a specifier not supported by the type being formatted.
\li Any other error generated by user-defined \ref formatter specializations.
\li \ref client_errc::format_string_invalid_syntax if `format_str` can't be parsed as
    a format string.
\li \ref client_errc::format_string_invalid_encoding if `format_str` contains byte byte sequences
    that can't be decoded with the current character set.
\li \ref client_errc::format_string_manual_auto_mix if `format_str` contains a mix of automatic
    (`{}`) and manual indexed (`{1}`) replacement fields.
\li \ref client_errc::format_arg_not_found if an argument referenced by `format_str` isn't present
    in `args` (there aren't enough arguments or a named argument is not found).
```

<a id="sym-1705029"></a>

## boost::mysql::format_sql

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/format_sql.hpp, строка 555 · prototype

```
BOOST_MYSQL_DECL std::string boost::mysql::format_sql(format_options opts,constant_string_view format_str,std::initializer_list<format_arg> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705030"></a>

## boost::mysql::handshake_params::handshake_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 61 · function

```
boost::mysql::handshake_params::handshake_params(string_view username,string_view password,string_view db="",std::uint16_t connection_col=default_collation,ssl_mode mode=ssl_mode::require,bool multi_queries=false)
```

AST · строки 61–76

```
69 Инициализирует — : username_(username), password_(password), database_(db), connection_collation_(connection_col), ssl_(mode), multi_queries_(multi_queries)
75 Пустое тело функции.
```

<a id="sym-1705031"></a>

## boost::mysql::handshake_params::username

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 83 · function

```
string_view boost::mysql::handshake_params::username() const
```

AST · строки 83–83

```
83 Возвращает username_
```

<a id="sym-1705032"></a>

## boost::mysql::handshake_params::set_username

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 90 · function

```
void boost::mysql::handshake_params::set_username(string_view value)
```

Выполняет присваивание username_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в username_ значение value
```

<a id="sym-1705033"></a>

## boost::mysql::handshake_params::password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 97 · function

```
string_view boost::mysql::handshake_params::password() const
```

AST · строки 97–97

```
97 Возвращает password_
```

<a id="sym-1705034"></a>

## boost::mysql::handshake_params::set_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 104 · function

```
void boost::mysql::handshake_params::set_password(string_view value)
```

Выполняет присваивание password_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в password_ значение value
```

<a id="sym-1705035"></a>

## boost::mysql::handshake_params::database

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 111 · function

```
string_view boost::mysql::handshake_params::database() const
```

AST · строки 111–111

```
111 Возвращает database_
```

<a id="sym-1705036"></a>

## boost::mysql::handshake_params::set_database

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 118 · function

```
void boost::mysql::handshake_params::set_database(string_view value)
```

Выполняет присваивание database_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–118

```
118 Записывает в database_ значение value
```

<a id="sym-1705037"></a>

## boost::mysql::handshake_params::connection_collation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 125 · function

```
std::uint16_t boost::mysql::handshake_params::connection_collation() const
```

AST · строки 125–125

```
125 Возвращает connection_collation_
```

<a id="sym-1705038"></a>

## boost::mysql::handshake_params::set_connection_collation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 132 · function

```
void boost::mysql::handshake_params::set_connection_collation(std::uint16_t value)
```

Выполняет присваивание connection_collation_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в connection_collation_ значение value
```

<a id="sym-1705039"></a>

## boost::mysql::handshake_params::ssl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 139 · function

```
ssl_mode boost::mysql::handshake_params::ssl() const
```

AST · строки 139–139

```
139 Возвращает ssl_
```

<a id="sym-1705040"></a>

## boost::mysql::handshake_params::set_ssl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 146 · function

```
void boost::mysql::handshake_params::set_ssl(ssl_mode value)
```

Выполняет присваивание ssl_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в ssl_ значение value
```

<a id="sym-1705041"></a>

## boost::mysql::handshake_params::multi_queries

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 153 · function

```
bool boost::mysql::handshake_params::multi_queries() const
```

AST · строки 153–153

```
153 Возвращает multi_queries_
```

<a id="sym-1705042"></a>

## boost::mysql::handshake_params::set_multi_queries

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/handshake_params.hpp, строка 160 · function

```
void boost::mysql::handshake_params::set_multi_queries(bool v)
```

Выполняет присваивание multi_queries_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–160

```
160 Записывает в multi_queries_ значение v
```

<a id="sym-1705043"></a>

## boost::mysql::any_connection::create_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/any_connection.ipp, строка 20 · function

```
std::unique_ptr<boost::mysql::detail::engine> boost::mysql::any_connection::create_engine(asio::any_io_executor ex,asio::ssl::context * ctx)
```

Границы Ctags · строки 20–27

```
25 Возвращает std::unique_ptr<detail::engine>(new detail::engine_impl<detail::variant_stream>(std::move(ex), ctx) )
```

<a id="sym-1705044"></a>

## boost::mysql::detail::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/character_set.ipp, строка 21 · function

```
bool boost::mysql::detail::in_range(unsigned char byte,unsigned char lower,unsigned char upper)
```

AST · строки 21–24

```
23 Возвращает byte >= lower && byte <= upper
```

<a id="sym-1705045"></a>

## boost::mysql::detail::next_char_utf8mb4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/character_set.ipp, строка 30 · function

```
std::size_t boost::mysql::detail::next_char_utf8mb4(span<const unsigned char> input)
```

Границы Ctags · строки 30–98

```
44 Вызывает BOOST_ASSERT(!input.empty())
46 Объявляет — auto first_char = input.front();
47 Вызывает BOOST_ASSERT(first_char >= 0x80)
49 Если (first_char < 0xc2)
51   Возвращает 0
53 Иначе
53   Если (first_char < 0xe0)
55     Возвращает (input.size() < 2u || !in_range(input[1], 0x80, 0xbf)) ? 0 : 2
57   Иначе
57     Если (first_char == 0xe0)
59       Возвращает (input.size() < 3u || !in_range(input[1], 0xa0, 0xbf) || !in_range(input[2], 0x80, 0xbf)) ? 0 : 3
62     Иначе
62       Если (first_char == 0xed)
64         Возвращает (input.size() < 3u || !in_range(input[1], 0x80, 0x9f) || !in_range(input[2], 0x80, 0xbf)) ? 0 : 3
67       Иначе
67         Если (first_char <= 0xef)
70           Возвращает (input.size() < 3u || !in_range(input[1], 0x80, 0xbf) || !in_range(input[2], 0x80, 0xbf)) ? 0 : 3
73         Иначе
73           Если (first_char == 0xf0)
75             Возвращает (input.size() < 4u || !in_range(input[1], 0x90, 0xbf) || !in_range(input[2], 0x80, 0xbf) || !in_range(input[3], 0x80, 0xbf)) ? 0 : 4
80           Иначе
80             Если (first_char <= 0xf3)
82               Возвращает (input.size() < 4u || !in_range(input[1], 0x80, 0xbf) || !in_range(input[2], 0x80, 0xbf) || !in_range(input[3], 0x80, 0xbf)) ? 0 : 4
87             Иначе
87               Если (first_char == 0xf4)
89                 Возвращает (input.size() < 4u || !in_range(input[1], 0x80, 0x8f) || !in_range(input[2], 0x80, 0xbf) || !in_range(input[3], 0x80, 0xbf)) ? 0 : 4
94               Иначе
96                 Возвращает 0
```

<a id="sym-1705046"></a>

## boost::mysql::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/column_type.ipp, строка 17 · function

```
std::ostream & boost::mysql::operator <<(std::ostream & os,column_type t)
```

Границы Ctags · строки 17–47

```
19 Выбор ветви — switch (t)
21   Ветка column_type::tinyint
21     Возвращает os << "tinyint"
22   Ветка column_type::smallint
22     Возвращает os << "smallint"
23   Ветка column_type::mediumint
23     Возвращает os << "mediumint"
24   Ветка column_type::int_
24     Возвращает os << "int_"
25   Ветка column_type::bigint
25     Возвращает os << "bigint"
26   Ветка column_type::float_
26     Возвращает os << "float_"
27   Ветка column_type::double_
27     Возвращает os << "double_"
28   Ветка column_type::decimal
28     Возвращает os << "decimal"
29   Ветка column_type::bit
29     Возвращает os << "bit"
30   Ветка column_type::year
30     Возвращает os << "year"
31   Ветка column_type::time
31     Возвращает os << "time"
32   Ветка column_type::date
32     Возвращает os << "date"
33   Ветка column_type::datetime
33     Возвращает os << "datetime"
34   Ветка column_type::timestamp
34     Возвращает os << "timestamp"
35   Ветка column_type::char_
35     Возвращает os << "char_"
36   Ветка column_type::varchar
36     Возвращает os << "varchar"
37   Ветка column_type::binary
37     Возвращает os << "binary"
38   Ветка column_type::varbinary
38     Возвращает os << "varbinary"
39   Ветка column_type::text
39     Возвращает os << "text"
40   Ветка column_type::blob
40     Возвращает os << "blob"
41   Ветка column_type::enum_
41     Возвращает os << "enum_"
42   Ветка column_type::set
42     Возвращает os << "set"
43   Ветка column_type::json
43     Возвращает os << "json"
44   Ветка column_type::geometry
44     Возвращает os << "geometry"
45   Ветка default
45     Возвращает os << "<unknown column type>"
```

<a id="sym-1705047"></a>

## boost::mysql::detail::new_connection_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 31 · function

```
connection_state * boost::mysql::detail::new_connection_state(std::size_t initial_buffer_size,std::size_t max_buffer_size,bool engine_supports_ssl)
```

AST · строки 31–44

```
37 Если (initial_buffer_size > max_buffer_size)
39   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument( "any_connection::any_connection: initial_buffer_size should be <= max_buffer_size" ))
43 Возвращает new connection_state(initial_buffer_size, max_buffer_size, engine_supports_ssl)
```

<a id="sym-1705048"></a>

## boost::mysql::detail::connection_state_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 50 · function

```
void boost::mysql::detail::connection_state_deleter::operator ()(connection_state * st) const
```

Границы Ctags · строки 50–50

```
50 Операция — delete st
```

<a id="sym-1705049"></a>

## boost::mysql::detail::get_shared_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 52 · function

```
std::vector<boost::mysql::field_view> & boost::mysql::detail::get_shared_fields(connection_state & st)
```

Границы Ctags · строки 52–55

```
54 Возвращает st.data().shared_fields
```

<a id="sym-1705050"></a>

## boost::mysql::detail::connection_impl::connection_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 57 · function

```
boost::mysql::detail::connection_impl::connection_impl(std::size_t read_buff_size,std::size_t max_buffer_size,std::unique_ptr<engine> eng)
```

Границы Ctags · строки 57–65

```
64 Пустое тело функции.
```

<a id="sym-1705051"></a>

## boost::mysql::detail::connection_impl::meta_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 67 · function

```
boost::mysql::metadata_mode boost::mysql::detail::connection_impl::meta_mode() const
```

Границы Ctags · строки 67–70

```
69 Возвращает st_->data().meta_mode
```

<a id="sym-1705052"></a>

## boost::mysql::detail::connection_impl::set_meta_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 72 · function

```
void boost::mysql::detail::connection_impl::set_meta_mode(metadata_mode v)
```

Границы Ctags · строки 72–72

```
72 Записывает в st_->data().meta_mode значение v
```

<a id="sym-1705053"></a>

## boost::mysql::detail::connection_impl::ssl_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 74 · function

```
bool boost::mysql::detail::connection_impl::ssl_active() const
```

Границы Ctags · строки 74–74

```
74 Возвращает st_->data().tls_active
```

<a id="sym-1705054"></a>

## boost::mysql::detail::connection_impl::backslash_escapes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 76 · function

```
bool boost::mysql::detail::connection_impl::backslash_escapes() const
```

Границы Ctags · строки 76–79

```
78 Возвращает st_->data().backslash_escapes
```

<a id="sym-1705055"></a>

## boost::mysql::detail::connection_impl::shared_diag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 81 · function

```
boost::mysql::diagnostics & boost::mysql::detail::connection_impl::shared_diag()
```

Границы Ctags · строки 81–84

```
83 Возвращает st_->data().shared_diag
```

<a id="sym-1705056"></a>

## boost::mysql::detail::connection_impl::current_character_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 87 · function

```
boost::system::result<boost::mysql::character_set> boost::mysql::detail::connection_impl::current_character_set() const
```

AST · строки 87–93

```
89 Объявляет — character_set charset = st_->data().current_charset;
90 Если (charset.name == nullptr)
91   Возвращает client_errc::unknown_character_set
92 Возвращает charset
```

<a id="sym-1705057"></a>

## boost::mysql::detail::connection_impl::connection_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 95 · function

```
boost::optional<std::uint32_t> boost::mysql::detail::connection_impl::connection_id() const
```

Границы Ctags · строки 95–102

```
97 Объявляет — const auto& data = st_->data();
98 Если (data.status == connection_status::not_connected)
99   Возвращает {}
100 Иначе
101   Возвращает data.connection_id
```

<a id="sym-1705058"></a>

## boost::mysql::detail::connection_impl::make_params_pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 104 · function

```
boost::mysql::detail::run_pipeline_algo_params boost::mysql::detail::connection_impl::make_params_pipeline(const pipeline_request & req,std::vector<stage_response> & response)
```

Границы Ctags · строки 104–111

```
109 Объявляет — const auto& req_impl = access::get_impl(req);
110 Возвращает {req_impl.buffer_, req_impl.stages_, &response}
```

<a id="sym-1705059"></a>

## boost::mysql::detail::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 114 · function

```
boost::mysql::detail::any_resumable_ref boost::mysql::detail::setup(connection_state & st,diagnostics & diag,const AlgoParams & params)
```

Возвращает результат st.setup с аргументами diag, params. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–121

```
120 Возвращает st.setup(diag, params)
```

<a id="sym-1705060"></a>

## boost::mysql::detail::get_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_impl.ipp, строка 124 · function

```
AlgoParams::result_type boost::mysql::detail::get_result(const connection_state & st)
```

Границы Ctags · строки 124–127

```
126 Возвращает st.result<AlgoParams>()
```

<a id="sym-1705061"></a>

## boost::mysql::detail::return_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_pool.ipp, строка 23 · function

```
void boost::mysql::detail::return_connection(pool_impl & pool,connection_node & node,bool should_reset)
```

Передаёт управление pool.return_connection с аргументами node, should_reset. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 23–30

```
29 Вызывает pool.return_connection(node, should_reset)
```

<a id="sym-1705062"></a>

## boost::mysql::detail::get_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_pool.ipp, строка 32 · function

```
boost::mysql::any_connection & boost::mysql::detail::get_connection(boost::mysql::detail::connection_node & node)
```

Возвращает результат node.connection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–36

```
35 Возвращает node.connection()
```

<a id="sym-1705063"></a>

## boost::mysql::connection_pool::connection_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_pool.ipp, строка 38 · function

```
boost::mysql::connection_pool::connection_pool(asio::any_io_executor ex,pool_params && params,int)
```

Границы Ctags · строки 38–41

```
40 Пустое тело функции.
```

<a id="sym-1705064"></a>

## boost::mysql::connection_pool::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_pool.ipp, строка 43 · function

```
boost::mysql::connection_pool::executor_type boost::mysql::connection_pool::get_executor()
```

Возвращает результат impl_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 43–46

```
45 Возвращает impl_->get_executor()
```

<a id="sym-1705065"></a>

## boost::mysql::connection_pool::async_run_erased

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_pool.ipp, строка 48 · function

```
void boost::mysql::connection_pool::async_run_erased(std::shared_ptr<detail::pool_impl> pool,asio::any_completion_handler<void (error_code)> handler)
```

Границы Ctags · строки 48–54

```
53 Вызывает pool->async_run(std::move(handler))
```

<a id="sym-1705066"></a>

## boost::mysql::connection_pool::async_get_connection_erased

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_pool.ipp, строка 56 · function

```
void boost::mysql::connection_pool::async_get_connection_erased(std::shared_ptr<detail::pool_impl> pool,diagnostics * diag,asio::any_completion_handler<void (error_code,pooled_connection)> handler)
```

Границы Ctags · строки 56–63

```
62 Вызывает pool->async_get_connection(diag, std::move(handler))
```

<a id="sym-1705067"></a>

## boost::mysql::connection_pool::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/connection_pool.ipp, строка 65 · function

```
void boost::mysql::connection_pool::cancel()
```

Границы Ctags · строки 65–69

```
67 Вызывает BOOST_ASSERT(valid())
68 Вызывает impl_->cancel()
```

<a id="sym-1705068"></a>

## boost::mysql::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/date.ipp, строка 21 · function

```
std::ostream & boost::mysql::operator <<(std::ostream & os,const date & value)
```

Границы Ctags · строки 21–26

```
23 Объявляет — char buffer[32]{};
24 Объявляет — std::size_t sz = detail::date_to_string(value.year(), value.month(), value.day(), buffer);
25 Возвращает os << string_view(buffer, sz)
```

<a id="sym-1705069"></a>

## boost::mysql::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/datetime.ipp, строка 21 · function

```
std::ostream & boost::mysql::operator <<(std::ostream & os,const datetime & value)
```

Границы Ctags · строки 21–36

```
23 Объявляет — char buffer[64]{};
24 Объявляет — std::size_t sz = detail::datetime_to_string( value.year(), value.month(), value.day(), value.hour(), value.minute(), value.second(), value.microsecond(), buffer );
34 Операция — os << string_view(buffer, sz)
35 Возвращает os
```

<a id="sym-1705070"></a>

## boost::mysql::detail::error_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 25 · function

```
const char * boost::mysql::detail::error_to_string(client_errc error)
```

AST · строки 25–105

```
27 Выбор ветви — switch (error)
29   Ветка client_errc::incomplete_message
29     Возвращает "An incomplete message was received from the server"
30   Ветка client_errc::extra_bytes
30     Возвращает "Unexpected extra bytes at the end of a message were received"
31   Ветка client_errc::sequence_number_mismatch
31     Возвращает "Mismatched sequence numbers"
32   Ветка client_errc::server_unsupported
33     Возвращает "The server does not support the minimum required capabilities to establish the " "connection"
35   Ветка client_errc::protocol_value_error
36     Возвращает "An unexpected value was found in a server-received message"
37   Ветка client_errc::unknown_auth_plugin
38     Возвращает "The user employs an authentication plugin not known to this library"
39   Ветка client_errc::auth_plugin_requires_ssl
40     Возвращает "The authentication plugin requires the connection to use SSL"
41   Ветка client_errc::wrong_num_params
42     Возвращает "The number of parameters passed to the prepared statement does not match the " "number of actual parameters"
44   Ветка client_errc::server_doesnt_support_ssl
45     Возвращает "The connection is configured to require SSL, but the server doesn't allow SSL connections. " "Configure SSL on your server or change your connection to not require SSL"
47   Ветка client_errc::metadata_check_failed
48     Возвращает "The static interface detected a type mismatch between your declared row type and what the " "server returned. Verify your type definitions."
50   Ветка client_errc::num_resultsets_mismatch
51     Возвращает "The static interface detected a mismatch between the number of resultsets passed as template " "arguments to static_results<T1, T2...>/static_execution_state<T1, T2...> and the number of " "results returned by server"
54   Ветка client_errc::static_row_parsing_error
55     Возвращает "The static interface encountered an error when parsing a field into a C++ data structure."
56   Ветка client_errc::row_type_mismatch
57     Возвращает "The StaticRow type passed to read_some_rows does not correspond to the resultset type being " "read"
59   Ветка client_errc::pool_not_running
60     Возвращает "Getting a connection from a connection_pool was cancelled before the pool was run. Ensure " "that you're calling connection_pool::async_run."
62   Ветка client_errc::pool_cancelled
63     Возвращает "Getting a connection from a connection_pool failed because the pool was cancelled."
64   Ветка client_errc::no_connection_available
65     Возвращает "Getting a connection from a connection_pool was cancelled before " "a connection was available."
67   Ветка client_errc::invalid_encoding
68     Возвращает "A string passed to a formatting function contains a byte sequence that can't be decoded with " "the current character set."
70   Ветка client_errc::unformattable_value
71     Возвращает "A formatting operation could not format one of its arguments."
72   Ветка client_errc::format_string_invalid_syntax
73     Возвращает "A format string with invalid syntax was provided to a SQL formatting function."
74   Ветка client_errc::format_string_invalid_encoding
75     Возвращает "A format string with an invalid byte sequence was provided to a SQL formatting function."
76   Ветка client_errc::format_string_manual_auto_mix
77     Возвращает "A format string mixes manual (e.g. {0}) and automatic (e.g. {}) indexing."
78   Ветка client_errc::format_string_invalid_specifier
79     Возвращает "The supplied format specifier is not supported by the type being formatted."
80   Ветка client_errc::format_arg_not_found
81     Возвращает "A format argument referenced by a format string was not found. Check the number of format " "arguments passed and their names."
83   Ветка client_errc::unknown_character_set
84     Возвращает "The character set used by the connection is not known by the client. Use set_character_set " "or async_set_character_set before invoking operations that require a known charset."
86   Ветка client_errc::max_buffer_size_exceeded
87     Возвращает "An operation attempted to read or write a packet larger than the maximum buffer size. " "Try increasing any_connection_params::max_buffer_size."
89   Ветка client_errc::operation_in_progress
90     Возвращает "Another operation is currently in progress for this connection. Make sure that a single " "connection does not run two asynchronous operations in parallel."
92   Ветка client_errc::not_connected
93     Возвращает "The requested operation requires an established session. Call async_connect before invoking " "other operations."
95   Ветка client_errc::engaged_in_multi_function
96     Возвращает "The connection is currently engaged in a multi-function operation." "Finish the current operation by calling async_read_some_rows and async_read_resultset_head " "before " "starting any other operation."
100   Ветка client_errc::not_engaged_in_multi_function
101     Возвращает "The operation requires the connection to be engaged in a multi-function operation. " "Use async_start_execution to start one."
103   Ветка default
103     Возвращает "<unknown MySQL client error>"
```

<a id="sym-1705071"></a>

## boost::mysql::detail::error_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 107 · function

```
const char * boost::mysql::detail::error_to_string(common_server_errc v)
```

AST · строки 107–111

```
109 Объявляет — const char* res = detail::common_error_to_string(static_cast<int>(v));
110 Возвращает res ? res : "<unknown server error>"
```

<a id="sym-1705072"></a>

## boost::mysql::detail::client_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 116 · function

```
const char * boost::mysql::detail::client_category::name() const
```

AST · строки 116–116

```
116 Возвращает "mysql.client"
```

<a id="sym-1705073"></a>

## boost::mysql::detail::client_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 117 · function

```
std::string boost::mysql::detail::client_category::message(int ev) const
```

AST · строки 117–117

```
117 Возвращает error_to_string(static_cast<client_errc>(ev))
```

<a id="sym-1705074"></a>

## boost::mysql::detail::common_server_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 123 · function

```
const char * boost::mysql::detail::common_server_category::name() const
```

AST · строки 123–123

```
123 Возвращает "mysql.common-server"
```

<a id="sym-1705075"></a>

## boost::mysql::detail::common_server_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 124 · function

```
std::string boost::mysql::detail::common_server_category::message(int ev) const
```

AST · строки 124–127

```
126 Возвращает error_to_string(static_cast<common_server_errc>(ev))
```

<a id="sym-1705076"></a>

## boost::mysql::detail::mysql_server_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 133 · function

```
const char * boost::mysql::detail::mysql_server_category::name() const
```

AST · строки 133–133

```
133 Возвращает "mysql.mysql-server"
```

<a id="sym-1705077"></a>

## boost::mysql::detail::mysql_server_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 134 · function

```
std::string boost::mysql::detail::mysql_server_category::message(int ev) const
```

Возвращает результат detail::mysql_error_to_string с аргументами ev. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает detail::mysql_error_to_string(ev)
```

<a id="sym-1705078"></a>

## boost::mysql::detail::mariadb_server_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 140 · function

```
const char * boost::mysql::detail::mariadb_server_category::name() const
```

AST · строки 140–140

```
140 Возвращает "mysql.mariadb-server"
```

<a id="sym-1705079"></a>

## boost::mysql::detail::mariadb_server_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 141 · function

```
std::string boost::mysql::detail::mariadb_server_category::message(int ev) const
```

Возвращает результат detail::mariadb_error_to_string с аргументами ev. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает detail::mariadb_error_to_string(ev)
```

<a id="sym-1705080"></a>

## boost::mysql::detail::all_categories::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 153 · function

```
const all_categories & boost::mysql::detail::all_categories::get()
```

Границы Ctags · строки 153–157

```
155 Объявляет — static all_categories res;
156 Возвращает res
```

<a id="sym-1705081"></a>

## boost::mysql::get_client_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 164 · function

```
const boost::system::error_category & boost::mysql::get_client_category()
```

Границы Ctags · строки 164–167

```
166 Возвращает detail::all_categories::get().client
```

<a id="sym-1705082"></a>

## boost::mysql::get_common_server_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 169 · function

```
const boost::system::error_category & boost::mysql::get_common_server_category()
```

Границы Ctags · строки 169–172

```
171 Возвращает detail::all_categories::get().common_server
```

<a id="sym-1705083"></a>

## boost::mysql::get_mysql_server_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 174 · function

```
const boost::system::error_category & boost::mysql::get_mysql_server_category()
```

Границы Ctags · строки 174–177

```
176 Возвращает detail::all_categories::get().mysql_server
```

<a id="sym-1705084"></a>

## boost::mysql::get_mariadb_server_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/error_categories.ipp, строка 179 · function

```
const boost::system::error_category & boost::mysql::get_mariadb_server_category()
```

Границы Ctags · строки 179–182

```
181 Возвращает detail::all_categories::get().mariadb_server
```

<a id="sym-1705085"></a>

## boost::mysql::detail::escape_sequence::escape_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/escape_string.ipp, строка 33 · prototype

```
boost::mysql::detail::escape_sequence::escape_sequence()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705086"></a>

## boost::mysql::detail::escape_sequence::escape_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/escape_string.ipp, строка 34 · function

```
boost::mysql::detail::escape_sequence::escape_sequence(char ch1,char ch2)
```

AST · строки 34–34

```
34 Инициализирует — : data_{ch1, ch2}
34 Пустое тело функции.
```

<a id="sym-1705087"></a>

## boost::mysql::detail::escape_sequence::is_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/escape_string.ipp, строка 36 · function

```
bool boost::mysql::detail::escape_sequence::is_escape() const
```

AST · строки 36–36

```
36 Возвращает data_[0] != '\0'
```

<a id="sym-1705088"></a>

## boost::mysql::detail::escape_sequence::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/escape_string.ipp, строка 37 · function

```
string_view boost::mysql::detail::escape_sequence::data() const
```

Возвращает результат string_view с аргументами data_, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает string_view(data_, 2)
```

<a id="sym-1705089"></a>

## boost::mysql::detail::escape_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/escape_string.ipp, строка 44 · function

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::escape_impl(string_view input,character_set charset,Escaper escaper,output_string_ref output)
```

AST · строки 44–84

```
46 Объявляет — const char* it = input.data();
47 Объявляет — const char* end = it + input.size();
51 Объявляет — const char* raw_begin = it;
52 Цикл с условием — while (it != end)
54   Объявляет — escape_sequence seq = escaper(*it);
55   Если (seq.is_escape())
58     Вызывает output.append({raw_begin, it})
61     Вызывает output.append(seq.data())
64     Операция — ++it
67     Записывает в raw_begin значение it
69   Иначе
72     Объявляет — std::size_t char_size = detail::call_next_char(charset, it, end);
73     Если (char_size == 0u)
74       Возвращает client_errc::invalid_encoding
75     Обновляет it операцией += с char_size
80 Вызывает output.append({raw_begin, end})
83 Возвращает error_code()
```

<a id="sym-1705090"></a>

## boost::mysql::detail::backslash_escaper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/escape_string.ipp, строка 88 · function

```
escape_sequence boost::mysql::detail::backslash_escaper::operator ()(char input) const
```

AST · строки 88–101

```
90 Выбор ветви — switch (input)
92   Ветка '\0'
92     Возвращает {'\\', '0'}
93   Ветка '\n'
93     Возвращает {'\\', 'n'}
94   Ветка '\r'
94     Возвращает {'\\', 'r'}
95   Ветка '\\'
95     Возвращает {'\\', '\\'}
96   Ветка '\''
96     Возвращает {'\\', '\''}
97   Ветка '"'
97     Возвращает {'\\', '"'}
98   Ветка '\x1a'
98     Возвращает {'\\', 'Z'}
99   Ветка default
99     Возвращает escape_sequence()
```

<a id="sym-1705091"></a>

## boost::mysql::detail::quote_escaper::quote_escaper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/escape_string.ipp, строка 108 · function

```
boost::mysql::detail::quote_escaper::quote_escaper(char q)
```

AST · строки 108–108

```
108 Инициализирует — : quot(q)
108 Пустое тело функции.
```

<a id="sym-1705092"></a>

## boost::mysql::detail::quote_escaper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/escape_string.ipp, строка 110 · function

```
escape_sequence boost::mysql::detail::quote_escaper::operator ()(char input) const
```

AST · строки 110–113

```
112 Возвращает input == quot ? escape_sequence(quot, quot) : escape_sequence()
```

<a id="sym-1705093"></a>

## boost::mysql::detail::escape_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/escape_string.ipp, строка 120 · function

```
boost::mysql::error_code boost::mysql::detail::escape_string(string_view input,const format_options & opts,char escape_char,output_string_ref output)
```

Границы Ctags · строки 120–130

```
127 Возвращает (escape_char == '`' || !opts.backslash_escapes) ? detail::escape_impl(input, opts.charset, quote_escaper(escape_char), output) : detail::escape_impl(input, opts.charset, backslash_escaper(), output)
```

<a id="sym-1705094"></a>

## boost::mysql::detail::execution_state_impl::on_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/execution_state_impl.ipp, строка 18 · function

```
void boost::mysql::detail::execution_state_impl::on_ok_packet_impl(const ok_view & pack)
```

Границы Ctags · строки 18–26

```
20 Записывает в eof_data_.has_value значение true
21 Записывает в eof_data_.affected_rows значение pack.affected_rows
22 Записывает в eof_data_.last_insert_id значение pack.last_insert_id
23 Записывает в eof_data_.warnings значение pack.warnings
24 Записывает в eof_data_.is_out_params значение pack.is_out_params()
25 Вызывает info_.assign(pack.info.begin(), pack.info.end())
```

<a id="sym-1705095"></a>

## boost::mysql::detail::execution_state_impl::reset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/execution_state_impl.ipp, строка 28 · function

```
void boost::mysql::detail::execution_state_impl::reset_impl()
```

Границы Ctags · строки 28–33

```
30 Вызывает meta_.clear()
31 Записывает в eof_data_ значение ok_data()
32 Вызывает info_.clear()
```

<a id="sym-1705096"></a>

## boost::mysql::detail::execution_state_impl::on_head_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/execution_state_impl.ipp, строка 36 · function

```
boost::mysql::error_code boost::mysql::detail::execution_state_impl::on_head_ok_packet_impl(const ok_view & pack,diagnostics &)
```

AST · строки 36–41

```
38 Вызывает on_new_resultset()
39 Вызывает on_ok_packet_impl(pack)
40 Возвращает error_code()
```

<a id="sym-1705097"></a>

## boost::mysql::detail::execution_state_impl::on_num_meta_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/execution_state_impl.ipp, строка 43 · function

```
void boost::mysql::detail::execution_state_impl::on_num_meta_impl(std::size_t num_columns)
```

Границы Ctags · строки 43–47

```
45 Вызывает on_new_resultset()
46 Вызывает meta_.reserve(num_columns)
```

<a id="sym-1705098"></a>

## boost::mysql::detail::execution_state_impl::on_meta_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/execution_state_impl.ipp, строка 50 · function

```
boost::mysql::error_code boost::mysql::detail::execution_state_impl::on_meta_impl(const coldef_view & coldef,bool,diagnostics &)
```

AST · строки 50–54

```
52 Вызывает meta_.push_back(create_meta(coldef))
53 Возвращает error_code()
```

<a id="sym-1705099"></a>

## boost::mysql::detail::execution_state_impl::on_row_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/execution_state_impl.ipp, строка 56 · function

```
boost::mysql::error_code boost::mysql::detail::execution_state_impl::on_row_impl(span<const std::uint8_t> msg,const output_ref &,std::vector<field_view> & fields)
```

Границы Ctags · строки 56–68

```
64 Объявляет — span<field_view> storage = add_fields(fields, meta_.size());
67 Возвращает deserialize_row(encoding(), msg, meta_, storage)
```

<a id="sym-1705100"></a>

## boost::mysql::detail::execution_state_impl::on_row_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/execution_state_impl.ipp, строка 70 · function

```
boost::mysql::error_code boost::mysql::detail::execution_state_impl::on_row_ok_packet_impl(const ok_view & pack)
```

Границы Ctags · строки 70–75

```
73 Вызывает on_ok_packet_impl(pack)
74 Возвращает error_code()
```

<a id="sym-1705101"></a>

## boost::mysql::detail::to_blob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field.ipp, строка 21 · function

```
blob boost::mysql::detail::to_blob(blob_view v)
```

AST · строки 21–21

```
21 Возвращает blob(v.data(), v.data() + v.size())
```

<a id="sym-1705102"></a>

## boost::mysql::field::from_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field.ipp, строка 27 · function

```
void boost::mysql::field::from_view(const field_view & fv)
```

Границы Ctags · строки 27–42

```
29 Выбор ветви — switch (fv.kind())
31   Ветка field_kind::null
31     Вызывает repr_.data.emplace<detail::field_impl::null_t>()
31     Выходит из ближайшего цикла или switch — break;
32   Ветка field_kind::int64
32     Вызывает repr_.data.emplace<std::int64_t>(fv.get_int64())
32     Выходит из ближайшего цикла или switch — break;
33   Ветка field_kind::uint64
33     Вызывает repr_.data.emplace<std::uint64_t>(fv.get_uint64())
33     Выходит из ближайшего цикла или switch — break;
34   Ветка field_kind::string
34     Вызывает repr_.data.emplace<std::string>(fv.get_string())
34     Выходит из ближайшего цикла или switch — break;
35   Ветка field_kind::blob
35     Вызывает repr_.data.emplace<blob>(detail::to_blob(fv.get_blob()))
35     Выходит из ближайшего цикла или switch — break;
36   Ветка field_kind::float_
36     Вызывает repr_.data.emplace<float>(fv.get_float())
36     Выходит из ближайшего цикла или switch — break;
37   Ветка field_kind::double_
37     Вызывает repr_.data.emplace<double>(fv.get_double())
37     Выходит из ближайшего цикла или switch — break;
38   Ветка field_kind::date
38     Вызывает repr_.data.emplace<date>(fv.get_date())
38     Выходит из ближайшего цикла или switch — break;
39   Ветка field_kind::datetime
39     Вызывает repr_.data.emplace<datetime>(fv.get_datetime())
39     Выходит из ближайшего цикла или switch — break;
40   Ветка field_kind::time
40     Вызывает repr_.data.emplace<time>(fv.get_time())
40     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1705103"></a>

## boost::mysql::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field.ipp, строка 44 · function

```
std::ostream & boost::mysql::operator <<(std::ostream & os,const field & value)
```

Границы Ctags · строки 44–47

```
46 Возвращает os << field_view(value)
```

<a id="sym-1705104"></a>

## boost::mysql::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_kind.ipp, строка 17 · function

```
std::ostream & boost::mysql::operator <<(std::ostream & os,boost::mysql::field_kind v)
```

Границы Ctags · строки 17–32

```
19 Выбор ветви — switch (v)
21   Ветка field_kind::null
21     Возвращает os << "null"
22   Ветка field_kind::int64
22     Возвращает os << "int64"
23   Ветка field_kind::uint64
23     Возвращает os << "uint64"
24   Ветка field_kind::string
24     Возвращает os << "string"
25   Ветка field_kind::float_
25     Возвращает os << "float_"
26   Ветка field_kind::double_
26     Возвращает os << "double_"
27   Ветка field_kind::date
27     Возвращает os << "date"
28   Ветка field_kind::datetime
28     Возвращает os << "datetime"
29   Ветка field_kind::time
29     Возвращает os << "time"
30   Ветка default
30     Возвращает os << "<invalid>"
```

<a id="sym-1705105"></a>

## boost::mysql::detail::blobs_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 26 · function

```
bool boost::mysql::detail::blobs_equal(blob_view b1,blob_view b2)
```

AST · строки 26–31

```
28 Если (b1.size() != b2.size())
29   Возвращает false
30 Возвращает b1.empty() || std::memcmp(b1.data(), b2.data(), b2.size()) == 0
```

<a id="sym-1705106"></a>

## boost::mysql::field_view::kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 37 · function

```
BOOST_CXX14_CONSTEXPR boost::mysql::field_kind boost::mysql::field_view::kind() const
```

Границы Ctags · строки 37–55

```
39 Выбор ветви — switch (impl_.ikind)
41   Ветка internal_kind::null
41     Возвращает field_kind::null
42   Ветка internal_kind::int64
42     Возвращает field_kind::int64
43   Ветка internal_kind::uint64
43     Возвращает field_kind::uint64
44   Ветка internal_kind::string
44     Возвращает field_kind::string
45   Ветка internal_kind::blob
45     Возвращает field_kind::blob
46   Ветка internal_kind::float_
46     Возвращает field_kind::float_
47   Ветка internal_kind::double_
47     Возвращает field_kind::double_
48   Ветка internal_kind::date
48     Возвращает field_kind::date
49   Ветка internal_kind::datetime
49     Возвращает field_kind::datetime
50   Ветка internal_kind::time
50     Возвращает field_kind::time
51   Ветка internal_kind::field_ptr
51     Возвращает impl_.repr.field_ptr->kind()
53   Ветка default
53     Возвращает field_kind::null
```

<a id="sym-1705107"></a>

## boost::mysql::field_view::as_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 57 · function

```
BOOST_CXX14_CONSTEXPR std::int64_t boost::mysql::field_view::as_int64() const
```

Границы Ctags · строки 57–63

```
59 Если (is_field_ptr())
60   Возвращает impl_.repr.field_ptr->as<std::int64_t>()
61 Вызывает check_kind(internal_kind::int64)
62 Возвращает impl_.repr.int64
```

<a id="sym-1705108"></a>

## boost::mysql::field_view::as_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 65 · function

```
BOOST_CXX14_CONSTEXPR std::uint64_t boost::mysql::field_view::as_uint64() const
```

Границы Ctags · строки 65–71

```
67 Если (is_field_ptr())
68   Возвращает impl_.repr.field_ptr->as<std::uint64_t>()
69 Вызывает check_kind(internal_kind::uint64)
70 Возвращает impl_.repr.uint64
```

<a id="sym-1705109"></a>

## boost::mysql::field_view::as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 73 · function

```
BOOST_CXX14_CONSTEXPR boost::mysql::string_view boost::mysql::field_view::as_string() const
```

Границы Ctags · строки 73–79

```
75 Если (is_field_ptr())
76   Возвращает impl_.repr.field_ptr->as<std::string>()
77 Вызывает check_kind(internal_kind::string)
78 Возвращает impl_.repr.string
```

<a id="sym-1705110"></a>

## boost::mysql::field_view::as_blob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 81 · function

```
BOOST_CXX14_CONSTEXPR boost::mysql::blob_view boost::mysql::field_view::as_blob() const
```

Границы Ctags · строки 81–87

```
83 Если (is_field_ptr())
84   Возвращает impl_.repr.field_ptr->as<blob>()
85 Вызывает check_kind(internal_kind::blob)
86 Возвращает impl_.repr.blob
```

<a id="sym-1705111"></a>

## boost::mysql::field_view::as_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 89 · function

```
BOOST_CXX14_CONSTEXPR float boost::mysql::field_view::as_float() const
```

Границы Ctags · строки 89–95

```
91 Если (is_field_ptr())
92   Возвращает impl_.repr.field_ptr->as<float>()
93 Вызывает check_kind(internal_kind::float_)
94 Возвращает impl_.repr.float_
```

<a id="sym-1705112"></a>

## boost::mysql::field_view::as_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 97 · function

```
BOOST_CXX14_CONSTEXPR double boost::mysql::field_view::as_double() const
```

Границы Ctags · строки 97–103

```
99 Если (is_field_ptr())
100   Возвращает impl_.repr.field_ptr->as<double>()
101 Вызывает check_kind(internal_kind::double_)
102 Возвращает impl_.repr.double_
```

<a id="sym-1705113"></a>

## boost::mysql::field_view::as_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 105 · function

```
BOOST_CXX14_CONSTEXPR boost::mysql::date boost::mysql::field_view::as_date() const
```

Границы Ctags · строки 105–111

```
107 Если (is_field_ptr())
108   Возвращает impl_.repr.field_ptr->as<date>()
109 Вызывает check_kind(internal_kind::date)
110 Возвращает impl_.repr.date_
```

<a id="sym-1705114"></a>

## boost::mysql::field_view::as_datetime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 113 · function

```
BOOST_CXX14_CONSTEXPR boost::mysql::datetime boost::mysql::field_view::as_datetime() const
```

Границы Ctags · строки 113–119

```
115 Если (is_field_ptr())
116   Возвращает impl_.repr.field_ptr->as<datetime>()
117 Вызывает check_kind(internal_kind::datetime)
118 Возвращает impl_.repr.datetime_
```

<a id="sym-1705115"></a>

## boost::mysql::field_view::as_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 121 · function

```
BOOST_CXX14_CONSTEXPR boost::mysql::time boost::mysql::field_view::as_time() const
```

Границы Ctags · строки 121–127

```
123 Если (is_field_ptr())
124   Возвращает impl_.repr.field_ptr->as<time>()
125 Вызывает check_kind(internal_kind::time)
126 Возвращает impl_.repr.time_
```

<a id="sym-1705116"></a>

## boost::mysql::field_view::check_kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 129 · function

```
BOOST_CXX14_CONSTEXPR void boost::mysql::field_view::check_kind(internal_kind expected) const
```

Границы Ctags · строки 129–133

```
131 Если (impl_.ikind != expected)
132   Вызывает BOOST_THROW_EXCEPTION(bad_field_access())
```

<a id="sym-1705117"></a>

## boost::mysql::field_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.hpp, строка 135 · function

```
BOOST_CXX14_CONSTEXPR bool boost::mysql::field_view::operator ==(const field_view & rhs) const
```

Границы Ctags · строки 135–183

```
138 Если (impl_.ikind == internal_kind::sv_offset_string || impl_.ikind == internal_kind::sv_offset_blob)
140   Возвращает rhs.impl_.ikind == impl_.ikind && impl_.repr.sv_offset_ == rhs.impl_.repr.sv_offset_
143 Объявляет — auto k = kind(), rhs_k = rhs.kind();
144 Выбор ветви — switch (k)
146   Ветка field_kind::null
146     Возвращает rhs_k == field_kind::null
147   Ветка field_kind::int64
148     Если (rhs_k == field_kind::int64)
149       Возвращает get_int64() == rhs.get_int64()
150     Иначе
150       Если (rhs_k == field_kind::uint64)
152         Объявляет — std::int64_t this_val = get_int64();
153         Если (this_val < 0)
154           Возвращает false
155         Иначе
156           Возвращает static_cast<std::uint64_t>(this_val) == rhs.get_uint64()
158       Иначе
159         Возвращает false
160   Ветка field_kind::uint64
161     Если (rhs_k == field_kind::uint64)
162       Возвращает get_uint64() == rhs.get_uint64()
163     Иначе
163       Если (rhs_k == field_kind::int64)
165         Объявляет — std::int64_t rhs_val = rhs.get_int64();
166         Если (rhs_val < 0)
167           Возвращает false
168         Иначе
169           Возвращает static_cast<std::uint64_t>(rhs_val) == get_uint64()
171       Иначе
172         Возвращает false
173   Ветка field_kind::string
173     Возвращает rhs_k == field_kind::string && get_string() == rhs.get_string()
174   Ветка field_kind::blob
175     Возвращает rhs_k == field_kind::blob && detail::blobs_equal(get_blob(), rhs.get_blob())
176   Ветка field_kind::float_
176     Возвращает rhs_k == field_kind::float_ && get_float() == rhs.get_float()
177   Ветка field_kind::double_
177     Возвращает rhs_k == field_kind::double_ && get_double() == rhs.get_double()
178   Ветка field_kind::date
178     Возвращает rhs_k == field_kind::date && get_date() == rhs.get_date()
179   Ветка field_kind::datetime
179     Возвращает rhs_k == field_kind::datetime && get_datetime() == rhs.get_datetime()
180   Ветка field_kind::time
180     Возвращает rhs_k == field_kind::time && get_time() == rhs.get_time()
181   Ветка default
181     Вызывает BOOST_ASSERT(false)
181     Возвращает false
```

<a id="sym-1705118"></a>

## boost::mysql::detail::print_blob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.ipp, строка 28 · function

```
std::ostream & boost::mysql::detail::print_blob(std::ostream & os,blob_view value)
```

Границы Ctags · строки 28–50

```
30 Если (value.empty())
31   Возвращает os << "{}"
33 Объявляет — char buffer[16]{'0', 'x'};
35 Операция — os << "{ "
36 Цикл — for (std::size_t i = 0; i < value.size(); ++i)
39   Если (i != 0)
40     Операция — os << ", "
43   Вызывает byte_to_hex(value[i], buffer + 2)
46   Операция — os << string_view(buffer, 4)
48 Операция — os << " }"
49 Возвращает os
```

<a id="sym-1705119"></a>

## boost::mysql::detail::print_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.ipp, строка 52 · function

```
std::ostream & boost::mysql::detail::print_time(std::ostream & os,const boost::mysql::time & value)
```

Границы Ctags · строки 52–58

```
54 Объявляет — char buffer[64]{};
55 Объявляет — std::size_t sz = detail::time_to_string(value, buffer);
56 Операция — os << string_view(buffer, sz)
57 Возвращает os
```

<a id="sym-1705120"></a>

## boost::mysql::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/field_view.ipp, строка 64 · function

```
std::ostream & boost::mysql::operator <<(std::ostream & os,const field_view & value)
```

Границы Ctags · строки 64–86

```
67 Если (value.impl_.is_string_offset() || value.impl_.is_blob_offset())
69   Возвращает os << "<sv_offset>"
72 Выбор ветви — switch (value.kind())
74   Ветка field_kind::null
74     Возвращает os << "<NULL>"
75   Ветка field_kind::int64
75     Возвращает os << value.get_int64()
76   Ветка field_kind::uint64
76     Возвращает os << value.get_uint64()
77   Ветка field_kind::string
77     Возвращает os << value.get_string()
78   Ветка field_kind::blob
78     Возвращает detail::print_blob(os, value.get_blob())
79   Ветка field_kind::float_
79     Возвращает os << value.get_float()
80   Ветка field_kind::double_
80     Возвращает os << value.get_double()
81   Ветка field_kind::date
81     Возвращает os << value.get_date()
82   Ветка field_kind::datetime
82     Возвращает os << value.get_datetime()
83   Ветка field_kind::time
83     Возвращает detail::print_time(os, value.get_time())
84   Ветка default
84     Вызывает BOOST_ASSERT(false)
84     Возвращает os
```

<a id="sym-1705121"></a>

## boost::mysql::detail::parse_range_specifiers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 24 · prototype

```
BOOST_MYSQL_DECL std::pair<bool,string_view> boost::mysql::detail::parse_range_specifiers(const char * spec_begin,const char * spec_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705122"></a>

## boost::mysql::detail::do_format_custom_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 28 · function

```
bool boost::mysql::detail::do_format_custom_formatter(const void * obj,const char * spec_begin,const char * spec_end,format_context_base & ctx)
```

AST · строки 28–55

```
36 Операция — using U = typename std::remove_const<T>::type;
38 Объявляет — formatter<U> fmt;
41 Объявляет — const char* it = fmt.parse(spec_begin, spec_end);
42 Если (it != spec_end)
44   Возвращает false
48 Объявляет — auto& value = *const_cast<T*>(static_cast<const T*>(obj));
51 Вызывает fmt.format(value, ctx)
54 Возвращает true
```

<a id="sym-1705123"></a>

## boost::mysql::detail::do_format_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 59 · function

```
bool boost::mysql::detail::do_format_range(const void * obj,const char * spec_begin,const char * spec_end,format_context_base & ctx)
```

AST · строки 59–80

```
62 Объявляет — auto res = detail::parse_range_specifiers(spec_begin, spec_end);
63 Если (!res.first)
64   Возвращает false
65 Объявляет — auto spec = runtime(res.second);
68 Объявляет — auto& value = *const_cast<T*>(static_cast<const T*>(obj));
71 Объявляет — bool is_first = true;
72 Цикл — for (auto it = std::begin(value); it != std::end(value); ++it)
74   Если (!is_first)
75     Вызывает ctx.append_raw(", ")
76   Записывает в is_first значение false
77   Вызывает ctx.append_value(*it, spec)
79 Возвращает true
```

<a id="sym-1705124"></a>

## boost::mysql::detail::make_formattable_ref_custom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 83 · function

```
formattable_ref_impl boost::mysql::detail::make_formattable_ref_custom(formattable_ref v,std::true_type)
```

Возвращает результат access::get_impl с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–89

```
88 Возвращает access::get_impl(v)
```

<a id="sym-1705125"></a>

## boost::mysql::detail::make_formattable_ref_custom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 93 · function

```
formattable_ref_impl boost::mysql::detail::make_formattable_ref_custom(T && v,std::false_type)
```

AST · строки 93–113

```
100 Операция — static_assert( has_specialized_formatter<T>(), "T is not formattable. Please use a formattable type or specialize formatter<T> to make it " "formattable" );
108 Возвращает { formattable_ref_impl::type_t::fn_and_ptr, formattable_ref_impl:: fn_and_ptr{&v, &do_format_custom_formatter<typename std::remove_reference<T>::type>} }
```

<a id="sym-1705126"></a>

## boost::mysql::detail::make_formattable_ref_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 117 · function

```
formattable_ref_impl boost::mysql::detail::make_formattable_ref_range(T && v,std::true_type)
```

AST · строки 117–128

```
124 Возвращает { formattable_ref_impl::type_t::fn_and_ptr, formattable_ref_impl::fn_and_ptr{&v, &do_format_range<typename std::remove_reference<T>::type>} }
```

<a id="sym-1705127"></a>

## boost::mysql::detail::make_formattable_ref_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 131 · function

```
formattable_ref_impl boost::mysql::detail::make_formattable_ref_range(T && v,std::false_type)
```

AST · строки 131–137

```
136 Возвращает make_formattable_ref_custom(std::forward<T>(v), is_formattable_ref<T>())
```

<a id="sym-1705128"></a>

## boost::mysql::detail::make_formattable_ref_writable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 141 · function

```
formattable_ref_impl boost::mysql::detail::make_formattable_ref_writable(const T & v,std::true_type)
```

AST · строки 141–152

```
147 Возвращает { std::is_convertible<T, string_view>::value ? formattable_ref_impl::type_t::field_with_specs : formattable_ref_impl::type_t::field, to_field(v) }
```

<a id="sym-1705129"></a>

## boost::mysql::detail::make_formattable_ref_writable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 155 · function

```
formattable_ref_impl boost::mysql::detail::make_formattable_ref_writable(T && v,std::false_type)
```

AST · строки 155–161

```
160 Возвращает make_formattable_ref_range(std::forward<T>(v), is_formattable_range<T>())
```

<a id="sym-1705130"></a>

## boost::mysql::detail::make_formattable_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 168 · function

```
boost::mysql::detail::formattable_ref_impl boost::mysql::detail::make_formattable_ref(T && v)
```

Границы Ctags · строки 168–175

```
174 Возвращает make_formattable_ref_writable(std::forward<T>(v), is_writable_field_ref<T>())
```

<a id="sym-1705131"></a>

## boost::mysql::format_sql

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.hpp, строка 178 · function

```
std::string boost::mysql::format_sql(format_options opts,constant_string_view format_str,Formattable &&...args)
```

Границы Ctags с фрагментами · строки 178–189

```
184 Объявляет — std::initializer_list<format_arg> args_il{ {string_view(), std::forward<Formattable>(args)} ... };
188 Возвращает format_sql(opts, format_str, args_il)
```

<a id="sym-1705132"></a>

## boost::mysql::detail::append_quoted_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 48 · function

```
void boost::mysql::detail::append_quoted_identifier(string_view name,format_context_base & ctx)
```

AST · строки 48–56

```
50 Вызывает ctx.append_raw("`")
51 Объявляет — auto& impl = access::get_impl(ctx);
52 Объявляет — auto ec = detail::escape_string(name, impl.opts, '`', impl.output);
53 Если (ec)
54   Вызывает ctx.add_error(ec)
55 Вызывает ctx.append_raw("`")
```

<a id="sym-1705133"></a>

## boost::mysql::detail::append_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 59 · function

```
void boost::mysql::detail::append_int(T integer,format_context_base & ctx)
```

AST · строки 59–74

```
62 Объявляет — constexpr std::size_t buffsize = 32;
63 Операция — static_assert(2 + std::numeric_limits<double>::digits10 < buffsize, "");
65 Объявляет — char buff[buffsize];
67 Объявляет — auto res = charconv::to_chars(buff, buff + buffsize, integer);
70 Вызывает BOOST_ASSERT(res.ec == std::errc())
73 Вызывает access::get_impl(ctx).output.append(string_view(buff, res.ptr - buff))
```

<a id="sym-1705134"></a>

## boost::mysql::detail::append_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 76 · function

```
void boost::mysql::detail::append_double(double number,format_context_base & ctx)
```

AST · строки 76–101

```
80 Объявляет — constexpr std::size_t buffsize = 32;
81 Операция — static_assert(4 + std::numeric_limits<double>::max_digits10 + 3 < buffsize, "");
84 Если (std::isinf(number) || std::isnan(number))
86   Вызывает ctx.add_error(client_errc::unformattable_value)
87   Завершает вызов без значения
90 Объявляет — char buff[buffsize];
94 Объявляет — auto res = charconv::to_chars(buff, buff + buffsize, number, charconv::chars_format::scientific);
97 Вызывает BOOST_ASSERT(res.ec == std::errc())
100 Вызывает access::get_impl(ctx).output.append(string_view(buff, res.ptr - buff))
```

<a id="sym-1705135"></a>

## boost::mysql::detail::append_quoted_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 103 · function

```
void boost::mysql::detail::append_quoted_string(string_view str,format_context_base & ctx)
```

AST · строки 103–111

```
105 Объявляет — auto& impl = access::get_impl(ctx);
106 Вызывает impl.output.append("'")
107 Объявляет — auto ec = detail::escape_string(str, impl.opts, '\'', impl.output);
108 Если (ec)
109   Вызывает ctx.add_error(ec)
110 Вызывает impl.output.append("'")
```

<a id="sym-1705136"></a>

## boost::mysql::detail::append_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 113 · function

```
void boost::mysql::detail::append_string(string_view str,string_view format_spec,format_context_base & ctx)
```

AST · строки 113–138

```
116 Если (format_spec.size() > 1u)
118   Вызывает ctx.add_error(client_errc::format_string_invalid_specifier)
119   Завершает вызов без значения
123 Если (format_spec.empty())
124   Возвращает append_quoted_string(str, ctx)
127 Выбор ветви — switch (format_spec[0])
129   Ветка 'i'
131     Возвращает append_quoted_identifier(str, ctx)
132   Ветка 'r'
134     Вызывает ctx.append_raw(runtime(str))
135     Выходит из ближайшего цикла или switch — break;
136   Ветка default
136     Вызывает ctx.add_error(client_errc::format_string_invalid_specifier)
```

<a id="sym-1705137"></a>

## boost::mysql::detail::append_blob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 140 · function

```
void boost::mysql::detail::append_blob(blob_view b,format_context_base & ctx)
```

AST · строки 140–180

```
150 Объявляет — auto output = access::get_impl(ctx).output;
153 Объявляет — constexpr std::size_t buffer_size = 64;
154 Объявляет — char buffer[buffer_size]{};
155 Объявляет — char* it = buffer;
156 Объявляет — char* const end = buffer + buffer_size;
159 Вызывает output.append("x'")
162 Перебор — for (unsigned char byte : b)
165   Записывает в it значение byte_to_hex(byte, it)
168   Если (it == end)
170     Вызывает output.append({buffer, buffer_size})
171     Записывает в it значение buffer
176 Вызывает output.append({buffer, static_cast<std::size_t>(it - buffer)})
179 Вызывает ctx.append_raw("'")
```

<a id="sym-1705138"></a>

## boost::mysql::detail::append_quoted_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 182 · function

```
void boost::mysql::detail::append_quoted_date(date d,format_context_base & ctx)
```

AST · строки 182–189

```
184 Объявляет — char buffer[34];
185 Записывает в buffer[0] значение '\''
186 Объявляет — std::size_t sz = detail::date_to_string(d.year(), d.month(), d.day(), span<char, 32>(buffer + 1, 32));
187 Записывает в buffer[sz + 1] значение '\''
188 Вызывает access::get_impl(ctx).output.append(string_view(buffer, sz + 2))
```

<a id="sym-1705139"></a>

## boost::mysql::detail::append_quoted_datetime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 191 · function

```
void boost::mysql::detail::append_quoted_datetime(datetime d,format_context_base & ctx)
```

AST · строки 191–207

```
193 Объявляет — char buffer[66];
194 Записывает в buffer[0] значение '\''
195 Объявляет — std::size_t sz = detail::datetime_to_string( d.year(), d.month(), d.day(), d.hour(), d.minute(), d.second(), d.microsecond(), span<char, 64>(buffer + 1, 64) );
205 Записывает в buffer[sz + 1] значение '\''
206 Вызывает access::get_impl(ctx).output.append(string_view(buffer, sz + 2))
```

<a id="sym-1705140"></a>

## boost::mysql::detail::append_quoted_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 209 · function

```
void boost::mysql::detail::append_quoted_time(time t,format_context_base & ctx)
```

AST · строки 209–216

```
211 Объявляет — char buffer[66];
212 Записывает в buffer[0] значение '\''
213 Объявляет — std::size_t sz = time_to_string(t, span<char, 64>(buffer + 1, 64));
214 Записывает в buffer[sz + 1] значение '\''
215 Вызывает access::get_impl(ctx).output.append(string_view(buffer, sz + 2))
```

<a id="sym-1705141"></a>

## boost::mysql::detail::append_field_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 218 · function

```
void boost::mysql::detail::append_field_view(field_view fv,string_view format_spec,bool allow_specs,format_context_base & ctx)
```

AST · строки 218–258

```
225 Объявляет — auto kind = fv.kind();
228 Если (allow_specs && kind == field_kind::string)
230   Вызывает append_string(fv.get_string(), format_spec, ctx)
231   Завершает вызов без значения
235 Если (!format_spec.empty())
237   Вызывает ctx.add_error(client_errc::format_string_invalid_specifier)
238   Завершает вызов без значения
242 Выбор ветви — switch (fv.kind())
244   Ветка field_kind::null
244     Вызывает ctx.append_raw("NULL")
244     Завершает вызов без значения
245   Ветка field_kind::int64
245     Возвращает append_int(fv.get_int64(), ctx)
246   Ветка field_kind::uint64
246     Возвращает append_int(fv.get_uint64(), ctx)
247   Ветка field_kind::float_
249     Возвращает append_double(fv.get_float(), ctx)
250   Ветка field_kind::double_
250     Возвращает append_double(fv.get_double(), ctx)
251   Ветка field_kind::string
251     Возвращает append_quoted_string(fv.get_string(), ctx)
252   Ветка field_kind::blob
252     Возвращает append_blob(fv.get_blob(), ctx)
253   Ветка field_kind::date
253     Возвращает append_quoted_date(fv.get_date(), ctx)
254   Ветка field_kind::datetime
254     Возвращает append_quoted_datetime(fv.get_datetime(), ctx)
255   Ветка field_kind::time
255     Возвращает append_quoted_time(fv.get_time(), ctx)
256   Ветка default
256     Вызывает BOOST_ASSERT(false)
256     Завершает вызов без значения
```

<a id="sym-1705142"></a>

## boost::mysql::detail::is_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 261 · function

```
bool boost::mysql::detail::is_number(char c)
```

AST · строки 261–261

```
261 Возвращает c >= '0' && c <= '9'
```

<a id="sym-1705143"></a>

## boost::mysql::detail::is_name_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 263 · function

```
bool boost::mysql::detail::is_name_start(char c)
```

AST · строки 263–263

```
263 Возвращает (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_'
```

<a id="sym-1705144"></a>

## boost::mysql::detail::is_format_spec_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 265 · function

```
bool boost::mysql::detail::is_format_spec_char(char c)
```

AST · строки 265–269

```
267 Возвращает c != '{' && c != '}' && static_cast<unsigned char>(c) >= 0x20 && static_cast<unsigned char>(c) <= 0x7e
```

<a id="sym-1705145"></a>

## boost::mysql::detail::format_state::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 283 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::mysql::detail::format_state::advance(const char * & it,const char * end)
```

AST · строки 283–293

```
285 Объявляет — std::size_t size = detail::call_next_char(ctx_.impl_.opts.charset, it, end);
286 Если (size == 0)
288   Вызывает ctx_.add_error(client_errc::format_string_invalid_encoding)
289   Возвращает false
291 Обновляет it операцией += с size
292 Возвращает true
```

<a id="sym-1705146"></a>

## boost::mysql::detail::format_state::uses_auto_ids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 295 · function

```
bool boost::mysql::detail::format_state::uses_auto_ids() const
```

Результат определяет оператор > для левого операнда next_arg_id_ и правого операнда 0.

AST · строки 295–295

```
295 Возвращает next_arg_id_ > 0
```

<a id="sym-1705147"></a>

## boost::mysql::detail::format_state::uses_explicit_ids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 296 · function

```
bool boost::mysql::detail::format_state::uses_explicit_ids() const
```

Результат определяет оператор == для левого операнда next_arg_id_ и правого операнда -1.

AST · строки 296–296

```
296 Возвращает next_arg_id_ == -1
```

<a id="sym-1705148"></a>

## boost::mysql::detail::format_state::do_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 298 · function

```
void boost::mysql::detail::format_state::do_field(format_arg arg,string_view format_spec)
```

AST · строки 298–301

```
300 Вызывает ctx_.format_arg(access::get_impl(arg).value, format_spec)
```

<a id="sym-1705149"></a>

## boost::mysql::detail::format_state::do_indexed_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 304 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::mysql::detail::format_state::do_indexed_field(int arg_id,string_view format_spec)
```

AST · строки 304–314

```
306 Вызывает BOOST_ASSERT(arg_id >= 0)
307 Если (static_cast<std::size_t>(arg_id) >= args_.size())
309   Вызывает ctx_.add_error(client_errc::format_arg_not_found)
310   Возвращает false
312 Вызывает do_field(args_[arg_id], format_spec)
313 Возвращает true
```

<a id="sym-1705150"></a>

## boost::mysql::detail::format_state::arg_id_t::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 329 · function

```
boost::mysql::detail::format_state::arg_id_t::data_t::data_t()
```

AST · строки 329–329

```
329 Инициализирует — : integral{}
329 Пустое тело функции.
```

<a id="sym-1705151"></a>

## boost::mysql::detail::format_state::arg_id_t::arg_id_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 335 · function

```
boost::mysql::detail::format_state::arg_id_t::arg_id_t()
```

AST · строки 335–335

```
335 Инициализирует — : type(type_t::none), data()
335 Пустое тело функции.
```

<a id="sym-1705152"></a>

## boost::mysql::detail::format_state::arg_id_t::arg_id_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 336 · function

```
boost::mysql::detail::format_state::arg_id_t::arg_id_t(unsigned short v)
```

AST · строки 336–336

```
336 Инициализирует — : type(type_t::integral)
336 Записывает в data.integral значение v
```

<a id="sym-1705153"></a>

## boost::mysql::detail::format_state::arg_id_t::arg_id_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 337 · function

```
boost::mysql::detail::format_state::arg_id_t::arg_id_t(string_view v)
```

AST · строки 337–337

```
337 Инициализирует — : type(type_t::identifier)
337 Записывает в data.identifier значение v
```

<a id="sym-1705154"></a>

## boost::mysql::detail::format_state::parse_arg_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 341 · function

```
BOOST_ATTRIBUTE_NODISCARD arg_id_t boost::mysql::detail::format_state::parse_arg_id(const char * & it,const char * format_end)
```

AST · строки 341–364

```
343 Если (is_number(*it))
345   Объявляет — unsigned short field_index = 0;
346   Объявляет — auto res = charconv::from_chars(it, format_end, field_index);
347   Если (res.ec != std::errc{})
348     Возвращает arg_id_t()
349   Записывает в it значение res.ptr
350   Возвращает field_index
352 Иначе
352   Если (is_name_start(*it))
354     Объявляет — const char* name_begin = it;
355     Цикл с условием — while (it != format_end && (is_name_start(*it) || is_number(*it)))
356       Операция — ++it
357     Объявляет — string_view field_name(name_begin, it);
358     Возвращает field_name
360   Иначе
362     Возвращает arg_id_t()
```

<a id="sym-1705155"></a>

## boost::mysql::detail::format_state::parse_format_spec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 367 · function

```
BOOST_ATTRIBUTE_NODISCARD string_view boost::mysql::detail::format_state::parse_format_spec(const char * & it,const char * format_end)
```

AST · строки 367–381

```
369 Если (it != format_end && *it == ':')
371   Операция — ++it
372   Объявляет — const char* first = it;
373   Цикл с условием — while (it != format_end && is_format_spec_char(*it))
374     Операция — ++it
375   Возвращает {first, it}
377 Иначе
379   Возвращает string_view()
```

<a id="sym-1705156"></a>

## boost::mysql::detail::format_state::parse_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 384 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::mysql::detail::format_state::parse_field(const char * & it,const char * format_end)
```

AST · строки 384–417

```
398 Объявляет — auto arg_id = parse_arg_id(it, format_end);
399 Объявляет — auto spec = parse_format_spec(it, format_end);
402 Если (it == format_end || *it != '}')
404   Вызывает ctx_.add_error(client_errc::format_string_invalid_syntax)
405   Возвращает false
407 Операция — ++it
410 Выбор ветви — switch (arg_id.type)
412   Ветка arg_id_t::type_t::none
412     Возвращает append_auto_field(spec)
413   Ветка arg_id_t::type_t::integral
413     Возвращает append_indexed_field(arg_id.data.integral, spec)
414   Ветка arg_id_t::type_t::identifier
414     Возвращает append_named_field(arg_id.data.identifier, spec)
415   Ветка default
415     Вызывает BOOST_ASSERT(false)
415     Возвращает false
```

<a id="sym-1705157"></a>

## boost::mysql::detail::format_state::append_named_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 420 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::mysql::detail::format_state::append_named_field(string_view field_name,string_view format_spec)
```

AST · строки 420–435

```
423 Перебор — for (const auto& arg : args_)
425   Если (access::get_impl(arg).name == field_name)
427     Вызывает do_field(arg, format_spec)
428     Возвращает true
433 Вызывает ctx_.add_error(client_errc::format_arg_not_found)
434 Возвращает false
```

<a id="sym-1705158"></a>

## boost::mysql::detail::format_state::append_indexed_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 438 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::mysql::detail::format_state::append_indexed_field(int index,string_view format_spec)
```

AST · строки 438–447

```
440 Если (uses_auto_ids())
442   Вызывает ctx_.add_error(client_errc::format_string_manual_auto_mix)
443   Возвращает false
445 Записывает в next_arg_id_ значение -1
446 Возвращает do_indexed_field(index, format_spec)
```

<a id="sym-1705159"></a>

## boost::mysql::detail::format_state::append_auto_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 450 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::mysql::detail::format_state::append_auto_field(string_view format_spec)
```

AST · строки 450–458

```
452 Если (uses_explicit_ids())
454   Вызывает ctx_.add_error(client_errc::format_string_manual_auto_mix)
455   Возвращает false
457 Возвращает do_indexed_field(next_arg_id_++, format_spec)
```

<a id="sym-1705160"></a>

## boost::mysql::detail::format_state::format_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 461 · function

```
boost::mysql::detail::format_state::format_state(format_context_base & ctx,span<const format_arg> args)
```

AST · строки 461–461

```
461 Инициализирует — : ctx_(ctx), args_(args)
461 Пустое тело функции.
```

<a id="sym-1705161"></a>

## boost::mysql::detail::format_state::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 463 · function

```
void boost::mysql::detail::format_state::format(string_view format_str)
```

AST · строки 463–521

```
467 Объявляет — auto cur_begin = format_str.data();
468 Объявляет — auto it = format_str.data();
469 Объявляет — auto end = format_str.data() + format_str.size();
470 Цикл с условием — while (it != end)
472   Если (*it == '{')
475     Вызывает ctx_.impl_.output.append({cur_begin, it})
476     Операция — ++it
478     Если (it == end)
481       Вызывает ctx_.add_error(client_errc::format_string_invalid_syntax)
482       Завершает вызов без значения
484     Иначе
484       Если (*it == '{')
487         Вызывает ctx_.append_raw("{")
488         Операция — ++it
490       Иначе
493         Если (!parse_field(it, end))
494           Завершает вызов без значения
496     Записывает в cur_begin значение it
498   Иначе
498     Если (*it == '}')
501       Вызывает ctx_.impl_.output.append({cur_begin, it})
502       Операция — ++it
503       Если (it == end || *it != '}')
505         Вызывает ctx_.add_error(client_errc::format_string_invalid_syntax)
506         Завершает вызов без значения
508       Вызывает ctx_.impl_.output.append("}")
509       Операция — ++it
510       Записывает в cur_begin значение it
512     Иначе
514       Если (!advance(it, end))
515         Завершает вызов без значения
520 Вызывает ctx_.impl_.output.append({cur_begin, end})
```

<a id="sym-1705162"></a>

## boost::mysql::format_context_base::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 528 · function

```
void boost::mysql::format_context_base::format_arg(detail::formattable_ref_impl arg,string_view format_spec)
```

Границы Ctags · строки 528–546

```
530 Выбор ветви — switch (arg.type)
532   Ветка detail::formattable_ref_impl::type_t::field
533     Вызывает detail::append_field_view(arg.data.fv, format_spec, false, *this)
534     Выходит из ближайшего цикла или switch — break;
535   Ветка detail::formattable_ref_impl::type_t::field_with_specs
536     Вызывает detail::append_field_view(arg.data.fv, format_spec, true, *this)
537     Выходит из ближайшего цикла или switch — break;
538   Ветка detail::formattable_ref_impl::type_t::fn_and_ptr
539     Если (!arg.data.custom.format_fn(arg.data.custom.obj, format_spec.begin(), format_spec.end(), *this))
541       Вызывает add_error(client_errc::format_string_invalid_specifier)
543     Выходит из ближайшего цикла или switch — break;
544   Ветка default
544     Вызывает BOOST_ASSERT(false)
```

<a id="sym-1705163"></a>

## boost::mysql::detail::vformat_sql_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 548 · function

```
void boost::mysql::detail::vformat_sql_to(format_context_base & ctx,constant_string_view format_str,span<const format_arg> args)
```

Границы Ctags · строки 548–555

```
554 Вызывает detail::format_state(ctx, args).format(format_str.get())
```

<a id="sym-1705164"></a>

## boost::mysql::format_sql

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 557 · function

```
std::string boost::mysql::format_sql(format_options opts,constant_string_view format_str,std::initializer_list<format_arg> args)
```

Границы Ctags · строки 557–566

```
563 Объявляет — format_context ctx(opts);
564 Вызывает format_sql_to(ctx, format_str, args)
565 Возвращает std::move(ctx).get().value()
```

<a id="sym-1705165"></a>

## boost::mysql::detail::parse_range_specifiers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/format_sql.ipp, строка 568 · function

```
std::pair<bool,boost::mysql::string_view> boost::mysql::detail::parse_range_specifiers(const char * spec_begin,const char * spec_end)
```

Границы Ctags · строки 568–590

```
577 Если (spec_begin == spec_end)
578   Возвращает {true, {}}
581 Если (*spec_begin != ':')
582   Возвращает {false, {}}
583 Операция — ++spec_begin
586 Возвращает { true, {spec_begin, spec_end} }
```

<a id="sym-1705166"></a>

## boost::mysql::detail::compute_auth_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/auth/auth.hpp, строка 32 · prototype

```
BOOST_ATTRIBUTE_NODISCARD BOOST_MYSQL_DECL error_code boost::mysql::detail::compute_auth_response(string_view plugin_name,string_view password,span<const std::uint8_t> challenge,bool secure_channel,auth_response & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705167"></a>

## boost::mysql::detail::mnp_compute_auth_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/auth/auth.ipp, строка 40 · function

```
void boost::mysql::detail::mnp_compute_auth_string(string_view password,const void * challenge,void * output)
```

AST · строки 40–60

```
43 Операция — using sha1_buffer = unsigned char[SHA_DIGEST_LENGTH];
44 Объявляет — sha1_buffer password_sha1;
45 Вызывает SHA1(reinterpret_cast<const unsigned char*>(password.data()), password.size(), password_sha1)
48 Объявляет — unsigned char salted_buffer[mnp_challenge_length + SHA_DIGEST_LENGTH];
49 Вызывает memcpy(salted_buffer, challenge, mnp_challenge_length)
50 Вызывает SHA1(password_sha1, sizeof(password_sha1), salted_buffer + 20)
51 Объявляет — sha1_buffer salted_sha1;
52 Вызывает SHA1(salted_buffer, sizeof(salted_buffer), salted_sha1)
55 Операция — static_assert(mnp_response_length == SHA_DIGEST_LENGTH, "Buffer size mismatch");
56 Цикл — for (std::size_t i = 0; i < SHA_DIGEST_LENGTH; ++i)
58   Записывает в static_cast<std::uint8_t*>(output)[i] значение password_sha1[i] ^ salted_sha1[i]
```

<a id="sym-1705168"></a>

## boost::mysql::detail::mnp_compute_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/auth/auth.ipp, строка 62 · function

```
error_code boost::mysql::detail::mnp_compute_response(string_view password,boost::span<const std::uint8_t> challenge,bool,std::vector<std::uint8_t> & output)
```

AST · строки 62–79

```
70 Если (challenge.size() != mnp_challenge_length)
72   Возвращает make_error_code(client_errc::protocol_value_error)
76 Вызывает output.resize(mnp_response_length)
77 Вызывает mnp_compute_auth_string(password, challenge.data(), output.data())
78 Возвращает error_code()
```

<a id="sym-1705169"></a>

## boost::mysql::detail::csha2p_compute_auth_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/auth/auth.ipp, строка 97 · function

```
void boost::mysql::detail::csha2p_compute_auth_string(string_view password,const void * challenge,void * output)
```

AST · строки 97–121

```
99 Операция — static_assert(csha2p_response_length == SHA256_DIGEST_LENGTH, "Buffer size mismatch");
103 Операция — using sha_buffer = std::uint8_t[csha2p_response_length];
104 Объявляет — sha_buffer password_sha;
105 Вызывает SHA256(reinterpret_cast<const unsigned char*>(password.data()), password.size(), password_sha)
108 Объявляет — std::uint8_t buffer[csha2p_response_length + csha2p_challenge_length];
109 Вызывает SHA256(password_sha, csha2p_response_length, buffer)
110 Вызывает std::memcpy(buffer + csha2p_response_length, challenge, csha2p_challenge_length)
113 Объявляет — sha_buffer salted_password;
114 Вызывает SHA256(buffer, sizeof(buffer), salted_password)
117 Цикл — for (unsigned i = 0; i < csha2p_response_length; ++i)
119   Записывает в static_cast<std::uint8_t*>(output)[i] значение salted_password[i] ^ password_sha[i]
```

<a id="sym-1705170"></a>

## boost::mysql::detail::should_perform_full_auth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/auth/auth.ipp, строка 123 · function

```
bool boost::mysql::detail::should_perform_full_auth(boost::span<const std::uint8_t> challenge)
```

AST · строки 123–127

```
126 Возвращает challenge.size() == 1u && challenge[0] == 4
```

<a id="sym-1705171"></a>

## boost::mysql::detail::csha2p_compute_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/auth/auth.ipp, строка 129 · function

```
error_code boost::mysql::detail::csha2p_compute_response(string_view password,boost::span<const std::uint8_t> challenge,bool secure_channel,std::vector<std::uint8_t> & output)
```

AST · строки 129–159

```
136 Если (should_perform_full_auth(challenge))
138   Если (!secure_channel)
140     Возвращает make_error_code(client_errc::auth_plugin_requires_ssl)
142   Вызывает output.assign(password.begin(), password.end())
143   Вызывает output.push_back(0)
144   Возвращает error_code()
146 Иначе
149   Если (challenge.size() != csha2p_challenge_length)
151     Возвращает make_error_code(client_errc::protocol_value_error)
155   Вызывает output.resize(csha2p_response_length)
156   Вызывает csha2p_compute_auth_string(password, challenge.data(), output.data())
157   Возвращает error_code()
```

<a id="sym-1705172"></a>

## boost::mysql::detail::find_plugin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/auth/auth.ipp, строка 186 · function

```
const authentication_plugin * boost::mysql::detail::find_plugin(string_view name)
```

AST · строки 186–194

```
188 Объявляет — auto it = std::find_if( std::begin(all_authentication_plugins), std::end(all_authentication_plugins), [name](const authentication_plugin& plugin) { return plugin.name == name; } );
193 Возвращает it == std::end(all_authentication_plugins) ? nullptr : it
```

<a id="sym-1705173"></a>

## boost::mysql::detail::find_plugin::__anon89dfce460102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/auth/auth.ipp, строка 191 · function

```
boost::mysql::detail::find_plugin::__anon89dfce460102(const authentication_plugin& plugin)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — [name]
191 Возвращает plugin.name == name
```

<a id="sym-1705174"></a>

## boost::mysql::detail::compute_auth_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/auth/auth.ipp, строка 200 · function

```
boost::mysql::error_code boost::mysql::detail::compute_auth_response(string_view plugin_name,string_view password,span<const std::uint8_t> challenge,bool secure_channel,auth_response & output)
```

Границы Ctags · строки 200–228

```
208 Объявляет — const auto* plugin = find_plugin(plugin_name);
209 Если (plugin)
211   Записывает в output.plugin_name значение plugin->name
213   Если (password.empty())
216     Вызывает output.data.clear()
217     Возвращает error_code()
219   Иначе
221     Возвращает plugin->calculator(password, challenge, secure_channel, output.data)
224 Иначе
226   Возвращает client_errc::unknown_auth_plugin
```

<a id="sym-1705175"></a>

## boost::mysql::detail::byte_to_hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/byte_to_hex.hpp, строка 23 · function

```
char * boost::mysql::detail::byte_to_hex(unsigned char byte,char * it)
```

AST · строки 23–28

```
25 Записывает в *it++ значение byte_to_hex_table[(byte & ~15) >> 4]
26 Записывает в *it++ значение byte_to_hex_table[byte & 15]
27 Возвращает it
```

<a id="sym-1705176"></a>

## boost::mysql::detail::call_next_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/call_next_char.hpp, строка 21 · function

```
std::size_t boost::mysql::detail::call_next_char(const character_set & charset,const char * first,const char * last)
```

AST · строки 21–33

```
24 Вызывает BOOST_ASSERT(last > first)
27 Объявляет — auto* data = reinterpret_cast<const unsigned char*>(first);
28 Если (*data < 0x80)
29   Возвращает 1u
32 Возвращает charset.next_char({data, static_cast<std::size_t>(last - first)})
```

<a id="sym-1705177"></a>

## boost::mysql::detail::conn_shared_state::conn_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 69 · function

```
boost::mysql::detail::conn_shared_state::conn_shared_state(asio::any_io_executor ex)
```

AST · строки 69–73

```
70 Инициализирует — : idle_connections_cv(ex, (ClockType::time_point::max)()), conns_finished_cv(std::move(ex), (ClockType::time_point::max)())
72 Пустое тело функции.
```

<a id="sym-1705178"></a>

## boost::mysql::detail::conn_shared_state::on_connection_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 75 · function

```
void boost::mysql::detail::conn_shared_state::on_connection_start()
```

AST · строки 75–75

```
75 Операция — ++num_running_connections
```

<a id="sym-1705179"></a>

## boost::mysql::detail::conn_shared_state::on_connection_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 77 · function

```
void boost::mysql::detail::conn_shared_state::on_connection_finish()
```

AST · строки 77–81

```
79 Если (--num_running_connections == 0u)
80   Вызывает conns_finished_cv.expires_at((ClockType::time_point::min)())
```

<a id="sym-1705180"></a>

## boost::mysql::detail::basic_connection_node::entering_idle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 109 · function

```
void boost::mysql::detail::basic_connection_node::entering_idle()
```

AST · строки 109–113

```
111 Вызывает shared_st_->idle_list.push_back(*this)
112 Вызывает shared_st_->idle_connections_cv.cancel_one()
```

<a id="sym-1705181"></a>

## boost::mysql::detail::basic_connection_node::exiting_idle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 114 · function

```
void boost::mysql::detail::basic_connection_node::exiting_idle()
```

AST · строки 114–114

```
114 Вызывает shared_st_->idle_list.erase(shared_st_->idle_list.iterator_to(*this))
```

<a id="sym-1705182"></a>

## boost::mysql::detail::basic_connection_node::entering_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 115 · function

```
void boost::mysql::detail::basic_connection_node::entering_pending()
```

AST · строки 115–115

```
115 Операция — ++shared_st_->num_pending_connections
```

<a id="sym-1705183"></a>

## boost::mysql::detail::basic_connection_node::exiting_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 116 · function

```
void boost::mysql::detail::basic_connection_node::exiting_pending()
```

AST · строки 116–116

```
116 Операция — --shared_st_->num_pending_connections
```

<a id="sym-1705184"></a>

## boost::mysql::detail::basic_connection_node::propagate_connect_diag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 119 · function

```
void boost::mysql::detail::basic_connection_node::propagate_connect_diag(error_code ec)
```

AST · строки 119–122

```
121 Записывает в shared_st_->last_connect_diag значение create_connect_diagnostics(ec, connect_diag_)
```

<a id="sym-1705185"></a>

## boost::mysql::detail::basic_connection_node::run_with_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 125 · function

```
void boost::mysql::detail::basic_connection_node::run_with_timeout(Op && op,std::chrono::steady_clock::duration timeout,Self & self)
```

AST · строки 125–135

```
127 Если (timeout.count() > 0)
129   Вызывает std::forward<Op>(op)(asio::cancel_after(timer_, timeout, std::move(self)))
131 Иначе
133   Вызывает std::forward<Op>(op)(std::move(self))
```

<a id="sym-1705186"></a>

## boost::mysql::detail::basic_connection_node::connection_task_op::connection_task_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 142 · function

```
boost::mysql::detail::basic_connection_node::connection_task_op::connection_task_op(this_type & node)
```

AST · строки 142–142

```
142 Инициализирует — : node_(node)
142 Пустое тело функции.
```

<a id="sym-1705187"></a>

## boost::mysql::detail::basic_connection_node::connection_task_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 145 · function

```
void boost::mysql::detail::basic_connection_node::connection_task_op::operator ()(Self & self)
```

AST · строки 145–150

```
148 Вызывает node_.shared_st_->on_connection_start()
149 Вызывает (*this)(self, error_code())
```

<a id="sym-1705188"></a>

## boost::mysql::detail::basic_connection_node::connection_task_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 153 · function

```
void boost::mysql::detail::basic_connection_node::connection_task_op::operator ()(Self & self,error_code ec)
```

AST · строки 153–214

```
156 Объявляет — auto col_st = last_act_ == next_connection_action::idle_wait ? node_.collection_state_.exchange(collection_state::none) : collection_state::none;
162 Если (last_act_ == next_connection_action::connect)
163   Вызывает node_.propagate_connect_diag(ec)
166 Записывает в last_act_ значение node_.resume(ec, col_st)
169 Выбор ветви — switch (last_act_)
171   Ветка next_connection_action::connect
172     Вызывает node_.run_with_timeout( node_.conn_ .async_connect(node_.params_->connect_config, node_.connect_diag_, asio::deferred), node_.params_->connect_timeout, self )
178     Выходит из ближайшего цикла или switch — break;
179   Ветка next_connection_action::sleep_connect_failed
180     Вызывает node_.timer_.expires_after(node_.params_->retry_interval)
181     Вызывает node_.timer_.async_wait(std::move(self))
182     Выходит из ближайшего цикла или switch — break;
183   Ветка next_connection_action::ping
184     Вызывает node_.run_with_timeout( node_.conn_.async_ping(asio::deferred), node_.params_->ping_timeout, self )
189     Выходит из ближайшего цикла или switch — break;
190   Ветка next_connection_action::reset
191     Вызывает node_.run_with_timeout( node_.conn_.async_run_pipeline( *node_.reset_pipeline_req_, node_.reset_pipeline_res_, asio::deferred ), node_.params_->ping_timeout, self )
200     Выходит из ближайшего цикла или switch — break;
201   Ветка next_connection_action::idle_wait
202     Вызывает node_.run_with_timeout( node_.collection_timer_.async_wait(asio::deferred), node_.params_->ping_interval, self )
207     Выходит из ближайшего цикла или switch — break;
208   Ветка next_connection_action::none
209     Вызывает node_.shared_st_->on_connection_finish()
210     Вызывает self.complete(error_code())
211     Выходит из ближайшего цикла или switch — break;
212   Ветка default
212     Вызывает BOOST_ASSERT(false)
```

<a id="sym-1705189"></a>

## boost::mysql::detail::basic_connection_node::basic_connection_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 218 · function

```
boost::mysql::detail::basic_connection_node::basic_connection_node(internal_pool_params & params,boost::asio::any_io_executor pool_ex,boost::asio::any_io_executor conn_ex,conn_shared_state<ConnectionType,ClockType> & shared_st,const pipeline_request * reset_pipeline_req)
```

AST · строки 218–232

```
225 Инициализирует — : params_(&params), shared_st_(&shared_st), conn_(std::move(conn_ex), params.make_ctor_params()), timer_(pool_ex), collection_timer_(pool_ex, (std::chrono::steady_clock::time_point::max)()), reset_pipeline_req_(reset_pipeline_req)
231 Пустое тело функции.
```

<a id="sym-1705190"></a>

## boost::mysql::detail::basic_connection_node::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 235 · function

```
void boost::mysql::detail::basic_connection_node::cancel()
```

AST · строки 235–240

```
237 Вызывает sansio_connection_node<this_type>::cancel()
238 Вызывает timer_.cancel()
239 Вызывает collection_timer_.cancel()
```

<a id="sym-1705191"></a>

## boost::mysql::detail::basic_connection_node::async_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 244 · function

```
decltype(asio::async_compose<CompletionToken,void (error_code)> (connection_task_op{*this},token)) boost::mysql::detail::basic_connection_node::async_run(CompletionToken && token)
```

AST · строки 244–248

```
247 Возвращает asio::async_compose<CompletionToken, void(error_code)>(connection_task_op{*this}, token)
```

<a id="sym-1705192"></a>

## boost::mysql::detail::basic_connection_node::notify_collectable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 251 · function

```
void boost::mysql::detail::basic_connection_node::notify_collectable()
```

Передаёт управление collection_timer_.cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–251

```
251 Вызывает collection_timer_.cancel()
```

<a id="sym-1705193"></a>

## boost::mysql::detail::basic_connection_node::mark_as_collectable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 254 · function

```
void boost::mysql::detail::basic_connection_node::mark_as_collectable(bool should_reset)
```

Передаёт управление collection_state_.store с аргументами  should_reset ? collection_state::needs_collect_with_reset : collection_state::needs_collect . Сам вызов записан как отдельная инструкция.

AST · строки 254–259

```
256 Вызывает collection_state_.store( should_reset ? collection_state::needs_collect_with_reset : collection_state::needs_collect )
```

<a id="sym-1705194"></a>

## boost::mysql::detail::basic_connection_node::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 262 · function

```
ConnectionType & boost::mysql::detail::basic_connection_node::connection()
```

Границы Ctags · строки 262–262

```
262 Возвращает conn_
```

<a id="sym-1705195"></a>

## boost::mysql::detail::basic_connection_node::get_collection_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_node.hpp, строка 265 · function

```
collection_state boost::mysql::detail::basic_connection_node::get_collection_state() const
```

AST · строки 265–265

```
265 Возвращает collection_state_
```

<a id="sym-1705196"></a>

## boost::mysql::detail::make_reset_pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 51 · function

```
pipeline_request boost::mysql::detail::make_reset_pipeline()
```

AST · строки 51–56

```
53 Объявляет — pipeline_request req;
54 Вызывает req.add_reset_connection().add_set_character_set(utf8mb4_charset)
55 Возвращает req
```

<a id="sym-1705197"></a>

## boost::mysql::detail::basic_pool_impl::shared_from_this_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 95 · function

```
std::shared_ptr<this_type> boost::mysql::detail::basic_pool_impl::shared_from_this_wrapper()
```

AST · строки 95–99

```
98 Возвращает static_cast<std::enable_shared_from_this<this_type>*>(this)->shared_from_this()
```

<a id="sym-1705198"></a>

## boost::mysql::detail::basic_pool_impl::create_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 102 · function

```
void boost::mysql::detail::basic_pool_impl::create_connection()
```

AST · строки 102–107

```
105 Вызывает all_conns_.emplace_back(params_, pool_ex_, conn_ex_, shared_st_, &reset_pipeline_req_)
106 Вызывает all_conns_.back().async_run(asio::bind_executor(pool_ex_, asio::detached))
```

<a id="sym-1705199"></a>

## boost::mysql::detail::basic_pool_impl::create_connections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 110 · function

```
void boost::mysql::detail::basic_pool_impl::create_connections()
```

AST · строки 110–125

```
113 Объявляет — std::size_t n = num_connections_to_create( params_.initial_size, params_.max_size, all_conns_.size(), shared_st_.num_pending_connections, shared_st_.num_pending_requests );
122 Вызывает BOOST_ASSERT((all_conns_.size() + n) <= params_.max_size)
123 Цикл — for (std::size_t i = 0; i < n; ++i)
124   Вызывает create_connection()
```

<a id="sym-1705200"></a>

## boost::mysql::detail::basic_pool_impl::enter_request_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 128 · function

```
void boost::mysql::detail::basic_pool_impl::enter_request_pending()
```

AST · строки 128–138

```
131 Операция — ++shared_st_.num_pending_requests
136 Если (state_ == state_t::running)
137   Вызывает create_connections()
```

<a id="sym-1705201"></a>

## boost::mysql::detail::basic_pool_impl::exit_request_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 141 · function

```
void boost::mysql::detail::basic_pool_impl::exit_request_pending()
```

AST · строки 141–146

```
144 Вызывает BOOST_ASSERT(shared_st_.num_pending_requests > 0u)
145 Операция — --shared_st_.num_pending_requests
```

<a id="sym-1705202"></a>

## boost::mysql::detail::basic_pool_impl::try_get_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 148 · function

```
node_type * boost::mysql::detail::basic_pool_impl::try_get_connection()
```

AST · строки 148–160

```
150 Если (!shared_st_.idle_list.empty())
152   Объявляет — node_type& res = shared_st_.idle_list.front();
153   Вызывает res.mark_as_in_use()
154   Возвращает &res
156 Иначе
158   Возвращает nullptr
```

<a id="sym-1705203"></a>

## boost::mysql::detail::basic_pool_impl::enter_strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 163 · function

```
void boost::mysql::detail::basic_pool_impl::enter_strand(OpSelf & self)
```

AST · строки 163–166

```
165 Вызывает asio::dispatch(asio::bind_executor(pool_ex_, std::move(self)))
```

<a id="sym-1705204"></a>

## boost::mysql::detail::basic_pool_impl::exit_strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 169 · function

```
void boost::mysql::detail::basic_pool_impl::exit_strand(OpSelf & self)
```

AST · строки 169–172

```
171 Вызывает asio::post(get_executor(), std::move(self))
```

<a id="sym-1705205"></a>

## boost::mysql::detail::basic_pool_impl::wait_for_connections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 175 · function

```
void boost::mysql::detail::basic_pool_impl::wait_for_connections(OpSelf & self)
```

AST · строки 175–186

```
178 Если (params_.thread_safe)
180   Вызывает shared_st_.idle_connections_cv.async_wait(asio::bind_executor(pool_ex_, std::move(self)))
182 Иначе
184   Вызывает shared_st_.idle_connections_cv.async_wait(std::move(self))
```

<a id="sym-1705206"></a>

## boost::mysql::detail::basic_pool_impl::run_op::run_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 194 · function

```
boost::mysql::detail::basic_pool_impl::run_op::run_op(std::shared_ptr<this_type> obj,asio::cancellation_slot slot)
```

AST · строки 194–197

```
195 Инициализирует — : obj_(std::move(obj)), cancel_slot_(slot)
196 Пустое тело функции.
```

<a id="sym-1705207"></a>

## boost::mysql::detail::basic_pool_impl::run_op::cancel_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 203 · function

```
void boost::mysql::detail::basic_pool_impl::run_op::cancel_handler::operator ()(asio::cancellation_type_t type) const
```

AST · строки 203–207

```
205 Если (run_supports_cancel_type(type))
206   Вызывает self->cancel()
```

<a id="sym-1705208"></a>

## boost::mysql::detail::basic_pool_impl::run_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 211 · function

```
void boost::mysql::detail::basic_pool_impl::run_op::operator ()(Self & self,error_code={})
```

Границы Ctags с фрагментами · строки 211–262

```
213 Выбор ветви — switch (resume_point_)
215   Ветка 0
217     Если (cancel_slot_.is_connected())
219       Вызывает cancel_slot_.template emplace<cancel_handler>(cancel_handler{obj_.get()})
223     Если (obj_->params_.thread_safe)
225       Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, obj_->enter_strand(self))
229     Вызывает BOOST_ASSERT(obj_->state_ == state_t::initial)
230     Записывает в obj_->state_ значение state_t::running
233     Вызывает obj_->create_connections()
236     Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, obj_->cancel_timer_.async_wait(std::move(self)))
239     Если (obj_->params_.thread_safe)
241       Вызывает BOOST_MYSQL_YIELD(resume_point_, 3, obj_->enter_strand(self))
245     Записывает в obj_->state_ значение state_t::cancelled
246     Перебор — for (auto& conn : obj_->all_conns_)
247       Вызывает conn.cancel()
248     Вызывает obj_->shared_st_.idle_connections_cv.expires_at((ClockType::time_point::min)())
251     Вызывает BOOST_MYSQL_YIELD( resume_point_, 4, obj_->shared_st_.conns_finished_cv.async_wait(std::move(self)) )
258     Вызывает cancel_slot_.clear()
259     Вызывает obj_.reset()
260     Вызывает self.complete(error_code())
```

<a id="sym-1705209"></a>

## boost::mysql::detail::basic_pool_impl::get_connection_op::get_connection_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 285 · function

```
boost::mysql::detail::basic_pool_impl::get_connection_op::get_connection_op(std::shared_ptr<this_type> obj,diagnostics * diag,std::shared_ptr<asio::cancellation_signal> sig,asio::cancellation_slot parent_slot)
```

AST · строки 285–293

```
291 Инициализирует — : obj(std::move(obj)), diag(diag), sig(std::move(sig)), parent_slot(parent_slot)
292 Пустое тело функции.
```

<a id="sym-1705210"></a>

## boost::mysql::detail::basic_pool_impl::get_connection_op::thread_safe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 295 · function

```
bool boost::mysql::detail::basic_pool_impl::get_connection_op::thread_safe() const
```

AST · строки 295–295

```
295 Возвращает obj->params_.thread_safe
```

<a id="sym-1705211"></a>

## boost::mysql::detail::basic_pool_impl::get_connection_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 298 · function

```
void boost::mysql::detail::basic_pool_impl::get_connection_op::do_complete(Self & self)
```

AST · строки 298–304

```
300 Объявляет — auto wr = result_ec ? ConnectionWrapper() : ConnectionWrapper(*result_conn, std::move(obj));
301 Вызывает parent_slot.clear()
302 Вызывает sig.reset()
303 Вызывает self.complete(result_ec, std::move(wr))
```

<a id="sym-1705212"></a>

## boost::mysql::detail::basic_pool_impl::get_connection_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 307 · function

```
void boost::mysql::detail::basic_pool_impl::get_connection_op::operator ()(Self & self,error_code={})
```

Границы Ctags с фрагментами · строки 307–394

```
309 Выбор ветви — switch (resume_point)
311   Ветка 0
314     Вызывает self.reset_cancellation_state(asio::enable_total_cancellation())
317     Если (diag)
318       Вызывает diag->clear()
321     Если (thread_safe())
323       Вызывает BOOST_MYSQL_YIELD(resume_point, 1, obj->enter_strand(self))
329     Цикл с условием — while (true)
331       Если (obj->state_ == state_t::cancelled)
334         Записывает в result_ec значение client_errc::pool_cancelled
335         Выходит из ближайшего цикла или switch — break;
337       Иначе
337         Если (get_connection_supports_cancel_type(self.cancelled()))
340           Если (obj->state_ == state_t::initial)
343             Записывает в result_ec значение client_errc::pool_not_running
345           Иначе
347             Записывает в result_ec значение client_errc::no_connection_available
348             Если (diag)
349               Записывает в *diag значение obj->shared_st_.last_connect_diag
351           Выходит из ближайшего цикла или switch — break;
355       Если ((result_conn = obj->try_get_connection()) != nullptr)
358         Выходит из ближайшего цикла или switch — break;
362       Вызывает obj->enter_request_pending()
365       Вызывает BOOST_MYSQL_YIELD(resume_point, 2, obj->wait_for_connections(self)) // Record that we're no longer pending obj->exit_request_pending()
372       Записывает в has_waited значение true
376     Если (thread_safe())
379       Вызывает BOOST_MYSQL_YIELD(resume_point, 3, obj->exit_strand(self))
381     Иначе
381       Если (!has_waited)
384         Вызывает BOOST_MYSQL_YIELD( resume_point, 4, asio::async_immediate(self.get_io_executor(), std::move(self)) )
392     Вызывает do_complete(self)
```

<a id="sym-1705213"></a>

## boost::mysql::detail::basic_pool_impl::get_connection_cancel_handler::get_connection_cancel_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 408 · function

```
boost::mysql::detail::basic_pool_impl::get_connection_cancel_handler::get_connection_cancel_handler(std::weak_ptr<asio::cancellation_signal> sig,std::weak_ptr<this_type> obj)
```

AST · строки 408–414

```
412 Инициализирует — : sig(std::move(sig)), obj(std::move(obj))
413 Пустое тело функции.
```

<a id="sym-1705214"></a>

## boost::mysql::detail::basic_pool_impl::get_connection_cancel_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 416 · function

```
void boost::mysql::detail::basic_pool_impl::get_connection_cancel_handler::operator ()(asio::cancellation_type_t type)
```

AST · строки 416–439

```
418 Если (get_connection_supports_cancel_type(type))
421   Объявляет — std::shared_ptr<this_type> obj_shared = obj.lock();
422   Если (obj_shared)
427     Объявляет — auto sig_copy = sig;
428     Вызывает asio::dispatch(asio::bind_executor(obj_shared->strand(), [sig_copy, type]() { // If the operation has already completed, the weak ptr will be // invalid auto sig_shared = sig_copy.lock(); if (sig_shared) { sig_shared->emit(type); } }))
```

<a id="sym-1705215"></a>

## boost::mysql::detail::basic_pool_impl::get_connection_cancel_handler::operator ()::__anon4a9a6c240102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 428 · function

```
boost::mysql::detail::basic_pool_impl::get_connection_cancel_handler::operator ()::__anon4a9a6c240102()
```

Лямбда AST · строки 428–436

```
428 Захват лямбды — [sig_copy, type]
431 Объявляет — auto sig_shared = sig_copy.lock();
432 Если (sig_shared)
434   Вызывает sig_shared->emit(type)
```

<a id="sym-1705216"></a>

## boost::mysql::detail::basic_pool_impl::cancel_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 443 · function

```
void boost::mysql::detail::basic_pool_impl::cancel_unsafe()
```

AST · строки 443–443

```
443 Вызывает cancel_timer_.expires_at((std::chrono::steady_clock::time_point::min)())
```

<a id="sym-1705217"></a>

## boost::mysql::detail::basic_pool_impl::basic_pool_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 446 · function

```
boost::mysql::detail::basic_pool_impl::basic_pool_impl(asio::any_io_executor ex,pool_params && params)
```

AST · строки 446–454

```
447 Инициализирует — : original_pool_ex_(std::move(ex)), pool_ex_(params.thread_safe ? asio::make_strand(original_pool_ex_) : original_pool_ex_), conn_ex_(params.connection_executor ? std::move(params.connection_executor) : original_pool_ex_), params_(make_internal_pool_params(std::move(params))), shared_st_(pool_ex_), cancel_timer_(pool_ex_, (std::chrono::steady_clock::time_point::max)())
453 Пустое тело функции.
```

<a id="sym-1705218"></a>

## boost::mysql::detail::basic_pool_impl::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 456 · function

```
asio::strand<asio::any_io_executor> boost::mysql::detail::basic_pool_impl::strand()
```

AST · строки 456–460

```
458 Вызывает BOOST_ASSERT(params_.thread_safe)
459 Возвращает *pool_ex_.template target<asio::strand<asio::any_io_executor>>()
```

<a id="sym-1705219"></a>

## boost::mysql::detail::basic_pool_impl::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 463 · function

```
executor_type boost::mysql::detail::basic_pool_impl::get_executor()
```

AST · строки 463–463

```
463 Возвращает original_pool_ex_
```

<a id="sym-1705220"></a>

## boost::mysql::detail::basic_pool_impl::async_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 465 · function

```
void boost::mysql::detail::basic_pool_impl::async_run(asio::any_completion_handler<void (error_code)> handler)
```

AST · строки 465–478

```
469 Объявляет — auto slot = asio::get_associated_cancellation_slot(handler);
470 Объявляет — auto token_without_slot = asio::bind_cancellation_slot(asio::cancellation_slot(), std::move(handler));
473 Вызывает asio::async_compose<decltype(token_without_slot), void(error_code)>( run_op(shared_from_this_wrapper(), slot), token_without_slot, pool_ex_ )
```

<a id="sym-1705221"></a>

## boost::mysql::detail::basic_pool_impl::async_get_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 480 · function

```
void boost::mysql::detail::basic_pool_impl::async_get_connection(diagnostics * diag,asio::any_completion_handler<void (error_code,ConnectionWrapper)> handler)
```

AST · строки 480–519

```
486 Объявляет — asio::cancellation_slot parent_slot;
489 Объявляет — std::shared_ptr<asio::cancellation_signal> sig;
493 Если (params_.thread_safe)
495   Записывает в parent_slot значение asio::get_associated_cancellation_slot(handler)
496   Если (parent_slot.is_connected())
502     Записывает в sig значение std::make_shared<asio::cancellation_signal>()
505     Вызывает parent_slot.template emplace<get_connection_cancel_handler>(sig, shared_from_this_wrapper())
508     Записывает в handler значение asio::bind_cancellation_slot(sig->slot(), std::move(handler))
513 Операция — using handler_type = asio::any_completion_handler<void(error_code, ConnectionWrapper)>;
514 Вызывает asio::async_compose<handler_type, void(error_code, ConnectionWrapper)>( get_connection_op(shared_from_this_wrapper(), diag, std::move(sig), parent_slot), handler, pool_ex_ )
```

<a id="sym-1705222"></a>

## boost::mysql::detail::basic_pool_impl::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 521 · function

```
void boost::mysql::detail::basic_pool_impl::cancel()
```

AST · строки 521–543

```
523 Если (params_.thread_safe)
527   Операция — struct dispatch_handler { std::shared_ptr<this_type> pool_ptr; using executor_type = asio::any_io_executor; executor_type get_executor() const noexcept { return pool_ptr->strand(); } void operator()() const { pool_ptr->cancel_unsafe(); } }
537   Вызывает asio::dispatch(dispatch_handler{shared_from_this_wrapper()})
539 Иначе
541   Вызывает cancel_unsafe()
```

<a id="sym-1705223"></a>

## boost::mysql::detail::basic_pool_impl::cancel::dispatch_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 532 · function

```
executor_type boost::mysql::detail::basic_pool_impl::cancel::dispatch_handler::get_executor() const
```

Возвращает результат pool_ptr->strand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–532

```
532 Возвращает pool_ptr->strand()
```

<a id="sym-1705224"></a>

## boost::mysql::detail::basic_pool_impl::cancel::dispatch_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 534 · function

```
void boost::mysql::detail::basic_pool_impl::cancel::dispatch_handler::operator ()() const
```

Передаёт управление pool_ptr->cancel_unsafe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 534–534

```
534 Вызывает pool_ptr->cancel_unsafe()
```

<a id="sym-1705225"></a>

## boost::mysql::detail::basic_pool_impl::return_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 545 · function

```
void boost::mysql::detail::basic_pool_impl::return_connection(node_type & node,bool should_reset)
```

AST · строки 545–580

```
548 Вызывает node.mark_as_collectable(should_reset)
551 Если (params_.thread_safe)
555   Операция — struct dispatch_handler { std::shared_ptr<this_type> pool_ptr; node_type* node_ptr; using executor_type = asio::any_io_executor; executor_type get_executor() const noexcept { return pool_ptr->strand(); } void operator()() const { node_ptr->notify_collectable(); } }
568   Защищённый блок — try
570     Вызывает asio::dispatch(dispatch_handler{shared_from_this_wrapper(), &node})
572     Обработчик исключения — catch (...)
576 Иначе
578   Вызывает node.notify_collectable()
```

<a id="sym-1705226"></a>

## boost::mysql::detail::basic_pool_impl::return_connection::dispatch_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 561 · function

```
executor_type boost::mysql::detail::basic_pool_impl::return_connection::dispatch_handler::get_executor() const
```

Возвращает результат pool_ptr->strand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–561

```
561 Возвращает pool_ptr->strand()
```

<a id="sym-1705227"></a>

## boost::mysql::detail::basic_pool_impl::return_connection::dispatch_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 563 · function

```
void boost::mysql::detail::basic_pool_impl::return_connection::dispatch_handler::operator ()() const
```

Передаёт управление node_ptr->notify_collectable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 563–563

```
563 Вызывает node_ptr->notify_collectable()
```

<a id="sym-1705228"></a>

## boost::mysql::detail::basic_pool_impl::run_supports_cancel_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 583 · function

```
bool boost::mysql::detail::basic_pool_impl::run_supports_cancel_type(asio::cancellation_type_t v)
```

AST · строки 583–587

```
586 Возвращает !!(v & (asio::cancellation_type_t::partial | asio::cancellation_type_t::terminal))
```

<a id="sym-1705229"></a>

## boost::mysql::detail::basic_pool_impl::get_connection_supports_cancel_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 589 · function

```
bool boost::mysql::detail::basic_pool_impl::get_connection_supports_cancel_type(asio::cancellation_type_t v)
```

AST · строки 589–596

```
592 Возвращает !!( v & (asio::cancellation_type_t::partial | asio::cancellation_type_t::total | asio::cancellation_type_t::terminal) )
```

<a id="sym-1705230"></a>

## boost::mysql::detail::basic_pool_impl::nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 598 · function

```
std::list<node_type> & boost::mysql::detail::basic_pool_impl::nodes()
```

Границы Ctags · строки 598–598

```
598 Возвращает all_conns_
```

<a id="sym-1705231"></a>

## boost::mysql::detail::basic_pool_impl::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 599 · function

```
shared_state_type & boost::mysql::detail::basic_pool_impl::shared_state()
```

Границы Ctags · строки 599–599

```
599 Возвращает shared_st_
```

<a id="sym-1705232"></a>

## boost::mysql::detail::basic_pool_impl::params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 600 · function

```
internal_pool_params & boost::mysql::detail::basic_pool_impl::params()
```

Границы Ctags · строки 600–600

```
600 Возвращает params_
```

<a id="sym-1705233"></a>

## boost::mysql::detail::basic_pool_impl::connection_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 601 · function

```
asio::any_io_executor boost::mysql::detail::basic_pool_impl::connection_ex()
```

AST · строки 601–601

```
601 Возвращает conn_ex_
```

<a id="sym-1705234"></a>

## boost::mysql::detail::basic_pool_impl::reset_pipeline_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/connection_pool_impl.hpp, строка 602 · function

```
const pipeline_request & boost::mysql::detail::basic_pool_impl::reset_pipeline_request() const
```

Границы Ctags · строки 602–602

```
602 Возвращает reset_pipeline_req_
```

<a id="sym-1705235"></a>

## boost::mysql::detail::internal_pool_params::make_ctor_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/internal_pool_params.hpp, строка 44 · function

```
any_connection_params boost::mysql::detail::internal_pool_params::make_ctor_params()
```

AST · строки 44–50

```
46 Объявляет — any_connection_params res;
47 Записывает в res.ssl_context значение ssl_ctx.get_ptr()
48 Записывает в res.initial_buffer_size значение initial_buffer_size
49 Возвращает res
```

<a id="sym-1705236"></a>

## boost::mysql::detail::check_validity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/internal_pool_params.hpp, строка 53 · function

```
void boost::mysql::detail::check_validity(const pool_params & params)
```

AST · строки 53–73

```
55 Объявляет — const char* msg = nullptr;
56 Если (params.max_size == 0)
57   Записывает в msg значение "pool_params::max_size must be greater than zero"
58 Иначе
58   Если (params.max_size < params.initial_size)
59     Записывает в msg значение "pool_params::max_size must be greater than pool_params::initial_size"
60   Иначе
60     Если (params.connect_timeout.count() < 0)
61       Записывает в msg значение "pool_params::connect_timeout must not be negative"
62     Иначе
62       Если (params.retry_interval.count() <= 0)
63         Записывает в msg значение "pool_params::retry_interval must be greater than zero"
64       Иначе
64         Если (params.ping_interval.count() < 0)
65           Записывает в msg значение "pool_params::ping_interval must not be negative"
66         Иначе
66           Если (params.ping_timeout.count() < 0)
67             Записывает в msg значение "pool_params::ping_timeout must not be negative"
69 Если (msg != nullptr)
71   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument(msg))
```

<a id="sym-1705237"></a>

## boost::mysql::detail::make_internal_pool_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/internal_pool_params.hpp, строка 75 · function

```
internal_pool_params boost::mysql::detail::make_internal_pool_params(pool_params && params)
```

AST · строки 75–99

```
77 Вызывает check_validity(params)
79 Объявляет — connect_params connect_prms;
80 Записывает в connect_prms.server_address значение std::move(params.server_address)
81 Записывает в connect_prms.username значение std::move(params.username)
82 Записывает в connect_prms.password значение std::move(params.password)
83 Записывает в connect_prms.database значение std::move(params.database)
84 Записывает в connect_prms.ssl значение params.ssl
85 Записывает в connect_prms.multi_queries значение params.multi_queries
87 Возвращает { std::move(connect_prms), std::move(params.ssl_ctx), params.initial_buffer_size, params.initial_size, params.max_size, params.connect_timeout, params.ping_timeout, params.retry_interval, params.ping_interval, params.thread_safe, }
```

<a id="sym-1705238"></a>

## boost::mysql::detail::sansio_connection_node::is_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 97 · function

```
bool boost::mysql::detail::sansio_connection_node::is_pending(node_status status)
```

AST · строки 97–101

```
99 Возвращает status != node_status::initial && status != node_status::idle && status != node_status::in_use && status != node_status::terminated
```

<a id="sym-1705239"></a>

## boost::mysql::detail::sansio_connection_node::status_to_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 103 · function

```
next_connection_action boost::mysql::detail::sansio_connection_node::status_to_action(node_status status)
```

AST · строки 103–116

```
105 Выбор ветви — switch (status)
107   Ветка node_status::connect_in_progress
107     Возвращает next_connection_action::connect
108   Ветка node_status::sleep_connect_failed_in_progress
109     Возвращает next_connection_action::sleep_connect_failed
110   Ветка node_status::ping_in_progress
110     Возвращает next_connection_action::ping
111   Ветка node_status::reset_in_progress
111     Возвращает next_connection_action::reset
112   Ветка node_status::idle
113   Ветка node_status::in_use
113     Возвращает next_connection_action::idle_wait
114   Ветка default
114     Возвращает next_connection_action::none
```

<a id="sym-1705240"></a>

## boost::mysql::detail::sansio_connection_node::set_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 118 · function

```
next_connection_action boost::mysql::detail::sansio_connection_node::set_status(node_status new_status)
```

AST · строки 118–138

```
120 Объявляет — auto& derived = static_cast<Derived&>(*this);
123 Если (new_status == node_status::idle && status_ != node_status::idle)
124   Вызывает derived.entering_idle()
125 Иначе
125   Если (new_status != node_status::idle && status_ == node_status::idle)
126     Вызывает derived.exiting_idle()
129 Если (!is_pending(status_) && is_pending(new_status))
130   Вызывает derived.entering_pending()
131 Иначе
131   Если (is_pending(status_) && !is_pending(new_status))
132     Вызывает derived.exiting_pending()
135 Записывает в status_ значение new_status
137 Возвращает status_to_action(new_status)
```

<a id="sym-1705241"></a>

## boost::mysql::detail::sansio_connection_node::sansio_connection_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 141 · function

```
boost::mysql::detail::sansio_connection_node::sansio_connection_node(node_status initial_status=node_status::initial)
```

AST · строки 141–144

```
142 Инициализирует — : status_(initial_status)
143 Пустое тело функции.
```

<a id="sym-1705242"></a>

## boost::mysql::detail::sansio_connection_node::mark_as_in_use

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 146 · function

```
void boost::mysql::detail::sansio_connection_node::mark_as_in_use()
```

AST · строки 146–150

```
148 Вызывает BOOST_ASSERT(status_ == node_status::idle)
149 Вызывает set_status(node_status::in_use)
```

<a id="sym-1705243"></a>

## boost::mysql::detail::sansio_connection_node::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 152 · function

```
void boost::mysql::detail::sansio_connection_node::cancel()
```

Передаёт управление set_status с аргументами node_status::terminated. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает set_status(node_status::terminated)
```

<a id="sym-1705244"></a>

## boost::mysql::detail::sansio_connection_node::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 154 · function

```
next_connection_action boost::mysql::detail::sansio_connection_node::resume(error_code ec,collection_state col_st)
```

AST · строки 154–194

```
156 Выбор ветви — switch (status_)
158   Ветка node_status::initial
158     Возвращает set_status(node_status::connect_in_progress)
159   Ветка node_status::connect_in_progress
160     Возвращает ec ? set_status(node_status::sleep_connect_failed_in_progress) : set_status(node_status::idle)
162   Ветка node_status::sleep_connect_failed_in_progress
163     Возвращает set_status(node_status::connect_in_progress)
164   Ветка node_status::idle
167     Возвращает set_status(node_status::ping_in_progress)
168   Ветка node_status::in_use
172     Если (col_st == collection_state::needs_collect)
175       Возвращает set_status(node_status::idle)
177     Иначе
177       Если (col_st == collection_state::needs_collect_with_reset)
179         Возвращает set_status(node_status::reset_in_progress)
181       Иначе
185         Возвращает next_connection_action::idle_wait
187   Ветка node_status::ping_in_progress
188   Ветка node_status::reset_in_progress
190     Возвращает ec ? set_status(node_status::connect_in_progress) : set_status(node_status::idle)
191   Ветка node_status::terminated
192   Ветка default
192     Возвращает next_connection_action::none
```

<a id="sym-1705245"></a>

## boost::mysql::detail::sansio_connection_node::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 197 · function

```
node_status boost::mysql::detail::sansio_connection_node::status() const
```

AST · строки 197–197

```
197 Возвращает status_
```

<a id="sym-1705246"></a>

## boost::mysql::detail::create_connect_diagnostics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 202 · function

```
diagnostics boost::mysql::detail::create_connect_diagnostics(error_code connect_ec,const diagnostics & connect_diag)
```

AST · строки 202–243

```
204 Объявляет — diagnostics res;
205 Если (connect_ec)
209   Объявляет — auto& res_impl = access::get_impl(res);
210   Объявляет — const auto& connect_diag_impl = access::get_impl(connect_diag);
212   Если (connect_ec == asio::error::operation_aborted)
215     Записывает в res_impl.msg значение "Last connection attempt timed out"
216     Записывает в res_impl.is_server значение false
218   Иначе
221     Записывает в res_impl.msg значение "Last connection attempt failed with: "
222     Обновляет res_impl.msg операцией += с connect_ec.message()
223     Обновляет res_impl.msg операцией += с " ["
224     Обновляет res_impl.msg операцией += с connect_ec.to_string()
225     Обновляет res_impl.msg операцией += с "]"
228     Если (connect_diag_impl.msg.empty())
231       Записывает в res_impl.is_server значение false
233     Иначе
236       Обновляет res_impl.msg операцией += с ": "
237       Обновляет res_impl.msg операцией += с connect_diag_impl.msg
238       Записывает в res_impl.is_server значение connect_diag_impl.is_server
242 Возвращает res
```

<a id="sym-1705247"></a>

## boost::mysql::detail::num_connections_to_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/connection_pool/sansio_connection_node.hpp, строка 247 · function

```
std::size_t boost::mysql::detail::num_connections_to_create(std::size_t initial_size,std::size_t max_size,std::size_t current_connections,std::size_t pending_connections,std::size_t pending_requests)
```

AST · строки 247–275

```
255 Вызывает BOOST_ASSERT(initial_size <= max_size)
256 Вызывает BOOST_ASSERT(current_connections <= max_size)
257 Вызывает BOOST_ASSERT(pending_connections <= current_connections)
261 Объявляет — std::size_t required_by_requests = pending_requests > pending_connections ? static_cast<std::size_t>(pending_requests - pending_connections) : 0u;
267 Объявляет — std::size_t required_by_min = current_connections < initial_size ? static_cast<std::size_t>(initial_size - current_connections) : 0u;
272 Объявляет — std::size_t room = static_cast<std::size_t>(max_size - current_connections);
274 Возвращает (std::min)((std::max)(required_by_requests, required_by_min), room)
```

<a id="sym-1705248"></a>

## boost::mysql::detail::call_to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/dt_to_string.hpp, строка 35 · function

```
char * boost::mysql::detail::call_to_chars(char * begin,char * end,IntType value)
```

AST · строки 35–40

```
37 Объявляет — auto r = charconv::to_chars(begin, end, value);
38 Вызывает BOOST_ASSERT(r.ec == std::errc())
39 Возвращает r.ptr
```

<a id="sym-1705249"></a>

## boost::mysql::detail::write_pad2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/dt_to_string.hpp, строка 43 · function

```
char * boost::mysql::detail::write_pad2(char * begin,char * end,UnsignedInt value)
```

AST · строки 43–49

```
45 Операция — static_assert(std::is_unsigned<UnsignedInt>::value, "");
46 Если (value < 10u)
47   Записывает в *begin++ значение '0'
48 Возвращает call_to_chars(begin, end, value)
```

<a id="sym-1705250"></a>

## boost::mysql::detail::write_pad4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/dt_to_string.hpp, строка 51 · function

```
char * boost::mysql::detail::write_pad4(char * begin,char * end,unsigned long value)
```

AST · строки 51–59

```
53 Перебор — for (auto l : {1000u, 100u, 10u})
55   Если (value < l)
56     Записывает в *begin++ значение '0'
58 Возвращает call_to_chars(begin, end, value)
```

<a id="sym-1705251"></a>

## boost::mysql::detail::write_pad6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/dt_to_string.hpp, строка 61 · function

```
char * boost::mysql::detail::write_pad6(char * begin,char * end,unsigned long value)
```

AST · строки 61–69

```
63 Перебор — for (auto l : {100000u, 10000u, 1000u, 100u, 10u})
65   Если (value < l)
66     Записывает в *begin++ значение '0'
68 Возвращает call_to_chars(begin, end, value)
```

<a id="sym-1705252"></a>

## boost::mysql::detail::date_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/dt_to_string.hpp, строка 71 · function

```
std::size_t boost::mysql::detail::date_to_string(std::uint16_t year,std::uint8_t month,std::uint8_t day,span<char,32> output)
```

AST · строки 71–97

```
81 Объявляет — char* it = output.data();
82 Объявляет — char* end = it + output.size();
85 Записывает в it значение write_pad4(it, end, year)
88 Записывает в *it++ значение '-'
89 Записывает в it значение write_pad2(it, end, static_cast<unsigned long>(month))
92 Записывает в *it++ значение '-'
93 Записывает в it значение write_pad2(it, end, static_cast<unsigned long>(day))
96 Возвращает it - output.data()
```

<a id="sym-1705253"></a>

## boost::mysql::detail::datetime_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/dt_to_string.hpp, строка 99 · function

```
std::size_t boost::mysql::detail::datetime_to_string(std::uint16_t year,std::uint8_t month,std::uint8_t day,std::uint8_t hour,std::uint8_t minute,std::uint8_t second,std::uint32_t microsecond,span<char,64> output)
```

AST · строки 99–137

```
113 Объявляет — char* it = output.data();
114 Объявляет — char* end = it + output.size();
117 Обновляет it операцией += с date_to_string(year, month, day, span<char, 32>(it, 32))
120 Записывает в *it++ значение ' '
121 Записывает в it значение write_pad2(it, end, static_cast<unsigned long>(hour))
124 Записывает в *it++ значение ':'
125 Записывает в it значение write_pad2(it, end, static_cast<unsigned long>(minute))
128 Записывает в *it++ значение ':'
129 Записывает в it значение write_pad2(it, end, static_cast<unsigned long>(second))
132 Записывает в *it++ значение '.'
133 Записывает в it значение write_pad6(it, end, microsecond)
136 Возвращает it - output.data()
```

<a id="sym-1705254"></a>

## boost::mysql::detail::time_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/dt_to_string.hpp, строка 139 · function

```
std::size_t boost::mysql::detail::time_to_string(::boost::mysql::time value,span<char,64> output)
```

AST · строки 139–186

```
145 Объявляет — constexpr auto min_val = (::boost::mysql::time::min)();
146 Операция — using unsigned_t = typename std::make_unsigned<typename ::boost::mysql::time::rep>::type;
147 Объявляет — auto total_count = value == min_val ? static_cast<unsigned_t>(min_val.count()) : static_cast<unsigned_t>(std::abs(value.count()));
150 Объявляет — auto num_micros = total_count % 1000000u;
151 Обновляет total_count операцией /= с 1000000u
153 Объявляет — auto num_secs = total_count % 60u;
154 Обновляет total_count операцией /= с 60u
156 Объявляет — auto num_mins = total_count % 60u;
157 Обновляет total_count операцией /= с 60u
159 Объявляет — auto num_hours = total_count;
162 Объявляет — char* it = output.data();
163 Объявляет — char* end = it + output.size();
166 Если (value.count() < 0)
167   Записывает в *it++ значение '-'
170 Записывает в it значение write_pad2(it, end, num_hours)
173 Записывает в *it++ значение ':'
174 Записывает в it значение write_pad2(it, end, static_cast<unsigned long>(num_mins))
177 Записывает в *it++ значение ':'
178 Записывает в it значение write_pad2(it, end, static_cast<unsigned long>(num_secs))
181 Записывает в *it++ значение '.'
182 Записывает в it значение write_pad6(it, end, static_cast<unsigned long>(num_micros))
185 Возвращает it - output.data()
```

<a id="sym-1705255"></a>

## boost::mysql::detail::common_error_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/error/server_error_to_string.hpp, строка 19 · prototype

```
BOOST_MYSQL_DECL const char * boost::mysql::detail::common_error_to_string(int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705256"></a>

## boost::mysql::detail::mysql_error_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/error/server_error_to_string.hpp, строка 23 · prototype

```
BOOST_MYSQL_DECL const char * boost::mysql::detail::mysql_error_to_string(int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705257"></a>

## boost::mysql::detail::mariadb_error_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/error/server_error_to_string.hpp, строка 26 · prototype

```
BOOST_MYSQL_DECL const char * boost::mysql::detail::mariadb_error_to_string(int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705258"></a>

## boost::mysql::detail::common_error_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/error/server_error_to_string.ipp, строка 908 · function

```
const char * boost::mysql::detail::common_error_to_string(int v)
```

Границы Ctags · строки 908–913

```
910 Объявляет — constexpr int first = 1000;
911 Объявляет — constexpr int last = first + sizeof(common_error_messages) / sizeof(const char*);
912 Возвращает (v >= first && v < last) ? common_error_messages[v - first] : nullptr
```

<a id="sym-1705259"></a>

## boost::mysql::detail::mysql_error_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/error/server_error_to_string.ipp, строка 915 · function

```
const char * boost::mysql::detail::mysql_error_to_string(int v)
```

Границы Ctags · строки 915–1856

```
917 Выбор ветви — switch (v)
919   Ветка 1076
919     Возвращает "er_ready"
920   Ветка 1101
920     Возвращает "er_blob_cant_have_default"
921   Ветка 1120
921     Возвращает "er_wrong_outer_join_unused"
922   Ветка 1176
922     Возвращает "er_key_does_not_exits"
923   Ветка 1185
923     Возвращает "er_dump_not_implemented"
924   Ветка 1349
924     Возвращает "er_view_select_derived_unused"
925   Ветка 1487
925     Возвращает "er_no_const_expr_in_range_or_list_error"
926   Ветка 1506
926     Возвращает "er_foreign_key_on_partitioned"
927   Ветка 1547
927     Возвращает "er_obsolete_col_count_doesnt_match_corrupted"
928   Ветка 1548
928     Возвращает "er_obsolete_cannot_load_from_table"
929   Ветка 1557
929     Возвращает "er_foreign_duplicate_key_old_unused"
930   Ветка 1561
930     Возвращает "er_ndb_cant_switch_binlog_format"
931   Ветка 1593
931     Возвращает "er_binlog_fatal_error"
932   Ветка 1608
932     Возвращает "er_never_used"
933   Ветка 1611
933     Возвращает "er_load_data_invalid_column_unused"
934   Ветка 1625
934     Возвращает "er_ndb_replication_schema_error"
935   Ветка 1720
935     Возвращает "er_plugin_no_uninstall"
936   Ветка 1721
936     Возвращает "er_plugin_no_install"
937   Ветка 1725
937     Возвращает "er_table_in_fk_check"
938   Ветка 1726
938     Возвращает "er_unsupported_engine"
939   Ветка 1742
939     Возвращает "er_rpl_info_data_too_long"
940   Ветка 1768
940     Возвращает "er_cant_change_gtid_next_in_transaction"
941   Ветка 1777
941     Возвращает "er_auto_position_requires_gtid_mode_not_off"
942   Ветка 1779
942     Возвращает "er_gtid_mode_on_requires_enforce_gtid_consistency_on"
943   Ветка 1807
943     Возвращает "er_discard_fk_checks_running"
944   Ветка 1826
944     Возвращает "er_fk_dup_name"
945   Ветка 1837
945     Возвращает "er_gtid_next_type_undefined_gtid"
946   Ветка 1880
946     Возвращает "er_old_temporals_upgraded"
947   Ветка 1881
947     Возвращает "er_innodb_forced_recovery"
948   Ветка 1882
948     Возвращает "er_aes_invalid_iv"
949   Ветка 1883
949     Возвращает "er_plugin_cannot_be_uninstalled"
950   Ветка 1884
950     Возвращает "er_gtid_unsafe_binlog_splittable_statement_and_assigned_gtid"
951   Ветка 1885
951     Возвращает "er_slave_has_more_gtids_than_master"
952   Ветка 1886
952     Возвращает "er_missing_key"
953   Ветка 1887
953     Возвращает "warn_named_pipe_access_everyone"
954   Ветка 1888
954     Возвращает "er_found_missing_gtids"
955   Ветка 3000
955     Возвращает "er_file_corrupt"
956   Ветка 3001
956     Возвращает "er_error_on_master"
957   Ветка 3002
957     Возвращает "er_inconsistent_error"
958   Ветка 3003
958     Возвращает "er_storage_engine_not_loaded"
959   Ветка 3004
959     Возвращает "er_get_stacked_da_without_active_handler"
960   Ветка 3005
960     Возвращает "er_warn_legacy_syntax_converted"
961   Ветка 3006
961     Возвращает "er_binlog_unsafe_fulltext_plugin"
962   Ветка 3007
962     Возвращает "er_cannot_discard_temporary_table"
963   Ветка 3008
963     Возвращает "er_fk_depth_exceeded"
964   Ветка 3009
964     Возвращает "er_col_count_doesnt_match_please_update_v2"
965   Ветка 3010
965     Возвращает "er_warn_trigger_doesnt_have_created"
966   Ветка 3011
966     Возвращает "er_referenced_trg_does_not_exist"
967   Ветка 3012
967     Возвращает "er_explain_not_supported"
968   Ветка 3013
968     Возвращает "er_invalid_field_size"
969   Ветка 3014
969     Возвращает "er_missing_ha_create_option"
970   Ветка 3015
970     Возвращает "er_engine_out_of_memory"
971   Ветка 3016
971     Возвращает "er_password_expire_anonymous_user"
972   Ветка 3017
972     Возвращает "er_slave_sql_thread_must_stop"
973   Ветка 3018
973     Возвращает "er_no_ft_materialized_subquery"
974   Ветка 3019
974     Возвращает "er_innodb_undo_log_full"
975   Ветка 3020
975     Возвращает "er_invalid_argument_for_logarithm"
976   Ветка 3021
976     Возвращает "er_slave_channel_io_thread_must_stop"
977   Ветка 3022
977     Возвращает "er_warn_open_temp_tables_must_be_zero"
978   Ветка 3023
978     Возвращает "er_warn_only_master_log_file_no_pos"
979   Ветка 3024
979     Возвращает "er_query_timeout"
980   Ветка 3025
980     Возвращает "er_non_ro_select_disable_timer"
981   Ветка 3026
981     Возвращает "er_dup_list_entry"
982   Ветка 3027
982     Возвращает "er_sql_mode_no_effect"
983   Ветка 3028
983     Возвращает "er_aggregate_order_for_union"
984   Ветка 3029
984     Возвращает "er_aggregate_order_non_agg_query"
985   Ветка 3030
985     Возвращает "er_slave_worker_stopped_previous_thd_error"
986   Ветка 3031
986     Возвращает "er_dont_support_slave_preserve_commit_order"
987   Ветка 3032
987     Возвращает "er_server_offline_mode"
988   Ветка 3033
988     Возвращает "er_gis_different_srids"
989   Ветка 3034
989     Возвращает "er_gis_unsupported_argument"
990   Ветка 3035
990     Возвращает "er_gis_unknown_error"
991   Ветка 3036
991     Возвращает "er_gis_unknown_exception"
992   Ветка 3037
992     Возвращает "er_gis_invalid_data"
993   Ветка 3038
993     Возвращает "er_boost_geometry_empty_input_exception"
994   Ветка 3039
994     Возвращает "er_boost_geometry_centroid_exception"
995   Ветка 3040
995     Возвращает "er_boost_geometry_overlay_invalid_input_exception"
996   Ветка 3041
996     Возвращает "er_boost_geometry_turn_info_exception"
997   Ветка 3042
997     Возвращает "er_boost_geometry_self_intersection_point_exception"
998   Ветка 3043
998     Возвращает "er_boost_geometry_unknown_exception"
999   Ветка 3044
999     Возвращает "er_std_bad_alloc_error"
1000   Ветка 3045
1000     Возвращает "er_std_domain_error"
1001   Ветка 3046
1001     Возвращает "er_std_length_error"
1002   Ветка 3047
1002     Возвращает "er_std_invalid_argument"
1003   Ветка 3048
1003     Возвращает "er_std_out_of_range_error"
1004   Ветка 3049
1004     Возвращает "er_std_overflow_error"
1005   Ветка 3050
1005     Возвращает "er_std_range_error"
1006   Ветка 3051
1006     Возвращает "er_std_underflow_error"
1007   Ветка 3052
1007     Возвращает "er_std_logic_error"
1008   Ветка 3053
1008     Возвращает "er_std_runtime_error"
1009   Ветка 3054
1009     Возвращает "er_std_unknown_exception"
1010   Ветка 3055
1010     Возвращает "er_gis_data_wrong_endianess"
1011   Ветка 3056
1011     Возвращает "er_change_master_password_length"
1012   Ветка 3057
1012     Возвращает "er_user_lock_wrong_name"
1013   Ветка 3058
1013     Возвращает "er_user_lock_deadlock"
1014   Ветка 3059
1014     Возвращает "er_replace_inaccessible_rows"
1015   Ветка 3060
1015     Возвращает "er_alter_operation_not_supported_reason_gis"
1016   Ветка 3061
1016     Возвращает "er_illegal_user_var"
1017   Ветка 3062
1017     Возвращает "er_gtid_mode_off"
1018   Ветка 3063
1018     Возвращает "er_unsupported_by_replication_thread"
1019   Ветка 3064
1019     Возвращает "er_incorrect_type"
1020   Ветка 3065
1020     Возвращает "er_field_in_order_not_select"
1021   Ветка 3066
1021     Возвращает "er_aggregate_in_order_not_select"
1022   Ветка 3067
1022     Возвращает "er_invalid_rpl_wild_table_filter_pattern"
1023   Ветка 3068
1023     Возвращает "er_net_ok_packet_too_large"
1024   Ветка 3069
1024     Возвращает "er_invalid_json_data"
1025   Ветка 3070
1025     Возвращает "er_invalid_geojson_missing_member"
1026   Ветка 3071
1026     Возвращает "er_invalid_geojson_wrong_type"
1027   Ветка 3072
1027     Возвращает "er_invalid_geojson_unspecified"
1028   Ветка 3073
1028     Возвращает "er_dimension_unsupported"
1029   Ветка 3074
1029     Возвращает "er_slave_channel_does_not_exist"
1030   Ветка 3075
1030     Возвращает "er_slave_multiple_channels_host_port"
1031   Ветка 3076
1031     Возвращает "er_slave_channel_name_invalid_or_too_long"
1032   Ветка 3077
1032     Возвращает "er_slave_new_channel_wrong_repository"
1033   Ветка 3078
1033     Возвращает "er_slave_channel_delete"
1034   Ветка 3079
1034     Возвращает "er_slave_multiple_channels_cmd"
1035   Ветка 3080
1035     Возвращает "er_slave_max_channels_exceeded"
1036   Ветка 3081
1036     Возвращает "er_slave_channel_must_stop"
1037   Ветка 3082
1037     Возвращает "er_slave_channel_not_running"
1038   Ветка 3083
1038     Возвращает "er_slave_channel_was_running"
1039   Ветка 3084
1039     Возвращает "er_slave_channel_was_not_running"
1040   Ветка 3085
1040     Возвращает "er_slave_channel_sql_thread_must_stop"
1041   Ветка 3086
1041     Возвращает "er_slave_channel_sql_skip_counter"
1042   Ветка 3087
1042     Возвращает "er_wrong_field_with_group_v2"
1043   Ветка 3088
1043     Возвращает "er_mix_of_group_func_and_fields_v2"
1044   Ветка 3089
1044     Возвращает "er_warn_deprecated_sysvar_update"
1045   Ветка 3090
1045     Возвращает "er_warn_deprecated_sqlmode"
1046   Ветка 3091
1046     Возвращает "er_cannot_log_partial_drop_database_with_gtid"
1047   Ветка 3092
1047     Возвращает "er_group_replication_configuration"
1048   Ветка 3093
1048     Возвращает "er_group_replication_running"
1049   Ветка 3094
1049     Возвращает "er_group_replication_applier_init_error"
1050   Ветка 3095
1050     Возвращает "er_group_replication_stop_applier_thread_timeout"
1051   Ветка 3096
1051     Возвращает "er_group_replication_communication_layer_session_error"
1052   Ветка 3097
1052     Возвращает "er_group_replication_communication_layer_join_error"
1053   Ветка 3098
1053     Возвращает "er_before_dml_validation_error"
1054   Ветка 3099
1054     Возвращает "er_prevents_variable_without_rbr"
1055   Ветка 3100
1055     Возвращает "er_run_hook_error"
1056   Ветка 3101
1056     Возвращает "er_transaction_rollback_during_commit"
1057   Ветка 3102
1057     Возвращает "er_generated_column_function_is_not_allowed"
1058   Ветка 3103
1058     Возвращает "er_unsupported_alter_inplace_on_virtual_column"
1059   Ветка 3104
1059     Возвращает "er_wrong_fk_option_for_generated_column"
1060   Ветка 3105
1060     Возвращает "er_non_default_value_for_generated_column"
1061   Ветка 3106
1061     Возвращает "er_unsupported_action_on_generated_column"
1062   Ветка 3107
1062     Возвращает "er_generated_column_non_prior"
1063   Ветка 3108
1063     Возвращает "er_dependent_by_generated_column"
1064   Ветка 3109
1064     Возвращает "er_generated_column_ref_auto_inc"
1065   Ветка 3110
1065     Возвращает "er_feature_not_available"
1066   Ветка 3111
1066     Возвращает "er_cant_set_gtid_mode"
1067   Ветка 3112
1067     Возвращает "er_cant_use_auto_position_with_gtid_mode_off"
1068   Ветка 3113
1068     Возвращает "er_cant_replicate_anonymous_with_auto_position"
1069   Ветка 3114
1069     Возвращает "er_cant_replicate_anonymous_with_gtid_mode_on"
1070   Ветка 3115
1070     Возвращает "er_cant_replicate_gtid_with_gtid_mode_off"
1071   Ветка 3116
1071     Возвращает "er_cant_enforce_gtid_consistency_with_ongoing_gtid_violating_tx"
1072   Ветка 3117
1072     Возвращает "er_enforce_gtid_consistency_warn_with_ongoing_gtid_violating_tx"
1073   Ветка 3118
1073     Возвращает "er_account_has_been_locked"
1074   Ветка 3119
1074     Возвращает "er_wrong_tablespace_name"
1075   Ветка 3120
1075     Возвращает "er_tablespace_is_not_empty"
1076   Ветка 3121
1076     Возвращает "er_wrong_file_name"
1077   Ветка 3122
1077     Возвращает "er_boost_geometry_inconsistent_turns_exception"
1078   Ветка 3123
1078     Возвращает "er_warn_optimizer_hint_syntax_error"
1079   Ветка 3124
1079     Возвращает "er_warn_bad_max_execution_time"
1080   Ветка 3125
1080     Возвращает "er_warn_unsupported_max_execution_time"
1081   Ветка 3126
1081     Возвращает "er_warn_conflicting_hint"
1082   Ветка 3127
1082     Возвращает "er_warn_unknown_qb_name"
1083   Ветка 3128
1083     Возвращает "er_unresolved_hint_name"
1084   Ветка 3129
1084     Возвращает "er_warn_on_modifying_gtid_executed_table"
1085   Ветка 3130
1085     Возвращает "er_pluggable_protocol_command_not_supported"
1086   Ветка 3131
1086     Возвращает "er_locking_service_wrong_name"
1087   Ветка 3132
1087     Возвращает "er_locking_service_deadlock"
1088   Ветка 3133
1088     Возвращает "er_locking_service_timeout"
1089   Ветка 3134
1089     Возвращает "er_gis_max_points_in_geometry_overflowed"
1090   Ветка 3135
1090     Возвращает "er_sql_mode_merged"
1091   Ветка 3136
1091     Возвращает "er_vtoken_plugin_token_mismatch"
1092   Ветка 3137
1092     Возвращает "er_vtoken_plugin_token_not_found"
1093   Ветка 3138
1093     Возвращает "er_cant_set_variable_when_owning_gtid"
1094   Ветка 3139
1094     Возвращает "er_slave_channel_operation_not_allowed"
1095   Ветка 3140
1095     Возвращает "er_invalid_json_text"
1096   Ветка 3141
1096     Возвращает "er_invalid_json_text_in_param"
1097   Ветка 3142
1097     Возвращает "er_invalid_json_binary_data"
1098   Ветка 3143
1098     Возвращает "er_invalid_json_path"
1099   Ветка 3144
1099     Возвращает "er_invalid_json_charset"
1100   Ветка 3145
1100     Возвращает "er_invalid_json_charset_in_function"
1101   Ветка 3146
1101     Возвращает "er_invalid_type_for_json"
1102   Ветка 3147
1102     Возвращает "er_invalid_cast_to_json"
1103   Ветка 3148
1103     Возвращает "er_invalid_json_path_charset"
1104   Ветка 3149
1104     Возвращает "er_invalid_json_path_wildcard"
1105   Ветка 3150
1105     Возвращает "er_json_value_too_big"
1106   Ветка 3151
1106     Возвращает "er_json_key_too_big"
1107   Ветка 3152
1107     Возвращает "er_json_used_as_key"
1108   Ветка 3153
1108     Возвращает "er_json_vacuous_path"
1109   Ветка 3154
1109     Возвращает "er_json_bad_one_or_all_arg"
1110   Ветка 3155
1110     Возвращает "er_numeric_json_value_out_of_range"
1111   Ветка 3156
1111     Возвращает "er_invalid_json_value_for_cast"
1112   Ветка 3157
1112     Возвращает "er_json_document_too_deep"
1113   Ветка 3158
1113     Возвращает "er_json_document_null_key"
1114   Ветка 3159
1114     Возвращает "er_secure_transport_required"
1115   Ветка 3160
1115     Возвращает "er_no_secure_transports_configured"
1116   Ветка 3161
1116     Возвращает "er_disabled_storage_engine"
1117   Ветка 3162
1117     Возвращает "er_user_does_not_exist"
1118   Ветка 3163
1118     Возвращает "er_user_already_exists"
1119   Ветка 3164
1119     Возвращает "er_audit_api_abort"
1120   Ветка 3165
1120     Возвращает "er_invalid_json_path_array_cell"
1121   Ветка 3166
1121     Возвращает "er_bufpool_resize_inprogress"
1122   Ветка 3167
1122     Возвращает "er_feature_disabled_see_doc"
1123   Ветка 3168
1123     Возвращает "er_server_isnt_available"
1124   Ветка 3169
1124     Возвращает "er_session_was_killed"
1125   Ветка 3170
1125     Возвращает "er_capacity_exceeded"
1126   Ветка 3171
1126     Возвращает "er_capacity_exceeded_in_range_optimizer"
1127   Ветка 3172
1127     Возвращает "er_table_needs_upg_part"
1128   Ветка 3173
1128     Возвращает "er_cant_wait_for_executed_gtid_set_while_owning_a_gtid"
1129   Ветка 3174
1129     Возвращает "er_cannot_add_foreign_base_col_virtual"
1130   Ветка 3175
1130     Возвращает "er_cannot_create_virtual_index_constraint"
1131   Ветка 3176
1131     Возвращает "er_error_on_modifying_gtid_executed_table"
1132   Ветка 3177
1132     Возвращает "er_lock_refused_by_engine"
1133   Ветка 3178
1133     Возвращает "er_unsupported_alter_online_on_virtual_column"
1134   Ветка 3179
1134     Возвращает "er_master_key_rotation_not_supported_by_se"
1135   Ветка 3180
1135     Возвращает "er_master_key_rotation_error_by_se"
1136   Ветка 3181
1136     Возвращает "er_master_key_rotation_binlog_failed"
1137   Ветка 3182
1137     Возвращает "er_master_key_rotation_se_unavailable"
1138   Ветка 3183
1138     Возвращает "er_tablespace_cannot_encrypt"
1139   Ветка 3184
1139     Возвращает "er_invalid_encryption_option"
1140   Ветка 3185
1140     Возвращает "er_cannot_find_key_in_keyring"
1141   Ветка 3186
1141     Возвращает "er_capacity_exceeded_in_parser"
1142   Ветка 3187
1142     Возвращает "er_unsupported_alter_encryption_inplace"
1143   Ветка 3188
1143     Возвращает "er_keyring_udf_keyring_service_error"
1144   Ветка 3189
1144     Возвращает "er_user_column_old_length"
1145   Ветка 3190
1145     Возвращает "er_cant_reset_master"
1146   Ветка 3191
1146     Возвращает "er_group_replication_max_group_size"
1147   Ветка 3192
1147     Возвращает "er_cannot_add_foreign_base_col_stored"
1148   Ветка 3193
1148     Возвращает "er_table_referenced"
1149   Ветка 3194
1149     Возвращает "er_partition_engine_deprecated_for_table"
1150   Ветка 3195
1150     Возвращает "er_warn_using_geomfromwkb_to_set_srid_zero"
1151   Ветка 3196
1151     Возвращает "er_warn_using_geomfromwkb_to_set_srid"
1152   Ветка 3197
1152     Возвращает "er_xa_retry"
1153   Ветка 3198
1153     Возвращает "er_keyring_aws_udf_aws_kms_error"
1154   Ветка 3199
1154     Возвращает "er_binlog_unsafe_xa"
1155   Ветка 3200
1155     Возвращает "er_udf_error"
1156   Ветка 3201
1156     Возвращает "er_keyring_migration_failure"
1157   Ветка 3202
1157     Возвращает "er_keyring_access_denied_error"
1158   Ветка 3203
1158     Возвращает "er_keyring_migration_status"
1159   Ветка 3204
1159     Возвращает "er_plugin_failed_to_open_tables"
1160   Ветка 3205
1160     Возвращает "er_plugin_failed_to_open_table"
1161   Ветка 3206
1161     Возвращает "er_audit_log_no_keyring_plugin_installed"
1162   Ветка 3207
1162     Возвращает "er_audit_log_encryption_password_has_not_been_set"
1163   Ветка 3208
1163     Возвращает "er_audit_log_could_not_create_aes_key"
1164   Ветка 3209
1164     Возвращает "er_audit_log_encryption_password_cannot_be_fetched"
1165   Ветка 3210
1165     Возвращает "er_audit_log_json_filtering_not_enabled"
1166   Ветка 3211
1166     Возвращает "er_audit_log_udf_insufficient_privilege"
1167   Ветка 3212
1167     Возвращает "er_audit_log_super_privilege_required"
1168   Ветка 3213
1168     Возвращает "er_could_not_reinitialize_audit_log_filters"
1169   Ветка 3214
1169     Возвращает "er_audit_log_udf_invalid_argument_type"
1170   Ветка 3215
1170     Возвращает "er_audit_log_udf_invalid_argument_count"
1171   Ветка 3216
1171     Возвращает "er_audit_log_has_not_been_installed"
1172   Ветка 3217
1172     Возвращает "er_audit_log_udf_read_invalid_max_array_length_arg_type"
1173   Ветка 3218
1173     Возвращает "er_audit_log_udf_read_invalid_max_array_length_arg_value"
1174   Ветка 3219
1174     Возвращает "er_audit_log_json_filter_parsing_error"
1175   Ветка 3220
1175     Возвращает "er_audit_log_json_filter_name_cannot_be_empty"
1176   Ветка 3221
1176     Возвращает "er_audit_log_json_user_name_cannot_be_empty"
1177   Ветка 3222
1177     Возвращает "er_audit_log_json_filter_does_not_exists"
1178   Ветка 3223
1178     Возвращает "er_audit_log_user_first_character_must_be_alphanumeric"
1179   Ветка 3224
1179     Возвращает "er_audit_log_user_name_invalid_character"
1180   Ветка 3225
1180     Возвращает "er_audit_log_host_name_invalid_character"
1181   Ветка 3226
1181     Возвращает "obsolete_warn_deprecated_maxdb_sql_mode_for_timestamp"
1182   Ветка 3228
1182     Возвращает "er_cant_open_error_log"
1183   Ветка 3230
1183     Возвращает "er_cant_start_server_named_pipe"
1184   Ветка 3231
1184     Возвращает "er_write_set_exceeds_limit"
1185   Ветка 3232
1185     Возвращает "er_deprecated_tls_version_session"
1186   Ветка 3233
1186     Возвращает "er_warn_deprecated_tls_version"
1187   Ветка 3234
1187     Возвращает "er_warn_wrong_native_table_structure"
1188   Ветка 3235
1188     Возвращает "er_aes_invalid_kdf_name"
1189   Ветка 3236
1189     Возвращает "er_aes_invalid_kdf_iterations"
1190   Ветка 3237
1190     Возвращает "warn_aes_key_size"
1191   Ветка 3238
1191     Возвращает "er_aes_invalid_kdf_option_size"
1192   Ветка 3500
1192     Возвращает "er_unsupport_compressed_temporary_table"
1193   Ветка 3501
1193     Возвращает "er_acl_operation_failed"
1194   Ветка 3502
1194     Возвращает "er_unsupported_index_algorithm"
1195   Ветка 3503
1195     Возвращает "er_no_such_db"
1196   Ветка 3504
1196     Возвращает "er_too_big_enum"
1197   Ветка 3505
1197     Возвращает "er_too_long_set_enum_value"
1198   Ветка 3506
1198     Возвращает "er_invalid_dd_object"
1199   Ветка 3507
1199     Возвращает "er_updating_dd_table"
1200   Ветка 3508
1200     Возвращает "er_invalid_dd_object_id"
1201   Ветка 3509
1201     Возвращает "er_invalid_dd_object_name"
1202   Ветка 3510
1202     Возвращает "er_tablespace_missing_with_name"
1203   Ветка 3511
1203     Возвращает "er_too_long_routine_comment"
1204   Ветка 3512
1204     Возвращает "er_sp_load_failed"
1205   Ветка 3513
1205     Возвращает "er_invalid_bitwise_operands_size"
1206   Ветка 3514
1206     Возвращает "er_invalid_bitwise_aggregate_operands_size"
1207   Ветка 3515
1207     Возвращает "er_warn_unsupported_hint"
1208   Ветка 3516
1208     Возвращает "er_unexpected_geometry_type"
1209   Ветка 3517
1209     Возвращает "er_srs_parse_error"
1210   Ветка 3518
1210     Возвращает "er_srs_proj_parameter_missing"
1211   Ветка 3519
1211     Возвращает "er_warn_srs_not_found"
1212   Ветка 3520
1212     Возвращает "er_srs_not_cartesian"
1213   Ветка 3521
1213     Возвращает "er_srs_not_cartesian_undefined"
1214   Ветка 3522
1214     Возвращает "er_pk_index_cant_be_invisible"
1215   Ветка 3523
1215     Возвращает "er_unknown_authid"
1216   Ветка 3524
1216     Возвращает "er_failed_role_grant"
1217   Ветка 3525
1217     Возвращает "er_open_role_tables"
1218   Ветка 3526
1218     Возвращает "er_failed_default_roles"
1219   Ветка 3527
1219     Возвращает "er_components_no_scheme"
1220   Ветка 3528
1220     Возвращает "er_components_no_scheme_service"
1221   Ветка 3529
1221     Возвращает "er_components_cant_load"
1222   Ветка 3530
1222     Возвращает "er_role_not_granted"
1223   Ветка 3531
1223     Возвращает "er_failed_revoke_role"
1224   Ветка 3532
1224     Возвращает "er_rename_role"
1225   Ветка 3533
1225     Возвращает "er_components_cant_acquire_service_implementation"
1226   Ветка 3534
1226     Возвращает "er_components_cant_satisfy_dependency"
1227   Ветка 3535
1227     Возвращает "er_components_load_cant_register_service_implementation"
1228   Ветка 3536
1228     Возвращает "er_components_load_cant_initialize"
1229   Ветка 3537
1229     Возвращает "er_components_unload_not_loaded"
1230   Ветка 3538
1230     Возвращает "er_components_unload_cant_deinitialize"
1231   Ветка 3539
1231     Возвращает "er_components_cant_release_service"
1232   Ветка 3540
1232     Возвращает "er_components_unload_cant_unregister_service"
1233   Ветка 3541
1233     Возвращает "er_components_cant_unload"
1234   Ветка 3542
1234     Возвращает "er_warn_unload_the_not_persisted"
1235   Ветка 3543
1235     Возвращает "er_component_table_incorrect"
1236   Ветка 3544
1236     Возвращает "er_component_manipulate_row_failed"
1237   Ветка 3545
1237     Возвращает "er_components_unload_duplicate_in_group"
1238   Ветка 3546
1238     Возвращает "er_cant_set_gtid_purged_due_sets_constraints"
1239   Ветка 3547
1239     Возвращает "er_cannot_lock_user_management_caches"
1240   Ветка 3548
1240     Возвращает "er_srs_not_found"
1241   Ветка 3549
1241     Возвращает "er_variable_not_persisted"
1242   Ветка 3550
1242     Возвращает "er_is_query_invalid_clause"
1243   Ветка 3551
1243     Возвращает "er_unable_to_store_statistics"
1244   Ветка 3552
1244     Возвращает "er_no_system_schema_access"
1245   Ветка 3553
1245     Возвращает "er_no_system_tablespace_access"
1246   Ветка 3554
1246     Возвращает "er_no_system_table_access"
1247   Ветка 3555
1247     Возвращает "er_no_system_table_access_for_dictionary_table"
1248   Ветка 3556
1248     Возвращает "er_no_system_table_access_for_system_table"
1249   Ветка 3557
1249     Возвращает "er_no_system_table_access_for_table"
1250   Ветка 3558
1250     Возвращает "er_invalid_option_key"
1251   Ветка 3559
1251     Возвращает "er_invalid_option_value"
1252   Ветка 3560
1252     Возвращает "er_invalid_option_key_value_pair"
1253   Ветка 3561
1253     Возвращает "er_invalid_option_start_character"
1254   Ветка 3562
1254     Возвращает "er_invalid_option_end_character"
1255   Ветка 3563
1255     Возвращает "er_invalid_option_characters"
1256   Ветка 3564
1256     Возвращает "er_duplicate_option_key"
1257   Ветка 3565
1257     Возвращает "er_warn_srs_not_found_axis_order"
1258   Ветка 3566
1258     Возвращает "er_no_access_to_native_fct"
1259   Ветка 3567
1259     Возвращает "er_reset_master_to_value_out_of_range"
1260   Ветка 3568
1260     Возвращает "er_unresolved_table_lock"
1261   Ветка 3569
1261     Возвращает "er_duplicate_table_lock"
1262   Ветка 3570
1262     Возвращает "er_binlog_unsafe_skip_locked"
1263   Ветка 3571
1263     Возвращает "er_binlog_unsafe_nowait"
1264   Ветка 3572
1264     Возвращает "er_lock_nowait"
1265   Ветка 3573
1265     Возвращает "er_cte_recursive_requires_union"
1266   Ветка 3574
1266     Возвращает "er_cte_recursive_requires_nonrecursive_first"
1267   Ветка 3575
1267     Возвращает "er_cte_recursive_forbids_aggregation"
1268   Ветка 3576
1268     Возвращает "er_cte_recursive_forbidden_join_order"
1269   Ветка 3577
1269     Возвращает "er_cte_recursive_requires_single_reference"
1270   Ветка 3578
1270     Возвращает "er_switch_tmp_engine"
1271   Ветка 3579
1271     Возвращает "er_window_no_such_window"
1272   Ветка 3580
1272     Возвращает "er_window_circularity_in_window_graph"
1273   Ветка 3581
1273     Возвращает "er_window_no_child_partitioning"
1274   Ветка 3582
1274     Возвращает "er_window_no_inherit_frame"
1275   Ветка 3583
1275     Возвращает "er_window_no_redefine_order_by"
1276   Ветка 3584
1276     Возвращает "er_window_frame_start_illegal"
1277   Ветка 3585
1277     Возвращает "er_window_frame_end_illegal"
1278   Ветка 3586
1278     Возвращает "er_window_frame_illegal"
1279   Ветка 3587
1279     Возвращает "er_window_range_frame_order_type"
1280   Ветка 3588
1280     Возвращает "er_window_range_frame_temporal_type"
1281   Ветка 3589
1281     Возвращает "er_window_range_frame_numeric_type"
1282   Ветка 3590
1282     Возвращает "er_window_range_bound_not_constant"
1283   Ветка 3591
1283     Возвращает "er_window_duplicate_name"
1284   Ветка 3592
1284     Возвращает "er_window_illegal_order_by"
1285   Ветка 3593
1285     Возвращает "er_window_invalid_window_func_use"
1286   Ветка 3594
1286     Возвращает "er_window_invalid_window_func_alias_use"
1287   Ветка 3595
1287     Возвращает "er_window_nested_window_func_use_in_window_spec"
1288   Ветка 3596
1288     Возвращает "er_window_rows_interval_use"
1289   Ветка 3597
1289     Возвращает "er_window_no_group_order_unused"
1290   Ветка 3598
1290     Возвращает "er_window_explain_json"
1291   Ветка 3599
1291     Возвращает "er_window_function_ignores_frame"
1292   Ветка 3600
1292     Возвращает "er_wl9236_now_unused"
1293   Ветка 3601
1293     Возвращает "er_invalid_no_of_args"
1294   Ветка 3602
1294     Возвращает "er_field_in_grouping_not_group_by"
1295   Ветка 3603
1295     Возвращает "er_too_long_tablespace_comment"
1296   Ветка 3604
1296     Возвращает "er_engine_cant_drop_table"
1297   Ветка 3605
1297     Возвращает "er_engine_cant_drop_missing_table"
1298   Ветка 3606
1298     Возвращает "er_tablespace_dup_filename"
1299   Ветка 3607
1299     Возвращает "er_db_drop_rmdir2"
1300   Ветка 3608
1300     Возвращает "er_imp_no_files_matched"
1301   Ветка 3609
1301     Возвращает "er_imp_schema_does_not_exist"
1302   Ветка 3610
1302     Возвращает "er_imp_table_already_exists"
1303   Ветка 3611
1303     Возвращает "er_imp_incompatible_mysqld_version"
1304   Ветка 3612
1304     Возвращает "er_imp_incompatible_dd_version"
1305   Ветка 3613
1305     Возвращает "er_imp_incompatible_sdi_version"
1306   Ветка 3614
1306     Возвращает "er_warn_invalid_hint"
1307   Ветка 3615
1307     Возвращает "er_var_does_not_exist"
1308   Ветка 3616
1308     Возвращает "er_longitude_out_of_range"
1309   Ветка 3617
1309     Возвращает "er_latitude_out_of_range"
1310   Ветка 3618
1310     Возвращает "er_not_implemented_for_geographic_srs"
1311   Ветка 3619
1311     Возвращает "er_illegal_privilege_level"
1312   Ветка 3620
1312     Возвращает "er_no_system_view_access"
1313   Ветка 3621
1313     Возвращает "er_component_filter_flabbergasted"
1314   Ветка 3622
1314     Возвращает "er_part_expr_too_long"
1315   Ветка 3623
1315     Возвращает "er_udf_drop_dynamically_registered"
1316   Ветка 3624
1316     Возвращает "er_unable_to_store_column_statistics"
1317   Ветка 3625
1317     Возвращает "er_unable_to_update_column_statistics"
1318   Ветка 3626
1318     Возвращает "er_unable_to_drop_column_statistics"
1319   Ветка 3627
1319     Возвращает "er_unable_to_build_histogram"
1320   Ветка 3628
1320     Возвращает "er_mandatory_role"
1321   Ветка 3629
1321     Возвращает "er_missing_tablespace_file"
1322   Ветка 3630
1322     Возвращает "er_persist_only_access_denied_error"
1323   Ветка 3631
1323     Возвращает "er_cmd_need_super"
1324   Ветка 3632
1324     Возвращает "er_path_in_datadir"
1325   Ветка 3633
1325     Возвращает "er_clone_ddl_in_progress"
1326   Ветка 3634
1326     Возвращает "er_clone_too_many_concurrent_clones"
1327   Ветка 3635
1327     Возвращает "er_applier_log_event_validation_error"
1328   Ветка 3636
1328     Возвращает "er_cte_max_recursion_depth"
1329   Ветка 3637
1329     Возвращает "er_not_hint_updatable_variable"
1330   Ветка 3638
1330     Возвращает "er_credentials_contradict_to_history"
1331   Ветка 3639
1331     Возвращает "er_warning_password_history_clauses_void"
1332   Ветка 3640
1332     Возвращает "er_client_does_not_support"
1333   Ветка 3641
1333     Возвращает "er_i_s_skipped_tablespace"
1334   Ветка 3642
1334     Возвращает "er_tablespace_engine_mismatch"
1335   Ветка 3643
1335     Возвращает "er_wrong_srid_for_column"
1336   Ветка 3644
1336     Возвращает "er_cannot_alter_srid_due_to_index"
1337   Ветка 3645
1337     Возвращает "er_warn_binlog_partial_updates_disabled"
1338   Ветка 3646
1338     Возвращает "er_warn_binlog_v1_row_events_disabled"
1339   Ветка 3647
1339     Возвращает "er_warn_binlog_partial_updates_suggests_partial_images"
1340   Ветка 3648
1340     Возвращает "er_could_not_apply_json_diff"
1341   Ветка 3649
1341     Возвращает "er_corrupted_json_diff"
1342   Ветка 3650
1342     Возвращает "er_resource_group_exists"
1343   Ветка 3651
1343     Возвращает "er_resource_group_not_exists"
1344   Ветка 3652
1344     Возвращает "er_invalid_vcpu_id"
1345   Ветка 3653
1345     Возвращает "er_invalid_vcpu_range"
1346   Ветка 3654
1346     Возвращает "er_invalid_thread_priority"
1347   Ветка 3655
1347     Возвращает "er_disallowed_operation"
1348   Ветка 3656
1348     Возвращает "er_resource_group_busy"
1349   Ветка 3657
1349     Возвращает "er_resource_group_disabled"
1350   Ветка 3658
1350     Возвращает "er_feature_unsupported"
1351   Ветка 3659
1351     Возвращает "er_attribute_ignored"
1352   Ветка 3660
1352     Возвращает "er_invalid_thread_id"
1353   Ветка 3661
1353     Возвращает "er_resource_group_bind_failed"
1354   Ветка 3662
1354     Возвращает "er_invalid_use_of_force_option"
1355   Ветка 3663
1355     Возвращает "er_group_replication_command_failure"
1356   Ветка 3664
1356     Возвращает "er_sdi_operation_failed"
1357   Ветка 3665
1357     Возвращает "er_missing_json_table_value"
1358   Ветка 3666
1358     Возвращает "er_wrong_json_table_value"
1359   Ветка 3667
1359     Возвращает "er_tf_must_have_alias"
1360   Ветка 3668
1360     Возвращает "er_tf_forbidden_join_type"
1361   Ветка 3669
1361     Возвращает "er_jt_value_out_of_range"
1362   Ветка 3670
1362     Возвращает "er_jt_max_nested_path"
1363   Ветка 3671
1363     Возвращает "er_password_expiration_not_supported_by_auth_method"
1364   Ветка 3672
1364     Возвращает "er_invalid_geojson_crs_not_top_level"
1365   Ветка 3673
1365     Возвращает "er_bad_null_error_not_ignored"
1366   Ветка 3674
1366     Возвращает "warn_useless_spatial_index"
1367   Ветка 3675
1367     Возвращает "er_disk_full_nowait"
1368   Ветка 3676
1368     Возвращает "er_parse_error_in_digest_fn"
1369   Ветка 3677
1369     Возвращает "er_undisclosed_parse_error_in_digest_fn"
1370   Ветка 3678
1370     Возвращает "er_schema_dir_exists"
1371   Ветка 3679
1371     Возвращает "er_schema_dir_missing"
1372   Ветка 3680
1372     Возвращает "er_schema_dir_create_failed"
1373   Ветка 3681
1373     Возвращает "er_schema_dir_unknown"
1374   Ветка 3682
1374     Возвращает "er_only_implemented_for_srid_0_and_4326"
1375   Ветка 3683
1375     Возвращает "er_binlog_expire_log_days_and_secs_used_together"
1376   Ветка 3684
1376     Возвращает "er_regexp_buffer_overflow"
1377   Ветка 3685
1377     Возвращает "er_regexp_illegal_argument"
1378   Ветка 3686
1378     Возвращает "er_regexp_index_outofbounds_error"
1379   Ветка 3687
1379     Возвращает "er_regexp_internal_error"
1380   Ветка 3688
1380     Возвращает "er_regexp_rule_syntax"
1381   Ветка 3689
1381     Возвращает "er_regexp_bad_escape_sequence"
1382   Ветка 3690
1382     Возвращает "er_regexp_unimplemented"
1383   Ветка 3691
1383     Возвращает "er_regexp_mismatched_paren"
1384   Ветка 3692
1384     Возвращает "er_regexp_bad_interval"
1385   Ветка 3693
1385     Возвращает "er_regexp_max_lt_min"
1386   Ветка 3694
1386     Возвращает "er_regexp_invalid_back_ref"
1387   Ветка 3695
1387     Возвращает "er_regexp_look_behind_limit"
1388   Ветка 3696
1388     Возвращает "er_regexp_missing_close_bracket"
1389   Ветка 3697
1389     Возвращает "er_regexp_invalid_range"
1390   Ветка 3698
1390     Возвращает "er_regexp_stack_overflow"
1391   Ветка 3699
1391     Возвращает "er_regexp_time_out"
1392   Ветка 3700
1392     Возвращает "er_regexp_pattern_too_big"
1393   Ветка 3701
1393     Возвращает "er_cant_set_error_log_service"
1394   Ветка 3702
1394     Возвращает "er_empty_pipeline_for_error_log_service"
1395   Ветка 3703
1395     Возвращает "er_component_filter_diagnostics"
1396   Ветка 3704
1396     Возвращает "er_not_implemented_for_cartesian_srs"
1397   Ветка 3705
1397     Возвращает "er_not_implemented_for_projected_srs"
1398   Ветка 3706
1398     Возвращает "er_nonpositive_radius"
1399   Ветка 3707
1399     Возвращает "er_restart_server_failed"
1400   Ветка 3708
1400     Возвращает "er_srs_missing_mandatory_attribute"
1401   Ветка 3709
1401     Возвращает "er_srs_multiple_attribute_definitions"
1402   Ветка 3710
1402     Возвращает "er_srs_name_cant_be_empty_or_whitespace"
1403   Ветка 3711
1403     Возвращает "er_srs_organization_cant_be_empty_or_whitespace"
1404   Ветка 3712
1404     Возвращает "er_srs_id_already_exists"
1405   Ветка 3713
1405     Возвращает "er_warn_srs_id_already_exists"
1406   Ветка 3714
1406     Возвращает "er_cant_modify_srid_0"
1407   Ветка 3715
1407     Возвращает "er_warn_reserved_srid_range"
1408   Ветка 3716
1408     Возвращает "er_cant_modify_srs_used_by_column"
1409   Ветка 3717
1409     Возвращает "er_srs_invalid_character_in_attribute"
1410   Ветка 3718
1410     Возвращает "er_srs_attribute_string_too_long"
1411   Ветка 3719
1411     Возвращает "er_deprecated_utf8_alias"
1412   Ветка 3720
1412     Возвращает "er_deprecated_national"
1413   Ветка 3721
1413     Возвращает "er_invalid_default_utf8mb4_collation"
1414   Ветка 3722
1414     Возвращает "er_unable_to_collect_log_status"
1415   Ветка 3723
1415     Возвращает "er_reserved_tablespace_name"
1416   Ветка 3724
1416     Возвращает "er_unable_to_set_option"
1417   Ветка 3725
1417     Возвращает "er_slave_possibly_diverged_after_ddl"
1418   Ветка 3726
1418     Возвращает "er_srs_not_geographic"
1419   Ветка 3727
1419     Возвращает "er_polygon_too_large"
1420   Ветка 3728
1420     Возвращает "er_spatial_unique_index"
1421   Ветка 3729
1421     Возвращает "er_index_type_not_supported_for_spatial_index"
1422   Ветка 3730
1422     Возвращает "er_fk_cannot_drop_parent"
1423   Ветка 3731
1423     Возвращает "er_geometry_param_longitude_out_of_range"
1424   Ветка 3732
1424     Возвращает "er_geometry_param_latitude_out_of_range"
1425   Ветка 3733
1425     Возвращает "er_fk_cannot_use_virtual_column"
1426   Ветка 3734
1426     Возвращает "er_fk_no_column_parent"
1427   Ветка 3735
1427     Возвращает "er_cant_set_error_suppression_list"
1428   Ветка 3736
1428     Возвращает "er_srs_geogcs_invalid_axes"
1429   Ветка 3737
1429     Возвращает "er_srs_invalid_semi_major_axis"
1430   Ветка 3738
1430     Возвращает "er_srs_invalid_inverse_flattening"
1431   Ветка 3739
1431     Возвращает "er_srs_invalid_angular_unit"
1432   Ветка 3740
1432     Возвращает "er_srs_invalid_prime_meridian"
1433   Ветка 3741
1433     Возвращает "er_transform_source_srs_not_supported"
1434   Ветка 3742
1434     Возвращает "er_transform_target_srs_not_supported"
1435   Ветка 3743
1435     Возвращает "er_transform_source_srs_missing_towgs84"
1436   Ветка 3744
1436     Возвращает "er_transform_target_srs_missing_towgs84"
1437   Ветка 3745
1437     Возвращает "er_temp_table_prevents_switch_session_binlog_format"
1438   Ветка 3746
1438     Возвращает "er_temp_table_prevents_switch_global_binlog_format"
1439   Ветка 3747
1439     Возвращает "er_running_applier_prevents_switch_global_binlog_format"
1440   Ветка 3748
1440     Возвращает "er_client_gtid_unsafe_create_drop_temp_table_in_trx_in_sbr"
1441   Ветка 3750
1441     Возвращает "er_table_without_pk"
1442   Ветка 3751
1442     Возвращает "er_warn_data_truncated_functional_index"
1443   Ветка 3752
1443     Возвращает "er_warn_data_out_of_range_functional_index"
1444   Ветка 3753
1444     Возвращает "er_functional_index_on_json_or_geometry_function"
1445   Ветка 3754
1445     Возвращает "er_functional_index_ref_auto_increment"
1446   Ветка 3755
1446     Возвращает "er_cannot_drop_column_functional_index"
1447   Ветка 3756
1447     Возвращает "er_functional_index_primary_key"
1448   Ветка 3757
1448     Возвращает "er_functional_index_on_lob"
1449   Ветка 3758
1449     Возвращает "er_functional_index_function_is_not_allowed"
1450   Ветка 3759
1450     Возвращает "er_fulltext_functional_index"
1451   Ветка 3760
1451     Возвращает "er_spatial_functional_index"
1452   Ветка 3761
1452     Возвращает "er_wrong_key_column_functional_index"
1453   Ветка 3762
1453     Возвращает "er_functional_index_on_field"
1454   Ветка 3763
1454     Возвращает "er_generated_column_named_function_is_not_allowed"
1455   Ветка 3764
1455     Возвращает "er_generated_column_row_value"
1456   Ветка 3765
1456     Возвращает "er_generated_column_variables"
1457   Ветка 3766
1457     Возвращает "er_dependent_by_default_generated_value"
1458   Ветка 3767
1458     Возвращает "er_default_val_generated_non_prior"
1459   Ветка 3768
1459     Возвращает "er_default_val_generated_ref_auto_inc"
1460   Ветка 3769
1460     Возвращает "er_default_val_generated_function_is_not_allowed"
1461   Ветка 3770
1461     Возвращает "er_default_val_generated_named_function_is_not_allowed"
1462   Ветка 3771
1462     Возвращает "er_default_val_generated_row_value"
1463   Ветка 3772
1463     Возвращает "er_default_val_generated_variables"
1464   Ветка 3773
1464     Возвращает "er_default_as_val_generated"
1465   Ветка 3774
1465     Возвращает "er_unsupported_action_on_default_val_generated"
1466   Ветка 3775
1466     Возвращает "er_gtid_unsafe_alter_add_col_with_default_expression"
1467   Ветка 3776
1467     Возвращает "er_fk_cannot_change_engine"
1468   Ветка 3777
1468     Возвращает "er_warn_deprecated_user_set_expr"
1469   Ветка 3778
1469     Возвращает "er_warn_deprecated_utf8mb3_collation"
1470   Ветка 3779
1470     Возвращает "er_warn_deprecated_nested_comment_syntax"
1471   Ветка 3780
1471     Возвращает "er_fk_incompatible_columns"
1472   Ветка 3781
1472     Возвращает "er_gr_hold_wait_timeout"
1473   Ветка 3782
1473     Возвращает "er_gr_hold_killed"
1474   Ветка 3783
1474     Возвращает "er_gr_hold_member_status_error"
1475   Ветка 3784
1475     Возвращает "er_rpl_encryption_failed_to_fetch_key"
1476   Ветка 3785
1476     Возвращает "er_rpl_encryption_key_not_found"
1477   Ветка 3786
1477     Возвращает "er_rpl_encryption_keyring_invalid_key"
1478   Ветка 3787
1478     Возвращает "er_rpl_encryption_header_error"
1479   Ветка 3788
1479     Возвращает "er_rpl_encryption_failed_to_rotate_logs"
1480   Ветка 3789
1480     Возвращает "er_rpl_encryption_key_exists_unexpected"
1481   Ветка 3790
1481     Возвращает "er_rpl_encryption_failed_to_generate_key"
1482   Ветка 3791
1482     Возвращает "er_rpl_encryption_failed_to_store_key"
1483   Ветка 3792
1483     Возвращает "er_rpl_encryption_failed_to_remove_key"
1484   Ветка 3793
1484     Возвращает "er_rpl_encryption_unable_to_change_option"
1485   Ветка 3794
1485     Возвращает "er_rpl_encryption_master_key_recovery_failed"
1486   Ветка 3795
1486     Возвращает "er_slow_log_mode_ignored_when_not_logging_to_file"
1487   Ветка 3796
1487     Возвращает "er_grp_trx_consistency_not_allowed"
1488   Ветка 3797
1488     Возвращает "er_grp_trx_consistency_before"
1489   Ветка 3798
1489     Возвращает "er_grp_trx_consistency_after_on_trx_begin"
1490   Ветка 3799
1490     Возвращает "er_grp_trx_consistency_begin_not_allowed"
1491   Ветка 3800
1491     Возвращает "er_functional_index_row_value_is_not_allowed"
1492   Ветка 3801
1492     Возвращает "er_rpl_encryption_failed_to_encrypt"
1493   Ветка 3802
1493     Возвращает "er_page_tracking_not_started"
1494   Ветка 3803
1494     Возвращает "er_page_tracking_range_not_tracked"
1495   Ветка 3804
1495     Возвращает "er_page_tracking_cannot_purge"
1496   Ветка 3805
1496     Возвращает "er_rpl_encryption_cannot_rotate_binlog_master_key"
1497   Ветка 3806
1497     Возвращает "er_binlog_master_key_recovery_out_of_combination"
1498   Ветка 3807
1498     Возвращает "er_binlog_master_key_rotation_fail_to_operate_key"
1499   Ветка 3808
1499     Возвращает "er_binlog_master_key_rotation_fail_to_rotate_logs"
1500   Ветка 3809
1500     Возвращает "er_binlog_master_key_rotation_fail_to_reencrypt_log"
1501   Ветка 3810
1501     Возвращает "er_binlog_master_key_rotation_fail_to_cleanup_unused_keys"
1502   Ветка 3811
1502     Возвращает "er_binlog_master_key_rotation_fail_to_cleanup_aux_key"
1503   Ветка 3812
1503     Возвращает "er_non_boolean_expr_for_check_constraint"
1504   Ветка 3813
1504     Возвращает "er_column_check_constraint_references_other_column"
1505   Ветка 3814
1505     Возвращает "er_check_constraint_named_function_is_not_allowed"
1506   Ветка 3815
1506     Возвращает "er_check_constraint_function_is_not_allowed"
1507   Ветка 3816
1507     Возвращает "er_check_constraint_variables"
1508   Ветка 3817
1508     Возвращает "er_check_constraint_row_value"
1509   Ветка 3818
1509     Возвращает "er_check_constraint_refers_auto_increment_column"
1510   Ветка 3819
1510     Возвращает "er_check_constraint_violated"
1511   Ветка 3820
1511     Возвращает "er_check_constraint_refers_unknown_column"
1512   Ветка 3821
1512     Возвращает "er_check_constraint_not_found"
1513   Ветка 3822
1513     Возвращает "er_check_constraint_dup_name"
1514   Ветка 3823
1514     Возвращает "er_check_constraint_clause_using_fk_refer_action_column"
1515   Ветка 3824
1515     Возвращает "warn_unencrypted_table_in_encrypted_db"
1516   Ветка 3825
1516     Возвращает "er_invalid_encryption_request"
1517   Ветка 3826
1517     Возвращает "er_cannot_set_table_encryption"
1518   Ветка 3827
1518     Возвращает "er_cannot_set_database_encryption"
1519   Ветка 3828
1519     Возвращает "er_cannot_set_tablespace_encryption"
1520   Ветка 3829
1520     Возвращает "er_tablespace_cannot_be_encrypted"
1521   Ветка 3830
1521     Возвращает "er_tablespace_cannot_be_decrypted"
1522   Ветка 3831
1522     Возвращает "er_tablespace_type_unknown"
1523   Ветка 3832
1523     Возвращает "er_target_tablespace_unencrypted"
1524   Ветка 3833
1524     Возвращает "er_cannot_use_encryption_clause"
1525   Ветка 3834
1525     Возвращает "er_invalid_multiple_clauses"
1526   Ветка 3835
1526     Возвращает "er_unsupported_use_of_grant_as"
1527   Ветка 3836
1527     Возвращает "er_uknown_auth_id_or_access_denied_for_grant_as"
1528   Ветка 3837
1528     Возвращает "er_dependent_by_functional_index"
1529   Ветка 3838
1529     Возвращает "er_plugin_not_early"
1530   Ветка 3839
1530     Возвращает "er_innodb_redo_log_archive_start_subdir_path"
1531   Ветка 3840
1531     Возвращает "er_innodb_redo_log_archive_start_timeout"
1532   Ветка 3841
1532     Возвращает "er_innodb_redo_log_archive_dirs_invalid"
1533   Ветка 3842
1533     Возвращает "er_innodb_redo_log_archive_label_not_found"
1534   Ветка 3843
1534     Возвращает "er_innodb_redo_log_archive_dir_empty"
1535   Ветка 3844
1535     Возвращает "er_innodb_redo_log_archive_no_such_dir"
1536   Ветка 3845
1536     Возвращает "er_innodb_redo_log_archive_dir_clash"
1537   Ветка 3846
1537     Возвращает "er_innodb_redo_log_archive_dir_permissions"
1538   Ветка 3847
1538     Возвращает "er_innodb_redo_log_archive_file_create"
1539   Ветка 3848
1539     Возвращает "er_innodb_redo_log_archive_active"
1540   Ветка 3849
1540     Возвращает "er_innodb_redo_log_archive_inactive"
1541   Ветка 3850
1541     Возвращает "er_innodb_redo_log_archive_failed"
1542   Ветка 3851
1542     Возвращает "er_innodb_redo_log_archive_session"
1543   Ветка 3852
1543     Возвращает "er_std_regex_error"
1544   Ветка 3853
1544     Возвращает "er_invalid_json_type"
1545   Ветка 3854
1545     Возвращает "er_cannot_convert_string"
1546   Ветка 3855
1546     Возвращает "er_dependent_by_partition_func"
1547   Ветка 3856
1547     Возвращает "er_warn_deprecated_float_auto_increment"
1548   Ветка 3857
1548     Возвращает "er_rpl_cant_stop_slave_while_locked_backup"
1549   Ветка 3858
1549     Возвращает "er_warn_deprecated_float_digits"
1550   Ветка 3859
1550     Возвращает "er_warn_deprecated_float_unsigned"
1551   Ветка 3860
1551     Возвращает "er_warn_deprecated_integer_display_width"
1552   Ветка 3861
1552     Возвращает "er_warn_deprecated_zerofill"
1553   Ветка 3862
1553     Возвращает "er_clone_donor"
1554   Ветка 3863
1554     Возвращает "er_clone_protocol"
1555   Ветка 3864
1555     Возвращает "er_clone_donor_version"
1556   Ветка 3865
1556     Возвращает "er_clone_os"
1557   Ветка 3866
1557     Возвращает "er_clone_platform"
1558   Ветка 3867
1558     Возвращает "er_clone_charset"
1559   Ветка 3868
1559     Возвращает "er_clone_config"
1560   Ветка 3869
1560     Возвращает "er_clone_sys_config"
1561   Ветка 3870
1561     Возвращает "er_clone_plugin_match"
1562   Ветка 3871
1562     Возвращает "er_clone_loopback"
1563   Ветка 3872
1563     Возвращает "er_clone_encryption"
1564   Ветка 3873
1564     Возвращает "er_clone_disk_space"
1565   Ветка 3874
1565     Возвращает "er_clone_in_progress"
1566   Ветка 3875
1566     Возвращает "er_clone_disallowed"
1567   Ветка 3876
1567     Возвращает "er_cannot_grant_roles_to_anonymous_user"
1568   Ветка 3877
1568     Возвращает "er_secondary_engine_plugin"
1569   Ветка 3878
1569     Возвращает "er_second_password_cannot_be_empty"
1570   Ветка 3879
1570     Возвращает "er_db_access_denied"
1571   Ветка 3880
1571     Возвращает "er_da_auth_id_with_system_user_priv_in_mandatory_roles"
1572   Ветка 3881
1572     Возвращает "er_da_rpl_gtid_table_cannot_open"
1573   Ветка 3882
1573     Возвращает "er_geometry_in_unknown_length_unit"
1574   Ветка 3883
1574     Возвращает "er_da_plugin_install_error"
1575   Ветка 3884
1575     Возвращает "er_no_session_temp"
1576   Ветка 3885
1576     Возвращает "er_da_unknown_error_number"
1577   Ветка 3886
1577     Возвращает "er_column_change_size"
1578   Ветка 3887
1578     Возвращает "er_regexp_invalid_capture_group_name"
1579   Ветка 3888
1579     Возвращает "er_da_ssl_library_error"
1580   Ветка 3889
1580     Возвращает "er_secondary_engine"
1581   Ветка 3890
1581     Возвращает "er_secondary_engine_ddl"
1582   Ветка 3891
1582     Возвращает "er_incorrect_current_password"
1583   Ветка 3892
1583     Возвращает "er_missing_current_password"
1584   Ветка 3893
1584     Возвращает "er_current_password_not_required"
1585   Ветка 3894
1585     Возвращает "er_password_cannot_be_retained_on_plugin_change"
1586   Ветка 3895
1586     Возвращает "er_current_password_cannot_be_retained"
1587   Ветка 3896
1587     Возвращает "er_partial_revokes_exist"
1588   Ветка 3897
1588     Возвращает "er_cannot_grant_system_priv_to_mandatory_role"
1589   Ветка 3898
1589     Возвращает "er_xa_replication_filters"
1590   Ветка 3899
1590     Возвращает "er_unsupported_sql_mode"
1591   Ветка 3900
1591     Возвращает "er_regexp_invalid_flag"
1592   Ветка 3901
1592     Возвращает "er_partial_revoke_and_db_grant_both_exists"
1593   Ветка 3902
1593     Возвращает "er_unit_not_found"
1594   Ветка 3903
1594     Возвращает "er_invalid_json_value_for_func_index"
1595   Ветка 3904
1595     Возвращает "er_json_value_out_of_range_for_func_index"
1596   Ветка 3905
1596     Возвращает "er_exceeded_mv_keys_num"
1597   Ветка 3906
1597     Возвращает "er_exceeded_mv_keys_space"
1598   Ветка 3907
1598     Возвращает "er_functional_index_data_is_too_long"
1599   Ветка 3908
1599     Возвращает "er_wrong_mvi_value"
1600   Ветка 3909
1600     Возвращает "er_warn_func_index_not_applicable"
1601   Ветка 3910
1601     Возвращает "er_grp_rpl_udf_error"
1602   Ветка 3911
1602     Возвращает "er_update_gtid_purged_with_gr"
1603   Ветка 3912
1603     Возвращает "er_grouping_on_timestamp_in_dst"
1604   Ветка 3913
1604     Возвращает "er_table_name_causes_too_long_path"
1605   Ветка 3914
1605     Возвращает "er_audit_log_insufficient_privilege"
1606   Ветка 3916
1606     Возвращает "er_da_grp_rpl_started_auto_rejoin"
1607   Ветка 3917
1607     Возвращает "er_sysvar_change_during_query"
1608   Ветка 3918
1608     Возвращает "er_globstat_change_during_query"
1609   Ветка 3919
1609     Возвращает "er_grp_rpl_message_service_init_failure"
1610   Ветка 3920
1610     Возвращает "er_change_master_wrong_compression_algorithm_client"
1611   Ветка 3921
1611     Возвращает "er_change_master_wrong_compression_level_client"
1612   Ветка 3922
1612     Возвращает "er_wrong_compression_algorithm_client"
1613   Ветка 3923
1613     Возвращает "er_wrong_compression_level_client"
1614   Ветка 3924
1614     Возвращает "er_change_master_wrong_compression_algorithm_list_client"
1615   Ветка 3925
1615     Возвращает "er_client_privilege_checks_user_cannot_be_anonymous"
1616   Ветка 3926
1616     Возвращает "er_client_privilege_checks_user_does_not_exist"
1617   Ветка 3927
1617     Возвращает "er_client_privilege_checks_user_corrupt"
1618   Ветка 3928
1618     Возвращает "er_client_privilege_checks_user_needs_rpl_applier_priv"
1619   Ветка 3929
1619     Возвращает "er_warn_da_privilege_not_registered"
1620   Ветка 3930
1620     Возвращает "er_client_keyring_udf_key_invalid"
1621   Ветка 3931
1621     Возвращает "er_client_keyring_udf_key_type_invalid"
1622   Ветка 3932
1622     Возвращает "er_client_keyring_udf_key_too_long"
1623   Ветка 3933
1623     Возвращает "er_client_keyring_udf_key_type_too_long"
1624   Ветка 3934
1624     Возвращает "er_json_schema_validation_error_with_detailed_report"
1625   Ветка 3935
1625     Возвращает "er_da_udf_invalid_charset_specified"
1626   Ветка 3936
1626     Возвращает "er_da_udf_invalid_charset"
1627   Ветка 3937
1627     Возвращает "er_da_udf_invalid_collation"
1628   Ветка 3938
1628     Возвращает "er_da_udf_invalid_extension_argument_type"
1629   Ветка 3939
1629     Возвращает "er_multiple_constraints_with_same_name"
1630   Ветка 3940
1630     Возвращает "er_constraint_not_found"
1631   Ветка 3941
1631     Возвращает "er_alter_constraint_enforcement_not_supported"
1632   Ветка 3942
1632     Возвращает "er_table_value_constructor_must_have_columns"
1633   Ветка 3943
1633     Возвращает "er_table_value_constructor_cannot_have_default"
1634   Ветка 3944
1634     Возвращает "er_client_query_failure_invalid_non_row_format"
1635   Ветка 3945
1635     Возвращает "er_require_row_format_invalid_value"
1636   Ветка 3946
1636     Возвращает "er_failed_to_determine_if_role_is_mandatory"
1637   Ветка 3947
1637     Возвращает "er_failed_to_fetch_mandatory_role_list"
1638   Ветка 3948
1638     Возвращает "er_client_local_files_disabled"
1639   Ветка 3949
1639     Возвращает "er_imp_incompatible_cfg_version"
1640   Ветка 3950
1640     Возвращает "er_da_oom"
1641   Ветка 3951
1641     Возвращает "er_da_udf_invalid_argument_to_set_charset"
1642   Ветка 3952
1642     Возвращает "er_da_udf_invalid_return_type_to_set_charset"
1643   Ветка 3953
1643     Возвращает "er_multiple_into_clauses"
1644   Ветка 3954
1644     Возвращает "er_misplaced_into"
1645   Ветка 3955
1645     Возвращает "er_user_access_denied_for_user_account_blocked_by_password_lock"
1646   Ветка 3956
1646     Возвращает "er_warn_deprecated_year_unsigned"
1647   Ветка 3957
1647     Возвращает "er_clone_network_packet"
1648   Ветка 3958
1648     Возвращает "er_sdi_operation_failed_missing_record"
1649   Ветка 3959
1649     Возвращает "er_dependent_by_check_constraint"
1650   Ветка 3960
1650     Возвращает "er_grp_operation_not_allowed_gr_must_stop"
1651   Ветка 3961
1651     Возвращает "er_warn_deprecated_json_table_on_error_on_empty"
1652   Ветка 3962
1652     Возвращает "er_warn_deprecated_inner_into"
1653   Ветка 3963
1653     Возвращает "er_warn_deprecated_values_function_always_null"
1654   Ветка 3964
1654     Возвращает "er_warn_deprecated_sql_calc_found_rows"
1655   Ветка 3965
1655     Возвращает "er_warn_deprecated_found_rows"
1656   Ветка 3966
1656     Возвращает "er_missing_json_value"
1657   Ветка 3967
1657     Возвращает "er_multiple_json_values"
1658   Ветка 3968
1658     Возвращает "er_hostname_too_long"
1659   Ветка 3969
1659     Возвращает "er_warn_client_deprecated_partition_prefix_key"
1660   Ветка 3970
1660     Возвращает "er_group_replication_user_empty_msg"
1661   Ветка 3971
1661     Возвращает "er_group_replication_user_mandatory_msg"
1662   Ветка 3972
1662     Возвращает "er_group_replication_password_length"
1663   Ветка 3973
1663     Возвращает "er_subquery_transform_rejected"
1664   Ветка 3974
1664     Возвращает "er_da_grp_rpl_recovery_endpoint_format"
1665   Ветка 3975
1665     Возвращает "er_da_grp_rpl_recovery_endpoint_invalid"
1666   Ветка 3976
1666     Возвращает "er_wrong_value_for_var_plus_actionable_part"
1667   Ветка 3977
1667     Возвращает "er_statement_not_allowed_after_start_transaction"
1668   Ветка 3978
1668     Возвращает "er_foreign_key_with_atomic_create_select"
1669   Ветка 3979
1669     Возвращает "er_not_allowed_with_start_transaction"
1670   Ветка 3980
1670     Возвращает "er_invalid_json_attribute"
1671   Ветка 3981
1671     Возвращает "er_engine_attribute_not_supported"
1672   Ветка 3982
1672     Возвращает "er_invalid_user_attribute_json"
1673   Ветка 3983
1673     Возвращает "er_innodb_redo_disabled"
1674   Ветка 3984
1674     Возвращает "er_innodb_redo_archiving_enabled"
1675   Ветка 3985
1675     Возвращает "er_mdl_out_of_resources"
1676   Ветка 3986
1676     Возвращает "er_implicit_comparison_for_json"
1677   Ветка 3987
1677     Возвращает "er_function_does_not_support_character_set"
1678   Ветка 3988
1678     Возвращает "er_impossible_string_conversion"
1679   Ветка 3989
1679     Возвращает "er_schema_read_only"
1680   Ветка 3990
1680     Возвращает "er_rpl_async_reconnect_gtid_mode_off"
1681   Ветка 3991
1681     Возвращает "er_rpl_async_reconnect_auto_position_off"
1682   Ветка 3992
1682     Возвращает "er_disable_gtid_mode_requires_async_reconnect_off"
1683   Ветка 3993
1683     Возвращает "er_disable_auto_position_requires_async_reconnect_off"
1684   Ветка 3994
1684     Возвращает "er_invalid_parameter_use"
1685   Ветка 3995
1685     Возвращает "er_character_set_mismatch"
1686   Ветка 3996
1686     Возвращает "er_warn_var_value_change_not_supported"
1687   Ветка 3997
1687     Возвращает "er_invalid_time_zone_interval"
1688   Ветка 3998
1688     Возвращает "er_invalid_cast"
1689   Ветка 3999
1689     Возвращает "er_hypergraph_not_supported_yet"
1690   Ветка 4000
1690     Возвращает "er_warn_hypergraph_experimental"
1691   Ветка 4001
1691     Возвращает "er_da_no_error_log_parser_configured"
1692   Ветка 4002
1692     Возвращает "er_da_error_log_table_disabled"
1693   Ветка 4003
1693     Возвращает "er_da_error_log_multiple_filters"
1694   Ветка 4004
1694     Возвращает "er_da_cant_open_error_log"
1695   Ветка 4005
1695     Возвращает "er_user_referenced_as_definer"
1696   Ветка 4006
1696     Возвращает "er_cannot_user_referenced_as_definer"
1697   Ветка 4007
1697     Возвращает "er_regex_number_too_big"
1698   Ветка 4008
1698     Возвращает "er_spvar_noninteger_type"
1699   Ветка 4009
1699     Возвращает "warn_unsupported_acl_tables_read"
1700   Ветка 4010
1700     Возвращает "er_binlog_unsafe_acl_table_read_in_dml_ddl"
1701   Ветка 4011
1701     Возвращает "er_stop_replica_monitor_io_thread_timeout"
1702   Ветка 4012
1702     Возвращает "er_starting_replica_monitor_io_thread"
1703   Ветка 4013
1703     Возвращает "er_cant_use_anonymous_to_gtid_with_gtid_mode_not_on"
1704   Ветка 4014
1704     Возвращает "er_cant_combine_anonymous_to_gtid_and_autoposition"
1705   Ветка 4015
1705     Возвращает "er_assign_gtids_to_anonymous_transactions_requires_gtid_mode_on"
1706   Ветка 4016
1706     Возвращает "er_sql_slave_skip_counter_used_with_gtid_mode_on"
1707   Ветка 4017
1707     Возвращает "er_using_assign_gtids_to_anonymous_transactions_as_local_or_uuid"
1708   Ветка 4018
1708     Возвращает "er_cant_set_anonymous_to_gtid_and_wait_until_sql_thd_after_gtids"
1709   Ветка 4019
1709     Возвращает "er_cant_set_sql_after_or_before_gtids_with_anonymous_to_gtid"
1710   Ветка 4020
1710     Возвращает "er_anonymous_to_gtid_uuid_same_as_group_name"
1711   Ветка 4021
1711     Возвращает "er_cant_use_same_uuid_as_group_name"
1712   Ветка 4022
1712     Возвращает "er_grp_rpl_recovery_channel_still_running"
1713   Ветка 4023
1713     Возвращает "er_innodb_invalid_autoextend_size_value"
1714   Ветка 4024
1714     Возвращает "er_innodb_incompatible_with_tablespace"
1715   Ветка 4025
1715     Возвращает "er_innodb_autoextend_size_out_of_range"
1716   Ветка 4026
1716     Возвращает "er_cannot_use_autoextend_size_clause"
1717   Ветка 4027
1717     Возвращает "er_role_granted_to_itself"
1718   Ветка 4028
1718     Возвращает "er_table_must_have_a_visible_column"
1719   Ветка 4029
1719     Возвращает "er_innodb_compression_failure"
1720   Ветка 4030
1720     Возвращает "er_warn_async_conn_failover_network_namespace"
1721   Ветка 4031
1721     Возвращает "er_client_interaction_timeout"
1722   Ветка 4032
1722     Возвращает "er_invalid_cast_to_geometry"
1723   Ветка 4033
1723     Возвращает "er_invalid_cast_polygon_ring_direction"
1724   Ветка 4034
1724     Возвращает "er_gis_different_srids_aggregation"
1725   Ветка 4035
1725     Возвращает "er_reload_keyring_failure"
1726   Ветка 4036
1726     Возвращает "er_sdi_get_keys_invalid_tablespace"
1727   Ветка 4037
1727     Возвращает "er_change_rpl_src_wrong_compression_algorithm_size"
1728   Ветка 4039
1728     Возвращает "er_cant_use_same_uuid_as_view_change_uuid"
1729   Ветка 4040
1729     Возвращает "er_anonymous_to_gtid_uuid_same_as_view_change_uuid"
1730   Ветка 4041
1730     Возвращает "er_grp_rpl_view_change_uuid_fail_get_variable"
1731   Ветка 4042
1731     Возвращает "er_warn_aduit_log_max_size_and_prune_seconds"
1732   Ветка 4043
1732     Возвращает "er_warn_aduit_log_max_size_close_to_rotate_on_size"
1733   Ветка 4044
1733     Возвращает "er_kerberos_create_user"
1734   Ветка 4045
1734     Возвращает "er_install_plugin_conflict_client"
1735   Ветка 4046
1735     Возвращает "er_da_error_log_component_flush_failed"
1736   Ветка 4047
1736     Возвращает "er_warn_sql_after_mts_gaps_gap_not_calculated"
1737   Ветка 4048
1737     Возвращает "er_invalid_assignment_target"
1738   Ветка 4049
1738     Возвращает "er_operation_not_allowed_on_gr_secondary"
1739   Ветка 4050
1739     Возвращает "er_grp_rpl_failover_channel_status_propagation"
1740   Ветка 4051
1740     Возвращает "er_warn_audit_log_format_unix_timestamp_only_when_json"
1741   Ветка 4052
1741     Возвращает "er_invalid_mfa_plugin_specified"
1742   Ветка 4053
1742     Возвращает "er_identified_by_unsupported"
1743   Ветка 4054
1743     Возвращает "er_invalid_plugin_for_registration"
1744   Ветка 4055
1744     Возвращает "er_plugin_requires_registration"
1745   Ветка 4056
1745     Возвращает "er_mfa_method_exists"
1746   Ветка 4057
1746     Возвращает "er_mfa_method_not_exists"
1747   Ветка 4058
1747     Возвращает "er_authentication_policy_mismatch"
1748   Ветка 4059
1748     Возвращает "er_plugin_registration_done"
1749   Ветка 4060
1749     Возвращает "er_invalid_user_for_registration"
1750   Ветка 4061
1750     Возвращает "er_user_registration_failed"
1751   Ветка 4062
1751     Возвращает "er_mfa_methods_invalid_order"
1752   Ветка 4063
1752     Возвращает "er_mfa_methods_identical"
1753   Ветка 4064
1753     Возвращает "er_invalid_mfa_operations_for_passwordless_user"
1754   Ветка 4065
1754     Возвращает "er_change_replication_source_no_options_for_gtid_only"
1755   Ветка 4066
1755     Возвращает "er_change_rep_source_cant_disable_req_row_format_with_gtid_only"
1756   Ветка 4067
1756     Возвращает "er_change_rep_source_cant_disable_auto_position_with_gtid_only"
1757   Ветка 4068
1757     Возвращает "er_change_rep_source_cant_disable_gtid_only_without_positions"
1758   Ветка 4069
1758     Возвращает "er_change_rep_source_cant_disable_auto_pos_without_positions"
1759   Ветка 4070
1759     Возвращает "er_change_rep_source_gr_channel_with_gtid_mode_not_on"
1760   Ветка 4071
1760     Возвращает "er_cant_use_gtid_only_with_gtid_mode_not_on"
1761   Ветка 4072
1761     Возвращает "er_warn_c_disable_gtid_only_with_source_auto_pos_invalid_pos"
1762   Ветка 4073
1762     Возвращает "er_da_ssl_fips_mode_error"
1763   Ветка 4074
1763     Возвращает "er_value_out_of_range"
1764   Ветка 4075
1764     Возвращает "er_fulltext_with_rollup"
1765   Ветка 4076
1765     Возвращает "er_regexp_missing_resource"
1766   Ветка 4077
1766     Возвращает "er_warn_regexp_using_default"
1767   Ветка 4078
1767     Возвращает "er_regexp_missing_file"
1768   Ветка 4079
1768     Возвращает "er_warn_deprecated_collation"
1769   Ветка 4080
1769     Возвращает "er_concurrent_procedure_usage"
1770   Ветка 4081
1770     Возвращает "er_da_global_conn_limit"
1771   Ветка 4082
1771     Возвращает "er_da_conn_limit"
1772   Ветка 4083
1772     Возвращает "er_alter_operation_not_supported_reason_column_type_instant"
1773   Ветка 4084
1773     Возвращает "er_warn_sf_udf_name_collision"
1774   Ветка 4085
1774     Возвращает "er_cannot_purge_binlog_with_backup_lock"
1775   Ветка 4086
1775     Возвращает "er_too_many_windows"
1776   Ветка 4087
1776     Возвращает "er_mysqlbackup_client_msg"
1777   Ветка 4088
1777     Возвращает "er_comment_contains_invalid_string"
1778   Ветка 4089
1778     Возвращает "er_definition_contains_invalid_string"
1779   Ветка 4090
1779     Возвращает "er_cant_execute_command_with_assigned_gtid_next"
1780   Ветка 4091
1780     Возвращает "er_xa_temp_table"
1781   Ветка 4092
1781     Возвращает "er_innodb_max_row_version"
1782   Ветка 4094
1782     Возвращает "er_operation_not_allowed_while_primary_change_is_running"
1783   Ветка 4095
1783     Возвращает "er_warn_deprecated_datetime_delimiter"
1784   Ветка 4096
1784     Возвращает "er_warn_deprecated_superfluous_delimiter"
1785   Ветка 4097
1785     Возвращает "er_cannot_persist_sensitive_variables"
1786   Ветка 4098
1786     Возвращает "er_warn_cannot_securely_persist_sensitive_variables"
1787   Ветка 4099
1787     Возвращает "er_warn_trg_already_exists"
1788   Ветка 4100
1788     Возвращает "er_if_not_exists_unsupported_trg_exists_on_different_table"
1789   Ветка 4101
1789     Возвращает "er_if_not_exists_unsupported_udf_native_fct_name_collision"
1790   Ветка 4102
1790     Возвращает "er_set_password_auth_plugin_error"
1791   Ветка 4105
1791     Возвращает "er_srs_invalid_latitude_of_origin"
1792   Ветка 4106
1792     Возвращает "er_srs_invalid_longitude_of_origin"
1793   Ветка 4107
1793     Возвращает "er_srs_unused_proj_parameter_present"
1794   Ветка 4108
1794     Возвращает "er_gipk_column_exists"
1795   Ветка 4109
1795     Возвращает "er_gipk_failed_autoinc_column_exists"
1796   Ветка 4110
1796     Возвращает "er_gipk_column_alter_not_allowed"
1797   Ветка 4111
1797     Возвращает "er_drop_pk_column_to_drop_gipk"
1798   Ветка 4112
1798     Возвращает "er_create_select_with_gipk_disallowed_in_sbr"
1799   Ветка 4113
1799     Возвращает "er_da_expire_logs_days_ignored"
1800   Ветка 4114
1800     Возвращает "er_cte_recursive_not_union"
1801   Ветка 4115
1801     Возвращает "er_command_backend_failed_to_fetch_security_ctx"
1802   Ветка 4116
1802     Возвращает "er_command_service_backend_failed"
1803   Ветка 4117
1803     Возвращает "er_client_file_privilege_for_replication_checks"
1804   Ветка 4118
1804     Возвращает "er_group_replication_force_members_command_failure"
1805   Ветка 4119
1805     Возвращает "er_warn_deprecated_ident"
1806   Ветка 4120
1806     Возвращает "er_intersect_all_max_duplicates_exceeded"
1807   Ветка 4121
1807     Возвращает "er_tp_query_thrs_per_grp_exceeds_txn_thr_limit"
1808   Ветка 4122
1808     Возвращает "er_bad_timestamp_format"
1809   Ветка 4123
1809     Возвращает "er_shape_pridiction_udf"
1810   Ветка 4124
1810     Возвращает "er_srs_invalid_height"
1811   Ветка 4125
1811     Возвращает "er_srs_invalid_scaling"
1812   Ветка 4126
1812     Возвращает "er_srs_invalid_zone_width"
1813   Ветка 4127
1813     Возвращает "er_srs_invalid_latitude_polar_stere_var_a"
1814   Ветка 4128
1814     Возвращает "er_warn_deprecated_client_no_schema_option"
1815   Ветка 4129
1815     Возвращает "er_table_not_empty"
1816   Ветка 4130
1816     Возвращает "er_table_no_primary_key"
1817   Ветка 4131
1817     Возвращает "er_table_in_shared_tablespace"
1818   Ветка 4132
1818     Возвращает "er_index_other_than_pk"
1819   Ветка 4133
1819     Возвращает "er_load_bulk_data_unsorted"
1820   Ветка 4134
1820     Возвращает "er_bulk_executor_error"
1821   Ветка 4135
1821     Возвращает "er_bulk_reader_libcurl_init_failed"
1822   Ветка 4136
1822     Возвращает "er_bulk_reader_libcurl_error"
1823   Ветка 4137
1823     Возвращает "er_bulk_reader_server_error"
1824   Ветка 4138
1824     Возвращает "er_bulk_reader_communication_error"
1825   Ветка 4139
1825     Возвращает "er_bulk_load_data_failed"
1826   Ветка 4140
1826     Возвращает "er_bulk_loader_column_too_big_for_leftover_buffer"
1827   Ветка 4141
1827     Возвращает "er_bulk_loader_component_error"
1828   Ветка 4142
1828     Возвращает "er_bulk_loader_file_contains_less_lines_than_ignore_clause"
1829   Ветка 4143
1829     Возвращает "er_bulk_parser_missing_enclosed_by"
1830   Ветка 4144
1830     Возвращает "er_bulk_parser_row_buffer_max_total_cols_exceeded"
1831   Ветка 4145
1831     Возвращает "er_bulk_parser_copy_buffer_size_exceeded"
1832   Ветка 4146
1832     Возвращает "er_bulk_parser_unexpected_end_of_input"
1833   Ветка 4147
1833     Возвращает "er_bulk_parser_unexpected_row_terminator"
1834   Ветка 4148
1834     Возвращает "er_bulk_parser_unexpected_char_after_ending_enclosed_by"
1835   Ветка 4149
1835     Возвращает "er_bulk_parser_unexpected_char_after_null_escape"
1836   Ветка 4150
1836     Возвращает "er_bulk_parser_unexpected_char_after_column_terminator"
1837   Ветка 4151
1837     Возвращает "er_bulk_parser_incomplete_escape_sequence"
1838   Ветка 4152
1838     Возвращает "er_load_bulk_data_failed"
1839   Ветка 4153
1839     Возвращает "er_load_bulk_data_wrong_value_for_field"
1840   Ветка 4154
1840     Возвращает "er_load_bulk_data_warn_null_to_notnull"
1841   Ветка 4155
1841     Возвращает "er_require_table_primary_key_check_generate_with_gr"
1842   Ветка 4156
1842     Возвращает "er_cant_change_sys_var_in_read_only_mode"
1843   Ветка 4157
1843     Возвращает "er_innodb_instant_add_drop_not_supported_max_size"
1844   Ветка 4158
1844     Возвращает "er_innodb_instant_add_not_supported_max_fields"
1845   Ветка 4159
1845     Возвращает "er_cant_set_persisted"
1846   Ветка 4160
1846     Возвращает "er_install_component_set_null_value"
1847   Ветка 4161
1847     Возвращает "er_install_component_set_unused_value"
1848   Ветка 4162
1848     Возвращает "er_warn_deprecated_user_defined_collations"
1849   Ветка 4163
1849     Возвращает "er_user_lock_overlong_name"
1850   Ветка 4164
1850     Возвращает "er_warn_no_space_version_comment"
1851   Ветка 4165
1851     Возвращает "er_validate_password_insufficient_changed_characters"
1852   Ветка 4166
1852     Возвращает "er_warn_deprecated_with_note"
1854   Ветка default
1854     Возвращает "<unknown MySQL-specific server error>"
```

<a id="sym-1705260"></a>

## boost::mysql::detail::mariadb_error_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/error/server_error_to_string.ipp, строка 1858 · function

```
const char * boost::mysql::detail::mariadb_error_to_string(int v)
```

Границы Ctags · строки 1858–2212

```
1860 Выбор ветви — switch (v)
1862   Ветка 1076
1862     Возвращает "er_binlog_cant_delete_gtid_domain"
1863   Ветка 1120
1863     Возвращает "er_wrong_outer_join"
1864   Ветка 1150
1864     Возвращает "er_delayed_cant_change_lock"
1865   Ветка 1151
1865     Возвращает "er_too_many_delayed_threads"
1866   Ветка 1165
1866     Возвращает "er_delayed_insert_table_locked"
1867   Ветка 1176
1867     Возвращает "er_key_does_not_exists"
1868   Ветка 1349
1868     Возвращает "er_view_select_derived"
1869   Ветка 1487
1869     Возвращает "er_not_constant_expression"
1870   Ветка 1506
1870     Возвращает "er_feature_not_supported_with_partitioning"
1871   Ветка 1593
1871     Возвращает "er_slave_fatal_error"
1872   Ветка 1611
1872     Возвращает "er_load_data_invalid_column"
1873   Ветка 1669
1873     Возвращает "er_binlog_unsafe_insert_delayed"
1874   Ветка 1726
1874     Возвращает "er_vers_not_allowed"
1875   Ветка 1742
1875     Возвращает "er_value_too_long"
1876   Ветка 1768
1876     Возвращает "er_cant_change_gtid_next_in_transaction_when_gtid_next_list_is_null"
1877   Ветка 1777
1877     Возвращает "er_auto_position_requires_gtid_mode_on"
1878   Ветка 1779
1878     Возвращает "er_gtid_mode_2_or_3_requires_enforce_gtid_consistency_on"
1879   Ветка 1784
1879     Возвращает "er_found_gtid_event_when_gtid_mode_is_off"
1880   Ветка 1826
1880     Возвращает "er_dup_constraint_name"
1881   Ветка 1834
1881     Возвращает "er_fk_cannot_delete_parent"
1882   Ветка 1837
1882     Возвращает "er_gtid_next_type_undefined_group"
1883   Ветка 1852
1883     Возвращает "er_alter_operation_not_supported_reason_ignore"
1884   Ветка 1901
1884     Возвращает "er_generated_column_function_is_not_allowed"
1885   Ветка 1903
1885     Возвращает "er_primary_key_based_on_generated_column"
1886   Ветка 1904
1886     Возвращает "er_key_based_on_generated_virtual_column"
1887   Ветка 1905
1887     Возвращает "er_wrong_fk_option_for_generated_column"
1888   Ветка 1906
1888     Возвращает "er_warning_non_default_value_for_generated_column"
1889   Ветка 1907
1889     Возвращает "er_unsupported_action_on_generated_column"
1890   Ветка 1910
1890     Возвращает "er_unsupported_engine_for_generated_columns"
1891   Ветка 1911
1891     Возвращает "er_unknown_option"
1892   Ветка 1912
1892     Возвращает "er_bad_option_value"
1893   Ветка 1916
1893     Возвращает "er_data_overflow"
1894   Ветка 1917
1894     Возвращает "er_data_truncated"
1895   Ветка 1918
1895     Возвращает "er_bad_data"
1896   Ветка 1919
1896     Возвращает "er_dyn_col_wrong_format"
1897   Ветка 1920
1897     Возвращает "er_dyn_col_implementation_limit"
1898   Ветка 1921
1898     Возвращает "er_dyn_col_data"
1899   Ветка 1922
1899     Возвращает "er_dyn_col_wrong_charset"
1900   Ветка 1923
1900     Возвращает "er_illegal_subquery_optimizer_switches"
1901   Ветка 1924
1901     Возвращает "er_query_cache_is_disabled"
1902   Ветка 1925
1902     Возвращает "er_query_cache_is_globaly_disabled"
1903   Ветка 1926
1903     Возвращает "er_view_orderby_ignored"
1904   Ветка 1927
1904     Возвращает "er_connection_killed"
1905   Ветка 1929
1905     Возвращает "er_inside_transaction_prevents_switch_skip_replication"
1906   Ветка 1930
1906     Возвращает "er_stored_function_prevents_switch_skip_replication"
1907   Ветка 1931
1907     Возвращает "er_query_exceeded_rows_examined_limit"
1908   Ветка 1932
1908     Возвращает "er_no_such_table_in_engine"
1909   Ветка 1933
1909     Возвращает "er_target_not_explainable"
1910   Ветка 1934
1910     Возвращает "er_connection_already_exists"
1911   Ветка 1935
1911     Возвращает "er_master_log_prefix"
1912   Ветка 1936
1912     Возвращает "er_cant_start_stop_slave"
1913   Ветка 1937
1913     Возвращает "er_slave_started"
1914   Ветка 1938
1914     Возвращает "er_slave_stopped"
1915   Ветка 1939
1915     Возвращает "er_sql_discover_error"
1916   Ветка 1940
1916     Возвращает "er_failed_gtid_state_init"
1917   Ветка 1941
1917     Возвращает "er_incorrect_gtid_state"
1918   Ветка 1942
1918     Возвращает "er_cannot_update_gtid_state"
1919   Ветка 1943
1919     Возвращает "er_duplicate_gtid_domain"
1920   Ветка 1944
1920     Возвращает "er_gtid_open_table_failed"
1921   Ветка 1945
1921     Возвращает "er_gtid_position_not_found_in_binlog"
1922   Ветка 1946
1922     Возвращает "er_cannot_load_slave_gtid_state"
1923   Ветка 1947
1923     Возвращает "er_master_gtid_pos_conflicts_with_binlog"
1924   Ветка 1948
1924     Возвращает "er_master_gtid_pos_missing_domain"
1925   Ветка 1949
1925     Возвращает "er_until_requires_using_gtid"
1926   Ветка 1950
1926     Возвращает "er_gtid_strict_out_of_order"
1927   Ветка 1951
1927     Возвращает "er_gtid_start_from_binlog_hole"
1928   Ветка 1952
1928     Возвращает "er_slave_unexpected_master_switch"
1929   Ветка 1953
1929     Возвращает "er_inside_transaction_prevents_switch_gtid_domain_id_seq_no"
1930   Ветка 1954
1930     Возвращает "er_stored_function_prevents_switch_gtid_domain_id_seq_no"
1931   Ветка 1955
1931     Возвращает "er_gtid_position_not_found_in_binlog2"
1932   Ветка 1956
1932     Возвращает "er_binlog_must_be_empty"
1933   Ветка 1957
1933     Возвращает "er_no_such_query"
1934   Ветка 1958
1934     Возвращает "er_bad_base64_data"
1935   Ветка 1959
1935     Возвращает "er_invalid_role"
1936   Ветка 1960
1936     Возвращает "er_invalid_current_user"
1937   Ветка 1961
1937     Возвращает "er_cannot_grant_role"
1938   Ветка 1962
1938     Возвращает "er_cannot_revoke_role"
1939   Ветка 1963
1939     Возвращает "er_change_slave_parallel_threads_active"
1940   Ветка 1964
1940     Возвращает "er_prior_commit_failed"
1941   Ветка 1965
1941     Возвращает "er_it_is_a_view"
1942   Ветка 1966
1942     Возвращает "er_slave_skip_not_in_gtid"
1943   Ветка 1967
1943     Возвращает "er_table_definition_too_big"
1944   Ветка 1968
1944     Возвращает "er_plugin_installed"
1945   Ветка 1969
1945     Возвращает "er_statement_timeout"
1946   Ветка 1970
1946     Возвращает "er_subqueries_not_supported"
1947   Ветка 1971
1947     Возвращает "er_set_statement_not_supported"
1948   Ветка 1973
1948     Возвращает "er_user_create_exists"
1949   Ветка 1974
1949     Возвращает "er_user_drop_exists"
1950   Ветка 1975
1950     Возвращает "er_role_create_exists"
1951   Ветка 1976
1951     Возвращает "er_role_drop_exists"
1952   Ветка 1977
1952     Возвращает "er_cannot_convert_character"
1953   Ветка 1978
1953     Возвращает "er_invalid_default_value_for_field"
1954   Ветка 1979
1954     Возвращает "er_kill_query_denied_error"
1955   Ветка 1980
1955     Возвращает "er_no_eis_for_field"
1956   Ветка 1981
1956     Возвращает "er_warn_aggfunc_dependence"
1957   Ветка 1982
1957     Возвращает "warn_innodb_partition_option_ignored"
1958   Ветка 3000
1958     Возвращает "er_file_corrupt"
1959   Ветка 3001
1959     Возвращает "er_error_on_master"
1960   Ветка 3002
1960     Возвращает "er_inconsistent_error"
1961   Ветка 3003
1961     Возвращает "er_storage_engine_not_loaded"
1962   Ветка 3004
1962     Возвращает "er_get_stacked_da_without_active_handler"
1963   Ветка 3005
1963     Возвращает "er_warn_legacy_syntax_converted"
1964   Ветка 3006
1964     Возвращает "er_binlog_unsafe_fulltext_plugin"
1965   Ветка 3007
1965     Возвращает "er_cannot_discard_temporary_table"
1966   Ветка 3008
1966     Возвращает "er_fk_depth_exceeded"
1967   Ветка 3009
1967     Возвращает "er_col_count_doesnt_match_please_update_v2"
1968   Ветка 3010
1968     Возвращает "er_warn_trigger_doesnt_have_created"
1969   Ветка 3011
1969     Возвращает "er_referenced_trg_does_not_exist_mysql"
1970   Ветка 3012
1970     Возвращает "er_explain_not_supported"
1971   Ветка 3013
1971     Возвращает "er_invalid_field_size"
1972   Ветка 3014
1972     Возвращает "er_missing_ha_create_option"
1973   Ветка 3015
1973     Возвращает "er_engine_out_of_memory"
1974   Ветка 3016
1974     Возвращает "er_password_expire_anonymous_user"
1975   Ветка 3017
1975     Возвращает "er_slave_sql_thread_must_stop"
1976   Ветка 3018
1976     Возвращает "er_no_ft_materialized_subquery"
1977   Ветка 3019
1977     Возвращает "er_innodb_undo_log_full"
1978   Ветка 3020
1978     Возвращает "er_invalid_argument_for_logarithm"
1979   Ветка 3021
1979     Возвращает "er_slave_channel_io_thread_must_stop"
1980   Ветка 3022
1980     Возвращает "er_warn_open_temp_tables_must_be_zero"
1981   Ветка 3023
1981     Возвращает "er_warn_only_master_log_file_no_pos"
1982   Ветка 3024
1982     Возвращает "er_query_timeout"
1983   Ветка 3025
1983     Возвращает "er_non_ro_select_disable_timer"
1984   Ветка 3026
1984     Возвращает "er_dup_list_entry"
1985   Ветка 3027
1985     Возвращает "er_sql_mode_no_effect"
1986   Ветка 3028
1986     Возвращает "er_aggregate_order_for_union"
1987   Ветка 3029
1987     Возвращает "er_aggregate_order_non_agg_query"
1988   Ветка 3030
1988     Возвращает "er_slave_worker_stopped_previous_thd_error"
1989   Ветка 3031
1989     Возвращает "er_dont_support_slave_preserve_commit_order"
1990   Ветка 3032
1990     Возвращает "er_server_offline_mode"
1991   Ветка 3033
1991     Возвращает "er_gis_different_srids"
1992   Ветка 3034
1992     Возвращает "er_gis_unsupported_argument"
1993   Ветка 3035
1993     Возвращает "er_gis_unknown_error"
1994   Ветка 3036
1994     Возвращает "er_gis_unknown_exception"
1995   Ветка 3037
1995     Возвращает "er_gis_invalid_data"
1996   Ветка 3038
1996     Возвращает "er_boost_geometry_empty_input_exception"
1997   Ветка 3039
1997     Возвращает "er_boost_geometry_centroid_exception"
1998   Ветка 3040
1998     Возвращает "er_boost_geometry_overlay_invalid_input_exception"
1999   Ветка 3041
1999     Возвращает "er_boost_geometry_turn_info_exception"
2000   Ветка 3042
2000     Возвращает "er_boost_geometry_self_intersection_point_exception"
2001   Ветка 3043
2001     Возвращает "er_boost_geometry_unknown_exception"
2002   Ветка 3044
2002     Возвращает "er_std_bad_alloc_error"
2003   Ветка 3045
2003     Возвращает "er_std_domain_error"
2004   Ветка 3046
2004     Возвращает "er_std_length_error"
2005   Ветка 3047
2005     Возвращает "er_std_invalid_argument"
2006   Ветка 3048
2006     Возвращает "er_std_out_of_range_error"
2007   Ветка 3049
2007     Возвращает "er_std_overflow_error"
2008   Ветка 3050
2008     Возвращает "er_std_range_error"
2009   Ветка 3051
2009     Возвращает "er_std_underflow_error"
2010   Ветка 3052
2010     Возвращает "er_std_logic_error"
2011   Ветка 3053
2011     Возвращает "er_std_runtime_error"
2012   Ветка 3054
2012     Возвращает "er_std_unknown_exception"
2013   Ветка 3055
2013     Возвращает "er_gis_data_wrong_endianess"
2014   Ветка 3056
2014     Возвращает "er_change_master_password_length"
2015   Ветка 3057
2015     Возвращает "er_user_lock_wrong_name"
2016   Ветка 3058
2016     Возвращает "er_user_lock_deadlock"
2017   Ветка 3059
2017     Возвращает "er_replace_inaccessible_rows"
2018   Ветка 3060
2018     Возвращает "er_alter_operation_not_supported_reason_gis"
2019   Ветка 4002
2019     Возвращает "er_with_col_wrong_list"
2020   Ветка 4003
2020     Возвращает "er_too_many_definitions_in_with_clause"
2021   Ветка 4004
2021     Возвращает "er_dup_query_name"
2022   Ветка 4005
2022     Возвращает "er_recursive_without_anchors"
2023   Ветка 4006
2023     Возвращает "er_unacceptable_mutual_recursion"
2024   Ветка 4007
2024     Возвращает "er_ref_to_recursive_with_table_in_derived"
2025   Ветка 4008
2025     Возвращает "er_not_standard_compliant_recursive"
2026   Ветка 4009
2026     Возвращает "er_wrong_window_spec_name"
2027   Ветка 4010
2027     Возвращает "er_dup_window_name"
2028   Ветка 4011
2028     Возвращает "er_partition_list_in_referencing_window_spec"
2029   Ветка 4012
2029     Возвращает "er_order_list_in_referencing_window_spec"
2030   Ветка 4013
2030     Возвращает "er_window_frame_in_referenced_window_spec"
2031   Ветка 4014
2031     Возвращает "er_bad_combination_of_window_frame_bound_specs"
2032   Ветка 4015
2032     Возвращает "er_wrong_placement_of_window_function"
2033   Ветка 4016
2033     Возвращает "er_window_function_in_window_spec"
2034   Ветка 4017
2034     Возвращает "er_not_allowed_window_frame"
2035   Ветка 4018
2035     Возвращает "er_no_order_list_in_window_spec"
2036   Ветка 4019
2036     Возвращает "er_range_frame_needs_simple_orderby"
2037   Ветка 4020
2037     Возвращает "er_wrong_type_for_rows_frame"
2038   Ветка 4021
2038     Возвращает "er_wrong_type_for_range_frame"
2039   Ветка 4022
2039     Возвращает "er_frame_exclusion_not_supported"
2040   Ветка 4023
2040     Возвращает "er_window_function_dont_have_frame"
2041   Ветка 4024
2041     Возвращает "er_invalid_ntile_argument"
2042   Ветка 4025
2042     Возвращает "er_constraint_failed"
2043   Ветка 4026
2043     Возвращает "er_expression_is_too_big"
2044   Ветка 4027
2044     Возвращает "er_error_evaluating_expression"
2045   Ветка 4028
2045     Возвращает "er_calculating_default_value"
2046   Ветка 4029
2046     Возвращает "er_expression_refers_to_uninit_field"
2047   Ветка 4030
2047     Возвращает "er_partition_default_error"
2048   Ветка 4031
2048     Возвращает "er_referenced_trg_does_not_exist"
2049   Ветка 4032
2049     Возвращает "er_invalid_default_param"
2050   Ветка 4033
2050     Возвращает "er_binlog_non_supported_bulk"
2051   Ветка 4034
2051     Возвращает "er_binlog_uncompress_error"
2052   Ветка 4035
2052     Возвращает "er_json_bad_chr"
2053   Ветка 4036
2053     Возвращает "er_json_not_json_chr"
2054   Ветка 4037
2054     Возвращает "er_json_eos"
2055   Ветка 4038
2055     Возвращает "er_json_syntax"
2056   Ветка 4039
2056     Возвращает "er_json_escaping"
2057   Ветка 4040
2057     Возвращает "er_json_depth"
2058   Ветка 4041
2058     Возвращает "er_json_path_eos"
2059   Ветка 4042
2059     Возвращает "er_json_path_syntax"
2060   Ветка 4043
2060     Возвращает "er_json_path_depth"
2061   Ветка 4044
2061     Возвращает "er_json_path_no_wildcard"
2062   Ветка 4045
2062     Возвращает "er_json_path_array"
2063   Ветка 4046
2063     Возвращает "er_json_one_or_all"
2064   Ветка 4047
2064     Возвращает "er_unsupported_compressed_table"
2065   Ветка 4048
2065     Возвращает "er_geojson_incorrect"
2066   Ветка 4049
2066     Возвращает "er_geojson_too_few_points"
2067   Ветка 4050
2067     Возвращает "er_geojson_not_closed"
2068   Ветка 4051
2068     Возвращает "er_json_path_empty"
2069   Ветка 4052
2069     Возвращает "er_slave_same_id"
2070   Ветка 4053
2070     Возвращает "er_flashback_not_supported"
2071   Ветка 4054
2071     Возвращает "er_keys_out_of_order"
2072   Ветка 4055
2072     Возвращает "er_overlapping_keys"
2073   Ветка 4056
2073     Возвращает "er_require_row_binlog_format"
2074   Ветка 4057
2074     Возвращает "er_isolation_mode_not_supported"
2075   Ветка 4058
2075     Возвращает "er_on_duplicate_disabled"
2076   Ветка 4059
2076     Возвращает "er_updates_with_consistent_snapshot"
2077   Ветка 4060
2077     Возвращает "er_rollback_only"
2078   Ветка 4061
2078     Возвращает "er_rollback_to_savepoint"
2079   Ветка 4062
2079     Возвращает "er_isolation_level_with_consistent_snapshot"
2080   Ветка 4063
2080     Возвращает "er_unsupported_collation"
2081   Ветка 4064
2081     Возвращает "er_metadata_inconsistency"
2082   Ветка 4065
2082     Возвращает "er_cf_different"
2083   Ветка 4066
2083     Возвращает "er_rdb_ttl_duration_format"
2084   Ветка 4067
2084     Возвращает "er_rdb_status_general"
2085   Ветка 4068
2085     Возвращает "er_rdb_status_msg"
2086   Ветка 4069
2086     Возвращает "er_rdb_ttl_unsupported"
2087   Ветка 4070
2087     Возвращает "er_rdb_ttl_col_format"
2088   Ветка 4071
2088     Возвращает "er_per_index_cf_deprecated"
2089   Ветка 4072
2089     Возвращает "er_key_create_during_alter"
2090   Ветка 4073
2090     Возвращает "er_sk_populate_during_alter"
2091   Ветка 4074
2091     Возвращает "er_sum_func_with_window_func_as_arg"
2092   Ветка 4075
2092     Возвращает "er_net_ok_packet_too_large"
2093   Ветка 4076
2093     Возвращает "er_geojson_empty_coordinates"
2094   Ветка 4077
2094     Возвращает "er_myrocks_cant_nopad_collation"
2095   Ветка 4078
2095     Возвращает "er_illegal_parameter_data_types2_for_operation"
2096   Ветка 4079
2096     Возвращает "er_illegal_parameter_data_type_for_operation"
2097   Ветка 4080
2097     Возвращает "er_wrong_paramcount_to_cursor"
2098   Ветка 4081
2098     Возвращает "er_unknown_structured_variable"
2099   Ветка 4082
2099     Возвращает "er_row_variable_does_not_have_field"
2100   Ветка 4083
2100     Возвращает "er_end_identifier_does_not_match"
2101   Ветка 4084
2101     Возвращает "er_sequence_run_out"
2102   Ветка 4085
2102     Возвращает "er_sequence_invalid_data"
2103   Ветка 4086
2103     Возвращает "er_sequence_invalid_table_structure"
2104   Ветка 4087
2104     Возвращает "er_sequence_access_error"
2105   Ветка 4088
2105     Возвращает "er_sequence_binlog_format"
2106   Ветка 4089
2106     Возвращает "er_not_sequence"
2107   Ветка 4090
2107     Возвращает "er_not_sequence2"
2108   Ветка 4091
2108     Возвращает "er_unknown_sequences"
2109   Ветка 4092
2109     Возвращает "er_unknown_view"
2110   Ветка 4093
2110     Возвращает "er_wrong_insert_into_sequence"
2111   Ветка 4094
2111     Возвращает "er_sp_stack_trace"
2112   Ветка 4095
2112     Возвращает "er_package_routine_in_spec_not_defined_in_body"
2113   Ветка 4096
2113     Возвращает "er_package_routine_forward_declaration_not_defined"
2114   Ветка 4097
2114     Возвращает "er_compressed_column_used_as_key"
2115   Ветка 4098
2115     Возвращает "er_unknown_compression_method"
2116   Ветка 4099
2116     Возвращает "er_wrong_number_of_values_in_tvc"
2117   Ветка 4100
2117     Возвращает "er_field_reference_in_tvc"
2118   Ветка 4101
2118     Возвращает "er_wrong_type_for_percentile_func"
2119   Ветка 4102
2119     Возвращает "er_argument_not_constant"
2120   Ветка 4103
2120     Возвращает "er_argument_out_of_range"
2121   Ветка 4104
2121     Возвращает "er_wrong_type_of_argument"
2122   Ветка 4105
2122     Возвращает "er_not_aggregate_function"
2123   Ветка 4106
2123     Возвращает "er_invalid_aggregate_function"
2124   Ветка 4107
2124     Возвращает "er_invalid_value_to_limit"
2125   Ветка 4108
2125     Возвращает "er_invisible_not_null_without_default"
2126   Ветка 4109
2126     Возвращает "er_update_info_with_system_versioning"
2127   Ветка 4110
2127     Возвращает "er_vers_field_wrong_type"
2128   Ветка 4111
2128     Возвращает "er_vers_engine_unsupported"
2129   Ветка 4113
2129     Возвращает "er_partition_wrong_type"
2130   Ветка 4114
2130     Возвращает "warn_vers_part_full"
2131   Ветка 4115
2131     Возвращает "warn_vers_parameters"
2132   Ветка 4116
2132     Возвращает "er_vers_drop_partition_interval"
2133   Ветка 4118
2133     Возвращает "warn_vers_part_non_historical"
2134   Ветка 4119
2134     Возвращает "er_vers_alter_not_allowed"
2135   Ветка 4120
2135     Возвращает "er_vers_alter_engine_prohibited"
2136   Ветка 4121
2136     Возвращает "er_vers_range_prohibited"
2137   Ветка 4122
2137     Возвращает "er_conflicting_for_system_time"
2138   Ветка 4123
2138     Возвращает "er_vers_table_must_have_columns"
2139   Ветка 4124
2139     Возвращает "er_vers_not_versioned"
2140   Ветка 4125
2140     Возвращает "er_missing"
2141   Ветка 4126
2141     Возвращает "er_vers_period_columns"
2142   Ветка 4127
2142     Возвращает "er_part_wrong_value"
2143   Ветка 4128
2143     Возвращает "er_vers_wrong_parts"
2144   Ветка 4129
2144     Возвращает "er_vers_no_trx_id"
2145   Ветка 4130
2145     Возвращает "er_vers_alter_system_field"
2146   Ветка 4131
2146     Возвращает "er_drop_versioning_system_time_partition"
2147   Ветка 4132
2147     Возвращает "er_vers_db_not_supported"
2148   Ветка 4133
2148     Возвращает "er_vers_trt_is_disabled"
2149   Ветка 4134
2149     Возвращает "er_vers_duplicate_row_start_end"
2150   Ветка 4135
2150     Возвращает "er_vers_already_versioned"
2151   Ветка 4137
2151     Возвращает "er_vers_not_supported"
2152   Ветка 4138
2152     Возвращает "er_vers_trx_part_historic_row_not_supported"
2153   Ветка 4139
2153     Возвращает "er_index_file_full"
2154   Ветка 4140
2154     Возвращает "er_updated_column_only_once"
2155   Ветка 4141
2155     Возвращает "er_empty_row_in_tvc"
2156   Ветка 4142
2156     Возвращает "er_vers_query_in_partition"
2157   Ветка 4143
2157     Возвращает "er_key_doesnt_support"
2158   Ветка 4144
2158     Возвращает "er_alter_operation_table_options_need_rebuild"
2159   Ветка 4145
2159     Возвращает "er_backup_lock_is_active"
2160   Ветка 4146
2160     Возвращает "er_backup_not_running"
2161   Ветка 4147
2161     Возвращает "er_backup_wrong_stage"
2162   Ветка 4148
2162     Возвращает "er_backup_stage_failed"
2163   Ветка 4149
2163     Возвращает "er_backup_unknown_stage"
2164   Ветка 4150
2164     Возвращает "er_user_is_blocked"
2165   Ветка 4151
2165     Возвращает "er_account_has_been_locked"
2166   Ветка 4152
2166     Возвращает "er_period_temporary_not_allowed"
2167   Ветка 4153
2167     Возвращает "er_period_types_mismatch"
2168   Ветка 4154
2168     Возвращает "er_more_than_one_period"
2169   Ветка 4155
2169     Возвращает "er_period_field_wrong_attributes"
2170   Ветка 4156
2170     Возвращает "er_period_not_found"
2171   Ветка 4157
2171     Возвращает "er_period_columns_updated"
2172   Ветка 4158
2172     Возвращает "er_period_constraint_drop"
2173   Ветка 4159
2173     Возвращает "er_too_long_keypart"
2174   Ветка 4160
2174     Возвращает "er_too_long_database_comment"
2175   Ветка 4161
2175     Возвращает "er_unknown_data_type"
2176   Ветка 4162
2176     Возвращает "er_unknown_operator"
2177   Ветка 4163
2177     Возвращает "er_warn_history_row_start_time"
2178   Ветка 4164
2178     Возвращает "er_part_starts_beyond_interval"
2179   Ветка 4165
2179     Возвращает "er_galera_replication_not_supported"
2180   Ветка 4166
2180     Возвращает "er_load_infile_capability_disabled"
2181   Ветка 4167
2181     Возвращает "er_no_secure_transports_configured"
2182   Ветка 4168
2182     Возвращает "er_slave_ignored_shared_table"
2183   Ветка 4169
2183     Возвращает "er_no_autoincrement_with_unique"
2184   Ветка 4170
2184     Возвращает "er_key_contains_period_fields"
2185   Ветка 4171
2185     Возвращает "er_key_cant_have_without_overlaps"
2186   Ветка 4172
2186     Возвращает "er_not_allowed_in_this_context"
2187   Ветка 4173
2187     Возвращает "er_data_was_commited_under_rollback"
2188   Ветка 4174
2188     Возвращает "er_pk_index_cant_be_ignored"
2189   Ветка 4175
2189     Возвращает "er_binlog_unsafe_skip_locked"
2190   Ветка 4176
2190     Возвращает "er_json_table_error_on_field"
2191   Ветка 4177
2191     Возвращает "er_json_table_alias_required"
2192   Ветка 4178
2192     Возвращает "er_json_table_scalar_expected"
2193   Ветка 4179
2193     Возвращает "er_json_table_multiple_matches"
2194   Ветка 4180
2194     Возвращает "er_with_ties_needs_order"
2195   Ветка 4181
2195     Возвращает "er_removed_orphan_trigger"
2196   Ветка 4182
2196     Возвращает "er_storage_engine_disabled"
2197   Ветка 4183
2197     Возвращает "warn_sformat_error"
2198   Ветка 4184
2198     Возвращает "er_partition_convert_subpartitioned"
2199   Ветка 4185
2199     Возвращает "er_provider_not_loaded"
2200   Ветка 4186
2200     Возвращает "er_json_histogram_parse_failed"
2201   Ветка 4187
2201     Возвращает "er_sf_out_inout_arg_not_allowed"
2202   Ветка 4188
2202     Возвращает "er_inconsistent_slave_temp_table"
2203   Ветка 4189
2203     Возвращает "er_vers_hist_part_failed"
2204   Ветка 4190
2204     Возвращает "warn_option_changing"
2205   Ветка 4191
2205     Возвращает "er_cm_option_missing_requirement"
2206   Ветка 4192
2206     Возвращает "er_slave_statement_timeout"
2207   Ветка 4193
2207     Возвращает "er_json_invalid_value_for_keyword"
2208   Ветка 4194
2208     Возвращает "er_json_schema_keyword_unsupported"
2210   Ветка default
2210     Возвращает "<unknown MariaDB-specific server error>"
```

<a id="sym-1705261"></a>

## boost::mysql::detail::capabilities::capabilities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/capabilities.hpp, строка 56 · function

```
boost::mysql::detail::capabilities::capabilities(std::uint32_t value=0)
```

AST · строки 56–56

```
56 Инициализирует — : value_(value)
56 Пустое тело функции.
```

<a id="sym-1705262"></a>

## boost::mysql::detail::capabilities::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/capabilities.hpp, строка 57 · function

```
std::uint32_t boost::mysql::detail::capabilities::get() const
```

AST · строки 57–57

```
57 Возвращает value_
```

<a id="sym-1705263"></a>

## boost::mysql::detail::capabilities::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/capabilities.hpp, строка 58 · function

```
void boost::mysql::detail::capabilities::set(std::uint32_t value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в value_ значение value
```

<a id="sym-1705264"></a>

## boost::mysql::detail::capabilities::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/capabilities.hpp, строка 59 · function

```
bool boost::mysql::detail::capabilities::has(std::uint32_t cap) const
```

AST · строки 59–59

```
59 Возвращает value_ & cap
```

<a id="sym-1705265"></a>

## boost::mysql::detail::capabilities::has_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/capabilities.hpp, строка 60 · function

```
bool boost::mysql::detail::capabilities::has_all(capabilities other) const
```

AST · строки 60–63

```
62 Возвращает (value_ & other.get()) == other.get()
```

<a id="sym-1705266"></a>

## boost::mysql::detail::capabilities::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/capabilities.hpp, строка 64 · function

```
capabilities boost::mysql::detail::capabilities::operator |(capabilities rhs) const
```

Возвращает результат capabilities с аргументами value_ | rhs.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает capabilities(value_ | rhs.value_)
```

<a id="sym-1705267"></a>

## boost::mysql::detail::capabilities::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/capabilities.hpp, строка 68 · function

```
capabilities boost::mysql::detail::capabilities::operator &(capabilities rhs) const
```

Возвращает результат capabilities с аргументами value_ & rhs.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает capabilities(value_ & rhs.value_)
```

<a id="sym-1705268"></a>

## boost::mysql::detail::capabilities::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/capabilities.hpp, строка 72 · function

```
bool boost::mysql::detail::capabilities::operator ==(const capabilities & rhs) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда rhs.value_.

AST · строки 72–72

```
72 Возвращает value_ == rhs.value_
```

<a id="sym-1705269"></a>

## boost::mysql::detail::capabilities::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/capabilities.hpp, строка 73 · function

```
bool boost::mysql::detail::capabilities::operator !=(const capabilities & rhs) const
```

Результат определяет оператор != для левого операнда value_ и правого операнда rhs.value_.

AST · строки 73–73

```
73 Возвращает value_ != rhs.value_
```

<a id="sym-1705270"></a>

## boost::mysql::detail::deserialize_ok_packet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 50 · prototype

```
error_code boost::mysql::detail::deserialize_ok_packet(span<const std::uint8_t> msg,ok_view & output)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705306)

Комментарий исходника

```
OK packets (views because strings are non-owning)
```

<a id="sym-1705271"></a>

## boost::mysql::detail::deserialize_error_packet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 58 · prototype

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::deserialize_error_packet(span<const std::uint8_t> message,err_view & pack,bool has_sql_state=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705272"></a>

## boost::mysql::detail::process_error_packet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 63 · prototype

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::process_error_packet(span<const std::uint8_t> message,db_flavor flavor,diagnostics & diag,bool has_sql_state=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 486](symbols-1706.md#sym-1705310) · [строка 547](symbols-1706.md#sym-1705312) · [строка 585](symbols-1706.md#sym-1705313) · [строка 642](symbols-1706.md#sym-1705314)

<a id="sym-1705273"></a>

## boost::mysql::detail::deserialize_ok_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 74 · prototype

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::deserialize_ok_response(span<const std::uint8_t> message,db_flavor flavor,diagnostics & diag,bool & backslash_escapes)
```

Комментарий исходника

```
Deserializes a response that may be an OK or an error packet.
Applicable for commands like ping and reset connection.
If the response is an OK packet, sets backslash_escapes according to the
OK packet's server status flags
```

<a id="sym-1705274"></a>

## boost::mysql::detail::deserialize_column_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 82 · prototype

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::deserialize_column_definition(span<const std::uint8_t> input,coldef_view & output)
```

Комментарий исходника

```
Column definition
```

<a id="sym-1705275"></a>

## boost::mysql::detail::deserialize_prepare_stmt_response_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 94 · prototype

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::deserialize_prepare_stmt_response_impl(span<const std::uint8_t> message,prepare_stmt_response & output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 555](symbols-1706.md#sym-1705312)

<a id="sym-1705276"></a>

## boost::mysql::detail::deserialize_prepare_stmt_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 98 · prototype

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::deserialize_prepare_stmt_response(span<const std::uint8_t> message,db_flavor flavor,prepare_stmt_response & output,diagnostics & diag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705277"></a>

## boost::mysql::detail::execute_response::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 120 · function

```
boost::mysql::detail::execute_response::data_t::data_t(size_t v)
```

AST · строки 120–120

```
120 Инициализирует — : num_fields(v)
120 Пустое тело функции.
```

<a id="sym-1705278"></a>

## boost::mysql::detail::execute_response::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 121 · function

```
boost::mysql::detail::execute_response::data_t::data_t(const ok_view & v)
```

AST · строки 121–121

```
121 Инициализирует — : ok_pack(v)
121 Пустое тело функции.
```

<a id="sym-1705279"></a>

## boost::mysql::detail::execute_response::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 122 · function

```
boost::mysql::detail::execute_response::data_t::data_t(error_code v)
```

AST · строки 122–122

```
122 Инициализирует — : err(v)
122 Пустое тело функции.
```

<a id="sym-1705280"></a>

## boost::mysql::detail::execute_response::execute_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 125 · function

```
boost::mysql::detail::execute_response::execute_response(std::size_t v)
```

AST · строки 125–125

```
125 Инициализирует — : type(type_t::num_fields), data(v)
125 Пустое тело функции.
```

<a id="sym-1705281"></a>

## boost::mysql::detail::execute_response::execute_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 126 · function

```
boost::mysql::detail::execute_response::execute_response(const ok_view & v)
```

AST · строки 126–126

```
126 Инициализирует — : type(type_t::ok_packet), data(v)
126 Пустое тело функции.
```

<a id="sym-1705282"></a>

## boost::mysql::detail::execute_response::execute_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 127 · function

```
boost::mysql::detail::execute_response::execute_response(error_code v)
```

AST · строки 127–127

```
127 Инициализирует — : type(type_t::error), data(v)
127 Пустое тело функции.
```

<a id="sym-1705283"></a>

## boost::mysql::detail::deserialize_execute_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 129 · prototype

```
execute_response boost::mysql::detail::deserialize_execute_response(span<const std::uint8_t> msg,db_flavor flavor,diagnostics & diag)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705313)

<a id="sym-1705284"></a>

## boost::mysql::detail::row_message::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 149 · function

```
boost::mysql::detail::row_message::data_t::data_t(span<const std::uint8_t> row)
```

AST · строки 149–149

```
149 Инициализирует — : row(row)
149 Пустое тело функции.
```

<a id="sym-1705285"></a>

## boost::mysql::detail::row_message::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 150 · function

```
boost::mysql::detail::row_message::data_t::data_t(const ok_view & ok_pack)
```

AST · строки 150–150

```
150 Инициализирует — : ok_pack(ok_pack)
150 Пустое тело функции.
```

<a id="sym-1705286"></a>

## boost::mysql::detail::row_message::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 151 · function

```
boost::mysql::detail::row_message::data_t::data_t(error_code err)
```

AST · строки 151–151

```
151 Инициализирует — : err(err)
151 Пустое тело функции.
```

<a id="sym-1705287"></a>

## boost::mysql::detail::row_message::row_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 154 · function

```
boost::mysql::detail::row_message::row_message(span<const std::uint8_t> row)
```

AST · строки 154–154

```
154 Инициализирует — : type(type_t::row), data(row)
154 Пустое тело функции.
```

<a id="sym-1705288"></a>

## boost::mysql::detail::row_message::row_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 155 · function

```
boost::mysql::detail::row_message::row_message(const ok_view & ok_pack)
```

AST · строки 155–155

```
155 Инициализирует — : type(type_t::ok_packet), data(ok_pack)
155 Пустое тело функции.
```

<a id="sym-1705289"></a>

## boost::mysql::detail::row_message::row_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 156 · function

```
boost::mysql::detail::row_message::row_message(error_code v)
```

AST · строки 156–156

```
156 Инициализирует — : type(type_t::error), data(v)
156 Пустое тело функции.
```

<a id="sym-1705290"></a>

## boost::mysql::detail::deserialize_row_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 158 · prototype

```
row_message boost::mysql::detail::deserialize_row_message(span<const std::uint8_t> msg,db_flavor flavor,diagnostics & diag)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705314)

<a id="sym-1705291"></a>

## boost::mysql::detail::deserialize_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 160 · prototype

```
error_code boost::mysql::detail::deserialize_row(resultset_encoding encoding,span<const std::uint8_t> message,metadata_collection_view meta,span<field_view> output)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705318)

<a id="sym-1705292"></a>

## boost::mysql::detail::deserialize_server_hello_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 177 · prototype

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::deserialize_server_hello_impl(span<const std::uint8_t> msg,server_hello & output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 888](symbols-1706.md#sym-1705322)

<a id="sym-1705293"></a>

## boost::mysql::detail::deserialize_server_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 181 · prototype

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::deserialize_server_hello(span<const std::uint8_t> msg,server_hello & output,diagnostics & diag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705294"></a>

## boost::mysql::detail::deserialize_auth_switch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 193 · prototype

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::deserialize_auth_switch(span<const std::uint8_t> msg,auth_switch & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705295"></a>

## boost::mysql::detail::handhake_server_response::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 222 · function

```
boost::mysql::detail::handhake_server_response::data_t::data_t(const ok_view & ok)
```

AST · строки 222–222

```
222 Инициализирует — : ok(ok)
222 Пустое тело функции.
```

<a id="sym-1705296"></a>

## boost::mysql::detail::handhake_server_response::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 223 · function

```
boost::mysql::detail::handhake_server_response::data_t::data_t(error_code err)
```

AST · строки 223–223

```
223 Инициализирует — : err(err)
223 Пустое тело функции.
```

<a id="sym-1705297"></a>

## boost::mysql::detail::handhake_server_response::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 224 · function

```
boost::mysql::detail::handhake_server_response::data_t::data_t(ok_follows_t)
```

AST · строки 224–224

```
224 Инициализирует — : ok_follows({})
224 Пустое тело функции.
```

<a id="sym-1705298"></a>

## boost::mysql::detail::handhake_server_response::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 225 · function

```
boost::mysql::detail::handhake_server_response::data_t::data_t(auth_switch msg)
```

AST · строки 225–225

```
225 Инициализирует — : auth_sw(msg)
225 Пустое тело функции.
```

<a id="sym-1705299"></a>

## boost::mysql::detail::handhake_server_response::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 226 · function

```
boost::mysql::detail::handhake_server_response::data_t::data_t(span<const std::uint8_t> more_data)
```

AST · строки 226–226

```
226 Инициализирует — : more_data(more_data)
226 Пустое тело функции.
```

<a id="sym-1705300"></a>

## boost::mysql::detail::handhake_server_response::handhake_server_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 229 · function

```
boost::mysql::detail::handhake_server_response::handhake_server_response(const ok_view & ok)
```

AST · строки 229–229

```
229 Инициализирует — : type(type_t::ok), data(ok)
229 Пустое тело функции.
```

<a id="sym-1705301"></a>

## boost::mysql::detail::handhake_server_response::handhake_server_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 230 · function

```
boost::mysql::detail::handhake_server_response::handhake_server_response(error_code err)
```

AST · строки 230–230

```
230 Инициализирует — : type(type_t::error), data(err)
230 Пустое тело функции.
```

<a id="sym-1705302"></a>

## boost::mysql::detail::handhake_server_response::handhake_server_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 231 · function

```
boost::mysql::detail::handhake_server_response::handhake_server_response(ok_follows_t)
```

AST · строки 231–231

```
231 Инициализирует — : type(type_t::ok_follows), data(ok_follows_t{})
231 Пустое тело функции.
```

<a id="sym-1705303"></a>

## boost::mysql::detail::handhake_server_response::handhake_server_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 232 · function

```
boost::mysql::detail::handhake_server_response::handhake_server_response(auth_switch auth_switch)
```

AST · строки 232–234

```
232 Инициализирует — : type(type_t::auth_switch), data(auth_switch)
233 Пустое тело функции.
```

<a id="sym-1705304"></a>

## boost::mysql::detail::handhake_server_response::handhake_server_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 235 · function

```
boost::mysql::detail::handhake_server_response::handhake_server_response(span<const std::uint8_t> more_data)
```

AST · строки 235–238

```
236 Инициализирует — : type(type_t::auth_more_data), data(more_data)
237 Пустое тело функции.
```

<a id="sym-1705305"></a>

## boost::mysql::detail::deserialize_handshake_server_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 240 · prototype

```
handhake_server_response boost::mysql::detail::deserialize_handshake_server_response(span<const std::uint8_t> buff,db_flavor flavor,diagnostics & diag)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705324)

<a id="sym-1705306"></a>

## boost::mysql::detail::deserialize_ok_packet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 271 · function

```
boost::mysql::error_code boost::mysql::detail::deserialize_ok_packet(span<const std::uint8_t> msg,ok_view & output)
```

Границы Ctags · строки 271–308

```
276 Объявляет — struct ok_packet { // header: int<1> header 0x00 or 0xFE the OK packet header int_lenenc affected_rows; int_lenenc last_insert_id; int2 status_flags; // server_status_flags int2 warnings; // CLIENT_SESSION_TRACK: not implemented string_lenenc info; } pack{};
287 Объявляет — deserialization_context ctx(msg);
288 Объявляет — auto err = ctx.deserialize(pack.affected_rows, pack.last_insert_id, pack.status_flags, pack.warnings);
289 Если (err != deserialize_errc::ok)
290   Возвращает to_error_code(err)
292 Если (ctx.enough_size(1))
294   Записывает в err значение pack.info.deserialize(ctx)
295   Если (err != deserialize_errc::ok)
296     Возвращает to_error_code(err)
299 Записывает в output значение { pack.affected_rows.value, pack.last_insert_id.value, pack.status_flags.value, pack.warnings.value, pack.info.value, }
307 Возвращает ctx.check_extra_bytes()
```

<a id="sym-1705307"></a>

## boost::mysql::detail::deserialize_error_packet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 311 · function

```
boost::mysql::error_code boost::mysql::detail::deserialize_error_packet(span<const std::uint8_t> msg,err_view & output,bool has_sql_state)
```

Границы Ctags · строки 311–345

```
317 Объявляет — struct err_packet { // int1 header 0xFF ERR packet header int2 error_code; // if capabilities & CLIENT_PROTOCOL_41 { (modeled here as has_sql_state) string_fixed<1> sql_state_marker; string_fixed<5> sql_state; // } string_eof error_message; } pack{};
328 Объявляет — deserialization_context ctx(msg);
329 Объявляет — auto err = has_sql_state ? ctx.deserialize( pack.error_code, pack.sql_state_marker, pack.sql_state, pack.error_message ) : ctx.deserialize(pack.error_code, pack.error_message);
336 Если (err != deserialize_errc::ok)
337   Возвращает to_error_code(err)
339 Записывает в output значение err_view{ pack.error_code.value, pack.error_message.value, }
344 Возвращает ctx.check_extra_bytes()
```

<a id="sym-1705308"></a>

## boost::mysql::detail::process_error_packet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 347 · function

```
boost::mysql::error_code boost::mysql::detail::process_error_packet(span<const std::uint8_t> msg,db_flavor flavor,diagnostics & diag,bool has_sql_state)
```

Границы Ctags · строки 347–378

```
354 Объявляет — err_view error_packet{};
355 Объявляет — auto err = deserialize_error_packet(msg, error_packet, has_sql_state);
356 Если (err)
357   Возвращает err
360 Вызывает access::get_impl(diag).assign_server(error_packet.error_message)
363 Если (common_error_to_string(error_packet.error_code))
368   Возвращает static_cast<common_server_errc>(error_packet.error_code)
370 Иначе
374   Объявляет — const auto& cat = flavor == db_flavor::mysql ? get_mysql_server_category() : get_mariadb_server_category();
376   Возвращает error_code(error_packet.error_code, cat)
```

<a id="sym-1705309"></a>

## boost::mysql::detail::deserialize_column_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 381 · function

```
boost::mysql::error_code boost::mysql::detail::deserialize_column_definition(span<const std::uint8_t> input,coldef_view & output)
```

Границы Ctags · строки 381–457

```
386 Объявляет — deserialization_context ctx(input);
388 Объявляет — struct column_definition_packet { string_lenenc catalog; // always "def" string_lenenc schema; // database string_lenenc table; // virtual table string_lenenc org_table; // physical table string_lenenc name; // virtual column name string_lenenc org_name; // physical column name string_lenenc fixed_fields; } pack{};
401 Объявляет — struct fixed_fields_pack { int2 character_set; // collation id, somehow named character_set in the protocol docs int4 column_length; // maximum length of the field int1 type; // type of the column as defined in enum_field_types - this is a protocol_field_type int2 flags; // Flags as defined in Column Definition Flags int1 decimals; // max shown decimal digits. 0x00 for int/static strings; 0x1f for // dynamic strings, double, float } fixed_fields{};
412 Объявляет — auto err = ctx.deserialize( pack.catalog, pack.schema, pack.table, pack.org_table, pack.name, pack.org_name, pack.fixed_fields );
421 Если (err != deserialize_errc::ok)
422   Возвращает to_error_code(err)
427 Объявляет — deserialization_context subctx(to_span(pack.fixed_fields.value));
428 Записывает в err значение subctx.deserialize( fixed_fields.character_set, fixed_fields.column_length, fixed_fields.type, fixed_fields.flags, fixed_fields.decimals )
435 Если (err != deserialize_errc::ok)
436   Возвращает to_error_code(err)
439 Записывает в output значение coldef_view{ pack.schema.value, pack.table.value, pack.org_table.value, pack.name.value, pack.org_name.value, fixed_fields.character_set.value, fixed_fields.column_length.value, compute_column_type( static_cast<protocol_field_type>(fixed_fields.type.value), fixed_fields.flags.value, fixed_fields.character_set.value ), fixed_fields.flags.value, fixed_fields.decimals.value, }
456 Возвращает ctx.check_extra_bytes()
```

<a id="sym-1705310"></a>

## boost::mysql::detail::deserialize_ok_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 459 · function

```
boost::mysql::error_code boost::mysql::detail::deserialize_ok_response(span<const std::uint8_t> message,db_flavor flavor,diagnostics & diag,bool & backslash_escapes)
```

Границы Ctags · строки 459–493

```
467 Объявляет — int1 header{};
468 Объявляет — deserialization_context ctx(message);
469 Объявляет — auto err = to_error_code(header.deserialize(ctx));
470 Если (err)
471   Возвращает err
473 Если (header.value == ok_packet_header)
476   Объявляет — ok_view ok{};
477   Записывает в err значение deserialize_ok_packet(ctx.to_span(), ok)
478   Если (err)
479     Возвращает err
480   Записывает в backslash_escapes значение ok.backslash_escapes()
481   Возвращает error_code()
483 Иначе
483   Если (header.value == error_packet_header)
486     Возвращает process_error_packet(ctx.to_span(), flavor, diag)
488   Иначе
491     Возвращает client_errc::protocol_value_error
```

<a id="sym-1705311"></a>

## boost::mysql::detail::deserialize_prepare_stmt_response_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 495 · function

```
boost::mysql::error_code boost::mysql::detail::deserialize_prepare_stmt_response_impl(span<const std::uint8_t> message,prepare_stmt_response & output)
```

Границы Ctags · строки 495–530

```
500 Объявляет — struct com_stmt_prepare_ok_packet { // std::uint8_t status: must be 0 int4 statement_id; int2 num_columns; int2 num_params; int1 reserved_1; // must be 0 int2 warning_count; // int1 metadata_follows when CLIENT_OPTIONAL_RESULTSET_METADATA: not implemented } pack{};
511 Объявляет — deserialization_context ctx(message);
513 Объявляет — auto err = ctx.deserialize( pack.statement_id, pack.num_columns, pack.num_params, pack.reserved_1, pack.warning_count );
520 Если (err != deserialize_errc::ok)
521   Возвращает to_error_code(err)
523 Записывает в output значение prepare_stmt_response{ pack.statement_id.value, pack.num_columns.value, pack.num_params.value, }
529 Возвращает ctx.check_extra_bytes()
```

<a id="sym-1705312"></a>

## boost::mysql::detail::deserialize_prepare_stmt_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 532 · function

```
boost::mysql::error_code boost::mysql::detail::deserialize_prepare_stmt_response(span<const std::uint8_t> message,db_flavor flavor,prepare_stmt_response & output,diagnostics & diag)
```

Границы Ctags · строки 532–557

```
539 Объявляет — deserialization_context ctx(message);
540 Объявляет — int1 msg_type{};
541 Объявляет — auto err = to_error_code(msg_type.deserialize(ctx));
542 Если (err)
543   Возвращает err
545 Если (msg_type.value == error_packet_header)
547   Возвращает process_error_packet(ctx.to_span(), flavor, diag)
549 Иначе
549   Если (msg_type.value != 0)
551     Возвращает client_errc::protocol_value_error
553   Иначе
555     Возвращает deserialize_prepare_stmt_response_impl(ctx.to_span(), output)
```

<a id="sym-1705313"></a>

## boost::mysql::detail::deserialize_execute_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 560 · function

```
boost::mysql::detail::execute_response boost::mysql::detail::deserialize_execute_response(span<const std::uint8_t> msg,db_flavor flavor,diagnostics & diag)
```

Границы Ctags · строки 560–611

```
569 Объявляет — deserialization_context ctx(msg);
570 Объявляет — int1 msg_type{};
571 Объявляет — auto err = to_error_code(msg_type.deserialize(ctx));
572 Если (err)
573   Возвращает err
575 Если (msg_type.value == ok_packet_header)
577   Объявляет — ok_view ok{};
578   Записывает в err значение deserialize_ok_packet(ctx.to_span(), ok)
579   Если (err)
580     Возвращает err
581   Возвращает ok
583 Иначе
583   Если (msg_type.value == error_packet_header)
585     Возвращает process_error_packet(ctx.to_span(), flavor, diag)
587   Иначе
592     Вызывает ctx.rewind(1)
593     Объявляет — int_lenenc num_fields{};
594     Записывает в err значение to_error_code(num_fields.deserialize(ctx))
595     Если (err)
596       Возвращает err
597     Записывает в err значение ctx.check_extra_bytes()
598     Если (err)
599       Возвращает err
604     Если (num_fields.value == 0 || num_fields.value > 0xffffu)
606       Возвращает make_error_code(client_errc::protocol_value_error)
609     Возвращает static_cast<std::size_t>(num_fields.value)
```

<a id="sym-1705314"></a>

## boost::mysql::detail::deserialize_row_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 613 · function

```
boost::mysql::detail::row_message boost::mysql::detail::deserialize_row_message(span<const std::uint8_t> msg,db_flavor flavor,diagnostics & diag)
```

Границы Ctags · строки 613–650

```
619 Объявляет — constexpr std::uint8_t eof_packet_header = 0xfe;
622 Объявляет — int1 msg_type{};
623 Объявляет — deserialization_context ctx(msg);
624 Объявляет — auto deser_errc = msg_type.deserialize(ctx);
625 Если (deser_errc != deserialize_errc::ok)
627   Возвращает to_error_code(deser_errc)
630 Если (msg_type.value == eof_packet_header)
633   Объявляет — ok_view ok{};
634   Объявляет — auto err = deserialize_ok_packet(ctx.to_span(), ok);
635   Если (err)
636     Возвращает err
637   Возвращает ok
639 Иначе
639   Если (msg_type.value == error_packet_header)
642     Возвращает process_error_packet(ctx.to_span(), flavor, diag)
644   Иначе
647     Вызывает ctx.rewind(1)
648     Возвращает span<const std::uint8_t>(ctx.first(), ctx.size())
```

<a id="sym-1705315"></a>

## boost::mysql::detail::is_next_field_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 657 · function

```
bool boost::mysql::detail::is_next_field_null(const deserialization_context & ctx)
```

AST · строки 657–662

```
659 Если (!ctx.enough_size(1))
660   Возвращает false
661 Возвращает *ctx.first() == 0xfb
```

<a id="sym-1705316"></a>

## boost::mysql::detail::deserialize_text_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 664 · function

```
error_code boost::mysql::detail::deserialize_text_row(deserialization_context & ctx,metadata_collection_view meta,field_view * output)
```

AST · строки 664–689

```
670 Цикл — for (std::vector<field_view>::size_type i = 0; i < meta.size(); ++i)
672   Если (is_next_field_null(ctx))
674     Вызывает ctx.advance(1)
675     Записывает в output[i] значение field_view(nullptr)
677   Иначе
679     Объявляет — string_lenenc value_str;
680     Объявляет — auto err = value_str.deserialize(ctx);
681     Если (err != deserialize_errc::ok)
682       Возвращает to_error_code(err)
683     Записывает в err значение deserialize_text_field(value_str.value, meta[i], output[i])
684     Если (err != deserialize_errc::ok)
685       Возвращает to_error_code(err)
688 Возвращает ctx.check_extra_bytes()
```

<a id="sym-1705317"></a>

## boost::mysql::detail::deserialize_binary_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 691 · function

```
error_code boost::mysql::detail::deserialize_binary_row(deserialization_context & ctx,metadata_collection_view meta,field_view * output)
```

AST · строки 691–731

```
699 Если (!ctx.enough_size(1))
700   Возвращает client_errc::incomplete_message
701 Вызывает ctx.advance(1)
704 Объявляет — std::size_t num_fields = meta.size();
707 Объявляет — null_bitmap_parser null_bitmap(num_fields);
708 Объявляет — const std::uint8_t* null_bitmap_first = ctx.first();
709 Объявляет — std::size_t null_bitmap_size = null_bitmap.byte_count();
710 Если (!ctx.enough_size(null_bitmap_size))
711   Возвращает client_errc::incomplete_message
712 Вызывает ctx.advance(null_bitmap_size)
715 Цикл — for (std::vector<field_view>::size_type i = 0; i < num_fields; ++i)
717   Если (null_bitmap.is_null(null_bitmap_first, i))
719     Записывает в output[i] значение field_view(nullptr)
721   Иначе
723     Объявляет — auto err = deserialize_binary_field(ctx, meta[i], output[i]);
724     Если (err != deserialize_errc::ok)
725       Возвращает to_error_code(err)
730 Возвращает ctx.check_extra_bytes()
```

<a id="sym-1705318"></a>

## boost::mysql::detail::deserialize_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 737 · function

```
boost::mysql::error_code boost::mysql::detail::deserialize_row(resultset_encoding encoding,span<const std::uint8_t> buff,metadata_collection_view meta,span<field_view> output)
```

Границы Ctags · строки 737–748

```
744 Вызывает BOOST_ASSERT(meta.size() == output.size())
745 Объявляет — deserialization_context ctx(buff);
746 Возвращает encoding == detail::resultset_encoding::text ? deserialize_text_row(ctx, meta, output.data()) : deserialize_binary_row(ctx, meta, output.data())
```

<a id="sym-1705319"></a>

## boost::mysql::detail::compose_capabilities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 755 · function

```
capabilities boost::mysql::detail::compose_capabilities(string_fixed<2> low,string_fixed<2> high)
```

AST · строки 755–762

```
757 Объявляет — std::uint32_t res = 0;
758 Объявляет — auto capabilities_begin = reinterpret_cast<std::uint8_t*>(&res);
759 Вызывает memcpy(capabilities_begin, low.value.data(), 2)
760 Вызывает memcpy(capabilities_begin + 2, high.value.data(), 2)
761 Возвращает capabilities(boost::endian::little_to_native(res))
```

<a id="sym-1705320"></a>

## boost::mysql::detail::parse_db_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 764 · function

```
db_flavor boost::mysql::detail::parse_db_version(string_view version_string)
```

AST · строки 764–767

```
766 Возвращает version_string.find("MariaDB") != string_view::npos ? db_flavor::mariadb : db_flavor::mysql
```

<a id="sym-1705321"></a>

## boost::mysql::detail::deserialize_server_hello_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 773 · function

```
boost::mysql::error_code boost::mysql::detail::deserialize_server_hello_impl(span<const std::uint8_t> msg,server_hello & output)
```

Границы Ctags · строки 773–853

```
778 Объявляет — struct server_hello_packet { // int<1> protocol version Always 10 string_null server_version; int4 connection_id; string_fixed<8> auth_plugin_data_part_1; int1 filler; // should be 0 string_fixed<2> capability_flags_low; int1 character_set; // default server a_protocol_character_set, only the lower 8-bits int2 status_flags; // server_status_flags string_fixed<2> capability_flags_high; int1 auth_plugin_data_len; string_fixed<10> reserved; // auth plugin data, 2nd part. This has a weird representation that doesn't fit any defined type string_null auth_plugin_name; } pack{};
795 Объявляет — deserialization_context ctx(msg);
797 Объявляет — auto err = ctx.deserialize( pack.server_version, pack.connection_id, pack.auth_plugin_data_part_1, pack.filler, pack.capability_flags_low, pack.character_set, pack.status_flags, pack.capability_flags_high );
807 Если (err != deserialize_errc::ok)
808   Возвращает to_error_code(err)
811 Объявляет — auto cap = compose_capabilities(pack.capability_flags_low, pack.capability_flags_high);
814 Если (!cap.has(CLIENT_PLUGIN_AUTH))
815   Возвращает client_errc::server_unsupported
818 Записывает в err значение ctx.deserialize(pack.auth_plugin_data_len, pack.reserved)
819 Если (err != deserialize_errc::ok)
820   Возвращает to_error_code(err)
823 Объявляет — auto auth2_length = static_cast<std::uint8_t>((std::max)( static_cast<std::size_t>(13u), static_cast<std::size_t>(pack.auth_plugin_data_len.value - pack.auth_plugin_data_part_1.value.size()) ));
827 Объявляет — const void* auth2_data = ctx.first();
828 Если (!ctx.enough_size(auth2_length))
829   Возвращает client_errc::incomplete_message
830 Вызывает ctx.advance(auth2_length)
833 Записывает в err значение pack.auth_plugin_name.deserialize(ctx)
834 Если (err != deserialize_errc::ok)
835   Возвращает to_error_code(err)
838 Записывает в output.connection_id значение pack.connection_id.value
839 Записывает в output.server значение parse_db_version(pack.server_version.value)
840 Записывает в output.server_capabilities значение cap
841 Записывает в output.auth_plugin_name значение pack.auth_plugin_name.value
844 Вызывает output.auth_plugin_data.clear()
845 Вызывает output.auth_plugin_data.append( pack.auth_plugin_data_part_1.value.data(), pack.auth_plugin_data_part_1.value.size() )
849 Вызывает output.auth_plugin_data.append(auth2_data, auth2_length - 1)
852 Возвращает ctx.check_extra_bytes()
```

<a id="sym-1705322"></a>

## boost::mysql::detail::deserialize_server_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 855 · function

```
boost::mysql::error_code boost::mysql::detail::deserialize_server_hello(span<const std::uint8_t> msg,server_hello & output,diagnostics & diag)
```

Границы Ctags · строки 855–890

```
861 Объявляет — constexpr std::uint8_t handshake_protocol_version_9 = 9;
862 Объявляет — constexpr std::uint8_t handshake_protocol_version_10 = 10;
864 Объявляет — deserialization_context ctx(msg);
867 Объявляет — int1 msg_type{};
868 Объявляет — auto err = to_error_code(msg_type.deserialize(ctx));
869 Если (err)
870   Возвращает err
871 Если (msg_type.value == handshake_protocol_version_9)
873   Возвращает make_error_code(client_errc::server_unsupported)
875 Иначе
875   Если (msg_type.value == error_packet_header)
880     Возвращает process_error_packet(ctx.to_span(), db_flavor::mysql, diag, false)
882   Иначе
882     Если (msg_type.value != handshake_protocol_version_10)
884       Возвращает make_error_code(client_errc::protocol_value_error)
886     Иначе
888       Возвращает deserialize_server_hello_impl(ctx.to_span(), output)
```

<a id="sym-1705323"></a>

## boost::mysql::detail::deserialize_auth_switch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 894 · function

```
BOOST_ATTRIBUTE_NODISCARD boost::mysql::error_code boost::mysql::detail::deserialize_auth_switch(span<const std::uint8_t> msg,auth_switch & output)
```

Границы Ctags · строки 894–924

```
899 Объявляет — struct auth_switch_request_packet { string_null plugin_name; string_eof auth_plugin_data; } pack{};
905 Объявляет — deserialization_context ctx(msg);
907 Объявляет — auto err = ctx.deserialize(pack.plugin_name, pack.auth_plugin_data);
908 Если (err != deserialize_errc::ok)
909   Возвращает to_error_code(err)
912 Объявляет — string_view auth_data = pack.auth_plugin_data.value;
913 Если (!auth_data.empty() && auth_data.back() == 0)
915   Записывает в auth_data значение auth_data.substr(0, auth_data.size() - 1)
918 Записывает в output значение { pack.plugin_name.value, to_span(auth_data), }
923 Возвращает ctx.check_extra_bytes()
```

<a id="sym-1705324"></a>

## boost::mysql::detail::deserialize_handshake_server_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/deserialization.hpp, строка 926 · function

```
boost::mysql::detail::handhake_server_response boost::mysql::detail::deserialize_handshake_server_response(span<const std::uint8_t> buff,db_flavor flavor,diagnostics & diag)
```

Границы Ctags · строки 926–990

```
932 Объявляет — constexpr std::uint8_t auth_switch_request_header = 0xfe;
933 Объявляет — constexpr std::uint8_t auth_more_data_header = 0x01;
934 Объявляет — constexpr string_view fast_auth_complete_challenge = make_string_view("\3");
936 Объявляет — deserialization_context ctx(buff);
937 Объявляет — int1 msg_type{};
938 Объявляет — auto err = to_error_code(msg_type.deserialize(ctx));
939 Если (err)
940   Возвращает err
942 Если (msg_type.value == ok_packet_header)
944   Объявляет — ok_view ok{};
945   Записывает в err значение deserialize_ok_packet(ctx.to_span(), ok)
946   Если (err)
947     Возвращает err
948   Возвращает ok
950 Иначе
950   Если (msg_type.value == error_packet_header)
952     Возвращает process_error_packet(ctx.to_span(), flavor, diag)
954   Иначе
954     Если (msg_type.value == auth_switch_request_header)
957       Объявляет — auth_switch auth_sw{};
958       Записывает в err значение deserialize_auth_switch(ctx.to_span(), auth_sw)
959       Если (err)
960         Возвращает err
961       Возвращает auth_sw
963     Иначе
963       Если (msg_type.value == auth_more_data_header)
967         Объявляет — string_eof auth_more_data;
968         Объявляет — auto ec = auth_more_data.deserialize(ctx);
969         Вызывает BOOST_ASSERT(ec == deserialize_errc::ok)
970         Вызывает boost::ignore_unused(ec)
976         Объявляет — string_view challenge = auth_more_data.value;
977         Если (challenge == fast_auth_complete_challenge)
979           Возвращает handhake_server_response::ok_follows_t()
983         Возвращает handhake_server_response(to_span(challenge))
985       Иначе
988         Возвращает make_error_code(client_errc::protocol_value_error)
```

<a id="sym-1705325"></a>

## boost::mysql::detail::serialize_frame_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/frame_header.hpp, строка 31 · function

```
void boost::mysql::detail::serialize_frame_header(span<std::uint8_t,frame_header_size> to,frame_header header)
```

AST · строки 31–36

```
33 Вызывает BOOST_ASSERT(header.size <= 0xffffff)
34 Вызывает endian::store_little_u24(to.data(), header.size)
35 Записывает в to[3] значение header.sequence_number
```

<a id="sym-1705326"></a>

## boost::mysql::detail::deserialize_frame_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/frame_header.hpp, строка 38 · function

```
frame_header boost::mysql::detail::deserialize_frame_header(span<const std::uint8_t,frame_header_size> buffer)
```

AST · строки 38–41

```
40 Возвращает {endian::load_little_u24(buffer.data()), buffer[3]}
```

<a id="sym-1705327"></a>

## boost::mysql::detail::deserialize_binary_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 32 · prototype

```
deserialize_errc boost::mysql::detail::deserialize_binary_field(deserialization_context & ctx,const metadata & meta,field_view & output)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705342)

<a id="sym-1705328"></a>

## boost::mysql::detail::serialize_binary_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 38 · prototype

```
void boost::mysql::detail::serialize_binary_field(serialization_context & ctx,field_view input)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705343)

<a id="sym-1705329"></a>

## boost::mysql::detail::deserialize_binary_field_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 81 · function

```
deserialize_errc boost::mysql::detail::deserialize_binary_field_string(deserialization_context & ctx,field_view & output,bool is_blob)
```

AST · строки 81–100

```
87 Объявляет — string_lenenc deser;
88 Объявляет — auto err = deser.deserialize(ctx);
89 Если (err != deserialize_errc::ok)
90   Возвращает err
91 Если (is_blob)
93   Записывает в output значение field_view(to_span(deser.value))
95 Иначе
97   Записывает в output значение field_view(deser.value)
99 Возвращает deserialize_errc::ok
```

<a id="sym-1705330"></a>

## boost::mysql::detail::deserialize_binary_field_int_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 104 · function

```
deserialize_errc boost::mysql::detail::deserialize_binary_field_int_impl(deserialization_context & ctx,field_view & output)
```

AST · строки 104–112

```
106 Объявляет — int_holder<DeserializableType> deser;
107 Объявляет — auto err = deser.deserialize(ctx);
108 Если (err != deserialize_errc::ok)
109   Возвращает err
110 Записывает в output значение field_view(static_cast<TargetType>(deser.value))
111 Возвращает deserialize_errc::ok
```

<a id="sym-1705331"></a>

## boost::mysql::detail::deserialize_binary_field_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 115 · function

```
deserialize_errc boost::mysql::detail::deserialize_binary_field_int(const metadata & meta,deserialization_context & ctx,field_view & output)
```

AST · строки 115–124

```
121 Возвращает meta.is_unsigned() ? deserialize_binary_field_int_impl<std::uint64_t, DeserializableTypeUnsigned>(ctx, output) : deserialize_binary_field_int_impl<std::int64_t, DeserializableTypeSigned>(ctx, output)
```

<a id="sym-1705332"></a>

## boost::mysql::detail::deserialize_binary_field_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 128 · function

```
deserialize_errc boost::mysql::detail::deserialize_binary_field_bit(deserialization_context & ctx,field_view & output)
```

AST · строки 128–135

```
130 Объявляет — string_lenenc buffer;
131 Объявляет — auto err = buffer.deserialize(ctx);
132 Если (err != deserialize_errc::ok)
133   Возвращает err
134 Возвращает deserialize_bit(buffer.value, output)
```

<a id="sym-1705333"></a>

## boost::mysql::detail::deserialize_binary_field_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 139 · function

```
deserialize_errc boost::mysql::detail::deserialize_binary_field_float(deserialization_context & ctx,field_view & output)
```

AST · строки 139–156

```
142 Если (!ctx.enough_size(sizeof(T)))
143   Возвращает deserialize_errc::incomplete_message
146 Объявляет — T v = endian::endian_load<T, sizeof(T), endian::order::little>(ctx.first());
149 Если (std::isnan(v) || std::isinf(v))
150   Возвращает deserialize_errc::protocol_value_error
153 Вызывает ctx.advance(sizeof(T))
154 Записывает в output значение field_view(v)
155 Возвращает deserialize_errc::ok
```

<a id="sym-1705334"></a>

## boost::mysql::detail::deserialize_binary_ymd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 159 · function

```
deserialize_errc boost::mysql::detail::deserialize_binary_ymd(deserialization_context & ctx,date & output)
```

AST · строки 159–181

```
161 Объявляет — using namespace boost::mysql::detail;
163 Объявляет — int2 year{};
164 Объявляет — int1 month{};
165 Объявляет — int1 day{};
168 Объявляет — auto err = ctx.deserialize(year, month, day);
169 Если (err != deserialize_errc::ok)
170   Возвращает err
173 Если (year.value > max_year || month.value > max_month || day.value > max_day)
175   Возвращает deserialize_errc::protocol_value_error
178 Записывает в output значение date(year.value, month.value, day.value)
180 Возвращает deserialize_errc::ok
```

<a id="sym-1705335"></a>

## boost::mysql::detail::deserialize_binary_field_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 183 · function

```
deserialize_errc boost::mysql::detail::deserialize_binary_field_date(deserialization_context & ctx,field_view & output)
```

AST · строки 183–207

```
185 Объявляет — using namespace boost::mysql::detail::binc;
188 Объявляет — int1 length;
189 Объявляет — auto err = length.deserialize(ctx);
190 Если (err != deserialize_errc::ok)
191   Возвращает err
194 Если (length.value < date_sz)
196   Записывает в output значение field_view(date())
197   Возвращает deserialize_errc::ok
201 Объявляет — date d;
202 Записывает в err значение deserialize_binary_ymd(ctx, d)
203 Если (err != deserialize_errc::ok)
204   Возвращает err
205 Записывает в output значение field_view(d)
206 Возвращает deserialize_errc::ok
```

<a id="sym-1705336"></a>

## boost::mysql::detail::deserialize_binary_field_datetime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 209 · function

```
deserialize_errc boost::mysql::detail::deserialize_binary_field_datetime(deserialization_context & ctx,field_view & output)
```

AST · строки 209–262

```
211 Объявляет — using namespace binc;
214 Объявляет — int1 length{};
215 Объявляет — auto err = length.deserialize(ctx);
216 Если (err != deserialize_errc::ok)
217   Возвращает err
221 Объявляет — date d{};
222 Объявляет — int1 hours{};
223 Объявляет — int1 minutes{};
224 Объявляет — int1 seconds{};
225 Объявляет — int4 micros{};
228 Если (length.value >= datetime_d_sz)
230   Записывает в err значение deserialize_binary_ymd(ctx, d)
231   Если (err != deserialize_errc::ok)
232     Возвращает err
236 Если (length.value >= datetime_dhms_sz)
238   Записывает в err значение ctx.deserialize(hours, minutes, seconds)
239   Если (err != deserialize_errc::ok)
240     Возвращает err
244 Если (length.value >= datetime_dhmsu_sz)
246   Записывает в err значение micros.deserialize(ctx)
247   Если (err != deserialize_errc::ok)
248     Возвращает err
252 Если (hours.value > max_hour || minutes.value > max_min || seconds.value > max_sec || micros.value > max_micro)
255   Возвращает deserialize_errc::protocol_value_error
259 Объявляет — datetime dt(d.year(), d.month(), d.day(), hours.value, minutes.value, seconds.value, micros.value);
260 Записывает в output значение field_view(dt)
261 Возвращает deserialize_errc::ok
```

<a id="sym-1705337"></a>

## boost::mysql::detail::deserialize_binary_field_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 264 · function

```
deserialize_errc boost::mysql::detail::deserialize_binary_field_time(deserialization_context & ctx,field_view & output)
```

AST · строки 264–314

```
266 Объявляет — using namespace boost::mysql::detail;
267 Объявляет — using namespace boost::mysql::detail::binc;
270 Объявляет — int1 length{};
271 Объявляет — auto err = length.deserialize(ctx);
272 Если (err != deserialize_errc::ok)
273   Возвращает err
276 Объявляет — int1 is_negative{};
277 Объявляет — int4 num_days{};
278 Объявляет — int1 hours{};
279 Объявляет — int1 minutes{};
280 Объявляет — int1 seconds{};
281 Объявляет — int4 microseconds{};
284 Если (length.value >= time_dhms_sz)
286   Записывает в err значение ctx.deserialize(is_negative, num_days, hours, minutes, seconds)
287   Если (err != deserialize_errc::ok)
288     Возвращает err
292 Если (length.value >= time_dhmsu_sz)
294   Записывает в err значение microseconds.deserialize(ctx)
295   Если (err != deserialize_errc::ok)
296     Возвращает err
300 Объявляет — constexpr std::size_t time_max_days = 34;
301 Если (num_days.value > time_max_days || hours.value > max_hour || minutes.value > max_min || seconds.value > max_sec || microseconds.value > max_micro)
304   Возвращает deserialize_errc::protocol_value_error
308 Записывает в output значение field_view(boost::mysql::time( (is_negative.value ? -1 : 1) * (days(num_days.value) + std::chrono::hours(hours.value) + std::chrono::minutes(minutes.value) + std::chrono::seconds(seconds.value) + std::chrono::microseconds(microseconds.value)) ))
313 Возвращает deserialize_errc::ok
```

<a id="sym-1705338"></a>

## boost::mysql::detail::serialize_binary_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 320 · function

```
void boost::mysql::detail::serialize_binary_float(serialization_context & ctx,T input)
```

AST · строки 320–325

```
322 Объявляет — std::array<std::uint8_t, sizeof(T)> buffer{};
323 Вызывает boost::endian::endian_store<T, sizeof(T), boost::endian::order::little>(buffer.data(), input)
324 Вызывает ctx.add(buffer)
```

<a id="sym-1705339"></a>

## boost::mysql::detail::serialize_binary_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 327 · function

```
void boost::mysql::detail::serialize_binary_date(serialization_context & ctx,const date & input)
```

AST · строки 327–335

```
329 Вызывает ctx.serialize_fixed( int1{static_cast<std::uint8_t>(binc::date_sz)}, int2{input.year()}, int1{input.month()}, int1{input.day()} )
```

<a id="sym-1705340"></a>

## boost::mysql::detail::serialize_binary_datetime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 337 · function

```
void boost::mysql::detail::serialize_binary_datetime(serialization_context & ctx,const datetime & input)
```

AST · строки 337–349

```
339 Вызывает ctx.serialize_fixed( int1{static_cast<std::uint8_t>(binc::datetime_dhmsu_sz)}, int2{input.year()}, int1{input.month()}, int1{input.day()}, int1{input.hour()}, int1{input.minute()}, int1{input.second()}, int4{input.microsecond()} )
```

<a id="sym-1705341"></a>

## boost::mysql::detail::serialize_binary_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 351 · function

```
void boost::mysql::detail::serialize_binary_time(serialization_context & ctx,const boost::mysql::time & input)
```

AST · строки 351–379

```
353 Объявляет — using namespace binc;
354 Объявляет — using boost::mysql::days;
355 Объявляет — using std::chrono::duration_cast;
356 Объявляет — using std::chrono::hours;
357 Объявляет — using std::chrono::microseconds;
358 Объявляет — using std::chrono::minutes;
359 Объявляет — using std::chrono::seconds;
362 Объявляет — auto num_micros = duration_cast<microseconds>(input % seconds(1));
363 Объявляет — auto num_secs = duration_cast<seconds>(input % minutes(1) - num_micros);
364 Объявляет — auto num_mins = duration_cast<minutes>(input % hours(1) - num_secs);
365 Объявляет — auto num_hours = duration_cast<hours>(input % days(1) - num_mins);
366 Объявляет — auto num_days = duration_cast<days>(input - num_hours);
367 Объявляет — auto is_negative = (input.count() < 0) ? 1 : 0;
370 Вызывает ctx.serialize_fixed( int1{static_cast<std::uint8_t>(time_dhmsu_sz)}, int1{static_cast<std::uint8_t>(is_negative)}, int4{static_cast<std::uint32_t>(std::abs(num_days.count()))}, int1{static_cast<std::uint8_t>(std::abs(num_hours.count()))}, int1{static_cast<std::uint8_t>(std::abs(num_mins.count()))}, int1{static_cast<std::uint8_t>(std::abs(num_secs.count()))}, int4{static_cast<std::uint32_t>(std::abs(num_micros.count()))} )
```

<a id="sym-1705342"></a>

## boost::mysql::detail::deserialize_binary_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 385 · function

```
boost::mysql::detail::deserialize_errc boost::mysql::detail::deserialize_binary_field(deserialization_context & ctx,const metadata & meta,field_view & output)
```

Границы Ctags · строки 385–425

```
391 Выбор ветви — switch (meta.type())
393   Ветка column_type::tinyint
394     Возвращает deserialize_binary_field_int<std::uint8_t, std::int8_t>(meta, ctx, output)
395   Ветка column_type::smallint
396   Ветка column_type::year
397     Возвращает deserialize_binary_field_int<std::uint16_t, std::int16_t>(meta, ctx, output)
398   Ветка column_type::mediumint
399   Ветка column_type::int_
400     Возвращает deserialize_binary_field_int<std::uint32_t, std::int32_t>(meta, ctx, output)
401   Ветка column_type::bigint
402     Возвращает deserialize_binary_field_int<std::uint64_t, std::int64_t>(meta, ctx, output)
403   Ветка column_type::bit
403     Возвращает deserialize_binary_field_bit(ctx, output)
404   Ветка column_type::float_
404     Возвращает deserialize_binary_field_float<float>(ctx, output)
405   Ветка column_type::double_
405     Возвращает deserialize_binary_field_float<double>(ctx, output)
406   Ветка column_type::timestamp
407   Ветка column_type::datetime
407     Возвращает deserialize_binary_field_datetime(ctx, output)
408   Ветка column_type::date
408     Возвращает deserialize_binary_field_date(ctx, output)
409   Ветка column_type::time
409     Возвращает deserialize_binary_field_time(ctx, output)
411   Ветка column_type::char_
412   Ветка column_type::varchar
413   Ветка column_type::text
414   Ветка column_type::enum_
415   Ветка column_type::set
416   Ветка column_type::decimal
417   Ветка column_type::json
417     Возвращает deserialize_binary_field_string(ctx, output, false)
419   Ветка column_type::binary
420   Ветка column_type::varbinary
421   Ветка column_type::blob
422   Ветка column_type::geometry
423   Ветка default
423     Возвращает deserialize_binary_field_string(ctx, output, true)
```

<a id="sym-1705343"></a>

## boost::mysql::detail::serialize_binary_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/binary_protocol.hpp, строка 427 · function

```
void boost::mysql::detail::serialize_binary_field(serialization_context & ctx,field_view input)
```

Границы Ctags · строки 427–443

```
429 Выбор ветви — switch (input.kind())
431   Ветка field_kind::null
431     Выходит из ближайшего цикла или switch — break;
432   Ветка field_kind::int64
432     Вызывает sint8{input.get_int64()}.serialize(ctx)
432     Выходит из ближайшего цикла или switch — break;
433   Ветка field_kind::uint64
433     Вызывает int8{input.get_uint64()}.serialize(ctx)
433     Выходит из ближайшего цикла или switch — break;
434   Ветка field_kind::string
434     Вызывает string_lenenc{input.get_string()}.serialize(ctx)
434     Выходит из ближайшего цикла или switch — break;
435   Ветка field_kind::blob
435     Вызывает string_lenenc{to_string(input.get_blob())}.serialize(ctx)
435     Выходит из ближайшего цикла или switch — break;
436   Ветка field_kind::float_
436     Вызывает serialize_binary_float(ctx, input.get_float())
436     Выходит из ближайшего цикла или switch — break;
437   Ветка field_kind::double_
437     Вызывает serialize_binary_float(ctx, input.get_double())
437     Выходит из ближайшего цикла или switch — break;
438   Ветка field_kind::date
438     Вызывает serialize_binary_date(ctx, input.get_date())
438     Выходит из ближайшего цикла или switch — break;
439   Ветка field_kind::datetime
439     Вызывает serialize_binary_datetime(ctx, input.get_datetime())
439     Выходит из ближайшего цикла или switch — break;
440   Ветка field_kind::time
440     Вызывает serialize_binary_time(ctx, input.get_time())
440     Выходит из ближайшего цикла или switch — break;
441   Ветка default
441     Вызывает BOOST_ASSERT(false)
441     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1705344"></a>

## boost::mysql::detail::deserialize_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/bit_deserialization.hpp, строка 29 · function

```
deserialize_errc boost::mysql::detail::deserialize_bit(string_view from,field_view & to)
```

AST · строки 29–41

```
31 Объявляет — std::size_t num_bytes = from.size();
32 Если (num_bytes < 1 || num_bytes > 8)
34   Возвращает deserialize_errc::protocol_value_error
36 Объявляет — unsigned char temp[8]{};
37 Объявляет — unsigned char* dest = temp + sizeof(temp) - num_bytes;
38 Вызывает std::memcpy(dest, from.data(), num_bytes)
39 Записывает в to значение field_view(endian::load_big_u64(temp))
40 Возвращает deserialize_errc::ok
```

<a id="sym-1705345"></a>

## boost::mysql::detail::to_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 35 · function

```
error_code boost::mysql::detail::to_error_code(deserialize_errc v)
```

AST · строки 35–45

```
37 Выбор ветви — switch (v)
39   Ветка deserialize_errc::ok
39     Возвращает error_code()
40   Ветка deserialize_errc::incomplete_message
40     Возвращает error_code(client_errc::incomplete_message)
41   Ветка deserialize_errc::protocol_value_error
41     Возвращает error_code(client_errc::protocol_value_error)
42   Ветка deserialize_errc::server_unsupported
42     Возвращает error_code(client_errc::server_unsupported)
43   Ветка default
43     Вызывает BOOST_ASSERT(false)
43     Возвращает error_code()
```

<a id="sym-1705346"></a>

## boost::mysql::detail::deserialization_context::deserialization_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 53 · function

```
boost::mysql::detail::deserialization_context::deserialization_context(span<const std::uint8_t> data)
```

AST · строки 53–56

```
54 Инициализирует — : first_(data.data()), last_(first_ + data.size())
55 Пустое тело функции.
```

<a id="sym-1705347"></a>

## boost::mysql::detail::deserialization_context::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 57 · function

```
const std::uint8_t * boost::mysql::detail::deserialization_context::first() const
```

AST · строки 57–57

```
57 Возвращает first_
```

<a id="sym-1705348"></a>

## boost::mysql::detail::deserialization_context::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 58 · function

```
const std::uint8_t * boost::mysql::detail::deserialization_context::last() const
```

AST · строки 58–58

```
58 Возвращает last_
```

<a id="sym-1705349"></a>

## boost::mysql::detail::deserialization_context::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 59 · function

```
std::size_t boost::mysql::detail::deserialization_context::size() const
```

AST · строки 59–59

```
59 Возвращает last_ - first_
```

<a id="sym-1705350"></a>

## boost::mysql::detail::deserialization_context::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 60 · function

```
void boost::mysql::detail::deserialization_context::advance(std::size_t sz)
```

AST · строки 60–64

```
62 Обновляет first_ операцией += с sz
63 Вызывает BOOST_ASSERT(last_ >= first_)
```

<a id="sym-1705351"></a>

## boost::mysql::detail::deserialization_context::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 65 · function

```
void boost::mysql::detail::deserialization_context::rewind(std::size_t sz)
```

AST · строки 65–65

```
65 Обновляет first_ операцией -= с sz
```

<a id="sym-1705352"></a>

## boost::mysql::detail::deserialization_context::enough_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 66 · function

```
bool boost::mysql::detail::deserialization_context::enough_size(std::size_t required_size) const
```

AST · строки 66–66

```
66 Возвращает size() >= required_size
```

<a id="sym-1705353"></a>

## boost::mysql::detail::deserialization_context::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 67 · function

```
string_view boost::mysql::detail::deserialization_context::get_string(std::size_t sz) const
```

AST · строки 67–70

```
69 Возвращает string_view(reinterpret_cast<const char*>(first_), sz)
```

<a id="sym-1705354"></a>

## boost::mysql::detail::deserialization_context::check_extra_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 71 · function

```
error_code boost::mysql::detail::deserialization_context::check_extra_bytes() const
```

AST · строки 71–74

```
73 Возвращает last_ == first_ ? error_code() : error_code(client_errc::extra_bytes)
```

<a id="sym-1705355"></a>

## boost::mysql::detail::deserialization_context::to_span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 76 · function

```
span<const std::uint8_t> boost::mysql::detail::deserialization_context::to_span() const
```

AST · строки 76–76

```
76 Возвращает span<const std::uint8_t>(first_, last_)
```

<a id="sym-1705356"></a>

## boost::mysql::detail::deserialization_context::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 78 · function

```
deserialize_errc boost::mysql::detail::deserialization_context::deserialize()
```

AST · строки 78–78

```
78 Возвращает deserialize_errc::ok
```

<a id="sym-1705357"></a>

## boost::mysql::detail::deserialization_context::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/deserialization_context.hpp, строка 81 · function

```
deserialize_errc boost::mysql::detail::deserialization_context::deserialize(Deserializable1 & value1,Deserializable2 &...args)
```

AST · строки 81–89

```
83 Объявляет — deserialize_errc err = value1.deserialize(*this);
84 Если (err == deserialize_errc::ok)
86   Записывает в err значение deserialize(args...)
88 Возвращает err
```

<a id="sym-1705358"></a>

## boost::mysql::detail::null_bitmap_parser::null_bitmap_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/null_bitmap.hpp, строка 37 · function

```
boost::mysql::detail::null_bitmap_parser::null_bitmap_parser(std::size_t num_fields)
```

AST · строки 37–37

```
37 Инициализирует — : num_fields_{num_fields}
37 Пустое тело функции.
```

<a id="sym-1705359"></a>

## boost::mysql::detail::null_bitmap_parser::byte_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/null_bitmap.hpp, строка 38 · function

```
std::size_t boost::mysql::detail::null_bitmap_parser::byte_count() const
```

AST · строки 38–38

```
38 Возвращает (num_fields_ + 7 + binary_row_null_bitmap_offset) / 8
```

<a id="sym-1705360"></a>

## boost::mysql::detail::null_bitmap_parser::is_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/null_bitmap.hpp, строка 39 · function

```
bool boost::mysql::detail::null_bitmap_parser::is_null(const std::uint8_t * first,std::size_t field_pos) const
```

AST · строки 39–46

```
41 Вызывает BOOST_ASSERT(field_pos < num_fields_)
43 Объявляет — std::size_t byte_pos = (field_pos + binary_row_null_bitmap_offset) / 8;
44 Объявляет — std::size_t bit_pos = (field_pos + binary_row_null_bitmap_offset) % 8;
45 Возвращает first[byte_pos] & (1 << bit_pos)
```

<a id="sym-1705361"></a>

## boost::mysql::detail::null_bitmap_generator::null_bitmap_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/null_bitmap.hpp, строка 55 · function

```
boost::mysql::detail::null_bitmap_generator::null_bitmap_generator(span<const field_view> fields)
```

AST · строки 55–55

```
55 Инициализирует — : fields_(fields)
55 Пустое тело функции.
```

<a id="sym-1705362"></a>

## boost::mysql::detail::null_bitmap_generator::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/null_bitmap.hpp, строка 56 · function

```
bool boost::mysql::detail::null_bitmap_generator::done() const
```

AST · строки 56–56

```
56 Возвращает current_ == fields_.size()
```

<a id="sym-1705363"></a>

## boost::mysql::detail::null_bitmap_generator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/null_bitmap.hpp, строка 57 · function

```
std::uint8_t boost::mysql::detail::null_bitmap_generator::next()
```

AST · строки 57–79

```
59 Вызывает BOOST_ASSERT(current_ < fields_.size())
61 Объявляет — std::uint8_t res = 0;
64 Объявляет — const std::size_t max_i = (std::min)(fields_.size(), current_ + 8u);
65 Цикл — for (std::size_t i = current_; i < max_i; ++i)
67   Если (fields_[i].is_null())
69     Объявляет — const auto bit_pos = i % 8;
70     Обновляет res операцией |= с (1 << bit_pos)
75 Записывает в current_ значение max_i
78 Возвращает res
```

<a id="sym-1705364"></a>

## boost::mysql::detail::compute_column_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_field_type.hpp, строка 52 · prototype

```
column_type boost::mysql::detail::compute_column_type(protocol_field_type protocol_type,std::uint16_t flags,std::uint16_t collation)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705368)

<a id="sym-1705365"></a>

## boost::mysql::detail::compute_field_type_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_field_type.hpp, строка 72 · function

```
column_type boost::mysql::detail::compute_field_type_string(std::uint16_t flags,std::uint16_t collation)
```

AST · строки 72–82

```
74 Если (flags & column_flags::set)
75   Возвращает column_type::set
76 Иначе
76   Если (flags & column_flags::enum_)
77     Возвращает column_type::enum_
78   Иначе
78     Если (collation == binary_collation)
79       Возвращает column_type::binary
80     Иначе
81       Возвращает column_type::char_
```

<a id="sym-1705366"></a>

## boost::mysql::detail::compute_field_type_var_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_field_type.hpp, строка 84 · function

```
column_type boost::mysql::detail::compute_field_type_var_string(std::uint16_t collation)
```

AST · строки 84–87

```
86 Возвращает collation == binary_collation ? column_type::varbinary : column_type::varchar
```

<a id="sym-1705367"></a>

## boost::mysql::detail::compute_field_type_blob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_field_type.hpp, строка 89 · function

```
column_type boost::mysql::detail::compute_field_type_blob(std::uint16_t collation)
```

AST · строки 89–92

```
91 Возвращает collation == binary_collation ? column_type::blob : column_type::text
```

<a id="sym-1705368"></a>

## boost::mysql::detail::compute_column_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_field_type.hpp, строка 98 · function

```
boost::mysql::column_type boost::mysql::detail::compute_column_type(protocol_field_type protocol_type,std::uint16_t flags,std::uint16_t collation)
```

Границы Ctags · строки 98–138

```
108 Выбор ветви — switch (protocol_type)
110   Ветка protocol_field_type::decimal
111   Ветка protocol_field_type::newdecimal
111     Возвращает column_type::decimal
112   Ветка protocol_field_type::geometry
112     Возвращает column_type::geometry
113   Ветка protocol_field_type::tiny
113     Возвращает column_type::tinyint
114   Ветка protocol_field_type::short_
114     Возвращает column_type::smallint
115   Ветка protocol_field_type::int24
115     Возвращает column_type::mediumint
116   Ветка protocol_field_type::long_
116     Возвращает column_type::int_
117   Ветка protocol_field_type::longlong
117     Возвращает column_type::bigint
118   Ветка protocol_field_type::float_
118     Возвращает column_type::float_
119   Ветка protocol_field_type::double_
119     Возвращает column_type::double_
120   Ветка protocol_field_type::bit
120     Возвращает column_type::bit
121   Ветка protocol_field_type::date
121     Возвращает column_type::date
122   Ветка protocol_field_type::datetime
122     Возвращает column_type::datetime
123   Ветка protocol_field_type::timestamp
123     Возвращает column_type::timestamp
124   Ветка protocol_field_type::time
124     Возвращает column_type::time
125   Ветка protocol_field_type::year
125     Возвращает column_type::year
126   Ветка protocol_field_type::json
126     Возвращает column_type::json
127   Ветка protocol_field_type::enum_
127     Возвращает column_type::enum_
128   Ветка protocol_field_type::set
128     Возвращает column_type::set
129   Ветка protocol_field_type::string
129     Возвращает compute_field_type_string(flags, collation)
130   Ветка protocol_field_type::varchar
131   Ветка protocol_field_type::var_string
131     Возвращает compute_field_type_var_string(collation)
132   Ветка protocol_field_type::tiny_blob
133   Ветка protocol_field_type::medium_blob
134   Ветка protocol_field_type::long_blob
135   Ветка protocol_field_type::blob
135     Возвращает compute_field_type_blob(collation)
136   Ветка default
136     Возвращает column_type::unknown
```

<a id="sym-1705369"></a>

## boost::mysql::detail::int_holder::serialize_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 37 · function

```
void boost::mysql::detail::int_holder::serialize_fixed(std::uint8_t * to) const
```

AST · строки 37–40

```
39 Вызывает endian::endian_store<IntType, sizeof(IntType), endian::order::little>(to, value)
```

<a id="sym-1705370"></a>

## boost::mysql::detail::int_holder::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 42 · function

```
void boost::mysql::detail::int_holder::serialize(serialization_context & ctx) const
```

Передаёт управление ctx.serialize_fixed с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает ctx.serialize_fixed(*this)
```

<a id="sym-1705371"></a>

## boost::mysql::detail::int_holder::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 44 · function

```
deserialize_errc boost::mysql::detail::int_holder::deserialize(deserialization_context & ctx)
```

AST · строки 44–54

```
46 Объявляет — constexpr std::size_t sz = sizeof(IntType);
47 Если (!ctx.enough_size(sz))
49   Возвращает deserialize_errc::incomplete_message
51 Записывает в value значение endian::endian_load<IntType, sz, boost::endian::order::little>(ctx.first())
52 Вызывает ctx.advance(sz)
53 Возвращает deserialize_errc::ok
```

<a id="sym-1705372"></a>

## boost::mysql::detail::int3::serialize_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 70 · function

```
void boost::mysql::detail::int3::serialize_fixed(std::uint8_t * to) const
```

Передаёт управление endian::store_little_u24 с аргументами to, value. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает endian::store_little_u24(to, value)
```

<a id="sym-1705373"></a>

## boost::mysql::detail::int3::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 72 · function

```
void boost::mysql::detail::int3::serialize(serialization_context & ctx) const
```

Передаёт управление ctx.serialize_fixed с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает ctx.serialize_fixed(*this)
```

<a id="sym-1705374"></a>

## boost::mysql::detail::int3::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 74 · function

```
deserialize_errc boost::mysql::detail::int3::deserialize(deserialization_context & ctx)
```

AST · строки 74–81

```
76 Если (!ctx.enough_size(3))
77   Возвращает deserialize_errc::incomplete_message
78 Записывает в value значение endian::load_little_u24(ctx.first())
79 Вызывает ctx.advance(3)
80 Возвращает deserialize_errc::ok
```

<a id="sym-1705375"></a>

## boost::mysql::detail::int_lenenc::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 88 · function

```
void boost::mysql::detail::int_lenenc::serialize(serialization_context & ctx) const
```

AST · строки 88–112

```
90 Если (value < 251)
92   Вызывает ctx.add(static_cast<std::uint8_t>(value))
94 Иначе
94   Если (value < 0x10000)
96     Вызывает ctx.serialize_fixed( int1{static_cast<std::uint8_t>(0xfc)}, int2{static_cast<std::uint16_t>(value)} )
101   Иначе
101     Если (value < 0x1000000)
103       Вызывает ctx.serialize_fixed( int1{static_cast<std::uint8_t>(0xfd)}, int3{static_cast<std::uint32_t>(value)} )
108     Иначе
110       Вызывает ctx.serialize_fixed(int1{static_cast<std::uint8_t>(0xfe)}, int8{value})
```

<a id="sym-1705376"></a>

## boost::mysql::detail::int_lenenc::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 114 · function

```
deserialize_errc boost::mysql::detail::int_lenenc::deserialize(deserialization_context & ctx)
```

AST · строки 114–147

```
116 Объявляет — int1 first_byte{};
117 Объявляет — auto err = first_byte.deserialize(ctx);
118 Если (err != deserialize_errc::ok)
120   Возвращает err
123 Если (first_byte.value == 0xfc)
125   Объявляет — int2 int2_value{};
126   Записывает в err значение int2_value.deserialize(ctx)
127   Записывает в value значение int2_value.value
129 Иначе
129   Если (first_byte.value == 0xfd)
131     Объявляет — int3 int3_value{};
132     Записывает в err значение int3_value.deserialize(ctx)
133     Записывает в value значение int3_value.value
135   Иначе
135     Если (first_byte.value == 0xfe)
137       Объявляет — int8 int8_value{};
138       Записывает в err значение int8_value.deserialize(ctx)
139       Записывает в value значение int8_value.value
141     Иначе
143       Записывает в err значение deserialize_errc::ok
144       Записывает в value значение first_byte.value
146 Возвращает err
```

<a id="sym-1705377"></a>

## boost::mysql::detail::string_null::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 154 · function

```
void boost::mysql::detail::string_null::serialize(serialization_context & ctx) const
```

AST · строки 154–158

```
156 Вызывает ctx.add(to_span(value))
157 Вызывает ctx.add(static_cast<std::uint8_t>(0))
```

<a id="sym-1705378"></a>

## boost::mysql::detail::string_null::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 160 · function

```
deserialize_errc boost::mysql::detail::string_null::deserialize(deserialization_context & ctx)
```

AST · строки 160–171

```
162 Объявляет — auto string_end = std::find(ctx.first(), ctx.last(), 0);
163 Если (string_end == ctx.last())
165   Возвращает deserialize_errc::incomplete_message
167 Объявляет — std::size_t length = string_end - ctx.first();
168 Записывает в value значение ctx.get_string(length)
169 Вызывает ctx.advance(length + 1)
170 Возвращает deserialize_errc::ok
```

<a id="sym-1705379"></a>

## boost::mysql::detail::string_eof::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 178 · function

```
deserialize_errc boost::mysql::detail::string_eof::deserialize(deserialization_context & ctx)
```

AST · строки 178–184

```
180 Объявляет — std::size_t size = ctx.size();
181 Записывает в value значение ctx.get_string(size)
182 Вызывает ctx.advance(size)
183 Возвращает deserialize_errc::ok
```

<a id="sym-1705380"></a>

## boost::mysql::detail::string_eof::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 186 · function

```
void boost::mysql::detail::string_eof::serialize(serialization_context & ctx) const
```

AST · строки 186–186

```
186 Вызывает ctx.add(to_span(value))
```

<a id="sym-1705381"></a>

## boost::mysql::detail::string_lenenc::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 193 · function

```
deserialize_errc boost::mysql::detail::string_lenenc::deserialize(deserialization_context & ctx)
```

AST · строки 193–214

```
195 Объявляет — int_lenenc length;
196 Объявляет — auto err = length.deserialize(ctx);
197 Если (err != deserialize_errc::ok)
199   Возвращает err
201 Если (length.value > (std::numeric_limits<std::size_t>::max)())
203   Возвращает deserialize_errc::protocol_value_error
205 Объявляет — auto len = static_cast<std::size_t>(length.value);
206 Если (!ctx.enough_size(len))
208   Возвращает deserialize_errc::incomplete_message
211 Записывает в value значение ctx.get_string(len)
212 Вызывает ctx.advance(len)
213 Возвращает deserialize_errc::ok
```

<a id="sym-1705382"></a>

## boost::mysql::detail::string_lenenc::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 216 · function

```
void boost::mysql::detail::string_lenenc::serialize(serialization_context & ctx) const
```

AST · строки 216–220

```
218 Вызывает ctx.serialize(int_lenenc{value.size()})
219 Вызывает ctx.add(to_span(value))
```

<a id="sym-1705383"></a>

## boost::mysql::detail::string_fixed::serialize_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 231 · function

```
void boost::mysql::detail::string_fixed::serialize_fixed(std::uint8_t * to) const
```

AST · строки 231–231

```
231 Вызывает std::memcpy(to, value.data(), N)
```

<a id="sym-1705384"></a>

## boost::mysql::detail::string_fixed::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 233 · function

```
void boost::mysql::detail::string_fixed::serialize(serialization_context & ctx) const
```

Передаёт управление ctx.serialize_fixed с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 233–233

```
233 Вызывает ctx.serialize_fixed(*this)
```

<a id="sym-1705385"></a>

## boost::mysql::detail::string_fixed::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/protocol_types.hpp, строка 235 · function

```
deserialize_errc boost::mysql::detail::string_fixed::deserialize(deserialization_context & ctx)
```

AST · строки 235–242

```
237 Если (!ctx.enough_size(N))
238   Возвращает deserialize_errc::incomplete_message
239 Вызывает std::memcpy(value.data(), ctx.first(), N)
240 Вызывает ctx.advance(N)
241 Возвращает deserialize_errc::ok
```

<a id="sym-1705386"></a>

## boost::mysql::detail::serialization_context::framing_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 53 · function

```
bool boost::mysql::detail::serialization_context::framing_enabled() const
```

Результат определяет оператор != для левого операнда max_frame_size_ и правого операнда disable_framing.

AST · строки 53–53

```
53 Возвращает max_frame_size_ != disable_framing
```

<a id="sym-1705387"></a>

## boost::mysql::detail::serialization_context::append_to_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 55 · function

```
void boost::mysql::detail::serialization_context::append_to_buffer(span<const std::uint8_t> contents)
```

AST · строки 55–64

```
58 Если (buffer_.size() + contents.size() > max_buffer_size_)
59   Вызывает add_error(client_errc::max_buffer_size_exceeded)
62 Если (!err_)
63   Вызывает buffer_.insert(buffer_.end(), contents.begin(), contents.end())
```

<a id="sym-1705388"></a>

## boost::mysql::detail::serialization_context::append_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 66 · function

```
void boost::mysql::detail::serialization_context::append_header()
```

Передаёт управление append_to_buffer с аргументами std::array<std::uint8_t, frame_header_size>{}. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает append_to_buffer(std::array<std::uint8_t, frame_header_size>{})
```

<a id="sym-1705389"></a>

## boost::mysql::detail::serialization_context::add_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 68 · function

```
void boost::mysql::detail::serialization_context::add_impl(span<const std::uint8_t> content)
```

AST · строки 68–89

```
71 Объявляет — std::size_t content_offset = 0;
72 Цикл с условием — while (content_offset < content.size())
75   Вызывает BOOST_ASSERT(next_header_offset_ > buffer_.size())
76   Объявляет — auto remaining_content = static_cast<std::size_t>(content.size() - content_offset);
77   Объявляет — auto remaining_frame = static_cast<std::size_t>(next_header_offset_ - buffer_.size());
78   Объявляет — auto size_to_write = (std::min)(remaining_content, remaining_frame);
79   Вызывает append_to_buffer(content.subspan(content_offset, size_to_write))
80   Обновляет content_offset операцией += с size_to_write
83   Если (buffer_.size() == next_header_offset_)
85     Вызывает append_header()
86     Обновляет next_header_offset_ операцией += с (max_frame_size_ + frame_header_size)
```

<a id="sym-1705390"></a>

## boost::mysql::detail::serialization_context::fixed_total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 92 · function

```
std::size_t boost::mysql::detail::serialization_context::fixed_total_size(Serializable,Rest...rest)
```

AST · строки 92–95

```
94 Возвращает Serializable::size + fixed_total_size(rest...)
```

<a id="sym-1705391"></a>

## boost::mysql::detail::serialization_context::fixed_total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 97 · function

```
std::size_t boost::mysql::detail::serialization_context::fixed_total_size()
```

AST · строки 97–97

```
97 Возвращает 0u
```

<a id="sym-1705392"></a>

## boost::mysql::detail::serialization_context::serialize_fixed_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 100 · function

```
void boost::mysql::detail::serialization_context::serialize_fixed_impl(std::uint8_t * it,Serializable serializable,Rest...rest)
```

AST · строки 100–104

```
102 Вызывает serializable.serialize_fixed(it)
103 Вызывает serialize_fixed_impl(it + Serializable::size, rest...)
```

<a id="sym-1705393"></a>

## boost::mysql::detail::serialization_context::serialize_fixed_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 106 · function

```
void boost::mysql::detail::serialization_context::serialize_fixed_impl(std::uint8_t *)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1705394"></a>

## boost::mysql::detail::serialization_context::serialization_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 109 · function

```
boost::mysql::detail::serialization_context::serialization_context(std::vector<std::uint8_t> & buff,std::size_t max_buffer_size=static_cast<std::size_t> (-1),std::size_t max_frame_size=max_packet_size)
```

AST · строки 109–125

```
114 Инициализирует — : buffer_(buff), max_buffer_size_(max_buffer_size), max_frame_size_(max_frame_size), next_header_offset_( framing_enabled() ? buffer_.size() + max_frame_size_ + frame_header_size : static_cast<std::size_t>(-1) )
123 Если (framing_enabled())
124   Вызывает append_header()
```

<a id="sym-1705395"></a>

## boost::mysql::detail::serialization_context::next_header_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 128 · function

```
std::size_t boost::mysql::detail::serialization_context::next_header_offset() const
```

AST · строки 128–128

```
128 Возвращает next_header_offset_
```

<a id="sym-1705396"></a>

## boost::mysql::detail::serialization_context::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 130 · function

```
void boost::mysql::detail::serialization_context::add(std::uint8_t value)
```

Передаёт управление add_impl с аргументами {&value, 1}. Сам вызов записан как отдельная инструкция.

AST · строки 130–130

```
130 Вызывает add_impl({&value, 1})
```

<a id="sym-1705397"></a>

## boost::mysql::detail::serialization_context::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 133 · function

```
void boost::mysql::detail::serialization_context::add(span<const std::uint8_t> content)
```

Передаёт управление add_impl с аргументами content. Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает add_impl(content)
```

<a id="sym-1705398"></a>

## boost::mysql::detail::serialization_context::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 136 · function

```
void boost::mysql::detail::serialization_context::append(const char * content,std::size_t size)
```

AST · строки 136–139

```
138 Вызывает add({reinterpret_cast<const std::uint8_t*>(content), size})
```

<a id="sym-1705399"></a>

## boost::mysql::detail::serialization_context::add_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 142 · function

```
void boost::mysql::detail::serialization_context::add_error(error_code ec)
```

AST · строки 142–146

```
144 Если (!err_)
145   Записывает в err_ значение ec
```

<a id="sym-1705400"></a>

## boost::mysql::detail::serialization_context::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 148 · function

```
error_code boost::mysql::detail::serialization_context::error() const
```

AST · строки 148–148

```
148 Возвращает err_
```

<a id="sym-1705401"></a>

## boost::mysql::detail::serialization_context::write_frame_headers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 151 · function

```
std::uint8_t boost::mysql::detail::serialization_context::write_frame_headers(std::uint8_t seqnum,std::size_t initial_offset)
```

AST · строки 151–181

```
153 Вызывает BOOST_ASSERT(framing_enabled())
154 Вызывает BOOST_ASSERT(!err_)
155 Вызывает BOOST_ASSERT(initial_offset < buffer_.size())
158 Объявляет — std::size_t offset = initial_offset;
159 Цикл с условием — while (offset < buffer_.size())
162   Объявляет — std::size_t frame_first = offset + frame_header_size;
163   Объявляет — std::size_t frame_last = (std::min)(frame_first + max_frame_size_, buffer_.size());
164   Объявляет — auto frame_size = static_cast<std::uint32_t>(frame_last - frame_first);
167   Вызывает BOOST_ASSERT(frame_first <= buffer_.size())
168   Вызывает serialize_frame_header( span<std::uint8_t, frame_header_size>(buffer_.data() + offset, frame_header_size), frame_header{frame_size, seqnum++} )
174   Записывает в offset значение frame_last
178 Вызывает BOOST_ASSERT(offset == buffer_.size())
180 Возвращает seqnum
```

<a id="sym-1705402"></a>

## boost::mysql::detail::serialization_context::serialize_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 187 · function

```
void boost::mysql::detail::serialization_context::serialize_fixed(Serializable...s)
```

AST · строки 187–192

```
189 Объявляет — std::array<std::uint8_t, fixed_total_size(Serializable{}...)> buff;
190 Вызывает serialize_fixed_impl(buff.data(), s...)
191 Вызывает add(buff)
```

<a id="sym-1705403"></a>

## boost::mysql::detail::serialization_context::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/serialization_context.hpp, строка 196 · function

```
void boost::mysql::detail::serialization_context::serialize(Serializable...s)
```

AST · строки 196–200

```
198 Объявляет — int dummy[] = {(s.serialize(*this), 0)...};
199 Вызывает ignore_unused(dummy)
```

<a id="sym-1705404"></a>

## boost::mysql::detail::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/span_string.hpp, строка 21 · function

```
string_view boost::mysql::detail::to_string(span<const std::uint8_t> v)
```

AST · строки 21–24

```
23 Возвращает string_view(reinterpret_cast<const char*>(v.data()), v.size())
```

<a id="sym-1705405"></a>

## boost::mysql::detail::to_span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/span_string.hpp, строка 25 · function

```
span<const std::uint8_t> boost::mysql::detail::to_span(string_view v)
```

AST · строки 25–28

```
27 Возвращает span<const std::uint8_t>(reinterpret_cast<const std::uint8_t*>(v.data()), v.size())
```

<a id="sym-1705406"></a>

## boost::mysql::detail::deserialize_text_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 37 · prototype

```
deserialize_errc boost::mysql::detail::deserialize_text_field(string_view from,const metadata & meta,field_view & output)
```

[Разбор связанной реализации](symbols-1706.md#sym-1705419)

<a id="sym-1705407"></a>

## boost::mysql::detail::deserialize_text_value_int_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 57 · function

```
deserialize_errc boost::mysql::detail::deserialize_text_value_int_impl(string_view from,field_view & to)
```

AST · строки 57–74

```
60 Объявляет — const char* begin = from.data();
61 Объявляет — const char* end = begin + from.size();
64 Объявляет — T v;
65 Объявляет — auto res = charconv::from_chars(from.data(), from.data() + from.size(), v);
68 Если (res.ec != std::errc() || res.ptr != end)
69   Возвращает deserialize_errc::protocol_value_error
72 Записывает в to значение field_view(v)
73 Возвращает deserialize_errc::ok
```

<a id="sym-1705408"></a>

## boost::mysql::detail::deserialize_text_value_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 76 · function

```
deserialize_errc boost::mysql::detail::deserialize_text_value_int(string_view from,field_view & to,const metadata & meta)
```

AST · строки 76–80

```
78 Возвращает meta.is_unsigned() ? deserialize_text_value_int_impl<std::uint64_t>(from, to) : deserialize_text_value_int_impl<std::int64_t>(from, to)
```

<a id="sym-1705409"></a>

## boost::mysql::detail::deserialize_text_value_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 84 · function

```
deserialize_errc boost::mysql::detail::deserialize_text_value_float(string_view from,field_view & to)
```

AST · строки 84–101

```
87 Объявляет — const char* begin = from.data();
88 Объявляет — const char* end = begin + from.size();
91 Объявляет — T val;
92 Объявляет — auto res = charconv::from_chars(begin, end, val);
95 Если (res.ec != std::errc() || res.ptr != end || std::isnan(val) || std::isinf(val))
96   Возвращает deserialize_errc::protocol_value_error
99 Записывает в to значение field_view(val)
100 Возвращает deserialize_errc::ok
```

<a id="sym-1705410"></a>

## boost::mysql::detail::deserialize_text_value_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 104 · function

```
deserialize_errc boost::mysql::detail::deserialize_text_value_string(string_view from,field_view & to)
```

AST · строки 104–108

```
106 Записывает в to значение field_view(from)
107 Возвращает deserialize_errc::ok
```

<a id="sym-1705411"></a>

## boost::mysql::detail::deserialize_text_value_blob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 110 · function

```
deserialize_errc boost::mysql::detail::deserialize_text_value_blob(string_view from,field_view & to)
```

AST · строки 110–114

```
112 Записывает в to значение field_view(to_span(from))
113 Возвращает deserialize_errc::ok
```

<a id="sym-1705412"></a>

## boost::mysql::detail::deserialize_fixed_width_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 118 · function

```
deserialize_errc boost::mysql::detail::deserialize_fixed_width_number(const char * & it,const char * end,IntType & to,std::size_t size)
```

AST · строки 118–130

```
125 Объявляет — auto res = charconv::from_chars(it, end, to);
126 Если (res.ec != std::errc() || res.ptr != it + size)
127   Возвращает deserialize_errc::protocol_value_error
128 Записывает в it значение res.ptr
129 Возвращает deserialize_errc::ok
```

<a id="sym-1705413"></a>

## boost::mysql::detail::check_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 132 · function

```
deserialize_errc boost::mysql::detail::check_separator(const char * & it,const char * end,char sep)
```

AST · строки 132–137

```
134 Если (it == end || *it++ != sep)
135   Возвращает deserialize_errc::protocol_value_error
136 Возвращает deserialize_errc::ok
```

<a id="sym-1705414"></a>

## boost::mysql::detail::deserialize_text_ymd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 139 · function

```
deserialize_errc boost::mysql::detail::deserialize_text_ymd(const char * & it,const char * end,date & to)
```

AST · строки 139–176

```
142 Объявляет — std::uint16_t year = 0;
143 Объявляет — auto err = deserialize_fixed_width_number(it, end, year, 4);
144 Если (err != deserialize_errc::ok)
145   Возвращает err
148 Записывает в err значение check_separator(it, end, '-')
149 Если (err != deserialize_errc::ok)
150   Возвращает err
153 Объявляет — std::uint8_t month = 0;
154 Записывает в err значение deserialize_fixed_width_number(it, end, month, 2)
155 Если (err != deserialize_errc::ok)
156   Возвращает err
159 Записывает в err значение check_separator(it, end, '-')
160 Если (err != deserialize_errc::ok)
161   Возвращает err
164 Объявляет — std::uint8_t day = 0;
165 Записывает в err значение deserialize_fixed_width_number(it, end, day, 2)
166 Если (err != deserialize_errc::ok)
167   Возвращает err
171 Если (year > max_year || month > max_month || day > max_day)
172   Возвращает deserialize_errc::protocol_value_error
174 Записывает в to значение date(year, month, day)
175 Возвращает deserialize_errc::ok
```

<a id="sym-1705415"></a>

## boost::mysql::detail::deserialize_microsecond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 178 · function

```
deserialize_errc boost::mysql::detail::deserialize_microsecond(const char * & it,const char * end,std::uint32_t & output,unsigned decimals)
```

AST · строки 178–220

```
186 Записывает в decimals значение (std::min)(decimals, max_decimals)
188 Если (decimals)
191   Объявляет — auto err = check_separator(it, end, '.');
192   Если (err != deserialize_errc::ok)
193     Возвращает err
201   Если (it + decimals > end)
202     Возвращает deserialize_errc::protocol_value_error
205   Объявляет — char micros_buff[6] = {'0', '0', '0', '0', '0', '0'};
206   Вызывает std::memcpy(micros_buff, it, decimals)
209   Объявляет — const char* buff_begin = micros_buff;
210   Объявляет — const char* buff_end = micros_buff + sizeof(micros_buff);
211   Записывает в err значение deserialize_fixed_width_number(buff_begin, buff_end, output, 6)
212   Если (err != deserialize_errc::ok)
213     Возвращает err
216   Обновляет it операцией += с decimals
219 Возвращает deserialize_errc::ok
```

<a id="sym-1705416"></a>

## boost::mysql::detail::deserialize_text_value_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 222 · function

```
deserialize_errc boost::mysql::detail::deserialize_text_value_date(string_view from,field_view & to)
```

AST · строки 222–241

```
225 Объявляет — const char* it = from.data();
226 Объявляет — const char* end = it + from.size();
229 Объявляет — date d;
230 Объявляет — auto err = deserialize_text_ymd(it, end, d);
231 Если (err != deserialize_errc::ok)
232   Возвращает err
235 Если (it != end)
236   Возвращает deserialize_errc::protocol_value_error
239 Записывает в to значение field_view(d)
240 Возвращает deserialize_errc::ok
```

<a id="sym-1705417"></a>

## boost::mysql::detail::deserialize_text_value_datetime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 243 · function

```
deserialize_errc boost::mysql::detail::deserialize_text_value_datetime(string_view from,field_view & to,const metadata & meta)
```

AST · строки 243–311

```
250 Объявляет — const char* it = from.data();
251 Объявляет — const char* end = it + from.size();
254 Объявляет — date d;
255 Объявляет — auto err = deserialize_text_ymd(it, end, d);
256 Если (err != deserialize_errc::ok)
257   Возвращает err
260 Записывает в err значение check_separator(it, end, ' ')
261 Если (err != deserialize_errc::ok)
262   Возвращает err
265 Объявляет — std::uint8_t hour = 0;
266 Записывает в err значение deserialize_fixed_width_number(it, end, hour, 2)
267 Если (err != deserialize_errc::ok)
268   Возвращает err
271 Записывает в err значение check_separator(it, end, ':')
272 Если (err != deserialize_errc::ok)
273   Возвращает err
276 Объявляет — std::uint8_t minute = 0;
277 Записывает в err значение deserialize_fixed_width_number(it, end, minute, 2)
278 Если (err != deserialize_errc::ok)
279   Возвращает err
282 Записывает в err значение check_separator(it, end, ':')
283 Если (err != deserialize_errc::ok)
284   Возвращает err
287 Объявляет — std::uint8_t second = 0;
288 Записывает в err значение deserialize_fixed_width_number(it, end, second, 2)
289 Если (err != deserialize_errc::ok)
290   Возвращает err
293 Объявляет — std::uint32_t microsecond = 0;
294 Записывает в err значение deserialize_microsecond(it, end, microsecond, meta.decimals())
295 Если (err != deserialize_errc::ok)
296   Возвращает err
299 Если (it != end)
300   Возвращает deserialize_errc::protocol_value_error
304 Если (hour > max_hour || minute > max_min || second > max_sec || microsecond > max_micro)
306   Возвращает deserialize_errc::protocol_value_error
309 Записывает в to значение field_view(datetime(d.year(), d.month(), d.day(), hour, minute, second, microsecond))
310 Возвращает deserialize_errc::ok
```

<a id="sym-1705418"></a>

## boost::mysql::detail::deserialize_text_value_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 313 · function

```
deserialize_errc boost::mysql::detail::deserialize_text_value_time(string_view from,field_view & to,const metadata & meta)
```

AST · строки 313–383

```
316 Объявляет — const char* it = from.data();
317 Объявляет — const char* end = it + from.size();
320 Если (it == end)
321   Возвращает deserialize_errc::protocol_value_error
322 Объявляет — bool is_negative = *it == '-';
323 Если (is_negative)
324   Операция — ++it
327 Объявляет — std::uint16_t hours = 0;
328 Объявляет — auto res = charconv::from_chars(it, end, hours);
329 Если (res.ec != std::errc())
330   Возвращает deserialize_errc::protocol_value_error
331 Объявляет — auto hour_num_chars = res.ptr - it;
332 Если (hour_num_chars != 2 && hour_num_chars != 3)
333   Возвращает deserialize_errc::protocol_value_error
334 Записывает в it значение res.ptr
337 Объявляет — auto err = check_separator(it, end, ':');
338 Если (err != deserialize_errc::ok)
339   Возвращает err
342 Объявляет — std::uint8_t minute = 0;
343 Записывает в err значение deserialize_fixed_width_number(it, end, minute, 2)
344 Если (err != deserialize_errc::ok)
345   Возвращает err
348 Записывает в err значение check_separator(it, end, ':')
349 Если (err != deserialize_errc::ok)
350   Возвращает err
353 Объявляет — std::uint8_t second = 0;
354 Записывает в err значение deserialize_fixed_width_number(it, end, second, 2)
355 Если (err != deserialize_errc::ok)
356   Возвращает err
359 Объявляет — std::uint32_t microsecond = 0;
360 Записывает в err значение deserialize_microsecond(it, end, microsecond, meta.decimals())
361 Если (err != deserialize_errc::ok)
362   Возвращает err
365 Если (it != end)
366   Возвращает deserialize_errc::protocol_value_error
369 Если (hours > time_max_hour || minute > max_min || second > max_sec || microsecond > max_micro)
370   Возвращает deserialize_errc::protocol_value_error
373 Объявляет — auto t = std::chrono::hours(hours) + std::chrono::minutes(minute) + std::chrono::seconds(second) + std::chrono::microseconds(microsecond);
375 Если (is_negative)
377   Записывает в t значение -t
381 Записывает в to значение field_view(t)
382 Возвращает deserialize_errc::ok
```

<a id="sym-1705419"></a>

## boost::mysql::detail::deserialize_text_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/impl/text_protocol.hpp, строка 389 · function

```
boost::mysql::detail::deserialize_errc boost::mysql::detail::deserialize_text_field(string_view from,const metadata & meta,field_view & output)
```

Границы Ctags · строки 389–425

```
395 Выбор ветви — switch (meta.type())
397   Ветка column_type::tinyint
398   Ветка column_type::smallint
399   Ветка column_type::mediumint
400   Ветка column_type::int_
401   Ветка column_type::bigint
402   Ветка column_type::year
402     Возвращает deserialize_text_value_int(from, output, meta)
403   Ветка column_type::bit
403     Возвращает deserialize_bit(from, output)
404   Ветка column_type::float_
404     Возвращает deserialize_text_value_float<float>(from, output)
405   Ветка column_type::double_
405     Возвращает deserialize_text_value_float<double>(from, output)
406   Ветка column_type::timestamp
407   Ветка column_type::datetime
407     Возвращает deserialize_text_value_datetime(from, output, meta)
408   Ветка column_type::date
408     Возвращает deserialize_text_value_date(from, output)
409   Ветка column_type::time
409     Возвращает deserialize_text_value_time(from, output, meta)
411   Ветка column_type::char_
412   Ветка column_type::varchar
413   Ветка column_type::text
414   Ветка column_type::enum_
415   Ветка column_type::set
416   Ветка column_type::decimal
417   Ветка column_type::json
417     Возвращает deserialize_text_value_string(from, output)
419   Ветка column_type::binary
420   Ветка column_type::varbinary
421   Ветка column_type::blob
422   Ветка column_type::geometry
423   Ветка default
423     Возвращает deserialize_text_value_blob(from, output)
```

<a id="sym-1705420"></a>

## boost::mysql::detail::quit_command::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 35 · function

```
void boost::mysql::detail::quit_command::serialize(serialization_context & ctx) const
```

Передаёт управление ctx.add с аргументами 0x01. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает ctx.add(0x01)
```

<a id="sym-1705421"></a>

## boost::mysql::detail::ping_command::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 41 · function

```
void boost::mysql::detail::ping_command::serialize(serialization_context & ctx) const
```

Передаёт управление ctx.add с аргументами 0x0e. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает ctx.add(0x0e)
```

<a id="sym-1705422"></a>

## boost::mysql::detail::reset_connection_command::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 47 · function

```
void boost::mysql::detail::reset_connection_command::serialize(serialization_context & ctx) const
```

Передаёт управление ctx.add с аргументами 0x1f. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает ctx.add(0x1f)
```

<a id="sym-1705423"></a>

## boost::mysql::detail::query_command::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 55 · function

```
void boost::mysql::detail::query_command::serialize(serialization_context & ctx) const
```

AST · строки 55–59

```
57 Вызывает ctx.add(0x03)
58 Вызывает string_eof{query}.serialize(ctx)
```

<a id="sym-1705424"></a>

## boost::mysql::detail::prepare_stmt_command::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 67 · function

```
void boost::mysql::detail::prepare_stmt_command::serialize(serialization_context & ctx) const
```

AST · строки 67–71

```
69 Вызывает ctx.add(0x16)
70 Вызывает string_eof{stmt}.serialize(ctx)
```

<a id="sym-1705425"></a>

## boost::mysql::detail::execute_stmt_command::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 80 · prototype

```
void boost::mysql::detail::execute_stmt_command::serialize(serialization_context & ctx) const
```

[Разбор связанной реализации](symbols-1706.md#sym-1705436)

<a id="sym-1705426"></a>

## boost::mysql::detail::close_stmt_command::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 87 · function

```
void boost::mysql::detail::close_stmt_command::serialize(serialization_context & ctx) const
```

Передаёт управление ctx.serialize_fixed с аргументами int1{0x19}, int4{statement_id}. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает ctx.serialize_fixed(int1{0x19}, int4{statement_id})
```

<a id="sym-1705427"></a>

## boost::mysql::detail::login_request::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 101 · prototype

```
void boost::mysql::detail::login_request::serialize(serialization_context & ctx) const
```

[Разбор связанной реализации](symbols-1706.md#sym-1705437)

<a id="sym-1705428"></a>

## boost::mysql::detail::ssl_request::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 111 · prototype

```
void boost::mysql::detail::ssl_request::serialize(serialization_context & ctx) const
```

[Разбор связанной реализации](symbols-1706.md#sym-1705438)

<a id="sym-1705429"></a>

## boost::mysql::detail::auth_switch_response::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 119 · function

```
void boost::mysql::detail::auth_switch_response::serialize(serialization_context & ctx) const
```

Передаёт управление ctx.add с аргументами auth_plugin_data. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает ctx.add(auth_plugin_data)
```

<a id="sym-1705430"></a>

## boost::mysql::detail::serialize_top_level_result::serialize_top_level_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 129 · function

```
boost::mysql::detail::serialize_top_level_result::serialize_top_level_result(error_code ec)
```

AST · строки 129–129

```
129 Инициализирует — : err(ec)
129 Пустое тело функции.
```

<a id="sym-1705431"></a>

## boost::mysql::detail::serialize_top_level_result::serialize_top_level_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 130 · function

```
boost::mysql::detail::serialize_top_level_result::serialize_top_level_result(std::uint8_t seqnum)
```

AST · строки 130–130

```
130 Инициализирует — : seqnum(seqnum)
130 Пустое тело функции.
```

<a id="sym-1705432"></a>

## boost::mysql::detail::serialize_top_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 135 · function

```
serialize_top_level_result boost::mysql::detail::serialize_top_level(const Serializable & input,std::vector<std::uint8_t> & to,std::uint8_t seqnum=0,std::size_t max_buffer_size=static_cast<std::size_t> (-1),std::size_t max_frame_size=max_packet_size)
```

AST · строки 135–150

```
143 Объявляет — std::size_t initial_offset = to.size();
144 Объявляет — serialization_context ctx(to, max_buffer_size, max_frame_size);
145 Вызывает input.serialize(ctx)
146 Объявляет — auto err = ctx.error();
147 Если (err)
148   Возвращает err
149 Возвращает ctx.write_frame_headers(seqnum, initial_offset)
```

<a id="sym-1705433"></a>

## boost::mysql::detail::serialize_top_level_checked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 154 · function

```
std::uint8_t boost::mysql::detail::serialize_top_level_checked(const Serializable & input,std::vector<std::uint8_t> & to,std::uint8_t seqnum=0,std::size_t max_frame_size=max_packet_size)
```

AST · строки 154–164

```
161 Объявляет — auto res = serialize_top_level(input, to, seqnum, static_cast<std::size_t>(-1), max_frame_size);
162 Вызывает BOOST_ASSERT(res.err == error_code())
163 Возвращает res.seqnum
```

<a id="sym-1705434"></a>

## boost::mysql::detail::to_protocol_field_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 179 · function

```
protocol_field_type boost::mysql::detail::to_protocol_field_type(field_kind kind)
```

AST · строки 179–195

```
181 Выбор ветви — switch (kind)
183   Ветка field_kind::null
183     Возвращает protocol_field_type::null
184   Ветка field_kind::int64
184     Возвращает protocol_field_type::longlong
185   Ветка field_kind::uint64
185     Возвращает protocol_field_type::longlong
186   Ветка field_kind::string
186     Возвращает protocol_field_type::string
187   Ветка field_kind::blob
187     Возвращает protocol_field_type::blob
188   Ветка field_kind::float_
188     Возвращает protocol_field_type::float_
189   Ветка field_kind::double_
189     Возвращает protocol_field_type::double_
190   Ветка field_kind::date
190     Возвращает protocol_field_type::date
191   Ветка field_kind::datetime
191     Возвращает protocol_field_type::datetime
192   Ветка field_kind::time
192     Возвращает protocol_field_type::time
193   Ветка default
193     Вызывает BOOST_ASSERT(false)
193     Возвращает protocol_field_type::null
```

<a id="sym-1705435"></a>

## boost::mysql::detail::get_collation_first_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 198 · function

```
std::uint8_t boost::mysql::detail::get_collation_first_byte(std::uint32_t collation_id)
```

AST · строки 198–201

```
200 Возвращает static_cast<std::uint8_t>(collation_id % 0xff)
```

<a id="sym-1705436"></a>

## boost::mysql::detail::execute_stmt_command::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 207 · function

```
void boost::mysql::detail::execute_stmt_command::serialize(serialization_context & ctx) const
```

Границы Ctags · строки 207–258

```
222 Объявляет — constexpr int1 command_id{0x17};
223 Объявляет — constexpr int1 flags{0};
224 Объявляет — constexpr int4 iteration_count{1};
225 Объявляет — constexpr int1 new_params_bind_flag{1};
228 Вызывает ctx.serialize_fixed(command_id, int4{statement_id}, flags, iteration_count)
231 Объявляет — auto num_params = params.size();
233 Если (num_params > 0)
236   Объявляет — null_bitmap_generator null_gen(params);
237   Цикл с условием — while (!null_gen.done())
238     Вызывает ctx.add(null_gen.next())
241   Вызывает new_params_bind_flag.serialize(ctx)
244   Перебор — for (field_view param : params)
246     Объявляет — field_kind kind = param.kind();
247     Объявляет — protocol_field_type type = to_protocol_field_type(kind);
248     Объявляет — std::uint8_t unsigned_flag = kind == field_kind::uint64 ? std::uint8_t(0x80) : std::uint8_t(0);
249     Вызывает ctx.serialize_fixed(int1{static_cast<std::uint8_t>(type)}, int1{unsigned_flag})
253   Перебор — for (field_view param : params)
255     Вызывает serialize_binary_field(ctx, param)
```

<a id="sym-1705437"></a>

## boost::mysql::detail::login_request::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 260 · function

```
void boost::mysql::detail::login_request::serialize(serialization_context & ctx) const
```

Границы Ctags · строки 260–277

```
262 Вызывает ctx.serialize_fixed( int4{negotiated_capabilities.get()}, // client_flag int4{max_packet_size}, // max_packet_size int1{get_collation_first_byte(collation_id)}, // character_set string_fixed<23>{} // filler (all zeros) )
268 Вызывает ctx.serialize( string_null{username}, string_lenenc{to_string(auth_response)} // we require CLIENT_PLUGIN_AUTH_LENENC_CLIENT_DATA )
272 Если (negotiated_capabilities.has(CLIENT_CONNECT_WITH_DB))
274   Вызывает string_null{database}.serialize(ctx)
276 Вызывает string_null{auth_plugin_name}.serialize(ctx)
```

<a id="sym-1705438"></a>

## boost::mysql::detail::ssl_request::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/serialization.hpp, строка 279 · function

```
void boost::mysql::detail::ssl_request::serialize(serialization_context & ctx) const
```

Границы Ctags · строки 279–287

```
281 Вызывает ctx.serialize_fixed( int4{negotiated_capabilities.get()}, // client_flag int4{max_packet_size}, // max_packet_size int1{get_collation_first_byte(collation_id)}, // character_set, string_fixed<23>{} // filler, all zeros )
```

<a id="sym-1705439"></a>

## boost::mysql::detail::static_buffer::static_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/static_buffer.hpp, строка 30 · prototype

```
boost::mysql::detail::static_buffer::static_buffer()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705440"></a>

## boost::mysql::detail::static_buffer::to_span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/static_buffer.hpp, строка 31 · function

```
span<const std::uint8_t> boost::mysql::detail::static_buffer::to_span() const
```

AST · строки 31–31

```
31 Возвращает {buffer_.data(), size_}
```

<a id="sym-1705441"></a>

## boost::mysql::detail::static_buffer::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/static_buffer.hpp, строка 32 · function

```
void boost::mysql::detail::static_buffer::append(const void * data,std::size_t data_size)
```

AST · строки 32–38

```
34 Объявляет — std::size_t new_size = size_ + data_size;
35 Вызывает BOOST_ASSERT(new_size <= max_size)
36 Вызывает std::memcpy(buffer_.data() + size_, data, data_size)
37 Записывает в size_ значение new_size
```

<a id="sym-1705442"></a>

## boost::mysql::detail::static_buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/protocol/static_buffer.hpp, строка 39 · function

```
void boost::mysql::detail::static_buffer::clear()
```

Выполняет присваивание size_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в size_ значение 0
```

<a id="sym-1705443"></a>

## boost::mysql::detail::close_connection_algo::close_connection_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/close_connection.hpp, строка 31 · function

```
boost::mysql::detail::close_connection_algo::close_connection_algo(close_connection_algo_params)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1705444"></a>

## boost::mysql::detail::close_connection_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/close_connection.hpp, строка 33 · function

```
next_action boost::mysql::detail::close_connection_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 33–61

```
35 Объявляет — next_action act;
37 Выбор ветви — switch (resume_point_)
39   Ветка 0
43     Если (st.status == connection_status::not_connected)
44       Возвращает next_action()
47     Цикл с условием — while (!(act = quit_.resume(st, diag, ec)).is_done())
48       Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, act)
49     Записывает в stored_ec_ значение act.error()
52     Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, next_action::close())
56     Если (stored_ec_)
57       Записывает в ec значение stored_ec_
60 Возвращает ec
```

<a id="sym-1705445"></a>

## boost::mysql::detail::setup_close_statement_pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/close_statement.hpp, строка 21 · function

```
run_pipeline_algo_params boost::mysql::detail::setup_close_statement_pipeline(connection_state_data & st,close_statement_algo_params params)
```

AST · строки 21–39

```
29 Вызывает st.write_buffer.clear()
30 Объявляет — auto seqnum1 = serialize_top_level_checked(close_stmt_command{params.stmt_id}, st.write_buffer);
31 Объявляет — auto seqnum2 = serialize_top_level_checked(ping_command{}, st.write_buffer);
32 Записывает в st.shared_pipeline_stages значение { { {pipeline_stage_kind::close_statement, seqnum1, {}}, {pipeline_stage_kind::ping, seqnum2, {}}, } }
38 Возвращает {st.write_buffer, st.shared_pipeline_stages, nullptr}
```

<a id="sym-1705446"></a>

## boost::mysql::detail::connect_algo::connect_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connect.hpp, строка 33 · function

```
boost::mysql::detail::connect_algo::connect_algo(connect_algo_params params)
```

AST · строки 33–36

```
34 Инициализирует — : server_address_(params.server_address), handshake_({params.hparams, params.secure_channel})
35 Пустое тело функции.
```

<a id="sym-1705447"></a>

## boost::mysql::detail::connect_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connect.hpp, строка 38 · function

```
next_action boost::mysql::detail::connect_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 38–69

```
40 Объявляет — next_action act;
42 Выбор ветви — switch (resume_point_)
44   Ветка 0
48     Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, next_action::connect(server_address_))
49     Если (ec)
50       Возвращает ec
53     Цикл с условием — while (!(act = handshake_.resume(st, diag, ec)).is_done())
54       Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, act)
58     Если (act.error())
60       Записывает в stored_ec_ значение act.error()
61       Вызывает BOOST_MYSQL_YIELD(resume_point_, 3, next_action::close())
62       Возвращает stored_ec_
68 Возвращает next_action()
```

<a id="sym-1705448"></a>

## boost::mysql::detail::connection_state::fail_op_in_progress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state.hpp, строка 90 · function

```
next_action boost::mysql::detail::connection_state::fail_op_in_progress(void *,error_code,std::size_t)
```

Возвращает результат error_code с аргументами client_errc::operation_in_progress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает error_code(client_errc::operation_in_progress)
```

<a id="sym-1705449"></a>

## boost::mysql::detail::connection_state::connection_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state.hpp, строка 99 · function

```
boost::mysql::detail::connection_state::connection_state(std::size_t read_buffer_size,std::size_t max_buffer_size,bool transport_supports_ssl)
```

AST · строки 99–107

```
100 Инициализирует — : st_data_(read_buffer_size, max_buffer_size, transport_supports_ssl), algo_(top_level_algo<quit_connection_algo>( st_data_, st_data_.shared_diag, quit_connection_algo_params{} ))
106 Пустое тело функции.
```

<a id="sym-1705450"></a>

## boost::mysql::detail::connection_state::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state.hpp, строка 109 · function

```
const connection_state_data & boost::mysql::detail::connection_state::data() const
```

Границы Ctags · строки 109–109

```
109 Возвращает st_data_
```

<a id="sym-1705451"></a>

## boost::mysql::detail::connection_state::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state.hpp, строка 110 · function

```
connection_state_data & boost::mysql::detail::connection_state::data()
```

Границы Ctags · строки 110–110

```
110 Возвращает st_data_
```

<a id="sym-1705452"></a>

## boost::mysql::detail::connection_state::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state.hpp, строка 113 · function

```
any_resumable_ref boost::mysql::detail::connection_state::setup(diagnostics & diag,AlgoParams params)
```

AST · строки 113–125

```
116 Вызывает diag.clear()
119 Если (st_data_.op_in_progress)
120   Возвращает any_resumable_ref(nullptr, &fail_op_in_progress)
123 Операция — using algo_type = top_level_algo<get_algo_t<AlgoParams>>;
124 Возвращает any_resumable_ref(algo_.emplace<algo_type>(st_data_, diag, params))
```

<a id="sym-1705453"></a>

## boost::mysql::detail::connection_state::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state.hpp, строка 127 · function

```
any_resumable_ref boost::mysql::detail::connection_state::setup(diagnostics & diag,close_statement_algo_params params)
```

AST · строки 127–130

```
129 Возвращает setup(diag, setup_close_statement_pipeline(st_data_, params))
```

<a id="sym-1705454"></a>

## boost::mysql::detail::connection_state::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state.hpp, строка 132 · function

```
any_resumable_ref boost::mysql::detail::connection_state::setup(diagnostics & diag,reset_connection_algo_params)
```

AST · строки 132–135

```
134 Возвращает setup(diag, setup_reset_connection_pipeline(st_data_))
```

<a id="sym-1705455"></a>

## boost::mysql::detail::connection_state::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state.hpp, строка 137 · function

```
any_resumable_ref boost::mysql::detail::connection_state::setup(diagnostics & diag,ping_algo_params)
```

AST · строки 137–140

```
139 Возвращает setup(diag, setup_ping_pipeline(st_data_))
```

<a id="sym-1705456"></a>

## boost::mysql::detail::connection_state::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state.hpp, строка 143 · function

```
AlgoParams::result_type boost::mysql::detail::connection_state::result() const
```

AST · строки 143–146

```
145 Возвращает variant2::get<top_level_algo<get_algo_t<AlgoParams>>>(algo_).inner_algo().result(st_data_)
```

<a id="sym-1705457"></a>

## boost::mysql::detail::connection_state_data::max_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state_data.hpp, строка 98 · function

```
std::size_t boost::mysql::detail::connection_state_data::max_buffer_size() const
```

Возвращает результат reader.max_buffer_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает reader.max_buffer_size()
```

<a id="sym-1705458"></a>

## boost::mysql::detail::connection_state_data::connection_state_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state_data.hpp, строка 100 · function

```
boost::mysql::detail::connection_state_data::connection_state_data(std::size_t read_buffer_size,std::size_t max_buff_size=static_cast<std::size_t> (-1),bool transport_supports_ssl=false)
```

AST · строки 100–107

```
105 Инициализирует — : tls_supported(transport_supports_ssl), reader(read_buffer_size, max_buff_size)
106 Пустое тело функции.
```

<a id="sym-1705459"></a>

## boost::mysql::detail::connection_state_data::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state_data.hpp, строка 109 · function

```
void boost::mysql::detail::connection_state_data::reset()
```

AST · строки 109–120

```
111 Записывает в status значение connection_status::not_connected
112 Записывает в flavor значение db_flavor::mysql
113 Записывает в current_capabilities значение capabilities()
115 Вызывает reader.reset()
117 Записывает в tls_active значение false
118 Записывает в backslash_escapes значение true
119 Записывает в current_charset значение character_set{}
```

<a id="sym-1705460"></a>

## boost::mysql::detail::connection_state_data::deserialize_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state_data.hpp, строка 123 · function

```
error_code boost::mysql::detail::connection_state_data::deserialize_ok(diagnostics & diag)
```

AST · строки 123–126

```
125 Возвращает deserialize_ok_response(reader.message(), flavor, diag, backslash_escapes)
```

<a id="sym-1705461"></a>

## boost::mysql::detail::connection_state_data::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state_data.hpp, строка 129 · function

```
next_action boost::mysql::detail::connection_state_data::read(std::uint8_t & seqnum,bool keep_parsing_state=false)
```

AST · строки 129–134

```
132 Вызывает reader.prepare_read(seqnum, keep_parsing_state)
133 Возвращает next_action::read({})
```

<a id="sym-1705462"></a>

## boost::mysql::detail::connection_state_data::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state_data.hpp, строка 137 · function

```
next_action boost::mysql::detail::connection_state_data::write(const Serializable & msg,std::uint8_t & seqnum)
```

AST · строки 137–146

```
140 Вызывает write_buffer.clear()
141 Объявляет — auto res = serialize_top_level(msg, write_buffer, seqnum, max_buffer_size());
142 Если (res.err)
143   Возвращает res.err
144 Записывает в seqnum значение res.seqnum
145 Возвращает next_action::write({write_buffer, false})
```

<a id="sym-1705463"></a>

## boost::mysql::detail::connection_state_data::check_status_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state_data.hpp, строка 149 · function

```
error_code boost::mysql::detail::connection_state_data::check_status_ready() const
```

AST · строки 149–157

```
151 Выбор ветви — switch (status)
153   Ветка connection_status::not_connected
153     Возвращает client_errc::not_connected
154   Ветка connection_status::engaged_in_multi_function
154     Возвращает client_errc::engaged_in_multi_function
155   Ветка default
155     Вызывает BOOST_ASSERT(status == connection_status::ready)
155     Возвращает error_code()
```

<a id="sym-1705464"></a>

## boost::mysql::detail::connection_state_data::check_status_multi_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/connection_state_data.hpp, строка 159 · function

```
error_code boost::mysql::detail::connection_state_data::check_status_multi_function() const
```

AST · строки 159–167

```
161 Выбор ветви — switch (status)
163   Ветка connection_status::not_connected
163     Возвращает client_errc::not_connected
164   Ветка connection_status::ready
164     Возвращает client_errc::not_engaged_in_multi_function
165   Ветка default
165     Вызывает BOOST_ASSERT(status == connection_status::engaged_in_multi_function)
165     Возвращает error_code()
```

<a id="sym-1705465"></a>

## boost::mysql::detail::read_execute_response_algo::read_execute_response_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/execute.hpp, строка 37 · function

```
boost::mysql::detail::read_execute_response_algo::read_execute_response_algo(execution_processor * proc)
```

AST · строки 37–40

```
38 Инициализирует — : read_head_st_({proc}, false), read_some_rows_st_({proc, output_ref()}, false)
39 Пустое тело функции.
```

<a id="sym-1705466"></a>

## boost::mysql::detail::read_execute_response_algo::processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/execute.hpp, строка 42 · function

```
execution_processor & boost::mysql::detail::read_execute_response_algo::processor()
```

Возвращает результат read_head_st_.processor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–42

```
42 Возвращает read_head_st_.processor()
```

<a id="sym-1705467"></a>

## boost::mysql::detail::read_execute_response_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/execute.hpp, строка 44 · function

```
next_action boost::mysql::detail::read_execute_response_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 44–74

```
46 Объявляет — next_action act;
48 Выбор ветви — switch (resume_point_)
50   Ветка 0
52     Цикл с условием — while (!processor().is_complete())
54       Если (processor().is_reading_head())
56         Вызывает read_head_st_.reset()
57         Цикл с условием — while (!(act = read_head_st_.resume(st, diag, ec)).is_done())
58           Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, act)
59         Если (act.error())
60           Возвращает act
62       Иначе
62         Если (processor().is_reading_rows())
64           Вызывает read_some_rows_st_.reset()
65           Цикл с условием — while (!(act = read_some_rows_st_.resume(st, diag, ec)).is_done())
66             Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, act)
67           Если (act.error())
68             Возвращает act
73 Возвращает next_action()
```

<a id="sym-1705468"></a>

## boost::mysql::detail::execute_algo::processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/execute.hpp, строка 83 · function

```
execution_processor & boost::mysql::detail::execute_algo::processor()
```

Возвращает результат read_response_st_.processor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–83

```
83 Возвращает read_response_st_.processor()
```

<a id="sym-1705469"></a>

## boost::mysql::detail::execute_algo::execute_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/execute.hpp, строка 88 · function

```
boost::mysql::detail::execute_algo::execute_algo(execute_algo_params params)
```

AST · строки 88–91

```
89 Инициализирует — : start_execution_st_({params.req, params.proc}, false), read_response_st_(params.proc)
90 Пустое тело функции.
```

<a id="sym-1705470"></a>

## boost::mysql::detail::execute_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/execute.hpp, строка 93 · function

```
next_action boost::mysql::detail::execute_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 93–119

```
95 Объявляет — next_action act;
97 Выбор ветви — switch (resume_point_)
99   Ветка 0
102     Записывает в ec значение st.check_status_ready()
103     Если (ec)
104       Возвращает ec
107     Цикл с условием — while (!(act = start_execution_st_.resume(st, diag, ec)).is_done())
108       Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, act)
109     Если (act.error())
110       Возвращает act
113     Цикл с условием — while (!(act = read_response_st_.resume(st, diag, ec)).is_done())
114       Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, act)
115     Возвращает act
118 Возвращает next_action()
```

<a id="sym-1705471"></a>

## boost::mysql::detail::conditional_capability

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 35 · function

```
capabilities boost::mysql::detail::conditional_capability(bool condition,std::uint32_t cap)
```

Возвращает результат capabilities с аргументами condition ? cap : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает capabilities(condition ? cap : 0)
```

<a id="sym-1705472"></a>

## boost::mysql::detail::process_capabilities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 40 · function

```
error_code boost::mysql::detail::process_capabilities(const handshake_params & params,const server_hello & hello,capabilities & negotiated_caps,bool transport_supports_ssl)
```

AST · строки 40–66

```
47 Объявляет — auto ssl = transport_supports_ssl ? params.ssl() : ssl_mode::disable;
48 Объявляет — capabilities server_caps = hello.server_capabilities;
49 Объявляет — capabilities required_caps = mandatory_capabilities | conditional_capability(!params.database().empty(), CLIENT_CONNECT_WITH_DB) | conditional_capability(params.multi_queries(), CLIENT_MULTI_STATEMENTS) | conditional_capability(ssl == ssl_mode::require, CLIENT_SSL);
53 Если (required_caps.has(CLIENT_SSL) && !server_caps.has(CLIENT_SSL))
57   Возвращает make_error_code(client_errc::server_doesnt_support_ssl)
59 Иначе
59   Если (!server_caps.has_all(required_caps))
61     Возвращает make_error_code(client_errc::server_unsupported)
63 Записывает в negotiated_caps значение server_caps & (required_caps | optional_capabilities | conditional_capability(ssl == ssl_mode::enable, CLIENT_SSL))
65 Возвращает error_code()
```

<a id="sym-1705473"></a>

## boost::mysql::detail::handshake_algo::collation_id_to_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 79 · function

```
character_set boost::mysql::detail::handshake_algo::collation_id_to_charset(std::uint16_t collation_id)
```

AST · строки 79–89

```
81 Выбор ветви — switch (collation_id)
83   Ветка mysql_collations::utf8mb4_bin
84   Ветка mysql_collations::utf8mb4_general_ci
84     Возвращает utf8mb4_charset
85   Ветка mysql_collations::ascii_general_ci
86   Ветка mysql_collations::ascii_bin
86     Возвращает ascii_charset
87   Ветка default
87     Возвращает character_set{}
```

<a id="sym-1705474"></a>

## boost::mysql::detail::handshake_algo::use_ssl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 92 · function

```
bool boost::mysql::detail::handshake_algo::use_ssl(const connection_state_data & st) const
```

Возвращает результат st.current_capabilities.has с аргументами CLIENT_SSL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает st.current_capabilities.has(CLIENT_SSL)
```

<a id="sym-1705475"></a>

## boost::mysql::detail::handshake_algo::process_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 94 · function

```
error_code boost::mysql::detail::handshake_algo::process_handshake(connection_state_data & st,diagnostics & diag,span<const std::uint8_t> buffer)
```

AST · строки 94–128

```
101 Объявляет — server_hello hello{};
102 Объявляет — auto err = deserialize_server_hello(buffer, hello, diag);
103 Если (err)
104   Возвращает err
107 Объявляет — capabilities negotiated_caps;
108 Записывает в err значение process_capabilities(hparams_, hello, negotiated_caps, st.tls_supported)
109 Если (err)
110   Возвращает err
113 Записывает в st.current_capabilities значение negotiated_caps
114 Записывает в st.flavor значение hello.server
115 Записывает в st.connection_id значение hello.connection_id
118 Записывает в secure_channel_ значение secure_channel_ || use_ssl(st)
121 Возвращает compute_auth_response( hello.auth_plugin_name, hparams_.password(), hello.auth_plugin_data.to_span(), secure_channel_, auth_resp_ )
```

<a id="sym-1705476"></a>

## boost::mysql::detail::handshake_algo::compose_ssl_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 131 · function

```
ssl_request boost::mysql::detail::handshake_algo::compose_ssl_request(const connection_state_data & st)
```

AST · строки 131–138

```
133 Возвращает ssl_request{ st.current_capabilities, static_cast<std::uint32_t>(max_packet_size), hparams_.connection_collation(), }
```

<a id="sym-1705477"></a>

## boost::mysql::detail::handshake_algo::compose_login_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 140 · function

```
login_request boost::mysql::detail::handshake_algo::compose_login_request(const connection_state_data & st)
```

AST · строки 140–151

```
142 Возвращает login_request{ st.current_capabilities, static_cast<std::uint32_t>(max_packet_size), hparams_.connection_collation(), hparams_.username(), auth_resp_.data, hparams_.database(), auth_resp_.plugin_name, }
```

<a id="sym-1705478"></a>

## boost::mysql::detail::handshake_algo::process_auth_switch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 154 · function

```
error_code boost::mysql::detail::handshake_algo::process_auth_switch(auth_switch msg)
```

AST · строки 154–163

```
156 Возвращает compute_auth_response( msg.plugin_name, hparams_.password(), msg.auth_data, secure_channel_, auth_resp_ )
```

<a id="sym-1705479"></a>

## boost::mysql::detail::handshake_algo::process_auth_more_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 165 · function

```
error_code boost::mysql::detail::handshake_algo::process_auth_more_data(span<const std::uint8_t> data)
```

AST · строки 165–174

```
167 Возвращает compute_auth_response( auth_resp_.plugin_name, hparams_.password(), data, secure_channel_, auth_resp_ )
```

<a id="sym-1705480"></a>

## boost::mysql::detail::handshake_algo::compose_auth_switch_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 177 · function

```
auth_switch_response boost::mysql::detail::handshake_algo::compose_auth_switch_response() const
```

AST · строки 177–180

```
179 Возвращает auth_switch_response{auth_resp_.data}
```

<a id="sym-1705481"></a>

## boost::mysql::detail::handshake_algo::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 182 · function

```
void boost::mysql::detail::handshake_algo::on_success(connection_state_data & st,const ok_view & ok)
```

AST · строки 182–187

```
184 Записывает в st.status значение connection_status::ready
185 Записывает в st.backslash_escapes значение ok.backslash_escapes()
186 Записывает в st.current_charset значение collation_id_to_charset(hparams_.connection_collation())
```

<a id="sym-1705482"></a>

## boost::mysql::detail::handshake_algo::process_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 189 · function

```
error_code boost::mysql::detail::handshake_algo::process_ok(connection_state_data & st)
```

AST · строки 189–197

```
191 Объявляет — ok_view res{};
192 Объявляет — auto ec = deserialize_ok_packet(st.reader.message(), res);
193 Если (ec)
194   Возвращает ec
195 Вызывает on_success(st, res)
196 Возвращает error_code()
```

<a id="sym-1705483"></a>

## boost::mysql::detail::handshake_algo::handshake_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 200 · function

```
boost::mysql::detail::handshake_algo::handshake_algo(handshake_algo_params params)
```

AST · строки 200–203

```
201 Инициализирует — : hparams_(params.hparams), secure_channel_(params.secure_channel)
202 Пустое тело функции.
```

<a id="sym-1705484"></a>

## boost::mysql::detail::handshake_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/handshake.hpp, строка 205 · function

```
next_action boost::mysql::detail::handshake_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 205–304

```
207 Если (ec)
208   Возвращает ec
210 Объявляет — handhake_server_response resp(error_code{});
212 Выбор ветви — switch (resume_point_)
214   Ветка 0
217     Вызывает st.reset()
220     Обновляет BOOST_MYSQL_YIELD(resume_point_, 1, st.read(sequence_number_)) операцией // Process server greeting ec = с process_handshake(st, diag, st.reader.message())
224     Если (ec)
225       Возвращает ec
228     Если (use_ssl(st))
231       Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, st.write(compose_ssl_request(st), sequence_number_))
234       Записывает в BOOST_MYSQL_YIELD(resume_point_, 3, next_action::ssl_handshake()) // Mark the connection as using ssl st.tls_active значение true
241     Вызывает BOOST_MYSQL_YIELD(resume_point_, 4, st.write(compose_login_request(st), sequence_number_))
244     Цикл с условием — while (true)
247       Обновляет BOOST_MYSQL_YIELD(resume_point_, 5, st.read(sequence_number_)) операцией // Process it resp = с deserialize_handshake_server_response(st.reader.message(), st.flavor, diag)
251       Если (resp.type == handhake_server_response::type_t::ok)
254         Вызывает on_success(st, resp.data.ok)
255         Возвращает next_action()
257       Иначе
257         Если (resp.type == handhake_server_response::type_t::error)
260           Возвращает resp.data.err
262         Иначе
262           Если (resp.type == handhake_server_response::type_t::auth_switch)
265             Записывает в ec значение process_auth_switch(resp.data.auth_sw)
266             Если (ec)
267               Возвращает ec
269             Вызывает BOOST_MYSQL_YIELD( resume_point_, 6, st.write(compose_auth_switch_response(), sequence_number_) )
275           Иначе
275             Если (resp.type == handhake_server_response::type_t::ok_follows)
278               Вызывает BOOST_MYSQL_YIELD(resume_point_, 7, st.read(sequence_number_))
282               Возвращает process_ok(st)
284             Иначе
286               Вызывает BOOST_ASSERT(resp.type == handhake_server_response::type_t::auth_more_data)
289               Записывает в ec значение process_auth_more_data(resp.data.more_data)
290               Если (ec)
291                 Возвращает ec
294               Вызывает BOOST_MYSQL_YIELD( resume_point_, 8, st.write(compose_auth_switch_response(), sequence_number_) )
303 Возвращает next_action()
```

<a id="sym-1705485"></a>

## boost::mysql::detail::message_reader::message_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 40 · function

```
boost::mysql::detail::message_reader::message_reader(std::size_t initial_buffer_size,std::size_t max_buffer_size=static_cast<std::size_t> (-1),std::size_t max_frame_size=max_packet_size)
```

AST · строки 40–47

```
45 Инициализирует — : buffer_(initial_buffer_size, max_buffer_size), max_frame_size_(max_frame_size)
46 Пустое тело функции.
```

<a id="sym-1705486"></a>

## boost::mysql::detail::message_reader::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 49 · function

```
void boost::mysql::detail::message_reader::reset()
```

AST · строки 49–53

```
51 Вызывает buffer_.reset()
52 Записывает в state_ значение parse_state()
```

<a id="sym-1705487"></a>

## boost::mysql::detail::message_reader::max_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 55 · function

```
std::size_t boost::mysql::detail::message_reader::max_buffer_size() const
```

Возвращает результат buffer_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает buffer_.max_size()
```

<a id="sym-1705488"></a>

## boost::mysql::detail::message_reader::prepare_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 60 · function

```
void boost::mysql::detail::message_reader::prepare_read(std::uint8_t & sequence_number,bool keep_state=false)
```

AST · строки 60–67

```
62 Если (!keep_state || done())
63   Записывает в state_ значение parse_state(sequence_number)
64 Иначе
65   Записывает в state_.sequence_number значение &sequence_number
66 Вызывает resume(0)
```

<a id="sym-1705489"></a>

## boost::mysql::detail::message_reader::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 70 · function

```
bool boost::mysql::detail::message_reader::done() const
```

Результат определяет оператор == для левого операнда state_.resume_point и правого операнда -1.

AST · строки 70–70

```
70 Возвращает state_.resume_point == -1
```

<a id="sym-1705490"></a>

## boost::mysql::detail::message_reader::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 73 · function

```
error_code boost::mysql::detail::message_reader::error() const
```

AST · строки 73–77

```
75 Вызывает BOOST_ASSERT(done())
76 Возвращает state_.ec
```

<a id="sym-1705491"></a>

## boost::mysql::detail::message_reader::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 81 · function

```
span<const std::uint8_t> boost::mysql::detail::message_reader::message() const
```

AST · строки 81–86

```
83 Вызывает BOOST_ASSERT(done())
84 Вызывает BOOST_ASSERT(!error())
85 Возвращает buffer_.current_message()
```

<a id="sym-1705492"></a>

## boost::mysql::detail::message_reader::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 89 · function

```
span<std::uint8_t> boost::mysql::detail::message_reader::buffer()
```

Возвращает результат buffer_.free_area без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает buffer_.free_area()
```

<a id="sym-1705493"></a>

## boost::mysql::detail::message_reader::prepare_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 94 · function

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::message_reader::prepare_buffer()
```

AST · строки 94–102

```
96 Вызывает buffer_.remove_reserved()
97 Объявляет — auto ec = buffer_.grow_to_fit(state_.required_size);
98 Если (ec)
99   Возвращает ec
100 Записывает в state_.required_size значение 0
101 Возвращает error_code()
```

<a id="sym-1705494"></a>

## boost::mysql::detail::message_reader::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 106 · function

```
void boost::mysql::detail::message_reader::resume(std::size_t bytes_read)
```

AST с фрагментами · строки 106–175

```
108 Объявляет — frame_header header{};
109 Вызывает buffer_.move_to_pending(bytes_read)
111 Выбор ветви — switch (state_.resume_point)
113   Ветка 0
116     Вызывает buffer_.move_to_reserved(buffer_.current_message_size())
118     Цикл с условием — while (true)
121       Вызывает set_required_size(frame_header_size)
122       Цикл с условием — while (buffer_.pending_size() < frame_header_size)
123         Вызывает BOOST_MYSQL_YIELD_VOID(state_.resume_point, 1) // Mark the header as belonging to the current message buffer_.move_to_current_message(frame_header_size)
129       Записывает в header значение deserialize_frame_header(span<const std::uint8_t, frame_header_size>( buffer_.pending_first() - frame_header_size, frame_header_size ))
135       Если (*state_.sequence_number != header.sequence_number)
137         Записывает в state_.ec значение client_errc::sequence_number_mismatch
138         Записывает в state_.resume_point значение -1
139         Завершает вызов без значения
141       Операция — ++*state_.sequence_number
144       Записывает в state_.body_bytes значение header.size
145       Записывает в state_.more_frames_follow значение (state_.body_bytes == max_frame_size_)
148       Если (state_.is_first_frame)
152         Вызывает buffer_.move_to_reserved(frame_header_size)
154       Иначе
156         Вызывает buffer_.remove_current_message_last(frame_header_size)
158       Записывает в state_.is_first_frame значение false
161       Вызывает set_required_size(state_.body_bytes)
162       Цикл с условием — while (buffer_.pending_size() < state_.body_bytes)
163         Вызывает BOOST_MYSQL_YIELD_VOID(state_.resume_point, 2) buffer_.move_to_current_message(state_.body_bytes)
168       Если (!state_.more_frames_follow)
170         Записывает в state_.resume_point значение -1
171         Завершает вызов без значения
```

<a id="sym-1705495"></a>

## boost::mysql::detail::message_reader::internal_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 178 · function

```
const read_buffer & boost::mysql::detail::message_reader::internal_buffer() const
```

Границы Ctags · строки 178–178

```
178 Возвращает buffer_
```

<a id="sym-1705496"></a>

## boost::mysql::detail::message_reader::parse_state::parse_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 194 · prototype

```
boost::mysql::detail::message_reader::parse_state::parse_state()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705497"></a>

## boost::mysql::detail::message_reader::parse_state::parse_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 195 · function

```
boost::mysql::detail::message_reader::parse_state::parse_state(std::uint8_t & seqnum)
```

AST · строки 195–195

```
195 Инициализирует — : sequence_number(&seqnum)
195 Пустое тело функции.
```

<a id="sym-1705498"></a>

## boost::mysql::detail::message_reader::set_required_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/message_reader.hpp, строка 198 · function

```
void boost::mysql::detail::message_reader::set_required_size(std::size_t required_bytes)
```

AST · строки 198–204

```
200 Если (required_bytes > buffer_.pending_size())
201   Записывает в state_.required_size значение required_bytes - buffer_.pending_size()
202 Иначе
203   Записывает в state_.required_size значение 0
```

<a id="sym-1705499"></a>

## boost::mysql::detail::read_ping_response_algo::read_ping_response_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/ping.hpp, строка 29 · function

```
boost::mysql::detail::read_ping_response_algo::read_ping_response_algo(std::uint8_t seqnum)
```

AST · строки 29–29

```
29 Инициализирует — : seqnum_(seqnum)
29 Пустое тело функции.
```

<a id="sym-1705500"></a>

## boost::mysql::detail::read_ping_response_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/ping.hpp, строка 31 · function

```
next_action boost::mysql::detail::read_ping_response_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 31–47

```
33 Выбор ветви — switch (resume_point_)
35   Ветка 0
38     Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, st.read(seqnum_))
39     Если (ec)
40       Возвращает ec
43     Записывает в ec значение st.deserialize_ok(diag)
46 Возвращает ec
```

<a id="sym-1705501"></a>

## boost::mysql::detail::setup_ping_pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/ping.hpp, строка 50 · function

```
run_pipeline_algo_params boost::mysql::detail::setup_ping_pipeline(connection_state_data & st)
```

AST · строки 50–64

```
53 Вызывает st.write_buffer.clear()
54 Записывает в st.shared_pipeline_stages[0] значение { pipeline_stage_kind::ping, serialize_top_level_checked(ping_command{}, st.write_buffer), {} }
59 Возвращает { st.write_buffer, {st.shared_pipeline_stages.data(), 1}, nullptr }
```

<a id="sym-1705502"></a>

## boost::mysql::detail::read_prepare_statement_response_algo::process_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/prepare_statement.hpp, строка 33 · function

```
error_code boost::mysql::detail::read_prepare_statement_response_algo::process_response(connection_state_data & st,diagnostics & diag)
```

AST · строки 33–42

```
35 Объявляет — prepare_stmt_response response{};
36 Объявляет — auto err = deserialize_prepare_stmt_response(st.reader.message(), st.flavor, response, diag);
37 Если (err)
38   Возвращает err
39 Записывает в res_ значение access::construct<statement>(response.id, response.num_params)
40 Записывает в remaining_meta_ значение response.num_columns + response.num_params
41 Возвращает error_code()
```

<a id="sym-1705503"></a>

## boost::mysql::detail::read_prepare_statement_response_algo::read_prepare_statement_response_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/prepare_statement.hpp, строка 45 · function

```
boost::mysql::detail::read_prepare_statement_response_algo::read_prepare_statement_response_algo(std::uint8_t seqnum)
```

AST · строки 45–45

```
45 Инициализирует — : sequence_number_(seqnum)
45 Пустое тело функции.
```

<a id="sym-1705504"></a>

## boost::mysql::detail::read_prepare_statement_response_algo::sequence_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/prepare_statement.hpp, строка 47 · function

```
std::uint8_t & boost::mysql::detail::read_prepare_statement_response_algo::sequence_number()
```

Границы Ctags · строки 47–47

```
47 Возвращает sequence_number_
```

<a id="sym-1705505"></a>

## boost::mysql::detail::read_prepare_statement_response_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/prepare_statement.hpp, строка 49 · function

```
next_action boost::mysql::detail::read_prepare_statement_response_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 49–73

```
51 Если (ec)
52   Возвращает ec
54 Выбор ветви — switch (resume_point_)
56   Ветка 0
59     Обновляет BOOST_MYSQL_YIELD(resume_point_, 1, st.read(sequence_number_)) операцией // Process response ec = с process_response(st, diag)
63     Если (ec)
64       Возвращает ec
68     Цикл — for (; remaining_meta_ > 0u; --remaining_meta_)
69       Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, st.read(sequence_number_))
72 Возвращает next_action()
```

<a id="sym-1705506"></a>

## boost::mysql::detail::read_prepare_statement_response_algo::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/prepare_statement.hpp, строка 75 · function

```
statement boost::mysql::detail::read_prepare_statement_response_algo::result(const connection_state_data &) const
```

AST · строки 75–75

```
75 Возвращает res_
```

<a id="sym-1705507"></a>

## boost::mysql::detail::prepare_statement_algo::prepare_statement_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/prepare_statement.hpp, строка 85 · function

```
boost::mysql::detail::prepare_statement_algo::prepare_statement_algo(prepare_statement_algo_params params)
```

AST · строки 85–88

```
86 Инициализирует — : read_response_st_(0u), stmt_sql_(params.stmt_sql)
87 Пустое тело функции.
```

<a id="sym-1705508"></a>

## boost::mysql::detail::prepare_statement_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/prepare_statement.hpp, строка 90 · function

```
next_action boost::mysql::detail::prepare_statement_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 90–118

```
92 Объявляет — next_action act;
94 Выбор ветви — switch (resume_point_)
96   Ветка 0
98     Записывает в ec значение st.check_status_ready()
99     Если (ec)
100       Возвращает ec
103     Вызывает BOOST_MYSQL_YIELD( resume_point_, 1, st.write(prepare_stmt_command{stmt_sql_}, read_response_st_.sequence_number()) )
108     Если (ec)
109       Возвращает ec
112     Цикл с условием — while (!(act = read_response_st_.resume(st, diag, ec)).is_done())
113       Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, act)
114     Возвращает act
117 Возвращает next_action()
```

<a id="sym-1705509"></a>

## boost::mysql::detail::prepare_statement_algo::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/prepare_statement.hpp, строка 120 · function

```
statement boost::mysql::detail::prepare_statement_algo::result(const connection_state_data & st) const
```

Возвращает результат read_response_st_.result с аргументами st. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает read_response_st_.result(st)
```

<a id="sym-1705510"></a>

## boost::mysql::detail::quit_connection_algo::quit_connection_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/quit_connection.hpp, строка 32 · function

```
boost::mysql::detail::quit_connection_algo::quit_connection_algo(quit_connection_algo_params)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1705511"></a>

## boost::mysql::detail::quit_connection_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/quit_connection.hpp, строка 34 · function

```
next_action boost::mysql::detail::quit_connection_algo::resume(connection_state_data & st,diagnostics &,error_code ec)
```

AST с фрагментами · строки 34–62

```
36 Выбор ветви — switch (resume_point_)
38   Ветка 0
43     Записывает в should_perform_shutdown_ значение st.tls_active
44     Записывает в st.status значение connection_status::not_connected
45     Записывает в st.tls_active значение false
48     Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, st.write(quit_command(), sequence_number_))
49     Если (ec)
50       Возвращает ec
55     Если (should_perform_shutdown_)
57       Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, next_action::ssl_shutdown())
61 Возвращает next_action()
```

<a id="sym-1705512"></a>

## boost::mysql::detail::read_buffer::read_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 43 · function

```
boost::mysql::detail::read_buffer::read_buffer(std::size_t size,std::size_t max_size=static_cast<std::size_t> (-1))
```

AST · строки 43–47

```
44 Инициализирует — : buffer_(size), max_size_(max_size)
46 Вызывает BOOST_ASSERT(size <= max_size_)
```

<a id="sym-1705513"></a>

## boost::mysql::detail::read_buffer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 49 · function

```
void boost::mysql::detail::read_buffer::reset()
```

AST · строки 49–54

```
51 Записывает в current_message_offset_ значение 0
52 Записывает в pending_offset_ значение 0
53 Записывает в free_offset_ значение 0
```

<a id="sym-1705514"></a>

## boost::mysql::detail::read_buffer::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 57 · function

```
const std::uint8_t * boost::mysql::detail::read_buffer::first() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает buffer_.data()
```

<a id="sym-1705515"></a>

## boost::mysql::detail::read_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 58 · function

```
std::size_t boost::mysql::detail::read_buffer::size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает buffer_.size()
```

<a id="sym-1705516"></a>

## boost::mysql::detail::read_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 59 · function

```
std::size_t boost::mysql::detail::read_buffer::max_size() const
```

AST · строки 59–59

```
59 Возвращает max_size_
```

<a id="sym-1705517"></a>

## boost::mysql::detail::read_buffer::reserved_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 62 · function

```
std::uint8_t * boost::mysql::detail::read_buffer::reserved_first()
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает buffer_.data()
```

<a id="sym-1705518"></a>

## boost::mysql::detail::read_buffer::reserved_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 63 · function

```
const std::uint8_t * boost::mysql::detail::read_buffer::reserved_first() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает buffer_.data()
```

<a id="sym-1705519"></a>

## boost::mysql::detail::read_buffer::current_message_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 64 · function

```
std::uint8_t * boost::mysql::detail::read_buffer::current_message_first()
```

AST · строки 64–64

```
64 Возвращает buffer_.data() + current_message_offset_
```

<a id="sym-1705520"></a>

## boost::mysql::detail::read_buffer::current_message_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 65 · function

```
const std::uint8_t * boost::mysql::detail::read_buffer::current_message_first() const
```

AST · строки 65–68

```
67 Возвращает buffer_.data() + current_message_offset_
```

<a id="sym-1705521"></a>

## boost::mysql::detail::read_buffer::pending_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 69 · function

```
std::uint8_t * boost::mysql::detail::read_buffer::pending_first()
```

AST · строки 69–69

```
69 Возвращает buffer_.data() + pending_offset_
```

<a id="sym-1705522"></a>

## boost::mysql::detail::read_buffer::pending_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 70 · function

```
const std::uint8_t * boost::mysql::detail::read_buffer::pending_first() const
```

AST · строки 70–70

```
70 Возвращает buffer_.data() + pending_offset_
```

<a id="sym-1705523"></a>

## boost::mysql::detail::read_buffer::free_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 71 · function

```
std::uint8_t * boost::mysql::detail::read_buffer::free_first()
```

AST · строки 71–71

```
71 Возвращает buffer_.data() + free_offset_
```

<a id="sym-1705524"></a>

## boost::mysql::detail::read_buffer::free_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 72 · function

```
const std::uint8_t * boost::mysql::detail::read_buffer::free_first() const
```

AST · строки 72–72

```
72 Возвращает buffer_.data() + free_offset_
```

<a id="sym-1705525"></a>

## boost::mysql::detail::read_buffer::reserved_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 74 · function

```
std::size_t boost::mysql::detail::read_buffer::reserved_size() const
```

AST · строки 74–74

```
74 Возвращает current_message_offset_
```

<a id="sym-1705526"></a>

## boost::mysql::detail::read_buffer::current_message_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 75 · function

```
std::size_t boost::mysql::detail::read_buffer::current_message_size() const
```

AST · строки 75–75

```
75 Возвращает pending_offset_ - current_message_offset_
```

<a id="sym-1705527"></a>

## boost::mysql::detail::read_buffer::pending_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 76 · function

```
std::size_t boost::mysql::detail::read_buffer::pending_size() const
```

AST · строки 76–76

```
76 Возвращает free_offset_ - pending_offset_
```

<a id="sym-1705528"></a>

## boost::mysql::detail::read_buffer::free_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 77 · function

```
std::size_t boost::mysql::detail::read_buffer::free_size() const
```

AST · строки 77–77

```
77 Возвращает buffer_.size() - free_offset_
```

<a id="sym-1705529"></a>

## boost::mysql::detail::read_buffer::reserved_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 79 · function

```
span<const std::uint8_t> boost::mysql::detail::read_buffer::reserved_area() const
```

AST · строки 79–79

```
79 Возвращает {reserved_first(), reserved_size()}
```

<a id="sym-1705530"></a>

## boost::mysql::detail::read_buffer::current_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 80 · function

```
span<const std::uint8_t> boost::mysql::detail::read_buffer::current_message() const
```

AST · строки 80–83

```
82 Возвращает {current_message_first(), current_message_size()}
```

<a id="sym-1705531"></a>

## boost::mysql::detail::read_buffer::pending_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 84 · function

```
span<const std::uint8_t> boost::mysql::detail::read_buffer::pending_area() const
```

AST · строки 84–84

```
84 Возвращает {pending_first(), pending_size()}
```

<a id="sym-1705532"></a>

## boost::mysql::detail::read_buffer::free_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 85 · function

```
span<std::uint8_t> boost::mysql::detail::read_buffer::free_area()
```

AST · строки 85–85

```
85 Возвращает {free_first(), free_size()}
```

<a id="sym-1705533"></a>

## boost::mysql::detail::read_buffer::move_to_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 88 · function

```
void boost::mysql::detail::read_buffer::move_to_pending(std::size_t length)
```

AST · строки 88–92

```
90 Вызывает BOOST_ASSERT(length <= free_size())
91 Обновляет free_offset_ операцией += с length
```

<a id="sym-1705534"></a>

## boost::mysql::detail::read_buffer::move_to_current_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 95 · function

```
void boost::mysql::detail::read_buffer::move_to_current_message(std::size_t length)
```

AST · строки 95–99

```
97 Вызывает BOOST_ASSERT(length <= pending_size())
98 Обновляет pending_offset_ операцией += с length
```

<a id="sym-1705535"></a>

## boost::mysql::detail::read_buffer::remove_current_message_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 104 · function

```
void boost::mysql::detail::read_buffer::remove_current_message_last(std::size_t length)
```

AST · строки 104–111

```
106 Вызывает BOOST_ASSERT(length <= current_message_size())
107 Вызывает BOOST_ASSERT(length > 0)
108 Вызывает std::memmove(pending_first() - length, pending_first(), pending_size())
109 Обновляет pending_offset_ операцией -= с length
110 Обновляет free_offset_ операцией -= с length
```

<a id="sym-1705536"></a>

## boost::mysql::detail::read_buffer::move_to_reserved

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 115 · function

```
void boost::mysql::detail::read_buffer::move_to_reserved(std::size_t length)
```

AST · строки 115–119

```
117 Вызывает BOOST_ASSERT(length <= current_message_size())
118 Обновляет current_message_offset_ операцией += с length
```

<a id="sym-1705537"></a>

## boost::mysql::detail::read_buffer::remove_reserved

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 122 · function

```
void boost::mysql::detail::read_buffer::remove_reserved()
```

AST · строки 122–138

```
124 Если (reserved_size() > 0)
127   Объявляет — void* to = buffer_.data();
128   Объявляет — const void* from = current_message_first();
129   Вызывает BOOST_ASSERT(to != nullptr)
130   Вызывает BOOST_ASSERT(from != nullptr)
131   Объявляет — std::size_t currmsg_size = current_message_size();
132   Объявляет — std::size_t pend_size = pending_size();
133   Вызывает std::memmove(to, from, currmsg_size + pend_size)
134   Записывает в current_message_offset_ значение 0
135   Записывает в pending_offset_ значение currmsg_size
136   Записывает в free_offset_ значение currmsg_size + pend_size
```

<a id="sym-1705538"></a>

## boost::mysql::detail::read_buffer::grow_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_buffer.hpp, строка 142 · function

```
BOOST_ATTRIBUTE_NODISCARD error_code boost::mysql::detail::read_buffer::grow_to_fit(std::size_t n)
```

AST · строки 142–152

```
144 Если (free_size() < n)
146   Объявляет — std::size_t new_size = buffer_.size() + n - free_size();
147   Если (new_size > max_size_)
148     Возвращает client_errc::max_buffer_size_exceeded
149   Вызывает buffer_.resize(new_size)
151 Возвращает error_code()
```

<a id="sym-1705539"></a>

## boost::mysql::detail::process_execution_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_resultset_head.hpp, строка 25 · function

```
error_code boost::mysql::detail::process_execution_response(connection_state_data & st,execution_processor & proc,span<const std::uint8_t> msg,diagnostics & diag)
```

AST · строки 25–44

```
32 Объявляет — auto response = deserialize_execute_response(msg, st.flavor, diag);
33 Объявляет — error_code err;
34 Выбор ветви — switch (response.type)
36   Ветка execute_response::type_t::error
36     Записывает в err значение response.data.err
36     Выходит из ближайшего цикла или switch — break;
37   Ветка execute_response::type_t::ok_packet
38     Записывает в st.backslash_escapes значение response.data.ok_pack.backslash_escapes()
39     Записывает в err значение proc.on_head_ok_packet(response.data.ok_pack, diag)
40     Выходит из ближайшего цикла или switch — break;
41   Ветка execute_response::type_t::num_fields
41     Вызывает proc.on_num_meta(response.data.num_fields)
41     Выходит из ближайшего цикла или switch — break;
43 Возвращает err
```

<a id="sym-1705540"></a>

## boost::mysql::detail::process_field_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_resultset_head.hpp, строка 46 · function

```
error_code boost::mysql::detail::process_field_definition(execution_processor & proc,span<const std::uint8_t> msg,diagnostics & diag)
```

AST · строки 46–60

```
53 Объявляет — coldef_view coldef{};
54 Объявляет — auto err = deserialize_column_definition(msg, coldef);
55 Если (err)
56   Возвращает err
59 Возвращает proc.on_meta(coldef, diag)
```

<a id="sym-1705541"></a>

## boost::mysql::detail::read_resultset_head_algo::maybe_set_status_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_resultset_head.hpp, строка 74 · function

```
void boost::mysql::detail::read_resultset_head_algo::maybe_set_status_ready(connection_state_data & st) const
```

AST · строки 74–78

```
76 Если (is_top_level_)
77   Записывает в st.status значение connection_status::ready
```

<a id="sym-1705542"></a>

## boost::mysql::detail::read_resultset_head_algo::read_resultset_head_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_resultset_head.hpp, строка 81 · function

```
boost::mysql::detail::read_resultset_head_algo::read_resultset_head_algo(read_resultset_head_algo_params params,bool is_top_level=true)
```

AST · строки 81–84

```
82 Инициализирует — : proc_(params.proc), is_top_level_(is_top_level)
83 Пустое тело функции.
```

<a id="sym-1705543"></a>

## boost::mysql::detail::read_resultset_head_algo::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_resultset_head.hpp, строка 86 · function

```
void boost::mysql::detail::read_resultset_head_algo::reset()
```

AST · строки 86–86

```
86 Записывает в state_ значение state_t{}
```

<a id="sym-1705544"></a>

## boost::mysql::detail::read_resultset_head_algo::processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_resultset_head.hpp, строка 88 · function

```
execution_processor & boost::mysql::detail::read_resultset_head_algo::processor()
```

Границы Ctags · строки 88–88

```
88 Возвращает *proc_
```

<a id="sym-1705545"></a>

## boost::mysql::detail::read_resultset_head_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_resultset_head.hpp, строка 90 · function

```
next_action boost::mysql::detail::read_resultset_head_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 90–153

```
92 Выбор ветви — switch (state_.resume_point)
94   Ветка 0
97     Если (!proc_->is_reading_head())
98       Возвращает next_action()
101     Если (is_top_level_)
103       Записывает в ec значение st.check_status_multi_function()
104       Если (ec)
105         Возвращает ec
109     Вызывает BOOST_MYSQL_YIELD(state_.resume_point, 1, st.read(proc_->sequence_number()))
110     Если (ec)
112       Вызывает maybe_set_status_ready(st)
113       Возвращает ec
118     Записывает в ec значение process_execution_response(st, *proc_, st.reader.message(), diag)
119     Если (ec)
121       Вызывает maybe_set_status_ready(st)
122       Возвращает ec
126     Цикл с условием — while (proc_->is_reading_meta())
129       Вызывает BOOST_MYSQL_YIELD(state_.resume_point, 2, st.read(proc_->sequence_number()))
130       Если (ec)
132         Вызывает maybe_set_status_ready(st)
133         Возвращает ec
137       Записывает в ec значение process_field_definition(*proc_, st.reader.message(), diag)
138       Если (ec)
140         Вызывает maybe_set_status_ready(st)
141         Возвращает ec
148     Если (proc_->is_complete() && is_top_level_)
149       Записывает в st.status значение connection_status::ready
152 Возвращает next_action()
```

<a id="sym-1705546"></a>

## boost::mysql::detail::read_some_rows_algo::process_some_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows.hpp, строка 41 · function

```
BOOST_ATTRIBUTE_NODISCARD std::pair<error_code,std::size_t> boost::mysql::detail::read_some_rows_algo::process_some_rows(connection_state_data & st,execution_processor & proc,output_ref output,diagnostics & diag)
```

Границы Ctags · строки 41–95

```
50 Объявляет — std::size_t read_rows = 0;
51 Объявляет — error_code err;
52 Вызывает proc.on_row_batch_start()
53 Цикл с условием — while (true)
56   Если (st.reader.error())
57     Возвращает {st.reader.error(), read_rows}
60   Объявляет — auto buff = st.reader.message();
63   Объявляет — auto res = deserialize_row_message(buff, st.flavor, diag);
64   Если (res.type == row_message::type_t::error)
66     Записывает в err значение res.data.err
68   Иначе
68     Если (res.type == row_message::type_t::row)
70       Вызывает output.set_offset(read_rows)
71       Записывает в err значение proc.on_row(res.data.row, output, st.shared_fields)
72       Если (!err)
73         Операция — ++read_rows
75     Иначе
77       Записывает в st.backslash_escapes значение res.data.ok_pack.backslash_escapes()
78       Записывает в err значение proc.on_row_ok_packet(res.data.ok_pack)
81   Если (err)
82     Возвращает {err, read_rows}
85   Если (!proc.is_reading_rows() || read_rows >= output.max_size())
86     Выходит из ближайшего цикла или switch — break;
89   Вызывает st.reader.prepare_read(proc.sequence_number())
90   Если (!st.reader.done())
91     Выходит из ближайшего цикла или switch — break;
93 Вызывает proc.on_row_batch_finish()
94 Возвращает {error_code(), read_rows}
```

<a id="sym-1705547"></a>

## boost::mysql::detail::read_some_rows_algo::maybe_set_status_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows.hpp, строка 99 · function

```
void boost::mysql::detail::read_some_rows_algo::maybe_set_status_ready(connection_state_data & st) const
```

AST · строки 99–103

```
101 Если (is_top_level_)
102   Записывает в st.status значение connection_status::ready
```

<a id="sym-1705548"></a>

## boost::mysql::detail::read_some_rows_algo::read_some_rows_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows.hpp, строка 106 · function

```
boost::mysql::detail::read_some_rows_algo::read_some_rows_algo(read_some_rows_algo_params params,bool is_top_level=true)
```

AST · строки 106–109

```
107 Инициализирует — : proc_(params.proc), output_(params.output), is_top_level_(is_top_level)
108 Пустое тело функции.
```

<a id="sym-1705549"></a>

## boost::mysql::detail::read_some_rows_algo::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows.hpp, строка 111 · function

```
void boost::mysql::detail::read_some_rows_algo::reset()
```

AST · строки 111–111

```
111 Записывает в state_ значение state_t{}
```

<a id="sym-1705550"></a>

## boost::mysql::detail::read_some_rows_algo::processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows.hpp, строка 113 · function

```
const execution_processor & boost::mysql::detail::read_some_rows_algo::processor() const
```

Границы Ctags · строки 113–113

```
113 Возвращает *proc_
```

<a id="sym-1705551"></a>

## boost::mysql::detail::read_some_rows_algo::processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows.hpp, строка 114 · function

```
execution_processor & boost::mysql::detail::read_some_rows_algo::processor()
```

Границы Ctags · строки 114–114

```
114 Возвращает *proc_
```

<a id="sym-1705552"></a>

## boost::mysql::detail::read_some_rows_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows.hpp, строка 116 · function

```
next_action boost::mysql::detail::read_some_rows_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 116–163

```
118 Выбор ветви — switch (state_.resume_point)
120   Ветка 0
124     Вызывает st.shared_fields.clear()
127     Если (!processor().is_reading_rows())
128       Возвращает next_action()
131     Если (is_top_level_)
133       Записывает в ec значение st.check_status_multi_function()
134       Если (ec)
135         Возвращает ec
140     Вызывает BOOST_MYSQL_YIELD(state_.resume_point, 1, st.read(proc_->sequence_number(), true))
141     Если (ec)
144       Вызывает maybe_set_status_ready(st)
145       Возвращает ec
149     Записывает в std::tie(ec, state_.rows_read) значение process_some_rows(st, *proc_, output_, diag)
150     Если (ec)
153       Вызывает maybe_set_status_ready(st)
154       Возвращает ec
158     Если (proc_->is_complete() && is_top_level_)
159       Записывает в st.status значение connection_status::ready
162 Возвращает next_action()
```

<a id="sym-1705553"></a>

## boost::mysql::detail::read_some_rows_algo::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows.hpp, строка 165 · function

```
std::size_t boost::mysql::detail::read_some_rows_algo::result(const connection_state_data &) const
```

AST · строки 165–165

```
165 Возвращает state_.rows_read
```

<a id="sym-1705554"></a>

## boost::mysql::detail::read_some_rows_dynamic_algo::read_some_rows_dynamic_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows_dynamic.hpp, строка 32 · function

```
boost::mysql::detail::read_some_rows_dynamic_algo::read_some_rows_dynamic_algo(read_some_rows_dynamic_algo_params params)
```

AST · строки 32–35

```
33 Инициализирует — : read_some_rows_algo(read_some_rows_algo_params{params.exec_st, output_ref()})
34 Пустое тело функции.
```

<a id="sym-1705555"></a>

## boost::mysql::detail::read_some_rows_dynamic_algo::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/read_some_rows_dynamic.hpp, строка 37 · function

```
rows_view boost::mysql::detail::read_some_rows_dynamic_algo::result(const connection_state_data & st) const
```

AST · строки 37–42

```
39 Объявляет — std::size_t num_rows = read_some_rows_algo::result(st);
40 Объявляет — std::size_t num_cols = static_cast<const execution_state_impl&>(processor()).meta().size();
41 Возвращает access::construct<rows_view>(st.shared_fields.data(), num_rows * num_cols, num_cols)
```

<a id="sym-1705556"></a>

## boost::mysql::detail::read_reset_connection_response_algo::read_reset_connection_response_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/reset_connection.hpp, строка 31 · function

```
boost::mysql::detail::read_reset_connection_response_algo::read_reset_connection_response_algo(std::uint8_t seqnum)
```

AST · строки 31–31

```
31 Инициализирует — : seqnum_(seqnum)
31 Пустое тело функции.
```

<a id="sym-1705557"></a>

## boost::mysql::detail::read_reset_connection_response_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/reset_connection.hpp, строка 33 · function

```
next_action boost::mysql::detail::read_reset_connection_response_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 33–58

```
35 Выбор ветви — switch (resume_point_)
37   Ветка 0
40     Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, st.read(seqnum_))
41     Если (ec)
42       Возвращает ec
45     Записывает в ec значение st.deserialize_ok(diag)
46     Если (!ec)
51       Записывает в st.current_charset значение character_set{}
57 Возвращает ec
```

<a id="sym-1705558"></a>

## boost::mysql::detail::setup_reset_connection_pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/reset_connection.hpp, строка 61 · function

```
run_pipeline_algo_params boost::mysql::detail::setup_reset_connection_pipeline(connection_state_data & st)
```

AST · строки 61–75

```
64 Вызывает st.write_buffer.clear()
65 Записывает в st.shared_pipeline_stages[0] значение { pipeline_stage_kind::reset_connection, serialize_top_level_checked(reset_connection_command{}, st.write_buffer), {} }
70 Возвращает { st.write_buffer, {st.shared_pipeline_stages.data(), 1}, nullptr }
```

<a id="sym-1705559"></a>

## boost::mysql::detail::run_pipeline_algo::any_read_algo::any_read_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/run_pipeline.hpp, строка 50 · function

```
boost::mysql::detail::run_pipeline_algo::any_read_algo::any_read_algo()
```

AST · строки 50–50

```
50 Инициализирует — : nothing{}
50 Пустое тело функции.
```

<a id="sym-1705560"></a>

## boost::mysql::detail::run_pipeline_algo::setup_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/run_pipeline.hpp, строка 64 · function

```
void boost::mysql::detail::run_pipeline_algo::setup_response()
```

AST · строки 64–83

```
66 Если (response_)
69   Вызывает response_->resize(stages_.size())
72   Цикл — for (std::size_t i = 0u; i < stages_.size(); ++i)
76     Объявляет — auto& impl = access::get_impl((*response_)[i]);
77     Если (stages_[i].kind == pipeline_stage_kind::execute)
78       Вызывает impl.emplace_results()
79     Иначе
80       Вызывает impl.emplace_error()
```

<a id="sym-1705561"></a>

## boost::mysql::detail::run_pipeline_algo::setup_current_stage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/run_pipeline.hpp, строка 85 · function

```
void boost::mysql::detail::run_pipeline_algo::setup_current_stage(const connection_state_data & st)
```

AST · строки 85–119

```
88 Вызывает temp_diag_.clear()
91 Объявляет — auto stage = stages_[current_stage_index_];
92 Выбор ветви — switch (stage.kind)
94   Ветка pipeline_stage_kind::execute
96     Вызывает BOOST_ASSERT(response_ != nullptr)
97     Объявляет — auto& processor = access::get_impl((*response_)[current_stage_index_]).get_processor();
98     Вызывает processor.reset(stage.stage_specific.enc, st.meta_mode)
99     Записывает в processor.sequence_number() значение stage.seqnum
100     Записывает в read_response_algo_.execute значение {&processor}
101     Выходит из ближайшего цикла или switch — break;
103   Ветка pipeline_stage_kind::prepare_statement
104     Записывает в read_response_algo_.prepare_statement значение {stage.seqnum}
105     Выходит из ближайшего цикла или switch — break;
106   Ветка pipeline_stage_kind::close_statement
108     Записывает в read_response_algo_.nothing значение nullptr
109     Выходит из ближайшего цикла или switch — break;
110   Ветка pipeline_stage_kind::set_character_set
111     Записывает в read_response_algo_.set_character_set значение {stage.stage_specific.charset, stage.seqnum}
112     Выходит из ближайшего цикла или switch — break;
113   Ветка pipeline_stage_kind::reset_connection
114     Записывает в read_response_algo_.reset_connection значение {stage.seqnum}
115     Выходит из ближайшего цикла или switch — break;
116   Ветка pipeline_stage_kind::ping
116     Записывает в read_response_algo_.ping значение {stage.seqnum}
116     Выходит из ближайшего цикла или switch — break;
117   Ветка default
117     Вызывает BOOST_ASSERT(false)
```

<a id="sym-1705562"></a>

## boost::mysql::detail::run_pipeline_algo::set_stage_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/run_pipeline.hpp, строка 121 · function

```
void boost::mysql::detail::run_pipeline_algo::set_stage_error(error_code ec,diagnostics && diag)
```

AST · строки 121–127

```
123 Если (response_)
125   Вызывает access::get_impl((*response_)[current_stage_index_]).set_error(ec, std::move(diag))
```

<a id="sym-1705563"></a>

## boost::mysql::detail::run_pipeline_algo::on_stage_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/run_pipeline.hpp, строка 129 · function

```
void boost::mysql::detail::run_pipeline_algo::on_stage_finished(const connection_state_data & st,diagnostics & output_diag,error_code stage_ec)
```

AST · строки 129–164

```
131 Если (stage_ec)
135   Если (is_fatal_error(stage_ec))
137     Записывает в pipeline_ec_ значение stage_ec
138     Записывает в output_diag значение temp_diag_
139     Записывает в has_hatal_error_ значение true
141   Иначе
141     Если (!pipeline_ec_)
144       Записывает в pipeline_ec_ значение stage_ec
145       Записывает в output_diag значение temp_diag_
149   Если (response_ != nullptr)
151     Вызывает set_stage_error(stage_ec, std::move(temp_diag_))
154 Иначе
156   Если (stages_[current_stage_index_].kind == pipeline_stage_kind::prepare_statement)
159     Вызывает BOOST_ASSERT(response_ != nullptr)
160     Вызывает access::get_impl((*response_)[current_stage_index_]) .set_result(read_response_algo_.prepare_statement.result(st))
```

<a id="sym-1705564"></a>

## boost::mysql::detail::run_pipeline_algo::resume_read_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/run_pipeline.hpp, строка 166 · function

```
next_action boost::mysql::detail::run_pipeline_algo::resume_read_algo(connection_state_data & st,error_code ec)
```

AST · строки 166–181

```
168 Выбор ветви — switch (stages_[current_stage_index_].kind)
170   Ветка pipeline_stage_kind::execute
170     Возвращает read_response_algo_.execute.resume(st, temp_diag_, ec)
171   Ветка pipeline_stage_kind::prepare_statement
172     Возвращает read_response_algo_.prepare_statement.resume(st, temp_diag_, ec)
173   Ветка pipeline_stage_kind::reset_connection
174     Возвращает read_response_algo_.reset_connection.resume(st, temp_diag_, ec)
175   Ветка pipeline_stage_kind::set_character_set
176     Возвращает read_response_algo_.set_character_set.resume(st, temp_diag_, ec)
177   Ветка pipeline_stage_kind::ping
177     Возвращает read_response_algo_.ping.resume(st, temp_diag_, ec)
178   Ветка pipeline_stage_kind::close_statement
178     Возвращает next_action()
179   Ветка default
179     Вызывает BOOST_ASSERT(false)
179     Возвращает next_action()
```

<a id="sym-1705565"></a>

## boost::mysql::detail::run_pipeline_algo::run_pipeline_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/run_pipeline.hpp, строка 184 · function

```
boost::mysql::detail::run_pipeline_algo::run_pipeline_algo(run_pipeline_algo_params params)
```

AST · строки 184–187

```
185 Инициализирует — : request_buffer_(params.request_buffer), stages_(params.request_stages), response_(params.response)
186 Пустое тело функции.
```

<a id="sym-1705566"></a>

## boost::mysql::detail::run_pipeline_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/run_pipeline.hpp, строка 189 · function

```
next_action boost::mysql::detail::run_pipeline_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 189–243

```
191 Объявляет — next_action act;
193 Выбор ветви — switch (resume_point_)
195   Ветка 0
198     Вызывает setup_response()
201     Если (stages_.empty())
202       Выходит из ближайшего цикла или switch — break;
205     Записывает в ec значение st.check_status_ready()
206     Если (ec)
207       Возвращает ec
210     Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, next_action::write({request_buffer_, false}))
213     Если (ec)
215       Записывает в pipeline_ec_ значение ec
216       Записывает в has_hatal_error_ значение true
220     Цикл — for (; current_stage_index_ < stages_.size(); ++current_stage_index_)
223       Если (has_hatal_error_)
225         Вызывает set_stage_error(pipeline_ec_, diagnostics(diag))
226         Переходит к следующей итерации — continue;
230       Вызывает setup_current_stage(st)
233       Вызывает ec.clear()
234       Цикл с условием — while (!(act = resume_read_algo(st, ec)).is_done())
235         Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, act)
238       Вызывает on_stage_finished(st, diag, act.error())
242 Возвращает pipeline_ec_
```

<a id="sym-1705567"></a>

## boost::mysql::detail::compose_set_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/set_character_set.hpp, строка 33 · function

```
system::result<std::string> boost::mysql::detail::compose_set_names(character_set charset)
```

AST · строки 33–42

```
36 Вызывает BOOST_ASSERT(charset.name != nullptr)
39 Объявляет — format_context ctx(format_options{ascii_charset, true});
40 Вызывает ctx.append_raw("SET NAMES ").append_value(charset.name)
41 Возвращает std::move(ctx).get()
```

<a id="sym-1705568"></a>

## boost::mysql::detail::read_set_character_set_response_algo::read_set_character_set_response_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/set_character_set.hpp, строка 51 · function

```
boost::mysql::detail::read_set_character_set_response_algo::read_set_character_set_response_algo(character_set charset,std::uint8_t seqnum)
```

AST · строки 51–54

```
52 Инициализирует — : charset_(charset), seqnum_(seqnum)
53 Пустое тело функции.
```

<a id="sym-1705569"></a>

## boost::mysql::detail::read_set_character_set_response_algo::charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/set_character_set.hpp, строка 55 · function

```
character_set boost::mysql::detail::read_set_character_set_response_algo::charset() const
```

AST · строки 55–55

```
55 Возвращает charset_
```

<a id="sym-1705570"></a>

## boost::mysql::detail::read_set_character_set_response_algo::sequence_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/set_character_set.hpp, строка 56 · function

```
std::uint8_t & boost::mysql::detail::read_set_character_set_response_algo::sequence_number()
```

Границы Ctags · строки 56–56

```
56 Возвращает seqnum_
```

<a id="sym-1705571"></a>

## boost::mysql::detail::read_set_character_set_response_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/set_character_set.hpp, строка 58 · function

```
next_action boost::mysql::detail::read_set_character_set_response_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 58–81

```
62 Выбор ветви — switch (resume_point_)
64   Ветка 0
67     Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, st.read(seqnum_))
68     Если (ec)
69       Возвращает ec
72     Записывает в ec значение st.deserialize_ok(diag)
73     Если (ec)
74       Возвращает ec
77     Записывает в st.current_charset значение charset_
80 Возвращает next_action()
```

<a id="sym-1705572"></a>

## boost::mysql::detail::set_character_set_algo::compose_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/set_character_set.hpp, строка 89 · function

```
next_action boost::mysql::detail::set_character_set_algo::compose_request(connection_state_data & st)
```

AST · строки 89–95

```
91 Объявляет — auto q = compose_set_names(read_response_st_.charset());
92 Если (q.has_error())
93   Возвращает q.error()
94 Возвращает st.write(query_command{q.value()}, read_response_st_.sequence_number())
```

<a id="sym-1705573"></a>

## boost::mysql::detail::set_character_set_algo::set_character_set_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/set_character_set.hpp, строка 98 · function

```
boost::mysql::detail::set_character_set_algo::set_character_set_algo(set_character_set_algo_params params)
```

AST · строки 98–101

```
99 Инициализирует — : read_response_st_(params.charset, 0u)
100 Пустое тело функции.
```

<a id="sym-1705574"></a>

## boost::mysql::detail::set_character_set_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/set_character_set.hpp, строка 103 · function

```
next_action boost::mysql::detail::set_character_set_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 103–130

```
105 Объявляет — next_action act;
109 Выбор ветви — switch (resume_point_)
111   Ветка 0
114     Записывает в ec значение st.check_status_ready()
115     Если (ec)
116       Возвращает ec
119     Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, compose_request(st))
120     Если (ec)
121       Возвращает ec
124     Цикл с условием — while (!(act = read_response_st_.resume(st, diag, ec)).is_done())
125       Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, act)
126     Возвращает act
129 Возвращает next_action()
```

<a id="sym-1705575"></a>

## boost::mysql::detail::query_with_params::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/start_execution.hpp, строка 44 · function

```
void boost::mysql::detail::query_with_params::serialize(serialization_context & ctx) const
```

AST · строки 44–57

```
47 Объявляет — auto fmt_ctx = access::construct<format_context_base>(output_string_ref::create(ctx), opts);
50 Вызывает ctx.add(0x03)
53 Вызывает vformat_sql_to(fmt_ctx, query, args)
56 Вызывает ctx.add_error(fmt_ctx.error_state())
```

<a id="sym-1705576"></a>

## boost::mysql::detail::start_execution_algo::seqnum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/start_execution.hpp, строка 67 · function

```
std::uint8_t & boost::mysql::detail::start_execution_algo::seqnum()
```

Границы Ctags · строки 67–67

```
67 Возвращает processor().sequence_number()
```

<a id="sym-1705577"></a>

## boost::mysql::detail::start_execution_algo::processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/start_execution.hpp, строка 68 · function

```
execution_processor & boost::mysql::detail::start_execution_algo::processor()
```

Возвращает результат read_head_st_.processor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–68

```
68 Возвращает read_head_st_.processor()
```

<a id="sym-1705578"></a>

## boost::mysql::detail::start_execution_algo::get_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/start_execution.hpp, строка 70 · function

```
resultset_encoding boost::mysql::detail::start_execution_algo::get_encoding(any_execution_request::type_t type)
```

AST · строки 70–79

```
72 Выбор ветви — switch (type)
74   Ветка any_execution_request::type_t::query
75   Ветка any_execution_request::type_t::query_with_params
75     Возвращает resultset_encoding::text
76   Ветка any_execution_request::type_t::stmt
76     Возвращает resultset_encoding::binary
77   Ветка default
77     Вызывает BOOST_ASSERT(false)
77     Возвращает resultset_encoding::text
```

<a id="sym-1705579"></a>

## boost::mysql::detail::start_execution_algo::write_query_with_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/start_execution.hpp, строка 81 · function

```
next_action boost::mysql::detail::start_execution_algo::write_query_with_params(connection_state_data & st,any_execution_request::data_t::query_with_params_t data)
```

AST · строки 81–95

```
87 Если (st.current_charset.name == nullptr)
89   Возвращает error_code(client_errc::unknown_character_set)
91 Объявляет — format_options opts{st.current_charset, st.backslash_escapes};
94 Возвращает st.write(query_with_params{data.query, data.args, opts}, seqnum())
```

<a id="sym-1705580"></a>

## boost::mysql::detail::start_execution_algo::write_stmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/start_execution.hpp, строка 97 · function

```
next_action boost::mysql::detail::start_execution_algo::write_stmt(connection_state_data & st,any_execution_request::data_t::stmt_t data)
```

AST · строки 97–102

```
99 Если (data.num_params != data.params.size())
100   Возвращает error_code(client_errc::wrong_num_params)
101 Возвращает st.write(execute_stmt_command{data.stmt_id, data.params}, seqnum())
```

<a id="sym-1705581"></a>

## boost::mysql::detail::start_execution_algo::compose_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/start_execution.hpp, строка 104 · function

```
next_action boost::mysql::detail::start_execution_algo::compose_request(connection_state_data & st)
```

AST · строки 104–114

```
106 Выбор ветви — switch (req_.type)
108   Ветка any_execution_request::type_t::query
108     Возвращает st.write(query_command{req_.data.query}, seqnum())
109   Ветка any_execution_request::type_t::query_with_params
110     Возвращает write_query_with_params(st, req_.data.query_with_params)
111   Ветка any_execution_request::type_t::stmt
111     Возвращает write_stmt(st, req_.data.stmt)
112   Ветка default
112     Вызывает BOOST_ASSERT(false)
112     Возвращает next_action()
```

<a id="sym-1705582"></a>

## boost::mysql::detail::start_execution_algo::start_execution_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/start_execution.hpp, строка 119 · function

```
boost::mysql::detail::start_execution_algo::start_execution_algo(start_execution_algo_params params,bool is_top_level=true)
```

AST · строки 119–122

```
120 Инициализирует — : read_head_st_({params.proc}, false), req_(params.req), is_top_level_(is_top_level)
121 Пустое тело функции.
```

<a id="sym-1705583"></a>

## boost::mysql::detail::start_execution_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/start_execution.hpp, строка 124 · function

```
next_action boost::mysql::detail::start_execution_algo::resume(connection_state_data & st,diagnostics & diag,error_code ec)
```

AST с фрагментами · строки 124–171

```
126 Объявляет — next_action act;
128 Выбор ветви — switch (resume_point_)
130   Ветка 0
132     Если (is_top_level_)
134       Записывает в ec значение st.check_status_ready()
135       Если (ec)
136         Возвращает ec
140     Вызывает processor().reset(get_encoding(req_.type), st.meta_mode)
143     Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, compose_request(st))
144     Если (ec)
145       Возвращает ec
150     Если (is_top_level_)
151       Записывает в st.status значение connection_status::engaged_in_multi_function
154     Цикл с условием — while (!(act = read_head_st_.resume(st, diag, ec)).is_done())
155       Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, act)
158     Если (act.error())
160       Если (is_top_level_)
161         Записывает в st.status значение connection_status::ready
162       Возвращает act
166     Если (processor().is_complete() && is_top_level_)
167       Записывает в st.status значение connection_status::ready
170 Возвращает next_action()
```

<a id="sym-1705584"></a>

## boost::mysql::detail::valgrind_make_mem_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/top_level_algo.hpp, строка 36 · function

```
void boost::mysql::detail::valgrind_make_mem_defined(const void * data,std::size_t size)
```

Передаёт управление VALGRIND_MAKE_MEM_DEFINED с аргументами data, size. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает VALGRIND_MAKE_MEM_DEFINED(data, size)
```

<a id="sym-1705585"></a>

## boost::mysql::detail::top_level_algo::top_level_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/top_level_algo.hpp, строка 59 · function

```
boost::mysql::detail::top_level_algo::top_level_algo(connection_state_data & st,diagnostics & diag,Args &&...args)
```

AST · строки 59–62

```
60 Инициализирует — : st_(&st), diag_(&diag), algo_(std::forward<Args>(args)...)
61 Пустое тело функции.
```

<a id="sym-1705586"></a>

## boost::mysql::detail::top_level_algo::inner_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/top_level_algo.hpp, строка 64 · function

```
const InnerAlgo & boost::mysql::detail::top_level_algo::inner_algo() const
```

Границы Ctags · строки 64–64

```
64 Возвращает algo_
```

<a id="sym-1705587"></a>

## boost::mysql::detail::top_level_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/sansio/top_level_algo.hpp, строка 66 · function

```
next_action boost::mysql::detail::top_level_algo::resume(error_code ec,std::size_t bytes_transferred)
```

AST с фрагментами · строки 66–144

```
68 Объявляет — next_action act;
70 Выбор ветви — switch (resume_point_)
72   Ветка 0
76     Вызывает BOOST_ASSERT(!st_->op_in_progress)
77     Записывает в st_->op_in_progress значение true
80     Цикл с условием — while (true)
83       Записывает в act значение algo_.resume(*st_, *diag_, ec)
86       Если (act.is_done())
89         Записывает в st_->op_in_progress значение false
92         Возвращает act
94       Иначе
94         Если (act.type() == next_action_type::read)
98           Цикл с условием — while (!st_->reader.done() && !ec)
100             Записывает в ec значение st_->reader.prepare_buffer()
101             Если (ec)
102               Выходит из ближайшего цикла или switch — break;
103             Вызывает BOOST_MYSQL_YIELD( resume_point_, 1, next_action::read({st_->reader.buffer(), st_->tls_active}) )
108             Вызывает valgrind_make_mem_defined(st_->reader.buffer().data(), bytes_transferred)
109             Вызывает st_->reader.resume(bytes_transferred)
113           Если (!ec)
114             Записывает в ec значение st_->reader.error()
118         Иначе
118           Если (act.type() == next_action_type::write)
121             Записывает в bytes_to_write_ значение act.write_args().buffer
123             Цикл с условием — while (!bytes_to_write_.empty() && !ec)
125               Вызывает BOOST_MYSQL_YIELD( resume_point_, 2, next_action::write({bytes_to_write_, st_->tls_active}) )
130               Записывает в bytes_to_write_ значение bytes_to_write_.subspan(bytes_transferred)
135           Иначе
138             Вызывает BOOST_MYSQL_YIELD(resume_point_, 3, act)
143 Возвращает next_action()
```

<a id="sym-1705588"></a>

## boost::mysql::detail::default_ssl_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/ssl_context_with_default.hpp, строка 18 · function

```
asio::ssl::context & boost::mysql::detail::default_ssl_context()
```

Границы Ctags · строки 18–24

```
22 Объявляет — static asio::ssl::context ctx(asio::ssl::context::tlsv12_client);
23 Возвращает ctx
```

<a id="sym-1705589"></a>

## boost::mysql::detail::ssl_context_with_default::ssl_context_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/ssl_context_with_default.hpp, строка 31 · function

```
boost::mysql::detail::ssl_context_with_default::ssl_context_with_default(asio::ssl::context * ctx)
```

AST · строки 31–31

```
31 Инициализирует — : impl_(ctx)
31 Пустое тело функции.
```

<a id="sym-1705590"></a>

## boost::mysql::detail::ssl_context_with_default::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/ssl_context_with_default.hpp, строка 33 · function

```
asio::ssl::context & boost::mysql::detail::ssl_context_with_default::get()
```

Границы Ctags · строки 33–38

```
35 Если (impl_ == nullptr)
36   Записывает в impl_ значение &default_ssl_context()
37 Возвращает *impl_
```

<a id="sym-1705591"></a>

## boost::mysql::detail::ssl_context_with_default::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/ssl_context_with_default.hpp, строка 41 · function

```
const asio::ssl::context * boost::mysql::detail::ssl_context_with_default::get_ptr() const
```

AST · строки 41–41

```
41 Возвращает impl_
```

<a id="sym-1705592"></a>

## boost::mysql::detail::variant_stream_state::variant_stream_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 50 · function

```
boost::mysql::detail::variant_stream_state::variant_stream_state(asio::any_io_executor ex,asio::ssl::context * ctx)
```

AST · строки 50–50

```
50 Инициализирует — : sock(ex), ssl_ctx(ctx)
50 Пустое тело функции.
```

<a id="sym-1705593"></a>

## boost::mysql::detail::variant_stream_state::create_ssl_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 52 · function

```
asio::ssl::stream<asio::generic::stream_protocol::socket &> & boost::mysql::detail::variant_stream_state::create_ssl_stream()
```

Границы Ctags · строки 52–59

```
57 Вызывает ssl.emplace(sock, ssl_ctx.get())
58 Возвращает *ssl
```

<a id="sym-1705594"></a>

## boost::mysql::detail::vsconnect_action::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 84 · function

```
boost::mysql::detail::vsconnect_action::data_t::data_t(error_code v)
```

AST · строки 84–84

```
84 Инициализирует — : err(v)
84 Пустое тело функции.
```

<a id="sym-1705595"></a>

## boost::mysql::detail::vsconnect_action::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 85 · function

```
boost::mysql::detail::vsconnect_action::data_t::data_t(resolve_t v)
```

AST · строки 85–85

```
85 Инициализирует — : resolve(v)
85 Пустое тело функции.
```

<a id="sym-1705596"></a>

## boost::mysql::detail::vsconnect_action::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 86 · function

```
boost::mysql::detail::vsconnect_action::data_t::data_t(span<const asio::generic::stream_protocol::endpoint> v)
```

AST · строки 86–86

```
86 Инициализирует — : connect(v)
86 Пустое тело функции.
```

<a id="sym-1705597"></a>

## boost::mysql::detail::vsconnect_action::vsconnect_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 93 · function

```
boost::mysql::detail::vsconnect_action::vsconnect_action(immediate_tag)
```

AST · строки 93–93

```
93 Инициализирует — : type(vsconnect_action_type::immediate), data(error_code())
93 Пустое тело функции.
```

<a id="sym-1705598"></a>

## boost::mysql::detail::vsconnect_action::vsconnect_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 94 · function

```
boost::mysql::detail::vsconnect_action::vsconnect_action(error_code v={})
```

AST · строки 94–94

```
94 Инициализирует — : type(vsconnect_action_type::none), data(v)
94 Пустое тело функции.
```

<a id="sym-1705599"></a>

## boost::mysql::detail::vsconnect_action::vsconnect_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 95 · function

```
boost::mysql::detail::vsconnect_action::vsconnect_action(data_t::resolve_t v)
```

AST · строки 95–95

```
95 Инициализирует — : type(vsconnect_action_type::resolve), data(v)
95 Пустое тело функции.
```

<a id="sym-1705600"></a>

## boost::mysql::detail::vsconnect_action::vsconnect_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 96 · function

```
boost::mysql::detail::vsconnect_action::vsconnect_action(span<const asio::generic::stream_protocol::endpoint> v)
```

AST · строки 96–99

```
97 Инициализирует — : type(vsconnect_action_type::connect), data(v)
98 Пустое тело функции.
```

<a id="sym-1705601"></a>

## boost::mysql::detail::variant_stream_connect_algo::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 111 · function

```
const std::string & boost::mysql::detail::variant_stream_connect_algo::address() const
```

Границы Ctags · строки 111–111

```
111 Возвращает access::get_impl(*addr_).address
```

<a id="sym-1705602"></a>

## boost::mysql::detail::variant_stream_connect_algo::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 112 · function

```
asio::any_io_executor boost::mysql::detail::variant_stream_connect_algo::get_executor() const
```

Возвращает результат st_->sock.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает st_->sock.get_executor()
```

<a id="sym-1705603"></a>

## boost::mysql::detail::variant_stream_connect_algo::variant_stream_connect_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 115 · function

```
boost::mysql::detail::variant_stream_connect_algo::variant_stream_connect_algo(variant_stream_state & st,const any_address & addr)
```

AST · строки 115–115

```
115 Инициализирует — : st_(&st), addr_(&addr)
115 Пустое тело функции.
```

<a id="sym-1705604"></a>

## boost::mysql::detail::variant_stream_connect_algo::resolver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 117 · function

```
asio::ip::tcp::resolver & boost::mysql::detail::variant_stream_connect_algo::resolver()
```

Границы Ctags · строки 117–117

```
117 Возвращает *resolv_
```

<a id="sym-1705605"></a>

## boost::mysql::detail::variant_stream_connect_algo::socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 118 · function

```
asio::generic::stream_protocol::socket & boost::mysql::detail::variant_stream_connect_algo::socket()
```

Границы Ctags · строки 118–118

```
118 Возвращает st_->sock
```

<a id="sym-1705606"></a>

## boost::mysql::detail::variant_stream_connect_algo::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 120 · function

```
vsconnect_action boost::mysql::detail::variant_stream_connect_algo::resume(error_code ec,const asio::ip::tcp::resolver::results_type * resolver_results,asio::cancellation_type_t cancel_state)
```

AST · строки 120–187

```
127 Если (ec)
128   Возвращает ec
134 Если (!!(cancel_state & asio::cancellation_type_t::terminal))
135   Возвращает error_code(asio::error::operation_aborted)
137 Выбор ветви — switch (resume_point_)
139   Ветка 0
142     Записывает в st_->sock значение asio::generic::stream_protocol::socket(get_executor())
145     Если (addr_->type() == address_type::host_and_port)
148       Вызывает resolv_.emplace(get_executor())
151       Записывает в service_ значение std::to_string(addr_->port())
152       Вызывает BOOST_MYSQL_YIELD(resume_point_, 1, vsconnect_action({&address(), &service_}))
157       Вызывает endpoints_.reserve(resolver_results->size())
158       Перебор — for (const auto& entry : *resolver_results)
160         Вызывает endpoints_.push_back(entry.endpoint())
163     Иначе
165       Вызывает BOOST_ASSERT(addr_->type() == address_type::unix_path)
166       Ветка препроцессора — #ifdef BOOST_ASIO_HAS_LOCAL_SOCKETS
167         Вызывает endpoints_.push_back(asio::local::stream_protocol::endpoint(address()))
168         Ветка препроцессора — #else
169           Вызывает BOOST_MYSQL_YIELD(resume_point_, 3, vsconnect_action::immediate_tag{})
170           Возвращает vsconnect_action(asio::error::operation_not_supported)
175     Вызывает BOOST_MYSQL_YIELD(resume_point_, 2, vsconnect_action{endpoints_})
178     Если (addr_->type() == address_type::host_and_port)
180       Вызывает st_->sock.set_option(asio::ip::tcp::no_delay(true))
186 Возвращает {}
```

<a id="sym-1705607"></a>

## boost::mysql::detail::variant_stream::variant_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 194 · function

```
boost::mysql::detail::variant_stream::variant_stream(asio::any_io_executor ex,asio::ssl::context * ctx)
```

AST · строки 194–194

```
194 Инициализирует — : st_(std::move(ex), ctx)
194 Пустое тело функции.
```

<a id="sym-1705608"></a>

## boost::mysql::detail::variant_stream::supports_ssl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 196 · function

```
bool boost::mysql::detail::variant_stream::supports_ssl() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–196

```
196 Возвращает true
```

<a id="sym-1705609"></a>

## boost::mysql::detail::variant_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 200 · function

```
executor_type boost::mysql::detail::variant_stream::get_executor()
```

Возвращает результат st_.sock.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает st_.sock.get_executor()
```

<a id="sym-1705610"></a>

## boost::mysql::detail::variant_stream::ssl_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 203 · function

```
void boost::mysql::detail::variant_stream::ssl_handshake(error_code & ec)
```

AST · строки 203–206

```
205 Вызывает st_.create_ssl_stream().handshake(asio::ssl::stream_base::client, ec)
```

<a id="sym-1705611"></a>

## boost::mysql::detail::variant_stream::async_ssl_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 209 · function

```
void boost::mysql::detail::variant_stream::async_ssl_handshake(CompletionToken && token)
```

AST · строки 209–213

```
211 Вызывает st_.create_ssl_stream()
212 Вызывает st_.ssl->async_handshake(asio::ssl::stream_base::client, std::forward<CompletionToken>(token))
```

<a id="sym-1705612"></a>

## boost::mysql::detail::variant_stream::ssl_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 215 · function

```
void boost::mysql::detail::variant_stream::ssl_shutdown(error_code & ec)
```

AST · строки 215–219

```
217 Вызывает BOOST_ASSERT(st_.ssl.has_value())
218 Вызывает st_.ssl->shutdown(ec)
```

<a id="sym-1705613"></a>

## boost::mysql::detail::variant_stream::async_ssl_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 222 · function

```
void boost::mysql::detail::variant_stream::async_ssl_shutdown(CompletionToken && token)
```

AST · строки 222–226

```
224 Вызывает BOOST_ASSERT(st_.ssl.has_value())
225 Вызывает st_.ssl->async_shutdown(std::forward<CompletionToken>(token))
```

<a id="sym-1705614"></a>

## boost::mysql::detail::variant_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 229 · function

```
std::size_t boost::mysql::detail::variant_stream::read_some(asio::mutable_buffer buff,bool use_ssl,error_code & ec)
```

AST · строки 229–240

```
231 Если (use_ssl)
233   Вызывает BOOST_ASSERT(st_.ssl.has_value())
234   Возвращает st_.ssl->read_some(buff, ec)
236 Иначе
238   Возвращает st_.sock.read_some(buff, ec)
```

<a id="sym-1705615"></a>

## boost::mysql::detail::variant_stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 243 · function

```
void boost::mysql::detail::variant_stream::async_read_some(asio::mutable_buffer buff,bool use_ssl,CompletionToken && token)
```

AST · строки 243–254

```
245 Если (use_ssl)
247   Вызывает BOOST_ASSERT(st_.ssl.has_value())
248   Вызывает st_.ssl->async_read_some(buff, std::forward<CompletionToken>(token))
250 Иначе
252   Вызывает st_.sock.async_read_some(buff, std::forward<CompletionToken>(token))
```

<a id="sym-1705616"></a>

## boost::mysql::detail::variant_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 257 · function

```
std::size_t boost::mysql::detail::variant_stream::write_some(boost::asio::const_buffer buff,bool use_ssl,error_code & ec)
```

AST · строки 257–268

```
259 Если (use_ssl)
261   Вызывает BOOST_ASSERT(st_.ssl.has_value())
262   Возвращает st_.ssl->write_some(buff, ec)
264 Иначе
266   Возвращает st_.sock.write_some(buff, ec)
```

<a id="sym-1705617"></a>

## boost::mysql::detail::variant_stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 271 · function

```
void boost::mysql::detail::variant_stream::async_write_some(boost::asio::const_buffer buff,bool use_ssl,CompletionToken && token)
```

AST · строки 271–282

```
273 Если (use_ssl)
275   Вызывает BOOST_ASSERT(st_.ssl.has_value())
276   Возвращает st_.ssl->async_write_some(buff, std::forward<CompletionToken>(token))
278 Иначе
280   Возвращает st_.sock.async_write_some(buff, std::forward<CompletionToken>(token))
```

<a id="sym-1705618"></a>

## boost::mysql::detail::variant_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 285 · function

```
void boost::mysql::detail::variant_stream::connect(const void * server_address,error_code & output_ec)
```

AST · строки 285–309

```
288 Объявляет — variant_stream_connect_algo algo(st_, *static_cast<const any_address*>(server_address));
289 Объявляет — error_code ec;
290 Объявляет — asio::ip::tcp::resolver::results_type resolver_results;
293 Цикл с условием — while (true)
296   Объявляет — auto act = algo.resume(ec, &resolver_results, asio::cancellation_type_t::none);
297   Выбор ветви — switch (act.type)
299     Ветка vsconnect_action_type::connect
299       Вызывает asio::connect(st_.sock, act.data.connect, ec)
299       Выходит из ближайшего цикла или switch — break;
300     Ветка vsconnect_action_type::resolve
301       Записывает в resolver_results значение algo.resolver() .resolve(*act.data.resolve.hostname, *act.data.resolve.service, ec)
303       Выходит из ближайшего цикла или switch — break;
304     Ветка vsconnect_action_type::immediate
304       Выходит из ближайшего цикла или switch — break;
305     Ветка vsconnect_action_type::none
305       Записывает в output_ec значение act.data.err
305       Завершает вызов без значения
306     Ветка default
306       Вызывает BOOST_ASSERT(false)
```

<a id="sym-1705619"></a>

## boost::mysql::detail::variant_stream::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 312 · function

```
void boost::mysql::detail::variant_stream::async_connect(const void * server_address,CompletionToken && token)
```

AST · строки 312–319

```
314 Вызывает asio::async_compose<CompletionToken, void(error_code)>( connect_op(*this, *static_cast<const any_address*>(server_address)), token, get_executor() )
```

<a id="sym-1705620"></a>

## boost::mysql::detail::variant_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 321 · function

```
void boost::mysql::detail::variant_stream::close(error_code & ec)
```

AST · строки 321–325

```
323 Вызывает st_.sock.shutdown(asio::generic::stream_protocol::socket::shutdown_both, ec)
324 Вызывает st_.sock.close(ec)
```

<a id="sym-1705621"></a>

## boost::mysql::detail::variant_stream::socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 328 · function

```
const asio::generic::stream_protocol::socket & boost::mysql::detail::variant_stream::socket() const
```

Границы Ctags · строки 328–328

```
328 Возвращает st_.sock
```

<a id="sym-1705622"></a>

## boost::mysql::detail::variant_stream::connect_op::connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 337 · function

```
boost::mysql::detail::variant_stream::connect_op::connect_op(variant_stream & this_obj,const any_address & server_address)
```

AST · строки 337–340

```
338 Инициализирует — : algo_(new variant_stream_connect_algo(this_obj.st_, server_address))
339 Пустое тело функции.
```

<a id="sym-1705623"></a>

## boost::mysql::detail::variant_stream::connect_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 343 · function

```
void boost::mysql::detail::variant_stream::connect_op::operator ()(Self & self,error_code ec={},const asio::ip::tcp::resolver::results_type & resolver_results={} )
```

AST · строки 343–371

```
349 Объявляет — auto act = algo_->resume(ec, &resolver_results, self.cancelled());
350 Выбор ветви — switch (act.type)
352   Ветка vsconnect_action_type::connect
353     Вызывает asio::async_connect(algo_->socket(), act.data.connect, std::move(self))
354     Выходит из ближайшего цикла или switch — break;
355   Ветка vsconnect_action_type::resolve
356     Вызывает algo_->resolver() .async_resolve(*act.data.resolve.hostname, *act.data.resolve.service, std::move(self))
358     Выходит из ближайшего цикла или switch — break;
359   Ветка vsconnect_action_type::immediate
360     Вызывает asio::dispatch( asio::get_associated_immediate_executor(self, self.get_io_executor()), std::move(self) )
364     Выходит из ближайшего цикла или switch — break;
365   Ветка vsconnect_action_type::none
366     Вызывает algo_.reset()
367     Вызывает self.complete(act.data.err)
368     Выходит из ближайшего цикла или switch — break;
369   Ветка default
369     Вызывает BOOST_ASSERT(false)
```

<a id="sym-1705624"></a>

## boost::mysql::detail::variant_stream::connect_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/internal/variant_stream.hpp, строка 375 · function

```
void boost::mysql::detail::variant_stream::connect_op::operator ()(Self & self,error_code ec,asio::generic::stream_protocol::endpoint)
```

AST · строки 375–378

```
377 Вызывает (*this)(self, ec, asio::ip::tcp::resolver::results_type{})
```

<a id="sym-1705625"></a>

## boost::mysql::is_fatal_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/is_fatal_error.ipp, строка 18 · function

```
bool boost::mysql::is_fatal_error(error_code ec)
```

Границы Ctags · строки 18–96

```
21 Если (!ec)
22   Возвращает false
25 Объявляет — const auto& cat = ec.category();
27 Если (cat == get_common_server_category())
31   Объявляет — auto code = static_cast<common_server_errc>(ec.value());
32   Выбор ветви — switch (code)
36     Ветка common_server_errc::er_unknown_com_error
37     Ветка common_server_errc::er_aborting_connection
38     Ветка common_server_errc::er_net_packet_too_large
39     Ветка common_server_errc::er_net_read_error_from_pipe
40     Ветка common_server_errc::er_net_fcntl_error
41     Ветка common_server_errc::er_net_packets_out_of_order
42     Ветка common_server_errc::er_net_uncompress_error
43     Ветка common_server_errc::er_net_read_error
44     Ветка common_server_errc::er_net_read_interrupted
45     Ветка common_server_errc::er_net_error_on_write
46     Ветка common_server_errc::er_net_write_interrupted
47     Ветка common_server_errc::er_malformed_packet
48     Ветка common_server_errc::er_zlib_z_buf_error
49     Ветка common_server_errc::er_zlib_z_data_error
50     Ветка common_server_errc::er_zlib_z_mem_error
50       Возвращает true
51     Ветка default
51       Возвращает false
54 Иначе
54   Если (cat == get_mysql_server_category() || cat == get_mariadb_server_category())
57     Возвращает false
59   Иначе
59     Если (cat == get_client_category())
61       Объявляет — auto code = static_cast<client_errc>(ec.value());
62       Выбор ветви — switch (code)
65         Ветка client_errc::incomplete_message
66         Ветка client_errc::protocol_value_error
67         Ветка client_errc::extra_bytes
68         Ветка client_errc::sequence_number_mismatch
71         Ветка client_errc::max_buffer_size_exceeded
76         Ветка client_errc::metadata_check_failed
77         Ветка client_errc::num_resultsets_mismatch
78         Ветка client_errc::row_type_mismatch
79         Ветка client_errc::static_row_parsing_error
83         Ветка client_errc::server_doesnt_support_ssl
84         Ветка client_errc::unknown_auth_plugin
85         Ветка client_errc::server_unsupported
86         Ветка client_errc::auth_plugin_requires_ssl
86           Возвращает true
88         Ветка default
88           Возвращает false
91     Иначе
94       Возвращает true
```

<a id="sym-1705626"></a>

## boost::mysql::detail::meta_check_context::add_field_absent_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/meta_check_context.ipp, строка 15 · function

```
void boost::mysql::detail::meta_check_context::add_field_absent_error()
```

Границы Ctags · строки 15–28

```
17 Объявляет — auto& stream = add_error();
18 Операция — stream << "Field "
19 Вызывает insert_field_name(stream)
20 Если (has_field_names(name_table_))
22   Операция — stream << " is not present in the data returned by the server"
24 Иначе
26   Операция — stream << " can't be mapped: there are more fields in your C++ data type than in your query"
```

<a id="sym-1705627"></a>

## boost::mysql::detail::meta_check_context::add_type_mismatch_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/meta_check_context.ipp, строка 30 · function

```
void boost::mysql::detail::meta_check_context::add_type_mismatch_error(const char * cpp_type_name)
```

Границы Ctags · строки 30–37

```
32 Объявляет — auto& stream = add_error();
33 Операция — stream << "Incompatible types for field "
34 Вызывает insert_field_name(stream)
35 Операция — stream << ": C++ type '" << cpp_type_name << "' is not compatible with DB type '" << column_type_to_str(current_meta()) << "'"
```

<a id="sym-1705628"></a>

## boost::mysql::detail::meta_check_context::add_nullability_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/meta_check_context.ipp, строка 39 · function

```
void boost::mysql::detail::meta_check_context::add_nullability_error()
```

Границы Ctags · строки 39–46

```
41 Объявляет — auto& stream = add_error();
42 Операция — stream << "NULL checks failed for field "
43 Вызывает insert_field_name(stream)
44 Операция — stream << ": the database type may be NULL, but the C++ type cannot. Use std::optional<T> or " "boost::optional<T>"
```

<a id="sym-1705629"></a>

## boost::mysql::detail::meta_check_context::check_errors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/meta_check_context.ipp, строка 48 · function

```
boost::mysql::error_code boost::mysql::detail::meta_check_context::check_errors(diagnostics & diag) const
```

Границы Ctags · строки 48–56

```
50 Если (errors_ != nullptr)
52   Вызывает access::get_impl(diag).assign_client(errors_->str())
53   Возвращает client_errc::metadata_check_failed
55 Возвращает error_code()
```

<a id="sym-1705630"></a>

## boost::mysql::detail::is_pfr_reflectable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pfr.hpp, строка 45 · function

```
bool boost::mysql::detail::is_pfr_reflectable()
```

AST с фрагментами · строки 45–54

```
47 Возвращает std::is_class<T>::value && !std::is_const<T>::value // is_implicitly_reflectable_v returns always false when implicit reflection // (which requires structured bindings and C++17) is not available #if BOOST_PFR_ENABLE_IMPLICIT_REFLECTION && pfr::is_implicitly_reflectable_v<T, struct mysql_tag> #endif
```

<a id="sym-1705631"></a>

## boost::mysql::detail::to_name_table_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pfr.hpp, строка 63 · function

```
std::array<string_view,N> boost::mysql::detail::to_name_table_storage(std::array<std::string_view,N> input)
```

AST · строки 63–69

```
65 Объявляет — std::array<string_view, N> res;
66 Цикл — for (std::size_t i = 0; i < N; ++i)
67   Записывает в res[i] значение input[i]
68 Возвращает res
```

<a id="sym-1705632"></a>

## boost::mysql::detail::to_name_table_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pfr.hpp, строка 72 · function

```
std::array<string_view,0u> boost::mysql::detail::to_name_table_storage(std::array<std::nullptr_t,0u>)
```

AST · строки 72–75

```
74 Возвращает {}
```

<a id="sym-1705633"></a>

## boost::mysql::detail::row_traits::name_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pfr.hpp, строка 92 · function

```
name_table_t boost::mysql::detail::row_traits::name_table()
```

AST · строки 92–92

```
92 Возвращает pfr_names_storage<T>
```

<a id="sym-1705634"></a>

## boost::mysql::detail::row_traits::for_each_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pfr.hpp, строка 95 · function

```
void boost::mysql::detail::row_traits::for_each_member(T & to,F && function)
```

AST · строки 95–98

```
97 Вызывает pfr::for_each_field(to, std::forward<F>(function))
```

<a id="sym-1705635"></a>

## boost::mysql::detail::row_traits::name_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pfr.hpp, строка 115 · function

```
name_table_t boost::mysql::detail::row_traits::name_table()
```

AST · строки 115–115

```
115 Возвращает {}
```

<a id="sym-1705636"></a>

## boost::mysql::detail::row_traits::for_each_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pfr.hpp, строка 118 · function

```
void boost::mysql::detail::row_traits::for_each_member(T & to,F && function)
```

AST · строки 118–121

```
120 Вызывает pfr::for_each_field(to, std::forward<F>(function))
```

<a id="sym-1705637"></a>

## boost::mysql::pipeline_request::add_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pipeline.ipp, строка 29 · function

```
boost::mysql::pipeline_request & boost::mysql::pipeline_request::add_execute(string_view query)
```

Границы Ctags · строки 29–38

```
31 Вызывает impl_.stages_.reserve(impl_.stages_.size() + 1)
32 Вызывает impl_.stages_.push_back({ detail::pipeline_stage_kind::execute, detail::serialize_top_level_checked(detail::query_command{query}, impl_.buffer_), detail::resultset_encoding::text, })
37 Возвращает *this
```

<a id="sym-1705638"></a>

## boost::mysql::pipeline_request::add_execute_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pipeline.ipp, строка 40 · function

```
boost::mysql::pipeline_request & boost::mysql::pipeline_request::add_execute_range(statement stmt,span<const field_view> params)
```

Границы Ctags · строки 40–58

```
45 Если (params.size() != stmt.num_params())
47   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("Wrong number of actual parameters supplied to a prepared statement") )
51 Вызывает impl_.stages_.reserve(impl_.stages_.size() + 1)
52 Вызывает impl_.stages_.push_back({ detail::pipeline_stage_kind::execute, detail::serialize_top_level_checked(detail::execute_stmt_command{stmt.id(), params}, impl_.buffer_), detail::resultset_encoding::binary, })
57 Возвращает *this
```

<a id="sym-1705639"></a>

## boost::mysql::pipeline_request::add_prepare_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pipeline.ipp, строка 60 · function

```
boost::mysql::pipeline_request & boost::mysql::pipeline_request::add_prepare_statement(string_view stmt_sql)
```

Границы Ctags · строки 60–69

```
62 Вызывает impl_.stages_.reserve(impl_.stages_.size() + 1)
63 Вызывает impl_.stages_.push_back({ detail::pipeline_stage_kind::prepare_statement, detail::serialize_top_level_checked(detail::prepare_stmt_command{stmt_sql}, impl_.buffer_), {}, })
68 Возвращает *this
```

<a id="sym-1705640"></a>

## boost::mysql::pipeline_request::add_close_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pipeline.ipp, строка 71 · function

```
boost::mysql::pipeline_request & boost::mysql::pipeline_request::add_close_statement(statement stmt)
```

Границы Ctags · строки 71–80

```
73 Вызывает impl_.stages_.reserve(impl_.stages_.size() + 1)
74 Вызывает impl_.stages_.push_back({ detail::pipeline_stage_kind::close_statement, detail::serialize_top_level_checked(detail::close_stmt_command{stmt.id()}, impl_.buffer_), {}, })
79 Возвращает *this
```

<a id="sym-1705641"></a>

## boost::mysql::pipeline_request::add_reset_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pipeline.ipp, строка 82 · function

```
boost::mysql::pipeline_request & boost::mysql::pipeline_request::add_reset_connection()
```

Границы Ctags · строки 82–91

```
84 Вызывает impl_.stages_.reserve(impl_.stages_.size() + 1)
85 Вызывает impl_.stages_.push_back({ detail::pipeline_stage_kind::reset_connection, detail::serialize_top_level_checked(detail::reset_connection_command{}, impl_.buffer_), {}, })
90 Возвращает *this
```

<a id="sym-1705642"></a>

## boost::mysql::pipeline_request::add_set_character_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pipeline.ipp, строка 93 · function

```
boost::mysql::pipeline_request & boost::mysql::pipeline_request::add_set_character_set(character_set charset)
```

Границы Ctags · строки 93–107

```
95 Объявляет — auto q = detail::compose_set_names(charset);
96 Если (q.has_error())
98   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("Invalid character set name"))
100 Вызывает impl_.stages_.reserve(impl_.stages_.size() + 1)
101 Вызывает impl_.stages_.push_back({ detail::pipeline_stage_kind::set_character_set, detail::serialize_top_level_checked(detail::query_command{*q}, impl_.buffer_), charset, })
106 Возвращает *this
```

<a id="sym-1705643"></a>

## boost::mysql::stage_response::check_has_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pipeline.ipp, строка 109 · function

```
void boost::mysql::stage_response::check_has_results() const
```

Границы Ctags · строки 109–117

```
111 Если (!has_results())
113   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("stage_response::as_results: object doesn't contain results") )
```

<a id="sym-1705644"></a>

## boost::mysql::stage_response::as_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/pipeline.ipp, строка 119 · function

```
boost::mysql::statement boost::mysql::stage_response::as_statement() const
```

Границы Ctags · строки 119–128

```
121 Если (!has_statement())
123   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("stage_response::as_statement: object doesn't contain a statement") )
127 Возвращает variant2::unsafe_get<1>(impl_.value)
```

<a id="sym-1705645"></a>

## boost::mysql::detail::resultset_container::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 17 · function

```
boost::mysql::detail::per_resultset_data & boost::mysql::detail::resultset_container::emplace_back()
```

Границы Ctags · строки 17–30

```
19 Если (!first_has_data_)
21   Записывает в first_ значение per_resultset_data()
22   Записывает в first_has_data_ значение true
23   Возвращает first_
25 Иначе
27   Вызывает rest_.emplace_back()
28   Возвращает rest_.back()
```

<a id="sym-1705646"></a>

## boost::mysql::detail::results_impl::get_out_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 32 · function

```
boost::mysql::row_view boost::mysql::detail::results_impl::get_out_params() const
```

Границы Ctags · строки 32–44

```
34 Вызывает BOOST_ASSERT(is_complete())
35 Цикл — for (std::size_t i = 0; i < per_result_.size(); ++i)
37   Если (per_result_[i].is_out_params)
39     Объявляет — auto res = get_rows(i);
40     Возвращает res.empty() ? row_view() : res[0]
43 Возвращает row_view()
```

<a id="sym-1705647"></a>

## boost::mysql::detail::results_impl::reset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 46 · function

```
void boost::mysql::detail::results_impl::reset_impl()
```

Границы Ctags · строки 46–53

```
48 Вызывает meta_.clear()
49 Вызывает per_result_.clear()
50 Вызывает info_.clear()
51 Вызывает rows_.clear()
52 Записывает в num_fields_at_batch_start_ значение no_batch
```

<a id="sym-1705648"></a>

## boost::mysql::detail::results_impl::on_num_meta_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 55 · function

```
void boost::mysql::detail::results_impl::on_num_meta_impl(std::size_t num_columns)
```

Границы Ctags · строки 55–60

```
57 Объявляет — auto& resultset_data = add_resultset();
58 Вызывает meta_.reserve(meta_.size() + num_columns)
59 Записывает в resultset_data.num_columns значение num_columns
```

<a id="sym-1705649"></a>

## boost::mysql::detail::results_impl::on_head_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 63 · function

```
boost::mysql::error_code boost::mysql::detail::results_impl::on_head_ok_packet_impl(const ok_view & pack,diagnostics &)
```

AST · строки 63–68

```
65 Вызывает add_resultset()
66 Вызывает on_ok_packet_impl(pack)
67 Возвращает error_code()
```

<a id="sym-1705650"></a>

## boost::mysql::detail::results_impl::on_meta_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 71 · function

```
boost::mysql::error_code boost::mysql::detail::results_impl::on_meta_impl(const coldef_view & coldef,bool,diagnostics &)
```

AST · строки 71–75

```
73 Вызывает meta_.push_back(create_meta(coldef))
74 Возвращает error_code()
```

<a id="sym-1705651"></a>

## boost::mysql::detail::results_impl::on_row_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 78 · function

```
boost::mysql::error_code boost::mysql::detail::results_impl::on_row_impl(span<const std::uint8_t> msg,const output_ref &,std::vector<field_view> &)
```

AST · строки 78–93

```
80 Вызывает BOOST_ASSERT(has_active_batch())
83 Объявляет — std::size_t num_fields = current_resultset().num_columns;
84 Объявляет — span<field_view> storage = rows_.add_fields(num_fields);
85 Операция — ++current_resultset().num_rows
88 Объявляет — auto err = deserialize_row(encoding(), msg, current_resultset_meta(), storage);
89 Если (err)
90   Возвращает err
92 Возвращает error_code()
```

<a id="sym-1705652"></a>

## boost::mysql::detail::results_impl::on_row_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 95 · function

```
boost::mysql::error_code boost::mysql::detail::results_impl::on_row_ok_packet_impl(const ok_view & pack)
```

Границы Ctags · строки 95–99

```
97 Вызывает on_ok_packet_impl(pack)
98 Возвращает error_code()
```

<a id="sym-1705653"></a>

## boost::mysql::detail::results_impl::on_row_batch_start_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 101 · function

```
void boost::mysql::detail::results_impl::on_row_batch_start_impl()
```

Границы Ctags · строки 101–105

```
103 Вызывает BOOST_ASSERT(!has_active_batch())
104 Записывает в num_fields_at_batch_start_ значение rows_.fields().size()
```

<a id="sym-1705654"></a>

## boost::mysql::detail::results_impl::on_row_batch_finish_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 107 · function

```
void boost::mysql::detail::results_impl::on_row_batch_finish_impl()
```

Передаёт управление finish_batch без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 107–107

```
107 Вызывает finish_batch()
```

<a id="sym-1705655"></a>

## boost::mysql::detail::results_impl::finish_batch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 109 · function

```
void boost::mysql::detail::results_impl::finish_batch()
```

Границы Ctags · строки 109–119

```
111 Если (has_active_batch())
113   Вызывает rows_.copy_strings_as_offsets( num_fields_at_batch_start_, rows_.fields().size() - num_fields_at_batch_start_ )
117   Записывает в num_fields_at_batch_start_ значение no_batch
```

<a id="sym-1705656"></a>

## boost::mysql::detail::results_impl::add_resultset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 121 · function

```
boost::mysql::detail::per_resultset_data & boost::mysql::detail::results_impl::add_resultset()
```

Границы Ctags · строки 121–129

```
124 Объявляет — auto& resultset_data = per_result_.emplace_back();
125 Записывает в resultset_data.meta_offset значение meta_.size()
126 Записывает в resultset_data.field_offset значение rows_.fields().size()
127 Записывает в resultset_data.info_offset значение info_.size()
128 Возвращает resultset_data
```

<a id="sym-1705657"></a>

## boost::mysql::detail::results_impl::on_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/results_impl.ipp, строка 131 · function

```
void boost::mysql::detail::results_impl::on_ok_packet_impl(const ok_view & pack)
```

Границы Ctags · строки 131–146

```
133 Объявляет — auto& resultset_data = current_resultset();
134 Записывает в resultset_data.affected_rows значение pack.affected_rows
135 Записывает в resultset_data.last_insert_id значение pack.last_insert_id
136 Записывает в resultset_data.warnings значение pack.warnings
137 Записывает в resultset_data.info_size значение pack.info.size()
138 Записывает в resultset_data.has_ok_packet_data значение true
139 Записывает в resultset_data.is_out_params значение pack.is_out_params()
140 Вызывает info_.insert(info_.end(), pack.info.begin(), pack.info.end())
141 Если (!pack.more_results())
143   Вызывает finish_batch()
144   Вызывает rows_.offsets_to_string_views()
```

<a id="sym-1705658"></a>

## boost::mysql::resultset::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/resultset.ipp, строка 15 · function

```
void boost::mysql::resultset::assign(resultset_view v)
```

Границы Ctags · строки 15–38

```
17 Записывает в has_value_ значение v.has_value()
18 Если (has_value_)
20   Вызывает meta_.assign(v.meta().begin(), v.meta().end())
21   Записывает в rws_ значение v.rows()
22   Записывает в affected_rows_ значение v.affected_rows()
23   Записывает в last_insert_id_ значение v.last_insert_id()
24   Записывает в warnings_ значение static_cast<std::uint16_t>(v.warning_count())
25   Вызывает info_.assign(v.info().begin(), v.info().end())
26   Записывает в is_out_params_ значение v.is_out_params()
28 Иначе
30   Вызывает meta_.clear()
31   Записывает в rws_ значение ::boost::mysql::rows()
32   Записывает в affected_rows_ значение 0
33   Записывает в last_insert_id_ значение 0
34   Записывает в warnings_ значение 0
35   Вызывает info_.clear()
36   Записывает в is_out_params_ значение false
```

<a id="sym-1705659"></a>

## boost::mysql::detail::get_string_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 19 · function

```
std::size_t boost::mysql::detail::get_string_size(field_view f)
```

AST · строки 19–27

```
21 Выбор ветви — switch (f.kind())
23   Ветка field_kind::string
23     Возвращает f.get_string().size()
24   Ветка field_kind::blob
24     Возвращает f.get_blob().size()
25   Ветка default
25     Возвращает 0
```

<a id="sym-1705660"></a>

## boost::mysql::detail::copy_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 29 · function

```
unsigned char * boost::mysql::detail::copy_string(unsigned char * buffer_it,field_view & f)
```

AST · строки 29–39

```
31 Объявляет — auto str = f.get_string();
32 Если (!str.empty())
34   Вызывает std::memcpy(buffer_it, str.data(), str.size())
35   Записывает в f значение field_view(string_view(reinterpret_cast<const char*>(buffer_it), str.size()))
36   Обновляет buffer_it операцией += с str.size()
38 Возвращает buffer_it
```

<a id="sym-1705661"></a>

## boost::mysql::detail::copy_blob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 41 · function

```
unsigned char * boost::mysql::detail::copy_blob(unsigned char * buffer_it,field_view & f)
```

AST · строки 41–51

```
43 Объявляет — auto b = f.get_blob();
44 Если (!b.empty())
46   Вызывает std::memcpy(buffer_it, b.data(), b.size())
47   Записывает в f значение field_view(blob_view(buffer_it, b.size()))
48   Обновляет buffer_it операцией += с b.size()
50 Возвращает buffer_it
```

<a id="sym-1705662"></a>

## boost::mysql::detail::copy_string_as_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 53 · function

```
std::size_t boost::mysql::detail::copy_string_as_offset(unsigned char * buffer_first,std::size_t offset,field_view & f)
```

AST · строки 53–63

```
55 Объявляет — auto str = f.get_string();
56 Если (!str.empty())
58   Вызывает std::memcpy(buffer_first + offset, str.data(), str.size())
59   Записывает в f значение detail::access::construct<field_view>(detail::string_view_offset{offset, str.size()}, false)
60   Возвращает str.size()
62 Возвращает 0
```

<a id="sym-1705663"></a>

## boost::mysql::detail::copy_blob_as_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 65 · function

```
std::size_t boost::mysql::detail::copy_blob_as_offset(unsigned char * buffer_first,std::size_t offset,field_view & f)
```

AST · строки 65–75

```
67 Объявляет — auto str = f.get_blob();
68 Если (!str.empty())
70   Вызывает std::memcpy(buffer_first + offset, str.data(), str.size())
71   Записывает в f значение detail::access::construct<field_view>(detail::string_view_offset{offset, str.size()}, true)
72   Возвращает str.size()
74 Возвращает 0
```

<a id="sym-1705664"></a>

## boost::mysql::detail::copy_strings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 77 · function

```
void boost::mysql::detail::copy_strings(std::vector<field_view> & fields,std::vector<unsigned char> & string_buffer)
```

AST · строки 77–101

```
80 Объявляет — std::size_t size = 0;
81 Перебор — for (auto f : fields)
83   Обновляет size операцией += с get_string_size(f)
87 Вызывает string_buffer.resize(string_buffer.size() + size)
90 Объявляет — unsigned char* buffer_it = string_buffer.data();
91 Перебор — for (auto& f : fields)
93   Выбор ветви — switch (f.kind())
95     Ветка field_kind::string
95       Записывает в buffer_it значение copy_string(buffer_it, f)
95       Выходит из ближайшего цикла или switch — break;
96     Ветка field_kind::blob
96       Записывает в buffer_it значение copy_blob(buffer_it, f)
96       Выходит из ближайшего цикла или switch — break;
97     Ветка default
97       Выходит из ближайшего цикла или switch — break;
100 Вызывает BOOST_ASSERT(buffer_it == string_buffer.data() + size)
```

<a id="sym-1705665"></a>

## boost::mysql::detail::offset_to_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 103 · function

```
field_view boost::mysql::detail::offset_to_string_view(field_view fv,const std::uint8_t * buffer_first)
```

AST · строки 103–121

```
105 Объявляет — auto& impl = detail::access::get_impl(fv);
106 Если (impl.is_string_offset())
108   Возвращает field_view(string_view( reinterpret_cast<const char*>(buffer_first) + impl.repr.sv_offset_.offset, impl.repr.sv_offset_.size ))
113 Иначе
113   Если (impl.is_blob_offset())
115     Возвращает field_view(blob_view(buffer_first + impl.repr.sv_offset_.offset, impl.repr.sv_offset_.size))
117   Иначе
119     Возвращает fv
```

<a id="sym-1705666"></a>

## boost::mysql::detail::row_impl::row_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 127 · function

```
boost::mysql::detail::row_impl::row_impl(const field_view * fields,std::size_t size)
```

Передаёт управление copy_strings с аргументами fields_, string_buffer_. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 127–131

```
130 Вызывает copy_strings(fields_, string_buffer_)
```

<a id="sym-1705667"></a>

## boost::mysql::detail::row_impl::row_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 133 · function

```
boost::mysql::detail::row_impl::row_impl(const row_impl & rhs)
```

Передаёт управление copy_strings с аргументами fields_, string_buffer_. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 133–136

```
135 Вызывает copy_strings(fields_, string_buffer_)
```

<a id="sym-1705668"></a>

## boost::mysql::detail::row_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 138 · function

```
boost::mysql::detail::row_impl & boost::mysql::detail::row_impl::operator =(const row_impl & rhs)
```

Границы Ctags · строки 138–142

```
140 Вызывает assign(rhs.fields_.data(), rhs.fields_.size())
141 Возвращает *this
```

<a id="sym-1705669"></a>

## boost::mysql::detail::row_impl::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 144 · function

```
void boost::mysql::detail::row_impl::assign(const field_view * fields,std::size_t size)
```

Границы Ctags · строки 144–158

```
148 Если (fields_.data() == fields)
150   Вызывает BOOST_ASSERT(fields_.size() == size)
152 Иначе
154   Вызывает fields_.assign(fields, fields + size)
155   Вызывает string_buffer_.clear()
156   Вызывает copy_strings(fields_, string_buffer_)
```

<a id="sym-1705670"></a>

## boost::mysql::detail::row_impl::copy_strings_as_offsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 160 · function

```
void boost::mysql::detail::row_impl::copy_strings_as_offsets(std::size_t first,std::size_t num_fields)
```

Границы Ctags · строки 160–190

```
163 Вызывает BOOST_ASSERT(first <= fields_.size())
164 Вызывает BOOST_ASSERT(first + num_fields <= fields_.size())
167 Объявляет — std::size_t size = 0;
168 Цикл — for (std::size_t i = first; i < first + num_fields; ++i)
170   Обновляет size операцией += с get_string_size(fields_[i])
174 Объявляет — std::size_t old_string_buffer_size = string_buffer_.size();
175 Вызывает string_buffer_.resize(old_string_buffer_size + size)
178 Объявляет — std::size_t offset = old_string_buffer_size;
179 Цикл — for (std::size_t i = first; i < first + num_fields; ++i)
181   Объявляет — auto& f = fields_[i];
182   Выбор ветви — switch (f.kind())
184     Ветка field_kind::string
184       Обновляет offset операцией += с copy_string_as_offset(string_buffer_.data(), offset, f)
184       Выходит из ближайшего цикла или switch — break;
185     Ветка field_kind::blob
185       Обновляет offset операцией += с copy_blob_as_offset(string_buffer_.data(), offset, f)
185       Выходит из ближайшего цикла или switch — break;
186     Ветка default
186       Выходит из ближайшего цикла или switch — break;
189 Вызывает BOOST_ASSERT(offset == string_buffer_.size())
```

<a id="sym-1705671"></a>

## boost::mysql::detail::row_impl::offsets_to_string_views

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/row_impl.ipp, строка 192 · function

```
void boost::mysql::detail::row_impl::offsets_to_string_views()
```

Границы Ctags · строки 192–196

```
194 Перебор — for (auto& f : fields_)
195   Записывает в f значение offset_to_string_view(f, string_buffer_.data())
```

<a id="sym-1705672"></a>

## boost::mysql::bound_statement_tuple::bound_statement_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/statement.hpp, строка 39 · function

```
boost::mysql::bound_statement_tuple::bound_statement_tuple(const statement & stmt,TupleType && t)
```

AST · строки 39–41

```
39 Инициализирует — : impl_{stmt, std::forward<TupleType>(t)}
40 Пустое тело функции.
```

<a id="sym-1705673"></a>

## boost::mysql::bound_statement_iterator_range::bound_statement_iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/statement.hpp, строка 57 · function

```
boost::mysql::bound_statement_iterator_range::bound_statement_iterator_range(const statement & stmt,FieldViewFwdIterator first,FieldViewFwdIterator last)
```

AST · строки 57–64

```
62 Инициализирует — : impl_{stmt, first, last}
63 Пустое тело функции.
```

<a id="sym-1705674"></a>

## boost::mysql::statement::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/statement.hpp, строка 69 · function

```
boost::mysql::bound_statement_tuple<typename std::decay<WritableFieldTuple>::type> boost::mysql::statement::bind(WritableFieldTuple && args) const
```

AST · строки 69–77

```
72 Вызывает BOOST_ASSERT(valid())
73 Возвращает bound_statement_tuple<typename std::decay<WritableFieldTuple>::type>( *this, std::forward<WritableFieldTuple>(args) )
```

<a id="sym-1705675"></a>

## boost::mysql::statement::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/statement.hpp, строка 80 · function

```
boost::mysql::bound_statement_iterator_range<FieldViewFwdIterator> boost::mysql::statement::bind(FieldViewFwdIterator first,FieldViewFwdIterator last) const
```

Границы Ctags · строки 80–87

```
85 Вызывает BOOST_ASSERT(valid())
86 Возвращает bound_statement_iterator_range<FieldViewFwdIterator>(*this, first, last)
```

<a id="sym-1705676"></a>

## boost::mysql::detail::stmt_tuple_request_proxy::operator any_execution_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/statement.hpp, строка 101 · function

```
boost::mysql::detail::stmt_tuple_request_proxy::operator any_execution_request() const
```

Границы Ctags · строки 101–104

```
103 Возвращает any_execution_request({stmt.id(), static_cast<std::uint16_t>(stmt.num_params()), params})
```

<a id="sym-1705677"></a>

## boost::mysql::detail::execution_request_traits::tuple_to_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/statement.hpp, строка 111 · function

```
std::array<field_view,sizeof...(T)> boost::mysql::detail::execution_request_traits::tuple_to_array(const std::tuple<T...> & t,mp11::index_sequence<I...>)
```

AST · строки 111–115

```
113 Вызывает boost::ignore_unused(t)
114 Возвращает {{to_field(std::get<I>(t))...}}
```

<a id="sym-1705678"></a>

## boost::mysql::detail::execution_request_traits::make_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/statement.hpp, строка 117 · function

```
stmt_tuple_request_proxy<sizeof...(T)> boost::mysql::detail::execution_request_traits::make_request(const bound_statement_tuple<std::tuple<T...>> & input,std::vector<field_view> &)
```

AST · строки 117–121

```
119 Объявляет — auto& impl = access::get_impl(input);
120 Возвращает {impl.stmt, tuple_to_array(impl.params, mp11::make_index_sequence<sizeof...(T)>())}
```

<a id="sym-1705679"></a>

## boost::mysql::detail::execution_request_traits::make_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/statement.hpp, строка 128 · function

```
any_execution_request boost::mysql::detail::execution_request_traits::make_request(const bound_statement_iterator_range<FieldViewFwdIterator> & input,std::vector<field_view> & shared_fields)
```

AST · строки 128–138

```
133 Объявляет — auto& impl = access::get_impl(input);
134 Вызывает shared_fields.assign(impl.first, impl.last)
135 Возвращает any_execution_request( {impl.stmt.id(), static_cast<std::uint16_t>(impl.stmt.num_params()), shared_fields} )
```

<a id="sym-1705680"></a>

## boost::mysql::detail::static_execution_state_erased_impl::reset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_execution_state_impl.ipp, строка 19 · function

```
void boost::mysql::detail::static_execution_state_erased_impl::reset_impl()
```

Границы Ctags · строки 19–25

```
21 Записывает в resultset_index_ значение 0
22 Записывает в ok_data_ значение ok_packet_data()
23 Вызывает info_.clear()
24 Вызывает meta_.clear()
```

<a id="sym-1705681"></a>

## boost::mysql::detail::static_execution_state_erased_impl::on_head_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_execution_state_impl.ipp, строка 27 · function

```
boost::mysql::error_code boost::mysql::detail::static_execution_state_erased_impl::on_head_ok_packet_impl(const ok_view & pack,diagnostics & diag)
```

Границы Ctags · строки 27–37

```
32 Вызывает on_new_resultset()
33 Объявляет — auto err = on_ok_packet_impl(pack);
34 Если (err)
35   Возвращает err
36 Возвращает meta_check(diag)
```

<a id="sym-1705682"></a>

## boost::mysql::detail::static_execution_state_erased_impl::on_num_meta_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_execution_state_impl.ipp, строка 39 · function

```
void boost::mysql::detail::static_execution_state_erased_impl::on_num_meta_impl(std::size_t num_columns)
```

Границы Ctags · строки 39–43

```
41 Вызывает on_new_resultset()
42 Вызывает meta_.reserve(num_columns)
```

<a id="sym-1705683"></a>

## boost::mysql::detail::static_execution_state_erased_impl::on_meta_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_execution_state_impl.ipp, строка 45 · function

```
boost::mysql::error_code boost::mysql::detail::static_execution_state_erased_impl::on_meta_impl(const coldef_view & coldef,bool is_last,diagnostics & diag)
```

Границы Ctags · строки 45–61

```
52 Объявляет — std::size_t meta_index = meta_.size();
55 Вызывает meta_.push_back(create_meta(coldef))
58 Вызывает pos_map_add_field(current_pos_map(), current_name_table(), meta_index, coldef.name)
60 Возвращает is_last ? meta_check(diag) : error_code()
```

<a id="sym-1705684"></a>

## boost::mysql::detail::static_execution_state_erased_impl::on_row_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_execution_state_impl.ipp, строка 63 · function

```
boost::mysql::error_code boost::mysql::detail::static_execution_state_erased_impl::on_row_impl(span<const std::uint8_t> msg,const output_ref & ref,std::vector<field_view> & fields)
```

Границы Ctags · строки 63–89

```
71 Если (ref.type_index() != ext_.type_index(resultset_index_ - 1))
72   Возвращает client_errc::row_type_mismatch
75 Вызывает fields.clear()
76 Объявляет — span<field_view> storage = add_fields(fields, meta_.size());
79 Объявляет — auto err = deserialize_row(encoding(), msg, meta_, storage);
80 Если (err)
81   Возвращает err
84 Записывает в err значение ext_.parse_fn(resultset_index_ - 1)(current_pos_map(), storage, ref)
85 Если (err)
86   Возвращает err
88 Возвращает error_code()
```

<a id="sym-1705685"></a>

## boost::mysql::detail::static_execution_state_erased_impl::on_row_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_execution_state_impl.ipp, строка 91 · function

```
boost::mysql::error_code boost::mysql::detail::static_execution_state_erased_impl::on_row_ok_packet_impl(const ok_view & pack)
```

Возвращает результат on_ok_packet_impl с аргументами pack. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–96

```
95 Возвращает on_ok_packet_impl(pack)
```

<a id="sym-1705686"></a>

## boost::mysql::detail::static_execution_state_erased_impl::on_new_resultset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_execution_state_impl.ipp, строка 98 · function

```
void boost::mysql::detail::static_execution_state_erased_impl::on_new_resultset()
```

Границы Ctags · строки 98–105

```
100 Операция — ++resultset_index_
101 Записывает в ok_data_ значение ok_packet_data{}
102 Вызывает info_.clear()
103 Вызывает meta_.clear()
104 Вызывает pos_map_reset(current_pos_map())
```

<a id="sym-1705687"></a>

## boost::mysql::detail::static_execution_state_erased_impl::on_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_execution_state_impl.ipp, строка 107 · function

```
boost::mysql::error_code boost::mysql::detail::static_execution_state_erased_impl::on_ok_packet_impl(const ok_view & pack)
```

Границы Ctags · строки 107–120

```
111 Записывает в ok_data_.has_value значение true
112 Записывает в ok_data_.affected_rows значение pack.affected_rows
113 Записывает в ok_data_.last_insert_id значение pack.last_insert_id
114 Записывает в ok_data_.warnings значение pack.warnings
115 Записывает в ok_data_.is_out_params значение pack.is_out_params()
116 Вызывает info_.assign(pack.info.begin(), pack.info.end())
117 Объявляет — bool should_be_last = resultset_index_ == ext_.num_resultsets();
118 Объявляет — bool is_last = !pack.more_results();
119 Возвращает should_be_last == is_last ? error_code() : client_errc::num_resultsets_mismatch
```

<a id="sym-1705688"></a>

## boost::mysql::detail::static_results_erased_impl::reset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_results_impl.ipp, строка 20 · function

```
void boost::mysql::detail::static_results_erased_impl::reset_impl()
```

Границы Ctags · строки 20–26

```
22 Вызывает ext_.reset_fn()(ext_.rows())
23 Вызывает info_.clear()
24 Вызывает meta_.clear()
25 Записывает в resultset_index_ значение 0
```

<a id="sym-1705689"></a>

## boost::mysql::detail::static_results_erased_impl::on_head_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_results_impl.ipp, строка 28 · function

```
boost::mysql::error_code boost::mysql::detail::static_results_erased_impl::on_head_ok_packet_impl(const ok_view & pack,diagnostics & diag)
```

Границы Ctags · строки 28–38

```
33 Вызывает add_resultset()
34 Объявляет — auto err = on_ok_packet_impl(pack);
35 Если (err)
36   Возвращает err
37 Возвращает meta_check(diag)
```

<a id="sym-1705690"></a>

## boost::mysql::detail::static_results_erased_impl::on_num_meta_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_results_impl.ipp, строка 40 · function

```
void boost::mysql::detail::static_results_erased_impl::on_num_meta_impl(std::size_t num_columns)
```

Границы Ctags · строки 40–45

```
42 Объявляет — auto& resultset_data = add_resultset();
43 Вызывает meta_.reserve(meta_.size() + num_columns)
44 Записывает в resultset_data.meta_size значение num_columns
```

<a id="sym-1705691"></a>

## boost::mysql::detail::static_results_erased_impl::on_meta_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_results_impl.ipp, строка 47 · function

```
boost::mysql::error_code boost::mysql::detail::static_results_erased_impl::on_meta_impl(const coldef_view & coldef,bool is_last,diagnostics & diag)
```

Границы Ctags · строки 47–63

```
54 Объявляет — std::size_t meta_index = meta_.size() - current_resultset().meta_offset;
57 Вызывает meta_.push_back(create_meta(coldef))
60 Вызывает pos_map_add_field(current_pos_map(), current_name_table(), meta_index, coldef.name)
62 Возвращает is_last ? meta_check(diag) : error_code()
```

<a id="sym-1705692"></a>

## boost::mysql::detail::static_results_erased_impl::on_row_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_results_impl.ipp, строка 65 · function

```
boost::mysql::error_code boost::mysql::detail::static_results_erased_impl::on_row_impl(span<const std::uint8_t> msg,const output_ref &,std::vector<field_view> & fields)
```

Границы Ctags · строки 65–85

```
72 Объявляет — auto meta = current_resultset_meta();
75 Вызывает fields.clear()
76 Объявляет — span<field_view> storage = add_fields(fields, meta.size());
79 Объявляет — auto err = deserialize_row(encoding(), msg, meta, storage);
80 Если (err)
81   Возвращает err
84 Возвращает ext_.parse_fn(resultset_index_ - 1)(current_pos_map(), storage, ext_.rows())
```

<a id="sym-1705693"></a>

## boost::mysql::detail::static_results_erased_impl::on_row_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_results_impl.ipp, строка 87 · function

```
boost::mysql::error_code boost::mysql::detail::static_results_erased_impl::on_row_ok_packet_impl(const ok_view & pack)
```

Возвращает результат on_ok_packet_impl с аргументами pack. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–92

```
91 Возвращает on_ok_packet_impl(pack)
```

<a id="sym-1705694"></a>

## boost::mysql::detail::static_results_erased_impl::add_resultset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_results_impl.ipp, строка 95 · function

```
boost::mysql::detail::static_per_resultset_data & boost::mysql::detail::static_results_erased_impl::add_resultset()
```

AST · строки 95–104

```
97 Операция — ++resultset_index_
98 Объявляет — auto& resultset_data = current_resultset();
99 Записывает в resultset_data значение static_per_resultset_data()
100 Записывает в resultset_data.meta_offset значение meta_.size()
101 Записывает в resultset_data.info_offset значение info_.size()
102 Вызывает pos_map_reset(current_pos_map())
103 Возвращает resultset_data
```

<a id="sym-1705695"></a>

## boost::mysql::detail::static_results_erased_impl::on_ok_packet_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/static_results_impl.ipp, строка 106 · function

```
boost::mysql::error_code boost::mysql::detail::static_results_erased_impl::on_ok_packet_impl(const ok_view & pack)
```

Границы Ctags · строки 106–121

```
110 Объявляет — auto& resultset_data = current_resultset();
111 Записывает в resultset_data.affected_rows значение pack.affected_rows
112 Записывает в resultset_data.last_insert_id значение pack.last_insert_id
113 Записывает в resultset_data.warnings значение pack.warnings
114 Записывает в resultset_data.info_size значение pack.info.size()
115 Записывает в resultset_data.has_ok_packet_data значение true
116 Записывает в resultset_data.is_out_params значение pack.is_out_params()
117 Вызывает info_.insert(info_.end(), pack.info.begin(), pack.info.end())
118 Объявляет — bool should_be_last = resultset_index_ == ext_.num_resultsets();
119 Объявляет — bool is_last = !pack.more_results();
120 Возвращает should_be_last == is_last ? error_code() : client_errc::num_resultsets_mismatch
```

<a id="sym-1705696"></a>

## boost::mysql::detail::with_diag_handler_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/with_diagnostics.hpp, строка 38 · function

```
void boost::mysql::detail::with_diag_handler_fn::operator ()(Handler && handler,error_code ec,Args &&...args)
```

AST · строки 38–44

```
40 Объявляет — std::exception_ptr exc = ec ? std::make_exception_ptr(error_with_diagnostics(ec, diag)) : std::exception_ptr();
42 Вызывает owning_diag.reset()
43 Вызывает std::move(handler)(std::move(exc), std::forward<Args>(args)...)
```

<a id="sym-1705697"></a>

## boost::mysql::detail::with_diag_init::with_diag_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/with_diagnostics.hpp, строка 108 · function

```
boost::mysql::detail::with_diag_init::with_diag_init(I && i)
```

AST · строки 108–110

```
108 Инициализирует — : Initiation(std::forward<I>(i))
109 Пустое тело функции.
```

<a id="sym-1705698"></a>

## boost::mysql::detail::with_diag_init::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/with_diagnostics.hpp, строка 114 · function

```
void boost::mysql::detail::with_diag_init::operator ()(Handler && handler,Args &&...args)
```

AST · строки 114–152

```
117 Операция — using types = mp11::mp_list<typename std::decay<Args>::type...>;
118 Объявляет — constexpr std::size_t pos = mp11::mp_find<types, diagnostics*>::value;
122 Операция — static_assert( pos < mp11::mp_size<types>::value, "with_diagnostics only works with Boost.MySQL async functions" );
128 Объявляет — diagnostics*& diag = std::get<pos>(std::tuple<Args&...>{args...});
132 Объявляет — std::shared_ptr<diagnostics> owning_diag;
133 Если (!diag)
136   Объявляет — auto base_alloc = asio::get_associated_allocator(handler);
137   Операция — using alloc_type = typename std::allocator_traits<decltype(base_alloc )>::template rebind_alloc<diagnostics>;
140   Записывает в owning_diag значение std::allocate_shared<diagnostics>(alloc_type{std::move(base_alloc)})
141   Записывает в diag значение owning_diag.get()
145 Вызывает static_cast<Initiation&&>(*this)( make_intermediate_handler( with_diag_handler_fn{*diag, std::move(owning_diag)}, std::forward<Handler>(handler) ), std::forward<Args>(args)... )
```

<a id="sym-1705699"></a>

## boost::mysql::detail::with_diagnostics_async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/with_diagnostics.hpp, строка 180 · function

```
decltype(asio::async_initiate<maybe_const_token_t<RawCompletionToken>,typename with_diag_signature<Signatures>::type...> (with_diag_init<typename std::decay<Initiation>::type>{std::forward<Initiation>(initiation)},access::get_impl (token),std::forward<Args> (args)...)) boost::mysql::detail::with_diagnostics_async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 180–196

```
189 Возвращает asio::async_initiate< maybe_const_token_t<RawCompletionToken>, typename with_diag_signature<Signatures>::type...>( with_diag_init<typename std::decay<Initiation>::type>{std::forward<Initiation>(initiation)}, access::get_impl(token), std::forward<Args>(args)... )
```

<a id="sym-1705700"></a>

## boost::mysql::detail::with_diagnostics_async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/with_diagnostics.hpp, строка 211 · function

```
decltype(asio::async_initiate<maybe_const_token_t<RawCompletionToken>,Signatures...> (std::forward<Initiation> (initiation),access::get_impl (token),std::forward<Args> (args)...)) boost::mysql::detail::with_diagnostics_async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 211–223

```
218 Возвращает asio::async_initiate<maybe_const_token_t<RawCompletionToken>, Signatures...>( std::forward<Initiation>(initiation), access::get_impl(token), std::forward<Args>(args)... )
```

<a id="sym-1705701"></a>

## boost::mysql::detail::with_params_proxy::operator detail::any_execution_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/with_params.hpp, строка 35 · function

```
boost::mysql::detail::with_params_proxy::operator detail::any_execution_request() const
```

Возвращает результат any_execution_request с аргументами {query, args}. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–35

```
35 Возвращает any_execution_request({query, args})
```

<a id="sym-1705702"></a>

## boost::mysql::detail::execution_request_traits::make_request_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/with_params.hpp, строка 42 · function

```
with_params_proxy<sizeof...(T)> boost::mysql::detail::execution_request_traits::make_request_impl(WithParamsType && input,mp11::index_sequence<I...>)
```

AST с фрагментами · строки 42–56

```
44 Вызывает boost::ignore_unused(input)
46 Возвращает { input.query, {{ { string_view(), formattable_ref(std::get<I>(std::forward<WithParamsType>(input).args)) }... }} }
```

<a id="sym-1705703"></a>

## boost::mysql::detail::execution_request_traits::make_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/impl/with_params.hpp, строка 60 · function

```
with_params_proxy<sizeof...(T)> boost::mysql::detail::execution_request_traits::make_request(WithParamsType && input,std::vector<field_view> &)
```

AST · строки 60–66

```
62 Возвращает make_request_impl( std::forward<WithParamsType>(input), mp11::make_index_sequence<sizeof...(T)>() )
```

<a id="sym-1705704"></a>

## boost::mysql::is_fatal_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/is_fatal_error.hpp, строка 32 · prototype

```
BOOST_MYSQL_DECL bool boost::mysql::is_fatal_error(error_code ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705705"></a>

## boost::mysql::metadata::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 39 · prototype

```
boost::mysql::metadata::metadata()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705706"></a>

## boost::mysql::metadata::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 50 · prototype

```
boost::mysql::metadata::metadata(metadata && other)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705707"></a>

## boost::mysql::metadata::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 58 · prototype

```
boost::mysql::metadata::metadata(const metadata & other)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705708"></a>

## boost::mysql::metadata::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 70 · prototype

```
metadata & boost::mysql::metadata::operator =(metadata && other)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705709"></a>

## boost::mysql::metadata::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 82 · prototype

```
metadata & boost::mysql::metadata::operator =(const metadata & other)
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705710"></a>

## boost::mysql::metadata::~metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 85 · prototype

```
boost::mysql::metadata::~metadata()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705711"></a>

## boost::mysql::metadata::database

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 100 · function

```
string_view boost::mysql::metadata::database() const
```

AST · строки 100–100

```
100 Возвращает schema_
```

<a id="sym-1705712"></a>

## boost::mysql::metadata::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 117 · function

```
string_view boost::mysql::metadata::table() const
```

AST · строки 117–117

```
117 Возвращает table_
```

<a id="sym-1705713"></a>

## boost::mysql::metadata::original_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 134 · function

```
string_view boost::mysql::metadata::original_table() const
```

AST · строки 134–134

```
134 Возвращает org_table_
```

<a id="sym-1705714"></a>

## boost::mysql::metadata::column_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 152 · function

```
string_view boost::mysql::metadata::column_name() const
```

AST · строки 152–152

```
152 Возвращает name_
```

<a id="sym-1705715"></a>

## boost::mysql::metadata::original_column_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 169 · function

```
string_view boost::mysql::metadata::original_column_name() const
```

AST · строки 169–169

```
169 Возвращает org_name_
```

<a id="sym-1705716"></a>

## boost::mysql::metadata::column_collation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 180 · function

```
std::uint16_t boost::mysql::metadata::column_collation() const
```

AST · строки 180–180

```
180 Возвращает character_set_
```

<a id="sym-1705717"></a>

## boost::mysql::metadata::column_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 187 · function

```
unsigned boost::mysql::metadata::column_length() const
```

AST · строки 187–187

```
187 Возвращает column_length_
```

<a id="sym-1705718"></a>

## boost::mysql::metadata::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 194 · function

```
column_type boost::mysql::metadata::type() const
```

AST · строки 194–194

```
194 Возвращает type_
```

<a id="sym-1705719"></a>

## boost::mysql::metadata::decimals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 201 · function

```
unsigned boost::mysql::metadata::decimals() const
```

AST · строки 201–201

```
201 Возвращает decimals_
```

<a id="sym-1705720"></a>

## boost::mysql::metadata::is_not_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 208 · function

```
bool boost::mysql::metadata::is_not_null() const
```

Возвращает результат flag_set с аргументами detail::column_flags::not_null. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает flag_set(detail::column_flags::not_null)
```

<a id="sym-1705721"></a>

## boost::mysql::metadata::is_primary_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 215 · function

```
bool boost::mysql::metadata::is_primary_key() const
```

Возвращает результат flag_set с аргументами detail::column_flags::pri_key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает flag_set(detail::column_flags::pri_key)
```

<a id="sym-1705722"></a>

## boost::mysql::metadata::is_unique_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 222 · function

```
bool boost::mysql::metadata::is_unique_key() const
```

Возвращает результат flag_set с аргументами detail::column_flags::unique_key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает flag_set(detail::column_flags::unique_key)
```

<a id="sym-1705723"></a>

## boost::mysql::metadata::is_multiple_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 229 · function

```
bool boost::mysql::metadata::is_multiple_key() const
```

Возвращает результат flag_set с аргументами detail::column_flags::multiple_key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает flag_set(detail::column_flags::multiple_key)
```

<a id="sym-1705724"></a>

## boost::mysql::metadata::is_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 236 · function

```
bool boost::mysql::metadata::is_unsigned() const
```

Возвращает результат flag_set с аргументами detail::column_flags::unsigned_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает flag_set(detail::column_flags::unsigned_)
```

<a id="sym-1705725"></a>

## boost::mysql::metadata::is_zerofill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 244 · function

```
bool boost::mysql::metadata::is_zerofill() const
```

Возвращает результат flag_set с аргументами detail::column_flags::zerofill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает flag_set(detail::column_flags::zerofill)
```

<a id="sym-1705726"></a>

## boost::mysql::metadata::is_auto_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 251 · function

```
bool boost::mysql::metadata::is_auto_increment() const
```

Возвращает результат flag_set с аргументами detail::column_flags::auto_increment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает flag_set(detail::column_flags::auto_increment)
```

<a id="sym-1705727"></a>

## boost::mysql::metadata::has_no_default_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 258 · function

```
bool boost::mysql::metadata::has_no_default_value() const
```

Возвращает результат flag_set с аргументами detail::column_flags::no_default_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает flag_set(detail::column_flags::no_default_value)
```

<a id="sym-1705728"></a>

## boost::mysql::metadata::is_set_to_now_on_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 265 · function

```
bool boost::mysql::metadata::is_set_to_now_on_update() const
```

Возвращает результат flag_set с аргументами detail::column_flags::on_update_now. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает flag_set(detail::column_flags::on_update_now)
```

<a id="sym-1705729"></a>

## boost::mysql::metadata::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 280 · function

```
boost::mysql::metadata::metadata(const detail::coldef_view & coldef,bool copy_strings)
```

AST · строки 280–292

```
281 Инициализирует — : schema_(copy_strings ? coldef.database : string_view()), table_(copy_strings ? coldef.table : string_view()), org_table_(copy_strings ? coldef.org_table : string_view()), name_(copy_strings ? coldef.name : string_view()), org_name_(copy_strings ? coldef.org_name : string_view()), character_set_(coldef.collation_id), column_length_(coldef.column_length), type_(coldef.type), flags_(coldef.flags), decimals_(coldef.decimals)
291 Пустое тело функции.
```

<a id="sym-1705730"></a>

## boost::mysql::metadata::flag_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/metadata.hpp, строка 294 · function

```
bool boost::mysql::metadata::flag_set(std::uint16_t flag) const
```

AST · строки 294–294

```
294 Возвращает flags_ & flag
```

<a id="sym-1705731"></a>

## boost::mysql::stage_response::__anona5109bfb0108::emplace_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 64 · function

```
void boost::mysql::stage_response::__anona5109bfb0108::emplace_results()
```

AST · строки 64–64

```
64 Вызывает value.emplace<results>()
```

<a id="sym-1705732"></a>

## boost::mysql::stage_response::__anona5109bfb0108::emplace_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 65 · function

```
void boost::mysql::stage_response::__anona5109bfb0108::emplace_error()
```

AST · строки 65–65

```
65 Вызывает value.emplace<errcode_with_diagnostics>()
```

<a id="sym-1705733"></a>

## boost::mysql::stage_response::__anona5109bfb0108::get_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 66 · function

```
detail::execution_processor & boost::mysql::stage_response::__anona5109bfb0108::get_processor()
```

Границы Ctags · строки 66–69

```
68 Возвращает detail::access::get_impl(variant2::unsafe_get<2>(value))
```

<a id="sym-1705734"></a>

## boost::mysql::stage_response::__anona5109bfb0108::set_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 70 · function

```
void boost::mysql::stage_response::__anona5109bfb0108::set_result(statement s)
```

Выполняет присваивание value из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в value значение s
```

<a id="sym-1705735"></a>

## boost::mysql::stage_response::__anona5109bfb0108::set_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 71 · function

```
void boost::mysql::stage_response::__anona5109bfb0108::set_error(error_code ec,diagnostics && diag)
```

AST · строки 71–74

```
73 Операция — value.emplace<0>(errcode_with_diagnostics{ec, std::move(diag)})
```

<a id="sym-1705736"></a>

## boost::mysql::stage_response::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 80 · function

```
bool boost::mysql::stage_response::has_error() const
```

AST · строки 80–80

```
80 Возвращает impl_.value.index() == 0u
```

<a id="sym-1705737"></a>

## boost::mysql::stage_response::check_has_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 83 · prototype

```
BOOST_MYSQL_DECL void boost::mysql::stage_response::check_has_results() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 206](symbols-1706.md#sym-1705746) · [строка 213](symbols-1706.md#sym-1705747)

<a id="sym-1705738"></a>

## boost::mysql::stage_response::stage_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 94 · prototype

```
boost::mysql::stage_response::stage_response()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705739"></a>

## boost::mysql::stage_response::has_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 102 · function

```
bool boost::mysql::stage_response::has_statement() const
```

AST · строки 102–102

```
102 Возвращает impl_.value.index() == 1u
```

<a id="sym-1705740"></a>

## boost::mysql::stage_response::has_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 110 · function

```
bool boost::mysql::stage_response::has_results() const
```

AST · строки 110–110

```
110 Возвращает impl_.value.index() == 2u
```

<a id="sym-1705741"></a>

## boost::mysql::stage_response::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 122 · function

```
error_code boost::mysql::stage_response::error() const
```

AST · строки 122–125

```
124 Возвращает has_error() ? variant2::unsafe_get<0>(impl_.value).ec : error_code()
```

<a id="sym-1705742"></a>

## boost::mysql::stage_response::diag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 138 · function

```
diagnostics boost::mysql::stage_response::diag() const
```

AST · строки 138–141

```
140 Возвращает has_error() ? variant2::unsafe_get<0>(impl_.value).diag : diagnostics()
```

<a id="sym-1705743"></a>

## boost::mysql::stage_response::diag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 154 · function

```
diagnostics boost::mysql::stage_response::diag()
```

AST · строки 154–157

```
156 Возвращает has_error() ? variant2::unsafe_get<0>(std::move(impl_.value)).diag : diagnostics()
```

<a id="sym-1705744"></a>

## boost::mysql::stage_response::as_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 170 · prototype

```
BOOST_MYSQL_DECL statement boost::mysql::stage_response::as_statement() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1705745"></a>

## boost::mysql::stage_response::get_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 184 · function

```
statement boost::mysql::stage_response::get_statement() const
```

AST · строки 184–188

```
186 Вызывает BOOST_ASSERT(has_statement())
187 Возвращает variant2::unsafe_get<1>(impl_.value)
```

<a id="sym-1705746"></a>

## boost::mysql::stage_response::as_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 204 · function

```
const results & boost::mysql::stage_response::as_results() const
```

Границы Ctags · строки 204–208

```
206 Вызывает check_has_results()
207 Возвращает variant2::unsafe_get<2>(impl_.value)
```

<a id="sym-1705747"></a>

## boost::mysql::stage_response::as_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 211 · function

```
results && boost::mysql::stage_response::as_results()
```

Границы Ctags · строки 211–215

```
213 Вызывает check_has_results()
214 Возвращает variant2::unsafe_get<2>(std::move(impl_.value))
```

<a id="sym-1705748"></a>

## boost::mysql::stage_response::get_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 233 · function

```
const results & boost::mysql::stage_response::get_results() const
```

Границы Ctags · строки 233–237

```
235 Вызывает BOOST_ASSERT(has_results())
236 Возвращает variant2::unsafe_get<2>(impl_.value)
```

<a id="sym-1705749"></a>

## boost::mysql::stage_response::get_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 240 · function

```
results && boost::mysql::stage_response::get_results()
```

Границы Ctags · строки 240–244

```
242 Вызывает BOOST_ASSERT(has_results())
243 Возвращает variant2::unsafe_get<2>(std::move(impl_.value))
```

<a id="sym-1705750"></a>

## boost::mysql::pipeline_request::pipeline_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 278 · prototype

```
boost::mysql::pipeline_request::pipeline_request()
```

Явное объявление · строки 278–278

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705751"></a>

## boost::mysql::pipeline_request::add_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 293 · prototype

```
BOOST_MYSQL_DECL pipeline_request & boost::mysql::pipeline_request::add_execute(string_view query)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705752"></a>

## boost::mysql::pipeline_request::add_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 321 · function

```
pipeline_request & boost::mysql::pipeline_request::add_execute(statement stmt,const WritableField &...params)
```

Границы Ctags · строки 321–325

```
323 Объявляет — std::array<field_view, sizeof...(WritableField)> params_arr{{detail::to_field(params)...}};
324 Возвращает add_execute_range(stmt, params_arr)
```

<a id="sym-1705753"></a>

## boost::mysql::pipeline_request::add_execute_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 351 · prototype

```
BOOST_MYSQL_DECL pipeline_request & boost::mysql::pipeline_request::add_execute_range(statement stmt,span<const field_view> params)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 324](symbols-1706.md#sym-1705752)

<a id="sym-1705754"></a>

## boost::mysql::pipeline_request::add_prepare_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 366 · prototype

```
BOOST_MYSQL_DECL pipeline_request & boost::mysql::pipeline_request::add_prepare_statement(string_view stmt_sql)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705755"></a>

## boost::mysql::pipeline_request::add_close_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 380 · prototype

```
BOOST_MYSQL_DECL pipeline_request & boost::mysql::pipeline_request::add_close_statement(statement stmt)
```

Комментарий исходника

```
\brief Adds a close statement stage.
\details
Creates a stage that closes a prepared statement. The resulting
stage has effects equivalent to `conn.close_statement(stmt)`.

\par Exception safety
Strong guarantee. Memory allocations may throw.

\par Preconditions
The passed statement should be valid (`stmt.valid() == true`).
```

<a id="sym-1705756"></a>

## boost::mysql::pipeline_request::add_reset_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 391 · prototype

```
BOOST_MYSQL_DECL pipeline_request & boost::mysql::pipeline_request::add_reset_connection()
```

Комментарий исходника

```
\brief Adds a reset connection stage.
\details
Creates a stage that resets server-side session state. The resulting
stage has effects equivalent to `conn.reset_connection()`.

\par Exception safety
Strong guarantee. Memory allocations may throw.
```

<a id="sym-1705757"></a>

## boost::mysql::pipeline_request::add_set_character_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 412 · prototype

```
BOOST_MYSQL_DECL pipeline_request & boost::mysql::pipeline_request::add_set_character_set(character_set charset)
```

Комментарий исходника

```
\brief Adds a set character set stage.
\details
Creates a stage that sets the connection's character set.
The resulting stage has effects equivalent to `conn.set_character_set(charset)`.

\par Exception safety
Strong guarantee. Throws if the supplied character set name is not valid
(i.e. `charset.name` contains non-ASCII characters).
The check is performed as a hardening measure, and never happens with
the character sets provided by this library.

Additionally, memory allocations may throw.
\throws std::invalid_argument If `charset.name` contains non-ASCII characters.

\par Preconditions
The passed character set should not be default-constructed
(`charset.name != nullptr`).
```

<a id="sym-1705758"></a>

## boost::mysql::pipeline_request::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/pipeline.hpp, строка 422 · function

```
void boost::mysql::pipeline_request::clear()
```

AST · строки 422–426

```
424 Вызывает impl_.buffer_.clear()
425 Вызывает impl_.stages_.clear()
```

<a id="sym-1705759"></a>

## boost::mysql::results::results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 78 · prototype

```
boost::mysql::results::results()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705760"></a>

## boost::mysql::results::results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 85 · prototype

```
boost::mysql::results::results(const results & other)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705761"></a>

## boost::mysql::results::results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 96 · prototype

```
boost::mysql::results::results(results && other)
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705762"></a>

## boost::mysql::results::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 106 · prototype

```
results & boost::mysql::results::operator =(const results & other)
```

Явное объявление · строки 106–106

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705763"></a>

## boost::mysql::results::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 118 · prototype

```
results & boost::mysql::results::operator =(results && other)
```

Явное объявление · строки 118–118

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705764"></a>

## boost::mysql::results::~results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 121 · prototype

```
boost::mysql::results::~results()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705765"></a>

## boost::mysql::results::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 135 · function

```
bool boost::mysql::results::has_value() const
```

Возвращает результат impl_.is_complete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает impl_.is_complete()
```

<a id="sym-1705766"></a>

## boost::mysql::results::rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 157 · function

```
rows_view boost::mysql::results::rows() const
```

AST · строки 157–161

```
159 Вызывает BOOST_ASSERT(has_value())
160 Возвращает impl_.get_rows(0)
```

<a id="sym-1705767"></a>

## boost::mysql::results::meta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 186 · function

```
metadata_collection_view boost::mysql::results::meta() const
```

AST · строки 186–190

```
188 Вызывает BOOST_ASSERT(has_value())
189 Возвращает impl_.get_meta(0)
```

<a id="sym-1705768"></a>

## boost::mysql::results::affected_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 210 · function

```
std::uint64_t boost::mysql::results::affected_rows() const
```

AST · строки 210–214

```
212 Вызывает BOOST_ASSERT(has_value())
213 Возвращает impl_.get_affected_rows(0)
```

<a id="sym-1705769"></a>

## boost::mysql::results::last_insert_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 231 · function

```
std::uint64_t boost::mysql::results::last_insert_id() const
```

AST · строки 231–235

```
233 Вызывает BOOST_ASSERT(has_value())
234 Возвращает impl_.get_last_insert_id(0)
```

<a id="sym-1705770"></a>

## boost::mysql::results::warning_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 252 · function

```
unsigned boost::mysql::results::warning_count() const
```

AST · строки 252–256

```
254 Вызывает BOOST_ASSERT(has_value())
255 Возвращает impl_.get_warning_count(0)
```

<a id="sym-1705771"></a>

## boost::mysql::results::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 283 · function

```
string_view boost::mysql::results::info() const
```

AST · строки 283–287

```
285 Вызывает BOOST_ASSERT(has_value())
286 Возвращает impl_.get_info(0)
```

<a id="sym-1705772"></a>

## boost::mysql::results::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 304 · function

```
iterator boost::mysql::results::begin() const
```

AST · строки 304–308

```
306 Вызывает BOOST_ASSERT(has_value())
307 Возвращает iterator(&impl_, 0)
```

<a id="sym-1705773"></a>

## boost::mysql::results::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 325 · function

```
iterator boost::mysql::results::end() const
```

AST · строки 325–329

```
327 Вызывает BOOST_ASSERT(has_value())
328 Возвращает iterator(&impl_, size())
```

<a id="sym-1705774"></a>

## boost::mysql::results::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 347 · function

```
resultset_view boost::mysql::results::at(std::size_t i) const
```

AST · строки 347–353

```
349 Вызывает BOOST_ASSERT(has_value())
350 Если (i >= size())
351   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("results::at: out of range"))
352 Возвращает detail::access::construct<resultset_view>(impl_, i)
```

<a id="sym-1705775"></a>

## boost::mysql::results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 370 · function

```
resultset_view boost::mysql::results::operator [](std::size_t i) const
```

AST · строки 370–375

```
372 Вызывает BOOST_ASSERT(has_value())
373 Вызывает BOOST_ASSERT(i < size())
374 Возвращает detail::access::construct<resultset_view>(impl_, i)
```

<a id="sym-1705776"></a>

## boost::mysql::results::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 392 · function

```
resultset_view boost::mysql::results::front() const
```

AST · строки 392–392

```
392 Возвращает (*this)[0]
```

<a id="sym-1705777"></a>

## boost::mysql::results::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 409 · function

```
resultset_view boost::mysql::results::back() const
```

AST · строки 409–409

```
409 Возвращает (*this)[size() - 1]
```

<a id="sym-1705778"></a>

## boost::mysql::results::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 426 · function

```
bool boost::mysql::results::empty() const
```

AST · строки 426–430

```
428 Вызывает BOOST_ASSERT(has_value())
429 Возвращает false
```

<a id="sym-1705779"></a>

## boost::mysql::results::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 443 · function

```
std::size_t boost::mysql::results::size() const
```

AST · строки 443–447

```
445 Вызывает BOOST_ASSERT(has_value())
446 Возвращает impl_.num_resultsets()
```

<a id="sym-1705780"></a>

## boost::mysql::results::out_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/results.hpp, строка 471 · function

```
row_view boost::mysql::results::out_params() const
```

AST · строки 471–475

```
473 Вызывает BOOST_ASSERT(has_value())
474 Возвращает impl_.get_out_params()
```

<a id="sym-1705781"></a>

## boost::mysql::resultset::resultset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 41 · prototype

```
boost::mysql::resultset::resultset()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705782"></a>

## boost::mysql::resultset::resultset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 54 · prototype

```
boost::mysql::resultset::resultset(const resultset & other)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705783"></a>

## boost::mysql::resultset::resultset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 67 · prototype

```
boost::mysql::resultset::resultset(resultset && other)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705784"></a>

## boost::mysql::resultset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 81 · prototype

```
resultset & boost::mysql::resultset::operator =(const resultset & other)
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705785"></a>

## boost::mysql::resultset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 94 · prototype

```
resultset & boost::mysql::resultset::operator =(resultset && other)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705786"></a>

## boost::mysql::resultset::~resultset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 99 · prototype

```
boost::mysql::resultset::~resultset()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705787"></a>

## boost::mysql::resultset::resultset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 113 · function

```
boost::mysql::resultset::resultset(resultset_view v)
```

Передаёт управление assign с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает assign(v)
```

<a id="sym-1705788"></a>

## boost::mysql::resultset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 127 · function

```
resultset & boost::mysql::resultset::operator =(resultset_view v)
```

Границы Ctags · строки 127–131

```
129 Вызывает assign(v)
130 Возвращает *this
```

<a id="sym-1705789"></a>

## boost::mysql::resultset::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 144 · function

```
bool boost::mysql::resultset::has_value() const
```

AST · строки 144–144

```
144 Возвращает has_value_
```

<a id="sym-1705790"></a>

## boost::mysql::resultset::rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 161 · function

```
rows_view boost::mysql::resultset::rows() const
```

AST · строки 161–165

```
163 Вызывает BOOST_ASSERT(has_value_)
164 Возвращает rws_
```

<a id="sym-1705791"></a>

## boost::mysql::resultset::meta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 182 · function

```
metadata_collection_view boost::mysql::resultset::meta() const
```

AST · строки 182–186

```
184 Вызывает BOOST_ASSERT(has_value_)
185 Возвращает meta_
```

<a id="sym-1705792"></a>

## boost::mysql::resultset::affected_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 199 · function

```
std::uint64_t boost::mysql::resultset::affected_rows() const
```

AST · строки 199–203

```
201 Вызывает BOOST_ASSERT(has_value_)
202 Возвращает affected_rows_
```

<a id="sym-1705793"></a>

## boost::mysql::resultset::last_insert_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 216 · function

```
std::uint64_t boost::mysql::resultset::last_insert_id() const
```

AST · строки 216–220

```
218 Вызывает BOOST_ASSERT(has_value_)
219 Возвращает last_insert_id_
```

<a id="sym-1705794"></a>

## boost::mysql::resultset::warning_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 233 · function

```
unsigned boost::mysql::resultset::warning_count() const
```

AST · строки 233–237

```
235 Вызывает BOOST_ASSERT(has_value_)
236 Возвращает warnings_
```

<a id="sym-1705795"></a>

## boost::mysql::resultset::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 260 · function

```
string_view boost::mysql::resultset::info() const
```

AST · строки 260–264

```
262 Вызывает BOOST_ASSERT(has_value_)
263 Возвращает string_view(info_.data(), info_.size())
```

<a id="sym-1705796"></a>

## boost::mysql::resultset::is_out_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 277 · function

```
bool boost::mysql::resultset::is_out_params() const
```

AST · строки 277–281

```
279 Вызывает BOOST_ASSERT(has_value_)
280 Возвращает is_out_params_
```

<a id="sym-1705797"></a>

## boost::mysql::resultset::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset.hpp, строка 294 · prototype

```
BOOST_MYSQL_DECL void boost::mysql::resultset::assign(resultset_view v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 113](symbols-1706.md#sym-1705787) · [строка 129](symbols-1706.md#sym-1705788)

<a id="sym-1705798"></a>

## boost::mysql::resultset_view::resultset_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 37 · prototype

```
boost::mysql::resultset_view::resultset_view()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705799"></a>

## boost::mysql::resultset_view::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 50 · function

```
bool boost::mysql::resultset_view::has_value() const
```

Результат определяет оператор != для левого операнда impl_ и правого операнда nullptr.

AST · строки 50–50

```
50 Возвращает impl_ != nullptr
```

<a id="sym-1705800"></a>

## boost::mysql::resultset_view::rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 67 · function

```
rows_view boost::mysql::resultset_view::rows() const
```

AST · строки 67–71

```
69 Вызывает BOOST_ASSERT(has_value())
70 Возвращает impl_->get_rows(index_)
```

<a id="sym-1705801"></a>

## boost::mysql::resultset_view::meta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 88 · function

```
metadata_collection_view boost::mysql::resultset_view::meta() const
```

AST · строки 88–92

```
90 Вызывает BOOST_ASSERT(has_value())
91 Возвращает impl_->get_meta(index_)
```

<a id="sym-1705802"></a>

## boost::mysql::resultset_view::affected_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 105 · function

```
std::uint64_t boost::mysql::resultset_view::affected_rows() const
```

AST · строки 105–109

```
107 Вызывает BOOST_ASSERT(has_value())
108 Возвращает impl_->get_affected_rows(index_)
```

<a id="sym-1705803"></a>

## boost::mysql::resultset_view::last_insert_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 122 · function

```
std::uint64_t boost::mysql::resultset_view::last_insert_id() const
```

AST · строки 122–126

```
124 Вызывает BOOST_ASSERT(has_value())
125 Возвращает impl_->get_last_insert_id(index_)
```

<a id="sym-1705804"></a>

## boost::mysql::resultset_view::warning_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 139 · function

```
unsigned boost::mysql::resultset_view::warning_count() const
```

AST · строки 139–143

```
141 Вызывает BOOST_ASSERT(has_value())
142 Возвращает impl_->get_warning_count(index_)
```

<a id="sym-1705805"></a>

## boost::mysql::resultset_view::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 166 · function

```
string_view boost::mysql::resultset_view::info() const
```

AST · строки 166–170

```
168 Вызывает BOOST_ASSERT(has_value())
169 Возвращает impl_->get_info(index_)
```

<a id="sym-1705806"></a>

## boost::mysql::resultset_view::is_out_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 183 · function

```
bool boost::mysql::resultset_view::is_out_params() const
```

AST · строки 183–187

```
185 Вызывает BOOST_ASSERT(has_value())
186 Возвращает impl_->get_is_out_params(index_)
```

<a id="sym-1705807"></a>

## boost::mysql::resultset_view::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 190 · function

```
const resultset_view * boost::mysql::resultset_view::operator ->() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 190–190

```
190 Возвращает this
```

<a id="sym-1705808"></a>

## boost::mysql::resultset_view::resultset_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/resultset_view.hpp, строка 197 · function

```
boost::mysql::resultset_view::resultset_view(const detail::results_impl & impl,std::size_t index)
```

AST · строки 197–199

```
197 Инициализирует — : impl_(&impl), index_(index)
198 Пустое тело функции.
```

<a id="sym-1705809"></a>

## boost::mysql::row::row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 74 · prototype

```
boost::mysql::row::row()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705810"></a>

## boost::mysql::row::row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 87 · prototype

```
boost::mysql::row::row(const row & other)
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705811"></a>

## boost::mysql::row::row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 101 · prototype

```
boost::mysql::row::row(row && other)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705812"></a>

## boost::mysql::row::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 115 · prototype

```
row & boost::mysql::row::operator =(const row & other)
```

Явное объявление · строки 115–115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705813"></a>

## boost::mysql::row::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 130 · prototype

```
row & boost::mysql::row::operator =(row && other)
```

Явное объявление · строки 130–130

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705814"></a>

## boost::mysql::row::~row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 135 · prototype

```
boost::mysql::row::~row()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705815"></a>

## boost::mysql::row::row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 149 · function

```
boost::mysql::row::row(row_view r)
```

AST · строки 149–149

```
149 Инициализирует — : impl_(r.begin(), r.size())
149 Пустое тело функции.
```

<a id="sym-1705816"></a>

## boost::mysql::row::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 164 · function

```
row & boost::mysql::row::operator =(row_view r)
```

Границы Ctags · строки 164–168

```
166 Вызывает impl_.assign(r.begin(), r.size())
167 Возвращает *this
```

<a id="sym-1705817"></a>

## boost::mysql::row::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 171 · function

```
const_iterator boost::mysql::row::begin() const
```

AST · строки 171–171

```
171 Возвращает impl_.fields().data()
```

<a id="sym-1705818"></a>

## boost::mysql::row::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 174 · function

```
const_iterator boost::mysql::row::end() const
```

AST · строки 174–174

```
174 Возвращает impl_.fields().data() + impl_.fields().size()
```

<a id="sym-1705819"></a>

## boost::mysql::row::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 177 · function

```
field_view boost::mysql::row::at(std::size_t i) const
```

AST · строки 177–177

```
177 Возвращает impl_.fields().at(i)
```

<a id="sym-1705820"></a>

## boost::mysql::row::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 180 · function

```
field_view boost::mysql::row::operator [](std::size_t i) const
```

AST · строки 180–180

```
180 Возвращает impl_.fields()[i]
```

<a id="sym-1705821"></a>

## boost::mysql::row::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 183 · function

```
field_view boost::mysql::row::front() const
```

AST · строки 183–183

```
183 Возвращает impl_.fields().front()
```

<a id="sym-1705822"></a>

## boost::mysql::row::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 186 · function

```
field_view boost::mysql::row::back() const
```

AST · строки 186–186

```
186 Возвращает impl_.fields().back()
```

<a id="sym-1705823"></a>

## boost::mysql::row::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 189 · function

```
bool boost::mysql::row::empty() const
```

AST · строки 189–189

```
189 Возвращает impl_.fields().empty()
```

<a id="sym-1705824"></a>

## boost::mysql::row::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 192 · function

```
std::size_t boost::mysql::row::size() const
```

AST · строки 192–192

```
192 Возвращает impl_.fields().size()
```

<a id="sym-1705825"></a>

## boost::mysql::row::operator row_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 206 · function

```
boost::mysql::row::operator row_view() const
```

Границы Ctags · строки 206–206

```
206 Возвращает row_view(impl_.fields().data(), impl_.fields().size())
```

<a id="sym-1705826"></a>

## boost::mysql::row::as_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 210 · function

```
void boost::mysql::row::as_vector(std::vector<field,Allocator> & out) const
```

AST · строки 210–213

```
212 Вызывает out.assign(begin(), end())
```

<a id="sym-1705827"></a>

## boost::mysql::row::as_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 216 · function

```
std::vector<field> boost::mysql::row::as_vector() const
```

AST · строки 216–216

```
216 Возвращает std::vector<field>(begin(), end())
```

<a id="sym-1705828"></a>

## boost::mysql::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 231 · function

```
bool boost::mysql::operator ==(const row & lhs,const row & rhs)
```

AST · строки 231–231

```
231 Возвращает row_view(lhs) == row_view(rhs)
```

<a id="sym-1705829"></a>

## boost::mysql::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 243 · function

```
bool boost::mysql::operator !=(const row & lhs,const row & rhs)
```

AST · строки 243–243

```
243 Возвращает !(lhs == rhs)
```

<a id="sym-1705830"></a>

## boost::mysql::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 249 · function

```
bool boost::mysql::operator ==(const row & lhs,const row_view & rhs)
```

AST · строки 249–249

```
249 Возвращает row_view(lhs) == rhs
```

<a id="sym-1705831"></a>

## boost::mysql::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 255 · function

```
bool boost::mysql::operator !=(const row & lhs,const row_view & rhs)
```

AST · строки 255–255

```
255 Возвращает !(lhs == rhs)
```

<a id="sym-1705832"></a>

## boost::mysql::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 261 · function

```
bool boost::mysql::operator ==(const row_view & lhs,const row & rhs)
```

AST · строки 261–261

```
261 Возвращает lhs == row_view(rhs)
```

<a id="sym-1705833"></a>

## boost::mysql::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row.hpp, строка 267 · function

```
bool boost::mysql::operator !=(const row_view & lhs,const row & rhs)
```

AST · строки 267–267

```
267 Возвращает !(lhs == rhs)
```

<a id="sym-1705834"></a>

## boost::mysql::row_view::row_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 54 · prototype

```
boost::mysql::row_view::row_view()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705835"></a>

## boost::mysql::row_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 92 · function

```
iterator boost::mysql::row_view::begin() const
```

AST · строки 92–92

```
92 Возвращает fields_
```

<a id="sym-1705836"></a>

## boost::mysql::row_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 102 · function

```
iterator boost::mysql::row_view::end() const
```

AST · строки 102–102

```
102 Возвращает fields_ + size_
```

<a id="sym-1705837"></a>

## boost::mysql::row_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 113 · function

```
field_view boost::mysql::row_view::at(std::size_t i) const
```

AST · строки 113–118

```
115 Если (i >= size_)
116   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("row_view::at"))
117 Возвращает fields_[i]
```

<a id="sym-1705838"></a>

## boost::mysql::row_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 131 · function

```
field_view boost::mysql::row_view::operator [](std::size_t i) const
```

Возвращает результат индексирования fields_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа fields_.

AST · строки 131–131

```
131 Возвращает fields_[i]
```

<a id="sym-1705839"></a>

## boost::mysql::row_view::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 144 · function

```
field_view boost::mysql::row_view::front() const
```

AST · строки 144–144

```
144 Возвращает *fields_
```

<a id="sym-1705840"></a>

## boost::mysql::row_view::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 157 · function

```
field_view boost::mysql::row_view::back() const
```

AST · строки 157–157

```
157 Возвращает fields_[size_ - 1]
```

<a id="sym-1705841"></a>

## boost::mysql::row_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 167 · function

```
bool boost::mysql::row_view::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 167–167

```
167 Возвращает size_ == 0
```

<a id="sym-1705842"></a>

## boost::mysql::row_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 177 · function

```
std::size_t boost::mysql::row_view::size() const
```

AST · строки 177–177

```
177 Возвращает size_
```

<a id="sym-1705843"></a>

## boost::mysql::row_view::as_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 191 · function

```
void boost::mysql::row_view::as_vector(std::vector<field,Allocator> & out) const
```

AST · строки 191–194

```
193 Вызывает out.assign(begin(), end())
```

<a id="sym-1705844"></a>

## boost::mysql::row_view::as_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 197 · function

```
std::vector<field> boost::mysql::row_view::as_vector() const
```

AST · строки 197–197

```
197 Возвращает std::vector<field>(begin(), end())
```

<a id="sym-1705845"></a>

## boost::mysql::row_view::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 201 · function

```
const row_view * boost::mysql::row_view::operator ->() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 201–201

```
201 Возвращает this
```

<a id="sym-1705846"></a>

## boost::mysql::row_view::row_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 205 · function

```
boost::mysql::row_view::row_view(const field_view * f,std::size_t size)
```

AST · строки 205–205

```
205 Инициализирует — : fields_(f), size_(size)
205 Пустое тело функции.
```

<a id="sym-1705847"></a>

## boost::mysql::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 227 · function

```
bool boost::mysql::operator ==(const row_view & lhs,const row_view & rhs)
```

AST · строки 227–237

```
229 Если (lhs.size() != rhs.size())
230   Возвращает false
231 Цикл — for (std::size_t i = 0; i < lhs.size(); ++i)
233   Если (lhs[i] != rhs[i])
234     Возвращает false
236 Возвращает true
```

<a id="sym-1705848"></a>

## boost::mysql::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/row_view.hpp, строка 249 · function

```
bool boost::mysql::operator !=(const row_view & lhs,const row_view & rhs)
```

AST · строки 249–249

```
249 Возвращает !(lhs == rhs)
```

<a id="sym-1705849"></a>

## boost::mysql::rows::rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 81 · prototype

```
boost::mysql::rows::rows()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705850"></a>

## boost::mysql::rows::rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 94 · prototype

```
boost::mysql::rows::rows(const rows & other)
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705851"></a>

## boost::mysql::rows::rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 108 · prototype

```
boost::mysql::rows::rows(rows && other)
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705852"></a>

## boost::mysql::rows::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 123 · prototype

```
rows & boost::mysql::rows::operator =(const rows & other)
```

Явное объявление · строки 123–123

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705853"></a>

## boost::mysql::rows::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 138 · prototype

```
rows & boost::mysql::rows::operator =(rows && other)
```

Явное объявление · строки 138–138

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705854"></a>

## boost::mysql::rows::~rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 143 · prototype

```
boost::mysql::rows::~rows()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705855"></a>

## boost::mysql::rows::rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 157 · function

```
boost::mysql::rows::rows(const rows_view & r)
```

AST · строки 157–157

```
157 Инициализирует — : impl_(r.fields_, r.num_fields_), num_columns_(r.num_columns_)
157 Пустое тело функции.
```

<a id="sym-1705856"></a>

## boost::mysql::rows::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 172 · function

```
rows & boost::mysql::rows::operator =(const rows_view & rhs)
```

Границы Ctags · строки 172–177

```
174 Вызывает impl_.assign(rhs.fields_, rhs.num_fields_)
175 Записывает в num_columns_ значение rhs.num_columns_
176 Возвращает *this
```

<a id="sym-1705857"></a>

## boost::mysql::rows::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 180 · function

```
iterator boost::mysql::rows::begin() const
```

AST · строки 180–180

```
180 Возвращает iterator(impl_.fields().data(), num_columns_, 0)
```

<a id="sym-1705858"></a>

## boost::mysql::rows::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 183 · function

```
iterator boost::mysql::rows::end() const
```

AST · строки 183–183

```
183 Возвращает iterator(impl_.fields().data(), num_columns_, size())
```

<a id="sym-1705859"></a>

## boost::mysql::rows::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 186 · function

```
row_view boost::mysql::rows::at(std::size_t i) const
```

AST · строки 186–191

```
188 Если (i >= size())
189   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("rows::at"))
190 Возвращает detail::row_slice(impl_.fields().data(), num_columns_, i)
```

<a id="sym-1705860"></a>

## boost::mysql::rows::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 194 · function

```
row_view boost::mysql::rows::operator [](std::size_t i) const
```

AST · строки 194–198

```
196 Вызывает BOOST_ASSERT(i < size())
197 Возвращает detail::row_slice(impl_.fields().data(), num_columns_, i)
```

<a id="sym-1705861"></a>

## boost::mysql::rows::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 201 · function

```
row_view boost::mysql::rows::front() const
```

AST · строки 201–201

```
201 Возвращает (*this)[0]
```

<a id="sym-1705862"></a>

## boost::mysql::rows::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 204 · function

```
row_view boost::mysql::rows::back() const
```

AST · строки 204–204

```
204 Возвращает (*this)[size() - 1]
```

<a id="sym-1705863"></a>

## boost::mysql::rows::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 207 · function

```
bool boost::mysql::rows::empty() const
```

AST · строки 207–207

```
207 Возвращает impl_.fields().empty()
```

<a id="sym-1705864"></a>

## boost::mysql::rows::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 210 · function

```
std::size_t boost::mysql::rows::size() const
```

AST · строки 210–210

```
210 Возвращает num_columns_ == 0 ? 0 : impl_.fields().size() / num_columns_
```

<a id="sym-1705865"></a>

## boost::mysql::rows::num_columns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 213 · function

```
std::size_t boost::mysql::rows::num_columns() const
```

AST · строки 213–213

```
213 Возвращает num_columns_
```

<a id="sym-1705866"></a>

## boost::mysql::rows::operator rows_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 227 · function

```
boost::mysql::rows::operator rows_view() const
```

Границы Ctags · строки 227–230

```
229 Возвращает rows_view(impl_.fields().data(), impl_.fields().size(), num_columns_)
```

<a id="sym-1705867"></a>

## boost::mysql::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 249 · function

```
bool boost::mysql::operator ==(const rows & lhs,const rows & rhs)
```

AST · строки 249–249

```
249 Возвращает rows_view(lhs) == rows_view(rhs)
```

<a id="sym-1705868"></a>

## boost::mysql::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 261 · function

```
bool boost::mysql::operator !=(const rows & lhs,const rows & rhs)
```

AST · строки 261–261

```
261 Возвращает !(lhs == rhs)
```

<a id="sym-1705869"></a>

## boost::mysql::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 267 · function

```
bool boost::mysql::operator ==(const rows_view & lhs,const rows & rhs)
```

AST · строки 267–267

```
267 Возвращает lhs == rows_view(rhs)
```

<a id="sym-1705870"></a>

## boost::mysql::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 273 · function

```
bool boost::mysql::operator !=(const rows_view & lhs,const rows & rhs)
```

AST · строки 273–273

```
273 Возвращает !(lhs == rhs)
```

<a id="sym-1705871"></a>

## boost::mysql::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 279 · function

```
bool boost::mysql::operator ==(const rows & lhs,const rows_view & rhs)
```

AST · строки 279–279

```
279 Возвращает rows_view(lhs) == rhs
```

<a id="sym-1705872"></a>

## boost::mysql::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows.hpp, строка 285 · function

```
bool boost::mysql::operator !=(const rows & lhs,const rows_view & rhs)
```

AST · строки 285–285

```
285 Возвращает !(lhs == rhs)
```

<a id="sym-1705873"></a>

## boost::mysql::rows_view::rows_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 87 · prototype

```
boost::mysql::rows_view::rows_view()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705874"></a>

## boost::mysql::rows_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 97 · function

```
const_iterator boost::mysql::rows_view::begin() const
```

Возвращает результат iterator с аргументами fields_, num_columns_, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает iterator(fields_, num_columns_, 0)
```

<a id="sym-1705875"></a>

## boost::mysql::rows_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 107 · function

```
const_iterator boost::mysql::rows_view::end() const
```

AST · строки 107–107

```
107 Возвращает iterator(fields_, num_columns_, size())
```

<a id="sym-1705876"></a>

## boost::mysql::rows_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 118 · function

```
row_view boost::mysql::rows_view::at(std::size_t i) const
```

AST · строки 118–123

```
120 Если (i >= size())
121   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("rows_view::at"))
122 Возвращает detail::row_slice(fields_, num_columns_, i)
```

<a id="sym-1705877"></a>

## boost::mysql::rows_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 136 · function

```
row_view boost::mysql::rows_view::operator [](std::size_t i) const
```

AST · строки 136–140

```
138 Вызывает BOOST_ASSERT(i < size())
139 Возвращает detail::row_slice(fields_, num_columns_, i)
```

<a id="sym-1705878"></a>

## boost::mysql::rows_view::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 153 · function

```
row_view boost::mysql::rows_view::front() const
```

AST · строки 153–153

```
153 Возвращает (*this)[0]
```

<a id="sym-1705879"></a>

## boost::mysql::rows_view::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 166 · function

```
row_view boost::mysql::rows_view::back() const
```

AST · строки 166–166

```
166 Возвращает (*this)[size() - 1]
```

<a id="sym-1705880"></a>

## boost::mysql::rows_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 176 · function

```
bool boost::mysql::rows_view::empty() const
```

Результат определяет оператор == для левого операнда num_fields_ и правого операнда 0.

AST · строки 176–176

```
176 Возвращает num_fields_ == 0
```

<a id="sym-1705881"></a>

## boost::mysql::rows_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 186 · function

```
std::size_t boost::mysql::rows_view::size() const
```

AST · строки 186–186

```
186 Возвращает (num_columns_ == 0) ? 0 : (num_fields_ / num_columns_)
```

<a id="sym-1705882"></a>

## boost::mysql::rows_view::num_columns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 199 · function

```
std::size_t boost::mysql::rows_view::num_columns() const
```

AST · строки 199–199

```
199 Возвращает num_columns_
```

<a id="sym-1705883"></a>

## boost::mysql::rows_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 212 · function

```
bool boost::mysql::rows_view::operator ==(const rows_view & rhs) const
```

AST · строки 212–222

```
214 Если (num_fields_ != rhs.num_fields_ || num_columns_ != rhs.num_columns_)
215   Возвращает false
216 Цикл — for (std::size_t i = 0; i < num_fields_; ++i)
218   Если (fields_[i] != rhs.fields_[i])
219     Возвращает false
221 Возвращает true
```

<a id="sym-1705884"></a>

## boost::mysql::rows_view::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 233 · function

```
bool boost::mysql::rows_view::operator !=(const rows_view & rhs) const
```

AST · строки 233–233

```
233 Возвращает !(*this == rhs)
```

<a id="sym-1705885"></a>

## boost::mysql::rows_view::rows_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/rows_view.hpp, строка 240 · function

```
boost::mysql::rows_view::rows_view(const field_view * fields,std::size_t num_fields,std::size_t num_columns)
```

AST · строки 240–246

```
241 Инициализирует — : fields_(fields), num_fields_(num_fields), num_columns_(num_columns)
243 Вызывает BOOST_ASSERT(fields != nullptr || num_fields == 0)
244 Вызывает BOOST_ASSERT(num_fields == 0 || num_columns != 0)
245 Вызывает BOOST_ASSERT(num_columns == 0 || (num_fields % num_columns == 0))
```

<a id="sym-1705886"></a>

## boost::mysql::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/sequence.hpp, строка 143 · function

```
boost::mysql::sequence(Range && range,FormatFn && fn,constant_string_view glue=", ")
```

AST · строки 143–151

```
150 Возвращает {detail::cast_range(std::forward<Range>(range)), std::forward<FormatFn>(fn), glue}
```

<a id="sym-1705887"></a>

## boost::mysql::formatter::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/sequence.hpp, строка 156 · function

```
const char * boost::mysql::formatter::parse(const char * begin,const char *)
```

AST · строки 156–156

```
156 Возвращает begin
```

<a id="sym-1705888"></a>

## boost::mysql::formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/sequence.hpp, строка 158 · function

```
void boost::mysql::formatter::format(format_sequence<Range,FormatFn> & value,format_context_base & ctx) const
```

Передаёт управление detail::do_format_sequence с аргументами value.range, value.format_function, value.glue, ctx. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает detail::do_format_sequence(value.range, value.format_function, value.glue, ctx)
```

<a id="sym-1705889"></a>

## boost::mysql::formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/sequence.hpp, строка 163 · function

```
void boost::mysql::formatter::format(const format_sequence<Range,FormatFn> & value,format_context_base & ctx) const
```

Передаёт управление detail::do_format_sequence с аргументами value.range, value.format_function, value.glue, ctx. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает detail::do_format_sequence(value.range, value.format_function, value.glue, ctx)
```

<a id="sym-1705890"></a>

## boost::mysql::statement::statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/statement.hpp, строка 63 · prototype

```
boost::mysql::statement::statement()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705891"></a>

## boost::mysql::statement::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/statement.hpp, строка 75 · function

```
bool boost::mysql::statement::valid() const
```

AST · строки 75–75

```
75 Возвращает valid_
```

<a id="sym-1705892"></a>

## boost::mysql::statement::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/statement.hpp, строка 87 · function

```
std::uint32_t boost::mysql::statement::id() const
```

AST · строки 87–91

```
89 Вызывает BOOST_ASSERT(valid())
90 Возвращает id_
```

<a id="sym-1705893"></a>

## boost::mysql::statement::num_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/statement.hpp, строка 101 · function

```
unsigned boost::mysql::statement::num_params() const
```

AST · строки 101–105

```
103 Вызывает BOOST_ASSERT(valid())
104 Возвращает num_params_
```

<a id="sym-1705894"></a>

## boost::mysql::statement::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/statement.hpp, строка 132 · function

```
bound_statement_tuple<std::tuple<__see_below__>> boost::mysql::statement::bind(T &&...params) const
```

AST · строки 132–137

```
136 Возвращает bind(std::make_tuple(std::forward<T>(params)...))
```

<a id="sym-1705895"></a>

## boost::mysql::statement::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/statement.hpp, строка 160 · prototype

```
bound_statement_tuple<typename std::decay<WritableFieldTuple>::type> boost::mysql::statement::bind(WritableFieldTuple && params) const
```

[Разбор связанной реализации](symbols-1706.md#sym-1705674)

<a id="sym-1705896"></a>

## boost::mysql::statement::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/statement.hpp, строка 183 · prototype

```
bound_statement_iterator_range<FieldViewFwdIterator> boost::mysql::statement::bind(FieldViewFwdIterator params_first,FieldViewFwdIterator params_last) const
```

[Разбор связанной реализации](symbols-1706.md#sym-1705675)

<a id="sym-1705897"></a>

## boost::mysql::statement::statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/statement.hpp, строка 193 · function

```
boost::mysql::statement::statement(std::uint32_t id,std::uint16_t num_params)
```

AST · строки 193–196

```
194 Инициализирует — : valid_(true), id_(id), num_params_(num_params)
195 Пустое тело функции.
```

<a id="sym-1705898"></a>

## boost::mysql::static_execution_state::static_execution_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 56 · prototype

```
boost::mysql::static_execution_state::static_execution_state()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705899"></a>

## boost::mysql::static_execution_state::static_execution_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 66 · prototype

```
boost::mysql::static_execution_state::static_execution_state(const static_execution_state & other)
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705900"></a>

## boost::mysql::static_execution_state::static_execution_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 76 · prototype

```
boost::mysql::static_execution_state::static_execution_state(static_execution_state && other)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705901"></a>

## boost::mysql::static_execution_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 87 · prototype

```
static_execution_state & boost::mysql::static_execution_state::operator =(const static_execution_state & other)
```

Явное объявление · строки 87–87

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705902"></a>

## boost::mysql::static_execution_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 97 · prototype

```
static_execution_state & boost::mysql::static_execution_state::operator =(static_execution_state && other)
```

Явное объявление · строки 97–97

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705903"></a>

## boost::mysql::static_execution_state::should_start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 108 · function

```
bool boost::mysql::static_execution_state::should_start_op() const
```

AST · строки 108–108

```
108 Возвращает impl_.get_interface().is_reading_first()
```

<a id="sym-1705904"></a>

## boost::mysql::static_execution_state::should_read_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 119 · function

```
bool boost::mysql::static_execution_state::should_read_head() const
```

AST · строки 119–119

```
119 Возвращает impl_.get_interface().is_reading_first_subseq()
```

<a id="sym-1705905"></a>

## boost::mysql::static_execution_state::should_read_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 130 · function

```
bool boost::mysql::static_execution_state::should_read_rows() const
```

AST · строки 130–130

```
130 Возвращает impl_.get_interface().is_reading_rows()
```

<a id="sym-1705906"></a>

## boost::mysql::static_execution_state::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 141 · function

```
bool boost::mysql::static_execution_state::complete() const
```

AST · строки 141–141

```
141 Возвращает impl_.get_interface().is_complete()
```

<a id="sym-1705907"></a>

## boost::mysql::static_execution_state::meta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 159 · function

```
metadata_collection_view boost::mysql::static_execution_state::meta() const
```

AST · строки 159–159

```
159 Возвращает impl_.get_interface().meta()
```

<a id="sym-1705908"></a>

## boost::mysql::static_execution_state::affected_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 172 · function

```
std::uint64_t boost::mysql::static_execution_state::affected_rows() const
```

AST · строки 172–172

```
172 Возвращает impl_.get_interface().get_affected_rows()
```

<a id="sym-1705909"></a>

## boost::mysql::static_execution_state::last_insert_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 182 · function

```
std::uint64_t boost::mysql::static_execution_state::last_insert_id() const
```

AST · строки 182–182

```
182 Возвращает impl_.get_interface().get_last_insert_id()
```

<a id="sym-1705910"></a>

## boost::mysql::static_execution_state::warning_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 192 · function

```
unsigned boost::mysql::static_execution_state::warning_count() const
```

AST · строки 192–192

```
192 Возвращает impl_.get_interface().get_warning_count()
```

<a id="sym-1705911"></a>

## boost::mysql::static_execution_state::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 213 · function

```
string_view boost::mysql::static_execution_state::info() const
```

AST · строки 213–213

```
213 Возвращает impl_.get_interface().get_info()
```

<a id="sym-1705912"></a>

## boost::mysql::static_execution_state::is_out_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_execution_state.hpp, строка 223 · function

```
bool boost::mysql::static_execution_state::is_out_params() const
```

AST · строки 223–223

```
223 Возвращает impl_.get_interface().get_is_out_params()
```

<a id="sym-1705913"></a>

## boost::mysql::static_results::static_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 52 · prototype

```
boost::mysql::static_results::static_results()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705914"></a>

## boost::mysql::static_results::static_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 59 · prototype

```
boost::mysql::static_results::static_results(const static_results & other)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705915"></a>

## boost::mysql::static_results::static_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 69 · prototype

```
boost::mysql::static_results::static_results(static_results && other)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705916"></a>

## boost::mysql::static_results::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 79 · prototype

```
static_results & boost::mysql::static_results::operator =(const static_results & other)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705917"></a>

## boost::mysql::static_results::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 90 · prototype

```
static_results & boost::mysql::static_results::operator =(static_results && other)
```

Явное объявление · строки 90–90

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1705918"></a>

## boost::mysql::static_results::~static_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 93 · prototype

```
boost::mysql::static_results::~static_results()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1705919"></a>

## boost::mysql::static_results::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 107 · function

```
bool boost::mysql::static_results::has_value() const
```

AST · строки 107–107

```
107 Возвращает impl_.get_interface().is_complete()
```

<a id="sym-1705920"></a>

## boost::mysql::static_results::rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 139 · function

```
boost::span<const StaticRow...[I]> boost::mysql::static_results::rows() const
```

AST · строки 139–143

```
140 Операция — static_assert(I < sizeof...(StaticRow), "Index I out of range");
141 Вызывает BOOST_ASSERT(has_value())
142 Возвращает impl_.template get_rows<I>()
```

<a id="sym-1705921"></a>

## boost::mysql::static_results::meta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 172 · function

```
metadata_collection_view boost::mysql::static_results::meta() const
```

AST · строки 172–177

```
174 Операция — static_assert(I < sizeof...(StaticRow), "Index I out of range");
175 Вызывает BOOST_ASSERT(has_value())
176 Возвращает impl_.get_interface().get_meta(I)
```

<a id="sym-1705922"></a>

## boost::mysql::static_results::affected_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 199 · function

```
std::uint64_t boost::mysql::static_results::affected_rows() const
```

AST · строки 199–204

```
201 Операция — static_assert(I < sizeof...(StaticRow), "Index I out of range");
202 Вызывает BOOST_ASSERT(has_value())
203 Возвращает impl_.get_interface().get_affected_rows(I)
```

<a id="sym-1705923"></a>

## boost::mysql::static_results::last_insert_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 223 · function

```
std::uint64_t boost::mysql::static_results::last_insert_id() const
```

AST · строки 223–228

```
225 Операция — static_assert(I < sizeof...(StaticRow), "I index out of range");
226 Вызывает BOOST_ASSERT(has_value())
227 Возвращает impl_.get_interface().get_last_insert_id(I)
```

<a id="sym-1705924"></a>

## boost::mysql::static_results::warning_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 247 · function

```
unsigned boost::mysql::static_results::warning_count() const
```

AST · строки 247–252

```
249 Операция — static_assert(I < sizeof...(StaticRow), "I index out of range");
250 Вызывает BOOST_ASSERT(has_value())
251 Возвращает impl_.get_interface().get_warning_count(I)
```

<a id="sym-1705925"></a>

## boost::mysql::static_results::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/static_results.hpp, строка 281 · function

```
string_view boost::mysql::static_results::info() const
```

AST · строки 281–286

```
283 Операция — static_assert(I < sizeof...(StaticRow), "I index out of range");
284 Вызывает BOOST_ASSERT(has_value())
285 Возвращает impl_.get_interface().get_info(I)
```

<a id="sym-1705926"></a>

## boost::mysql::throw_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/throw_on_error.hpp, строка 28 · function

```
void boost::mysql::throw_on_error(error_code err,const diagnostics & diag={})
```

Передаёт управление detail::throw_on_error_loc с аргументами err, diag, boost::source_location{}. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает detail::throw_on_error_loc(err, diag, boost::source_location{})
```

<a id="sym-1705927"></a>

## boost::mysql::with_diagnostics_t::with_diagnostics_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/with_diagnostics.hpp, строка 67 · function

```
boost::mysql::with_diagnostics_t::with_diagnostics_t()
```

AST · строки 67–67

```
67 Инициализирует — : impl_{}
67 Пустое тело функции.
```

<a id="sym-1705928"></a>

## boost::mysql::with_diagnostics_t::with_diagnostics_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/with_diagnostics.hpp, строка 78 · function

```
boost::mysql::with_diagnostics_t::with_diagnostics_t(T && token)
```

AST · строки 78–80

```
78 Инициализирует — : impl_(std::forward<T>(token))
79 Пустое тело функции.
```

<a id="sym-1705929"></a>

## boost::mysql::with_diagnostics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/with_diagnostics.hpp, строка 92 · function

```
with_diagnostics_t<typename std::decay<CompletionToken>::type> boost::mysql::with_diagnostics(CompletionToken && token)
```

AST · строки 92–98

```
96 Возвращает with_diagnostics_t<typename std::decay<CompletionToken>::type>(std::forward<CompletionToken>(token) )
```

<a id="sym-1705930"></a>

## boost::mysql::with_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mysql/with_params.hpp, строка 109 · function

```
with_params_t<make_tuple_element_t<FormattableOrRefWrapper>...> boost::mysql::with_params(constant_string_view query,FormattableOrRefWrapper &&...args)
```

AST · строки 109–113

```
112 Возвращает {query, std::make_tuple(std::forward<FormattableOrRefWrapper>(args)...)}
```

<a id="sym-1705931"></a>

## boost::next_prior_detail::next_plus_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 47 · function

```
T boost::next_prior_detail::next_plus_impl::call(T x,Distance n)
```

AST · строки 47–50

```
49 Возвращает x + n
```

<a id="sym-1705932"></a>

## boost::next_prior_detail::next_plus_assign_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 62 · function

```
T boost::next_prior_detail::next_plus_assign_impl::call(T x,Distance n)
```

AST · строки 62–66

```
64 Обновляет x операцией += с n
65 Возвращает x
```

<a id="sym-1705933"></a>

## boost::next_prior_detail::next_advance_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 78 · function

```
T boost::next_prior_detail::next_advance_impl::call(T x,Distance n)
```

AST · строки 78–82

```
80 Вызывает boost::iterators::advance(x, n)
81 Возвращает x
```

<a id="sym-1705934"></a>

## boost::next_prior_detail::prior_minus_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 92 · function

```
T boost::next_prior_detail::prior_minus_impl::call(T x,Distance n)
```

AST · строки 92–95

```
94 Возвращает x - n
```

<a id="sym-1705935"></a>

## boost::next_prior_detail::prior_minus_assign_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 107 · function

```
T boost::next_prior_detail::prior_minus_assign_impl::call(T x,Distance n)
```

AST · строки 107–111

```
109 Обновляет x операцией -= с n
110 Возвращает x
```

<a id="sym-1705936"></a>

## boost::next_prior_detail::prior_advance_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 123 · function

```
T boost::next_prior_detail::prior_advance_impl::call(T x,Distance n)
```

AST · строки 123–129

```
126 Объявляет — boost::iterators::reverse_iterator< T > rx(x);
127 Вызывает boost::iterators::advance(rx, n)
128 Возвращает rx.base()
```

<a id="sym-1705937"></a>

## boost::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 135 · function

```
T boost::next(T x)
```

AST · строки 135–135

```
135 Возвращает ++x
```

<a id="sym-1705938"></a>

## boost::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 138 · function

```
T boost::next(T x,Distance n)
```

AST · строки 138–141

```
140 Возвращает next_prior_detail::next_advance_impl< T, Distance >::call(x, n)
```

<a id="sym-1705939"></a>

## boost::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 144 · function

```
T boost::prior(T x)
```

AST · строки 144–144

```
144 Возвращает --x
```

<a id="sym-1705940"></a>

## boost::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/next_prior.hpp, строка 147 · function

```
T boost::prior(T x,Distance n)
```

AST · строки 147–150

```
149 Возвращает next_prior_detail::prior_advance_impl< T, Distance >::call(x, n)
```

<a id="sym-1705941"></a>

## boost::nowide::args::args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/args.hpp, строка 24 · function

```
boost::nowide::args::args(int &,char ** &)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-1705942"></a>

## boost::nowide::args::args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/args.hpp, строка 26 · function

```
boost::nowide::args::args(int &,char ** &,char ** &)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-1705943"></a>

## boost::nowide::narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 25 · function

```
char * boost::nowide::narrow(char * output,size_t output_size,const wchar_t * begin,const wchar_t * end)
```

Возвращает результат utf::convert_buffer с аргументами output, output_size, begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает utf::convert_buffer(output, output_size, begin, end)
```

<a id="sym-1705944"></a>

## boost::nowide::narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 36 · function

```
char * boost::nowide::narrow(char * output,size_t output_size,const wchar_t * source)
```

AST · строки 36–39

```
38 Возвращает narrow(output, output_size, source, source + utf::strlen(source))
```

<a id="sym-1705945"></a>

## boost::nowide::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 48 · function

```
wchar_t * boost::nowide::widen(wchar_t * output,size_t output_size,const char * begin,const char * end)
```

Возвращает результат utf::convert_buffer с аргументами output, output_size, begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает utf::convert_buffer(output, output_size, begin, end)
```

<a id="sym-1705946"></a>

## boost::nowide::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 59 · function

```
wchar_t * boost::nowide::widen(wchar_t * output,size_t output_size,const char * source)
```

AST · строки 59–62

```
61 Возвращает widen(output, output_size, source, source + utf::strlen(source))
```

<a id="sym-1705947"></a>

## boost::nowide::narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 72 · function

```
std::string boost::nowide::narrow(const T_Char * s,size_t count)
```

AST · строки 72–75

```
74 Возвращает utf::convert_string<char>(s, s + count)
```

<a id="sym-1705948"></a>

## boost::nowide::narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 83 · function

```
std::string boost::nowide::narrow(const T_Char * s)
```

AST · строки 83–86

```
85 Возвращает narrow(s, utf::strlen(s))
```

<a id="sym-1705949"></a>

## boost::nowide::narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 94 · function

```
std::string boost::nowide::narrow(const StringOrStringView & s)
```

AST · строки 94–97

```
96 Возвращает utf::convert_string<char>(s.data(), s.data() + s.size())
```

<a id="sym-1705950"></a>

## boost::nowide::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 107 · function

```
std::wstring boost::nowide::widen(const T_Char * s,size_t count)
```

AST · строки 107–110

```
109 Возвращает utf::convert_string<wchar_t>(s, s + count)
```

<a id="sym-1705951"></a>

## boost::nowide::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 118 · function

```
std::wstring boost::nowide::widen(const T_Char * s)
```

AST · строки 118–121

```
120 Возвращает widen(s, utf::strlen(s))
```

<a id="sym-1705952"></a>

## boost::nowide::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/convert.hpp, строка 129 · function

```
std::wstring boost::nowide::widen(const StringOrStringView & s)
```

AST · строки 129–132

```
131 Возвращает utf::convert_string<wchar_t>(s.data(), s.data() + s.size())
```

<a id="sym-1705953"></a>

## boost::nowide::detail::wfopen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/cstdio.hpp, строка 41 · prototype

```
BOOST_NOWIDE_DECL FILE * boost::nowide::detail::wfopen(const wchar_t * filename,const wchar_t * mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705954"></a>

## boost::nowide::setenv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/cstdlib.hpp, строка 48 · prototype

```
BOOST_NOWIDE_DECL int boost::nowide::setenv(const char * key,const char * value,int overwrite)
```

Комментарий исходника

```

\brief Set environment variable \a key to \a value

if overwrite is not 0, that the old value is always overwritten, otherwise,
if the variable exists it remains unchanged

\a key and \a value are UTF-8 on Windows
\return zero on success, else nonzero
```

<a id="sym-1705955"></a>

## boost::nowide::unsetenv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/cstdlib.hpp, строка 56 · prototype

```
BOOST_NOWIDE_DECL int boost::nowide::unsetenv(const char * key)
```

Комментарий исходника

```

\brief Remove environment variable \a key

\a key is UTF-8 on Windows
\return zero on success, else nonzero
```

<a id="sym-1705956"></a>

## boost::nowide::putenv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/cstdlib.hpp, строка 66 · prototype

```
BOOST_NOWIDE_DECL int boost::nowide::putenv(char * string)
```

Комментарий исходника

```

\brief Adds or changes an environment variable, \a string must be in format KEY=VALUE

\a string MAY become part of the environment, hence changes to the value MAY change
the environment. For portability it is hence recommended NOT to change it.
\a string is UTF-8 on Windows
\return zero on success, else nonzero
```

<a id="sym-1705957"></a>

## boost::nowide::detail::is_path::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/detail/is_path.hpp, строка 24 · prototype

```
std::true_type boost::nowide::detail::is_path::test(Check<U,& U::make_preferred,& U::filename> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705958"></a>

## boost::nowide::detail::is_path::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/detail/is_path.hpp, строка 26 · prototype

```
std::false_type boost::nowide::detail::is_path::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1705959"></a>

## boost::nowide::detail::ftell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 31 · prototype

```
BOOST_NOWIDE_DECL std::streampos boost::nowide::detail::ftell(FILE * file)
```

[Одноимённые определения макроса](macros.md#macro-2292)

Комментарий исходника

```
Same as std::ftell but potentially with Large File Support
```

<a id="sym-1705960"></a>

## boost::nowide::detail::fseek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 33 · prototype

```
BOOST_NOWIDE_DECL int boost::nowide::detail::fseek(FILE * file,std::streamoff offset,int origin)
```

[Одноимённые определения макроса](macros.md#macro-2291)

Комментарий исходника

```
Same as std::fseek but potentially with Large File Support
```

<a id="sym-1705961"></a>

## boost::nowide::basic_filebuf::basic_filebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 70 · function

```
boost::nowide::basic_filebuf::basic_filebuf()
```

AST · строки 70–76

```
70 Инициализирует — : file_(nullptr), buffer_(nullptr), buffer_size_(BUFSIZ), owns_buffer_(false), unbuffered_read_(false), last_char_(), mode_(std::ios_base::openmode(0))
74 Вызывает setg(nullptr, nullptr, nullptr)
75 Вызывает setp(nullptr, nullptr)
```

<a id="sym-1705962"></a>

## boost::nowide::basic_filebuf::basic_filebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 80 · prototype

```
boost::nowide::basic_filebuf::basic_filebuf(const basic_filebuf &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1705963"></a>

## boost::nowide::basic_filebuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 81 · prototype

```
basic_filebuf & boost::nowide::basic_filebuf::operator =(const basic_filebuf &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1705964"></a>

## boost::nowide::basic_filebuf::basic_filebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 82 · function

```
boost::nowide::basic_filebuf::basic_filebuf(basic_filebuf && other)
```

AST · строки 82–85

```
82 Инициализирует — : basic_filebuf()
84 Вызывает swap(other)
```

<a id="sym-1705965"></a>

## boost::nowide::basic_filebuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 86 · function

```
basic_filebuf & boost::nowide::basic_filebuf::operator =(basic_filebuf && other)
```

Границы Ctags · строки 86–91

```
88 Вызывает close()
89 Вызывает swap(other)
90 Возвращает *this
```

<a id="sym-1705966"></a>

## boost::nowide::basic_filebuf::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 92 · function

```
void boost::nowide::basic_filebuf::swap(basic_filebuf & rhs)
```

AST · строки 92–118

```
94 Вызывает std::basic_streambuf<char>::swap(rhs)
95 Объявляет — using std::swap;
96 Вызывает swap(file_, rhs.file_)
97 Вызывает swap(buffer_, rhs.buffer_)
98 Вызывает swap(buffer_size_, rhs.buffer_size_)
99 Вызывает swap(owns_buffer_, rhs.owns_buffer_)
100 Вызывает swap(unbuffered_read_, rhs.unbuffered_read_)
101 Вызывает swap(last_char_[0], rhs.last_char_[0])
102 Вызывает swap(mode_, rhs.mode_)
105 Если (pbase() == rhs.last_char_)
106   Вызывает setp(last_char_, (pptr() == epptr()) ? last_char_ : last_char_ + 1)
107 Если (eback() == rhs.last_char_)
108   Вызывает setg(last_char_, (gptr() == rhs.last_char_) ? last_char_ : last_char_ + 1, last_char_ + 1)
110 Если (rhs.pbase() == last_char_)
111   Вызывает rhs.setp(rhs.last_char_, (rhs.pptr() == rhs.epptr()) ? rhs.last_char_ : rhs.last_char_ + 1)
112 Если (rhs.eback() == last_char_)
114   Вызывает rhs.setg(rhs.last_char_, (rhs.gptr() == last_char_) ? rhs.last_char_ : rhs.last_char_ + 1, rhs.last_char_ + 1)
```

<a id="sym-1705967"></a>

## boost::nowide::basic_filebuf::~basic_filebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 120 · function

```
boost::nowide::basic_filebuf::~basic_filebuf()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает close()
```

<a id="sym-1705968"></a>

## boost::nowide::basic_filebuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 128 · function

```
basic_filebuf * boost::nowide::basic_filebuf::open(const std::string & s,std::ios_base::openmode mode)
```

AST · строки 128–131

```
130 Возвращает open(s.c_str(), mode)
```

<a id="sym-1705969"></a>

## boost::nowide::basic_filebuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 135 · function

```
basic_filebuf * boost::nowide::basic_filebuf::open(const char * s,std::ios_base::openmode mode)
```

AST · строки 135–139

```
137 Объявляет — const wstackstring name(s);
138 Возвращает open(name.get(), mode)
```

<a id="sym-1705970"></a>

## boost::nowide::basic_filebuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 141 · function

```
basic_filebuf * boost::nowide::basic_filebuf::open(const wchar_t * s,std::ios_base::openmode mode)
```

AST · строки 141–163

```
143 Если (is_open())
144   Возвращает nullptr
145 Вызывает validate_cvt(this->getloc())
146 Объявляет — const bool ate = (mode & std::ios_base::ate) != 0;
147 Если (ate)
148   Обновляет mode операцией &= с ~std::ios_base::ate
149 Объявляет — const wchar_t* smode = get_mode(mode);
150 Если (!smode)
151   Возвращает nullptr
152 Записывает в file_ значение detail::wfopen(s, smode)
153 Если (!file_)
154   Возвращает nullptr
155 Если (ate && detail::fseek(file_, 0, SEEK_END) != 0)
157   Вызывает close()
158   Возвращает nullptr
160 Записывает в mode_ значение mode
161 Вызывает set_unbuffered_read()
162 Возвращает this
```

<a id="sym-1705971"></a>

## boost::nowide::basic_filebuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 165 · function

```
detail::enable_if_path_t<Path,basic_filebuf * > boost::nowide::basic_filebuf::open(const Path & file_name,std::ios_base::openmode mode)
```

AST · строки 165–168

```
167 Возвращает open(file_name.c_str(), mode)
```

<a id="sym-1705972"></a>

## boost::nowide::basic_filebuf::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 172 · function

```
basic_filebuf * boost::nowide::basic_filebuf::close()
```

AST · строки 172–190

```
174 Если (!is_open())
175   Возвращает nullptr
176 Объявляет — bool res = sync() == 0;
177 Если (std::fclose(file_) != 0)
178   Записывает в res значение false
179 Записывает в file_ значение nullptr
180 Записывает в mode_ значение std::ios_base::openmode(0)
181 Если (owns_buffer_)
183   Операция — delete[] buffer_
184   Записывает в buffer_ значение nullptr
185   Записывает в owns_buffer_ значение false
187 Вызывает setg(nullptr, nullptr, nullptr)
188 Вызывает setp(nullptr, nullptr)
189 Возвращает res ? this : nullptr
```

<a id="sym-1705973"></a>

## boost::nowide::basic_filebuf::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 194 · function

```
bool boost::nowide::basic_filebuf::is_open() const
```

Результат определяет оператор != для левого операнда file_ и правого операнда nullptr.

AST · строки 194–197

```
196 Возвращает file_ != nullptr
```

<a id="sym-1705974"></a>

## boost::nowide::basic_filebuf::setbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 200 · function

```
std::streambuf * boost::nowide::basic_filebuf::setbuf(char * s,std::streamsize n)
```

AST · строки 200–216

```
202 Вызывает assert(n >= 0)
205 Вызывает setg(nullptr, nullptr, nullptr)
206 Вызывает setp(nullptr, nullptr)
207 Если (owns_buffer_)
209   Операция — delete[] buffer_
210   Записывает в owns_buffer_ значение false
212 Записывает в buffer_ значение s
213 Записывает в buffer_size_ значение (n >= 0) ? static_cast<size_t>(n) : 0
214 Вызывает set_unbuffered_read()
215 Возвращает this
```

<a id="sym-1705975"></a>

## boost::nowide::basic_filebuf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 218 · function

```
int boost::nowide::basic_filebuf::sync()
```

AST · строки 218–235

```
220 Если (!file_)
221   Возвращает 0
222 Объявляет — bool result;
223 Если (pptr())
228   Объявляет — const bool has_prev_write = pptr() != buffer_;
229   Записывает в result значение overflow() != EOF
230   Если (has_prev_write && std::fflush(file_) != 0)
231     Записывает в result значение false
232 Иначе
233   Записывает в result значение stop_reading()
234 Возвращает result ? 0 : -1
```

<a id="sym-1705976"></a>

## boost::nowide::basic_filebuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 237 · function

```
int boost::nowide::basic_filebuf::overflow(int c=EOF)
```

AST · строки 237–275

```
239 Если (!(mode_ & (std::ios_base::out | std::ios_base::app)))
240   Возвращает EOF
242 Если (!stop_reading())
243   Возвращает EOF
245 Объявляет — size_t n = pptr() - pbase();
246 Если (n > 0)
248   Если (std::fwrite(pbase(), 1, n, file_) != n)
249     Возвращает EOF
250   Вызывает assert(buffer_)
251   Вызывает setp(buffer_, buffer_ + buffer_size_)
252   Если (c != EOF)
254     Записывает в *buffer_ значение Traits::to_char_type(c)
255     Вызывает pbump(1)
257 Иначе
257   Если (c != EOF)
259     Если (buffer_size_ > 0)
261       Вызывает make_buffer()
262       Вызывает setp(buffer_, buffer_ + buffer_size_)
263       Записывает в *buffer_ значение Traits::to_char_type(c)
264       Вызывает pbump(1)
265     Иначе
265       Если (std::fputc(c, file_) == EOF)
267         Возвращает EOF
268       Иначе
268         Если (!pptr())
271           Вызывает setp(last_char_, last_char_)
274 Возвращает Traits::not_eof(c)
```

<a id="sym-1705977"></a>

## boost::nowide::basic_filebuf::xsputn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 277 · function

```
std::streamsize boost::nowide::basic_filebuf::xsputn(const char * s,std::streamsize n)
```

AST · строки 277–301

```
280 Если (n <= static_cast<std::streamsize>(buffer_size_))
281   Возвращает std::basic_streambuf<char>::xsputn(s, n)
282 Если (!(mode_ & (std::ios_base::out | std::ios_base::app)) || !stop_reading())
283   Возвращает 0
285 Вызывает assert(n >= 0)
287 Объявляет — const char* const base = pbase();
288 Объявляет — const size_t num_buffered = pptr() - base;
289 Если (num_buffered != 0)
291   Объявляет — const auto num_written = std::fwrite(base, 1, num_buffered, file_);
292   Вызывает setp(const_cast<char*>(base + num_written), epptr())
293   Если (num_written != num_buffered)
294     Возвращает 0
297 Объявляет — const auto num_written = std::fwrite(s, 1, static_cast<size_t>(n), file_);
298 Если (num_written > 0u && base != last_char_)
299   Вызывает setp(last_char_, last_char_)
300 Возвращает num_written
```

<a id="sym-1705978"></a>

## boost::nowide::basic_filebuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 303 · function

```
int boost::nowide::basic_filebuf::underflow()
```

AST · строки 303–323

```
305 Если (!(mode_ & std::ios_base::in) || !stop_writing())
306   Возвращает EOF
307 Если (unbuffered_read_)
309   Объявляет — const int c = std::fgetc(file_);
310   Если (c == EOF)
311     Возвращает EOF
312   Записывает в last_char_[0] значение Traits::to_char_type(c)
313   Вызывает setg(last_char_, last_char_, last_char_ + 1)
314 Иначе
316   Вызывает make_buffer()
317   Объявляет — const size_t n = std::fread(buffer_, 1, buffer_size_, file_);
318   Вызывает setg(buffer_, buffer_, buffer_ + n)
319   Если (n == 0)
320     Возвращает EOF
322 Возвращает Traits::to_int_type(*gptr())
```

<a id="sym-1705979"></a>

## boost::nowide::basic_filebuf::xsgetn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 325 · function

```
std::streamsize boost::nowide::basic_filebuf::xsgetn(char * s,std::streamsize n)
```

AST · строки 325–356

```
328 Если (n <= static_cast<std::streamsize>(unbuffered_read_ ? 1u : buffer_size_))
329   Возвращает std::basic_streambuf<char>::xsgetn(s, n)
330 Если (!(mode_ & std::ios_base::in) || !stop_writing())
331   Возвращает 0
332 Вызывает assert(n >= 0)
333 Объявляет — std::streamsize num_copied = 0;
335 Объявляет — const auto num_buffered = egptr() - gptr();
336 Если (num_buffered != 0)
338   Объявляет — const auto num_read = num_buffered > n ? n : num_buffered;
339   Вызывает traits_type::copy(s, gptr(), static_cast<size_t>(num_read))
340   Обновляет s операцией += с num_read
341   Обновляет n операцией -= с num_read
342   Записывает в num_copied значение num_read
343   Вызывает setg(eback(), gptr() + num_read, egptr())
346 Цикл с условием — while(n > 0)
348   Объявляет — const auto num_read = std::fread(s, 1, static_cast<size_t>(n), file_);
349   Если (num_read == 0)
350     Выходит из ближайшего цикла или switch — break;
351   Обновляет s операцией += с num_read
352   Обновляет n операцией -= с num_read
353   Обновляет num_copied операцией += с num_read
355 Возвращает num_copied
```

<a id="sym-1705980"></a>

## boost::nowide::basic_filebuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 358 · function

```
int boost::nowide::basic_filebuf::pbackfail(int c=EOF)
```

AST · строки 358–371

```
362 Если (gptr() > eback())
363   Вызывает gbump(-1)
364 Иначе
365   Возвращает EOF
368 Если (c != EOF && *gptr() != Traits::to_char_type(c))
369   Записывает в *gptr() значение Traits::to_char_type(c)
370 Возвращает Traits::not_eof(c)
```

<a id="sym-1705981"></a>

## boost::nowide::basic_filebuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 373 · function

```
std::streampos boost::nowide::basic_filebuf::seekoff(std::streamoff off,std::ios_base::seekdir seekdir,std::ios_base::openmode=std::ios_base::in|std::ios_base::out)
```

AST · строки 373–396

```
377 Если (!file_)
378   Возвращает EOF
383 Если (sync() != 0)
384   Возвращает EOF
385 Объявляет — int whence;
386 Выбор ветви — switch(seekdir)
388   Ветка std::ios_base::beg
388     Записывает в whence значение SEEK_SET
388     Выходит из ближайшего цикла или switch — break;
389   Ветка std::ios_base::cur
389     Записывает в whence значение SEEK_CUR
389     Выходит из ближайшего цикла или switch — break;
390   Ветка std::ios_base::end
390     Записывает в whence значение SEEK_END
390     Выходит из ближайшего цикла или switch — break;
391   Ветка default
391     Вызывает assert(false)
391     Возвращает EOF
393 Если (detail::fseek(file_, off, whence) != 0)
394   Возвращает EOF
395 Возвращает detail::ftell(file_)
```

<a id="sym-1705982"></a>

## boost::nowide::basic_filebuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 397 · function

```
std::streampos boost::nowide::basic_filebuf::seekpos(std::streampos pos,std::ios_base::openmode m=std::ios_base::in|std::ios_base::out)
```

Возвращает результат seekoff с аргументами pos, std::ios_base::beg, m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–402

```
401 Возвращает seekoff(pos, std::ios_base::beg, m)
```

<a id="sym-1705983"></a>

## boost::nowide::basic_filebuf::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 403 · function

```
void boost::nowide::basic_filebuf::imbue(const std::locale & loc)
```

Передаёт управление validate_cvt с аргументами loc. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает validate_cvt(loc)
```

<a id="sym-1705984"></a>

## boost::nowide::basic_filebuf::make_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 409 · function

```
void boost::nowide::basic_filebuf::make_buffer()
```

AST · строки 409–418

```
411 Если (buffer_)
412   Завершает вызов без значения
413 Если (buffer_size_ > 0)
415   Записывает в buffer_ значение new char[buffer_size_]
416   Записывает в owns_buffer_ значение true
```

<a id="sym-1705985"></a>

## boost::nowide::basic_filebuf::set_unbuffered_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 420 · function

```
void boost::nowide::basic_filebuf::set_unbuffered_read()
```

AST · строки 420–427

```
426 Записывает в unbuffered_read_ значение !(mode_ & std::ios_base::binary) || buffer_size_ == 0u
```

<a id="sym-1705986"></a>

## boost::nowide::basic_filebuf::validate_cvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 429 · function

```
void boost::nowide::basic_filebuf::validate_cvt(const std::locale & loc)
```

AST · строки 429–433

```
431 Если (!std::use_facet<std::codecvt<char, char, std::mbstate_t>>(loc).always_noconv())
432   Выбрасывает исключение — throw std::runtime_error("Converting codecvts are not supported");
```

<a id="sym-1705987"></a>

## boost::nowide::basic_filebuf::stop_reading

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 437 · function

```
bool boost::nowide::basic_filebuf::stop_reading()
```

AST · строки 437–456

```
439 Если (!gptr())
440   Возвращает true
441 Объявляет — const auto off = gptr() - egptr();
442 Вызывает setg(nullptr, nullptr, nullptr)
443 Если (!off)
444   Возвращает true
445 Ветка препроцессора — #if defined(__clang__)
446   Операция — #pragma clang diagnostic push
447   Операция — #pragma clang diagnostic ignored "-Wtautological-constant-out-of-range-compare"
450 Если (off < std::numeric_limits<std::streamoff>::min())
451   Возвращает false
452 Ветка препроцессора — #if defined(__clang__)
453   Операция — #pragma clang diagnostic pop
455 Возвращает detail::fseek(file_, static_cast<std::streamoff>(off), SEEK_CUR) == 0
```

<a id="sym-1705988"></a>

## boost::nowide::basic_filebuf::stop_writing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 460 · function

```
bool boost::nowide::basic_filebuf::stop_writing()
```

AST · строки 460–471

```
462 Если (pptr())
464   Объявляет — const char* const base = pbase();
465   Объявляет — const size_t n = pptr() - base;
466   Вызывает setp(nullptr, nullptr)
467   Если (n && std::fwrite(base, 1, n, file_) != n)
468     Возвращает false
470 Возвращает true
```

<a id="sym-1705989"></a>

## boost::nowide::basic_filebuf::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 473 · function

```
const wchar_t * boost::nowide::basic_filebuf::get_mode(std::ios_base::openmode mode)
```

AST · строки 473–518

```
481 Если (mode == (std::ios_base::out))
482   Возвращает L"w"
483 Если (mode == (std::ios_base::out | std::ios_base::app))
484   Возвращает L"a"
485 Если (mode == (std::ios_base::app))
486   Возвращает L"a"
487 Если (mode == (std::ios_base::out | std::ios_base::trunc))
488   Возвращает L"w"
489 Если (mode == (std::ios_base::in))
490   Возвращает L"r"
491 Если (mode == (std::ios_base::in | std::ios_base::out))
492   Возвращает L"r+"
493 Если (mode == (std::ios_base::in | std::ios_base::out | std::ios_base::trunc))
494   Возвращает L"w+"
495 Если (mode == (std::ios_base::in | std::ios_base::out | std::ios_base::app))
496   Возвращает L"a+"
497 Если (mode == (std::ios_base::in | std::ios_base::app))
498   Возвращает L"a+"
499 Если (mode == (std::ios_base::binary | std::ios_base::out))
500   Возвращает L"wb"
501 Если (mode == (std::ios_base::binary | std::ios_base::out | std::ios_base::app))
502   Возвращает L"ab"
503 Если (mode == (std::ios_base::binary | std::ios_base::app))
504   Возвращает L"ab"
505 Если (mode == (std::ios_base::binary | std::ios_base::out | std::ios_base::trunc))
506   Возвращает L"wb"
507 Если (mode == (std::ios_base::binary | std::ios_base::in))
508   Возвращает L"rb"
509 Если (mode == (std::ios_base::binary | std::ios_base::in | std::ios_base::out))
510   Возвращает L"r+b"
511 Если (mode == (std::ios_base::binary | std::ios_base::in | std::ios_base::out | std::ios_base::trunc))
512   Возвращает L"w+b"
513 Если (mode == (std::ios_base::binary | std::ios_base::in | std::ios_base::out | std::ios_base::app))
514   Возвращает L"a+b"
515 Если (mode == (std::ios_base::binary | std::ios_base::in | std::ios_base::app))
516   Возвращает L"a+b"
517 Возвращает nullptr
```

<a id="sym-1705990"></a>

## boost::nowide::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filebuf.hpp, строка 536 · function

```
void boost::nowide::swap(basic_filebuf<CharType,Traits> & lhs,basic_filebuf<CharType,Traits> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает lhs.swap(rhs)
```

<a id="sym-1705991"></a>

## boost::nowide::nowide_filesystem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/filesystem.hpp, строка 20 · function

```
std::locale boost::nowide::nowide_filesystem()
```

AST · строки 20–24

```
22 Объявляет — std::locale tmp = std::locale(std::locale(), new boost::nowide::utf8_codecvt<wchar_t>());
23 Возвращает boost::filesystem::path::imbue(tmp)
```

<a id="sym-1705992"></a>

## boost::nowide::detail::StreamTypeIn::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 24 · function

```
std::ios_base::openmode boost::nowide::detail::StreamTypeIn::mode()
```

AST · строки 24–24

```
24 Возвращает std::ios_base::in
```

<a id="sym-1705993"></a>

## boost::nowide::detail::StreamTypeIn::mode_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 25 · function

```
std::ios_base::openmode boost::nowide::detail::StreamTypeIn::mode_modifier()
```

Возвращает результат mode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает mode()
```

<a id="sym-1705994"></a>

## boost::nowide::detail::StreamTypeOut::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 33 · function

```
std::ios_base::openmode boost::nowide::detail::StreamTypeOut::mode()
```

AST · строки 33–33

```
33 Возвращает std::ios_base::out
```

<a id="sym-1705995"></a>

## boost::nowide::detail::StreamTypeOut::mode_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 34 · function

```
std::ios_base::openmode boost::nowide::detail::StreamTypeOut::mode_modifier()
```

Возвращает результат mode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает mode()
```

<a id="sym-1705996"></a>

## boost::nowide::detail::StreamTypeInOut::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 42 · function

```
std::ios_base::openmode boost::nowide::detail::StreamTypeInOut::mode()
```

AST · строки 42–42

```
42 Возвращает std::ios_base::in | std::ios_base::out
```

<a id="sym-1705997"></a>

## boost::nowide::detail::StreamTypeInOut::mode_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 43 · function

```
std::ios_base::openmode boost::nowide::detail::StreamTypeInOut::mode_modifier()
```

Возвращает результат std::ios_base::openmode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает std::ios_base::openmode()
```

<a id="sym-1705998"></a>

## boost::nowide::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 77 · function

```
boost::nowide::basic_ifstream::basic_ifstream()
```

AST · строки 77–78

```
78 Пустое тело функции.
```

<a id="sym-1705999"></a>

## boost::nowide::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 80 · function

```
boost::nowide::basic_ifstream::basic_ifstream(const char * file_name,std::ios_base::openmode mode=std::ios_base::in)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает open(file_name, mode)
```

<a id="sym-1706000"></a>

## boost::nowide::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 85 · function

```
boost::nowide::basic_ifstream::basic_ifstream(const wchar_t * file_name,std::ios_base::openmode mode=std::ios_base::in)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает open(file_name, mode)
```

