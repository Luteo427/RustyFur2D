# Записи 1706001–1707000

[По модулям](README.md) · [Предыдущий том](symbols-1706.md) · [Следующий том](symbols-1708.md)

<a id="sym-1706001"></a>

## boost::nowide::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 91 · function

```
boost::nowide::basic_ifstream::basic_ifstream(const std::string & file_name,std::ios_base::openmode mode=std::ios_base::in)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает open(file_name, mode)
```

<a id="sym-1706002"></a>

## boost::nowide::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 97 · function

```
boost::nowide::basic_ifstream::basic_ifstream(const Path & file_name,detail::enable_if_path_t<Path,std::ios_base::openmode> mode=std::ios_base::in)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 97–101

```
100 Вызывает open(file_name, mode)
```

<a id="sym-1706003"></a>

## boost::nowide::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 107 · prototype

```
boost::nowide::basic_ifstream::basic_ifstream(const basic_ifstream &)
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1706004"></a>

## boost::nowide::basic_ifstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 108 · prototype

```
basic_ifstream & boost::nowide::basic_ifstream::operator =(const basic_ifstream &)
```

Явное объявление · строки 108–108

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1706005"></a>

## boost::nowide::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 109 · function

```
boost::nowide::basic_ifstream::basic_ifstream(basic_ifstream && other)
```

AST · строки 109–110

```
109 Инициализирует — : fstream_impl(std::move(other))
110 Пустое тело функции.
```

<a id="sym-1706006"></a>

## boost::nowide::basic_ifstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 111 · function

```
basic_ifstream & boost::nowide::basic_ifstream::operator =(basic_ifstream && rhs)
```

Границы Ctags · строки 111–115

```
113 Вызывает fstream_impl::operator=(std::move(rhs))
114 Возвращает *this
```

<a id="sym-1706007"></a>

## boost::nowide::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 128 · function

```
boost::nowide::basic_ofstream::basic_ofstream()
```

AST · строки 128–129

```
129 Пустое тело функции.
```

<a id="sym-1706008"></a>

## boost::nowide::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 130 · function

```
boost::nowide::basic_ofstream::basic_ofstream(const char * file_name,std::ios_base::openmode mode=std::ios_base::out)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает open(file_name, mode)
```

<a id="sym-1706009"></a>

## boost::nowide::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 135 · function

```
boost::nowide::basic_ofstream::basic_ofstream(const wchar_t * file_name,std::ios_base::openmode mode=std::ios_base::out)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает open(file_name, mode)
```

<a id="sym-1706010"></a>

## boost::nowide::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 140 · function

```
boost::nowide::basic_ofstream::basic_ofstream(const std::string & file_name,std::ios_base::openmode mode=std::ios_base::out)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает open(file_name, mode)
```

<a id="sym-1706011"></a>

## boost::nowide::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 145 · function

```
boost::nowide::basic_ofstream::basic_ofstream(const Path & file_name,detail::enable_if_path_t<Path,std::ios_base::openmode> mode=std::ios_base::out)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 145–149

```
148 Вызывает open(file_name, mode)
```

<a id="sym-1706012"></a>

## boost::nowide::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 156 · prototype

```
boost::nowide::basic_ofstream::basic_ofstream(const basic_ofstream &)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1706013"></a>

## boost::nowide::basic_ofstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 157 · prototype

```
basic_ofstream & boost::nowide::basic_ofstream::operator =(const basic_ofstream &)
```

Явное объявление · строки 157–157

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1706014"></a>

## boost::nowide::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 158 · function

```
boost::nowide::basic_ofstream::basic_ofstream(basic_ofstream && other)
```

AST · строки 158–159

```
158 Инициализирует — : fstream_impl(std::move(other))
159 Пустое тело функции.
```

<a id="sym-1706015"></a>

## boost::nowide::basic_ofstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 160 · function

```
basic_ofstream & boost::nowide::basic_ofstream::operator =(basic_ofstream && rhs)
```

Границы Ctags · строки 160–164

```
162 Вызывает fstream_impl::operator=(std::move(rhs))
163 Возвращает *this
```

<a id="sym-1706016"></a>

## boost::nowide::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 181 · function

```
boost::nowide::basic_fstream::basic_fstream()
```

AST · строки 181–182

```
182 Пустое тело функции.
```

<a id="sym-1706017"></a>

## boost::nowide::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 183 · function

```
boost::nowide::basic_fstream::basic_fstream(const char * file_name,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 183–187

```
186 Вызывает open(file_name, mode)
```

<a id="sym-1706018"></a>

## boost::nowide::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 189 · function

```
boost::nowide::basic_fstream::basic_fstream(const wchar_t * file_name,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 189–193

```
192 Вызывает open(file_name, mode)
```

<a id="sym-1706019"></a>

## boost::nowide::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 195 · function

```
boost::nowide::basic_fstream::basic_fstream(const std::string & file_name,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 195–199

```
198 Вызывает open(file_name, mode)
```

<a id="sym-1706020"></a>

## boost::nowide::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 201 · function

```
boost::nowide::basic_fstream::basic_fstream(const Path & file_name,detail::enable_if_path_t<Path,std::ios_base::openmode> mode=std::ios_base::in|std::ios_base::out)
```

Передаёт управление open с аргументами file_name, mode. Сам вызов записан как отдельная инструкция.

AST · строки 201–206

```
205 Вызывает open(file_name, mode)
```

<a id="sym-1706021"></a>

## boost::nowide::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 213 · prototype

```
boost::nowide::basic_fstream::basic_fstream(const basic_fstream &)
```

Явное объявление · строки 213–213

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1706022"></a>

## boost::nowide::basic_fstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 214 · prototype

```
basic_fstream & boost::nowide::basic_fstream::operator =(const basic_fstream &)
```

Явное объявление · строки 214–214

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1706023"></a>

## boost::nowide::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 215 · function

```
boost::nowide::basic_fstream::basic_fstream(basic_fstream && other)
```

AST · строки 215–216

```
215 Инициализирует — : fstream_impl(std::move(other))
216 Пустое тело функции.
```

<a id="sym-1706024"></a>

## boost::nowide::basic_fstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 217 · function

```
basic_fstream & boost::nowide::basic_fstream::operator =(basic_fstream && rhs)
```

Границы Ctags · строки 217–221

```
219 Вызывает fstream_impl::operator=(std::move(rhs))
220 Возвращает *this
```

<a id="sym-1706025"></a>

## boost::nowide::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 225 · function

```
void boost::nowide::swap(basic_ifstream<CharType,Traits> & lhs,basic_ifstream<CharType,Traits> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает lhs.swap(rhs)
```

<a id="sym-1706026"></a>

## boost::nowide::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 230 · function

```
void boost::nowide::swap(basic_ofstream<CharType,Traits> & lhs,basic_ofstream<CharType,Traits> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает lhs.swap(rhs)
```

<a id="sym-1706027"></a>

## boost::nowide::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 235 · function

```
void boost::nowide::swap(basic_fstream<CharType,Traits> & lhs,basic_fstream<CharType,Traits> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает lhs.swap(rhs)
```

<a id="sym-1706028"></a>

## boost::nowide::detail::fstream_impl::fstream_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 284 · function

```
boost::nowide::detail::fstream_impl::fstream_impl()
```

AST · строки 284–285

```
284 Инициализирует — : stream_base(&buf_)
285 Пустое тело функции.
```

<a id="sym-1706029"></a>

## boost::nowide::detail::fstream_impl::fstream_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 286 · prototype

```
boost::nowide::detail::fstream_impl::fstream_impl(const fstream_impl &)
```

Явное объявление · строки 286–286

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1706030"></a>

## boost::nowide::detail::fstream_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 287 · prototype

```
fstream_impl & boost::nowide::detail::fstream_impl::operator =(const fstream_impl &)
```

Явное объявление · строки 287–287

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1706031"></a>

## boost::nowide::detail::fstream_impl::fstream_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 290 · function

```
boost::nowide::detail::fstream_impl::fstream_impl(fstream_impl && other)
```

AST · строки 290–294

```
290 Инициализирует — : base_buf_holder(std::move(other)), stream_base(std::move(other))
293 Вызывает this->set_rdbuf(rdbuf())
```

<a id="sym-1706032"></a>

## boost::nowide::detail::fstream_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 295 · function

```
fstream_impl & boost::nowide::detail::fstream_impl::operator =(fstream_impl && rhs)
```

Границы Ctags · строки 295–300

```
297 Вызывает base_buf_holder::operator=(std::move(rhs))
298 Вызывает stream_base::operator=(std::move(rhs))
299 Возвращает *this
```

<a id="sym-1706033"></a>

## boost::nowide::detail::fstream_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 301 · function

```
void boost::nowide::detail::fstream_impl::swap(fstream_impl & other)
```

AST · строки 301–305

```
303 Вызывает stream_base::swap(other)
304 Вызывает rdbuf()->swap(*other.rdbuf())
```

<a id="sym-1706034"></a>

## boost::nowide::detail::fstream_impl::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 307 · function

```
void boost::nowide::detail::fstream_impl::open(const std::string & file_name,std::ios_base::openmode mode=T_StreamType::mode ())
```

AST · строки 307–310

```
309 Вызывает open(file_name.c_str(), mode)
```

<a id="sym-1706035"></a>

## boost::nowide::detail::fstream_impl::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 312 · function

```
detail::enable_if_path_t<Path,void> boost::nowide::detail::fstream_impl::open(const Path & file_name,std::ios_base::openmode mode=T_StreamType::mode ())
```

AST · строки 312–316

```
315 Вызывает open(file_name.c_str(), mode)
```

<a id="sym-1706036"></a>

## boost::nowide::detail::fstream_impl::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 317 · function

```
void boost::nowide::detail::fstream_impl::open(const char * file_name,std::ios_base::openmode mode=T_StreamType::mode ())
```

AST · строки 317–323

```
319 Если (!rdbuf()->open(file_name, mode | T_StreamType::mode_modifier()))
320   Вызывает setstate(std::ios_base::failbit)
321 Иначе
322   Вызывает clear()
```

<a id="sym-1706037"></a>

## boost::nowide::detail::fstream_impl::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 325 · function

```
void boost::nowide::detail::fstream_impl::open(const wchar_t * file_name,std::ios_base::openmode mode=T_StreamType::mode ())
```

AST · строки 325–331

```
327 Если (!rdbuf()->open(file_name, mode | T_StreamType::mode_modifier()))
328   Вызывает setstate(std::ios_base::failbit)
329 Иначе
330   Вызывает clear()
```

<a id="sym-1706038"></a>

## boost::nowide::detail::fstream_impl::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 333 · function

```
bool boost::nowide::detail::fstream_impl::is_open()
```

AST · строки 333–336

```
335 Возвращает rdbuf()->is_open()
```

<a id="sym-1706039"></a>

## boost::nowide::detail::fstream_impl::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 337 · function

```
bool boost::nowide::detail::fstream_impl::is_open() const
```

AST · строки 337–340

```
339 Возвращает rdbuf()->is_open()
```

<a id="sym-1706040"></a>

## boost::nowide::detail::fstream_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 341 · function

```
void boost::nowide::detail::fstream_impl::close()
```

AST · строки 341–345

```
343 Если (!rdbuf()->close())
344   Вызывает setstate(std::ios_base::failbit)
```

<a id="sym-1706041"></a>

## boost::nowide::detail::fstream_impl::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/fstream.hpp, строка 347 · function

```
internal_buffer_type * boost::nowide::detail::fstream_impl::rdbuf() const
```

AST · строки 347–350

```
349 Возвращает const_cast<internal_buffer_type*>(&buf_)
```

<a id="sym-1706042"></a>

## boost::nowide::quoted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/quoted.hpp, строка 48 · function

```
unspecified_type boost::nowide::quoted(Path & path)
```

AST · строки 48–51

```
50 Возвращает {path}
```

<a id="sym-1706043"></a>

## boost::nowide::quoted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/quoted.hpp, строка 56 · function

```
detail::enable_if_path_t<detail::remove_cvref_t<Path>,detail::quoted<const Path &>> boost::nowide::quoted(const Path & path)
```

AST · строки 56–59

```
58 Возвращает {path}
```

<a id="sym-1706044"></a>

## boost::nowide::detail::maybe_convert_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/quoted.hpp, строка 65 · function

```
std::basic_string<CharOut> boost::nowide::detail::maybe_convert_string(const std::basic_string<CharIn> & s)
```

AST · строки 65–68

```
67 Возвращает utf::convert_string<CharOut>(s)
```

<a id="sym-1706045"></a>

## boost::nowide::detail::maybe_convert_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/quoted.hpp, строка 70 · function

```
const std::basic_string<Char> & boost::nowide::detail::maybe_convert_string(const std::basic_string<Char> & s)
```

Границы Ctags · строки 70–73

```
72 Возвращает s
```

<a id="sym-1706046"></a>

## boost::nowide::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/quoted.hpp, строка 84 · function

```
std::basic_ostream<CharType> & boost::nowide::detail::operator <<(std::basic_ostream<CharType> & out,const quoted & path)
```

AST · строки 84–87

```
86 Возвращает out << std::quoted(maybe_convert_string<CharType>(path.value.native()))
```

<a id="sym-1706047"></a>

## boost::nowide::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/quoted.hpp, строка 90 · function

```
std::basic_istream<CharType> & boost::nowide::detail::operator >>(std::basic_istream<CharType> & in,const quoted & path)
```

AST · строки 90–97

```
92 Объявляет — std::basic_string<CharType> value;
93 Операция — using PlainPath = remove_cvref_t<Path>;
94 Если (in >> std::quoted(value))
95   Записывает в path.value значение PlainPath(maybe_convert_string<typename PlainPath::value_type>(value))
96 Возвращает in
```

<a id="sym-1706048"></a>

## boost::nowide::basic_stackstring::basic_stackstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 42 · function

```
boost::nowide::basic_stackstring::basic_stackstring()
```

AST · строки 42–45

```
44 Записывает в buffer_[0] значение 0
```

<a id="sym-1706049"></a>

## boost::nowide::basic_stackstring::basic_stackstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 48 · function

```
boost::nowide::basic_stackstring::basic_stackstring(const input_char * input)
```

Передаёт управление convert с аргументами input. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает convert(input)
```

<a id="sym-1706050"></a>

## boost::nowide::basic_stackstring::basic_stackstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 54 · function

```
boost::nowide::basic_stackstring::basic_stackstring(const input_char * begin,const input_char * end)
```

Передаёт управление convert с аргументами begin, end. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает convert(begin, end)
```

<a id="sym-1706051"></a>

## boost::nowide::basic_stackstring::basic_stackstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 59 · function

```
boost::nowide::basic_stackstring::basic_stackstring(const basic_stackstring & other)
```

AST · строки 59–62

```
61 Записывает в *this значение other
```

<a id="sym-1706052"></a>

## boost::nowide::basic_stackstring::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 64 · function

```
basic_stackstring & boost::nowide::basic_stackstring::operator =(const basic_stackstring & other)
```

Границы Ctags · строки 64–82

```
66 Если (this != &other)
68   Вызывает clear()
69   Объявляет — const size_t len = other.length();
70   Если (other.uses_stack_memory())
71     Записывает в data_ значение buffer_
72   Иначе
72     Если (other.data_)
73       Записывает в data_ значение new output_char[len + 1]
74     Иначе
76       Записывает в data_ значение nullptr
77       Возвращает *this
79   Вызывает std::memcpy(data_, other.data_, sizeof(output_char) * (len + 1))
81 Возвращает *this
```

<a id="sym-1706053"></a>

## boost::nowide::basic_stackstring::~basic_stackstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 84 · function

```
boost::nowide::basic_stackstring::~basic_stackstring()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает clear()
```

<a id="sym-1706054"></a>

## boost::nowide::basic_stackstring::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 91 · function

```
output_char * boost::nowide::basic_stackstring::convert(const input_char * input)
```

AST · строки 91–97

```
93 Если (input)
94   Возвращает convert(input, input + utf::strlen(input))
95 Вызывает clear()
96 Возвращает get()
```

<a id="sym-1706055"></a>

## boost::nowide::basic_stackstring::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 100 · function

```
output_char * boost::nowide::basic_stackstring::convert(const input_char * begin,const input_char * end)
```

AST · строки 100–124

```
102 Вызывает clear()
104 Если (begin)
106   Объявляет — const size_t input_len = end - begin;
108   Объявляет — const size_t min_output_size = input_len + 1;
110   Если (min_output_size <= buffer_size && utf::convert_buffer(buffer_, buffer_size, begin, end))
111     Записывает в data_ значение buffer_
112   Иначе
116     Объявляет — const size_t max_output_size = input_len * utf::utf_traits<output_char>::max_width + 1;
117     Записывает в data_ значение new output_char[max_output_size]
118     Объявляет — const bool success = utf::convert_buffer(data_, max_output_size, begin, end) == data_;
119     Вызывает assert(success)
120     Операция — (void)success
123 Возвращает get()
```

<a id="sym-1706056"></a>

## boost::nowide::basic_stackstring::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 126 · function

```
output_char * boost::nowide::basic_stackstring::get()
```

AST · строки 126–129

```
128 Возвращает data_
```

<a id="sym-1706057"></a>

## boost::nowide::basic_stackstring::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 131 · function

```
const output_char * boost::nowide::basic_stackstring::get() const
```

AST · строки 131–134

```
133 Возвращает data_
```

<a id="sym-1706058"></a>

## boost::nowide::basic_stackstring::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 136 · function

```
void boost::nowide::basic_stackstring::clear()
```

AST · строки 136–141

```
138 Если (!uses_stack_memory())
139   Операция — delete[] data_
140 Записывает в data_ значение nullptr
```

<a id="sym-1706059"></a>

## boost::nowide::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 143 · function

```
void boost::nowide::swap(basic_stackstring & lhs,basic_stackstring & rhs)
```

AST · строки 143–166

```
145 Если (lhs.uses_stack_memory())
147   Если (rhs.uses_stack_memory())
149     Цикл — for(size_t i = 0; i < buffer_size; i++)
150       Вызывает std::swap(lhs.buffer_[i], rhs.buffer_[i])
151   Иначе
153     Записывает в lhs.data_ значение rhs.data_
154     Записывает в rhs.data_ значение rhs.buffer_
155     Цикл — for(size_t i = 0; i < buffer_size; i++)
156       Записывает в rhs.buffer_[i] значение lhs.buffer_[i]
158 Иначе
158   Если (rhs.uses_stack_memory())
160     Записывает в rhs.data_ значение lhs.data_
161     Записывает в lhs.data_ значение lhs.buffer_
162     Цикл — for(size_t i = 0; i < buffer_size; i++)
163       Записывает в lhs.buffer_[i] значение rhs.buffer_[i]
164   Иначе
165     Вызывает std::swap(lhs.data_, rhs.data_)
```

<a id="sym-1706060"></a>

## boost::nowide::basic_stackstring::uses_stack_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 170 · function

```
bool boost::nowide::basic_stackstring::uses_stack_memory() const
```

Результат определяет оператор == для левого операнда data_ и правого операнда buffer_.

AST · строки 170–173

```
172 Возвращает data_ == buffer_
```

<a id="sym-1706061"></a>

## boost::nowide::basic_stackstring::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/stackstring.hpp, строка 176 · function

```
size_t boost::nowide::basic_stackstring::length() const
```

AST · строки 176–184

```
178 Если (!data_)
179   Возвращает 0
180 Объявляет — size_t len = 0;
181 Цикл с условием — while(data_[len])
182   Операция — len++
183 Возвращает len
```

<a id="sym-1706062"></a>

## boost::nowide::utf::strlen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/convert.hpp, строка 25 · function

```
size_t boost::nowide::utf::strlen(const Char * s)
```

AST · строки 25–31

```
27 Объявляет — const Char* end = s;
28 Цикл с условием — while(*end)
29   Операция — end++
30 Возвращает end - s
```

<a id="sym-1706063"></a>

## boost::nowide::utf::convert_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/convert.hpp, строка 42 · function

```
CharOut * boost::nowide::utf::convert_buffer(CharOut * buffer,size_t buffer_size,const CharIn * source_begin,const CharIn * source_end)
```

AST · строки 42–66

```
44 Объявляет — CharOut* rv = buffer;
45 Если (buffer_size == 0)
46   Возвращает nullptr
47 Операция — buffer_size--
48 Цикл с условием — while(source_begin != source_end)
50   Объявляет — code_point c = utf_traits<CharIn>::decode(source_begin, source_end);
51   Если (c == illegal || c == incomplete)
53     Записывает в c значение BOOST_NOWIDE_REPLACEMENT_CHARACTER
55   Объявляет — size_t width = utf_traits<CharOut>::width(c);
56   Если (buffer_size < width)
58     Записывает в rv значение nullptr
59     Выходит из ближайшего цикла или switch — break;
61   Записывает в buffer значение utf_traits<CharOut>::encode(c, buffer)
62   Обновляет buffer_size операцией -= с width
64 Записывает в *buffer++ значение 0
65 Возвращает rv
```

<a id="sym-1706064"></a>

## boost::nowide::utf::convert_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/convert.hpp, строка 74 · function

```
std::basic_string<CharOut> boost::nowide::utf::convert_string(const CharIn * begin,const CharIn * end)
```

AST · строки 74–91

```
76 Объявляет — std::basic_string<CharOut> result;
77 Вызывает result.reserve(end - begin)
78 Операция — using inserter_type = std::back_insert_iterator<std::basic_string<CharOut>>;
79 Объявляет — inserter_type inserter(result);
80 Объявляет — code_point c;
81 Цикл с условием — while(begin != end)
83   Записывает в c значение utf_traits<CharIn>::decode(begin, end)
84   Если (c == illegal || c == incomplete)
86     Записывает в c значение BOOST_NOWIDE_REPLACEMENT_CHARACTER
88   Вызывает utf_traits<CharOut>::encode(c, inserter)
90 Возвращает result
```

<a id="sym-1706065"></a>

## boost::nowide::utf::convert_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/convert.hpp, строка 99 · function

```
std::basic_string<CharOut> boost::nowide::utf::convert_string(const std::basic_string<CharIn> & s)
```

AST · строки 99–102

```
101 Возвращает convert_string<CharOut>(s.data(), s.data() + s.size())
```

<a id="sym-1706066"></a>

## boost::nowide::utf::is_valid_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 42 · function

```
bool boost::nowide::utf::is_valid_codepoint(code_point v)
```

AST · строки 42–49

```
44 Если (v > 0x10FFFF)
45   Возвращает false
46 Если (0xD800 <= v && v <= 0xDFFF)
47   Возвращает false
48 Возвращает true
```

<a id="sym-1706067"></a>

## boost::nowide::utf::utf_traits::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 77 · prototype

```
code_point boost::nowide::utf::utf_traits::decode(Iterator & p,Iterator e)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706078)

Комментарий исходника

```

Read one code point from the range [p,e) and return it.

- If the sequence that was read is incomplete sequence returns \ref incomplete,
- If illegal sequence detected returns \ref illegal

Requirements

- Iterator is valid input iterator

Postconditions

- p points to the last consumed character
```

<a id="sym-1706068"></a>

## boost::nowide::utf::utf_traits::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 93 · prototype

```
int boost::nowide::utf::utf_traits::width(code_point value)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706075)

Комментарий исходника

```

The width of specific code point in the code units.

Requirement: value is a valid Unicode code point
Returns value in range [1..max_width]
```

<a id="sym-1706069"></a>

## boost::nowide::utf::utf_traits::trail_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 100 · prototype

```
int boost::nowide::utf::utf_traits::trail_length(char_type c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1707.md#sym-1706074) · [вариант 2](symbols-1707.md#sym-1706085) · [вариант 3](symbols-1707.md#sym-1706092)

Комментарий исходника

```

Get the size of the trail part of variable length encoded sequence.

Returns -1 if C is not valid lead character
```

<a id="sym-1706070"></a>

## boost::nowide::utf::utf_traits::is_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 104 · prototype

```
bool boost::nowide::utf::utf_traits::is_trail(char_type c)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706086)

Комментарий исходника

```

Returns true if c is trail code unit, always false for UTF-32
```

<a id="sym-1706071"></a>

## boost::nowide::utf::utf_traits::is_lead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 108 · prototype

```
bool boost::nowide::utf::utf_traits::is_lead(char_type c)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706087)

Комментарий исходника

```

Returns true if c is lead code unit, always true of UTF-32
```

<a id="sym-1706072"></a>

## boost::nowide::utf::utf_traits::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 121 · prototype

```
Iterator boost::nowide::utf::utf_traits::encode(code_point value,Iterator out)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706080)

Комментарий исходника

```

Convert valid Unicode code point \a value to the UTF sequence.

Requirements:

- \a value is valid code point
- \a out is an output iterator should be able to accept at least width(value) units

Returns the iterator past the last written code unit.
```

<a id="sym-1706073"></a>

## boost::nowide::utf::utf_traits::decode_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 128 · prototype

```
code_point boost::nowide::utf::utf_traits::decode_valid(Iterator & p)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706079)

Комментарий исходника

```

Decodes valid UTF sequence that is pointed by p into code point.

If the sequence is invalid or points to end the behavior is undefined
```

<a id="sym-1706074"></a>

## boost::nowide::utf::utf_traits::trail_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 141 · function

```
int boost::nowide::utf::utf_traits::trail_length(char_type ci)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_NOWIDE_UTF_HPP_INCLUDED
#ifdef BOOST_NOWIDE_DOXYGEN → #else
```

AST · строки 141–155

```
143 Объявляет — unsigned char c = ci;
144 Если (c < 128)
145   Возвращает 0
146 Если (BOOST_UNLIKELY(c < 194))
147   Возвращает -1
148 Если (c < 224)
149   Возвращает 1
150 Если (c < 240)
151   Возвращает 2
152 Если (BOOST_LIKELY(c <= 244))
153   Возвращает 3
154 Возвращает -1
```

<a id="sym-1706075"></a>

## boost::nowide::utf::utf_traits::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 159 · function

```
int boost::nowide::utf::utf_traits::width(code_point value)
```

AST · строки 159–174

```
161 Если (value <= 0x7F)
163   Возвращает 1
164 Иначе
164   Если (value <= 0x7FF)
166     Возвращает 2
167   Иначе
167     Если (BOOST_LIKELY(value <= 0xFFFF))
169       Возвращает 3
170     Иначе
172       Возвращает 4
```

<a id="sym-1706076"></a>

## boost::nowide::utf::utf_traits::is_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 176 · function

```
bool boost::nowide::utf::utf_traits::is_trail(char_type ci)
```

AST · строки 176–180

```
178 Объявляет — unsigned char c = ci;
179 Возвращает (c & 0xC0) == 0x80
```

<a id="sym-1706077"></a>

## boost::nowide::utf::utf_traits::is_lead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 182 · function

```
bool boost::nowide::utf::utf_traits::is_lead(char_type ci)
```

AST · строки 182–185

```
184 Возвращает !is_trail(ci)
```

<a id="sym-1706078"></a>

## boost::nowide::utf::utf_traits::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 188 · function

```
code_point boost::nowide::utf::utf_traits::decode(Iterator & p,Iterator e)
```

AST · строки 188–247

```
190 Если (BOOST_UNLIKELY(p == e))
191   Возвращает incomplete
193 Объявляет — unsigned char lead = *p++;
196 Объявляет — int trail_size = trail_length(lead);
198 Если (BOOST_UNLIKELY(trail_size < 0))
199   Возвращает illegal
203 Если (trail_size == 0)
204   Возвращает lead
206 Объявляет — code_point c = lead & ((1 << (6 - trail_size)) - 1);
209 Объявляет — unsigned char tmp;
210 Выбор ветви — switch(trail_size)
212   Ветка 3
213     Если (BOOST_UNLIKELY(p == e))
214       Возвращает incomplete
215     Записывает в tmp значение *p++
216     Если (!is_trail(tmp))
217       Возвращает illegal
218     Записывает в c значение (c << 6) | (tmp & 0x3F)
219     Операция — BOOST_NOWIDE_FALLTHROUGH
220   Ветка 2
221     Если (BOOST_UNLIKELY(p == e))
222       Возвращает incomplete
223     Записывает в tmp значение *p++
224     Если (!is_trail(tmp))
225       Возвращает illegal
226     Записывает в c значение (c << 6) | (tmp & 0x3F)
227     Операция — BOOST_NOWIDE_FALLTHROUGH
228   Ветка 1
229     Если (BOOST_UNLIKELY(p == e))
230       Возвращает incomplete
231     Записывает в tmp значение *p++
232     Если (!is_trail(tmp))
233       Возвращает illegal
234     Записывает в c значение (c << 6) | (tmp & 0x3F)
240 Если (BOOST_UNLIKELY(!is_valid_codepoint(c)) || BOOST_UNLIKELY(width(c) != trail_size + 1))
242   Обновляет p операцией -= с trail_size
243   Возвращает illegal
246 Возвращает c
```

<a id="sym-1706079"></a>

## boost::nowide::utf::utf_traits::decode_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 250 · function

```
code_point boost::nowide::utf::utf_traits::decode_valid(Iterator & p)
```

AST · строки 250–275

```
252 Объявляет — unsigned char lead = *p++;
253 Если (lead < 192)
254   Возвращает lead
256 Объявляет — int trail_size;
258 Если (lead < 224)
259   Записывает в trail_size значение 1
260 Иначе
260   Если (BOOST_LIKELY(lead < 240))
261     Записывает в trail_size значение 2
262   Иначе
263     Записывает в trail_size значение 3
265 Объявляет — code_point c = lead & ((1 << (6 - trail_size)) - 1);
267 Выбор ветви — switch(trail_size)
269   Ветка 3
269     Записывает в c значение (c << 6) | (static_cast<unsigned char>(*p++) & 0x3F)
269     Операция — BOOST_NOWIDE_FALLTHROUGH
270   Ветка 2
270     Записывает в c значение (c << 6) | (static_cast<unsigned char>(*p++) & 0x3F)
270     Операция — BOOST_NOWIDE_FALLTHROUGH
271   Ветка 1
271     Записывает в c значение (c << 6) | (static_cast<unsigned char>(*p++) & 0x3F)
274 Возвращает c
```

<a id="sym-1706080"></a>

## boost::nowide::utf::utf_traits::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 278 · function

```
Iterator boost::nowide::utf::utf_traits::encode(code_point value,Iterator out)
```

AST · строки 278–300

```
280 Если (value <= 0x7F)
282   Записывает в *out++ значение static_cast<char_type>(value)
283 Иначе
283   Если (value <= 0x7FF)
285     Записывает в *out++ значение static_cast<char_type>((value >> 6) | 0xC0)
286     Записывает в *out++ значение static_cast<char_type>((value & 0x3F) | 0x80)
287   Иначе
287     Если (BOOST_LIKELY(value <= 0xFFFF))
289       Записывает в *out++ значение static_cast<char_type>((value >> 12) | 0xE0)
290       Записывает в *out++ значение static_cast<char_type>(((value >> 6) & 0x3F) | 0x80)
291       Записывает в *out++ значение static_cast<char_type>((value & 0x3F) | 0x80)
292     Иначе
294       Записывает в *out++ значение static_cast<char_type>((value >> 18) | 0xF0)
295       Записывает в *out++ значение static_cast<char_type>(((value >> 12) & 0x3F) | 0x80)
296       Записывает в *out++ значение static_cast<char_type>(((value >> 6) & 0x3F) | 0x80)
297       Записывает в *out++ значение static_cast<char_type>((value & 0x3F) | 0x80)
299 Возвращает out
```

<a id="sym-1706081"></a>

## boost::nowide::utf::utf_traits::is_single_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 309 · function

```
bool boost::nowide::utf::utf_traits::is_single_codepoint(uint16_t x)
```

AST · строки 309–313

```
312 Возвращает x <= 0xD7FF || x >= 0xE000
```

<a id="sym-1706082"></a>

## boost::nowide::utf::utf_traits::is_first_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 314 · function

```
bool boost::nowide::utf::utf_traits::is_first_surrogate(uint16_t x)
```

AST · строки 314–318

```
317 Возвращает 0xD800 <= x && x <= 0xDBFF
```

<a id="sym-1706083"></a>

## boost::nowide::utf::utf_traits::is_second_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 319 · function

```
bool boost::nowide::utf::utf_traits::is_second_surrogate(uint16_t x)
```

AST · строки 319–323

```
322 Возвращает 0xDC00 <= x && x <= 0xDFFF
```

<a id="sym-1706084"></a>

## boost::nowide::utf::utf_traits::combine_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 324 · function

```
code_point boost::nowide::utf::utf_traits::combine_surrogate(uint16_t w1,uint16_t w2)
```

AST · строки 324–327

```
326 Возвращает ((code_point(w1 & 0x3FF) << 10) | (w2 & 0x3FF)) + 0x10000
```

<a id="sym-1706085"></a>

## boost::nowide::utf::utf_traits::trail_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 328 · function

```
int boost::nowide::utf::utf_traits::trail_length(char_type c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_NOWIDE_UTF_HPP_INCLUDED
#ifdef BOOST_NOWIDE_DOXYGEN → #else
```

AST · строки 328–335

```
330 Если (is_first_surrogate(c))
331   Возвращает 1
332 Если (is_second_surrogate(c))
333   Возвращает -1
334 Возвращает 0
```

<a id="sym-1706086"></a>

## boost::nowide::utf::utf_traits::is_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 337 · function

```
bool boost::nowide::utf::utf_traits::is_trail(char_type c)
```

Возвращает результат is_second_surrogate с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает is_second_surrogate(c)
```

<a id="sym-1706087"></a>

## boost::nowide::utf::utf_traits::is_lead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 342 · function

```
bool boost::nowide::utf::utf_traits::is_lead(char_type c)
```

AST · строки 342–345

```
344 Возвращает !is_second_surrogate(c)
```

<a id="sym-1706088"></a>

## boost::nowide::utf::utf_traits::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 348 · function

```
code_point boost::nowide::utf::utf_traits::decode(It & current,It last)
```

AST · строки 348–366

```
350 Если (BOOST_UNLIKELY(current == last))
351   Возвращает incomplete
352 Объявляет — uint16_t w1 = *current++;
353 Если (BOOST_LIKELY(is_single_codepoint(w1)))
355   Возвращает w1
358 Если (w1 >= 0xDC00)
359   Возвращает illegal
360 Если (current == last)
361   Возвращает incomplete
362 Объявляет — uint16_t w2 = *current++;
363 Если (!is_second_surrogate(w2))
364   Возвращает illegal
365 Возвращает combine_surrogate(w1, w2)
```

<a id="sym-1706089"></a>

## boost::nowide::utf::utf_traits::decode_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 368 · function

```
code_point boost::nowide::utf::utf_traits::decode_valid(It & current)
```

AST · строки 368–377

```
370 Объявляет — uint16_t w1 = *current++;
371 Если (BOOST_LIKELY(is_single_codepoint(w1)))
373   Возвращает w1
375 Объявляет — uint16_t w2 = *current++;
376 Возвращает combine_surrogate(w1, w2)
```

<a id="sym-1706090"></a>

## boost::nowide::utf::utf_traits::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 380 · function

```
int boost::nowide::utf::utf_traits::width(code_point u)
```

AST · строки 380–383

```
382 Возвращает u >= 0x10000 ? 2 : 1
```

<a id="sym-1706091"></a>

## boost::nowide::utf::utf_traits::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 385 · function

```
It boost::nowide::utf::utf_traits::encode(code_point u,It out)
```

AST · строки 385–397

```
387 Если (BOOST_LIKELY(u <= 0xFFFF))
389   Записывает в *out++ значение static_cast<char_type>(u)
390 Иначе
392   Обновляет u операцией -= с 0x10000
393   Записывает в *out++ значение static_cast<char_type>(0xD800 | (u >> 10))
394   Записывает в *out++ значение static_cast<char_type>(0xDC00 | (u & 0x3FF))
396 Возвращает out
```

<a id="sym-1706092"></a>

## boost::nowide::utf::utf_traits::trail_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 404 · function

```
int boost::nowide::utf::utf_traits::trail_length(char_type c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_NOWIDE_UTF_HPP_INCLUDED
#ifdef BOOST_NOWIDE_DOXYGEN → #else
```

AST · строки 404–409

```
406 Если (is_valid_codepoint(c))
407   Возвращает 0
408 Возвращает -1
```

<a id="sym-1706093"></a>

## boost::nowide::utf::utf_traits::is_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 410 · function

```
bool boost::nowide::utf::utf_traits::is_trail(char_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 410–413

```
412 Возвращает false
```

<a id="sym-1706094"></a>

## boost::nowide::utf::utf_traits::is_lead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 414 · function

```
bool boost::nowide::utf::utf_traits::is_lead(char_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 414–417

```
416 Возвращает true
```

<a id="sym-1706095"></a>

## boost::nowide::utf::utf_traits::decode_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 420 · function

```
code_point boost::nowide::utf::utf_traits::decode_valid(It & current)
```

AST · строки 420–423

```
422 Возвращает *current++
```

<a id="sym-1706096"></a>

## boost::nowide::utf::utf_traits::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 426 · function

```
code_point boost::nowide::utf::utf_traits::decode(It & current,It last)
```

AST · строки 426–434

```
428 Если (BOOST_UNLIKELY(current == last))
429   Возвращает incomplete
430 Объявляет — code_point c = *current++;
431 Если (BOOST_UNLIKELY(!is_valid_codepoint(c)))
432   Возвращает illegal
433 Возвращает c
```

<a id="sym-1706097"></a>

## boost::nowide::utf::utf_traits::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 436 · function

```
int boost::nowide::utf::utf_traits::width(code_point)
```

AST · строки 436–439

```
438 Возвращает 1
```

<a id="sym-1706098"></a>

## boost::nowide::utf::utf_traits::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf/utf.hpp, строка 441 · function

```
It boost::nowide::utf::utf_traits::encode(code_point u,It out)
```

AST · строки 441–445

```
443 Записывает в *out++ значение static_cast<char_type>(u)
444 Возвращает out
```

<a id="sym-1706099"></a>

## boost::nowide::detail::copy_uint16_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 23 · function

```
void boost::nowide::detail::copy_uint16_t(void * dst,const void * src)
```

AST · строки 23–29

```
25 Объявляет — unsigned char* cdst = static_cast<unsigned char*>(dst);
26 Объявляет — const unsigned char* csrc = static_cast<const unsigned char*>(src);
27 Записывает в cdst[0] значение csrc[0]
28 Записывает в cdst[1] значение csrc[1]
```

<a id="sym-1706100"></a>

## boost::nowide::detail::read_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 30 · function

```
std::uint16_t boost::nowide::detail::read_state(const std::mbstate_t & src)
```

AST · строки 30–35

```
32 Объявляет — std::uint16_t dst;
33 Вызывает copy_uint16_t(&dst, &src)
34 Возвращает dst
```

<a id="sym-1706101"></a>

## boost::nowide::detail::write_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 36 · function

```
void boost::nowide::detail::write_state(std::mbstate_t & dst,const std::uint16_t src)
```

Передаёт управление copy_uint16_t с аргументами &dst, &src. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает copy_uint16_t(&dst, &src)
```

<a id="sym-1706102"></a>

## boost::nowide::utf8_codecvt::utf8_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 59 · function

```
boost::nowide::utf8_codecvt::utf8_codecvt(size_t refs=0)
```

AST · строки 59–60

```
59 Инициализирует — : std::codecvt<CharType, char, std::mbstate_t>(refs)
60 Пустое тело функции.
```

<a id="sym-1706103"></a>

## boost::nowide::utf8_codecvt::do_unshift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 66 · function

```
std::codecvt_base::result boost::nowide::utf8_codecvt::do_unshift(std::mbstate_t & s,char * from,char *,char * & next) const
```

AST · строки 66–72

```
68 Если (detail::read_state(s) != 0)
69   Возвращает std::codecvt_base::error
70 Записывает в next значение from
71 Возвращает std::codecvt_base::ok
```

<a id="sym-1706104"></a>

## boost::nowide::utf8_codecvt::do_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 73 · function

```
int boost::nowide::utf8_codecvt::do_encoding() const
```

AST · строки 73–76

```
75 Возвращает 0
```

<a id="sym-1706105"></a>

## boost::nowide::utf8_codecvt::do_max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 77 · function

```
int boost::nowide::utf8_codecvt::do_max_length() const
```

AST · строки 77–80

```
79 Возвращает 4
```

<a id="sym-1706106"></a>

## boost::nowide::utf8_codecvt::do_always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 81 · function

```
bool boost::nowide::utf8_codecvt::do_always_noconv() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–84

```
83 Возвращает false
```

<a id="sym-1706107"></a>

## boost::nowide::utf8_codecvt::do_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 87 · function

```
int boost::nowide::utf8_codecvt::do_length(std::mbstate_t & std_state,const char * from,const char * from_end,size_t max) const
```

AST · строки 87–125

```
90 Операция — using utf16_traits = utf::utf_traits<uchar, 2>;
91 Объявляет — std::uint16_t state = detail::read_state(std_state);
92 Объявляет — const char* save_from = from;
93 Если (state && max > 0)
95   Операция — max--
96   Записывает в state значение 0
98 Цикл с условием — while(max > 0 && from < from_end)
100   Объявляет — const char* prev_from = from;
101   Объявляет — std::uint32_t ch = utf::utf_traits<char>::decode(from, from_end);
102   Если (ch == utf::illegal)
104     Записывает в ch значение BOOST_NOWIDE_REPLACEMENT_CHARACTER
105   Иначе
105     Если (ch == utf::incomplete)
107       Записывает в from значение prev_from
108       Выходит из ближайшего цикла или switch — break;
111   Если (BOOST_LIKELY(static_cast<size_t>(utf16_traits::width(ch)) <= max))
113     Обновляет max операцией -= с utf16_traits::width(ch)
114   Иначе
116     Операция — static_assert(utf16_traits::max_width == 2, "Required for below");
117     Объявляет — std::uint16_t tmpOut[2]{};
118     Вызывает utf16_traits::encode(ch, tmpOut)
119     Записывает в state значение tmpOut[1]
120     Выходит из ближайшего цикла или switch — break;
123 Вызывает detail::write_state(std_state, state)
124 Возвращает static_cast<int>(from - save_from)
```

<a id="sym-1706108"></a>

## boost::nowide::utf8_codecvt::do_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 127 · function

```
std::codecvt_base::result boost::nowide::utf8_codecvt::do_in(std::mbstate_t & std_state,const char * from,const char * from_end,const char * & from_next,uchar * to,uchar * to_end,uchar * & to_next) const
```

AST · строки 127–183

```
135 Объявляет — std::codecvt_base::result r = std::codecvt_base::ok;
136 Операция — using utf16_traits = utf::utf_traits<uchar, 2>;
141 Объявляет — std::uint16_t state = detail::read_state(std_state);
143 Если (state && to < to_end)
145   Записывает в *to++ значение static_cast<CharType>(state)
146   Записывает в state значение 0
148 Цикл с условием — while(to < to_end && from < from_end)
150   Объявляет — const char* from_saved = from;
152   Объявляет — uint32_t ch = utf::utf_traits<char>::decode(from, from_end);
154   Если (ch == utf::illegal)
156     Записывает в ch значение BOOST_NOWIDE_REPLACEMENT_CHARACTER
157   Иначе
157     Если (ch == utf::incomplete)
159       Записывает в from значение from_saved
160       Записывает в r значение std::codecvt_base::partial
161       Выходит из ближайшего цикла или switch — break;
164   Если (BOOST_LIKELY(utf16_traits::width(ch) <= to_end - to))
166     Записывает в to значение utf16_traits::encode(ch, to)
167   Иначе
169     Операция — static_assert(utf16_traits::max_width == 2, "Required for below");
170     Объявляет — std::uint16_t tmpOut[2]{};
171     Вызывает utf16_traits::encode(ch, tmpOut)
172     Записывает в *to++ значение static_cast<CharType>(tmpOut[0])
173     Записывает в state значение tmpOut[1]
174     Выходит из ближайшего цикла или switch — break;
177 Записывает в from_next значение from
178 Записывает в to_next значение to
179 Если (r == std::codecvt_base::ok && (from != from_end || state != 0))
180   Записывает в r значение std::codecvt_base::partial
181 Вызывает detail::write_state(std_state, state)
182 Возвращает r
```

<a id="sym-1706109"></a>

## boost::nowide::utf8_codecvt::do_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 185 · function

```
std::codecvt_base::result boost::nowide::utf8_codecvt::do_out(std::mbstate_t & std_state,const uchar * from,const uchar * from_end,const uchar * & from_next,char * to,char * to_end,char * & to_next) const
```

AST · строки 185–248

```
193 Объявляет — std::codecvt_base::result r = std::codecvt_base::ok;
194 Операция — using utf16_traits = utf::utf_traits<uchar, 2>;
198 Объявляет — std::uint16_t state = detail::read_state(std_state);
199 Цикл — for(; to < to_end && from < from_end; ++from)
201   Объявляет — std::uint32_t ch = 0;
202   Если (state != 0)
205     Объявляет — std::uint16_t w1 = state;
206     Объявляет — std::uint16_t w2 = *from;
207     Если (BOOST_LIKELY(utf16_traits::is_trail(w2)))
209       Записывает в ch значение utf16_traits::combine_surrogate(w1, w2)
210     Иначе
212       Записывает в ch значение BOOST_NOWIDE_REPLACEMENT_CHARACTER
214   Иначе
216     Объявляет — std::uint16_t w1 = *from;
217     Если (BOOST_LIKELY(utf16_traits::is_single_codepoint(w1)))
219       Записывает в ch значение w1
220     Иначе
220       Если (BOOST_LIKELY(utf16_traits::is_first_surrogate(w1)))
223         Записывает в state значение w1
224         Переходит к следующей итерации — continue;
225       Иначе
229         Записывает в ch значение BOOST_NOWIDE_REPLACEMENT_CHARACTER
232   Вызывает assert(utf::is_valid_codepoint(ch))
233   Объявляет — int len = utf::utf_traits<char>::width(ch);
234   Если (to_end - to < len)
236     Записывает в r значение std::codecvt_base::partial
237     Выходит из ближайшего цикла или switch — break;
239   Записывает в to значение utf::utf_traits<char>::encode(ch, to)
240   Записывает в state значение 0
242 Записывает в from_next значение from
243 Записывает в to_next значение to
244 Если (r == std::codecvt_base::ok && (from != from_end || state != 0))
245   Записывает в r значение std::codecvt_base::partial
246 Вызывает detail::write_state(std_state, state)
247 Возвращает r
```

<a id="sym-1706110"></a>

## boost::nowide::utf8_codecvt::utf8_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 257 · function

```
boost::nowide::utf8_codecvt::utf8_codecvt(size_t refs=0)
```

AST · строки 257–258

```
257 Инициализирует — : std::codecvt<CharType, char, std::mbstate_t>(refs)
258 Пустое тело функции.
```

<a id="sym-1706111"></a>

## boost::nowide::utf8_codecvt::do_unshift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 265 · function

```
std::codecvt_base::result boost::nowide::utf8_codecvt::do_unshift(std::mbstate_t &,char * from,char *,char * & next) const
```

AST · строки 265–269

```
267 Записывает в next значение from
268 Возвращает std::codecvt_base::noconv
```

<a id="sym-1706112"></a>

## boost::nowide::utf8_codecvt::do_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 270 · function

```
int boost::nowide::utf8_codecvt::do_encoding() const
```

AST · строки 270–273

```
272 Возвращает 0
```

<a id="sym-1706113"></a>

## boost::nowide::utf8_codecvt::do_max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 274 · function

```
int boost::nowide::utf8_codecvt::do_max_length() const
```

AST · строки 274–277

```
276 Возвращает 4
```

<a id="sym-1706114"></a>

## boost::nowide::utf8_codecvt::do_always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 278 · function

```
bool boost::nowide::utf8_codecvt::do_always_noconv() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 278–281

```
280 Возвращает false
```

<a id="sym-1706115"></a>

## boost::nowide::utf8_codecvt::do_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 283 · function

```
int boost::nowide::utf8_codecvt::do_length(std::mbstate_t &,const char * from,const char * from_end,size_t max) const
```

AST · строки 283–302

```
285 Объявляет — const char* start_from = from;
287 Цикл с условием — while(max > 0 && from < from_end)
289   Объявляет — const char* save_from = from;
290   Объявляет — std::uint32_t ch = utf::utf_traits<char>::decode(from, from_end);
291   Если (ch == utf::incomplete)
293     Записывает в from значение save_from
294     Выходит из ближайшего цикла или switch — break;
295   Иначе
295     Если (ch == utf::illegal)
297       Записывает в ch значение BOOST_NOWIDE_REPLACEMENT_CHARACTER
299   Операция — max--
301 Возвращает static_cast<int>(from - start_from)
```

<a id="sym-1706116"></a>

## boost::nowide::utf8_codecvt::do_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 304 · function

```
std::codecvt_base::result boost::nowide::utf8_codecvt::do_in(std::mbstate_t &,const char * from,const char * from_end,const char * & from_next,uchar * to,uchar * to_end,uchar * & to_next) const
```

AST · строки 304–336

```
312 Объявляет — std::codecvt_base::result r = std::codecvt_base::ok;
314 Цикл с условием — while(to < to_end && from < from_end)
316   Объявляет — const char* from_saved = from;
318   Объявляет — uint32_t ch = utf::utf_traits<char>::decode(from, from_end);
320   Если (ch == utf::illegal)
322     Записывает в ch значение BOOST_NOWIDE_REPLACEMENT_CHARACTER
323   Иначе
323     Если (ch == utf::incomplete)
325       Записывает в r значение std::codecvt_base::partial
326       Записывает в from значение from_saved
327       Выходит из ближайшего цикла или switch — break;
329   Записывает в *to++ значение ch
331 Записывает в from_next значение from
332 Записывает в to_next значение to
333 Если (r == std::codecvt_base::ok && from != from_end)
334   Записывает в r значение std::codecvt_base::partial
335 Возвращает r
```

<a id="sym-1706117"></a>

## boost::nowide::utf8_codecvt::do_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/utf8_codecvt.hpp, строка 338 · function

```
std::codecvt_base::result boost::nowide::utf8_codecvt::do_out(std::mbstate_t &,const uchar * from,const uchar * from_end,const uchar * & from_next,char * to,char * to_end,char * & to_next) const
```

AST · строки 338–369

```
346 Объявляет — std::codecvt_base::result r = std::codecvt_base::ok;
347 Цикл с условием — while(to < to_end && from < from_end)
349   Объявляет — std::uint32_t ch = 0;
350   Записывает в ch значение *from
351   Если (!utf::is_valid_codepoint(ch))
353     Записывает в ch значение BOOST_NOWIDE_REPLACEMENT_CHARACTER
355   Объявляет — int len = utf::utf_traits<char>::width(ch);
356   Если (to_end - to < len)
358     Записывает в r значение std::codecvt_base::partial
359     Выходит из ближайшего цикла или switch — break;
361   Записывает в to значение utf::utf_traits<char>::encode(ch, to)
362   Операция — from++
364 Записывает в from_next значение from
365 Записывает в to_next значение to
366 Если (r == std::codecvt_base::ok && from != from_end)
367   Записывает в r значение std::codecvt_base::partial
368 Возвращает r
```

<a id="sym-1706118"></a>

## GetEnvironmentStringsW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/windows.hpp, строка 23 · prototype

```
wchar_t * __stdcall GetEnvironmentStringsW(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706119"></a>

## FreeEnvironmentStringsW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/windows.hpp, строка 24 · prototype

```
int __stdcall FreeEnvironmentStringsW(wchar_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706120"></a>

## GetCommandLineW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/windows.hpp, строка 25 · prototype

```
wchar_t * __stdcall GetCommandLineW(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706121"></a>

## GetLastError

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/windows.hpp, строка 26 · prototype

```
unsigned long __stdcall GetLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1706122"></a>

## LocalFree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/windows.hpp, строка 27 · prototype

```
void * __stdcall LocalFree(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706123"></a>

## SetEnvironmentVariableW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/windows.hpp, строка 28 · prototype

```
int __stdcall SetEnvironmentVariableW(const wchar_t *,const wchar_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706124"></a>

## GetEnvironmentVariableW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/windows.hpp, строка 29 · prototype

```
unsigned long __stdcall GetEnvironmentVariableW(const wchar_t *,wchar_t *,unsigned long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706125"></a>

## CommandLineToArgvW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/nowide/windows.hpp, строка 33 · prototype

```
wchar_t ** __stdcall CommandLineToArgvW(const wchar_t *,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706126"></a>

## boost::numeric_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/cast.hpp, строка 39 · function

```
Target boost::numeric_cast(Source arg)
```

AST · строки 39–54

```
41 Операция — typedef numeric::conversion_traits<Target, Source> conv_traits;
42 Операция — typedef numeric::numeric_cast_traits<Target, Source> cast_traits;
43 Операция — typedef boost::numeric::converter < Target, Source, conv_traits, typename cast_traits::overflow_policy, typename cast_traits::rounding_policy, boost::numeric::raw_converter< conv_traits >, typename cast_traits::range_checking_policy > converter;
53 Возвращает converter::convert(arg)
```

<a id="sym-1706127"></a>

## boost::numeric::converter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter.hpp, строка 41 · function

```
result_type boost::numeric::converter::operator () (argument_type s) const
```

Возвращает результат this->convert с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает this->convert(s)
```

<a id="sym-1706128"></a>

## boost::numeric::Trunc::nearbyint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 35 · function

```
source_type boost::numeric::Trunc::nearbyint(argument_type s)
```

AST · строки 35–43

```
37 Ветка препроцессора — #if !defined(BOOST_NO_STDC_NAMESPACE)
38   Объявляет — using std::floor ;
39   Объявляет — using std::ceil ;
42 Возвращает s < static_cast<S>(0) ? ceil(s) : floor(s)
```

<a id="sym-1706129"></a>

## boost::numeric::Floor::nearbyint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 57 · function

```
source_type boost::numeric::Floor::nearbyint(argument_type s)
```

AST · строки 57–64

```
59 Ветка препроцессора — #if !defined(BOOST_NO_STDC_NAMESPACE)
60   Объявляет — using std::floor ;
63 Возвращает floor(s)
```

<a id="sym-1706130"></a>

## boost::numeric::Ceil::nearbyint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 76 · function

```
source_type boost::numeric::Ceil::nearbyint(argument_type s)
```

AST · строки 76–83

```
78 Ветка препроцессора — #if !defined(BOOST_NO_STDC_NAMESPACE)
79   Объявляет — using std::ceil ;
82 Возвращает ceil(s)
```

<a id="sym-1706131"></a>

## boost::numeric::RoundEven::nearbyint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 95 · function

```
source_type boost::numeric::RoundEven::nearbyint(argument_type s)
```

AST · строки 95–122

```
99 Ветка препроцессора — #if !defined(BOOST_NO_STDC_NAMESPACE)
100   Объявляет — using std::floor ;
101   Объявляет — using std::ceil ;
105 Объявляет — S prev = floor(s);
106 Объявляет — S next = ceil(s);
108 Объявляет — S rt = (s - prev) - (next - s);
110 Объявляет — S const zero(0.0);
111 Объявляет — S const two(2.0);
113 Если ( rt < zero )
114   Возвращает prev
115 Иначе
115   Если ( rt > zero )
116     Возвращает next
117   Иначе
119     Объявляет — bool is_prev_even = two * floor(prev / two) == prev ;
120     Возвращает ( is_prev_even ? prev : next )
```

<a id="sym-1706132"></a>

## boost::numeric::bad_numeric_cast::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 139 · function

```
const char * boost::numeric::bad_numeric_cast::what() const
```

Границы Ctags · строки 139–140

```
140 Возвращает "bad numeric conversion: overflow"
```

<a id="sym-1706133"></a>

## boost::numeric::negative_overflow::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 147 · function

```
const char * boost::numeric::negative_overflow::what() const
```

Границы Ctags · строки 147–148

```
148 Возвращает "bad numeric conversion: negative overflow"
```

<a id="sym-1706134"></a>

## boost::numeric::positive_overflow::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 154 · function

```
const char * boost::numeric::positive_overflow::what() const
```

Границы Ctags · строки 154–155

```
155 Возвращает "bad numeric conversion: positive overflow"
```

<a id="sym-1706135"></a>

## boost::numeric::def_overflow_handler::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 160 · function

```
void boost::numeric::def_overflow_handler::operator () (range_check_result r)
```

AST · строки 160–173

```
162 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
163   Если ( r == cNegOverflow )
164     Выбрасывает исключение — throw negative_overflow() ;
165   Иначе
165     Если ( r == cPosOverflow )
166       Выбрасывает исключение — throw positive_overflow() ;
167   Ветка препроцессора — #else
168     Если ( r == cNegOverflow )
169       Вызывает ::boost::throw_exception(negative_overflow())
170     Иначе
170       Если ( r == cPosOverflow )
171         Вызывает ::boost::throw_exception(positive_overflow())
```

<a id="sym-1706136"></a>

## boost::numeric::silent_overflow_handler::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 178 · function

```
void boost::numeric::silent_overflow_handler::operator () (range_check_result)
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1706137"></a>

## boost::numeric::raw_converter::low_level_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/converter_policies.hpp, строка 187 · function

```
result_type boost::numeric::raw_converter::low_level_convert(argument_type s)
```

AST · строки 187–187

```
187 Возвращает static_cast<result_type>(s)
```

<a id="sym-1706138"></a>

## boost::numeric::boundsdetail::Integral::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/bounds.hpp, строка 26 · function

```
N boost::numeric::boundsdetail::Integral::lowest()
```

AST с фрагментами · строки 26–26

```
26 Возвращает limits::min
26 Вызывает BOOST_PREVENT_MACRO_SUBSTITUTION ()
```

<a id="sym-1706139"></a>

## boost::numeric::boundsdetail::Integral::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/bounds.hpp, строка 27 · function

```
N boost::numeric::boundsdetail::Integral::highest()
```

AST с фрагментами · строки 27–27

```
27 Возвращает limits::max
27 Вызывает BOOST_PREVENT_MACRO_SUBSTITUTION ()
```

<a id="sym-1706140"></a>

## boost::numeric::boundsdetail::Integral::smallest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/bounds.hpp, строка 28 · function

```
N boost::numeric::boundsdetail::Integral::smallest()
```

AST · строки 28–28

```
28 Возвращает static_cast<N>(1)
```

<a id="sym-1706141"></a>

## boost::numeric::boundsdetail::Float::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/bounds.hpp, строка 38 · function

```
N boost::numeric::boundsdetail::Float::lowest()
```

AST с фрагментами · строки 38–38

```
38 Возвращает static_cast<N>(-limits::max BOOST_PREVENT_MACRO_SUBSTITUTION ())
```

<a id="sym-1706142"></a>

## boost::numeric::boundsdetail::Float::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/bounds.hpp, строка 39 · function

```
N boost::numeric::boundsdetail::Float::highest()
```

AST с фрагментами · строки 39–39

```
39 Возвращает limits::max
39 Вызывает BOOST_PREVENT_MACRO_SUBSTITUTION ()
```

<a id="sym-1706143"></a>

## boost::numeric::boundsdetail::Float::smallest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/bounds.hpp, строка 40 · function

```
N boost::numeric::boundsdetail::Float::smallest()
```

AST с фрагментами · строки 40–40

```
40 Возвращает limits::min
40 Вызывает BOOST_PREVENT_MACRO_SUBSTITUTION ()
```

<a id="sym-1706144"></a>

## boost::numeric::convdetail::LT_LoT::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 103 · function

```
range_check_result boost::numeric::convdetail::LT_LoT::apply(argument_type s)
```

AST · строки 103–106

```
105 Возвращает s < static_cast<S>(bounds<T>::lowest()) ? cNegOverflow : cInRange
```

<a id="sym-1706145"></a>

## boost::numeric::convdetail::LT_Zero::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 117 · function

```
range_check_result boost::numeric::convdetail::LT_Zero::apply(argument_type s)
```

AST · строки 117–120

```
119 Возвращает s < static_cast<S>(0) ? cNegOverflow : cInRange
```

<a id="sym-1706146"></a>

## boost::numeric::convdetail::LE_PrevLoT::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 132 · function

```
range_check_result boost::numeric::convdetail::LE_PrevLoT::apply(argument_type s)
```

AST · строки 132–136

```
134 Возвращает s <= static_cast<S>(bounds<T>::lowest()) - static_cast<S>(1.0) ? cNegOverflow : cInRange
```

<a id="sym-1706147"></a>

## boost::numeric::convdetail::LT_HalfPrevLoT::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 148 · function

```
range_check_result boost::numeric::convdetail::LT_HalfPrevLoT::apply(argument_type s)
```

AST · строки 148–152

```
150 Возвращает s < static_cast<S>(bounds<T>::lowest()) - static_cast<S>(0.5) ? cNegOverflow : cInRange
```

<a id="sym-1706148"></a>

## boost::numeric::convdetail::GT_HiT::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 164 · function

```
range_check_result boost::numeric::convdetail::GT_HiT::apply(argument_type s)
```

AST · строки 164–168

```
166 Возвращает s > static_cast<S>(bounds<T>::highest()) ? cPosOverflow : cInRange
```

<a id="sym-1706149"></a>

## boost::numeric::convdetail::GE_SuccHiT::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 180 · function

```
range_check_result boost::numeric::convdetail::GE_SuccHiT::apply(argument_type s)
```

AST · строки 180–184

```
182 Возвращает s >= static_cast<S>(bounds<T>::highest()) + static_cast<S>(1.0) ? cPosOverflow : cInRange
```

<a id="sym-1706150"></a>

## boost::numeric::convdetail::GT_HalfSuccHiT::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 196 · function

```
range_check_result boost::numeric::convdetail::GT_HalfSuccHiT::apply(argument_type s)
```

AST · строки 196–200

```
198 Возвращает s >= static_cast<S>(bounds<T>::highest()) + static_cast<S>(0.5) ? cPosOverflow : cInRange
```

<a id="sym-1706151"></a>

## boost::numeric::convdetail::applyBoth::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 220 · function

```
range_check_result boost::numeric::convdetail::applyBoth::apply(argument_type s)
```

AST · строки 220–226

```
222 Объявляет — range_check_result r = PredA::apply(s) ;
223 Если ( r == cInRange )
224   Записывает в r значение PredB::apply(s)
225 Возвращает r
```

<a id="sym-1706152"></a>

## boost::numeric::convdetail::dummy_range_checker::out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 267 · function

```
range_check_result boost::numeric::convdetail::dummy_range_checker::out_of_range(argument_type)
```

AST · строки 267–267

```
267 Возвращает cInRange
```

<a id="sym-1706153"></a>

## boost::numeric::convdetail::dummy_range_checker::validate_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 268 · function

```
void boost::numeric::convdetail::dummy_range_checker::validate_range(argument_type)
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1706154"></a>

## boost::numeric::convdetail::generic_range_checker::out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 286 · function

```
range_check_result boost::numeric::convdetail::generic_range_checker::out_of_range(argument_type s)
```

AST · строки 286–291

```
288 Операция — typedef typename combine<IsNegOverflow,IsPosOverflow>::type Predicate ;
290 Возвращает Predicate::apply(s)
```

<a id="sym-1706155"></a>

## boost::numeric::convdetail::generic_range_checker::validate_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 293 · function

```
void boost::numeric::convdetail::generic_range_checker::validate_range(argument_type s)
```

AST · строки 293–294

```
294 Вызывает OverflowHandler()( out_of_range(s) )
```

<a id="sym-1706156"></a>

## boost::numeric::convdetail::trivial_converter_impl::low_level_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 461 · function

```
result_type boost::numeric::convdetail::trivial_converter_impl::low_level_convert(argument_type s)
```

AST · строки 461–461

```
461 Возвращает s
```

<a id="sym-1706157"></a>

## boost::numeric::convdetail::trivial_converter_impl::nearbyint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 462 · function

```
source_type boost::numeric::convdetail::trivial_converter_impl::nearbyint(argument_type s)
```

AST · строки 462–462

```
462 Возвращает s
```

<a id="sym-1706158"></a>

## boost::numeric::convdetail::trivial_converter_impl::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 463 · function

```
result_type boost::numeric::convdetail::trivial_converter_impl::convert(argument_type s)
```

AST · строки 463–463

```
463 Возвращает s
```

<a id="sym-1706159"></a>

## boost::numeric::convdetail::rounding_converter::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 485 · function

```
result_type boost::numeric::convdetail::rounding_converter::convert(argument_type s)
```

AST · строки 485–490

```
487 Вызывает RangeCheckerBase::validate_range(s)
488 Объявляет — source_type s1 = Float2IntRounderBase::nearbyint(s);
489 Возвращает RawConverterBase::low_level_convert(s1)
```

<a id="sym-1706160"></a>

## boost::numeric::convdetail::non_rounding_converter::nearbyint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 510 · function

```
source_type boost::numeric::convdetail::non_rounding_converter::nearbyint(argument_type s)
```

AST · строки 510–510

```
510 Возвращает s
```

<a id="sym-1706161"></a>

## boost::numeric::convdetail::non_rounding_converter::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/converter.hpp, строка 512 · function

```
result_type boost::numeric::convdetail::non_rounding_converter::convert(argument_type s)
```

AST · строки 512–516

```
514 Вызывает RangeCheckerBase::validate_range(s)
515 Возвращает RawConverterBase::low_level_convert(s)
```

<a id="sym-1706162"></a>

## boost::numeric::convdetail::equal_to::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/meta.hpp, строка 32 · prototype

```
boost::numeric::convdetail::equal_to::BOOST_STATIC_CONSTANT(bool,value=x)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1706163"></a>

## boost::detail::signed_numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 75 · function

```
T min boost::detail::signed_numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 75–81

```
77 Возвращает (std::numeric_limits<T>::min)() >= 0 // unary minus causes integral promotion, thus the static_cast<> ? static_cast<T>(-(std::numeric_limits<T>::max)()) : (std::numeric_limits<T>::min)()
```

<a id="sym-1706164"></a>

## boost::detail::fixed_numeric_limits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 105 · prototype

```
boost::detail::fixed_numeric_limits_base::BOOST_STATIC_CONSTANT(bool,is_specialized=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1706165"></a>

## boost::detail::fixed_numeric_limits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 106 · prototype

```
boost::detail::fixed_numeric_limits_base::BOOST_STATIC_CONSTANT(bool,is_signed=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1706166"></a>

## boost::detail::fixed_numeric_limits_base::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 107 · function

```
::boost::long_long_type max boost::detail::fixed_numeric_limits_base::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 107–114

```
109 Ветка препроцессора — # ifdef LONGLONG_MAX
110   Возвращает LONGLONG_MAX
111   Ветка препроцессора — # else
112     Возвращает 9223372036854775807LL
```

<a id="sym-1706167"></a>

## boost::detail::fixed_numeric_limits_base::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 116 · function

```
::boost::long_long_type min boost::detail::fixed_numeric_limits_base::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 116–123

```
118 Ветка препроцессора — # ifdef LONGLONG_MIN
119   Возвращает LONGLONG_MIN
120   Ветка препроцессора — # else
121     Возвращает -( 9223372036854775807LL )-1
```

<a id="sym-1706168"></a>

## boost::detail::fixed_numeric_limits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 129 · prototype

```
boost::detail::fixed_numeric_limits_base::BOOST_STATIC_CONSTANT(bool,is_specialized=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1706169"></a>

## boost::detail::fixed_numeric_limits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 130 · prototype

```
boost::detail::fixed_numeric_limits_base::BOOST_STATIC_CONSTANT(bool,is_signed=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1706170"></a>

## boost::detail::fixed_numeric_limits_base::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 131 · function

```
::boost::ulong_long_type max boost::detail::fixed_numeric_limits_base::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 131–138

```
133 Ветка препроцессора — # ifdef ULONGLONG_MAX
134   Возвращает ULONGLONG_MAX
135   Ветка препроцессора — # else
136     Возвращает 0xffffffffffffffffULL
```

<a id="sym-1706171"></a>

## boost::detail::fixed_numeric_limits_base::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 140 · function

```
::boost::ulong_long_type min boost::detail::fixed_numeric_limits_base::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 140–140

```
140 Возвращает 0
```

<a id="sym-1706172"></a>

## boost::less_than_type_min::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 158 · function

```
bool boost::less_than_type_min::check(X x,Y y_min)
```

Результат определяет оператор < для левого операнда x и правого операнда y_min.

AST · строки 158–159

```
159 Возвращает x < y_min
```

<a id="sym-1706173"></a>

## boost::less_than_type_min::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 166 · function

```
bool boost::less_than_type_min::check(X,Y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–167

```
167 Возвращает false
```

<a id="sym-1706174"></a>

## boost::less_than_type_min::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 174 · function

```
bool boost::less_than_type_min::check(X x,Y)
```

Результат определяет оператор < для левого операнда x и правого операнда 0.

AST · строки 174–175

```
175 Возвращает x < 0
```

<a id="sym-1706175"></a>

## boost::greater_than_type_max::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 194 · function

```
bool boost::greater_than_type_max::check(X x,Y y_max)
```

Результат определяет оператор > для левого операнда x и правого операнда y_max.

AST · строки 194–195

```
195 Возвращает x > y_max
```

<a id="sym-1706176"></a>

## boost::greater_than_type_max::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 204 · function

```
bool boost::greater_than_type_max::check(X x,Y)
```

AST · строки 204–205

```
205 Возвращает x >= 0 && static_cast<X>(static_cast<Y>(x)) != x
```

<a id="sym-1706177"></a>

## boost::greater_than_type_max::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 212 · function

```
bool boost::greater_than_type_max::check(X x,Y y_max)
```

Результат определяет оператор > для левого операнда x и правого операнда y_max.

AST · строки 212–213

```
213 Возвращает x > y_max
```

<a id="sym-1706178"></a>

## boost::greater_than_type_max::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 222 · function

```
bool boost::greater_than_type_max::check(X x,Y)
```

AST · строки 222–223

```
223 Возвращает static_cast<X>(static_cast<Y>(x)) != x
```

<a id="sym-1706179"></a>

## boost::detail::fixed_numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 242 · function

```
T min boost::detail::fixed_numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 242–246

```
244 Возвращает std::numeric_limits<T>::is_signed && (std::numeric_limits<T>::min)() >= 0 ? T(-(std::numeric_limits<T>::max)()) : (std::numeric_limits<T>::min)()
```

<a id="sym-1706180"></a>

## boost::numeric_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/conversion/detail/old_numeric_cast.hpp, строка 259 · function

```
Target boost::numeric_cast(Source arg)
```

AST с фрагментами · строки 259–304

```
262 Операция — typedef detail::fixed_numeric_limits<Source> arg_traits;
263 Операция — typedef detail::fixed_numeric_limits<Target> result_traits;
265 Ветка препроцессора — #if defined(BOOST_STRICT_CONFIG) \
272   Операция — typedef bool argument_must_be_numeric[arg_traits::is_specialized];
273   Операция — typedef bool result_must_be_numeric[result_traits::is_specialized];
275   Объявляет — const bool arg_is_signed = arg_traits::is_signed;
276   Объявляет — const bool result_is_signed = result_traits::is_signed;
277   Объявляет — const bool same_sign = arg_is_signed == result_is_signed;
279   Если (less_than_type_min<arg_is_signed, result_is_signed>::check(arg, (result_traits::min)()) || greater_than_type_max<same_sign, arg_is_signed>::check(arg, (result_traits::max)()) )
281     Операция — 
283   Ветка препроцессора — #else // We need to use #pragma hacks if available
285     Ветка препроцессора — # if BOOST_MSVC
286       Операция — # pragma warning(push)
287       Операция — # pragma warning(disable : 4018)
288       Ветка препроцессора — #elif defined(BOOST_BORLANDC)
289         Операция — #pragma option push -w-8012
291     Если ((arg < 0 && !result_traits::is_signed) // loss of negative range || (arg_traits::is_signed && arg < (result_traits::min)()) // underflow || arg > (result_traits::max)())
293       Операция — 
294     Ветка препроцессора — # if BOOST_MSVC
295       Операция — # pragma warning(pop)
296       Ветка препроцессора — #elif defined(BOOST_BORLANDC)
297         Операция — #pragma option pop
301 Выбрасывает исключение — throw bad_numeric_cast();
303 Возвращает static_cast<Target>(arg)
```

<a id="sym-1706181"></a>

## boost::numeric::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 29 · function

```
const interval<T,Policies> & boost::numeric::operator +(const interval<T,Policies> & x)
```

Границы Ctags · строки 29–32

```
31 Возвращает x
```

<a id="sym-1706182"></a>

## boost::numeric::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 35 · function

```
interval<T,Policies> boost::numeric::operator -(const interval<T,Policies> & x)
```

AST · строки 35–40

```
37 Если (interval_lib::detail::test_input(x))
38   Возвращает interval<T, Policies>::empty()
39 Возвращает interval<T, Policies>(-x.upper(), -x.lower(), true)
```

<a id="sym-1706183"></a>

## boost::numeric::interval::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 43 · function

```
interval<T,Policies> & boost::numeric::interval::operator +=(const interval<T,Policies> & r)
```

Границы Ctags · строки 43–52

```
45 Если (interval_lib::detail::test_input(*this, r))
46   Вызывает set_empty()
47 Иначе
48   Объявляет — typename Policies::rounding rnd;
49   Вызывает set(rnd.add_down(low, r.low), rnd.add_up(up, r.up))
51 Возвращает *this
```

<a id="sym-1706184"></a>

## boost::numeric::interval::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 55 · function

```
interval<T,Policies> & boost::numeric::interval::operator +=(const T & r)
```

Границы Ctags · строки 55–64

```
57 Если (interval_lib::detail::test_input(*this, r))
58   Вызывает set_empty()
59 Иначе
60   Объявляет — typename Policies::rounding rnd;
61   Вызывает set(rnd.add_down(low, r), rnd.add_up(up, r))
63 Возвращает *this
```

<a id="sym-1706185"></a>

## boost::numeric::interval::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 67 · function

```
interval<T,Policies> & boost::numeric::interval::operator -=(const interval<T,Policies> & r)
```

Границы Ctags · строки 67–76

```
69 Если (interval_lib::detail::test_input(*this, r))
70   Вызывает set_empty()
71 Иначе
72   Объявляет — typename Policies::rounding rnd;
73   Вызывает set(rnd.sub_down(low, r.up), rnd.sub_up(up, r.low))
75 Возвращает *this
```

<a id="sym-1706186"></a>

## boost::numeric::interval::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 79 · function

```
interval<T,Policies> & boost::numeric::interval::operator -=(const T & r)
```

Границы Ctags · строки 79–88

```
81 Если (interval_lib::detail::test_input(*this, r))
82   Вызывает set_empty()
83 Иначе
84   Объявляет — typename Policies::rounding rnd;
85   Вызывает set(rnd.sub_down(low, r), rnd.sub_up(up, r))
87 Возвращает *this
```

<a id="sym-1706187"></a>

## boost::numeric::interval::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 91 · function

```
interval<T,Policies> & boost::numeric::interval::operator *=(const interval<T,Policies> & r)
```

Границы Ctags · строки 91–94

```
93 Возвращает *this = *this * r
```

<a id="sym-1706188"></a>

## boost::numeric::interval::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 97 · function

```
interval<T,Policies> & boost::numeric::interval::operator *=(const T & r)
```

Границы Ctags · строки 97–100

```
99 Возвращает *this = r * *this
```

<a id="sym-1706189"></a>

## boost::numeric::interval::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 103 · function

```
interval<T,Policies> & boost::numeric::interval::operator /=(const interval<T,Policies> & r)
```

Границы Ctags · строки 103–106

```
105 Возвращает *this = *this / r
```

<a id="sym-1706190"></a>

## boost::numeric::interval::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 109 · function

```
interval<T,Policies> & boost::numeric::interval::operator /=(const T & r)
```

Границы Ctags · строки 109–112

```
111 Возвращает *this = *this / r
```

<a id="sym-1706191"></a>

## boost::numeric::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 115 · function

```
interval<T,Policies> boost::numeric::operator +(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST · строки 115–123

```
118 Если (interval_lib::detail::test_input(x, y))
119   Возвращает interval<T, Policies>::empty()
120 Объявляет — typename Policies::rounding rnd;
121 Возвращает interval<T,Policies>(rnd.add_down(x.lower(), y.lower()), rnd.add_up (x.upper(), y.upper()), true)
```

<a id="sym-1706192"></a>

## boost::numeric::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 126 · function

```
interval<T,Policies> boost::numeric::operator +(const T & x,const interval<T,Policies> & y)
```

AST · строки 126–133

```
128 Если (interval_lib::detail::test_input(x, y))
129   Возвращает interval<T, Policies>::empty()
130 Объявляет — typename Policies::rounding rnd;
131 Возвращает interval<T,Policies>(rnd.add_down(x, y.lower()), rnd.add_up (x, y.upper()), true)
```

<a id="sym-1706193"></a>

## boost::numeric::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 136 · function

```
interval<T,Policies> boost::numeric::operator +(const interval<T,Policies> & x,const T & y)
```

AST · строки 136–137

```
137 Возвращает y + x
```

<a id="sym-1706194"></a>

## boost::numeric::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 140 · function

```
interval<T,Policies> boost::numeric::operator -(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST · строки 140–148

```
143 Если (interval_lib::detail::test_input(x, y))
144   Возвращает interval<T, Policies>::empty()
145 Объявляет — typename Policies::rounding rnd;
146 Возвращает interval<T,Policies>(rnd.sub_down(x.lower(), y.upper()), rnd.sub_up (x.upper(), y.lower()), true)
```

<a id="sym-1706195"></a>

## boost::numeric::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 151 · function

```
interval<T,Policies> boost::numeric::operator -(const T & x,const interval<T,Policies> & y)
```

AST · строки 151–158

```
153 Если (interval_lib::detail::test_input(x, y))
154   Возвращает interval<T, Policies>::empty()
155 Объявляет — typename Policies::rounding rnd;
156 Возвращает interval<T,Policies>(rnd.sub_down(x, y.upper()), rnd.sub_up (x, y.lower()), true)
```

<a id="sym-1706196"></a>

## boost::numeric::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 161 · function

```
interval<T,Policies> boost::numeric::operator -(const interval<T,Policies> & x,const T & y)
```

AST · строки 161–168

```
163 Если (interval_lib::detail::test_input(x, y))
164   Возвращает interval<T, Policies>::empty()
165 Объявляет — typename Policies::rounding rnd;
166 Возвращает interval<T,Policies>(rnd.sub_down(x.lower(), y), rnd.sub_up (x.upper(), y), true)
```

<a id="sym-1706197"></a>

## boost::numeric::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 171 · function

```
interval<T,Policies> boost::numeric::operator *(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST с фрагментами · строки 171–223

```
174 Вызывает BOOST_USING_STD_MIN()
175 Вызывает BOOST_USING_STD_MAX()
176 Операция — typedef interval<T, Policies> I;
177 Если (interval_lib::detail::test_input(x, y))
178   Возвращает I::empty()
179 Объявляет — typename Policies::rounding rnd;
180 Объявляет — const T& xl = x.lower();
181 Объявляет — const T& xu = x.upper();
182 Объявляет — const T& yl = y.lower();
183 Объявляет — const T& yu = y.upper();
185 Если (interval_lib::user::is_neg(xl))
186   Если (interval_lib::user::is_pos(xu))
187     Если (interval_lib::user::is_neg(yl))
188       Если (interval_lib::user::is_pos(yu))
189         Возвращает I(min BOOST_PREVENT_MACRO_SUBSTITUTION(rnd.mul_down(xl, yu), rnd.mul_down(xu, yl)), max BOOST_PREVENT_MACRO_SUBSTITUTION(rnd.mul_up (xl, yl), rnd.mul_up (xu, yu)), true)
191       Иначе
192         Возвращает I(rnd.mul_down(xu, yl), rnd.mul_up(xl, yl), true)
193     Иначе
194       Если (interval_lib::user::is_pos(yu))
195         Возвращает I(rnd.mul_down(xl, yu), rnd.mul_up(xu, yu), true)
196       Иначе
197         Возвращает I(static_cast<T>(0), static_cast<T>(0), true)
198   Иначе
199     Если (interval_lib::user::is_neg(yl))
200       Если (interval_lib::user::is_pos(yu))
201         Возвращает I(rnd.mul_down(xl, yu), rnd.mul_up(xl, yl), true)
202       Иначе
203         Возвращает I(rnd.mul_down(xu, yu), rnd.mul_up(xl, yl), true)
204     Иначе
205       Если (interval_lib::user::is_pos(yu))
206         Возвращает I(rnd.mul_down(xl, yu), rnd.mul_up(xu, yl), true)
207       Иначе
208         Возвращает I(static_cast<T>(0), static_cast<T>(0), true)
209 Иначе
210   Если (interval_lib::user::is_pos(xu))
211     Если (interval_lib::user::is_neg(yl))
212       Если (interval_lib::user::is_pos(yu))
213         Возвращает I(rnd.mul_down(xu, yl), rnd.mul_up(xu, yu), true)
214       Иначе
215         Возвращает I(rnd.mul_down(xu, yl), rnd.mul_up(xl, yu), true)
216     Иначе
217       Если (interval_lib::user::is_pos(yu))
218         Возвращает I(rnd.mul_down(xl, yl), rnd.mul_up(xu, yu), true)
219       Иначе
220         Возвращает I(static_cast<T>(0), static_cast<T>(0), true)
221   Иначе
222     Возвращает I(static_cast<T>(0), static_cast<T>(0), true)
```

<a id="sym-1706198"></a>

## boost::numeric::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 226 · function

```
interval<T,Policies> boost::numeric::operator *(const T & x,const interval<T,Policies> & y)
```

AST · строки 226–241

```
228 Операция — typedef interval<T, Policies> I;
229 Если (interval_lib::detail::test_input(x, y))
230   Возвращает I::empty()
231 Объявляет — typename Policies::rounding rnd;
232 Объявляет — const T& yl = y.lower();
233 Объявляет — const T& yu = y.upper();
235 Если (interval_lib::user::is_neg(x))
236   Возвращает I(rnd.mul_down(x, yu), rnd.mul_up(x, yl), true)
237 Иначе
237   Если (interval_lib::user::is_zero(x))
238     Возвращает I(static_cast<T>(0), static_cast<T>(0), true)
239   Иначе
240     Возвращает I(rnd.mul_down(x, yl), rnd.mul_up(x, yu), true)
```

<a id="sym-1706199"></a>

## boost::numeric::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 244 · function

```
interval<T,Policies> boost::numeric::operator *(const interval<T,Policies> & x,const T & y)
```

AST · строки 244–245

```
245 Возвращает y * x
```

<a id="sym-1706200"></a>

## boost::numeric::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 248 · function

```
interval<T,Policies> boost::numeric::operator /(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST · строки 248–266

```
251 Если (interval_lib::detail::test_input(x, y))
252   Возвращает interval<T, Policies>::empty()
253 Если (zero_in(y))
254   Если (!interval_lib::user::is_zero(y.lower()))
255     Если (!interval_lib::user::is_zero(y.upper()))
256       Возвращает interval_lib::detail::div_zero(x)
257     Иначе
258       Возвращает interval_lib::detail::div_negative(x, y.lower())
259   Иначе
260     Если (!interval_lib::user::is_zero(y.upper()))
261       Возвращает interval_lib::detail::div_positive(x, y.upper())
262     Иначе
263       Возвращает interval<T, Policies>::empty()
264 Иначе
265   Возвращает interval_lib::detail::div_non_zero(x, y)
```

<a id="sym-1706201"></a>

## boost::numeric::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 269 · function

```
interval<T,Policies> boost::numeric::operator /(const T & x,const interval<T,Policies> & y)
```

AST · строки 269–286

```
271 Если (interval_lib::detail::test_input(x, y))
272   Возвращает interval<T, Policies>::empty()
273 Если (zero_in(y))
274   Если (!interval_lib::user::is_zero(y.lower()))
275     Если (!interval_lib::user::is_zero(y.upper()))
276       Возвращает interval_lib::detail::div_zero<T, Policies>(x)
277     Иначе
278       Возвращает interval_lib::detail::div_negative<T, Policies>(x, y.lower())
279   Иначе
280     Если (!interval_lib::user::is_zero(y.upper()))
281       Возвращает interval_lib::detail::div_positive<T, Policies>(x, y.upper())
282     Иначе
283       Возвращает interval<T, Policies>::empty()
284 Иначе
285   Возвращает interval_lib::detail::div_non_zero(x, y)
```

<a id="sym-1706202"></a>

## boost::numeric::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith.hpp, строка 289 · function

```
interval<T,Policies> boost::numeric::operator /(const interval<T,Policies> & x,const T & y)
```

AST · строки 289–300

```
291 Если (interval_lib::detail::test_input(x, y) || interval_lib::user::is_zero(y))
292   Возвращает interval<T, Policies>::empty()
293 Объявляет — typename Policies::rounding rnd;
294 Объявляет — const T& xl = x.lower();
295 Объявляет — const T& xu = x.upper();
296 Если (interval_lib::user::is_neg(y))
297   Возвращает interval<T, Policies>(rnd.div_down(xu, y), rnd.div_up(xl, y), true)
298 Иначе
299   Возвращает interval<T, Policies>(rnd.div_down(xl, y), rnd.div_up(xu, y), true)
```

<a id="sym-1706203"></a>

## boost::numeric::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 32 · function

```
interval<T,Policies> boost::numeric::fmod(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST · строки 32–42

```
35 Если (interval_lib::detail::test_input(x, y))
36   Возвращает interval<T, Policies>::empty()
37 Объявляет — typename Policies::rounding rnd;
38 Операция — typedef typename interval_lib::unprotect<interval<T, Policies> >::type I;
39 Объявляет — T const &yb = interval_lib::user::is_neg(x.lower()) ? y.lower() : y.upper();
40 Объявляет — T n = rnd.int_down(rnd.div_down(x.lower(), yb));
41 Возвращает (const I&)x - n * (const I&)y
```

<a id="sym-1706204"></a>

## boost::numeric::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 45 · function

```
interval<T,Policies> boost::numeric::fmod(const interval<T,Policies> & x,const T & y)
```

AST · строки 45–53

```
47 Если (interval_lib::detail::test_input(x, y))
48   Возвращает interval<T, Policies>::empty()
49 Объявляет — typename Policies::rounding rnd;
50 Операция — typedef typename interval_lib::unprotect<interval<T, Policies> >::type I;
51 Объявляет — T n = rnd.int_down(rnd.div_down(x.lower(), y));
52 Возвращает (const I&)x - n * I(y)
```

<a id="sym-1706205"></a>

## boost::numeric::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 56 · function

```
interval<T,Policies> boost::numeric::fmod(const T & x,const interval<T,Policies> & y)
```

AST · строки 56–65

```
58 Если (interval_lib::detail::test_input(x, y))
59   Возвращает interval<T, Policies>::empty()
60 Объявляет — typename Policies::rounding rnd;
61 Операция — typedef typename interval_lib::unprotect<interval<T, Policies> >::type I;
62 Объявляет — T const &yb = interval_lib::user::is_neg(x) ? y.lower() : y.upper();
63 Объявляет — T n = rnd.int_down(rnd.div_down(x, yb));
64 Возвращает x - n * (const I&)y
```

<a id="sym-1706206"></a>

## boost::numeric::interval_lib::division_part1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 70 · function

```
interval<T,Policies> boost::numeric::interval_lib::division_part1(const interval<T,Policies> & x,const interval<T,Policies> & y,bool & b)
```

AST · строки 70–90

```
73 Операция — typedef interval<T, Policies> I;
74 Записывает в b значение false
75 Если (detail::test_input(x, y))
76   Возвращает I::empty()
77 Если (zero_in(y))
78   Если (!user::is_zero(y.lower()))
79     Если (!user::is_zero(y.upper()))
80       Возвращает detail::div_zero_part1(x, y, b)
81     Иначе
82       Возвращает detail::div_negative(x, y.lower())
83   Иначе
84     Если (!user::is_zero(y.upper()))
85       Возвращает detail::div_positive(x, y.upper())
86     Иначе
87       Возвращает I::empty()
88 Иначе
89   Возвращает detail::div_non_zero(x, y)
```

<a id="sym-1706207"></a>

## boost::numeric::interval_lib::division_part2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 93 · function

```
interval<T,Policies> boost::numeric::interval_lib::division_part2(const interval<T,Policies> & x,const interval<T,Policies> & y,bool b=true)
```

AST · строки 93–98

```
96 Если (!b)
96   Возвращает interval<T, Policies>::empty()
97 Возвращает detail::div_zero_part2(x, y)
```

<a id="sym-1706208"></a>

## boost::numeric::interval_lib::multiplicative_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 101 · function

```
interval<T,Policies> boost::numeric::interval_lib::multiplicative_inverse(const interval<T,Policies> & x)
```

AST · строки 101–122

```
103 Операция — typedef interval<T, Policies> I;
104 Если (detail::test_input(x))
105   Возвращает I::empty()
106 Объявляет — T one = static_cast<T>(1);
107 Объявляет — typename Policies::rounding rnd;
108 Если (zero_in(x))
109   Операция — typedef typename Policies::checking checking;
110   Если (!user::is_zero(x.lower()))
111     Если (!user::is_zero(x.upper()))
112       Возвращает I::whole()
113     Иначе
114       Возвращает I(checking::neg_inf(), rnd.div_up(one, x.lower()), true)
115   Иначе
116     Если (!user::is_zero(x.upper()))
117       Возвращает I(rnd.div_down(one, x.upper()), checking::pos_inf(), true)
118     Иначе
119       Возвращает I::empty()
120 Иначе
121   Возвращает I(rnd.div_down(one, x.upper()), rnd.div_up(one, x.lower()), true)
```

<a id="sym-1706209"></a>

## boost::numeric::interval_lib::detail::pow_dn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 127 · function

```
T boost::numeric::interval_lib::detail::pow_dn(const T & x_,int pwr,Rounding & rnd)
```

AST · строки 127–138

```
129 Объявляет — T x = x_;
130 Объявляет — T y = (pwr & 1) ? x_ : static_cast<T>(1);
131 Обновляет pwr операцией >>= с 1
132 Цикл с условием — while (pwr > 0)
133   Записывает в x значение rnd.mul_down(x, x)
134   Если (pwr & 1)
134     Записывает в y значение rnd.mul_down(x, y)
135   Обновляет pwr операцией >>= с 1
137 Возвращает y
```

<a id="sym-1706210"></a>

## boost::numeric::interval_lib::detail::pow_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 141 · function

```
T boost::numeric::interval_lib::detail::pow_up(const T & x_,int pwr,Rounding & rnd)
```

AST · строки 141–152

```
143 Объявляет — T x = x_;
144 Объявляет — T y = (pwr & 1) ? x_ : static_cast<T>(1);
145 Обновляет pwr операцией >>= с 1
146 Цикл с условием — while (pwr > 0)
147   Записывает в x значение rnd.mul_up(x, x)
148   Если (pwr & 1)
148     Записывает в y значение rnd.mul_up(x, y)
149   Обновляет pwr операцией >>= с 1
151 Возвращает y
```

<a id="sym-1706211"></a>

## boost::numeric::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 158 · function

```
interval<T,Policies> boost::numeric::pow(const interval<T,Policies> & x,int pwr)
```

AST с фрагментами · строки 158–195

```
160 Вызывает BOOST_USING_STD_MAX()
161 Объявляет — using interval_lib::detail::pow_dn;
162 Объявляет — using interval_lib::detail::pow_up;
163 Операция — typedef interval<T, Policies> I;
165 Если (interval_lib::detail::test_input(x))
166   Возвращает I::empty()
168 Если (pwr == 0)
169   Если (interval_lib::user::is_zero(x.lower()) && interval_lib::user::is_zero(x.upper()))
171     Возвращает I::empty()
172   Иначе
173     Возвращает I(static_cast<T>(1))
174 Иначе
174   Если (pwr < 0)
175     Возвращает interval_lib::multiplicative_inverse(pow(x, -pwr))
177 Объявляет — typename Policies::rounding rnd;
179 Если (interval_lib::user::is_neg(x.upper()))
180   Объявляет — T yl = pow_dn(static_cast<T>(-x.upper()), pwr, rnd);
181   Объявляет — T yu = pow_up(static_cast<T>(-x.lower()), pwr, rnd);
182   Если (pwr & 1)
183     Возвращает I(-yu, -yl, true)
184   Иначе
185     Возвращает I(yl, yu, true)
186 Иначе
186   Если (interval_lib::user::is_neg(x.lower()))
187     Если (pwr & 1)
188       Возвращает I(-pow_up(static_cast<T>(-x.lower()), pwr, rnd), pow_up(x.upper(), pwr, rnd), true)
189     Иначе
190       Возвращает I(static_cast<T>(0), pow_up(max BOOST_PREVENT_MACRO_SUBSTITUTION(static_cast<T>(-x.lower()), x.upper()), pwr, rnd), true)
192   Иначе
193     Возвращает I(pow_dn(x.lower(), pwr, rnd), pow_up(x.upper(), pwr, rnd), true)
```

<a id="sym-1706212"></a>

## boost::numeric::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 198 · function

```
interval<T,Policies> boost::numeric::sqrt(const interval<T,Policies> & x)
```

AST · строки 198–206

```
200 Операция — typedef interval<T, Policies> I;
201 Если (interval_lib::detail::test_input(x) || interval_lib::user::is_neg(x.upper()))
202   Возвращает I::empty()
203 Объявляет — typename Policies::rounding rnd;
204 Объявляет — T l = !interval_lib::user::is_pos(x.lower()) ? static_cast<T>(0) : rnd.sqrt_down(x.lower());
205 Возвращает I(l, rnd.sqrt_up(x.upper()), true)
```

<a id="sym-1706213"></a>

## boost::numeric::square

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 209 · function

```
interval<T,Policies> boost::numeric::square(const interval<T,Policies> & x)
```

AST · строки 209–223

```
211 Операция — typedef interval<T, Policies> I;
212 Если (interval_lib::detail::test_input(x))
213   Возвращает I::empty()
214 Объявляет — typename Policies::rounding rnd;
215 Объявляет — const T& xl = x.lower();
216 Объявляет — const T& xu = x.upper();
217 Если (interval_lib::user::is_neg(xu))
218   Возвращает I(rnd.mul_down(xu, xu), rnd.mul_up(xl, xl), true)
219 Иначе
219   Если (interval_lib::user::is_pos(x.lower()))
220     Возвращает I(rnd.mul_down(xl, xl), rnd.mul_up(xu, xu), true)
221   Иначе
222     Возвращает I(static_cast<T>(0), (-xl > xu ? rnd.mul_up(xl, xl) : rnd.mul_up(xu, xu)), true)
```

<a id="sym-1706214"></a>

## boost::numeric::interval_lib::detail::root_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 229 · function

```
I boost::numeric::interval_lib::detail::root_aux(typename I::base_type const & x,int k)
```

AST · строки 229–240

```
231 Операция — typedef typename I::base_type T;
232 Объявляет — T tk(k);
233 Объявляет — I y(static_cast<T>(1), x, true);
234 Цикл — for(;;)
235   Объявляет — T y0 = median(y);
236   Объявляет — I yy = intersect(y, y0 - (pow(I(y0, y0, true), k) - x) / (tk * pow(y, k - 1)));
237   Если (equal(y, yy))
237     Возвращает y
238   Записывает в y значение yy
```

<a id="sym-1706215"></a>

## boost::numeric::interval_lib::detail::root_aux_dn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 243 · function

```
I::base_type boost::numeric::interval_lib::detail::root_aux_dn(typename I::base_type const & x,int k)
```

AST · строки 243–252

```
245 Операция — typedef typename I::base_type T;
246 Операция — typedef typename I::traits_type Policies;
247 Объявляет — typename Policies::rounding rnd;
248 Объявляет — T one(1);
249 Если (x > one)
249   Возвращает root_aux<I>(x, k).lower()
250 Если (x == one)
250   Возвращает one
251 Возвращает rnd.div_down(one, root_aux<I>(rnd.div_up(one, x), k).upper())
```

<a id="sym-1706216"></a>

## boost::numeric::interval_lib::detail::root_aux_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 255 · function

```
I::base_type boost::numeric::interval_lib::detail::root_aux_up(typename I::base_type const & x,int k)
```

AST · строки 255–264

```
257 Операция — typedef typename I::base_type T;
258 Операция — typedef typename I::traits_type Policies;
259 Объявляет — typename Policies::rounding rnd;
260 Объявляет — T one(1);
261 Если (x > one)
261   Возвращает root_aux<I>(x, k).upper()
262 Если (x == one)
262   Возвращает one
263 Возвращает rnd.div_up(one, root_aux<I>(rnd.div_down(one, x), k).lower())
```

<a id="sym-1706217"></a>

## boost::numeric::nth_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith2.hpp, строка 270 · function

```
interval<T,Policies> boost::numeric::nth_root(interval<T,Policies> const & x,int k)
```

AST · строки 270–299

```
272 Операция — typedef interval<T, Policies> I;
273 Если (interval_lib::detail::test_input(x))
273   Возвращает I::empty()
274 Вызывает assert(k > 0)
275 Если (k == 1)
275   Возвращает x
276 Операция — typedef typename interval_lib::unprotect<I>::type R;
277 Если (!interval_lib::user::is_pos(x.upper()))
278   Если (interval_lib::user::is_zero(x.upper()))
279     Объявляет — T zero(0);
280     Если (!(k & 1) || interval_lib::user::is_zero(x.lower()))
281       Возвращает I(zero, zero, true)
282     Иначе
283       Возвращает I(-interval_lib::detail::root_aux_up<R>(-x.lower(), k), zero, true)
284   Иначе
284     Если (!(k & 1))
285       Возвращает I::empty()
286     Иначе
287       Возвращает I(-interval_lib::detail::root_aux_up<R>(-x.lower(), k), -interval_lib::detail::root_aux_dn<R>(-x.upper(), k), true)
291 Объявляет — T u = interval_lib::detail::root_aux_up<R>(x.upper(), k);
292 Если (!interval_lib::user::is_pos(x.lower()))
293   Если (!(k & 1) || interval_lib::user::is_zero(x.lower()))
294     Возвращает I(static_cast<T>(0), u, true)
295   Иначе
296     Возвращает I(-interval_lib::detail::root_aux_up<R>(-x.lower(), k), u, true)
297 Иначе
298   Возвращает I(interval_lib::detail::root_aux_dn<R>(x.lower(), k), u, true)
```

<a id="sym-1706218"></a>

## boost::numeric::interval_lib::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith3.hpp, строка 26 · function

```
I boost::numeric::interval_lib::add(const typename I::base_type & x,const typename I::base_type & y)
```

AST · строки 26–33

```
28 Операция — typedef typename I::traits_type Policies;
29 Если (detail::test_input<typename I::base_type, Policies>(x, y))
30   Возвращает I::empty()
31 Объявляет — typename Policies::rounding rnd;
32 Возвращает I(rnd.add_down(x, y), rnd.add_up(x, y), true)
```

<a id="sym-1706219"></a>

## boost::numeric::interval_lib::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith3.hpp, строка 36 · function

```
I boost::numeric::interval_lib::sub(const typename I::base_type & x,const typename I::base_type & y)
```

AST · строки 36–43

```
38 Операция — typedef typename I::traits_type Policies;
39 Если (detail::test_input<typename I::base_type, Policies>(x, y))
40   Возвращает I::empty()
41 Объявляет — typename Policies::rounding rnd;
42 Возвращает I(rnd.sub_down(x, y), rnd.sub_up(x, y), true)
```

<a id="sym-1706220"></a>

## boost::numeric::interval_lib::mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith3.hpp, строка 46 · function

```
I boost::numeric::interval_lib::mul(const typename I::base_type & x,const typename I::base_type & y)
```

AST · строки 46–53

```
48 Операция — typedef typename I::traits_type Policies;
49 Если (detail::test_input<typename I::base_type, Policies>(x, y))
50   Возвращает I::empty()
51 Объявляет — typename Policies::rounding rnd;
52 Возвращает I(rnd.mul_down(x, y), rnd.mul_up(x, y), true)
```

<a id="sym-1706221"></a>

## boost::numeric::interval_lib::div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/arith3.hpp, строка 56 · function

```
I boost::numeric::interval_lib::div(const typename I::base_type & x,const typename I::base_type & y)
```

AST · строки 56–63

```
58 Операция — typedef typename I::traits_type Policies;
59 Если (detail::test_input<typename I::base_type, Policies>(x, y) || user::is_zero(y))
60   Возвращает I::empty()
61 Объявляет — typename Policies::rounding rnd;
62 Возвращает I(rnd.div_down(x, y), rnd.div_up(x, y), true)
```

<a id="sym-1706222"></a>

## boost::numeric::interval_lib::exception_create_empty::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 24 · function

```
void boost::numeric::interval_lib::exception_create_empty::operator ()()
```

AST · строки 24–27

```
26 Выбрасывает исключение — throw std::runtime_error("boost::interval: empty interval created");
```

<a id="sym-1706223"></a>

## boost::numeric::interval_lib::exception_invalid_number::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 32 · function

```
void boost::numeric::interval_lib::exception_invalid_number::operator ()()
```

AST · строки 32–35

```
34 Выбрасывает исключение — throw std::invalid_argument("boost::interval: invalid number");
```

<a id="sym-1706224"></a>

## boost::numeric::interval_lib::checking_base::pos_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 41 · function

```
T boost::numeric::interval_lib::checking_base::pos_inf()
```

AST · строки 41–45

```
43 Вызывает assert(std::numeric_limits<T>::has_infinity)
44 Возвращает std::numeric_limits<T>::infinity()
```

<a id="sym-1706225"></a>

## boost::numeric::interval_lib::checking_base::neg_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 46 · function

```
T boost::numeric::interval_lib::checking_base::neg_inf()
```

AST · строки 46–50

```
48 Вызывает assert(std::numeric_limits<T>::has_infinity)
49 Возвращает -std::numeric_limits<T>::infinity()
```

<a id="sym-1706226"></a>

## boost::numeric::interval_lib::checking_base::nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 51 · function

```
T boost::numeric::interval_lib::checking_base::nan()
```

AST · строки 51–55

```
53 Вызывает assert(std::numeric_limits<T>::has_quiet_NaN)
54 Возвращает std::numeric_limits<T>::quiet_NaN()
```

<a id="sym-1706227"></a>

## boost::numeric::interval_lib::checking_base::is_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 56 · function

```
bool boost::numeric::interval_lib::checking_base::is_nan(const T & x)
```

AST · строки 56–59

```
58 Возвращает std::numeric_limits<T>::has_quiet_NaN && (x != x)
```

<a id="sym-1706228"></a>

## boost::numeric::interval_lib::checking_base::empty_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 60 · function

```
T boost::numeric::interval_lib::checking_base::empty_lower()
```

AST · строки 60–64

```
62 Возвращает (std::numeric_limits<T>::has_quiet_NaN ? std::numeric_limits<T>::quiet_NaN() : static_cast<T>(1))
```

<a id="sym-1706229"></a>

## boost::numeric::interval_lib::checking_base::empty_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 65 · function

```
T boost::numeric::interval_lib::checking_base::empty_upper()
```

AST · строки 65–69

```
67 Возвращает (std::numeric_limits<T>::has_quiet_NaN ? std::numeric_limits<T>::quiet_NaN() : static_cast<T>(0))
```

<a id="sym-1706230"></a>

## boost::numeric::interval_lib::checking_base::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 70 · function

```
bool boost::numeric::interval_lib::checking_base::is_empty(const T & l,const T & u)
```

AST · строки 70–73

```
72 Возвращает !(l <= u)
```

<a id="sym-1706231"></a>

## boost::numeric::interval_lib::checking_no_empty::nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 80 · function

```
T boost::numeric::interval_lib::checking_no_empty::nan()
```

AST · строки 80–84

```
82 Вызывает assert(false)
83 Возвращает Checking::nan()
```

<a id="sym-1706232"></a>

## boost::numeric::interval_lib::checking_no_empty::empty_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 85 · function

```
T boost::numeric::interval_lib::checking_no_empty::empty_lower()
```

AST · строки 85–89

```
87 Вызывает Exception()()
88 Возвращает Checking::empty_lower()
```

<a id="sym-1706233"></a>

## boost::numeric::interval_lib::checking_no_empty::empty_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 90 · function

```
T boost::numeric::interval_lib::checking_no_empty::empty_upper()
```

AST · строки 90–94

```
92 Вызывает Exception()()
93 Возвращает Checking::empty_upper()
```

<a id="sym-1706234"></a>

## boost::numeric::interval_lib::checking_no_empty::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 95 · function

```
bool boost::numeric::interval_lib::checking_no_empty::is_empty(const T &,const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–98

```
97 Возвращает false
```

<a id="sym-1706235"></a>

## boost::numeric::interval_lib::checking_no_nan::is_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 104 · function

```
bool boost::numeric::interval_lib::checking_no_nan::is_nan(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–107

```
106 Возвращает false
```

<a id="sym-1706236"></a>

## boost::numeric::interval_lib::checking_catch_nan::is_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/checking.hpp, строка 114 · function

```
bool boost::numeric::interval_lib::checking_catch_nan::is_nan(const T & x)
```

AST · строки 114–118

```
116 Если (Checking::is_nan(x))
116   Вызывает Exception()()
117 Возвращает false
```

<a id="sym-1706237"></a>

## boost::numeric::interval_lib::compare::certain::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 23 · function

```
bool boost::numeric::interval_lib::compare::certain::operator <(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 23–27

```
25 Если (detail::test_input(x, y))
25   Выбрасывает исключение — throw comparison_error();
26 Возвращает x.upper() < y.lower()
```

<a id="sym-1706238"></a>

## boost::numeric::interval_lib::compare::certain::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 30 · function

```
bool boost::numeric::interval_lib::compare::certain::operator <(const interval<T,Policies> & x,const T & y)
```

AST · строки 30–34

```
32 Если (detail::test_input(x, y))
32   Выбрасывает исключение — throw comparison_error();
33 Возвращает x.upper() < y
```

<a id="sym-1706239"></a>

## boost::numeric::interval_lib::compare::certain::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 37 · function

```
bool boost::numeric::interval_lib::compare::certain::operator <=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 37–41

```
39 Если (detail::test_input(x, y))
39   Выбрасывает исключение — throw comparison_error();
40 Возвращает x.upper() <= y.lower()
```

<a id="sym-1706240"></a>

## boost::numeric::interval_lib::compare::certain::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 44 · function

```
bool boost::numeric::interval_lib::compare::certain::operator <=(const interval<T,Policies> & x,const T & y)
```

AST · строки 44–48

```
46 Если (detail::test_input(x, y))
46   Выбрасывает исключение — throw comparison_error();
47 Возвращает x.upper() <= y
```

<a id="sym-1706241"></a>

## boost::numeric::interval_lib::compare::certain::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 51 · function

```
bool boost::numeric::interval_lib::compare::certain::operator >(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 51–55

```
53 Если (detail::test_input(x, y))
53   Выбрасывает исключение — throw comparison_error();
54 Возвращает x.lower() > y.upper()
```

<a id="sym-1706242"></a>

## boost::numeric::interval_lib::compare::certain::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 58 · function

```
bool boost::numeric::interval_lib::compare::certain::operator >(const interval<T,Policies> & x,const T & y)
```

AST · строки 58–62

```
60 Если (detail::test_input(x, y))
60   Выбрасывает исключение — throw comparison_error();
61 Возвращает x.lower() > y
```

<a id="sym-1706243"></a>

## boost::numeric::interval_lib::compare::certain::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 65 · function

```
bool boost::numeric::interval_lib::compare::certain::operator >=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 65–69

```
67 Если (detail::test_input(x, y))
67   Выбрасывает исключение — throw comparison_error();
68 Возвращает x.lower() >= y.upper()
```

<a id="sym-1706244"></a>

## boost::numeric::interval_lib::compare::certain::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 72 · function

```
bool boost::numeric::interval_lib::compare::certain::operator >=(const interval<T,Policies> & x,const T & y)
```

AST · строки 72–76

```
74 Если (detail::test_input(x, y))
74   Выбрасывает исключение — throw comparison_error();
75 Возвращает x.lower() >= y
```

<a id="sym-1706245"></a>

## boost::numeric::interval_lib::compare::certain::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 79 · function

```
bool boost::numeric::interval_lib::compare::certain::operator ==(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 79–83

```
81 Если (detail::test_input(x, y))
81   Выбрасывает исключение — throw comparison_error();
82 Возвращает x.upper() == y.lower() && x.lower() == y.upper()
```

<a id="sym-1706246"></a>

## boost::numeric::interval_lib::compare::certain::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 86 · function

```
bool boost::numeric::interval_lib::compare::certain::operator ==(const interval<T,Policies> & x,const T & y)
```

AST · строки 86–90

```
88 Если (detail::test_input(x, y))
88   Выбрасывает исключение — throw comparison_error();
89 Возвращает x.upper() == y && x.lower() == y
```

<a id="sym-1706247"></a>

## boost::numeric::interval_lib::compare::certain::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 93 · function

```
bool boost::numeric::interval_lib::compare::certain::operator !=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 93–97

```
95 Если (detail::test_input(x, y))
95   Выбрасывает исключение — throw comparison_error();
96 Возвращает x.upper() < y.lower() || x.lower() > y.upper()
```

<a id="sym-1706248"></a>

## boost::numeric::interval_lib::compare::certain::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/certain.hpp, строка 100 · function

```
bool boost::numeric::interval_lib::compare::certain::operator !=(const interval<T,Policies> & x,const T & y)
```

AST · строки 100–104

```
102 Если (detail::test_input(x, y))
102   Выбрасывает исключение — throw comparison_error();
103 Возвращает x.upper() < y || x.lower() > y
```

<a id="sym-1706249"></a>

## boost::numeric::interval_lib::cerlt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 25 · function

```
bool boost::numeric::interval_lib::cerlt(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 25–28

```
27 Возвращает x.upper() < y.lower()
```

<a id="sym-1706250"></a>

## boost::numeric::interval_lib::cerlt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 31 · function

```
bool boost::numeric::interval_lib::cerlt(const interval<T,Policies> & x,const T & y)
```

AST · строки 31–34

```
33 Возвращает x.upper() < y
```

<a id="sym-1706251"></a>

## boost::numeric::interval_lib::cerlt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 37 · function

```
bool boost::numeric::interval_lib::cerlt(const T & x,const interval<T,Policies> & y)
```

AST · строки 37–40

```
39 Возвращает x < y.lower()
```

<a id="sym-1706252"></a>

## boost::numeric::interval_lib::cerle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 43 · function

```
bool boost::numeric::interval_lib::cerle(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 43–46

```
45 Возвращает x.upper() <= y.lower()
```

<a id="sym-1706253"></a>

## boost::numeric::interval_lib::cerle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 49 · function

```
bool boost::numeric::interval_lib::cerle(const interval<T,Policies> & x,const T & y)
```

AST · строки 49–52

```
51 Возвращает x.upper() <= y
```

<a id="sym-1706254"></a>

## boost::numeric::interval_lib::cerle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 55 · function

```
bool boost::numeric::interval_lib::cerle(const T & x,const interval<T,Policies> & y)
```

AST · строки 55–58

```
57 Возвращает x <= y.lower()
```

<a id="sym-1706255"></a>

## boost::numeric::interval_lib::cergt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 61 · function

```
bool boost::numeric::interval_lib::cergt(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 61–64

```
63 Возвращает x.lower() > y.upper()
```

<a id="sym-1706256"></a>

## boost::numeric::interval_lib::cergt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 67 · function

```
bool boost::numeric::interval_lib::cergt(const interval<T,Policies> & x,const T & y)
```

AST · строки 67–70

```
69 Возвращает x.lower() > y
```

<a id="sym-1706257"></a>

## boost::numeric::interval_lib::cergt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 73 · function

```
bool boost::numeric::interval_lib::cergt(const T & x,const interval<T,Policies> & y)
```

AST · строки 73–76

```
75 Возвращает x > y.upper()
```

<a id="sym-1706258"></a>

## boost::numeric::interval_lib::cerge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 79 · function

```
bool boost::numeric::interval_lib::cerge(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 79–82

```
81 Возвращает x.lower() >= y.upper()
```

<a id="sym-1706259"></a>

## boost::numeric::interval_lib::cerge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 85 · function

```
bool boost::numeric::interval_lib::cerge(const interval<T,Policies> & x,const T & y)
```

AST · строки 85–88

```
87 Возвращает x.lower() >= y
```

<a id="sym-1706260"></a>

## boost::numeric::interval_lib::cerge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 91 · function

```
bool boost::numeric::interval_lib::cerge(const T & x,const interval<T,Policies> & y)
```

AST · строки 91–94

```
93 Возвращает x >= y.upper()
```

<a id="sym-1706261"></a>

## boost::numeric::interval_lib::cereq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 97 · function

```
bool boost::numeric::interval_lib::cereq(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 97–100

```
99 Возвращает x.lower() == y.upper() && y.lower() == x.upper()
```

<a id="sym-1706262"></a>

## boost::numeric::interval_lib::cereq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 103 · function

```
bool boost::numeric::interval_lib::cereq(const interval<T,Policies> & x,const T & y)
```

AST · строки 103–106

```
105 Возвращает x.lower() == y && x.upper() == y
```

<a id="sym-1706263"></a>

## boost::numeric::interval_lib::cereq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 109 · function

```
bool boost::numeric::interval_lib::cereq(const T & x,const interval<T,Policies> & y)
```

AST · строки 109–112

```
111 Возвращает x == y.lower() && x == y.upper()
```

<a id="sym-1706264"></a>

## boost::numeric::interval_lib::cerne

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 115 · function

```
bool boost::numeric::interval_lib::cerne(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 115–118

```
117 Возвращает x.upper() < y.lower() || y.upper() < x.lower()
```

<a id="sym-1706265"></a>

## boost::numeric::interval_lib::cerne

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 121 · function

```
bool boost::numeric::interval_lib::cerne(const interval<T,Policies> & x,const T & y)
```

AST · строки 121–124

```
123 Возвращает x.upper() < y || y < x.lower()
```

<a id="sym-1706266"></a>

## boost::numeric::interval_lib::cerne

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 127 · function

```
bool boost::numeric::interval_lib::cerne(const T & x,const interval<T,Policies> & y)
```

AST · строки 127–130

```
129 Возвращает x < y.lower() || y.upper() < x
```

<a id="sym-1706267"></a>

## boost::numeric::interval_lib::poslt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 137 · function

```
bool boost::numeric::interval_lib::poslt(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 137–140

```
139 Возвращает x.lower() < y.upper()
```

<a id="sym-1706268"></a>

## boost::numeric::interval_lib::poslt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 143 · function

```
bool boost::numeric::interval_lib::poslt(const interval<T,Policies> & x,const T & y)
```

AST · строки 143–146

```
145 Возвращает x.lower() < y
```

<a id="sym-1706269"></a>

## boost::numeric::interval_lib::poslt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 149 · function

```
bool boost::numeric::interval_lib::poslt(const T & x,const interval<T,Policies> & y)
```

AST · строки 149–152

```
151 Возвращает x < y.upper()
```

<a id="sym-1706270"></a>

## boost::numeric::interval_lib::posle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 155 · function

```
bool boost::numeric::interval_lib::posle(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 155–158

```
157 Возвращает x.lower() <= y.upper()
```

<a id="sym-1706271"></a>

## boost::numeric::interval_lib::posle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 161 · function

```
bool boost::numeric::interval_lib::posle(const interval<T,Policies> & x,const T & y)
```

AST · строки 161–164

```
163 Возвращает x.lower() <= y
```

<a id="sym-1706272"></a>

## boost::numeric::interval_lib::posle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 167 · function

```
bool boost::numeric::interval_lib::posle(const T & x,const interval<T,Policies> & y)
```

AST · строки 167–170

```
169 Возвращает x <= y.upper()
```

<a id="sym-1706273"></a>

## boost::numeric::interval_lib::posgt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 173 · function

```
bool boost::numeric::interval_lib::posgt(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 173–176

```
175 Возвращает x.upper() > y.lower()
```

<a id="sym-1706274"></a>

## boost::numeric::interval_lib::posgt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 179 · function

```
bool boost::numeric::interval_lib::posgt(const interval<T,Policies> & x,const T & y)
```

AST · строки 179–182

```
181 Возвращает x.upper() > y
```

<a id="sym-1706275"></a>

## boost::numeric::interval_lib::posgt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 185 · function

```
bool boost::numeric::interval_lib::posgt(const T & x,const interval<T,Policies> & y)
```

AST · строки 185–188

```
187 Возвращает x > y.lower()
```

<a id="sym-1706276"></a>

## boost::numeric::interval_lib::posge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 191 · function

```
bool boost::numeric::interval_lib::posge(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 191–194

```
193 Возвращает x.upper() >= y.lower()
```

<a id="sym-1706277"></a>

## boost::numeric::interval_lib::posge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 197 · function

```
bool boost::numeric::interval_lib::posge(const interval<T,Policies> & x,const T & y)
```

AST · строки 197–200

```
199 Возвращает x.upper() >= y
```

<a id="sym-1706278"></a>

## boost::numeric::interval_lib::posge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 203 · function

```
bool boost::numeric::interval_lib::posge(const T & x,const interval<T,Policies> & y)
```

AST · строки 203–206

```
205 Возвращает x >= y.lower()
```

<a id="sym-1706279"></a>

## boost::numeric::interval_lib::poseq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 209 · function

```
bool boost::numeric::interval_lib::poseq(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 209–212

```
211 Возвращает x.upper() >= y.lower() && y.upper() >= x.lower()
```

<a id="sym-1706280"></a>

## boost::numeric::interval_lib::poseq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 215 · function

```
bool boost::numeric::interval_lib::poseq(const interval<T,Policies> & x,const T & y)
```

AST · строки 215–218

```
217 Возвращает x.upper() >= y && y >= x.lower()
```

<a id="sym-1706281"></a>

## boost::numeric::interval_lib::poseq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 221 · function

```
bool boost::numeric::interval_lib::poseq(const T & x,const interval<T,Policies> & y)
```

AST · строки 221–224

```
223 Возвращает x >= y.lower() && y.upper() >= x
```

<a id="sym-1706282"></a>

## boost::numeric::interval_lib::posne

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 227 · function

```
bool boost::numeric::interval_lib::posne(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 227–230

```
229 Возвращает x.upper() != y.lower() || y.upper() != x.lower()
```

<a id="sym-1706283"></a>

## boost::numeric::interval_lib::posne

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 233 · function

```
bool boost::numeric::interval_lib::posne(const interval<T,Policies> & x,const T & y)
```

AST · строки 233–236

```
235 Возвращает x.upper() != y || y != x.lower()
```

<a id="sym-1706284"></a>

## boost::numeric::interval_lib::posne

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/explicit.hpp, строка 239 · function

```
bool boost::numeric::interval_lib::posne(const T & x,const interval<T,Policies> & y)
```

AST · строки 239–242

```
241 Возвращает x != y.lower() || y.upper() != x
```

<a id="sym-1706285"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 23 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator <(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 23–29

```
25 Если (detail::test_input(x, y))
25   Выбрасывает исключение — throw comparison_error();
26 Объявляет — const T& xl = x.lower();
27 Объявляет — const T& yl = y.lower();
28 Возвращает xl < yl || (xl == yl && x.upper() < y.upper())
```

<a id="sym-1706286"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 32 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator <(const interval<T,Policies> & x,const T & y)
```

AST · строки 32–36

```
34 Если (detail::test_input(x, y))
34   Выбрасывает исключение — throw comparison_error();
35 Возвращает x.lower() < y
```

<a id="sym-1706287"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 39 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator <=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 39–45

```
41 Если (detail::test_input(x, y))
41   Выбрасывает исключение — throw comparison_error();
42 Объявляет — const T& xl = x.lower();
43 Объявляет — const T& yl = y.lower();
44 Возвращает xl < yl || (xl == yl && x.upper() <= y.upper())
```

<a id="sym-1706288"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 48 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator <=(const interval<T,Policies> & x,const T & y)
```

AST · строки 48–53

```
50 Если (detail::test_input(x, y))
50   Выбрасывает исключение — throw comparison_error();
51 Объявляет — const T& xl = x.lower();
52 Возвращает xl < y || (xl == y && x.upper() <= y)
```

<a id="sym-1706289"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 56 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator >(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 56–62

```
58 Если (detail::test_input(x, y))
58   Выбрасывает исключение — throw comparison_error();
59 Объявляет — const T& xl = x.lower();
60 Объявляет — const T& yl = y.lower();
61 Возвращает xl > yl || (xl == yl && x.upper() > y.upper())
```

<a id="sym-1706290"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 65 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator >(const interval<T,Policies> & x,const T & y)
```

AST · строки 65–70

```
67 Если (detail::test_input(x, y))
67   Выбрасывает исключение — throw comparison_error();
68 Объявляет — const T& xl = x.lower();
69 Возвращает xl > y || (xl == y && x.upper() > y)
```

<a id="sym-1706291"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 73 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator >=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 73–79

```
75 Если (detail::test_input(x, y))
75   Выбрасывает исключение — throw comparison_error();
76 Объявляет — const T& xl = x.lower();
77 Объявляет — const T& yl = y.lower();
78 Возвращает xl > yl || (xl == yl && x.upper() >= y.upper())
```

<a id="sym-1706292"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 82 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator >=(const interval<T,Policies> & x,const T & y)
```

AST · строки 82–86

```
84 Если (detail::test_input(x, y))
84   Выбрасывает исключение — throw comparison_error();
85 Возвращает x.lower() >= y
```

<a id="sym-1706293"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 89 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator ==(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 89–93

```
91 Если (detail::test_input(x, y))
91   Выбрасывает исключение — throw comparison_error();
92 Возвращает x.lower() == y.lower() && x.upper() == y.upper()
```

<a id="sym-1706294"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 96 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator ==(const interval<T,Policies> & x,const T & y)
```

AST · строки 96–100

```
98 Если (detail::test_input(x, y))
98   Выбрасывает исключение — throw comparison_error();
99 Возвращает x.lower() == y && x.upper() == y
```

<a id="sym-1706295"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 103 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator !=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 103–107

```
105 Если (detail::test_input(x, y))
105   Выбрасывает исключение — throw comparison_error();
106 Возвращает x.lower() != y.lower() || x.upper() != y.upper()
```

<a id="sym-1706296"></a>

## boost::numeric::interval_lib::compare::lexicographic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/lexicographic.hpp, строка 110 · function

```
bool boost::numeric::interval_lib::compare::lexicographic::operator !=(const interval<T,Policies> & x,const T & y)
```

AST · строки 110–114

```
112 Если (detail::test_input(x, y))
112   Выбрасывает исключение — throw comparison_error();
113 Возвращает x.lower() != y || x.upper() != y
```

<a id="sym-1706297"></a>

## boost::numeric::interval_lib::compare::possible::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 23 · function

```
bool boost::numeric::interval_lib::compare::possible::operator <(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 23–27

```
25 Если (detail::test_input(x, y))
25   Выбрасывает исключение — throw comparison_error();
26 Возвращает x.lower() < y.upper()
```

<a id="sym-1706298"></a>

## boost::numeric::interval_lib::compare::possible::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 30 · function

```
bool boost::numeric::interval_lib::compare::possible::operator <(const interval<T,Policies> & x,const T & y)
```

AST · строки 30–34

```
32 Если (detail::test_input(x, y))
32   Выбрасывает исключение — throw comparison_error();
33 Возвращает x.lower() < y
```

<a id="sym-1706299"></a>

## boost::numeric::interval_lib::compare::possible::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 37 · function

```
bool boost::numeric::interval_lib::compare::possible::operator <=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 37–41

```
39 Если (detail::test_input(x, y))
39   Выбрасывает исключение — throw comparison_error();
40 Возвращает x.lower() <= y.upper()
```

<a id="sym-1706300"></a>

## boost::numeric::interval_lib::compare::possible::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 44 · function

```
bool boost::numeric::interval_lib::compare::possible::operator <=(const interval<T,Policies> & x,const T & y)
```

AST · строки 44–48

```
46 Если (detail::test_input(x, y))
46   Выбрасывает исключение — throw comparison_error();
47 Возвращает x.lower() <= y
```

<a id="sym-1706301"></a>

## boost::numeric::interval_lib::compare::possible::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 51 · function

```
bool boost::numeric::interval_lib::compare::possible::operator >(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 51–55

```
53 Если (detail::test_input(x, y))
53   Выбрасывает исключение — throw comparison_error();
54 Возвращает x.upper() > y.lower()
```

<a id="sym-1706302"></a>

## boost::numeric::interval_lib::compare::possible::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 58 · function

```
bool boost::numeric::interval_lib::compare::possible::operator >(const interval<T,Policies> & x,const T & y)
```

AST · строки 58–62

```
60 Если (detail::test_input(x, y))
60   Выбрасывает исключение — throw comparison_error();
61 Возвращает x.upper() > y
```

<a id="sym-1706303"></a>

## boost::numeric::interval_lib::compare::possible::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 65 · function

```
bool boost::numeric::interval_lib::compare::possible::operator >=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 65–69

```
67 Если (detail::test_input(x, y))
67   Выбрасывает исключение — throw comparison_error();
68 Возвращает x.upper() >= y.lower()
```

<a id="sym-1706304"></a>

## boost::numeric::interval_lib::compare::possible::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 72 · function

```
bool boost::numeric::interval_lib::compare::possible::operator >=(const interval<T,Policies> & x,const T & y)
```

AST · строки 72–76

```
74 Если (detail::test_input(x, y))
74   Выбрасывает исключение — throw comparison_error();
75 Возвращает x.upper() >= y
```

<a id="sym-1706305"></a>

## boost::numeric::interval_lib::compare::possible::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 79 · function

```
bool boost::numeric::interval_lib::compare::possible::operator ==(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 79–83

```
81 Если (detail::test_input(x, y))
81   Выбрасывает исключение — throw comparison_error();
82 Возвращает x.lower() <= y.upper() && x.upper() >= y.lower()
```

<a id="sym-1706306"></a>

## boost::numeric::interval_lib::compare::possible::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 86 · function

```
bool boost::numeric::interval_lib::compare::possible::operator ==(const interval<T,Policies> & x,const T & y)
```

AST · строки 86–90

```
88 Если (detail::test_input(x, y))
88   Выбрасывает исключение — throw comparison_error();
89 Возвращает x.lower() <= y && x.upper() >= y
```

<a id="sym-1706307"></a>

## boost::numeric::interval_lib::compare::possible::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 93 · function

```
bool boost::numeric::interval_lib::compare::possible::operator !=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 93–97

```
95 Если (detail::test_input(x, y))
95   Выбрасывает исключение — throw comparison_error();
96 Возвращает x.lower() != y.upper() || x.upper() != y.lower()
```

<a id="sym-1706308"></a>

## boost::numeric::interval_lib::compare::possible::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/possible.hpp, строка 100 · function

```
bool boost::numeric::interval_lib::compare::possible::operator !=(const interval<T,Policies> & x,const T & y)
```

AST · строки 100–104

```
102 Если (detail::test_input(x, y))
102   Выбрасывает исключение — throw comparison_error();
103 Возвращает x.lower() != y || x.upper() != y
```

<a id="sym-1706309"></a>

## boost::numeric::interval_lib::compare::set::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 24 · function

```
bool boost::numeric::interval_lib::compare::set::operator <(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

Возвращает результат proper_subset с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает proper_subset(x, y)
```

<a id="sym-1706310"></a>

## boost::numeric::interval_lib::compare::set::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 30 · function

```
bool boost::numeric::interval_lib::compare::set::operator <(const interval<T,Policies> &,const T &)
```

AST · строки 30–33

```
32 Выбрасывает исключение — throw comparison_error();
```

<a id="sym-1706311"></a>

## boost::numeric::interval_lib::compare::set::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 36 · function

```
bool boost::numeric::interval_lib::compare::set::operator <=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

Возвращает результат subset с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает subset(x, y)
```

<a id="sym-1706312"></a>

## boost::numeric::interval_lib::compare::set::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 42 · function

```
bool boost::numeric::interval_lib::compare::set::operator <=(const interval<T,Policies> &,const T &)
```

AST · строки 42–45

```
44 Выбрасывает исключение — throw comparison_error();
```

<a id="sym-1706313"></a>

## boost::numeric::interval_lib::compare::set::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 48 · function

```
bool boost::numeric::interval_lib::compare::set::operator >(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

Возвращает результат proper_subset с аргументами y, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает proper_subset(y, x)
```

<a id="sym-1706314"></a>

## boost::numeric::interval_lib::compare::set::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 54 · function

```
bool boost::numeric::interval_lib::compare::set::operator >(const interval<T,Policies> &,const T &)
```

AST · строки 54–57

```
56 Выбрасывает исключение — throw comparison_error();
```

<a id="sym-1706315"></a>

## boost::numeric::interval_lib::compare::set::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 60 · function

```
bool boost::numeric::interval_lib::compare::set::operator >=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

Возвращает результат subset с аргументами y, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает subset(y, x)
```

<a id="sym-1706316"></a>

## boost::numeric::interval_lib::compare::set::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 66 · function

```
bool boost::numeric::interval_lib::compare::set::operator >=(const interval<T,Policies> &,const T &)
```

AST · строки 66–69

```
68 Выбрасывает исключение — throw comparison_error();
```

<a id="sym-1706317"></a>

## boost::numeric::interval_lib::compare::set::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 72 · function

```
bool boost::numeric::interval_lib::compare::set::operator ==(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

Возвращает результат equal с аргументами y, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает equal(y, x)
```

<a id="sym-1706318"></a>

## boost::numeric::interval_lib::compare::set::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 78 · function

```
bool boost::numeric::interval_lib::compare::set::operator ==(const interval<T,Policies> &,const T &)
```

AST · строки 78–81

```
80 Выбрасывает исключение — throw comparison_error();
```

<a id="sym-1706319"></a>

## boost::numeric::interval_lib::compare::set::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 84 · function

```
bool boost::numeric::interval_lib::compare::set::operator !=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 84–87

```
86 Возвращает !equal(y, x)
```

<a id="sym-1706320"></a>

## boost::numeric::interval_lib::compare::set::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/set.hpp, строка 90 · function

```
bool boost::numeric::interval_lib::compare::set::operator !=(const interval<T,Policies> &,const T &)
```

AST · строки 90–93

```
92 Выбрасывает исключение — throw comparison_error();
```

<a id="sym-1706321"></a>

## boost::numeric::interval_lib::compare::tribool::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 24 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator <(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 24–30

```
26 Если (detail::test_input(x, y))
26   Выбрасывает исключение — throw comparison_error();
27 Если (x.upper() < y.lower())
27   Возвращает true
28 Если (x.lower() >= y.upper())
28   Возвращает false
29 Возвращает logic::indeterminate
```

<a id="sym-1706322"></a>

## boost::numeric::interval_lib::compare::tribool::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 33 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator <(const interval<T,Policies> & x,const T & y)
```

AST · строки 33–39

```
35 Если (detail::test_input(x, y))
35   Выбрасывает исключение — throw comparison_error();
36 Если (x.upper() < y)
36   Возвращает true
37 Если (x.lower() >= y)
37   Возвращает false
38 Возвращает logic::indeterminate
```

<a id="sym-1706323"></a>

## boost::numeric::interval_lib::compare::tribool::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 42 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator <=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 42–48

```
44 Если (detail::test_input(x, y))
44   Выбрасывает исключение — throw comparison_error();
45 Если (x.upper() <= y.lower())
45   Возвращает true
46 Если (x.lower() > y.upper())
46   Возвращает false
47 Возвращает logic::indeterminate
```

<a id="sym-1706324"></a>

## boost::numeric::interval_lib::compare::tribool::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 51 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator <=(const interval<T,Policies> & x,const T & y)
```

AST · строки 51–57

```
53 Если (detail::test_input(x, y))
53   Выбрасывает исключение — throw comparison_error();
54 Если (x.upper() <= y)
54   Возвращает true
55 Если (x.lower() > y)
55   Возвращает false
56 Возвращает logic::indeterminate
```

<a id="sym-1706325"></a>

## boost::numeric::interval_lib::compare::tribool::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 60 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator >(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 60–66

```
62 Если (detail::test_input(x, y))
62   Выбрасывает исключение — throw comparison_error();
63 Если (x.lower() > y.upper())
63   Возвращает true
64 Если (x.upper() <= y.lower())
64   Возвращает false
65 Возвращает logic::indeterminate
```

<a id="sym-1706326"></a>

## boost::numeric::interval_lib::compare::tribool::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 69 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator >(const interval<T,Policies> & x,const T & y)
```

AST · строки 69–75

```
71 Если (detail::test_input(x, y))
71   Выбрасывает исключение — throw comparison_error();
72 Если (x.lower() > y)
72   Возвращает true
73 Если (x.upper() <= y)
73   Возвращает false
74 Возвращает logic::indeterminate
```

<a id="sym-1706327"></a>

## boost::numeric::interval_lib::compare::tribool::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 78 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator >=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 78–84

```
80 Если (detail::test_input(x, y))
80   Выбрасывает исключение — throw comparison_error();
81 Если (x.lower() >= y.upper())
81   Возвращает true
82 Если (x.upper() < y.lower())
82   Возвращает false
83 Возвращает logic::indeterminate
```

<a id="sym-1706328"></a>

## boost::numeric::interval_lib::compare::tribool::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 87 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator >=(const interval<T,Policies> & x,const T & y)
```

AST · строки 87–93

```
89 Если (detail::test_input(x, y))
89   Выбрасывает исключение — throw comparison_error();
90 Если (x.lower() >= y)
90   Возвращает true
91 Если (x.upper() < y)
91   Возвращает false
92 Возвращает logic::indeterminate
```

<a id="sym-1706329"></a>

## boost::numeric::interval_lib::compare::tribool::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 96 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator ==(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 96–102

```
98 Если (detail::test_input(x, y))
98   Выбрасывает исключение — throw comparison_error();
99 Если (x.upper() == y.lower() && x.lower() == y.upper())
99   Возвращает true
100 Если (x.upper() < y.lower() || x.lower() > y.upper())
100   Возвращает false
101 Возвращает logic::indeterminate
```

<a id="sym-1706330"></a>

## boost::numeric::interval_lib::compare::tribool::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 105 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator ==(const interval<T,Policies> & x,const T & y)
```

AST · строки 105–111

```
107 Если (detail::test_input(x, y))
107   Выбрасывает исключение — throw comparison_error();
108 Если (x.upper() == y && x.lower() == y)
108   Возвращает true
109 Если (x.upper() < y || x.lower() > y)
109   Возвращает false
110 Возвращает logic::indeterminate
```

<a id="sym-1706331"></a>

## boost::numeric::interval_lib::compare::tribool::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 114 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator !=(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 114–120

```
116 Если (detail::test_input(x, y))
116   Выбрасывает исключение — throw comparison_error();
117 Если (x.upper() < y.lower() || x.lower() > y.upper())
117   Возвращает true
118 Если (x.upper() == y.lower() && x.lower() == y.upper())
118   Возвращает false
119 Возвращает logic::indeterminate
```

<a id="sym-1706332"></a>

## boost::numeric::interval_lib::compare::tribool::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/compare/tribool.hpp, строка 123 · function

```
logic::tribool boost::numeric::interval_lib::compare::tribool::operator !=(const interval<T,Policies> & x,const T & y)
```

AST · строки 123–129

```
125 Если (detail::test_input(x, y))
125   Выбрасывает исключение — throw comparison_error();
126 Если (x.upper() < y || x.lower() > y)
126   Возвращает true
127 Если (x.upper() == y && x.lower() == y)
127   Возвращает false
128 Возвращает logic::indeterminate
```

<a id="sym-1706333"></a>

## boost::numeric::interval_lib::constants::pi_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 27 · function

```
T boost::numeric::interval_lib::constants::pi_lower()
```

AST · строки 27–27

```
27 Возвращает 3
```

<a id="sym-1706334"></a>

## boost::numeric::interval_lib::constants::pi_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 28 · function

```
T boost::numeric::interval_lib::constants::pi_upper()
```

AST · строки 28–28

```
28 Возвращает 4
```

<a id="sym-1706335"></a>

## boost::numeric::interval_lib::constants::pi_half_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 29 · function

```
T boost::numeric::interval_lib::constants::pi_half_lower()
```

AST · строки 29–29

```
29 Возвращает 1
```

<a id="sym-1706336"></a>

## boost::numeric::interval_lib::constants::pi_half_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 30 · function

```
T boost::numeric::interval_lib::constants::pi_half_upper()
```

AST · строки 30–30

```
30 Возвращает 2
```

<a id="sym-1706337"></a>

## boost::numeric::interval_lib::constants::pi_twice_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 31 · function

```
T boost::numeric::interval_lib::constants::pi_twice_lower()
```

AST · строки 31–31

```
31 Возвращает 6
```

<a id="sym-1706338"></a>

## boost::numeric::interval_lib::constants::pi_twice_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 32 · function

```
T boost::numeric::interval_lib::constants::pi_twice_upper()
```

AST · строки 32–32

```
32 Возвращает 7
```

<a id="sym-1706339"></a>

## boost::numeric::interval_lib::constants::pi_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 34 · function

```
float boost::numeric::interval_lib::constants::pi_lower()
```

AST · строки 34–34

```
34 Возвращает pi_f_l
```

<a id="sym-1706340"></a>

## boost::numeric::interval_lib::constants::pi_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 35 · function

```
float boost::numeric::interval_lib::constants::pi_upper()
```

AST · строки 35–35

```
35 Возвращает pi_f_u
```

<a id="sym-1706341"></a>

## boost::numeric::interval_lib::constants::pi_half_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 36 · function

```
float boost::numeric::interval_lib::constants::pi_half_lower()
```

AST · строки 36–36

```
36 Возвращает pi_f_l / 2
```

<a id="sym-1706342"></a>

## boost::numeric::interval_lib::constants::pi_half_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 37 · function

```
float boost::numeric::interval_lib::constants::pi_half_upper()
```

AST · строки 37–37

```
37 Возвращает pi_f_u / 2
```

<a id="sym-1706343"></a>

## boost::numeric::interval_lib::constants::pi_twice_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 38 · function

```
float boost::numeric::interval_lib::constants::pi_twice_lower()
```

AST · строки 38–38

```
38 Возвращает pi_f_l * 2
```

<a id="sym-1706344"></a>

## boost::numeric::interval_lib::constants::pi_twice_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 39 · function

```
float boost::numeric::interval_lib::constants::pi_twice_upper()
```

AST · строки 39–39

```
39 Возвращает pi_f_u * 2
```

<a id="sym-1706345"></a>

## boost::numeric::interval_lib::constants::pi_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 41 · function

```
double boost::numeric::interval_lib::constants::pi_lower()
```

AST · строки 41–41

```
41 Возвращает pi_d_l
```

<a id="sym-1706346"></a>

## boost::numeric::interval_lib::constants::pi_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 42 · function

```
double boost::numeric::interval_lib::constants::pi_upper()
```

AST · строки 42–42

```
42 Возвращает pi_d_u
```

<a id="sym-1706347"></a>

## boost::numeric::interval_lib::constants::pi_half_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 43 · function

```
double boost::numeric::interval_lib::constants::pi_half_lower()
```

AST · строки 43–43

```
43 Возвращает pi_d_l / 2
```

<a id="sym-1706348"></a>

## boost::numeric::interval_lib::constants::pi_half_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 44 · function

```
double boost::numeric::interval_lib::constants::pi_half_upper()
```

AST · строки 44–44

```
44 Возвращает pi_d_u / 2
```

<a id="sym-1706349"></a>

## boost::numeric::interval_lib::constants::pi_twice_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 45 · function

```
double boost::numeric::interval_lib::constants::pi_twice_lower()
```

AST · строки 45–45

```
45 Возвращает pi_d_l * 2
```

<a id="sym-1706350"></a>

## boost::numeric::interval_lib::constants::pi_twice_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 46 · function

```
double boost::numeric::interval_lib::constants::pi_twice_upper()
```

AST · строки 46–46

```
46 Возвращает pi_d_u * 2
```

<a id="sym-1706351"></a>

## boost::numeric::interval_lib::constants::pi_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 48 · function

```
long double boost::numeric::interval_lib::constants::pi_lower()
```

AST · строки 48–48

```
48 Возвращает pi_d_l
```

<a id="sym-1706352"></a>

## boost::numeric::interval_lib::constants::pi_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 49 · function

```
long double boost::numeric::interval_lib::constants::pi_upper()
```

AST · строки 49–49

```
49 Возвращает pi_d_u
```

<a id="sym-1706353"></a>

## boost::numeric::interval_lib::constants::pi_half_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 50 · function

```
long double boost::numeric::interval_lib::constants::pi_half_lower()
```

AST · строки 50–50

```
50 Возвращает pi_d_l / 2
```

<a id="sym-1706354"></a>

## boost::numeric::interval_lib::constants::pi_half_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 51 · function

```
long double boost::numeric::interval_lib::constants::pi_half_upper()
```

AST · строки 51–51

```
51 Возвращает pi_d_u / 2
```

<a id="sym-1706355"></a>

## boost::numeric::interval_lib::constants::pi_twice_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 52 · function

```
long double boost::numeric::interval_lib::constants::pi_twice_lower()
```

AST · строки 52–52

```
52 Возвращает pi_d_l * 2
```

<a id="sym-1706356"></a>

## boost::numeric::interval_lib::constants::pi_twice_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 53 · function

```
long double boost::numeric::interval_lib::constants::pi_twice_upper()
```

AST · строки 53–53

```
53 Возвращает pi_d_u * 2
```

<a id="sym-1706357"></a>

## boost::numeric::interval_lib::pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 58 · function

```
I boost::numeric::interval_lib::pi()
```

AST · строки 58–63

```
60 Операция — typedef typename I::base_type T;
61 Возвращает I(constants::pi_lower<T>(), constants::pi_upper<T>(), true)
```

<a id="sym-1706358"></a>

## boost::numeric::interval_lib::pi_half

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 66 · function

```
I boost::numeric::interval_lib::pi_half()
```

AST · строки 66–71

```
68 Операция — typedef typename I::base_type T;
69 Возвращает I(constants::pi_half_lower<T>(), constants::pi_half_upper<T>(), true)
```

<a id="sym-1706359"></a>

## boost::numeric::interval_lib::pi_twice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/constants.hpp, строка 74 · function

```
I boost::numeric::interval_lib::pi_twice()
```

AST · строки 74–79

```
76 Операция — typedef typename I::base_type T;
77 Возвращает I(constants::pi_twice_lower<T>(), constants::pi_twice_upper<T>(), true)
```

<a id="sym-1706360"></a>

## boost::numeric::interval_lib::detail::alpha_rounding_control::set_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 43 · function

```
void boost::numeric::interval_lib::detail::alpha_rounding_control::set_rounding_mode(const rounding_mode mode)
```

AST · строки 43–44

```
44 Операция — __asm__ __volatile__ ("mt_fpcr %0" : : "f"(mode))
```

<a id="sym-1706361"></a>

## boost::numeric::interval_lib::detail::alpha_rounding_control::get_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 46 · function

```
void boost::numeric::interval_lib::detail::alpha_rounding_control::get_rounding_mode(rounding_mode & mode)
```

AST · строки 46–47

```
47 Операция — __asm__ __volatile__ ("mf_fpcr %0" : "=f"(mode))
```

<a id="sym-1706362"></a>

## boost::numeric::interval_lib::detail::alpha_rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 49 · function

```
void boost::numeric::interval_lib::detail::alpha_rounding_control::downward()
```

Передаёт управление set_rounding_mode с аргументами mode_downward.dmode. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает set_rounding_mode(mode_downward.dmode)
```

<a id="sym-1706363"></a>

## boost::numeric::interval_lib::detail::alpha_rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 50 · function

```
void boost::numeric::interval_lib::detail::alpha_rounding_control::upward()
```

Передаёт управление set_rounding_mode с аргументами mode_upward.dmode. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает set_rounding_mode(mode_upward.dmode)
```

<a id="sym-1706364"></a>

## boost::numeric::interval_lib::detail::alpha_rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 51 · function

```
void boost::numeric::interval_lib::detail::alpha_rounding_control::to_nearest()
```

Передаёт управление set_rounding_mode с аргументами mode_to_nearest.dmode. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает set_rounding_mode(mode_to_nearest.dmode)
```

<a id="sym-1706365"></a>

## boost::numeric::interval_lib::detail::alpha_rounding_control::toward_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 52 · function

```
void boost::numeric::interval_lib::detail::alpha_rounding_control::toward_zero()
```

Передаёт управление set_rounding_mode с аргументами mode_toward_zero.dmode. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает set_rounding_mode(mode_toward_zero.dmode)
```

<a id="sym-1706366"></a>

## boost::numeric::interval_lib::rintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 76 · prototype

```
float boost::numeric::interval_lib::rintf(float)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706367"></a>

## boost::numeric::interval_lib::rint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 77 · prototype

```
double boost::numeric::interval_lib::rint(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706368"></a>

## boost::numeric::interval_lib::rintl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 78 · prototype

```
long double boost::numeric::interval_lib::rintl(long double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706369"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 85 · function

```
float boost::numeric::interval_lib::rounding_control::force_rounding(const float r)
```

AST · строки 85–86

```
86 Объявляет — volatile float _r = r;
86 Возвращает _r
```

<a id="sym-1706370"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 87 · function

```
float boost::numeric::interval_lib::rounding_control::to_int(const float & x)
```

Возвращает результат rintf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает rintf(x)
```

<a id="sym-1706371"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 94 · function

```
const double & boost::numeric::interval_lib::rounding_control::force_rounding(const double & r)
```

Границы Ctags · строки 94–94

```
94 Возвращает r
```

<a id="sym-1706372"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 95 · function

```
double boost::numeric::interval_lib::rounding_control::to_int(const double & r)
```

Возвращает результат rint с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает rint(r)
```

<a id="sym-1706373"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 102 · function

```
const long double & boost::numeric::interval_lib::rounding_control::force_rounding(const long double & r)
```

Границы Ctags · строки 102–102

```
102 Возвращает r
```

<a id="sym-1706374"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/alpha_rounding_control.hpp, строка 103 · function

```
long double boost::numeric::interval_lib::rounding_control::to_int(const long double & r)
```

Возвращает результат rintl с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает rintl(r)
```

<a id="sym-1706375"></a>

## boost::numeric::interval_lib::detail::_fm_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/bcc_rounding_control.hpp, строка 30 · prototype

```
unsigned int _RTLENTRY boost::numeric::interval_lib::detail::_fm_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706376"></a>

## boost::numeric::interval_lib::detail::borland_workaround::borland_workaround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/bcc_rounding_control.hpp, строка 33 · function

```
boost::numeric::interval_lib::detail::borland_workaround::borland_workaround()
```

Передаёт управление _fm_init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает _fm_init()
```

<a id="sym-1706377"></a>

## boost::numeric::interval_lib::detail::rint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/bcc_rounding_control.hpp, строка 39 · function

```
double boost::numeric::interval_lib::detail::rint(double)
```

AST · строки 39–40

```
40 Вызывает __emit__(0xD9)
40 Вызывает __emit__(0xFC)
```

<a id="sym-1706378"></a>

## boost::numeric::interval_lib::detail::x86_rounding::get_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/bcc_rounding_control.hpp, строка 45 · function

```
void boost::numeric::interval_lib::detail::x86_rounding::get_rounding_mode(rounding_mode & mode)
```

AST · строки 45–46

```
46 Записывает в mode значение _control87(0, 0)
```

<a id="sym-1706379"></a>

## boost::numeric::interval_lib::detail::x86_rounding::set_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/bcc_rounding_control.hpp, строка 47 · function

```
void boost::numeric::interval_lib::detail::x86_rounding::set_rounding_mode(const rounding_mode mode)
```

Передаёт управление _control87 с аргументами mode, 0xffff. Сам вызов записан как отдельная инструкция.

AST · строки 47–48

```
48 Вызывает _control87(mode, 0xffff)
```

<a id="sym-1706380"></a>

## boost::numeric::interval_lib::detail::x86_rounding::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/bcc_rounding_control.hpp, строка 49 · function

```
double boost::numeric::interval_lib::detail::x86_rounding::to_int(const double & x)
```

Возвращает результат rint с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает rint(x)
```

<a id="sym-1706381"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99_rounding_control.hpp, строка 24 · function

```
float boost::numeric::interval_lib::rounding_control::force_rounding(float const & r)
```

AST · строки 24–25

```
25 Объявляет — volatile float r_ = r;
25 Возвращает r_
```

<a id="sym-1706382"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99_rounding_control.hpp, строка 32 · function

```
double boost::numeric::interval_lib::rounding_control::force_rounding(double const & r)
```

AST · строки 32–33

```
33 Объявляет — volatile double r_ = r;
33 Возвращает r_
```

<a id="sym-1706383"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99_rounding_control.hpp, строка 40 · function

```
long double boost::numeric::interval_lib::rounding_control::force_rounding(long double const & r)
```

AST · строки 40–41

```
41 Объявляет — volatile long double r_ = r;
41 Возвращает r_
```

<a id="sym-1706384"></a>

## boost::numeric::interval_lib::detail::rint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99sub_rounding_control.hpp, строка 21 · prototype

```
double boost::numeric::interval_lib::detail::rint(double)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706377)

<a id="sym-1706385"></a>

## boost::numeric::interval_lib::detail::c99_rounding_control::set_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99sub_rounding_control.hpp, строка 27 · function

```
void boost::numeric::interval_lib::detail::c99_rounding_control::set_rounding_mode(rounding_mode mode)
```

Передаёт управление fesetround с аргументами mode. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает fesetround(mode)
```

<a id="sym-1706386"></a>

## boost::numeric::interval_lib::detail::c99_rounding_control::get_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99sub_rounding_control.hpp, строка 28 · function

```
void boost::numeric::interval_lib::detail::c99_rounding_control::get_rounding_mode(rounding_mode & mode)
```

AST · строки 28–28

```
28 Записывает в mode значение fegetround()
```

<a id="sym-1706387"></a>

## boost::numeric::interval_lib::detail::c99_rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99sub_rounding_control.hpp, строка 29 · function

```
void boost::numeric::interval_lib::detail::c99_rounding_control::downward()
```

Передаёт управление set_rounding_mode с аргументами FE_DOWNWARD. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает set_rounding_mode(FE_DOWNWARD)
```

<a id="sym-1706388"></a>

## boost::numeric::interval_lib::detail::c99_rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99sub_rounding_control.hpp, строка 30 · function

```
void boost::numeric::interval_lib::detail::c99_rounding_control::upward()
```

Передаёт управление set_rounding_mode с аргументами FE_UPWARD. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает set_rounding_mode(FE_UPWARD)
```

<a id="sym-1706389"></a>

## boost::numeric::interval_lib::detail::c99_rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99sub_rounding_control.hpp, строка 31 · function

```
void boost::numeric::interval_lib::detail::c99_rounding_control::to_nearest()
```

Передаёт управление set_rounding_mode с аргументами FE_TONEAREST. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает set_rounding_mode(FE_TONEAREST)
```

<a id="sym-1706390"></a>

## boost::numeric::interval_lib::detail::c99_rounding_control::toward_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99sub_rounding_control.hpp, строка 32 · function

```
void boost::numeric::interval_lib::detail::c99_rounding_control::toward_zero()
```

Передаёт управление set_rounding_mode с аргументами FE_TOWARDZERO. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает set_rounding_mode(FE_TOWARDZERO)
```

<a id="sym-1706391"></a>

## boost::numeric::interval_lib::detail::c99_rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/c99sub_rounding_control.hpp, строка 35 · function

```
T boost::numeric::interval_lib::detail::c99_rounding_control::to_int(const T & r)
```

Возвращает результат rint с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает rint(r)
```

<a id="sym-1706392"></a>

## boost::numeric::interval_lib::detail::div_non_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 25 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_non_zero(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST · строки 25–50

```
29 Объявляет — typename Policies::rounding rnd;
30 Операция — typedef interval<T, Policies> I;
31 Объявляет — const T& xl = x.lower();
32 Объявляет — const T& xu = x.upper();
33 Объявляет — const T& yl = y.lower();
34 Объявляет — const T& yu = y.upper();
35 Если (::boost::numeric::interval_lib::user::is_neg(xu))
36   Если (::boost::numeric::interval_lib::user::is_neg(yu))
37     Возвращает I(rnd.div_down(xu, yl), rnd.div_up(xl, yu), true)
38   Иначе
39     Возвращает I(rnd.div_down(xl, yl), rnd.div_up(xu, yu), true)
40 Иначе
40   Если (::boost::numeric::interval_lib::user::is_neg(xl))
41     Если (::boost::numeric::interval_lib::user::is_neg(yu))
42       Возвращает I(rnd.div_down(xu, yu), rnd.div_up(xl, yu), true)
43     Иначе
44       Возвращает I(rnd.div_down(xl, yl), rnd.div_up(xu, yl), true)
45   Иначе
46     Если (::boost::numeric::interval_lib::user::is_neg(yu))
47       Возвращает I(rnd.div_down(xu, yu), rnd.div_up(xl, yl), true)
48     Иначе
49       Возвращает I(rnd.div_down(xl, yu), rnd.div_up(xu, yl), true)
```

<a id="sym-1706393"></a>

## boost::numeric::interval_lib::detail::div_non_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 53 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_non_zero(const T & x,const interval<T,Policies> & y)
```

AST · строки 53–64

```
56 Объявляет — typename Policies::rounding rnd;
57 Операция — typedef interval<T, Policies> I;
58 Объявляет — const T& yl = y.lower();
59 Объявляет — const T& yu = y.upper();
60 Если (::boost::numeric::interval_lib::user::is_neg(x))
61   Возвращает I(rnd.div_down(x, yl), rnd.div_up(x, yu), true)
62 Иначе
63   Возвращает I(rnd.div_down(x, yu), rnd.div_up(x, yl), true)
```

<a id="sym-1706394"></a>

## boost::numeric::interval_lib::detail::div_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 67 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_positive(const interval<T,Policies> & x,const T & yu)
```

AST · строки 67–84

```
70 Если (::boost::numeric::interval_lib::user::is_zero(x.lower()) && ::boost::numeric::interval_lib::user::is_zero(x.upper()))
72   Возвращает x
73 Объявляет — typename Policies::rounding rnd;
74 Операция — typedef interval<T, Policies> I;
75 Объявляет — const T& xl = x.lower();
76 Объявляет — const T& xu = x.upper();
77 Операция — typedef typename Policies::checking checking;
78 Если (::boost::numeric::interval_lib::user::is_neg(xu))
79   Возвращает I(checking::neg_inf(), rnd.div_up(xu, yu), true)
80 Иначе
80   Если (::boost::numeric::interval_lib::user::is_neg(xl))
81     Возвращает I(checking::neg_inf(), checking::pos_inf(), true)
82   Иначе
83     Возвращает I(rnd.div_down(xl, yu), checking::pos_inf(), true)
```

<a id="sym-1706395"></a>

## boost::numeric::interval_lib::detail::div_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 87 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_positive(const T & x,const T & yu)
```

AST · строки 87–99

```
90 Операция — typedef interval<T, Policies> I;
91 Если (::boost::numeric::interval_lib::user::is_zero(x))
92   Возвращает I(static_cast<T>(0), static_cast<T>(0), true)
93 Объявляет — typename Policies::rounding rnd;
94 Операция — typedef typename Policies::checking checking;
95 Если (::boost::numeric::interval_lib::user::is_neg(x))
96   Возвращает I(checking::neg_inf(), rnd.div_up(x, yu), true)
97 Иначе
98   Возвращает I(rnd.div_down(x, yu), checking::pos_inf(), true)
```

<a id="sym-1706396"></a>

## boost::numeric::interval_lib::detail::div_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 102 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_negative(const interval<T,Policies> & x,const T & yl)
```

AST · строки 102–119

```
105 Если (::boost::numeric::interval_lib::user::is_zero(x.lower()) && ::boost::numeric::interval_lib::user::is_zero(x.upper()))
107   Возвращает x
108 Объявляет — typename Policies::rounding rnd;
109 Операция — typedef interval<T, Policies> I;
110 Объявляет — const T& xl = x.lower();
111 Объявляет — const T& xu = x.upper();
112 Операция — typedef typename Policies::checking checking;
113 Если (::boost::numeric::interval_lib::user::is_neg(xu))
114   Возвращает I(rnd.div_down(xu, yl), checking::pos_inf(), true)
115 Иначе
115   Если (::boost::numeric::interval_lib::user::is_neg(xl))
116     Возвращает I(checking::neg_inf(), checking::pos_inf(), true)
117   Иначе
118     Возвращает I(checking::neg_inf(), rnd.div_up(xl, yl), true)
```

<a id="sym-1706397"></a>

## boost::numeric::interval_lib::detail::div_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 122 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_negative(const T & x,const T & yl)
```

AST · строки 122–134

```
125 Операция — typedef interval<T, Policies> I;
126 Если (::boost::numeric::interval_lib::user::is_zero(x))
127   Возвращает I(static_cast<T>(0), static_cast<T>(0), true)
128 Объявляет — typename Policies::rounding rnd;
129 Операция — typedef typename Policies::checking checking;
130 Если (::boost::numeric::interval_lib::user::is_neg(x))
131   Возвращает I(rnd.div_down(x, yl), checking::pos_inf(), true)
132 Иначе
133   Возвращает I(checking::neg_inf(), rnd.div_up(x, yl), true)
```

<a id="sym-1706398"></a>

## boost::numeric::interval_lib::detail::div_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 137 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_zero(const interval<T,Policies> & x)
```

AST · строки 137–143

```
139 Если (::boost::numeric::interval_lib::user::is_zero(x.lower()) && ::boost::numeric::interval_lib::user::is_zero(x.upper()))
141   Возвращает x
142 Иначе
142   Возвращает interval<T, Policies>::whole()
```

<a id="sym-1706399"></a>

## boost::numeric::interval_lib::detail::div_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 146 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_zero(const T & x)
```

AST · строки 146–151

```
148 Если (::boost::numeric::interval_lib::user::is_zero(x))
149   Возвращает interval<T, Policies>(static_cast<T>(0), static_cast<T>(0), true)
150 Иначе
150   Возвращает interval<T, Policies>::whole()
```

<a id="sym-1706400"></a>

## boost::numeric::interval_lib::detail::div_zero_part1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 154 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_zero_part1(const interval<T,Policies> & x,const interval<T,Policies> & y,bool & b)
```

AST · строки 154–173

```
158 Если (::boost::numeric::interval_lib::user::is_zero(x.lower()) && ::boost::numeric::interval_lib::user::is_zero(x.upper()))
159   Записывает в b значение false
159   Возвращает x
160 Объявляет — typename Policies::rounding rnd;
161 Операция — typedef interval<T, Policies> I;
162 Объявляет — const T& xl = x.lower();
163 Объявляет — const T& xu = x.upper();
164 Объявляет — const T& yl = y.lower();
165 Объявляет — const T& yu = y.upper();
166 Операция — typedef typename Policies::checking checking;
167 Если (::boost::numeric::interval_lib::user::is_neg(xu))
168   Записывает в b значение true
168   Возвращает I(checking::neg_inf(), rnd.div_up(xu, yu), true)
169 Иначе
169   Если (::boost::numeric::interval_lib::user::is_neg(xl))
170     Записывает в b значение false
170     Возвращает I(checking::neg_inf(), checking::pos_inf(), true)
171   Иначе
172     Записывает в b значение true
172     Возвращает I(checking::neg_inf(), rnd.div_up(xl, yl), true)
```

<a id="sym-1706401"></a>

## boost::numeric::interval_lib::detail::div_zero_part2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/division.hpp, строка 176 · function

```
interval<T,Policies> boost::numeric::interval_lib::detail::div_zero_part2(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST · строки 176–187

```
180 Объявляет — typename Policies::rounding rnd;
181 Операция — typedef interval<T, Policies> I;
182 Операция — typedef typename Policies::checking checking;
183 Если (::boost::numeric::interval_lib::user::is_neg(x.upper()))
184   Возвращает I(rnd.div_down(x.upper(), y.lower()), checking::pos_inf(), true)
185 Иначе
186   Возвращает I(rnd.div_down(x.lower(), y.upper()), checking::pos_inf(), true)
```

<a id="sym-1706402"></a>

## boost::numeric::interval_lib::detail::ia64_rounding_control::set_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 31 · function

```
void boost::numeric::interval_lib::detail::ia64_rounding_control::set_rounding_mode(const rounding_mode & mode)
```

Передаёт управление fesetround с аргументами mode. Сам вызов записан как отдельная инструкция.

AST · строки 31–32

```
32 Вызывает fesetround(mode)
```

<a id="sym-1706403"></a>

## boost::numeric::interval_lib::detail::ia64_rounding_control::get_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 33 · function

```
void boost::numeric::interval_lib::detail::ia64_rounding_control::get_rounding_mode(rounding_mode & mode)
```

AST · строки 33–33

```
33 Записывает в mode значение fegetround()
```

<a id="sym-1706404"></a>

## boost::numeric::interval_lib::detail::ia64_rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 35 · function

```
void boost::numeric::interval_lib::detail::ia64_rounding_control::downward()
```

Передаёт управление set_rounding_mode с аргументами FE_DOWNWARD. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает set_rounding_mode(FE_DOWNWARD)
```

<a id="sym-1706405"></a>

## boost::numeric::interval_lib::detail::ia64_rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 36 · function

```
void boost::numeric::interval_lib::detail::ia64_rounding_control::upward()
```

Передаёт управление set_rounding_mode с аргументами FE_UPWARD. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает set_rounding_mode(FE_UPWARD)
```

<a id="sym-1706406"></a>

## boost::numeric::interval_lib::detail::ia64_rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 37 · function

```
void boost::numeric::interval_lib::detail::ia64_rounding_control::to_nearest()
```

Передаёт управление set_rounding_mode с аргументами FE_TONEAREST. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает set_rounding_mode(FE_TONEAREST)
```

<a id="sym-1706407"></a>

## boost::numeric::interval_lib::detail::ia64_rounding_control::toward_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 38 · function

```
void boost::numeric::interval_lib::detail::ia64_rounding_control::toward_zero()
```

Передаёт управление set_rounding_mode с аргументами FE_TOWARDZERO. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает set_rounding_mode(FE_TOWARDZERO)
```

<a id="sym-1706408"></a>

## boost::numeric::interval_lib::rintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 44 · prototype

```
float boost::numeric::interval_lib::rintf(float)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706409"></a>

## boost::numeric::interval_lib::rint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 45 · prototype

```
double boost::numeric::interval_lib::rint(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706410"></a>

## boost::numeric::interval_lib::rintl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 46 · prototype

```
long double boost::numeric::interval_lib::rintl(long double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706411"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 53 · function

```
float boost::numeric::interval_lib::rounding_control::force_rounding(const float r)
```

AST · строки 53–54

```
54 Объявляет — volatile float _r = r;
54 Возвращает _r
```

<a id="sym-1706412"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 55 · function

```
float boost::numeric::interval_lib::rounding_control::to_int(const float & x)
```

Возвращает результат rintf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает rintf(x)
```

<a id="sym-1706413"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 62 · function

```
const double & boost::numeric::interval_lib::rounding_control::force_rounding(const double & r)
```

Границы Ctags · строки 62–62

```
62 Возвращает r
```

<a id="sym-1706414"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 63 · function

```
double boost::numeric::interval_lib::rounding_control::to_int(const double & r)
```

Возвращает результат rint с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает rint(r)
```

<a id="sym-1706415"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 70 · function

```
const long double & boost::numeric::interval_lib::rounding_control::force_rounding(const long double & r)
```

Границы Ctags · строки 70–70

```
70 Возвращает r
```

<a id="sym-1706416"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ia64_rounding_control.hpp, строка 71 · function

```
long double boost::numeric::interval_lib::rounding_control::to_int(const long double & r)
```

Возвращает результат rintl с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает rintl(r)
```

<a id="sym-1706417"></a>

## boost::numeric::interval_lib::detail::rint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/msvc_rounding_control.hpp, строка 29 · prototype

```
double boost::numeric::interval_lib::detail::rint(double)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706377)

<a id="sym-1706418"></a>

## boost::numeric::interval_lib::detail::x86_rounding::hard2msvc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/msvc_rounding_control.hpp, строка 41 · function

```
unsigned int boost::numeric::interval_lib::detail::x86_rounding::hard2msvc(unsigned short m)
```

AST · строки 41–62

```
42 Объявляет — unsigned int n = 0;
43 Если (m & 0x01)
43   Обновляет n операцией |= с _EM_INVALID
44 Если (m & 0x02)
44   Обновляет n операцией |= с _EM_DENORMAL
45 Если (m & 0x04)
45   Обновляет n операцией |= с _EM_ZERODIVIDE
46 Если (m & 0x08)
46   Обновляет n операцией |= с _EM_OVERFLOW
47 Если (m & 0x10)
47   Обновляет n операцией |= с _EM_UNDERFLOW
48 Если (m & 0x20)
48   Обновляет n операцией |= с _EM_INEXACT
49 Выбор ветви — switch (m & 0x300)
50   Ветка 0x000
50     Обновляет n операцией |= с _PC_24
50     Выходит из ближайшего цикла или switch — break;
51   Ветка 0x200
51     Обновляет n операцией |= с _PC_53
51     Выходит из ближайшего цикла или switch — break;
52   Ветка 0x300
52     Обновляет n операцией |= с _PC_64
52     Выходит из ближайшего цикла или switch — break;
54 Выбор ветви — switch (m & 0xC00)
55   Ветка 0x000
55     Обновляет n операцией |= с _RC_NEAR
55     Выходит из ближайшего цикла или switch — break;
56   Ветка 0x400
56     Обновляет n операцией |= с _RC_DOWN
56     Выходит из ближайшего цикла или switch — break;
57   Ветка 0x800
57     Обновляет n операцией |= с _RC_UP
57     Выходит из ближайшего цикла или switch — break;
58   Ветка 0xC00
58     Обновляет n операцией |= с _RC_CHOP
58     Выходит из ближайшего цикла или switch — break;
60 Если (m & 0x1000)
60   Обновляет n операцией |= с _IC_AFFINE
61 Возвращает n
```

<a id="sym-1706419"></a>

## boost::numeric::interval_lib::detail::x86_rounding::msvc2hard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/msvc_rounding_control.hpp, строка 64 · function

```
unsigned short boost::numeric::interval_lib::detail::x86_rounding::msvc2hard(unsigned int n)
```

AST · строки 64–85

```
65 Объявляет — unsigned short m = 0;
66 Если (n & _EM_INVALID)
66   Обновляет m операцией |= с 0x01
67 Если (n & _EM_DENORMAL)
67   Обновляет m операцией |= с 0x02
68 Если (n & _EM_ZERODIVIDE)
68   Обновляет m операцией |= с 0x04
69 Если (n & _EM_OVERFLOW)
69   Обновляет m операцией |= с 0x08
70 Если (n & _EM_UNDERFLOW)
70   Обновляет m операцией |= с 0x10
71 Если (n & _EM_INEXACT)
71   Обновляет m операцией |= с 0x20
72 Выбор ветви — switch (n & _MCW_RC)
73   Ветка _RC_NEAR
73     Обновляет m операцией |= с 0x000
73     Выходит из ближайшего цикла или switch — break;
74   Ветка _RC_DOWN
74     Обновляет m операцией |= с 0x400
74     Выходит из ближайшего цикла или switch — break;
75   Ветка _RC_UP
75     Обновляет m операцией |= с 0x800
75     Выходит из ближайшего цикла или switch — break;
76   Ветка _RC_CHOP
76     Обновляет m операцией |= с 0xC00
76     Выходит из ближайшего цикла или switch — break;
78 Выбор ветви — switch (n & _MCW_PC)
79   Ветка _PC_24
79     Обновляет m операцией |= с 0x000
79     Выходит из ближайшего цикла или switch — break;
80   Ветка _PC_53
80     Обновляет m операцией |= с 0x200
80     Выходит из ближайшего цикла или switch — break;
81   Ветка _PC_64
81     Обновляет m операцией |= с 0x300
81     Выходит из ближайшего цикла или switch — break;
83 Если ((n & _MCW_IC) == _IC_AFFINE)
83   Обновляет m операцией |= с 0x1000
84 Возвращает m
```

<a id="sym-1706420"></a>

## boost::numeric::interval_lib::detail::x86_rounding::get_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/msvc_rounding_control.hpp, строка 88 · function

```
void boost::numeric::interval_lib::detail::x86_rounding::get_rounding_mode(rounding_mode & mode)
```

AST · строки 88–89

```
89 Записывает в mode значение msvc2hard(_control87(0, 0))
```

<a id="sym-1706421"></a>

## boost::numeric::interval_lib::detail::x86_rounding::set_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/msvc_rounding_control.hpp, строка 90 · function

```
void boost::numeric::interval_lib::detail::x86_rounding::set_rounding_mode(const rounding_mode mode)
```

AST с фрагментами · строки 90–104

```
92 Вызывает _control87(hard2msvc(mode), _MCW_EM | _MCW_RC #if !defined(_M_AMD64) && !defined(_M_ARM) && !defined(_M_ARM64) // x64 ignores _MCW_PC and _MCW_IC, and the Debug CRT library actually // asserts when these are passed to _control87. // MSDN says on '_control87' that changing precision (_MCW_PC) or // infinity (_MCW_IC) handling is not supported on the ARM and x64 // architectures and that _control87 raises an assertion // and the invalid parameter handler is invoked. | _MCW_PC | _MCW_IC #endif )
```

<a id="sym-1706422"></a>

## boost::numeric::interval_lib::detail::x86_rounding::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/msvc_rounding_control.hpp, строка 105 · function

```
double boost::numeric::interval_lib::detail::x86_rounding::to_int(const double & x)
```

Возвращает результат rint с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает rint(x)
```

<a id="sym-1706423"></a>

## boost::numeric::interval_lib::detail::ppc_rounding_control::set_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 40 · function

```
void boost::numeric::interval_lib::detail::ppc_rounding_control::set_rounding_mode(const rounding_mode mode)
```

AST · строки 40–41

```
41 Операция — __asm__ __volatile__ ("mtfsf 255,%0" : : "f"(mode))
```

<a id="sym-1706424"></a>

## boost::numeric::interval_lib::detail::ppc_rounding_control::get_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 43 · function

```
void boost::numeric::interval_lib::detail::ppc_rounding_control::get_rounding_mode(rounding_mode & mode)
```

AST · строки 43–44

```
44 Операция — __asm__ __volatile__ ("mffs %0" : "=f"(mode))
```

<a id="sym-1706425"></a>

## boost::numeric::interval_lib::detail::ppc_rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 46 · function

```
void boost::numeric::interval_lib::detail::ppc_rounding_control::downward()
```

Передаёт управление set_rounding_mode с аргументами mode_downward.dmode. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает set_rounding_mode(mode_downward.dmode)
```

<a id="sym-1706426"></a>

## boost::numeric::interval_lib::detail::ppc_rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 47 · function

```
void boost::numeric::interval_lib::detail::ppc_rounding_control::upward()
```

Передаёт управление set_rounding_mode с аргументами mode_upward.dmode. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает set_rounding_mode(mode_upward.dmode)
```

<a id="sym-1706427"></a>

## boost::numeric::interval_lib::detail::ppc_rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 48 · function

```
void boost::numeric::interval_lib::detail::ppc_rounding_control::to_nearest()
```

Передаёт управление set_rounding_mode с аргументами mode_to_nearest.dmode. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает set_rounding_mode(mode_to_nearest.dmode)
```

<a id="sym-1706428"></a>

## boost::numeric::interval_lib::detail::ppc_rounding_control::toward_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 49 · function

```
void boost::numeric::interval_lib::detail::ppc_rounding_control::toward_zero()
```

Передаёт управление set_rounding_mode с аргументами mode_toward_zero.dmode. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает set_rounding_mode(mode_toward_zero.dmode)
```

<a id="sym-1706429"></a>

## boost::numeric::interval_lib::rintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 58 · prototype

```
float boost::numeric::interval_lib::rintf(float)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706430"></a>

## boost::numeric::interval_lib::rint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 59 · prototype

```
double boost::numeric::interval_lib::rint(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706431"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 67 · function

```
float boost::numeric::interval_lib::rounding_control::force_rounding(const float r)
```

AST · строки 67–72

```
69 Объявляет — float tmp;
70 Операция — __asm__ __volatile__ ("frsp %0, %1" : "=f" (tmp) : "f" (r))
71 Возвращает tmp
```

<a id="sym-1706432"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 73 · function

```
float boost::numeric::interval_lib::rounding_control::to_int(const float & x)
```

Возвращает результат rintf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает rintf(x)
```

<a id="sym-1706433"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 80 · function

```
const double & boost::numeric::interval_lib::rounding_control::force_rounding(const double & r)
```

Границы Ctags · строки 80–80

```
80 Возвращает r
```

<a id="sym-1706434"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 81 · function

```
double boost::numeric::interval_lib::rounding_control::to_int(const double & r)
```

Возвращает результат rint с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает rint(r)
```

<a id="sym-1706435"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 88 · function

```
const long double & boost::numeric::interval_lib::rounding_control::force_rounding(const long double & r)
```

Границы Ctags · строки 88–88

```
88 Возвращает r
```

<a id="sym-1706436"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/ppc_rounding_control.hpp, строка 89 · function

```
long double boost::numeric::interval_lib::rounding_control::to_int(const long double & r)
```

Возвращает результат rint с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает rint(r)
```

<a id="sym-1706437"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::set_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 34 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::set_rounding_mode(const rounding_mode & mode)
```

AST · строки 34–46

```
36 Ветка препроцессора — # if defined(__GNUC__)
37   Операция — __asm__ __volatile__("ld %0, %%fsr" : : "m"(mode))
38   Ветка препроцессора — # elif defined (__SUNPRO_CC)
39     Вызывает fpsetround(fp_rnd(mode))
40     Ветка препроцессора — # elif defined(__KCC)
41       Операция — asm("sethi %hi(mode), %o1")
42       Операция — asm("ld [%o1+%lo(mode)], %fsr")
43       Ветка препроцессора — # else
44         Операция — # error Unsupported compiler for Sparc rounding control.
```

<a id="sym-1706438"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::get_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 48 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::get_rounding_mode(rounding_mode & mode)
```

AST · строки 48–60

```
50 Ветка препроцессора — # if defined(__GNUC__)
51   Операция — __asm__ __volatile__("st %%fsr, %0" : "=m"(mode))
52   Ветка препроцессора — # elif defined (__SUNPRO_CC)
53     Записывает в mode значение fpgetround()
54     Ветка препроцессора — # elif defined(__KCC)
55       Операция — # error KCC on Sun SPARC get_round_mode: please fix me
56       Операция — asm("st %fsr, [mode]")
57       Ветка препроцессора — # else
58         Операция — # error Unsupported compiler for Sparc rounding control.
```

<a id="sym-1706439"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 63 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::downward()
```

Передаёт управление set_rounding_mode с аргументами FP_RM. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает set_rounding_mode(FP_RM)
```

<a id="sym-1706440"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 64 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::upward()
```

Передаёт управление set_rounding_mode с аргументами FP_RP. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает set_rounding_mode(FP_RP)
```

<a id="sym-1706441"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 65 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::to_nearest()
```

Передаёт управление set_rounding_mode с аргументами FP_RN. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает set_rounding_mode(FP_RN)
```

<a id="sym-1706442"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::toward_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 66 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::toward_zero()
```

Передаёт управление set_rounding_mode с аргументами FP_RZ. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает set_rounding_mode(FP_RZ)
```

<a id="sym-1706443"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 68 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::downward()
```

Передаёт управление set_rounding_mode с аргументами 0xc0000000. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает set_rounding_mode(0xc0000000)
```

<a id="sym-1706444"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 69 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::upward()
```

Передаёт управление set_rounding_mode с аргументами 0x80000000. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает set_rounding_mode(0x80000000)
```

<a id="sym-1706445"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 70 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::to_nearest()
```

Передаёт управление set_rounding_mode с аргументами 0x00000000. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает set_rounding_mode(0x00000000)
```

<a id="sym-1706446"></a>

## boost::numeric::interval_lib::detail::sparc_rounding_control::toward_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 71 · function

```
void boost::numeric::interval_lib::detail::sparc_rounding_control::toward_zero()
```

Передаёт управление set_rounding_mode с аргументами 0x40000000. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает set_rounding_mode(0x40000000)
```

<a id="sym-1706447"></a>

## boost::numeric::interval_lib::rintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 78 · prototype

```
float boost::numeric::interval_lib::rintf(float)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706448"></a>

## boost::numeric::interval_lib::rint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 79 · prototype

```
double boost::numeric::interval_lib::rint(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706449"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 86 · function

```
const float & boost::numeric::interval_lib::rounding_control::force_rounding(const float & x)
```

Границы Ctags · строки 86–86

```
86 Возвращает x
```

<a id="sym-1706450"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 87 · function

```
float boost::numeric::interval_lib::rounding_control::to_int(const float & x)
```

Возвращает результат rintf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает rintf(x)
```

<a id="sym-1706451"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 94 · function

```
const double & boost::numeric::interval_lib::rounding_control::force_rounding(const double & x)
```

Границы Ctags · строки 94–94

```
94 Возвращает x
```

<a id="sym-1706452"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 95 · function

```
double boost::numeric::interval_lib::rounding_control::to_int(const double & x)
```

Возвращает результат rint с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает rint(x)
```

<a id="sym-1706453"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 102 · function

```
const long double & boost::numeric::interval_lib::rounding_control::force_rounding(const long double & x)
```

Границы Ctags · строки 102–102

```
102 Возвращает x
```

<a id="sym-1706454"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/sparc_rounding_control.hpp, строка 103 · function

```
long double boost::numeric::interval_lib::rounding_control::to_int(const long double & x)
```

Возвращает результат rint с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает rint(x)
```

<a id="sym-1706455"></a>

## boost::numeric::interval_lib::user::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/test_input.hpp, строка 21 · function

```
bool boost::numeric::interval_lib::user::is_zero(T const & v)
```

AST · строки 21–21

```
21 Возвращает v == static_cast<T>(0)
```

<a id="sym-1706456"></a>

## boost::numeric::interval_lib::user::is_neg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/test_input.hpp, строка 24 · function

```
bool boost::numeric::interval_lib::user::is_neg(T const & v)
```

AST · строки 24–24

```
24 Возвращает v < static_cast<T>(0)
```

<a id="sym-1706457"></a>

## boost::numeric::interval_lib::user::is_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/test_input.hpp, строка 27 · function

```
bool boost::numeric::interval_lib::user::is_pos(T const & v)
```

AST · строки 27–27

```
27 Возвращает v > static_cast<T>(0)
```

<a id="sym-1706458"></a>

## boost::numeric::interval_lib::detail::test_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/test_input.hpp, строка 34 · function

```
bool boost::numeric::interval_lib::detail::test_input(const interval<T,Policies> & x)
```

AST · строки 34–37

```
35 Операция — typedef typename Policies::checking checking;
36 Возвращает checking::is_empty(x.lower(), x.upper())
```

<a id="sym-1706459"></a>

## boost::numeric::interval_lib::detail::test_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/test_input.hpp, строка 40 · function

```
bool boost::numeric::interval_lib::detail::test_input(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 40–45

```
41 Операция — typedef typename Policies1::checking checking1;
42 Операция — typedef typename Policies2::checking checking2;
43 Возвращает checking1::is_empty(x.lower(), x.upper()) || checking2::is_empty(y.lower(), y.upper())
```

<a id="sym-1706460"></a>

## boost::numeric::interval_lib::detail::test_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/test_input.hpp, строка 48 · function

```
bool boost::numeric::interval_lib::detail::test_input(const T & x,const interval<T,Policies> & y)
```

AST · строки 48–51

```
49 Операция — typedef typename Policies::checking checking;
50 Возвращает checking::is_nan(x) || checking::is_empty(y.lower(), y.upper())
```

<a id="sym-1706461"></a>

## boost::numeric::interval_lib::detail::test_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/test_input.hpp, строка 54 · function

```
bool boost::numeric::interval_lib::detail::test_input(const interval<T,Policies> & x,const T & y)
```

AST · строки 54–57

```
55 Операция — typedef typename Policies::checking checking;
56 Возвращает checking::is_empty(x.lower(), x.upper()) || checking::is_nan(y)
```

<a id="sym-1706462"></a>

## boost::numeric::interval_lib::detail::test_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/test_input.hpp, строка 60 · function

```
bool boost::numeric::interval_lib::detail::test_input(const T & x)
```

AST · строки 60–63

```
61 Операция — typedef typename Policies::checking checking;
62 Возвращает checking::is_nan(x)
```

<a id="sym-1706463"></a>

## boost::numeric::interval_lib::detail::test_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/test_input.hpp, строка 66 · function

```
bool boost::numeric::interval_lib::detail::test_input(const T & x,const T & y)
```

AST · строки 66–69

```
67 Операция — typedef typename Policies::checking checking;
68 Возвращает checking::is_nan(x) || checking::is_nan(y)
```

<a id="sym-1706464"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/x86_rounding_control.hpp, строка 63 · function

```
float boost::numeric::interval_lib::rounding_control::force_rounding(const float & r)
```

AST · строки 63–64

```
64 Объявляет — volatile float r_ = r;
64 Возвращает r_
```

<a id="sym-1706465"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/x86_rounding_control.hpp, строка 72 · function

```
double boost::numeric::interval_lib::rounding_control::force_rounding(const double & r)
```

AST · строки 72–73

```
73 Объявляет — volatile double r_ = r;
73 Возвращает r_
```

<a id="sym-1706466"></a>

## boost::numeric::interval_lib::detail::x86_rounding_control_long_double::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/x86_rounding_control.hpp, строка 84 · function

```
long double boost::numeric::interval_lib::detail::x86_rounding_control_long_double::force_rounding(long double const & r)
```

AST · строки 84–85

```
85 Объявляет — volatile long double r_ = r;
85 Возвращает r_
```

<a id="sym-1706467"></a>

## boost::numeric::interval_lib::detail::x86_rounding_control_long_double::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/x86_rounding_control.hpp, строка 91 · function

```
long double const & boost::numeric::interval_lib::detail::x86_rounding_control_long_double::force_rounding(long double const & r)
```

Границы Ctags · строки 91–92

```
92 Возвращает r
```

<a id="sym-1706468"></a>

## boost::numeric::interval_lib::detail::x86_rounding::set_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/x86gcc_rounding_control.hpp, строка 31 · function

```
void boost::numeric::interval_lib::detail::x86_rounding::set_rounding_mode(const rounding_mode & mode)
```

AST · строки 31–32

```
32 Операция — __asm__ __volatile__ ("fldcw %0" : : "m"(mode))
```

<a id="sym-1706469"></a>

## boost::numeric::interval_lib::detail::x86_rounding::get_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/x86gcc_rounding_control.hpp, строка 34 · function

```
void boost::numeric::interval_lib::detail::x86_rounding::get_rounding_mode(rounding_mode & mode)
```

AST · строки 34–35

```
35 Операция — __asm__ __volatile__ ("fnstcw %0" : "=m"(mode))
```

<a id="sym-1706470"></a>

## boost::numeric::interval_lib::detail::x86_rounding::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/detail/x86gcc_rounding_control.hpp, строка 38 · function

```
T boost::numeric::interval_lib::detail::x86_rounding::to_int(T r)
```

AST · строки 38–43

```
40 Объявляет — T r_;
41 Операция — __asm__ ("frndint" : "=&t"(r_) : "0"(r))
42 Возвращает r_
```

<a id="sym-1706471"></a>

## boost::numeric::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/integer.hpp, строка 20 · function

```
interval<T,Policies> boost::numeric::operator +(const interval<T,Policies> & x,int y)
```

AST · строки 20–23

```
22 Возвращает x + static_cast<T>(y)
```

<a id="sym-1706472"></a>

## boost::numeric::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/integer.hpp, строка 26 · function

```
interval<T,Policies> boost::numeric::operator +(int x,const interval<T,Policies> & y)
```

AST · строки 26–29

```
28 Возвращает static_cast<T>(x) + y
```

<a id="sym-1706473"></a>

## boost::numeric::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/integer.hpp, строка 32 · function

```
interval<T,Policies> boost::numeric::operator -(const interval<T,Policies> & x,int y)
```

AST · строки 32–35

```
34 Возвращает x - static_cast<T>(y)
```

<a id="sym-1706474"></a>

## boost::numeric::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/integer.hpp, строка 38 · function

```
interval<T,Policies> boost::numeric::operator -(int x,const interval<T,Policies> & y)
```

AST · строки 38–41

```
40 Возвращает static_cast<T>(x) - y
```

<a id="sym-1706475"></a>

## boost::numeric::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/integer.hpp, строка 44 · function

```
interval<T,Policies> boost::numeric::operator *(const interval<T,Policies> & x,int y)
```

AST · строки 44–47

```
46 Возвращает x * static_cast<T>(y)
```

<a id="sym-1706476"></a>

## boost::numeric::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/integer.hpp, строка 50 · function

```
interval<T,Policies> boost::numeric::operator *(int x,const interval<T,Policies> & y)
```

AST · строки 50–53

```
52 Возвращает static_cast<T>(x) * y
```

<a id="sym-1706477"></a>

## boost::numeric::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/integer.hpp, строка 56 · function

```
interval<T,Policies> boost::numeric::operator /(const interval<T,Policies> & x,int y)
```

AST · строки 56–59

```
58 Возвращает x / static_cast<T>(y)
```

<a id="sym-1706478"></a>

## boost::numeric::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/integer.hpp, строка 62 · function

```
interval<T,Policies> boost::numeric::operator /(int x,const interval<T,Policies> & y)
```

AST · строки 62–65

```
64 Возвращает static_cast<T>(x) / y
```

<a id="sym-1706479"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 39 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::to_nearest()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_f.to_nearest. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает set_rounding_mode(detail::rnd_mode_f.to_nearest)
```

<a id="sym-1706480"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 40 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::downward()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_f.downward. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает set_rounding_mode(detail::rnd_mode_f.downward)
```

<a id="sym-1706481"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 41 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::upward()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_f.upward. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает set_rounding_mode(detail::rnd_mode_f.upward)
```

<a id="sym-1706482"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::toward_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 42 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::toward_zero()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_f.toward_zero. Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает set_rounding_mode(detail::rnd_mode_f.toward_zero)
```

<a id="sym-1706483"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 43 · function

```
const float & boost::numeric::interval_lib::x86_fast_rounding_control::force_rounding(const float & r)
```

Границы Ctags · строки 43–43

```
43 Возвращает r
```

<a id="sym-1706484"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 49 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::to_nearest()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_d.to_nearest. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает set_rounding_mode(detail::rnd_mode_d.to_nearest)
```

<a id="sym-1706485"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 50 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::downward()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_d.downward. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает set_rounding_mode(detail::rnd_mode_d.downward)
```

<a id="sym-1706486"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 51 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::upward()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_d.upward. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает set_rounding_mode(detail::rnd_mode_d.upward)
```

<a id="sym-1706487"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::toward_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 52 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::toward_zero()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_d.toward_zero. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает set_rounding_mode(detail::rnd_mode_d.toward_zero)
```

<a id="sym-1706488"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 53 · function

```
const double & boost::numeric::interval_lib::x86_fast_rounding_control::force_rounding(const double & r)
```

Границы Ctags · строки 53–53

```
53 Возвращает r
```

<a id="sym-1706489"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 59 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::to_nearest()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_l.to_nearest. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает set_rounding_mode(detail::rnd_mode_l.to_nearest)
```

<a id="sym-1706490"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 60 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::downward()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_l.downward. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает set_rounding_mode(detail::rnd_mode_l.downward)
```

<a id="sym-1706491"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 61 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::upward()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_l.upward. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает set_rounding_mode(detail::rnd_mode_l.upward)
```

<a id="sym-1706492"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::toward_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 62 · function

```
void boost::numeric::interval_lib::x86_fast_rounding_control::toward_zero()
```

Передаёт управление set_rounding_mode с аргументами detail::rnd_mode_l.toward_zero. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает set_rounding_mode(detail::rnd_mode_l.toward_zero)
```

<a id="sym-1706493"></a>

## boost::numeric::interval_lib::x86_fast_rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/ext/x86_fast_rounding_control.hpp, строка 63 · function

```
const long double & boost::numeric::interval_lib::x86_fast_rounding_control::force_rounding(const long double & r)
```

Границы Ctags · строки 63–63

```
63 Возвращает r
```

<a id="sym-1706494"></a>

## boost::numeric::interval_lib::comparison_error::comparison_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 26 · function

```
boost::numeric::interval_lib::comparison_error::comparison_error()
```

AST · строки 26–28

```
27 Инициализирует — : std::runtime_error("boost::interval: uncertain comparison")
28 Пустое тело функции.
```

<a id="sym-1706495"></a>

## boost::numeric::interval::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 47 · prototype

```
T const & boost::numeric::interval::lower() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1706496"></a>

## boost::numeric::interval::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 48 · prototype

```
T const & boost::numeric::interval::upper() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1706497"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 50 · prototype

```
boost::numeric::interval::interval()
```

[Разбор связанной реализации](symbols-1707.md#sym-1706540)

<a id="sym-1706498"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 51 · prototype

```
boost::numeric::interval::interval(T const & v)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706541)

<a id="sym-1706499"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 52 · prototype

```
boost::numeric::interval::interval(T1 const & v)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706542)

<a id="sym-1706500"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 53 · prototype

```
boost::numeric::interval::interval(T const & l,T const & u)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706544)

<a id="sym-1706501"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 54 · prototype

```
boost::numeric::interval::interval(T1 const & l,T2 const & u)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706543)

<a id="sym-1706502"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 55 · prototype

```
boost::numeric::interval::interval(interval<T,Policies> const & r)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706545)

<a id="sym-1706503"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 56 · prototype

```
boost::numeric::interval::interval(interval<T,Policies1> const & r)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706546)

<a id="sym-1706504"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 57 · prototype

```
boost::numeric::interval::interval(interval<T1,Policies1> const & r)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706547)

<a id="sym-1706505"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 59 · prototype

```
interval & boost::numeric::interval::operator =(T const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706506"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 60 · prototype

```
interval & boost::numeric::interval::operator =(T1 const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706507"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 61 · prototype

```
interval & boost::numeric::interval::operator =(interval<T,Policies> const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706508"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 62 · prototype

```
interval & boost::numeric::interval::operator =(interval<T,Policies1> const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706509"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 63 · prototype

```
interval & boost::numeric::interval::operator =(interval<T1,Policies1> const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706510"></a>

## boost::numeric::interval::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 65 · prototype

```
void boost::numeric::interval::assign(const T & l,const T & u)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706553)

<a id="sym-1706511"></a>

## boost::numeric::interval::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 67 · prototype

```
interval boost::numeric::interval::empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1706512"></a>

## boost::numeric::interval::whole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 68 · prototype

```
interval boost::numeric::interval::whole()
```

Реализация для этой записи пока не установлена.

<a id="sym-1706513"></a>

## boost::numeric::interval::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 69 · prototype

```
interval boost::numeric::interval::hull(const T & x,const T & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706514"></a>

## boost::numeric::interval::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 71 · prototype

```
interval & boost::numeric::interval::operator +=(const T & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706515"></a>

## boost::numeric::interval::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 72 · prototype

```
interval & boost::numeric::interval::operator +=(const interval & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706516"></a>

## boost::numeric::interval::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 73 · prototype

```
interval & boost::numeric::interval::operator -=(const T & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706517"></a>

## boost::numeric::interval::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 74 · prototype

```
interval & boost::numeric::interval::operator -=(const interval & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706518"></a>

## boost::numeric::interval::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 75 · prototype

```
interval & boost::numeric::interval::operator *=(const T & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706519"></a>

## boost::numeric::interval::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 76 · prototype

```
interval & boost::numeric::interval::operator *=(const interval & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706520"></a>

## boost::numeric::interval::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 77 · prototype

```
interval & boost::numeric::interval::operator /=(const T & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706521"></a>

## boost::numeric::interval::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 78 · prototype

```
interval & boost::numeric::interval::operator /=(const interval & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1706522"></a>

## boost::numeric::interval::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 80 · prototype

```
bool boost::numeric::interval::operator <(const interval_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706562)

<a id="sym-1706523"></a>

## boost::numeric::interval::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 81 · prototype

```
bool boost::numeric::interval::operator >(const interval_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706563)

<a id="sym-1706524"></a>

## boost::numeric::interval::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 82 · prototype

```
bool boost::numeric::interval::operator <=(const interval_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706564)

<a id="sym-1706525"></a>

## boost::numeric::interval::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 83 · prototype

```
bool boost::numeric::interval::operator >=(const interval_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706565)

<a id="sym-1706526"></a>

## boost::numeric::interval::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 84 · prototype

```
bool boost::numeric::interval::operator ==(const interval_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706566)

<a id="sym-1706527"></a>

## boost::numeric::interval::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 85 · prototype

```
bool boost::numeric::interval::operator !=(const interval_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706567)

<a id="sym-1706528"></a>

## boost::numeric::interval::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 87 · prototype

```
bool boost::numeric::interval::operator <(const number_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706568)

<a id="sym-1706529"></a>

## boost::numeric::interval::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 88 · prototype

```
bool boost::numeric::interval::operator >(const number_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706569)

<a id="sym-1706530"></a>

## boost::numeric::interval::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 89 · prototype

```
bool boost::numeric::interval::operator <=(const number_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706570)

<a id="sym-1706531"></a>

## boost::numeric::interval::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 90 · prototype

```
bool boost::numeric::interval::operator >=(const number_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706571)

<a id="sym-1706532"></a>

## boost::numeric::interval::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 91 · prototype

```
bool boost::numeric::interval::operator ==(const number_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706572)

<a id="sym-1706533"></a>

## boost::numeric::interval::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 92 · prototype

```
bool boost::numeric::interval::operator !=(const number_holder & r) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706573)

<a id="sym-1706534"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 96 · function

```
boost::numeric::interval::interval(const T & l,const T & u,bool)
```

AST · строки 96–96

```
96 Инициализирует — : low(l), up(u)
96 Пустое тело функции.
```

<a id="sym-1706535"></a>

## boost::numeric::interval::set_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 97 · prototype

```
void boost::numeric::interval::set_empty()
```

[Разбор связанной реализации](symbols-1707.md#sym-1706555)

<a id="sym-1706536"></a>

## boost::numeric::interval::set_whole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 98 · prototype

```
void boost::numeric::interval::set_whole()
```

[Разбор связанной реализации](symbols-1707.md#sym-1706556)

<a id="sym-1706537"></a>

## boost::numeric::interval::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 99 · prototype

```
void boost::numeric::interval::set(const T & l,const T & u)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706554)

<a id="sym-1706538"></a>

## boost::numeric::interval::interval_holder::interval_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 104 · function

```
boost::numeric::interval::interval_holder::interval_holder(const interval<T,Policies2> & r)
```

AST · строки 104–110

```
105 Инициализирует — : low(r.lower()), up(r.upper())
107 Операция — typedef typename Policies2::checking checking2;
108 Если (checking2::is_empty(low, up))
109   Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706539"></a>

## boost::numeric::interval::number_holder::number_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 117 · function

```
boost::numeric::interval::number_holder::number_holder(const T & r)
```

AST · строки 117–122

```
117 Инициализирует — : val(r)
119 Операция — typedef typename Policies::checking checking;
120 Если (checking::is_nan(r))
121   Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706540"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 135 · function

```
boost::numeric::interval::interval()
```

AST · строки 135–137

```
135 Инициализирует — : low(static_cast<T>(0)), up(static_cast<T>(0))
137 Пустое тело функции.
```

<a id="sym-1706541"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 140 · function

```
boost::numeric::interval::interval(T const & v)
```

AST · строки 140–143

```
140 Инициализирует — : low(v), up(v)
142 Если (checking::is_nan(v))
142   Вызывает set_empty()
```

<a id="sym-1706542"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 146 · function

```
boost::numeric::interval::interval(T1 const & v)
```

AST · строки 146–154

```
148 Если (checking::is_nan(v))
148   Вызывает set_empty()
149 Иначе
150   Объявляет — rounding rnd;
151   Записывает в low значение rnd.conv_down(v)
152   Записывает в up значение rnd.conv_up (v)
```

<a id="sym-1706543"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 157 · function

```
boost::numeric::interval::interval(T1 const & l,T2 const & u)
```

AST · строки 157–165

```
159 Если (checking::is_nan(l) || checking::is_nan(u) || !(l <= u))
159   Вызывает set_empty()
160 Иначе
161   Объявляет — rounding rnd;
162   Записывает в low значение rnd.conv_down(l)
163   Записывает в up значение rnd.conv_up (u)
```

<a id="sym-1706544"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 168 · function

```
boost::numeric::interval::interval(T const & l,T const & u)
```

AST · строки 168–172

```
168 Инициализирует — : low(l), up(u)
170 Если (checking::is_nan(l) || checking::is_nan(u) || !(l <= u))
171   Вызывает set_empty()
```

<a id="sym-1706545"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 176 · function

```
boost::numeric::interval::interval(interval<T,Policies> const & r)
```

AST · строки 176–177

```
176 Инициализирует — : low(r.lower()), up(r.upper())
177 Пустое тело функции.
```

<a id="sym-1706546"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 180 · function

```
boost::numeric::interval::interval(interval<T,Policies1> const & r)
```

AST · строки 180–184

```
180 Инициализирует — : low(r.lower()), up(r.upper())
182 Операция — typedef typename Policies1::checking checking1;
183 Если (checking1::is_empty(r.lower(), r.upper()))
183   Вызывает set_empty()
```

<a id="sym-1706547"></a>

## boost::numeric::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 187 · function

```
boost::numeric::interval::interval(interval<T1,Policies1> const & r)
```

AST · строки 187–196

```
189 Операция — typedef typename Policies1::checking checking1;
190 Если (checking1::is_empty(r.lower(), r.upper()))
190   Вызывает set_empty()
191 Иначе
192   Объявляет — rounding rnd;
193   Записывает в low значение rnd.conv_down(r.lower())
194   Записывает в up значение rnd.conv_up (r.upper())
```

<a id="sym-1706548"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 199 · function

```
interval<T,Policies> & boost::numeric::interval::operator =(T const & v)
```

Границы Ctags · строки 199–204

```
201 Если (checking::is_nan(v))
201   Вызывает set_empty()
202 Иначе
202   Записывает в low значение up = v
203 Возвращает *this
```

<a id="sym-1706549"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 207 · function

```
interval<T,Policies> & boost::numeric::interval::operator =(T1 const & v)
```

Границы Ctags · строки 207–216

```
209 Если (checking::is_nan(v))
209   Вызывает set_empty()
210 Иначе
211   Объявляет — rounding rnd;
212   Записывает в low значение rnd.conv_down(v)
213   Записывает в up значение rnd.conv_up (v)
215 Возвращает *this
```

<a id="sym-1706550"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 219 · function

```
interval<T,Policies> & boost::numeric::interval::operator =(interval<T,Policies> const & r)
```

Границы Ctags · строки 219–224

```
221 Записывает в low значение r.lower()
222 Записывает в up значение r.upper()
223 Возвращает *this
```

<a id="sym-1706551"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 227 · function

```
interval<T,Policies> & boost::numeric::interval::operator =(interval<T,Policies1> const & r)
```

Границы Ctags · строки 227–236

```
229 Операция — typedef typename Policies1::checking checking1;
230 Если (checking1::is_empty(r.lower(), r.upper()))
230   Вызывает set_empty()
231 Иначе
232   Записывает в low значение r.lower()
233   Записывает в up значение r.upper()
235 Возвращает *this
```

<a id="sym-1706552"></a>

## boost::numeric::interval::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 239 · function

```
interval<T,Policies> & boost::numeric::interval::operator =(interval<T1,Policies1> const & r)
```

Границы Ctags · строки 239–249

```
241 Операция — typedef typename Policies1::checking checking1;
242 Если (checking1::is_empty(r.lower(), r.upper()))
242   Вызывает set_empty()
243 Иначе
244   Объявляет — rounding rnd;
245   Записывает в low значение rnd.conv_down(r.lower())
246   Записывает в up значение rnd.conv_up (r.upper())
248 Возвращает *this
```

<a id="sym-1706553"></a>

## boost::numeric::interval::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 252 · function

```
void boost::numeric::interval::assign(const T & l,const T & u)
```

AST · строки 252–257

```
254 Если (checking::is_nan(l) || checking::is_nan(u) || !(l <= u))
255   Вызывает set_empty()
256 Иначе
256   Вызывает set(l, u)
```

<a id="sym-1706554"></a>

## boost::numeric::interval::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 260 · function

```
void boost::numeric::interval::set(const T & l,const T & u)
```

AST · строки 260–264

```
262 Записывает в low значение l
263 Записывает в up значение u
```

<a id="sym-1706555"></a>

## boost::numeric::interval::set_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 267 · function

```
void boost::numeric::interval::set_empty()
```

AST · строки 267–271

```
269 Записывает в low значение checking::empty_lower()
270 Записывает в up значение checking::empty_upper()
```

<a id="sym-1706556"></a>

## boost::numeric::interval::set_whole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 274 · function

```
void boost::numeric::interval::set_whole()
```

AST · строки 274–278

```
276 Записывает в low значение checking::neg_inf()
277 Записывает в up значение checking::pos_inf()
```

<a id="sym-1706557"></a>

## boost::numeric::interval::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 281 · function

```
interval<T,Policies> boost::numeric::interval::hull(const T & x,const T & y)
```

AST · строки 281–292

```
283 Объявляет — bool bad_x = checking::is_nan(x);
284 Объявляет — bool bad_y = checking::is_nan(y);
285 Если (bad_x)
286   Если (bad_y)
286     Возвращает interval::empty()
287   Иначе
287     Возвращает interval(y, y, true)
288 Иначе
289   Если (bad_y)
289     Возвращает interval(x, x, true)
290 Если (x <= y)
290   Возвращает interval(x, y, true)
291 Иначе
291   Возвращает interval(y, x, true)
```

<a id="sym-1706558"></a>

## boost::numeric::interval::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 295 · function

```
interval<T,Policies> boost::numeric::interval::empty()
```

AST · строки 295–299

```
297 Возвращает interval<T, Policies>(checking::empty_lower(), checking::empty_upper(), true)
```

<a id="sym-1706559"></a>

## boost::numeric::interval::whole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 302 · function

```
interval<T,Policies> boost::numeric::interval::whole()
```

AST · строки 302–305

```
304 Возвращает interval<T, Policies>(checking::neg_inf(), checking::pos_inf(), true)
```

<a id="sym-1706560"></a>

## boost::numeric::interval::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 308 · function

```
const T & boost::numeric::interval::lower() const
```

Границы Ctags · строки 308–311

```
310 Возвращает low
```

<a id="sym-1706561"></a>

## boost::numeric::interval::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 314 · function

```
const T & boost::numeric::interval::upper() const
```

Границы Ctags · строки 314–317

```
316 Возвращает up
```

<a id="sym-1706562"></a>

## boost::numeric::interval::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 324 · function

```
bool boost::numeric::interval::operator <(const interval_holder & r) const
```

AST · строки 324–331

```
326 Если (!checking::is_empty(low, up))
327   Если (up < r.low)
327     Возвращает true
328   Иначе
328     Если (low >= r.up)
328       Возвращает false
330 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706563"></a>

## boost::numeric::interval::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 334 · function

```
bool boost::numeric::interval::operator >(const interval_holder & r) const
```

AST · строки 334–341

```
336 Если (!checking::is_empty(low, up))
337   Если (low > r.up)
337     Возвращает true
338   Иначе
338     Если (up <= r.low)
338       Возвращает false
340 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706564"></a>

## boost::numeric::interval::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 344 · function

```
bool boost::numeric::interval::operator <=(const interval_holder & r) const
```

AST · строки 344–351

```
346 Если (!checking::is_empty(low, up))
347   Если (up <= r.low)
347     Возвращает true
348   Иначе
348     Если (low > r.up)
348       Возвращает false
350 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706565"></a>

## boost::numeric::interval::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 354 · function

```
bool boost::numeric::interval::operator >=(const interval_holder & r) const
```

AST · строки 354–361

```
356 Если (!checking::is_empty(low, up))
357   Если (low >= r.up)
357     Возвращает true
358   Иначе
358     Если (up < r.low)
358       Возвращает false
360 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706566"></a>

## boost::numeric::interval::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 364 · function

```
bool boost::numeric::interval::operator ==(const interval_holder & r) const
```

AST · строки 364–371

```
366 Если (!checking::is_empty(low, up))
367   Если (up == r.low && low == r.up)
367     Возвращает true
368   Иначе
368     Если (up < r.low || low > r.up)
368       Возвращает false
370 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706567"></a>

## boost::numeric::interval::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 374 · function

```
bool boost::numeric::interval::operator !=(const interval_holder & r) const
```

AST · строки 374–381

```
376 Если (!checking::is_empty(low, up))
377   Если (up < r.low || low > r.up)
377     Возвращает true
378   Иначе
378     Если (up == r.low && low == r.up)
378       Возвращает false
380 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706568"></a>

## boost::numeric::interval::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 388 · function

```
bool boost::numeric::interval::operator <(const number_holder & r) const
```

AST · строки 388–395

```
390 Если (!checking::is_empty(low, up))
391   Если (up < r.val)
391     Возвращает true
392   Иначе
392     Если (low >= r.val)
392       Возвращает false
394 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706569"></a>

## boost::numeric::interval::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 398 · function

```
bool boost::numeric::interval::operator >(const number_holder & r) const
```

AST · строки 398–405

```
400 Если (!checking::is_empty(low, up))
401   Если (low > r.val)
401     Возвращает true
402   Иначе
402     Если (up <= r.val)
402       Возвращает false
404 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706570"></a>

## boost::numeric::interval::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 408 · function

```
bool boost::numeric::interval::operator <=(const number_holder & r) const
```

AST · строки 408–415

```
410 Если (!checking::is_empty(low, up))
411   Если (up <= r.val)
411     Возвращает true
412   Иначе
412     Если (low > r.val)
412       Возвращает false
414 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706571"></a>

## boost::numeric::interval::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 418 · function

```
bool boost::numeric::interval::operator >=(const number_holder & r) const
```

AST · строки 418–425

```
420 Если (!checking::is_empty(low, up))
421   Если (low >= r.val)
421     Возвращает true
422   Иначе
422     Если (up < r.val)
422       Возвращает false
424 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706572"></a>

## boost::numeric::interval::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 428 · function

```
bool boost::numeric::interval::operator ==(const number_holder & r) const
```

AST · строки 428–435

```
430 Если (!checking::is_empty(low, up))
431   Если (up == r.val && low == r.val)
431     Возвращает true
432   Иначе
432     Если (up < r.val || low > r.val)
432       Возвращает false
434 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706573"></a>

## boost::numeric::interval::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/interval.hpp, строка 438 · function

```
bool boost::numeric::interval::operator !=(const number_holder & r) const
```

AST · строки 438–445

```
440 Если (!checking::is_empty(low, up))
441   Если (up < r.val || low > r.val)
441     Возвращает true
442   Иначе
442     Если (up == r.val && low == r.val)
442       Возвращает false
444 Выбрасывает исключение — throw interval_lib::comparison_error();
```

<a id="sym-1706574"></a>

## boost::numeric::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/io.hpp, строка 28 · function

```
std::basic_ostream<CharType,CharTraits> & boost::numeric::operator <<(std::basic_ostream<CharType,CharTraits> & stream,interval<T,Policies> const & value)
```

Границы Ctags · строки 28–36

```
32 Если (empty(value))
33   Возвращает stream << "[]"
34 Иначе
35   Возвращает stream << '[' << lower(value) << ',' << upper(value) << ']'
```

<a id="sym-1706575"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 29 · function

```
I min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

Границы Ctags · строки 29–29

```
29 Возвращает I((bl::min)(), (bl::min)())
```

<a id="sym-1706576"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 30 · function

```
I max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

Границы Ctags · строки 30–30

```
30 Возвращает I((bl::max)(), (bl::max)())
```

<a id="sym-1706577"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 31 · function

```
I std::numeric_limits::epsilon()
```

Границы Ctags · строки 31–31

```
31 Возвращает I(bl::epsilon(), bl::epsilon())
```

<a id="sym-1706578"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 33 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(float_round_style,round_style=round_indeterminate)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1706579"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 34 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_iec559=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1706580"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 36 · function

```
I std::numeric_limits::infinity()
```

Возвращает результат I::whole без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–36

```
36 Возвращает I::whole()
```

<a id="sym-1706581"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 37 · function

```
I std::numeric_limits::quiet_NaN()
```

Возвращает результат I::empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37–37

```
37 Возвращает I::empty()
```

<a id="sym-1706582"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 38 · function

```
I std::numeric_limits::signaling_NaN()
```

Границы Ctags · строки 38–39

```
39 Возвращает I(bl::signaling_NaN(), bl::signaling_Nan())
```

<a id="sym-1706583"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 40 · function

```
I std::numeric_limits::denorm_min()
```

Границы Ctags · строки 40–41

```
41 Возвращает I(bl::denorm_min(), bl::denorm_min())
```

<a id="sym-1706584"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/limits.hpp, строка 43 · prototype

```
I std::numeric_limits::round_error()
```

Реализация для этой записи пока не установлена.

<a id="sym-1706585"></a>

## boost::numeric::interval_lib::rounded_arith_exact::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 28 · function

```
void boost::numeric::interval_lib::rounded_arith_exact::init()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1706586"></a>

## boost::numeric::interval_lib::rounded_arith_exact::conv_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 29 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::conv_down(U const & v)
```

AST · строки 29–29

```
29 Возвращает v
```

<a id="sym-1706587"></a>

## boost::numeric::interval_lib::rounded_arith_exact::conv_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 30 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::conv_up(U const & v)
```

AST · строки 30–30

```
30 Возвращает v
```

<a id="sym-1706588"></a>

## boost::numeric::interval_lib::rounded_arith_exact::add_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 31 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::add_down(const T & x,const T & y)
```

AST · строки 31–31

```
31 Возвращает x + y
```

<a id="sym-1706589"></a>

## boost::numeric::interval_lib::rounded_arith_exact::add_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 32 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::add_up(const T & x,const T & y)
```

AST · строки 32–32

```
32 Возвращает x + y
```

<a id="sym-1706590"></a>

## boost::numeric::interval_lib::rounded_arith_exact::sub_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 33 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::sub_down(const T & x,const T & y)
```

AST · строки 33–33

```
33 Возвращает x - y
```

<a id="sym-1706591"></a>

## boost::numeric::interval_lib::rounded_arith_exact::sub_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 34 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::sub_up(const T & x,const T & y)
```

AST · строки 34–34

```
34 Возвращает x - y
```

<a id="sym-1706592"></a>

## boost::numeric::interval_lib::rounded_arith_exact::mul_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 35 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::mul_down(const T & x,const T & y)
```

AST · строки 35–35

```
35 Возвращает x * y
```

<a id="sym-1706593"></a>

## boost::numeric::interval_lib::rounded_arith_exact::mul_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 36 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::mul_up(const T & x,const T & y)
```

AST · строки 36–36

```
36 Возвращает x * y
```

<a id="sym-1706594"></a>

## boost::numeric::interval_lib::rounded_arith_exact::div_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 37 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::div_down(const T & x,const T & y)
```

AST · строки 37–37

```
37 Возвращает x / y
```

<a id="sym-1706595"></a>

## boost::numeric::interval_lib::rounded_arith_exact::div_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 38 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::div_up(const T & x,const T & y)
```

AST · строки 38–38

```
38 Возвращает x / y
```

<a id="sym-1706596"></a>

## boost::numeric::interval_lib::rounded_arith_exact::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 39 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::median(const T & x,const T & y)
```

AST · строки 39–39

```
39 Возвращает (x + y) / 2
```

<a id="sym-1706597"></a>

## boost::numeric::interval_lib::rounded_arith_exact::sqrt_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 40 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::sqrt_down(const T & x)
```

AST · строки 40–41

```
41 Вызывает BOOST_NUMERIC_INTERVAL_using_math(sqrt)
41 Возвращает sqrt(x)
```

<a id="sym-1706598"></a>

## boost::numeric::interval_lib::rounded_arith_exact::sqrt_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 42 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::sqrt_up(const T & x)
```

AST · строки 42–43

```
43 Вызывает BOOST_NUMERIC_INTERVAL_using_math(sqrt)
43 Возвращает sqrt(x)
```

<a id="sym-1706599"></a>

## boost::numeric::interval_lib::rounded_arith_exact::int_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 44 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::int_down(const T & x)
```

AST · строки 44–45

```
45 Вызывает BOOST_NUMERIC_INTERVAL_using_math(floor)
45 Возвращает floor(x)
```

<a id="sym-1706600"></a>

## boost::numeric::interval_lib::rounded_arith_exact::int_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 46 · function

```
T boost::numeric::interval_lib::rounded_arith_exact::int_up(const T & x)
```

AST · строки 46–47

```
47 Вызывает BOOST_NUMERIC_INTERVAL_using_math(ceil)
47 Возвращает ceil(x)
```

<a id="sym-1706601"></a>

## boost::numeric::interval_lib::rounded_arith_std::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 55 · function

```
void boost::numeric::interval_lib::rounded_arith_std::init()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1706602"></a>

## boost::numeric::interval_lib::rounded_arith_std::conv_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 56 · function

```
T boost::numeric::interval_lib::rounded_arith_std::conv_down(U const & v)
```

Передаёт управление BOOST_DN с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает BOOST_DN(v)
```

<a id="sym-1706603"></a>

## boost::numeric::interval_lib::rounded_arith_std::conv_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 57 · function

```
T boost::numeric::interval_lib::rounded_arith_std::conv_up(U const & v)
```

Передаёт управление BOOST_UP с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает BOOST_UP(v)
```

<a id="sym-1706604"></a>

## boost::numeric::interval_lib::rounded_arith_std::add_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 58 · function

```
T boost::numeric::interval_lib::rounded_arith_std::add_down(const T & x,const T & y)
```

Передаёт управление BOOST_DN с аргументами x + y. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает BOOST_DN(x + y)
```

<a id="sym-1706605"></a>

## boost::numeric::interval_lib::rounded_arith_std::sub_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 59 · function

```
T boost::numeric::interval_lib::rounded_arith_std::sub_down(const T & x,const T & y)
```

Передаёт управление BOOST_DN с аргументами x - y. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает BOOST_DN(x - y)
```

<a id="sym-1706606"></a>

## boost::numeric::interval_lib::rounded_arith_std::mul_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 60 · function

```
T boost::numeric::interval_lib::rounded_arith_std::mul_down(const T & x,const T & y)
```

Передаёт управление BOOST_DN с аргументами x * y. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает BOOST_DN(x * y)
```

<a id="sym-1706607"></a>

## boost::numeric::interval_lib::rounded_arith_std::div_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 61 · function

```
T boost::numeric::interval_lib::rounded_arith_std::div_down(const T & x,const T & y)
```

Передаёт управление BOOST_DN с аргументами x / y. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает BOOST_DN(x / y)
```

<a id="sym-1706608"></a>

## boost::numeric::interval_lib::rounded_arith_std::add_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 62 · function

```
T boost::numeric::interval_lib::rounded_arith_std::add_up(const T & x,const T & y)
```

Передаёт управление BOOST_UP с аргументами x + y. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает BOOST_UP(x + y)
```

<a id="sym-1706609"></a>

## boost::numeric::interval_lib::rounded_arith_std::sub_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 63 · function

```
T boost::numeric::interval_lib::rounded_arith_std::sub_up(const T & x,const T & y)
```

Передаёт управление BOOST_UP с аргументами x - y. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает BOOST_UP(x - y)
```

<a id="sym-1706610"></a>

## boost::numeric::interval_lib::rounded_arith_std::mul_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 64 · function

```
T boost::numeric::interval_lib::rounded_arith_std::mul_up(const T & x,const T & y)
```

Передаёт управление BOOST_UP с аргументами x * y. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает BOOST_UP(x * y)
```

<a id="sym-1706611"></a>

## boost::numeric::interval_lib::rounded_arith_std::div_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 65 · function

```
T boost::numeric::interval_lib::rounded_arith_std::div_up(const T & x,const T & y)
```

Передаёт управление BOOST_UP с аргументами x / y. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает BOOST_UP(x / y)
```

<a id="sym-1706612"></a>

## boost::numeric::interval_lib::rounded_arith_std::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 66 · function

```
T boost::numeric::interval_lib::rounded_arith_std::median(const T & x,const T & y)
```

AST · строки 66–66

```
66 Вызывает BOOST_NR((x + y) / 2)
```

<a id="sym-1706613"></a>

## boost::numeric::interval_lib::rounded_arith_std::sqrt_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 67 · function

```
T boost::numeric::interval_lib::rounded_arith_std::sqrt_down(const T & x)
```

AST · строки 67–68

```
68 Вызывает BOOST_NUMERIC_INTERVAL_using_math(sqrt)
68 Вызывает BOOST_DN(sqrt(x))
```

<a id="sym-1706614"></a>

## boost::numeric::interval_lib::rounded_arith_std::sqrt_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 69 · function

```
T boost::numeric::interval_lib::rounded_arith_std::sqrt_up(const T & x)
```

AST · строки 69–70

```
70 Вызывает BOOST_NUMERIC_INTERVAL_using_math(sqrt)
70 Вызывает BOOST_UP(sqrt(x))
```

<a id="sym-1706615"></a>

## boost::numeric::interval_lib::rounded_arith_std::int_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 71 · function

```
T boost::numeric::interval_lib::rounded_arith_std::int_down(const T & x)
```

AST · строки 71–71

```
71 Вызывает this->downward()
71 Возвращает this->to_int(x)
```

<a id="sym-1706616"></a>

## boost::numeric::interval_lib::rounded_arith_std::int_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 72 · function

```
T boost::numeric::interval_lib::rounded_arith_std::int_up(const T & x)
```

AST · строки 72–72

```
72 Вызывает this->upward()
72 Возвращает this->to_int(x)
```

<a id="sym-1706617"></a>

## boost::numeric::interval_lib::rounded_arith_opp::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 80 · function

```
void boost::numeric::interval_lib::rounded_arith_opp::init()
```

Передаёт управление this->upward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает this->upward()
```

<a id="sym-1706618"></a>

## boost::numeric::interval_lib::rounded_arith_opp::conv_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 93 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::conv_down(U const & v)
```

Передаёт управление BOOST_UP_NEG с аргументами -v. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает BOOST_UP_NEG(-v)
```

<a id="sym-1706619"></a>

## boost::numeric::interval_lib::rounded_arith_opp::conv_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 94 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::conv_up(U const & v)
```

Передаёт управление BOOST_UP с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает BOOST_UP(v)
```

<a id="sym-1706620"></a>

## boost::numeric::interval_lib::rounded_arith_opp::add_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 95 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::add_down(const T & x,const T & y)
```

AST · строки 95–95

```
95 Вызывает BOOST_UP_NEG((-x) - y)
```

<a id="sym-1706621"></a>

## boost::numeric::interval_lib::rounded_arith_opp::sub_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 96 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::sub_down(const T & x,const T & y)
```

Передаёт управление BOOST_UP_NEG с аргументами y - x. Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает BOOST_UP_NEG(y - x)
```

<a id="sym-1706622"></a>

## boost::numeric::interval_lib::rounded_arith_opp::mul_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 97 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::mul_down(const T & x,const T & y)
```

AST · строки 97–97

```
97 Вызывает BOOST_UP_NEG(x * (-y))
```

<a id="sym-1706623"></a>

## boost::numeric::interval_lib::rounded_arith_opp::div_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 98 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::div_down(const T & x,const T & y)
```

AST · строки 98–98

```
98 Вызывает BOOST_UP_NEG(x / (-y))
```

<a id="sym-1706624"></a>

## boost::numeric::interval_lib::rounded_arith_opp::add_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 99 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::add_up(const T & x,const T & y)
```

Передаёт управление BOOST_UP с аргументами x + y. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает BOOST_UP(x + y)
```

<a id="sym-1706625"></a>

## boost::numeric::interval_lib::rounded_arith_opp::sub_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 100 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::sub_up(const T & x,const T & y)
```

Передаёт управление BOOST_UP с аргументами x - y. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает BOOST_UP(x - y)
```

<a id="sym-1706626"></a>

## boost::numeric::interval_lib::rounded_arith_opp::mul_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 101 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::mul_up(const T & x,const T & y)
```

Передаёт управление BOOST_UP с аргументами x * y. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает BOOST_UP(x * y)
```

<a id="sym-1706627"></a>

## boost::numeric::interval_lib::rounded_arith_opp::div_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 102 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::div_up(const T & x,const T & y)
```

Передаёт управление BOOST_UP с аргументами x / y. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает BOOST_UP(x / y)
```

<a id="sym-1706628"></a>

## boost::numeric::interval_lib::rounded_arith_opp::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 103 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::median(const T & x,const T & y)
```

AST · строки 103–103

```
103 Вызывает BOOST_NR((x + y) / 2)
```

<a id="sym-1706629"></a>

## boost::numeric::interval_lib::rounded_arith_opp::sqrt_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 104 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::sqrt_down(const T & x)
```

AST · строки 104–105

```
105 Вызывает BOOST_NUMERIC_INTERVAL_using_math(sqrt)
105 Вызывает BOOST_DN(sqrt(x))
```

<a id="sym-1706630"></a>

## boost::numeric::interval_lib::rounded_arith_opp::sqrt_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 106 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::sqrt_up(const T & x)
```

AST · строки 106–107

```
107 Вызывает BOOST_NUMERIC_INTERVAL_using_math(sqrt)
107 Вызывает BOOST_UP(sqrt(x))
```

<a id="sym-1706631"></a>

## boost::numeric::interval_lib::rounded_arith_opp::int_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 108 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::int_down(const T & x)
```

AST · строки 108–108

```
108 Возвращает -this->to_int(-x)
```

<a id="sym-1706632"></a>

## boost::numeric::interval_lib::rounded_arith_opp::int_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounded_arith.hpp, строка 109 · function

```
T boost::numeric::interval_lib::rounded_arith_opp::int_up(const T & x)
```

Возвращает результат this->to_int с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает this->to_int(x)
```

<a id="sym-1706633"></a>

## boost::numeric::interval_lib::rounding_control::get_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounding.hpp, строка 25 · function

```
void boost::numeric::interval_lib::rounding_control::get_rounding_mode(rounding_mode &)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1706634"></a>

## boost::numeric::interval_lib::rounding_control::set_rounding_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounding.hpp, строка 26 · function

```
void boost::numeric::interval_lib::rounding_control::set_rounding_mode(rounding_mode)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1706635"></a>

## boost::numeric::interval_lib::rounding_control::upward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounding.hpp, строка 27 · function

```
void boost::numeric::interval_lib::rounding_control::upward()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1706636"></a>

## boost::numeric::interval_lib::rounding_control::downward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounding.hpp, строка 28 · function

```
void boost::numeric::interval_lib::rounding_control::downward()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1706637"></a>

## boost::numeric::interval_lib::rounding_control::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounding.hpp, строка 29 · function

```
void boost::numeric::interval_lib::rounding_control::to_nearest()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1706638"></a>

## boost::numeric::interval_lib::rounding_control::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounding.hpp, строка 30 · function

```
const T & boost::numeric::interval_lib::rounding_control::to_int(const T & x)
```

Границы Ctags · строки 30–30

```
30 Возвращает x
```

<a id="sym-1706639"></a>

## boost::numeric::interval_lib::rounding_control::force_rounding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounding.hpp, строка 31 · function

```
const T & boost::numeric::interval_lib::rounding_control::force_rounding(const T & x)
```

Границы Ctags · строки 31–31

```
31 Возвращает x
```

<a id="sym-1706640"></a>

## boost::numeric::interval_lib::save_state::save_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounding.hpp, строка 79 · function

```
boost::numeric::interval_lib::save_state::save_state()
```

AST · строки 79–82

```
80 Вызывает this->get_rounding_mode(mode)
81 Вызывает this->init()
```

<a id="sym-1706641"></a>

## boost::numeric::interval_lib::save_state::~save_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/rounding.hpp, строка 83 · function

```
boost::numeric::interval_lib::save_state::~save_state()
```

Передаёт управление this->set_rounding_mode с аргументами mode. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает this->set_rounding_mode(mode)
```

<a id="sym-1706642"></a>

## boost::numeric::exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 28 · function

```
interval<T,Policies> boost::numeric::exp(const interval<T,Policies> & x)
```

AST · строки 28–35

```
30 Операция — typedef interval<T, Policies> I;
31 Если (interval_lib::detail::test_input(x))
32   Возвращает I::empty()
33 Объявляет — typename Policies::rounding rnd;
34 Возвращает I(rnd.exp_down(x.lower()), rnd.exp_up(x.upper()), true)
```

<a id="sym-1706643"></a>

## boost::numeric::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 38 · function

```
interval<T,Policies> boost::numeric::log(const interval<T,Policies> & x)
```

AST · строки 38–49

```
40 Операция — typedef interval<T, Policies> I;
41 Если (interval_lib::detail::test_input(x) || !interval_lib::user::is_pos(x.upper()))
43   Возвращает I::empty()
44 Объявляет — typename Policies::rounding rnd;
45 Операция — typedef typename Policies::checking checking;
46 Объявляет — T l = !interval_lib::user::is_pos(x.lower()) ? checking::neg_inf() : rnd.log_down(x.lower());
48 Возвращает I(l, rnd.log_up(x.upper()), true)
```

<a id="sym-1706644"></a>

## boost::numeric::cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 52 · function

```
interval<T,Policies> boost::numeric::cos(const interval<T,Policies> & x)
```

AST с фрагментами · строки 52–78

```
54 Если (interval_lib::detail::test_input(x))
55   Возвращает interval<T, Policies>::empty()
56 Объявляет — typename Policies::rounding rnd;
57 Операция — typedef interval<T, Policies> I;
58 Операция — typedef typename interval_lib::unprotect<I>::type R;
61 Объявляет — const R pi2 = interval_lib::pi_twice<R>();
62 Объявляет — R tmp = fmod((const R&)x, pi2);
63 Если (width(tmp) >= pi2.lower())
64   Возвращает I(static_cast<T>(-1), static_cast<T>(1), true)
65 Если (tmp.lower() >= interval_lib::constants::pi_upper<T>())
66   Возвращает -cos(tmp - interval_lib::pi<R>())
67 Объявляет — T l = tmp.lower();
68 Объявляет — T u = tmp.upper();
70 Вызывает BOOST_USING_STD_MIN()
72 Если (u <= interval_lib::constants::pi_lower<T>())
73   Возвращает I(rnd.cos_down(u), rnd.cos_up(l), true)
74 Иначе
74   Если (u <= pi2.lower())
75     Возвращает I(static_cast<T>(-1), rnd.cos_up(min BOOST_PREVENT_MACRO_SUBSTITUTION(rnd.sub_down(pi2.lower(), u), l)), true)
76   Иначе
77     Возвращает I(static_cast<T>(-1), static_cast<T>(1), true)
```

<a id="sym-1706645"></a>

## boost::numeric::sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 81 · function

```
interval<T,Policies> boost::numeric::sin(const interval<T,Policies> & x)
```

AST · строки 81–91

```
83 Операция — typedef interval<T, Policies> I;
84 Если (interval_lib::detail::test_input(x))
85   Возвращает I::empty()
86 Объявляет — typename Policies::rounding rnd;
87 Операция — typedef typename interval_lib::unprotect<I>::type R;
88 Объявляет — I r = cos((const R&)x - interval_lib::pi_half<R>());
89 Операция — (void)&rnd
90 Возвращает r
```

<a id="sym-1706646"></a>

## boost::numeric::tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 94 · function

```
interval<T,Policies> boost::numeric::tan(const interval<T,Policies> & x)
```

AST · строки 94–111

```
96 Операция — typedef interval<T, Policies> I;
97 Если (interval_lib::detail::test_input(x))
98   Возвращает I::empty()
99 Объявляет — typename Policies::rounding rnd;
100 Операция — typedef typename interval_lib::unprotect<I>::type R;
103 Объявляет — const R pi = interval_lib::pi<R>();
104 Объявляет — R tmp = fmod((const R&)x, pi);
105 Объявляет — const T pi_half_d = interval_lib::constants::pi_half_lower<T>();
106 Если (tmp.lower() >= pi_half_d)
107   Обновляет tmp операцией -= с pi
108 Если (tmp.lower() <= -pi_half_d || tmp.upper() >= pi_half_d)
109   Возвращает I::whole()
110 Возвращает I(rnd.tan_down(tmp.lower()), rnd.tan_up(tmp.upper()), true)
```

<a id="sym-1706647"></a>

## boost::numeric::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 114 · function

```
interval<T,Policies> boost::numeric::asin(const interval<T,Policies> & x)
```

AST · строки 114–128

```
116 Операция — typedef interval<T, Policies> I;
117 Если (interval_lib::detail::test_input(x) || x.upper() < static_cast<T>(-1) || x.lower() > static_cast<T>(1))
119   Возвращает I::empty()
120 Объявляет — typename Policies::rounding rnd;
121 Объявляет — T l = (x.lower() <= static_cast<T>(-1)) ? -interval_lib::constants::pi_half_upper<T>() : rnd.asin_down(x.lower());
124 Объявляет — T u = (x.upper() >= static_cast<T>(1) ) ? interval_lib::constants::pi_half_upper<T>() : rnd.asin_up (x.upper());
127 Возвращает I(l, u, true)
```

<a id="sym-1706648"></a>

## boost::numeric::acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 131 · function

```
interval<T,Policies> boost::numeric::acos(const interval<T,Policies> & x)
```

AST · строки 131–145

```
133 Операция — typedef interval<T, Policies> I;
134 Если (interval_lib::detail::test_input(x) || x.upper() < static_cast<T>(-1) || x.lower() > static_cast<T>(1))
136   Возвращает I::empty()
137 Объявляет — typename Policies::rounding rnd;
138 Объявляет — T l = (x.upper() >= static_cast<T>(1) ) ? static_cast<T>(0) : rnd.acos_down(x.upper());
141 Объявляет — T u = (x.lower() <= static_cast<T>(-1)) ? interval_lib::constants::pi_upper<T>() : rnd.acos_up (x.lower());
144 Возвращает I(l, u, true)
```

<a id="sym-1706649"></a>

## boost::numeric::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 148 · function

```
interval<T,Policies> boost::numeric::atan(const interval<T,Policies> & x)
```

AST · строки 148–155

```
150 Операция — typedef interval<T, Policies> I;
151 Если (interval_lib::detail::test_input(x))
152   Возвращает I::empty()
153 Объявляет — typename Policies::rounding rnd;
154 Возвращает I(rnd.atan_down(x.lower()), rnd.atan_up(x.upper()), true)
```

<a id="sym-1706650"></a>

## boost::numeric::sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 158 · function

```
interval<T,Policies> boost::numeric::sinh(const interval<T,Policies> & x)
```

AST · строки 158–165

```
160 Операция — typedef interval<T, Policies> I;
161 Если (interval_lib::detail::test_input(x))
162   Возвращает I::empty()
163 Объявляет — typename Policies::rounding rnd;
164 Возвращает I(rnd.sinh_down(x.lower()), rnd.sinh_up(x.upper()), true)
```

<a id="sym-1706651"></a>

## boost::numeric::cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 168 · function

```
interval<T,Policies> boost::numeric::cosh(const interval<T,Policies> & x)
```

AST · строки 168–180

```
170 Операция — typedef interval<T, Policies> I;
171 Если (interval_lib::detail::test_input(x))
172   Возвращает I::empty()
173 Объявляет — typename Policies::rounding rnd;
174 Если (interval_lib::user::is_neg(x.upper()))
175   Возвращает I(rnd.cosh_down(x.upper()), rnd.cosh_up(x.lower()), true)
176 Иначе
176   Если (!interval_lib::user::is_neg(x.lower()))
177     Возвращает I(rnd.cosh_down(x.lower()), rnd.cosh_up(x.upper()), true)
178   Иначе
179     Возвращает I(static_cast<T>(1), rnd.cosh_up(-x.lower() > x.upper() ? x.lower() : x.upper()), true)
```

<a id="sym-1706652"></a>

## boost::numeric::tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 183 · function

```
interval<T,Policies> boost::numeric::tanh(const interval<T,Policies> & x)
```

AST · строки 183–190

```
185 Операция — typedef interval<T, Policies> I;
186 Если (interval_lib::detail::test_input(x))
187   Возвращает I::empty()
188 Объявляет — typename Policies::rounding rnd;
189 Возвращает I(rnd.tanh_down(x.lower()), rnd.tanh_up(x.upper()), true)
```

<a id="sym-1706653"></a>

## boost::numeric::asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 193 · function

```
interval<T,Policies> boost::numeric::asinh(const interval<T,Policies> & x)
```

AST · строки 193–200

```
195 Операция — typedef interval<T, Policies> I;
196 Если (interval_lib::detail::test_input(x))
197   Возвращает I::empty()
198 Объявляет — typename Policies::rounding rnd;
199 Возвращает I(rnd.asinh_down(x.lower()), rnd.asinh_up(x.upper()), true)
```

<a id="sym-1706654"></a>

## boost::numeric::acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 203 · function

```
interval<T,Policies> boost::numeric::acosh(const interval<T,Policies> & x)
```

AST · строки 203–211

```
205 Операция — typedef interval<T, Policies> I;
206 Если (interval_lib::detail::test_input(x) || x.upper() < static_cast<T>(1))
207   Возвращает I::empty()
208 Объявляет — typename Policies::rounding rnd;
209 Объявляет — T l = x.lower() <= static_cast<T>(1) ? static_cast<T>(0) : rnd.acosh_down(x.lower());
210 Возвращает I(l, rnd.acosh_up(x.upper()), true)
```

<a id="sym-1706655"></a>

## boost::numeric::atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/transc.hpp, строка 214 · function

```
interval<T,Policies> boost::numeric::atanh(const interval<T,Policies> & x)
```

AST · строки 214–227

```
216 Операция — typedef interval<T, Policies> I;
217 Если (interval_lib::detail::test_input(x) || x.upper() < static_cast<T>(-1) || x.lower() > static_cast<T>(1))
219   Возвращает I::empty()
220 Объявляет — typename Policies::rounding rnd;
221 Операция — typedef typename Policies::checking checking;
222 Объявляет — T l = (x.lower() <= static_cast<T>(-1)) ? checking::neg_inf() : rnd.atanh_down(x.lower());
224 Объявляет — T u = (x.upper() >= static_cast<T>(1) ) ? checking::pos_inf() : rnd.atanh_up (x.upper());
226 Возвращает I(l, u, true)
```

<a id="sym-1706656"></a>

## boost::numeric::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 32 · function

```
const T & boost::numeric::lower(const interval<T,Policies> & x)
```

Возвращает результат x.lower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–35

```
34 Возвращает x.lower()
```

<a id="sym-1706657"></a>

## boost::numeric::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 38 · function

```
const T & boost::numeric::upper(const interval<T,Policies> & x)
```

Возвращает результат x.upper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–41

```
40 Возвращает x.upper()
```

<a id="sym-1706658"></a>

## boost::numeric::checked_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 44 · function

```
T boost::numeric::checked_lower(const interval<T,Policies> & x)
```

AST · строки 44–51

```
46 Если (empty(x))
47   Операция — typedef typename Policies::checking checking;
48   Возвращает checking::nan()
50 Возвращает x.lower()
```

<a id="sym-1706659"></a>

## boost::numeric::checked_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 54 · function

```
T boost::numeric::checked_upper(const interval<T,Policies> & x)
```

AST · строки 54–61

```
56 Если (empty(x))
57   Операция — typedef typename Policies::checking checking;
58   Возвращает checking::nan()
60 Возвращает x.upper()
```

<a id="sym-1706660"></a>

## boost::numeric::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 64 · function

```
T boost::numeric::width(const interval<T,Policies> & x)
```

AST · строки 64–69

```
66 Если (interval_lib::detail::test_input(x))
66   Возвращает static_cast<T>(0)
67 Объявляет — typename Policies::rounding rnd;
68 Возвращает rnd.sub_up(x.upper(), x.lower())
```

<a id="sym-1706661"></a>

## boost::numeric::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 72 · function

```
T boost::numeric::median(const interval<T,Policies> & x)
```

AST · строки 72–80

```
74 Если (interval_lib::detail::test_input(x))
75   Операция — typedef typename Policies::checking checking;
76   Возвращает checking::nan()
78 Объявляет — typename Policies::rounding rnd;
79 Возвращает rnd.median(x.lower(), x.upper())
```

<a id="sym-1706662"></a>

## boost::numeric::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 83 · function

```
interval<T,Policies> boost::numeric::widen(const interval<T,Policies> & x,const T & v)
```

AST · строки 83–90

```
85 Если (interval_lib::detail::test_input(x))
86   Возвращает interval<T, Policies>::empty()
87 Объявляет — typename Policies::rounding rnd;
88 Возвращает interval<T, Policies>(rnd.sub_down(x.lower(), v), rnd.add_up (x.upper(), v), true)
```

<a id="sym-1706663"></a>

## boost::numeric::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 97 · function

```
bool boost::numeric::empty(const interval<T,Policies> & x)
```

Возвращает результат interval_lib::detail::test_input с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает interval_lib::detail::test_input(x)
```

<a id="sym-1706664"></a>

## boost::numeric::zero_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 103 · function

```
bool boost::numeric::zero_in(const interval<T,Policies> & x)
```

AST · строки 103–108

```
105 Если (interval_lib::detail::test_input(x))
105   Возвращает false
106 Возвращает (!interval_lib::user::is_pos(x.lower())) && (!interval_lib::user::is_neg(x.upper()))
```

<a id="sym-1706665"></a>

## boost::numeric::in_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 111 · function

```
bool boost::numeric::in_zero(const interval<T,Policies> & x)
```

AST · строки 111–114

```
113 Возвращает zero_in<T, Policies>(x)
```

<a id="sym-1706666"></a>

## boost::numeric::in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 117 · function

```
bool boost::numeric::in(const T & x,const interval<T,Policies> & y)
```

AST · строки 117–121

```
119 Если (interval_lib::detail::test_input(x, y))
119   Возвращает false
120 Возвращает y.lower() <= x && x <= y.upper()
```

<a id="sym-1706667"></a>

## boost::numeric::subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 124 · function

```
bool boost::numeric::subset(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST · строки 124–129

```
127 Если (empty(x))
127   Возвращает true
128 Возвращает !empty(y) && y.lower() <= x.lower() && x.upper() <= y.upper()
```

<a id="sym-1706668"></a>

## boost::numeric::proper_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 132 · function

```
bool boost::numeric::proper_subset(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 132–139

```
135 Если (empty(y))
135   Возвращает false
136 Если (empty(x))
136   Возвращает true
137 Возвращает y.lower() <= x.lower() && x.upper() <= y.upper() && (y.lower() != x.lower() || x.upper() != y.upper())
```

<a id="sym-1706669"></a>

## boost::numeric::overlap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 142 · function

```
bool boost::numeric::overlap(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 142–148

```
145 Если (interval_lib::detail::test_input(x, y))
145   Возвращает false
146 Возвращает (x.lower() <= y.lower() && y.lower() <= x.upper()) || (y.lower() <= x.lower() && x.lower() <= y.upper())
```

<a id="sym-1706670"></a>

## boost::numeric::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 151 · function

```
bool boost::numeric::singleton(const interval<T,Policies> & x)
```

AST · строки 151–154

```
153 Возвращает !empty(x) && x.lower() == x.upper()
```

<a id="sym-1706671"></a>

## boost::numeric::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 157 · function

```
bool boost::numeric::equal(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

AST · строки 157–161

```
159 Если (empty(x))
159   Возвращает empty(y)
160 Возвращает !empty(y) && x.lower() == y.lower() && x.upper() == y.upper()
```

<a id="sym-1706672"></a>

## boost::numeric::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 164 · function

```
interval<T,Policies> boost::numeric::intersect(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST с фрагментами · строки 164–175

```
167 Вызывает BOOST_USING_STD_MIN()
168 Вызывает BOOST_USING_STD_MAX()
169 Если (interval_lib::detail::test_input(x, y))
170   Возвращает interval<T, Policies>::empty()
171 Объявляет — const T& l = max BOOST_PREVENT_MACRO_SUBSTITUTION(x.lower(), y.lower());
172 Объявляет — const T& u = min BOOST_PREVENT_MACRO_SUBSTITUTION(x.upper(), y.upper());
173 Если (l <= u)
173   Возвращает interval<T, Policies>(l, u, true)
174 Иначе
174   Возвращает interval<T, Policies>::empty()
```

<a id="sym-1706673"></a>

## boost::numeric::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 178 · function

```
interval<T,Policies> boost::numeric::hull(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST с фрагментами · строки 178–192

```
181 Вызывает BOOST_USING_STD_MIN()
182 Вызывает BOOST_USING_STD_MAX()
183 Объявляет — bool bad_x = interval_lib::detail::test_input(x);
184 Объявляет — bool bad_y = interval_lib::detail::test_input(y);
185 Если (bad_x)
186   Если (bad_y)
186     Возвращает interval<T, Policies>::empty()
187   Иначе
187     Возвращает y
188 Иначе
189   Если (bad_y)
189     Возвращает x
190 Возвращает interval<T, Policies>(min BOOST_PREVENT_MACRO_SUBSTITUTION(x.lower(), y.lower()), max BOOST_PREVENT_MACRO_SUBSTITUTION(x.upper(), y.upper()), true)
```

<a id="sym-1706674"></a>

## boost::numeric::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 195 · function

```
interval<T,Policies> boost::numeric::hull(const interval<T,Policies> & x,const T & y)
```

AST с фрагментами · строки 195–208

```
197 Вызывает BOOST_USING_STD_MIN()
198 Вызывает BOOST_USING_STD_MAX()
199 Объявляет — bool bad_x = interval_lib::detail::test_input(x);
200 Объявляет — bool bad_y = interval_lib::detail::test_input<T, Policies>(y);
201 Если (bad_y)
202   Если (bad_x)
202     Возвращает interval<T, Policies>::empty()
203   Иначе
203     Возвращает x
204 Иначе
205   Если (bad_x)
205     Возвращает interval<T, Policies>(y, y, true)
206 Возвращает interval<T, Policies>(min BOOST_PREVENT_MACRO_SUBSTITUTION(x.lower(), y), max BOOST_PREVENT_MACRO_SUBSTITUTION(x.upper(), y), true)
```

<a id="sym-1706675"></a>

## boost::numeric::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 211 · function

```
interval<T,Policies> boost::numeric::hull(const T & x,const interval<T,Policies> & y)
```

AST с фрагментами · строки 211–224

```
213 Вызывает BOOST_USING_STD_MIN()
214 Вызывает BOOST_USING_STD_MAX()
215 Объявляет — bool bad_x = interval_lib::detail::test_input<T, Policies>(x);
216 Объявляет — bool bad_y = interval_lib::detail::test_input(y);
217 Если (bad_x)
218   Если (bad_y)
218     Возвращает interval<T, Policies>::empty()
219   Иначе
219     Возвращает y
220 Иначе
221   Если (bad_y)
221     Возвращает interval<T, Policies>(x, x, true)
222 Возвращает interval<T, Policies>(min BOOST_PREVENT_MACRO_SUBSTITUTION(x, y.lower()), max BOOST_PREVENT_MACRO_SUBSTITUTION(x, y.upper()), true)
```

<a id="sym-1706676"></a>

## boost::numeric::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 227 · function

```
interval<T> boost::numeric::hull(const T & x,const T & y)
```

AST · строки 227–230

```
229 Возвращает interval<T>::hull(x, y)
```

<a id="sym-1706677"></a>

## boost::numeric::bisect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 234 · function

```
std::pair<interval<T,Policies>,interval<T,Policies>> boost::numeric::bisect(const interval<T,Policies> & x)
```

AST · строки 234–241

```
236 Операция — typedef interval<T, Policies> I;
237 Если (interval_lib::detail::test_input(x))
238   Возвращает std::pair<I,I>(I::empty(), I::empty())
239 Объявляет — const T m = median(x);
240 Возвращает std::pair<I,I>(I(x.lower(), m, true), I(m, x.upper(), true))
```

<a id="sym-1706678"></a>

## boost::numeric::norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 248 · function

```
T boost::numeric::norm(const interval<T,Policies> & x)
```

AST с фрагментами · строки 248–256

```
250 Если (interval_lib::detail::test_input(x))
251   Операция — typedef typename Policies::checking checking;
252   Возвращает checking::nan()
254 Вызывает BOOST_USING_STD_MAX()
255 Возвращает max BOOST_PREVENT_MACRO_SUBSTITUTION(static_cast<T>(-x.lower()), x.upper())
```

<a id="sym-1706679"></a>

## boost::numeric::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 259 · function

```
interval<T,Policies> boost::numeric::abs(const interval<T,Policies> & x)
```

AST с фрагментами · строки 259–268

```
261 Операция — typedef interval<T, Policies> I;
262 Если (interval_lib::detail::test_input(x))
263   Возвращает I::empty()
264 Если (!interval_lib::user::is_neg(x.lower()))
264   Возвращает x
265 Если (!interval_lib::user::is_pos(x.upper()))
265   Возвращает -x
266 Вызывает BOOST_USING_STD_MAX()
267 Возвращает I(static_cast<T>(0), max BOOST_PREVENT_MACRO_SUBSTITUTION(static_cast<T>(-x.lower()), x.upper()), true)
```

<a id="sym-1706680"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 271 · function

```
interval<T,Policies> max boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST с фрагментами · строки 271–279

```
274 Операция — typedef interval<T, Policies> I;
275 Если (interval_lib::detail::test_input(x, y))
276   Возвращает I::empty()
277 Вызывает BOOST_USING_STD_MAX()
278 Возвращает I(max BOOST_PREVENT_MACRO_SUBSTITUTION(x.lower(), y.lower()), max BOOST_PREVENT_MACRO_SUBSTITUTION(x.upper(), y.upper()), true)
```

<a id="sym-1706681"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 282 · function

```
interval<T,Policies> max boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const interval<T,Policies> & x,const T & y)
```

AST с фрагментами · строки 282–289

```
284 Операция — typedef interval<T, Policies> I;
285 Если (interval_lib::detail::test_input(x, y))
286   Возвращает I::empty()
287 Вызывает BOOST_USING_STD_MAX()
288 Возвращает I(max BOOST_PREVENT_MACRO_SUBSTITUTION(x.lower(), y), max BOOST_PREVENT_MACRO_SUBSTITUTION(x.upper(), y), true)
```

<a id="sym-1706682"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 292 · function

```
interval<T,Policies> max boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const T & x,const interval<T,Policies> & y)
```

AST с фрагментами · строки 292–299

```
294 Операция — typedef interval<T, Policies> I;
295 Если (interval_lib::detail::test_input(x, y))
296   Возвращает I::empty()
297 Вызывает BOOST_USING_STD_MAX()
298 Возвращает I(max BOOST_PREVENT_MACRO_SUBSTITUTION(x, y.lower()), max BOOST_PREVENT_MACRO_SUBSTITUTION(x, y.upper()), true)
```

<a id="sym-1706683"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 302 · function

```
interval<T,Policies> min boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

AST с фрагментами · строки 302–310

```
305 Операция — typedef interval<T, Policies> I;
306 Если (interval_lib::detail::test_input(x, y))
307   Возвращает I::empty()
308 Вызывает BOOST_USING_STD_MIN()
309 Возвращает I(min BOOST_PREVENT_MACRO_SUBSTITUTION(x.lower(), y.lower()), min BOOST_PREVENT_MACRO_SUBSTITUTION(x.upper(), y.upper()), true)
```

<a id="sym-1706684"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 313 · function

```
interval<T,Policies> min boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const interval<T,Policies> & x,const T & y)
```

AST с фрагментами · строки 313–320

```
315 Операция — typedef interval<T, Policies> I;
316 Если (interval_lib::detail::test_input(x, y))
317   Возвращает I::empty()
318 Вызывает BOOST_USING_STD_MIN()
319 Возвращает I(min BOOST_PREVENT_MACRO_SUBSTITUTION(x.lower(), y), min BOOST_PREVENT_MACRO_SUBSTITUTION(x.upper(), y), true)
```

<a id="sym-1706685"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility.hpp, строка 323 · function

```
interval<T,Policies> min boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const T & x,const interval<T,Policies> & y)
```

AST с фрагментами · строки 323–330

```
325 Операция — typedef interval<T, Policies> I;
326 Если (interval_lib::detail::test_input(x, y))
327   Возвращает I::empty()
328 Вызывает BOOST_USING_STD_MIN()
329 Возвращает I(min BOOST_PREVENT_MACRO_SUBSTITUTION(x, y.lower()), min BOOST_PREVENT_MACRO_SUBSTITUTION(x, y.upper()), true)
```

<a id="sym-1706686"></a>

## boost::numeric::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 28 · prototype

```
const T & boost::numeric::lower(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706656)

<a id="sym-1706687"></a>

## boost::numeric::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 31 · prototype

```
const T & boost::numeric::upper(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706657)

<a id="sym-1706688"></a>

## boost::numeric::checked_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 34 · prototype

```
T boost::numeric::checked_lower(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706658)

<a id="sym-1706689"></a>

## boost::numeric::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 37 · prototype

```
T boost::numeric::width(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706660)

<a id="sym-1706690"></a>

## boost::numeric::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 40 · prototype

```
T boost::numeric::median(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706661)

<a id="sym-1706691"></a>

## boost::numeric::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 43 · prototype

```
interval<T,Policies> boost::numeric::widen(const interval<T,Policies> & x,const T & v)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706662)

<a id="sym-1706692"></a>

## boost::numeric::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 50 · prototype

```
bool boost::numeric::empty(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706663)

<a id="sym-1706693"></a>

## boost::numeric::zero_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 53 · prototype

```
bool boost::numeric::zero_in(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706664)

<a id="sym-1706694"></a>

## boost::numeric::in_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 56 · prototype

```
bool boost::numeric::in_zero(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706665)

<a id="sym-1706695"></a>

## boost::numeric::in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 59 · prototype

```
bool boost::numeric::in(const T & x,const interval<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706666)

<a id="sym-1706696"></a>

## boost::numeric::subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 63 · prototype

```
bool boost::numeric::subset(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706667)

<a id="sym-1706697"></a>

## boost::numeric::proper_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 70 · prototype

```
bool boost::numeric::proper_subset(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706668)

<a id="sym-1706698"></a>

## boost::numeric::overlap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 77 · prototype

```
bool boost::numeric::overlap(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706669)

<a id="sym-1706699"></a>

## boost::numeric::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 83 · prototype

```
bool boost::numeric::singleton(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706670)

<a id="sym-1706700"></a>

## boost::numeric::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 87 · prototype

```
bool boost::numeric::equal(const interval<T,Policies1> & x,const interval<T,Policies2> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706671)

<a id="sym-1706701"></a>

## boost::numeric::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 94 · prototype

```
interval<T,Policies> boost::numeric::intersect(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706672)

<a id="sym-1706702"></a>

## boost::numeric::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 101 · prototype

```
interval<T,Policies> boost::numeric::hull(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706673)

<a id="sym-1706703"></a>

## boost::numeric::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 105 · prototype

```
interval<T,Policies> boost::numeric::hull(const interval<T,Policies> & x,const T & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706674)

<a id="sym-1706704"></a>

## boost::numeric::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 109 · prototype

```
interval<T,Policies> boost::numeric::hull(const T & x,const interval<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706675)

<a id="sym-1706705"></a>

## boost::numeric::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 112 · prototype

```
interval<T> boost::numeric::hull(const T & x,const T & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706676)

<a id="sym-1706706"></a>

## boost::numeric::bisect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 116 · prototype

```
std::pair<interval<T,Policies>,interval<T,Policies>> boost::numeric::bisect(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706677)

<a id="sym-1706707"></a>

## boost::numeric::norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 123 · prototype

```
T boost::numeric::norm(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706678)

<a id="sym-1706708"></a>

## boost::numeric::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 126 · prototype

```
interval<T,Policies> boost::numeric::abs(const interval<T,Policies> & x)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706679)

<a id="sym-1706709"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 130 · prototype

```
interval<T,Policies> max boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706680)

<a id="sym-1706710"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 137 · prototype

```
interval<T,Policies> max boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const interval<T,Policies> & x,const T & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706681)

<a id="sym-1706711"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 144 · prototype

```
interval<T,Policies> max boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const T & x,const interval<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706682)

<a id="sym-1706712"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 151 · prototype

```
interval<T,Policies> min boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const interval<T,Policies> & x,const interval<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706683)

<a id="sym-1706713"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 158 · prototype

```
interval<T,Policies> min boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const interval<T,Policies> & x,const T & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706684)

<a id="sym-1706714"></a>

## boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/interval/utility_fwd.hpp, строка 165 · prototype

```
interval<T,Policies> min boost::numeric::BOOST_PREVENT_MACRO_SUBSTITUTION(const T & x,const interval<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1707.md#sym-1706685)

<a id="sym-1706715"></a>

## boost::numeric::odeint::array_algebra::for_each1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 39 · function

```
void boost::numeric::odeint::array_algebra::for_each1(Array<T,dim> & s1,Op op)
```

AST · строки 39–43

```
41 Цикл — for( size_t i=0 ; i<dim ; ++i )
42   Вызывает op( s1[i] )
```

<a id="sym-1706716"></a>

## boost::numeric::odeint::array_algebra::for_each2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 47 · function

```
void boost::numeric::odeint::array_algebra::for_each2(Array<T,dim> & s1,const Array<T,dim> & s2,Op op)
```

AST · строки 47–52

```
50 Цикл — for( size_t i=0 ; i<dim ; ++i )
51   Вызывает op( s1[i] , s2[i] )
```

<a id="sym-1706717"></a>

## boost::numeric::odeint::array_algebra::for_each3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 56 · function

```
void boost::numeric::odeint::array_algebra::for_each3(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,Op op)
```

AST · строки 56–62

```
60 Цикл — for( size_t i=0 ; i<dim ; ++i )
61   Вызывает op( s1[i] , s2[i] , s3[i] )
```

<a id="sym-1706718"></a>

## boost::numeric::odeint::array_algebra::for_each3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 67 · function

```
void boost::numeric::odeint::array_algebra::for_each3(Array<T,dim> & s1,Array<T,dim> & s2,const Array<T,dim> & s3,Op op)
```

AST · строки 67–73

```
71 Цикл — for( size_t i=0 ; i<dim ; ++i )
72   Вызывает op( s1[i] , s2[i] , s3[i] )
```

<a id="sym-1706719"></a>

## boost::numeric::odeint::array_algebra::for_each4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 77 · function

```
void boost::numeric::odeint::array_algebra::for_each4(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,Op op)
```

AST · строки 77–84

```
82 Цикл — for( size_t i=0 ; i<dim ; ++i )
83   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] )
```

<a id="sym-1706720"></a>

## boost::numeric::odeint::array_algebra::for_each5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 88 · function

```
void boost::numeric::odeint::array_algebra::for_each5(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,Op op)
```

AST · строки 88–96

```
94 Цикл — for( size_t i=0 ; i<dim ; ++i )
95   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] )
```

<a id="sym-1706721"></a>

## boost::numeric::odeint::array_algebra::for_each6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 100 · function

```
void boost::numeric::odeint::array_algebra::for_each6(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,Op op)
```

AST · строки 100–109

```
107 Цикл — for( size_t i=0 ; i<dim ; ++i )
108   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] )
```

<a id="sym-1706722"></a>

## boost::numeric::odeint::array_algebra::for_each7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 113 · function

```
void boost::numeric::odeint::array_algebra::for_each7(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,const Array<T,dim> & s7,Op op)
```

AST · строки 113–123

```
121 Цикл — for( size_t i=0 ; i<dim ; ++i )
122   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] , s7[i] )
```

<a id="sym-1706723"></a>

## boost::numeric::odeint::array_algebra::for_each8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 127 · function

```
void boost::numeric::odeint::array_algebra::for_each8(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,const Array<T,dim> & s7,const Array<T,dim> & s8,Op op)
```

AST · строки 127–138

```
136 Цикл — for( size_t i=0 ; i<dim ; ++i )
137   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] , s7[i] , s8[i] )
```

<a id="sym-1706724"></a>

## boost::numeric::odeint::array_algebra::for_each9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 142 · function

```
void boost::numeric::odeint::array_algebra::for_each9(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,const Array<T,dim> & s7,const Array<T,dim> & s8,const Array<T,dim> & s9,Op op)
```

AST · строки 142–154

```
152 Цикл — for( size_t i=0 ; i<dim ; ++i )
153   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] , s7[i] , s8[i] , s9[i] )
```

<a id="sym-1706725"></a>

## boost::numeric::odeint::array_algebra::for_each10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 158 · function

```
void boost::numeric::odeint::array_algebra::for_each10(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,const Array<T,dim> & s7,const Array<T,dim> & s8,const Array<T,dim> & s9,const Array<T,dim> & s10,Op op)
```

AST · строки 158–171

```
169 Цикл — for( size_t i=0 ; i<dim ; ++i )
170   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] , s7[i] , s8[i] , s9[i] , s10[i] )
```

<a id="sym-1706726"></a>

## boost::numeric::odeint::array_algebra::for_each11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 175 · function

```
void boost::numeric::odeint::array_algebra::for_each11(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,const Array<T,dim> & s7,const Array<T,dim> & s8,const Array<T,dim> & s9,const Array<T,dim> & s10,const Array<T,dim> & s11,Op op)
```

AST · строки 175–189

```
187 Цикл — for( size_t i=0 ; i<dim ; ++i )
188   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] , s7[i] , s8[i] , s9[i] , s10[i] , s11[i] )
```

<a id="sym-1706727"></a>

## boost::numeric::odeint::array_algebra::for_each12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 193 · function

```
void boost::numeric::odeint::array_algebra::for_each12(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,const Array<T,dim> & s7,const Array<T,dim> & s8,const Array<T,dim> & s9,const Array<T,dim> & s10,const Array<T,dim> & s11,const Array<T,dim> & s12,Op op)
```

AST · строки 193–208

```
206 Цикл — for( size_t i=0 ; i<dim ; ++i )
207   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] , s7[i] , s8[i] , s9[i] , s10[i] , s11[i] , s12[i] )
```

<a id="sym-1706728"></a>

## boost::numeric::odeint::array_algebra::for_each13

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 212 · function

```
void boost::numeric::odeint::array_algebra::for_each13(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,const Array<T,dim> & s7,const Array<T,dim> & s8,const Array<T,dim> & s9,const Array<T,dim> & s10,const Array<T,dim> & s11,const Array<T,dim> & s12,const Array<T,dim> & s13,Op op)
```

AST · строки 212–228

```
226 Цикл — for( size_t i=0 ; i<dim ; ++i )
227   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] , s7[i] , s8[i] , s9[i] , s10[i] , s11[i] , s12[i] , s13[i] )
```

<a id="sym-1706729"></a>

## boost::numeric::odeint::array_algebra::for_each14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 232 · function

```
void boost::numeric::odeint::array_algebra::for_each14(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,const Array<T,dim> & s7,const Array<T,dim> & s8,const Array<T,dim> & s9,const Array<T,dim> & s10,const Array<T,dim> & s11,const Array<T,dim> & s12,const Array<T,dim> & s13,const Array<T,dim> & s14,Op op)
```

AST · строки 232–249

```
247 Цикл — for( size_t i=0 ; i<dim ; ++i )
248   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] , s7[i] , s8[i] , s9[i] , s10[i] , s11[i] , s12[i] , s13[i] , s14[i] )
```

<a id="sym-1706730"></a>

## boost::numeric::odeint::array_algebra::for_each15

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 253 · function

```
void boost::numeric::odeint::array_algebra::for_each15(Array<T,dim> & s1,const Array<T,dim> & s2,const Array<T,dim> & s3,const Array<T,dim> & s4,const Array<T,dim> & s5,const Array<T,dim> & s6,const Array<T,dim> & s7,const Array<T,dim> & s8,const Array<T,dim> & s9,const Array<T,dim> & s10,const Array<T,dim> & s11,const Array<T,dim> & s12,const Array<T,dim> & s13,const Array<T,dim> & s14,const Array<T,dim> & s15,Op op)
```

AST · строки 253–271

```
269 Цикл — for( size_t i=0 ; i<dim ; ++i )
270   Вызывает op( s1[i] , s2[i] , s3[i] , s4[i] , s5[i] , s6[i] , s7[i] , s8[i] , s9[i] , s10[i] , s11[i] , s12[i] , s13[i] , s14[i] , s15[i] )
```

<a id="sym-1706731"></a>

## boost::numeric::odeint::array_algebra::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/array_algebra.hpp, строка 276 · function

```
norm_result_type<Array<T,dim>>::type boost::numeric::odeint::array_algebra::norm_inf(const Array<T,dim> & s)
```

AST с фрагментами · строки 276–285

```
278 Вызывает BOOST_USING_STD_MAX()
279 Объявляет — using std::abs;
280 Операция — typedef typename norm_result_type< Array< T , dim > >::type result_type;
281 Объявляет — result_type init = static_cast< result_type >( 0 );
282 Цикл — for( size_t i=0 ; i<dim ; ++i )
283   Обновляет init операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION ( init , static_cast< result_type >(abs(s[i])) )
284 Возвращает init
```

<a id="sym-1706732"></a>

## boost::numeric::odeint::default_operations::scale::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 48 · function

```
boost::numeric::odeint::default_operations::scale::scale(Fac1 alpha1)
```

AST · строки 48–48

```
48 Инициализирует — : m_alpha1( alpha1 )
48 Пустое тело функции.
```

<a id="sym-1706733"></a>

## boost::numeric::odeint::default_operations::scale::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 51 · function

```
void boost::numeric::odeint::default_operations::scale::operator ()(T1 & t1) const
```

AST · строки 51–54

```
53 Обновляет t1 операцией *= с m_alpha1
```

<a id="sym-1706734"></a>

## boost::numeric::odeint::default_operations::scale_sum1::scale_sum1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 64 · function

```
boost::numeric::odeint::default_operations::scale_sum1::scale_sum1(Fac1 alpha1)
```

AST · строки 64–64

```
64 Инициализирует — : m_alpha1( alpha1 )
64 Пустое тело функции.
```

<a id="sym-1706735"></a>

## boost::numeric::odeint::default_operations::scale_sum1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 67 · function

```
void boost::numeric::odeint::default_operations::scale_sum1::operator ()(T1 & t1,const T2 & t2) const
```

AST · строки 67–70

```
69 Записывает в t1 значение m_alpha1 * t2
```

<a id="sym-1706736"></a>

## boost::numeric::odeint::default_operations::scale_sum2::scale_sum2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 82 · function

```
boost::numeric::odeint::default_operations::scale_sum2::scale_sum2(Fac1 alpha1,Fac2 alpha2)
```

AST · строки 82–82

```
82 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 )
82 Пустое тело функции.
```

<a id="sym-1706737"></a>

## boost::numeric::odeint::default_operations::scale_sum2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 85 · function

```
void boost::numeric::odeint::default_operations::scale_sum2::operator ()(T1 & t1,const T2 & t2,const T3 & t3) const
```

AST · строки 85–88

```
87 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3
```

<a id="sym-1706738"></a>

## boost::numeric::odeint::default_operations::scale_sum3::scale_sum3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 101 · function

```
boost::numeric::odeint::default_operations::scale_sum3::scale_sum3(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3)
```

AST · строки 101–102

```
102 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 )
102 Пустое тело функции.
```

<a id="sym-1706739"></a>

## boost::numeric::odeint::default_operations::scale_sum3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 105 · function

```
void boost::numeric::odeint::default_operations::scale_sum3::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4) const
```

AST · строки 105–108

```
107 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4
```

<a id="sym-1706740"></a>

## boost::numeric::odeint::default_operations::scale_sum4::scale_sum4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 122 · function

```
boost::numeric::odeint::default_operations::scale_sum4::scale_sum4(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4)
```

AST · строки 122–123

```
123 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 )
123 Пустое тело функции.
```

<a id="sym-1706741"></a>

## boost::numeric::odeint::default_operations::scale_sum4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 126 · function

```
void boost::numeric::odeint::default_operations::scale_sum4::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5) const
```

AST · строки 126–129

```
128 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5
```

<a id="sym-1706742"></a>

## boost::numeric::odeint::default_operations::scale_sum5::scale_sum5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 144 · function

```
boost::numeric::odeint::default_operations::scale_sum5::scale_sum5(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5)
```

AST · строки 144–145

```
145 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 )
145 Пустое тело функции.
```

<a id="sym-1706743"></a>

## boost::numeric::odeint::default_operations::scale_sum5::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 148 · function

```
void boost::numeric::odeint::default_operations::scale_sum5::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6) const
```

AST · строки 148–151

```
150 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6
```

<a id="sym-1706744"></a>

## boost::numeric::odeint::default_operations::scale_sum6::scale_sum6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 167 · function

```
boost::numeric::odeint::default_operations::scale_sum6::scale_sum6(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5,Fac6 alpha6)
```

AST · строки 167–168

```
168 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 )
168 Пустое тело функции.
```

<a id="sym-1706745"></a>

## boost::numeric::odeint::default_operations::scale_sum6::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 171 · function

```
void boost::numeric::odeint::default_operations::scale_sum6::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7) const
```

AST · строки 171–174

```
173 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6 + m_alpha6 * t7
```

<a id="sym-1706746"></a>

## boost::numeric::odeint::default_operations::scale_sum7::scale_sum7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 191 · function

```
boost::numeric::odeint::default_operations::scale_sum7::scale_sum7(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5,Fac6 alpha6,Fac7 alpha7)
```

AST · строки 191–193

```
193 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 ) , m_alpha7( alpha7 )
193 Пустое тело функции.
```

<a id="sym-1706747"></a>

## boost::numeric::odeint::default_operations::scale_sum7::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 196 · function

```
void boost::numeric::odeint::default_operations::scale_sum7::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8) const
```

AST · строки 196–199

```
198 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6 + m_alpha6 * t7 + m_alpha7 * t8
```

<a id="sym-1706748"></a>

## boost::numeric::odeint::default_operations::scale_sum8::scale_sum8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 217 · function

```
boost::numeric::odeint::default_operations::scale_sum8::scale_sum8(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5,Fac6 alpha6,Fac7 alpha7,Fac8 alpha8)
```

AST · строки 217–219

```
219 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 ) , m_alpha7( alpha7 ) , m_alpha8( alpha8 )
219 Пустое тело функции.
```

<a id="sym-1706749"></a>

## boost::numeric::odeint::default_operations::scale_sum8::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 222 · function

```
void boost::numeric::odeint::default_operations::scale_sum8::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8,const T9 & t9) const
```

AST · строки 222–225

```
224 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6 + m_alpha6 * t7 + m_alpha7 * t8 + m_alpha8 * t9
```

<a id="sym-1706750"></a>

## boost::numeric::odeint::default_operations::scale_sum9::scale_sum9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 243 · function

```
boost::numeric::odeint::default_operations::scale_sum9::scale_sum9(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5,Fac6 alpha6,Fac7 alpha7,Fac8 alpha8,Fac9 alpha9)
```

AST · строки 243–245

```
245 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 ) , m_alpha7( alpha7 ) , m_alpha8( alpha8 ) , m_alpha9( alpha9 )
245 Пустое тело функции.
```

<a id="sym-1706751"></a>

## boost::numeric::odeint::default_operations::scale_sum9::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 248 · function

```
void boost::numeric::odeint::default_operations::scale_sum9::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8,const T9 & t9,const T10 & t10) const
```

AST · строки 248–251

```
250 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6 + m_alpha6 * t7 + m_alpha7 * t8 + m_alpha8 * t9 + m_alpha9 * t10
```

<a id="sym-1706752"></a>

## boost::numeric::odeint::default_operations::scale_sum10::scale_sum10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 270 · function

```
boost::numeric::odeint::default_operations::scale_sum10::scale_sum10(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5,Fac6 alpha6,Fac7 alpha7,Fac8 alpha8,Fac9 alpha9,Fac10 alpha10)
```

AST · строки 270–272

```
272 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 ) , m_alpha7( alpha7 ) , m_alpha8( alpha8 ) , m_alpha9( alpha9 ) , m_alpha10( alpha10 )
272 Пустое тело функции.
```

<a id="sym-1706753"></a>

## boost::numeric::odeint::default_operations::scale_sum10::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 275 · function

```
void boost::numeric::odeint::default_operations::scale_sum10::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8,const T9 & t9,const T10 & t10,const T11 & t11) const
```

AST · строки 275–278

```
277 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6 + m_alpha6 * t7 + m_alpha7 * t8 + m_alpha8 * t9 + m_alpha9 * t10 + m_alpha10 * t11
```

<a id="sym-1706754"></a>

## boost::numeric::odeint::default_operations::scale_sum11::scale_sum11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 299 · function

```
boost::numeric::odeint::default_operations::scale_sum11::scale_sum11(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5,Fac6 alpha6,Fac7 alpha7,Fac8 alpha8,Fac9 alpha9,Fac10 alpha10,Fac11 alpha11)
```

AST · строки 299–302

```
302 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 ) , m_alpha7( alpha7 ) , m_alpha8( alpha8 ) , m_alpha9( alpha9 ) , m_alpha10( alpha10 ) , m_alpha11( alpha11 )
302 Пустое тело функции.
```

<a id="sym-1706755"></a>

## boost::numeric::odeint::default_operations::scale_sum11::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 305 · function

```
void boost::numeric::odeint::default_operations::scale_sum11::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8,const T9 & t9,const T10 & t10,const T11 & t11,const T12 & t12) const
```

AST · строки 305–308

```
307 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6 + m_alpha6 * t7 + m_alpha7 * t8 + m_alpha8 * t9 + m_alpha9 * t10 + m_alpha10 * t11 + m_alpha11 * t12
```

<a id="sym-1706756"></a>

## boost::numeric::odeint::default_operations::scale_sum12::scale_sum12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 329 · function

```
boost::numeric::odeint::default_operations::scale_sum12::scale_sum12(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5,Fac6 alpha6,Fac7 alpha7,Fac8 alpha8,Fac9 alpha9,Fac10 alpha10,Fac11 alpha11,Fac12 alpha12)
```

AST · строки 329–332

```
332 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 ) , m_alpha7( alpha7 ) , m_alpha8( alpha8 ) , m_alpha9( alpha9 ) , m_alpha10( alpha10 ) , m_alpha11( alpha11 ) , m_alpha12( alpha12 )
332 Пустое тело функции.
```

<a id="sym-1706757"></a>

## boost::numeric::odeint::default_operations::scale_sum12::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 335 · function

```
void boost::numeric::odeint::default_operations::scale_sum12::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8,const T9 & t9,const T10 & t10,const T11 & t11,const T12 & t12,const T13 & t13) const
```

AST · строки 335–338

```
337 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6 + m_alpha6 * t7 + m_alpha7 * t8 + m_alpha8 * t9 + m_alpha9 * t10 + m_alpha10 * t11 + m_alpha11 * t12 + m_alpha12 * t13
```

<a id="sym-1706758"></a>

## boost::numeric::odeint::default_operations::scale_sum13::scale_sum13

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 360 · function

```
boost::numeric::odeint::default_operations::scale_sum13::scale_sum13(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5,Fac6 alpha6,Fac7 alpha7,Fac8 alpha8,Fac9 alpha9,Fac10 alpha10,Fac11 alpha11,Fac12 alpha12,Fac13 alpha13)
```

AST · строки 360–363

```
363 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 ) , m_alpha7( alpha7 ) , m_alpha8( alpha8 ) , m_alpha9( alpha9 ) , m_alpha10( alpha10 ) , m_alpha11( alpha11 ) , m_alpha12( alpha12 ) , m_alpha13( alpha13 )
363 Пустое тело функции.
```

<a id="sym-1706759"></a>

## boost::numeric::odeint::default_operations::scale_sum13::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 366 · function

```
void boost::numeric::odeint::default_operations::scale_sum13::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8,const T9 & t9,const T10 & t10,const T11 & t11,const T12 & t12,const T13 & t13,const T14 & t14) const
```

AST · строки 366–369

```
368 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6 + m_alpha6 * t7 + m_alpha7 * t8 + m_alpha8 * t9 + m_alpha9 * t10 + m_alpha10 * t11 + m_alpha11 * t12 + m_alpha12 * t13 + m_alpha13 * t14
```

<a id="sym-1706760"></a>

## boost::numeric::odeint::default_operations::scale_sum14::scale_sum14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 392 · function

```
boost::numeric::odeint::default_operations::scale_sum14::scale_sum14(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5,Fac6 alpha6,Fac7 alpha7,Fac8 alpha8,Fac9 alpha9,Fac10 alpha10,Fac11 alpha11,Fac12 alpha12,Fac13 alpha13,Fac14 alpha14)
```

AST · строки 392–395

```
395 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 ) , m_alpha7( alpha7 ) , m_alpha8( alpha8 ) , m_alpha9( alpha9 ) , m_alpha10( alpha10 ) , m_alpha11( alpha11 ) , m_alpha12( alpha12 ) , m_alpha13( alpha13 ) , m_alpha14( alpha14 )
395 Пустое тело функции.
```

<a id="sym-1706761"></a>

## boost::numeric::odeint::default_operations::scale_sum14::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 398 · function

```
void boost::numeric::odeint::default_operations::scale_sum14::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8,const T9 & t9,const T10 & t10,const T11 & t11,const T12 & t12,const T13 & t13,const T14 & t14,const T15 & t15) const
```

AST · строки 398–401

```
400 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3 + m_alpha3 * t4 + m_alpha4 * t5 + m_alpha5 * t6 + m_alpha6 * t7 + m_alpha7 * t8 + m_alpha8 * t9 + m_alpha9 * t10 + m_alpha10 * t11 + m_alpha11 * t12 + m_alpha12 * t13 + m_alpha13 * t14 + m_alpha14 * t15
```

<a id="sym-1706762"></a>

## boost::numeric::odeint::default_operations::scale_sum_swap2::scale_sum_swap2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 412 · function

```
boost::numeric::odeint::default_operations::scale_sum_swap2::scale_sum_swap2(Fac1 alpha1,Fac2 alpha2)
```

AST · строки 412–412

```
412 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 )
412 Пустое тело функции.
```

<a id="sym-1706763"></a>

## boost::numeric::odeint::default_operations::scale_sum_swap2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 415 · function

```
void boost::numeric::odeint::default_operations::scale_sum_swap2::operator ()(T1 & t1,T2 & t2,const T3 & t3) const
```

AST · строки 415–420

```
417 Объявляет — const T1 tmp( t1 );
418 Записывает в t1 значение m_alpha1 * t2 + m_alpha2 * t3
419 Записывает в t2 значение tmp
```

<a id="sym-1706764"></a>

## boost::numeric::odeint::default_operations::rel_error::rel_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 435 · function

```
boost::numeric::odeint::default_operations::rel_error::rel_error(Fac1 eps_abs,Fac1 eps_rel,Fac1 a_x,Fac1 a_dxdt)
```

AST · строки 435–436

```
436 Инициализирует — : m_eps_abs( eps_abs ) , m_eps_rel( eps_rel ) , m_a_x( a_x ) , m_a_dxdt( a_dxdt )
436 Пустое тело функции.
```

<a id="sym-1706765"></a>

## boost::numeric::odeint::default_operations::rel_error::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 440 · function

```
void boost::numeric::odeint::default_operations::rel_error::operator ()(T3 & t3,const T1 & t1,const T2 & t2) const
```

AST · строки 440–444

```
442 Объявляет — using std::abs;
443 Вызывает set_unit_value( t3 , abs( get_unit_value( t3 ) ) / ( m_eps_abs + m_eps_rel * ( m_a_x * abs( get_unit_value( t1 ) ) + m_a_dxdt * abs( get_unit_value( t2 ) ) ) ) )
```

<a id="sym-1706766"></a>

## boost::numeric::odeint::default_operations::default_rel_error::default_rel_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 462 · function

```
boost::numeric::odeint::default_operations::default_rel_error::default_rel_error(Fac1 eps_abs,Fac1 eps_rel)
```

AST · строки 462–463

```
463 Инициализирует — : m_eps_abs( eps_abs ) , m_eps_rel( eps_rel )
463 Пустое тело функции.
```

<a id="sym-1706767"></a>

## boost::numeric::odeint::default_operations::default_rel_error::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 470 · function

```
void boost::numeric::odeint::default_operations::default_rel_error::operator ()(T3 & t3,const T1 & t1,const T2 & t2) const
```

AST с фрагментами · строки 470–476

```
472 Вызывает BOOST_USING_STD_MAX()
473 Объявляет — using std::abs;
474 Объявляет — Fac1 x1 = abs( get_unit_value( t1 ) ) , x2 = abs( get_unit_value( t2 ) );
475 Вызывает set_unit_value( t3 , abs( get_unit_value( t3 ) ) / ( m_eps_abs + m_eps_rel * max BOOST_PREVENT_MACRO_SUBSTITUTION ( x1 , x2 ) ) )
```

<a id="sym-1706768"></a>

## boost::numeric::odeint::default_operations::maximum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 491 · function

```
Value boost::numeric::odeint::default_operations::maximum::operator ()(Fac1 t1,const Fac2 t2) const
```

AST · строки 491–496

```
493 Объявляет — using std::abs;
494 Объявляет — Value a1 = abs( get_unit_value( t1 ) ) , a2 = abs( get_unit_value( t2 ) );
495 Возвращает ( a1 < a2 ) ? a2 : a1
```

<a id="sym-1706769"></a>

## boost::numeric::odeint::default_operations::rel_error_max::rel_error_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 507 · function

```
boost::numeric::odeint::default_operations::rel_error_max::rel_error_max(Fac1 eps_abs,Fac1 eps_rel)
```

AST · строки 507–509

```
508 Инициализирует — : m_eps_abs( eps_abs ) , m_eps_rel( eps_rel )
509 Пустое тело функции.
```

<a id="sym-1706770"></a>

## boost::numeric::odeint::default_operations::rel_error_max::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 512 · function

```
Res boost::numeric::odeint::default_operations::rel_error_max::operator ()(Res r,const T1 & x_old,const T2 & x,const T3 & x_err)
```

AST с фрагментами · строки 512–518

```
514 Вызывает BOOST_USING_STD_MAX()
515 Объявляет — using std::abs;
516 Объявляет — Res tmp = abs( get_unit_value( x_err ) ) / ( m_eps_abs + m_eps_rel * max BOOST_PREVENT_MACRO_SUBSTITUTION ( abs( x_old ) , abs( x ) ) );
517 Возвращает max BOOST_PREVENT_MACRO_SUBSTITUTION ( r , tmp )
```

<a id="sym-1706771"></a>

## boost::numeric::odeint::default_operations::rel_error_max2::rel_error_max2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 527 · function

```
boost::numeric::odeint::default_operations::rel_error_max2::rel_error_max2(Fac1 eps_abs,Fac1 eps_rel,Fac1 a_x,Fac1 a_dxdt)
```

AST · строки 527–529

```
528 Инициализирует — : m_eps_abs( eps_abs ) , m_eps_rel( eps_rel ) , m_a_x( a_x ) , m_a_dxdt( a_dxdt )
529 Пустое тело функции.
```

<a id="sym-1706772"></a>

## boost::numeric::odeint::default_operations::rel_error_max2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 532 · function

```
Res boost::numeric::odeint::default_operations::rel_error_max2::operator ()(Res r,const T1 & x_old,const T2 &,const T3 & dxdt_old,const T4 & x_err)
```

AST с фрагментами · строки 532–539

```
534 Вызывает BOOST_USING_STD_MAX()
535 Объявляет — using std::abs;
536 Объявляет — Res tmp = abs( get_unit_value( x_err ) ) / ( m_eps_abs + m_eps_rel * ( m_a_x * abs( get_unit_value( x_old ) ) + m_a_dxdt * abs( get_unit_value( dxdt_old ) ) ) );
538 Возвращает max BOOST_PREVENT_MACRO_SUBSTITUTION ( r , tmp )
```

<a id="sym-1706773"></a>

## boost::numeric::odeint::default_operations::rel_error_l2::rel_error_l2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 550 · function

```
boost::numeric::odeint::default_operations::rel_error_l2::rel_error_l2(Fac1 eps_abs,Fac1 eps_rel)
```

AST · строки 550–552

```
551 Инициализирует — : m_eps_abs( eps_abs ) , m_eps_rel( eps_rel )
552 Пустое тело функции.
```

<a id="sym-1706774"></a>

## boost::numeric::odeint::default_operations::rel_error_l2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 555 · function

```
Res boost::numeric::odeint::default_operations::rel_error_l2::operator ()(Res r,const T1 & x_old,const T2 & x,const T3 & x_err)
```

AST с фрагментами · строки 555–561

```
557 Вызывает BOOST_USING_STD_MAX()
558 Объявляет — using std::abs;
559 Объявляет — Res tmp = abs( get_unit_value( x_err ) ) / ( m_eps_abs + m_eps_rel * max BOOST_PREVENT_MACRO_SUBSTITUTION ( abs( x_old ) , abs( x ) ) );
560 Возвращает r + tmp * tmp
```

<a id="sym-1706775"></a>

## boost::numeric::odeint::default_operations::rel_error_l2_2::rel_error_l2_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 572 · function

```
boost::numeric::odeint::default_operations::rel_error_l2_2::rel_error_l2_2(Fac1 eps_abs,Fac1 eps_rel,Fac1 a_x,Fac1 a_dxdt)
```

AST · строки 572–574

```
573 Инициализирует — : m_eps_abs( eps_abs ) , m_eps_rel( eps_rel ) , m_a_x( a_x ) , m_a_dxdt( a_dxdt )
574 Пустое тело функции.
```

<a id="sym-1706776"></a>

## boost::numeric::odeint::default_operations::rel_error_l2_2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/default_operations.hpp, строка 577 · function

```
Res boost::numeric::odeint::default_operations::rel_error_l2_2::operator ()(Res r,const T1 & x_old,const T2 &,const T3 & dxdt_old,const T4 & x_err)
```

AST · строки 577–583

```
579 Объявляет — using std::abs;
580 Объявляет — Res tmp = abs( get_unit_value( x_err ) ) / ( m_eps_abs + m_eps_rel * ( m_a_x * abs( get_unit_value( x_old ) ) + m_a_dxdt * abs( get_unit_value( dxdt_old ) ) ) );
582 Возвращает r + tmp * tmp
```

<a id="sym-1706777"></a>

## boost::numeric::odeint::detail::for_each1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 28 · function

```
void boost::numeric::odeint::detail::for_each1(Iterator1 first1,Iterator1 last1,Operation op)
```

AST · строки 28–32

```
30 Цикл — for( ; first1 != last1 ; )
31   Вызывает op( *first1++ )
```

<a id="sym-1706778"></a>

## boost::numeric::odeint::detail::for_each2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 36 · function

```
void boost::numeric::odeint::detail::for_each2(Iterator1 first1,Iterator1 last1,Iterator2 first2,Operation op)
```

AST · строки 36–40

```
38 Цикл — for( ; first1 != last1 ; )
39   Вызывает op( *first1++ , *first2++ )
```

<a id="sym-1706779"></a>

## boost::numeric::odeint::detail::for_each3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 44 · function

```
void boost::numeric::odeint::detail::for_each3(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Operation op)
```

AST · строки 44–48

```
46 Цикл — for( ; first1 != last1 ; )
47   Вызывает op( *first1++ , *first2++ , *first3++ )
```

<a id="sym-1706780"></a>

## boost::numeric::odeint::detail::for_each4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 52 · function

```
void boost::numeric::odeint::detail::for_each4(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Operation op)
```

AST · строки 52–56

```
54 Цикл — for( ; first1 != last1 ; )
55   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ )
```

<a id="sym-1706781"></a>

## boost::numeric::odeint::detail::for_each5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 60 · function

```
void boost::numeric::odeint::detail::for_each5(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Operation op)
```

AST · строки 60–65

```
63 Цикл — for( ; first1 != last1 ; )
64   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ )
```

<a id="sym-1706782"></a>

## boost::numeric::odeint::detail::for_each6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 69 · function

```
void boost::numeric::odeint::detail::for_each6(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Operation op)
```

AST · строки 69–74

```
72 Цикл — for( ; first1 != last1 ; )
73   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ )
```

<a id="sym-1706783"></a>

## boost::numeric::odeint::detail::for_each7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 78 · function

```
void boost::numeric::odeint::detail::for_each7(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Iterator7 first7,Operation op)
```

AST · строки 78–83

```
81 Цикл — for( ; first1 != last1 ; )
82   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ , *first7++ )
```

<a id="sym-1706784"></a>

## boost::numeric::odeint::detail::for_each8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 86 · function

```
void boost::numeric::odeint::detail::for_each8(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Iterator7 first7,Iterator8 first8,Operation op)
```

AST · строки 86–91

```
89 Цикл — for( ; first1 != last1 ; )
90   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ , *first7++ , *first8++ )
```

<a id="sym-1706785"></a>

## boost::numeric::odeint::detail::for_each9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 94 · function

```
void boost::numeric::odeint::detail::for_each9(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Iterator7 first7,Iterator8 first8,Iterator9 first9,Operation op)
```

AST · строки 94–100

```
98 Цикл — for( ; first1 != last1 ; )
99   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ , *first7++ , *first8++ , *first9++ )
```

<a id="sym-1706786"></a>

## boost::numeric::odeint::detail::for_each10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 103 · function

```
void boost::numeric::odeint::detail::for_each10(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Iterator7 first7,Iterator8 first8,Iterator9 first9,Iterator10 first10,Operation op)
```

AST · строки 103–109

```
107 Цикл — for( ; first1 != last1 ; )
108   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ , *first7++ , *first8++ , *first9++ , *first10++ )
```

<a id="sym-1706787"></a>

## boost::numeric::odeint::detail::for_each11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 112 · function

```
void boost::numeric::odeint::detail::for_each11(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Iterator7 first7,Iterator8 first8,Iterator9 first9,Iterator10 first10,Iterator11 first11,Operation op)
```

AST · строки 112–118

```
116 Цикл — for( ; first1 != last1 ; )
117   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ , *first7++ , *first8++ , *first9++ , *first10++ , *first11++ )
```

<a id="sym-1706788"></a>

## boost::numeric::odeint::detail::for_each12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 121 · function

```
void boost::numeric::odeint::detail::for_each12(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Iterator7 first7,Iterator8 first8,Iterator9 first9,Iterator10 first10,Iterator11 first11,Iterator12 first12,Operation op)
```

AST · строки 121–127

```
125 Цикл — for( ; first1 != last1 ; )
126   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ , *first7++ , *first8++ , *first9++ , *first10++ , *first11++ , *first12++ )
```

<a id="sym-1706789"></a>

## boost::numeric::odeint::detail::for_each13

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 130 · function

```
void boost::numeric::odeint::detail::for_each13(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Iterator7 first7,Iterator8 first8,Iterator9 first9,Iterator10 first10,Iterator11 first11,Iterator12 first12,Iterator13 first13,Operation op)
```

AST · строки 130–136

```
134 Цикл — for( ; first1 != last1 ; )
135   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ , *first7++ , *first8++ , *first9++ , *first10++ , *first11++ , *first12++ , *first13++ )
```

<a id="sym-1706790"></a>

## boost::numeric::odeint::detail::for_each14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 139 · function

```
void boost::numeric::odeint::detail::for_each14(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Iterator7 first7,Iterator8 first8,Iterator9 first9,Iterator10 first10,Iterator11 first11,Iterator12 first12,Iterator13 first13,Iterator14 first14,Operation op)
```

AST · строки 139–146

```
144 Цикл — for( ; first1 != last1 ; )
145   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ , *first7++ , *first8++ , *first9++ , *first10++ , *first11++ , *first12++ , *first13++ , *first14++ )
```

<a id="sym-1706791"></a>

## boost::numeric::odeint::detail::for_each15

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/for_each.hpp, строка 149 · function

```
void boost::numeric::odeint::detail::for_each15(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator3 first3,Iterator4 first4,Iterator5 first5,Iterator6 first6,Iterator7 first7,Iterator8 first8,Iterator9 first9,Iterator10 first10,Iterator11 first11,Iterator12 first12,Iterator13 first13,Iterator14 first14,Iterator15 first15,Operation op)
```

AST · строки 149–156

```
154 Цикл — for( ; first1 != last1 ; )
155   Вызывает op( *first1++ , *first2++ , *first3++ , *first4++ , *first5++ , *first6++ , *first7++ , *first8++ , *first9++ , *first10++ , *first11++ , *first12++ , *first13++ , *first14++ , *first15++ )
```

<a id="sym-1706792"></a>

## boost::numeric::odeint::detail::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/detail/norm_inf.hpp, строка 30 · function

```
Value boost::numeric::odeint::detail::norm_inf(Iterator1 first1,Iterator1 last1,Value init)
```

AST · строки 30–37

```
32 Объявляет — using std::max;
33 Объявляет — using std::abs;
34 Цикл — for( ; first1 != last1 ; )
35   Записывает в init значение max( init , abs( *first1++ ) )
36 Возвращает init
```

<a id="sym-1706793"></a>

## boost::numeric::odeint::detail::fusion_maximum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 41 · function

```
Value boost::numeric::odeint::detail::fusion_maximum::operator ()(Fac1 t1,const Fac2 t2) const
```

AST · строки 41–46

```
43 Объявляет — using std::abs;
44 Объявляет — Value a1 = abs( get_unit_value( t1 ) ) , a2 = abs( get_unit_value( t2 ) );
45 Возвращает ( a1 < a2 ) ? a2 : a1
```

<a id="sym-1706794"></a>

## boost::numeric::odeint::fusion_algebra::for_each1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 63 · function

```
void boost::numeric::odeint::fusion_algebra::for_each1(S1 & s1,Op op)
```

Передаёт управление boost::fusion::for_each с аргументами  s1 , op . Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает boost::fusion::for_each( s1 , op )
```

<a id="sym-1706795"></a>

## boost::numeric::odeint::fusion_algebra::for_each2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 70 · function

```
void boost::numeric::odeint::fusion_algebra::for_each2(S1 & s1,S2 & s2,Op op)
```

AST · строки 70–75

```
72 Операция — typedef boost::fusion::vector< S1& , S2& > Sequences;
73 Объявляет — Sequences sequences( s1 , s2 );
74 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706796"></a>

## boost::numeric::odeint::fusion_algebra::for_each3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 79 · function

```
void boost::numeric::odeint::fusion_algebra::for_each3(S1 & s1,S2 & s2,S3 & s3,Op op)
```

AST · строки 79–84

```
81 Операция — typedef boost::fusion::vector< S1& , S2& , S3& > Sequences;
82 Объявляет — Sequences sequences( s1 , s2 , s3 );
83 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706797"></a>

## boost::numeric::odeint::fusion_algebra::for_each4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 87 · function

```
void boost::numeric::odeint::fusion_algebra::for_each4(S1 & s1,S2 & s2,S3 & s3,S4 & s4,Op op)
```

AST · строки 87–92

```
89 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& > Sequences;
90 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 );
91 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706798"></a>

## boost::numeric::odeint::fusion_algebra::for_each5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 96 · function

```
void boost::numeric::odeint::fusion_algebra::for_each5(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,Op op)
```

AST · строки 96–101

```
98 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& > Sequences;
99 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 );
100 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706799"></a>

## boost::numeric::odeint::fusion_algebra::for_each6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 105 · function

```
void boost::numeric::odeint::fusion_algebra::for_each6(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,Op op)
```

AST · строки 105–110

```
107 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& > Sequences;
108 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 );
109 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706800"></a>

## boost::numeric::odeint::fusion_algebra::for_each7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 114 · function

```
void boost::numeric::odeint::fusion_algebra::for_each7(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,Op op)
```

AST · строки 114–119

```
116 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& , S7& > Sequences;
117 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 , s7 );
118 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706801"></a>

## boost::numeric::odeint::fusion_algebra::for_each8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 123 · function

```
void boost::numeric::odeint::fusion_algebra::for_each8(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,Op op)
```

AST · строки 123–129

```
125 Операция — static_assert( BOOST_FUSION_INVOKE_MAX_ARITY >= 8 , "Macro Parameter BOOST_FUSION_INVOKE_MAX_ARITY to small!" );
126 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& , S7& , S8& > Sequences;
127 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 );
128 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706802"></a>

## boost::numeric::odeint::fusion_algebra::for_each9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 132 · function

```
void boost::numeric::odeint::fusion_algebra::for_each9(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,Op op)
```

AST · строки 132–138

```
134 Операция — static_assert( BOOST_FUSION_INVOKE_MAX_ARITY >= 9 , "Macro Parameter BOOST_FUSION_INVOKE_MAX_ARITY to small!" );
135 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& , S7& , S8& , S9& > Sequences;
136 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 );
137 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706803"></a>

## boost::numeric::odeint::fusion_algebra::for_each10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 141 · function

```
void boost::numeric::odeint::fusion_algebra::for_each10(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,Op op)
```

AST · строки 141–147

```
143 Операция — static_assert( BOOST_FUSION_INVOKE_MAX_ARITY >= 10 , "Macro Parameter BOOST_FUSION_INVOKE_MAX_ARITY to small!" );
144 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& , S7& , S8& , S9& , S10& > Sequences;
145 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 );
146 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706804"></a>

## boost::numeric::odeint::fusion_algebra::for_each11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 150 · function

```
void boost::numeric::odeint::fusion_algebra::for_each11(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,Op op)
```

AST · строки 150–157

```
152 Операция — static_assert( BOOST_FUSION_INVOKE_MAX_ARITY >= 11 , "Macro Parameter BOOST_FUSION_INVOKE_MAX_ARITY to small!" );
153 Операция — static_assert( BOOST_RESULT_OF_NUM_ARGS >= 11 , "Macro Parameter BOOST_RESULT_OF_NUM_ARGS to small!" );
154 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& , S7& , S8& , S9& , S10& , S11& > Sequences;
155 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 );
156 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706805"></a>

## boost::numeric::odeint::fusion_algebra::for_each12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 160 · function

```
void boost::numeric::odeint::fusion_algebra::for_each12(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,Op op)
```

AST · строки 160–167

```
162 Операция — static_assert( BOOST_FUSION_INVOKE_MAX_ARITY >= 12 , "Macro Parameter BOOST_FUSION_INVOKE_MAX_ARITY to small!" );
163 Операция — static_assert( BOOST_RESULT_OF_NUM_ARGS >= 12 , "Macro Parameter BOOST_RESULT_OF_NUM_ARGS to small!" );
164 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& , S7& , S8& , S9& , S10& , S11& , S12& > Sequences;
165 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 );
166 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706806"></a>

## boost::numeric::odeint::fusion_algebra::for_each13

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 170 · function

```
void boost::numeric::odeint::fusion_algebra::for_each13(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,Op op)
```

AST · строки 170–177

```
172 Операция — static_assert( BOOST_FUSION_INVOKE_MAX_ARITY >= 13 , "Macro Parameter BOOST_FUSION_INVOKE_MAX_ARITY to small!" );
173 Операция — static_assert( BOOST_RESULT_OF_NUM_ARGS >= 13 , "Macro Parameter BOOST_RESULT_OF_NUM_ARGS to small!" );
174 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& , S7& , S8& , S9& , S10& , S11& , S12& , S13& > Sequences;
175 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 , s13 );
176 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706807"></a>

## boost::numeric::odeint::fusion_algebra::for_each14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 180 · function

```
void boost::numeric::odeint::fusion_algebra::for_each14(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,S14 & s14,Op op)
```

AST · строки 180–187

```
182 Операция — static_assert( BOOST_FUSION_INVOKE_MAX_ARITY >= 14 , "Macro Parameter BOOST_FUSION_INVOKE_MAX_ARITY to small!" );
183 Операция — static_assert( BOOST_RESULT_OF_NUM_ARGS >= 14 , "Macro Parameter BOOST_RESULT_OF_NUM_ARGS to small!" );
184 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& , S7& , S8& , S9& , S10& , S11& , S12& , S13& , S14& > Sequences;
185 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 , s13 , s14 );
186 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706808"></a>

## boost::numeric::odeint::fusion_algebra::for_each15

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 190 · function

```
void boost::numeric::odeint::fusion_algebra::for_each15(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,S14 & s14,S15 & s15,Op op)
```

AST · строки 190–197

```
192 Операция — static_assert( BOOST_FUSION_INVOKE_MAX_ARITY >= 15 , "Macro Parameter BOOST_FUSION_INVOKE_MAX_ARITY to small!" );
193 Операция — static_assert( BOOST_RESULT_OF_NUM_ARGS >= 15 , "Macro Parameter BOOST_RESULT_OF_NUM_ARGS to small!" );
194 Операция — typedef boost::fusion::vector< S1& , S2& , S3& , S4& , S5& , S6& , S7& , S8& , S9& , S10& , S11& , S12& , S13& , S14& , S15& > Sequences;
195 Объявляет — Sequences sequences( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 , s13 , s14 , s15 );
196 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( op ) )
```

<a id="sym-1706809"></a>

## boost::numeric::odeint::fusion_algebra::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/fusion_algebra.hpp, строка 200 · function

```
fusion_traits<S>::value_type boost::numeric::odeint::fusion_algebra::norm_inf(const S & s)
```

AST · строки 200–205

```
202 Операция — typedef typename fusion_traits< S >::value_type value_type;
203 Возвращает boost::fusion::accumulate( s , static_cast<value_type>(0) , detail::fusion_maximum<value_type>() )
```

<a id="sym-1706810"></a>

## boost::numeric::odeint::multi_array_algebra::for_each1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 38 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each1(S1 & s1,Op op)
```

AST · строки 38–41

```
40 Вызывает detail::for_each1( s1.data() , s1.data() + s1.num_elements() , op )
```

<a id="sym-1706811"></a>

## boost::numeric::odeint::multi_array_algebra::for_each2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 44 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each2(S1 & s1,S2 & s2,Op op)
```

AST · строки 44–47

```
46 Вызывает detail::for_each2( s1.data() , s1.data() + s1.num_elements() , s2.data() , op )
```

<a id="sym-1706812"></a>

## boost::numeric::odeint::multi_array_algebra::for_each3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 50 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each3(S1 & s1,S2 & s2,S3 & s3,Op op)
```

AST · строки 50–53

```
52 Вызывает detail::for_each3( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , op )
```

<a id="sym-1706813"></a>

## boost::numeric::odeint::multi_array_algebra::for_each4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 56 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each4(S1 & s1,S2 & s2,S3 & s3,S4 & s4,Op op)
```

AST · строки 56–59

```
58 Вызывает detail::for_each4( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , op )
```

<a id="sym-1706814"></a>

## boost::numeric::odeint::multi_array_algebra::for_each5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 62 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each5(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,Op op)
```

AST · строки 62–65

```
64 Вызывает detail::for_each5( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , op )
```

<a id="sym-1706815"></a>

## boost::numeric::odeint::multi_array_algebra::for_each6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 68 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each6(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,Op op)
```

AST · строки 68–71

```
70 Вызывает detail::for_each6( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , op )
```

<a id="sym-1706816"></a>

## boost::numeric::odeint::multi_array_algebra::for_each7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 74 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each7(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,Op op)
```

AST · строки 74–77

```
76 Вызывает detail::for_each7( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , s7.data() , op )
```

<a id="sym-1706817"></a>

## boost::numeric::odeint::multi_array_algebra::for_each8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 80 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each8(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,Op op)
```

AST · строки 80–83

```
82 Вызывает detail::for_each8( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , s7.data() , s8.data() , op )
```

<a id="sym-1706818"></a>

## boost::numeric::odeint::multi_array_algebra::for_each9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 86 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each9(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,Op op)
```

AST · строки 86–89

```
88 Вызывает detail::for_each9( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , s7.data() , s8.data() , s9.data() , op )
```

<a id="sym-1706819"></a>

## boost::numeric::odeint::multi_array_algebra::for_each10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 92 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each10(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,Op op)
```

AST · строки 92–95

```
94 Вызывает detail::for_each10( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , s7.data() , s8.data() , s9.data() , s10.data() , op )
```

<a id="sym-1706820"></a>

## boost::numeric::odeint::multi_array_algebra::for_each11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 98 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each11(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,Op op)
```

AST · строки 98–101

```
100 Вызывает detail::for_each11( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , s7.data() , s8.data() , s9.data() , s10.data() , s11.data() , op )
```

<a id="sym-1706821"></a>

## boost::numeric::odeint::multi_array_algebra::for_each12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 104 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each12(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,Op op)
```

AST · строки 104–107

```
106 Вызывает detail::for_each12( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , s7.data() , s8.data() , s9.data() , s10.data() , s11.data() , s12.data() , op )
```

<a id="sym-1706822"></a>

## boost::numeric::odeint::multi_array_algebra::for_each13

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 110 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each13(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,Op op)
```

AST · строки 110–113

```
112 Вызывает detail::for_each13( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , s7.data() , s8.data() , s9.data() , s10.data() , s11.data() , s12.data() , s13.data() , op )
```

<a id="sym-1706823"></a>

## boost::numeric::odeint::multi_array_algebra::for_each14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 116 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each14(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,S14 & s14,Op op)
```

AST · строки 116–119

```
118 Вызывает detail::for_each14( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , s7.data() , s8.data() , s9.data() , s10.data() , s11.data() , s12.data() , s13.data() , s14.data() , op )
```

<a id="sym-1706824"></a>

## boost::numeric::odeint::multi_array_algebra::for_each15

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 122 · function

```
void boost::numeric::odeint::multi_array_algebra::for_each15(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,S14 & s14,S15 & s15,Op op)
```

AST · строки 122–125

```
124 Вызывает detail::for_each15( s1.data() , s1.data() + s1.num_elements() , s2.data() , s3.data() , s4.data() , s5.data() , s6.data() , s7.data() , s8.data() , s9.data() , s10.data() , s11.data() , s12.data() , s13.data() , s14.data() , s15.data() , op )
```

<a id="sym-1706825"></a>

## boost::numeric::odeint::multi_array_algebra::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/multi_array_algebra.hpp, строка 128 · function

```
norm_result_type<S>::type boost::numeric::odeint::multi_array_algebra::norm_inf(const S & s)
```

AST · строки 128–131

```
130 Возвращает detail::norm_inf( s.data() , s.data() + s.num_elements() , static_cast< typename norm_result_type<S>::type >( 0 ) )
```

<a id="sym-1706826"></a>

## boost::numeric::odeint::range_algebra::for_each1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 37 · function

```
void boost::numeric::odeint::range_algebra::for_each1(S1 & s1,Op op)
```

AST · строки 37–41

```
39 Вызывает detail::for_each1( boost::begin( s1 ) , boost::end( s1 ) , op )
```

<a id="sym-1706827"></a>

## boost::numeric::odeint::range_algebra::for_each2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 44 · function

```
void boost::numeric::odeint::range_algebra::for_each2(S1 & s1,S2 & s2,Op op)
```

AST · строки 44–48

```
46 Вызывает detail::for_each2( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , op )
```

<a id="sym-1706828"></a>

## boost::numeric::odeint::range_algebra::for_each3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 51 · function

```
void boost::numeric::odeint::range_algebra::for_each3(S1 & s1,S2 & s2,S3 & s3,Op op)
```

AST · строки 51–54

```
53 Вызывает detail::for_each3( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , op )
```

<a id="sym-1706829"></a>

## boost::numeric::odeint::range_algebra::for_each4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 57 · function

```
void boost::numeric::odeint::range_algebra::for_each4(S1 & s1,S2 & s2,S3 & s3,S4 & s4,Op op)
```

AST · строки 57–60

```
59 Вызывает detail::for_each4( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , op )
```

<a id="sym-1706830"></a>

## boost::numeric::odeint::range_algebra::for_each5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 63 · function

```
void boost::numeric::odeint::range_algebra::for_each5(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,Op op)
```

AST · строки 63–66

```
65 Вызывает detail::for_each5( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , op )
```

<a id="sym-1706831"></a>

## boost::numeric::odeint::range_algebra::for_each6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 69 · function

```
void boost::numeric::odeint::range_algebra::for_each6(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,Op op)
```

AST · строки 69–72

```
71 Вызывает detail::for_each6( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , op )
```

<a id="sym-1706832"></a>

## boost::numeric::odeint::range_algebra::for_each7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 75 · function

```
void boost::numeric::odeint::range_algebra::for_each7(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,Op op)
```

AST · строки 75–78

```
77 Вызывает detail::for_each7( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , boost::begin( s7 ) , op )
```

<a id="sym-1706833"></a>

## boost::numeric::odeint::range_algebra::for_each8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 81 · function

```
void boost::numeric::odeint::range_algebra::for_each8(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,Op op)
```

AST · строки 81–84

```
83 Вызывает detail::for_each8( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , boost::begin( s7 ) , boost::begin( s8 ) , op )
```

<a id="sym-1706834"></a>

## boost::numeric::odeint::range_algebra::for_each9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 87 · function

```
void boost::numeric::odeint::range_algebra::for_each9(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,Op op)
```

AST · строки 87–90

```
89 Вызывает detail::for_each9( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , boost::begin( s7 ) , boost::begin( s8 ) , boost::begin( s9 ) , op )
```

<a id="sym-1706835"></a>

## boost::numeric::odeint::range_algebra::for_each10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 93 · function

```
void boost::numeric::odeint::range_algebra::for_each10(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,Op op)
```

AST · строки 93–96

```
95 Вызывает detail::for_each10( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , boost::begin( s7 ) , boost::begin( s8 ) , boost::begin( s9 ) , boost::begin( s10 ) , op )
```

<a id="sym-1706836"></a>

## boost::numeric::odeint::range_algebra::for_each11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 99 · function

```
void boost::numeric::odeint::range_algebra::for_each11(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,Op op)
```

AST · строки 99–102

```
101 Вызывает detail::for_each11( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , boost::begin( s7 ) , boost::begin( s8 ) , boost::begin( s9 ) , boost::begin( s10 ) , boost::begin( s11 ) , op )
```

<a id="sym-1706837"></a>

## boost::numeric::odeint::range_algebra::for_each12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 105 · function

```
void boost::numeric::odeint::range_algebra::for_each12(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,Op op)
```

AST · строки 105–108

```
107 Вызывает detail::for_each12( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , boost::begin( s7 ) , boost::begin( s8 ) , boost::begin( s9 ) , boost::begin( s10 ) , boost::begin( s11 ) , boost::begin( s12 ) , op )
```

<a id="sym-1706838"></a>

## boost::numeric::odeint::range_algebra::for_each13

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 111 · function

```
void boost::numeric::odeint::range_algebra::for_each13(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,Op op)
```

AST · строки 111–114

```
113 Вызывает detail::for_each13( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , boost::begin( s7 ) , boost::begin( s8 ) , boost::begin( s9 ) , boost::begin( s10 ) , boost::begin( s11 ) , boost::begin( s12 ) , boost::begin( s13 ) , op )
```

<a id="sym-1706839"></a>

## boost::numeric::odeint::range_algebra::for_each14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 117 · function

```
void boost::numeric::odeint::range_algebra::for_each14(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,S14 & s14,Op op)
```

AST · строки 117–120

```
119 Вызывает detail::for_each14( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , boost::begin( s7 ) , boost::begin( s8 ) , boost::begin( s9 ) , boost::begin( s10 ) , boost::begin( s11 ) , boost::begin( s12 ) , boost::begin( s13 ) , boost::begin( s14 ) , op )
```

<a id="sym-1706840"></a>

## boost::numeric::odeint::range_algebra::for_each15

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 123 · function

```
void boost::numeric::odeint::range_algebra::for_each15(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,S14 & s14,S15 & s15,Op op)
```

AST · строки 123–126

```
125 Вызывает detail::for_each15( boost::begin( s1 ) , boost::end( s1 ) , boost::begin( s2 ) , boost::begin( s3 ) , boost::begin( s4 ) , boost::begin( s5 ) , boost::begin( s6 ) , boost::begin( s7 ) , boost::begin( s8 ) , boost::begin( s9 ) , boost::begin( s10 ) , boost::begin( s11 ) , boost::begin( s12 ) , boost::begin( s13 ) , boost::begin( s14 ) , boost::begin( s15 ) , op )
```

<a id="sym-1706841"></a>

## boost::numeric::odeint::range_algebra::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/range_algebra.hpp, строка 129 · function

```
norm_result_type<S>::type boost::numeric::odeint::range_algebra::norm_inf(const S & s)
```

AST · строки 129–133

```
131 Возвращает detail::norm_inf( boost::begin( s ) , boost::end( s ) , static_cast< typename norm_result_type<S>::type >( 0 ) )
```

<a id="sym-1706842"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 39 · function

```
double boost::numeric::odeint::vector_space_norm_inf::operator ()(double x) const
```

AST · строки 39–43

```
41 Объявляет — using std::abs;
42 Возвращает abs(x)
```

<a id="sym-1706843"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 50 · function

```
result_type boost::numeric::odeint::vector_space_norm_inf::operator ()(float x) const
```

AST · строки 50–54

```
52 Объявляет — using std::abs;
53 Возвращает abs(x)
```

<a id="sym-1706844"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 61 · function

```
result_type boost::numeric::odeint::vector_space_norm_inf::operator ()(std::complex<T> x) const
```

AST · строки 61–65

```
63 Объявляет — using std::abs;
64 Возвращает abs( x )
```

<a id="sym-1706845"></a>

## boost::numeric::odeint::vector_space_algebra::for_each1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 71 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each1(S1 & s1,Op op)
```

Передаёт управление op с аргументами  s1 . Сам вызов записан как отдельная инструкция.

AST · строки 71–75

```
74 Вызывает op( s1 )
```

<a id="sym-1706846"></a>

## boost::numeric::odeint::vector_space_algebra::for_each2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 78 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each2(S1 & s1,S2 & s2,Op op)
```

Передаёт управление op с аргументами  s1 , s2 . Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает op( s1 , s2 )
```

<a id="sym-1706847"></a>

## boost::numeric::odeint::vector_space_algebra::for_each3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 84 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each3(S1 & s1,S2 & s2,S3 & s3,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 . Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает op( s1 , s2 , s3 )
```

<a id="sym-1706848"></a>

## boost::numeric::odeint::vector_space_algebra::for_each4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 90 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each4(S1 & s1,S2 & s2,S3 & s3,S4 & s4,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 . Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает op( s1 , s2 , s3 , s4 )
```

<a id="sym-1706849"></a>

## boost::numeric::odeint::vector_space_algebra::for_each5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 96 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each5(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 . Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает op( s1 , s2 , s3 , s4 , s5 )
```

<a id="sym-1706850"></a>

## boost::numeric::odeint::vector_space_algebra::for_each6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 102 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each6(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 . Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 )
```

<a id="sym-1706851"></a>

## boost::numeric::odeint::vector_space_algebra::for_each7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 108 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each7(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 , s7 . Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 , s7 )
```

<a id="sym-1706852"></a>

## boost::numeric::odeint::vector_space_algebra::for_each8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 114 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each8(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 . Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 )
```

<a id="sym-1706853"></a>

## boost::numeric::odeint::vector_space_algebra::for_each9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 120 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each9(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 . Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 )
```

<a id="sym-1706854"></a>

## boost::numeric::odeint::vector_space_algebra::for_each10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 126 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each10(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 . Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 )
```

<a id="sym-1706855"></a>

## boost::numeric::odeint::vector_space_algebra::for_each11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 132 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each11(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 . Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 )
```

<a id="sym-1706856"></a>

## boost::numeric::odeint::vector_space_algebra::for_each12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 138 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each12(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 . Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 )
```

<a id="sym-1706857"></a>

## boost::numeric::odeint::vector_space_algebra::for_each13

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 144 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each13(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 , s13 . Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 , s13 )
```

<a id="sym-1706858"></a>

## boost::numeric::odeint::vector_space_algebra::for_each14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 150 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each14(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,S14 & s14,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 , s13 , s14 . Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 , s13 , s14 )
```

<a id="sym-1706859"></a>

## boost::numeric::odeint::vector_space_algebra::for_each15

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 156 · function

```
void boost::numeric::odeint::vector_space_algebra::for_each15(S1 & s1,S2 & s2,S3 & s3,S4 & s4,S5 & s5,S6 & s6,S7 & s7,S8 & s8,S9 & s9,S10 & s10,S11 & s11,S12 & s12,S13 & s13,S14 & s14,S15 & s15,Op op)
```

Передаёт управление op с аргументами  s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 , s13 , s14 , s15 . Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает op( s1 , s2 , s3 , s4 , s5 , s6 , s7 , s8 , s9 , s10 , s11 , s12 , s13 , s14 , s15 )
```

<a id="sym-1706860"></a>

## boost::numeric::odeint::vector_space_algebra::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/algebra/vector_space_algebra.hpp, строка 162 · function

```
boost::numeric::odeint::vector_space_norm_inf<S>::result_type boost::numeric::odeint::vector_space_algebra::norm_inf(const S & s)
```

AST · строки 162–166

```
164 Объявляет — boost::numeric::odeint::vector_space_norm_inf< S > n;
165 Возвращает n( s )
```

<a id="sym-1706861"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/blaze/blaze_resize.hpp, строка 43 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const blaze::DynamicVector<T1,TF1> & x1,const blaze::DynamicVector<T2,TF2> & x2)
```

AST · строки 43–46

```
45 Возвращает x1.size() == x2.size()
```

<a id="sym-1706862"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/blaze/blaze_resize.hpp, строка 52 · function

```
void boost::numeric::odeint::resize_impl::resize(blaze::DynamicVector<T1,TF1> & x1,const blaze::DynamicVector<T2,TF2> & x2)
```

AST · строки 52–55

```
54 Вызывает x1.resize( x2.size() )
```

<a id="sym-1706863"></a>

## boost::numeric::odeint::compute_algebra::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_algebra.hpp, строка 50 · function

```
BOOST_PP_REPEAT_FROM_TO (3,9,BOOST_ODEINT_COMPUTE_ALGEBRA,~)typename S::value_type boost::numeric::odeint::compute_algebra::norm_inf(const S & s)
```

AST · строки 50–59

```
51 Операция — typedef typename S::value_type value_type;
53 Вызывает BOOST_COMPUTE_FUNCTION(value_type, max_abs, (value_type, value_type), { return max(_1, fabs(_2)); })
58 Возвращает boost::compute::accumulate(s.begin(), s.end(), value_type(), max_abs)
```

<a id="sym-1706864"></a>

## boost::numeric::odeint::compute_operations::scale_sum_swap2::scale_sum_swap2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_operations.hpp, строка 112 · function

```
boost::numeric::odeint::compute_operations::scale_sum_swap2::scale_sum_swap2(const Fac1 alpha1,const Fac2 alpha2)
```

AST · строки 112–113

```
113 Инициализирует — : m_alpha1(alpha1), m_alpha2(alpha2)
113 Пустое тело функции.
```

<a id="sym-1706865"></a>

## boost::numeric::odeint::compute_operations::scale_sum_swap2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_operations.hpp, строка 116 · function

```
void boost::numeric::odeint::compute_operations::scale_sum_swap2::operator ()(State0 & s0,State1 & s1,State2 & s2) const
```

AST с фрагментами · строки 116–155

```
117 Операция — namespace bc = boost::compute;
119 Объявляет — bc::command_queue &queue = bc::system::default_queue();
120 Объявляет — const bc::context &context = queue.get_context();
122 Объявляет — const char source[] = BOOST_COMPUTE_STRINGIZE_SOURCE( kernel void scale_sum_swap2( F1 a1, F2 a2, global T0 *x0, global T1 *x1, global T2 *x2, ) { uint i = get_global_id(0); T0 tmp = x0[i]; x0[i] = a1 * x1[i] + a2 * x2[i]; x1[i] = tmp; } );
135 Объявляет — std::stringstream options;
136 Операция — options << " -DT0=" << bc::type_name<typename State0::value_type>() << " -DT1=" << bc::type_name<typename State1::value_type>() << " -DT2=" << bc::type_name<typename State2::value_type>() << " -DF1=" << bc::type_name<Fac1>() << " -DF2=" << bc::type_name<Fac2>()
143 Объявляет — bc::program program = bc::program::build_with_source(source, context, options.str());
146 Объявляет — bc::kernel kernel(program, "scale_sum_swap2");
147 Вызывает kernel.set_arg(0, m_alpha1)
148 Вызывает kernel.set_arg(1, m_alpha2)
149 Вызывает kernel.set_arg(2, s0.get_buffer())
150 Вызывает kernel.set_arg(3, s1.get_buffer())
151 Вызывает kernel.set_arg(4, s2.get_buffer())
153 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, s0.size())
```

<a id="sym-1706866"></a>

## boost::numeric::odeint::compute_operations::rel_error::rel_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_operations.hpp, строка 162 · function

```
boost::numeric::odeint::compute_operations::rel_error::rel_error(const Fac1 eps_abs,const Fac1 eps_rel,const Fac1 a_x,const Fac1 a_dxdt)
```

AST · строки 162–163

```
163 Инициализирует — : m_eps_abs(eps_abs), m_eps_rel(eps_rel), m_a_x(a_x), m_a_dxdt(a_dxdt)
163 Пустое тело функции.
```

<a id="sym-1706867"></a>

## boost::numeric::odeint::compute_operations::rel_error::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_operations.hpp, строка 167 · function

```
void boost::numeric::odeint::compute_operations::rel_error::operator ()(State0 & s0,State1 & s1,State2 & s2) const
```

AST · строки 167–190

```
168 Операция — namespace bc = boost::compute;
169 Объявляет — using bc::_1;
170 Объявляет — using bc::lambda::get;
172 Вызывает bc::for_each( bc::make_zip_iterator( boost::make_tuple( s0.begin(), s1.begin(), s2.begin() ) ), bc::make_zip_iterator( boost::make_tuple( s0.end(), s1.end(), s2.end() ) ), get<0>(_1) = abs( get<0>(_1) ) / (m_eps_abs + m_eps_rel * (m_a_x * abs(get<1>(_1) + m_a_dxdt * abs(get<2>(_1))))) )
```

<a id="sym-1706868"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_resize.hpp, строка 41 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const boost::compute::vector<T,A> & x,const boost::compute::vector<T,A> & y)
```

AST · строки 41–44

```
43 Возвращает x.size() == y.size()
```

<a id="sym-1706869"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_resize.hpp, строка 50 · function

```
void boost::numeric::odeint::resize_impl::resize(boost::compute::vector<T,A> & x,const boost::compute::vector<T,A> & y)
```

AST · строки 50–53

```
52 Вызывает x.resize( y.size() )
```

<a id="sym-1706870"></a>

## boost::numeric::odeint::copy_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_resize.hpp, строка 60 · function

```
void boost::numeric::odeint::copy_impl::copy(const Container1 & from,boost::compute::vector<T,A> & to)
```

AST · строки 60–63

```
62 Вызывает boost::compute::copy( boost::begin( from ) , boost::end( from ) , boost::begin( to ) )
```

<a id="sym-1706871"></a>

## boost::numeric::odeint::copy_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_resize.hpp, строка 69 · function

```
void boost::numeric::odeint::copy_impl::copy(const boost::compute::vector<T,A> & from,Container2 & to)
```

AST · строки 69–72

```
71 Вызывает boost::compute::copy( boost::begin( from ) , boost::end( from ) , boost::begin( to ) )
```

<a id="sym-1706872"></a>

## boost::numeric::odeint::copy_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/compute/compute_resize.hpp, строка 78 · function

```
void boost::numeric::odeint::copy_impl::copy(const boost::compute::vector<T,A> & from,boost::compute::vector<T,A> & to)
```

AST · строки 78–81

```
80 Вызывает boost::compute::copy( boost::begin( from ) , boost::end( from ) , boost::begin( to ) )
```

<a id="sym-1706873"></a>

## Eigen::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/eigen/eigen_algebra.hpp, строка 36 · function

```
Eigen::operator +(const typename Eigen::MatrixBase<D> & m,const typename Eigen::internal::traits<D>::Scalar & s)
```

AST · строки 36–42

```
38 Возвращает CwiseBinaryOp< internal::scalar_sum_op<typename internal::traits<D>::Scalar>, typename DenseBase<D>::ConstantReturnType, const D>(DenseBase<D>::Constant(m.rows(), m.cols(), s), m.derived())
```

<a id="sym-1706874"></a>

## Eigen::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/eigen/eigen_algebra.hpp, строка 50 · function

```
Eigen::operator +(const typename Eigen::internal::traits<D>::Scalar & s,const typename Eigen::MatrixBase<D> & m)
```

AST · строки 50–56

```
52 Возвращает CwiseBinaryOp< internal::scalar_sum_op<typename internal::traits<D>::Scalar>, typename DenseBase<D>::ConstantReturnType, const D>(DenseBase<D>::Constant(m.rows(), m.cols(), s), m.derived())
```

<a id="sym-1706875"></a>

## Eigen::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/eigen/eigen_algebra.hpp, строка 64 · function

```
Eigen::operator /(const Eigen::MatrixBase<D1> & x1,const Eigen::MatrixBase<D2> & x2)
```

Возвращает результат x1.cwiseQuotient с аргументами x2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает x1.cwiseQuotient(x2)
```

<a id="sym-1706876"></a>

## Eigen::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/eigen/eigen_algebra.hpp, строка 75 · function

```
const typename Eigen::CwiseUnaryOp<typename Eigen::internal::scalar_abs_op<typename Eigen::internal::traits<D>::Scalar>,const D> Eigen::abs(const Eigen::MatrixBase<D> & m)
```

Возвращает результат m.cwiseAbs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–77

```
76 Возвращает m.cwiseAbs()
```

<a id="sym-1706877"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/eigen/eigen_algebra.hpp, строка 90 · function

```
result_type boost::numeric::odeint::vector_space_norm_inf::operator ()(const Eigen::Matrix<B,S1,S2,O,M1,M2> & m) const
```

AST · строки 90–93

```
92 Возвращает m.template lpNorm<Eigen::Infinity>()
```

<a id="sym-1706878"></a>

## boost::numeric::odeint::same_size_impl_sfinae::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/eigen/eigen_resize.hpp, строка 56 · function

```
bool boost::numeric::odeint::same_size_impl_sfinae::same_size(const Eigen::MatrixBase<Derived> & m1,const Eigen::MatrixBase<Derived> & m2)
```

AST · строки 56–60

```
59 Возвращает ( ( m1.innerSize () == m2.innerSize () ) && ( m1.outerSize() == m2.outerSize() ) )
```

<a id="sym-1706879"></a>

## boost::numeric::odeint::same_size_impl_sfinae::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/eigen/eigen_resize.hpp, строка 67 · function

```
bool boost::numeric::odeint::same_size_impl_sfinae::same_size(const Eigen::ArrayBase<Derived> & v1,const Eigen::ArrayBase<Derived> & v2)
```

AST · строки 67–70

```
69 Возвращает ( ( v1.innerSize () == v2.innerSize () ) && ( v1.outerSize() == v2.outerSize() ) )
```

<a id="sym-1706880"></a>

## boost::numeric::odeint::resize_impl_sfinae::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/eigen/eigen_resize.hpp, строка 80 · function

```
void boost::numeric::odeint::resize_impl_sfinae::resize(Eigen::MatrixBase<Derived> & m1,const Eigen::MatrixBase<Derived> & m2)
```

AST · строки 80–83

```
82 Вызывает m1.derived().resizeLike(m2)
```

<a id="sym-1706881"></a>

## boost::numeric::odeint::resize_impl_sfinae::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/eigen/eigen_resize.hpp, строка 90 · function

```
void boost::numeric::odeint::resize_impl_sfinae::resize(Eigen::ArrayBase<Derived> & v1,const Eigen::ArrayBase<Derived> & v2)
```

AST · строки 90–93

```
92 Вызывает v1.derived().resizeLike(v2)
```

<a id="sym-1706882"></a>

## gsl_vector_iterator::gsl_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 42 · function

```
gsl_vector_iterator::gsl_vector_iterator(void)
```

AST · строки 42–42

```
42 Инициализирует — : m_p(0) , m_stride( 0 )
42 Пустое тело функции.
```

<a id="sym-1706883"></a>

## gsl_vector_iterator::gsl_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 43 · function

```
gsl_vector_iterator::gsl_vector_iterator(gsl_vector * p)
```

AST · строки 43–43

```
43 Инициализирует — : m_p( p->data ) , m_stride( p->stride )
43 Пустое тело функции.
```

<a id="sym-1706884"></a>

## gsl_vector_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 51 · function

```
void gsl_vector_iterator::increment(void)
```

AST · строки 51–51

```
51 Обновляет m_p операцией += с m_stride
```

<a id="sym-1706885"></a>

## gsl_vector_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 52 · function

```
void gsl_vector_iterator::decrement(void)
```

AST · строки 52–52

```
52 Обновляет m_p операцией -= с m_stride
```

<a id="sym-1706886"></a>

## gsl_vector_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 53 · function

```
void gsl_vector_iterator::advance(ptrdiff_t n)
```

AST · строки 53–53

```
53 Обновляет m_p операцией += с n*m_stride
```

<a id="sym-1706887"></a>

## gsl_vector_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 54 · function

```
bool gsl_vector_iterator::equal(const gsl_vector_iterator & other) const
```

Результат определяет оператор == для левого операнда this->m_p и правого операнда other.m_p.

AST · строки 54–54

```
54 Возвращает this->m_p == other.m_p
```

<a id="sym-1706888"></a>

## gsl_vector_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 55 · prototype

```
bool gsl_vector_iterator::equal(const const_gsl_vector_iterator & other) const
```

[Разбор связанной реализации](symbols-1707.md#sym-1706899)

<a id="sym-1706889"></a>

## gsl_vector_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 56 · function

```
double & gsl_vector_iterator::dereference(void) const
```

Границы Ctags · строки 56–56

```
56 Возвращает *m_p
```

<a id="sym-1706890"></a>

## const_gsl_vector_iterator::const_gsl_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 71 · function

```
const_gsl_vector_iterator::const_gsl_vector_iterator(void)
```

AST · строки 71–71

```
71 Инициализирует — : m_p(0) , m_stride( 0 )
71 Пустое тело функции.
```

<a id="sym-1706891"></a>

## const_gsl_vector_iterator::const_gsl_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 72 · function

```
const_gsl_vector_iterator::const_gsl_vector_iterator(const gsl_vector * p)
```

AST · строки 72–72

```
72 Инициализирует — : m_p( p->data ) , m_stride( p->stride )
72 Пустое тело функции.
```

<a id="sym-1706892"></a>

## const_gsl_vector_iterator::const_gsl_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 73 · function

```
const_gsl_vector_iterator::const_gsl_vector_iterator(const gsl_vector_iterator & p)
```

AST · строки 73–73

```
73 Инициализирует — : m_p( p.m_p ) , m_stride( p.m_stride )
73 Пустое тело функции.
```

<a id="sym-1706893"></a>

## const_gsl_vector_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 81 · function

```
void const_gsl_vector_iterator::increment(void)
```

AST · строки 81–81

```
81 Обновляет m_p операцией += с m_stride
```

<a id="sym-1706894"></a>

## const_gsl_vector_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 82 · function

```
void const_gsl_vector_iterator::decrement(void)
```

AST · строки 82–82

```
82 Обновляет m_p операцией -= с m_stride
```

<a id="sym-1706895"></a>

## const_gsl_vector_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 83 · function

```
void const_gsl_vector_iterator::advance(ptrdiff_t n)
```

AST · строки 83–83

```
83 Обновляет m_p операцией += с n*m_stride
```

<a id="sym-1706896"></a>

## const_gsl_vector_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 84 · function

```
bool const_gsl_vector_iterator::equal(const const_gsl_vector_iterator & other) const
```

Результат определяет оператор == для левого операнда this->m_p и правого операнда other.m_p.

AST · строки 84–84

```
84 Возвращает this->m_p == other.m_p
```

<a id="sym-1706897"></a>

## const_gsl_vector_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 85 · function

```
bool const_gsl_vector_iterator::equal(const gsl_vector_iterator & other) const
```

Результат определяет оператор == для левого операнда this->m_p и правого операнда other.m_p.

AST · строки 85–85

```
85 Возвращает this->m_p == other.m_p
```

<a id="sym-1706898"></a>

## const_gsl_vector_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 86 · function

```
const double & const_gsl_vector_iterator::dereference(void) const
```

Границы Ctags · строки 86–86

```
86 Возвращает *m_p
```

<a id="sym-1706899"></a>

## gsl_vector_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 93 · function

```
bool gsl_vector_iterator::equal(const const_gsl_vector_iterator & other) const
```

Результат определяет оператор == для левого операнда this->m_p и правого операнда other.m_p.

AST · строки 93–93

```
93 Возвращает this->m_p == other.m_p
```

<a id="sym-1706900"></a>

## end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 96 · function

```
gsl_vector_iterator end_iterator(gsl_vector * x)
```

AST · строки 96–101

```
98 Объявляет — gsl_vector_iterator iter( x );
99 Обновляет iter.m_p операцией += с iter.m_stride * x->size
100 Возвращает iter
```

<a id="sym-1706901"></a>

## end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 103 · function

```
const_gsl_vector_iterator end_iterator(const gsl_vector * x)
```

AST · строки 103–108

```
105 Объявляет — const_gsl_vector_iterator iter( x );
106 Обновляет iter.m_p операцией += с iter.m_stride * x->size
107 Возвращает iter
```

<a id="sym-1706902"></a>

## range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 132 · function

```
gsl_vector_iterator range_begin(gsl_vector * x)
```

Возвращает результат gsl_vector_iterator с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает gsl_vector_iterator( x )
```

<a id="sym-1706903"></a>

## range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 138 · function

```
const_gsl_vector_iterator range_begin(const gsl_vector * x)
```

Возвращает результат const_gsl_vector_iterator с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает const_gsl_vector_iterator( x )
```

<a id="sym-1706904"></a>

## range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 144 · function

```
gsl_vector_iterator range_end(gsl_vector * x)
```

Возвращает результат end_iterator с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает end_iterator( x )
```

<a id="sym-1706905"></a>

## range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 150 · function

```
const_gsl_vector_iterator range_end(const gsl_vector * x)
```

Возвращает результат end_iterator с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает end_iterator( x )
```

<a id="sym-1706906"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 177 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const gsl_vector * x,const gsl_vector * y)
```

Результат определяет оператор == для левого операнда x->size и правого операнда y->size.

AST · строки 177–180

```
179 Возвращает x->size == y->size
```

<a id="sym-1706907"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 186 · function

```
void boost::numeric::odeint::resize_impl::resize(gsl_vector * & x,const gsl_vector * y)
```

AST · строки 186–190

```
188 Вызывает gsl_vector_free( x )
189 Записывает в x значение gsl_vector_alloc( y->size )
```

<a id="sym-1706908"></a>

## boost::numeric::odeint::state_wrapper::state_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 202 · function

```
boost::numeric::odeint::state_wrapper::state_wrapper()
```

AST · строки 202–205

```
204 Записывает в m_v значение gsl_vector_alloc( 1 )
```

<a id="sym-1706909"></a>

## boost::numeric::odeint::state_wrapper::state_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 207 · function

```
boost::numeric::odeint::state_wrapper::state_wrapper(const state_wrapper_type & x)
```

AST · строки 207–211

```
209 Вызывает resize( m_v , x.m_v )
210 Вызывает gsl_vector_memcpy( m_v , x.m_v )
```

<a id="sym-1706910"></a>

## boost::numeric::odeint::state_wrapper::~state_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/gsl/gsl_wrapper.hpp, строка 214 · function

```
boost::numeric::odeint::state_wrapper::~state_wrapper()
```

Передаёт управление gsl_vector_free с аргументами  m_v . Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает gsl_vector_free( m_v )
```

<a id="sym-1706911"></a>

## boost::numeric::odeint::mkl_operations::scale_sum2::scale_sum2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mkl/mkl_operations.hpp, строка 51 · function

```
boost::numeric::odeint::mkl_operations::scale_sum2::scale_sum2(const Fac1 alpha1,const Fac2 alpha2)
```

AST · строки 51–51

```
51 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 )
51 Пустое тело функции.
```

<a id="sym-1706912"></a>

## boost::numeric::odeint::mkl_operations::scale_sum2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mkl/mkl_operations.hpp, строка 54 · function

```
void boost::numeric::odeint::mkl_operations::scale_sum2::operator ()(T1 & t1,const T2 & t2,const T3 & t3) const
```

AST · строки 54–67

```
58 Объявляет — const int n = t1.size();
60 Если ( &(t2[0]) != &(t1[0]) )
62   Вызывает cblas_dcopy( n , &(t2[0]) , 1 , &(t1[0]) , 1 )
64 Вызывает cblas_dscal( n , m_alpha1 , &(t1[0]) , 1 )
65 Вызывает cblas_daxpy( n , m_alpha2 , &(t3[0]) , 1 , &(t1[0]) , 1 )
```

<a id="sym-1706913"></a>

## boost::numeric::odeint::mkl_operations::scale_sum3::scale_sum3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mkl/mkl_operations.hpp, строка 80 · function

```
boost::numeric::odeint::mkl_operations::scale_sum3::scale_sum3(const Fac1 alpha1,const Fac2 alpha2,const Fac3 alpha3)
```

AST · строки 80–81

```
81 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 )
81 Пустое тело функции.
```

<a id="sym-1706914"></a>

## boost::numeric::odeint::mkl_operations::scale_sum3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mkl/mkl_operations.hpp, строка 84 · function

```
void boost::numeric::odeint::mkl_operations::scale_sum3::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4) const
```

AST · строки 84–98

```
88 Объявляет — const int n = t1.size();
90 Если ( &(t2[0]) != &(t1[0]) )
92   Вызывает cblas_dcopy( n , &(t2[0]) , 1 , &(t1[0]) , 1 )
94 Вызывает cblas_dscal( n , m_alpha1 , &(t1[0]) , 1 )
95 Вызывает cblas_daxpy( n , m_alpha2 , &(t3[0]) , 1 , &(t1[0]) , 1 )
97 Вызывает cblas_daxpy( n , m_alpha3 , &(t4[0]) , 1 , &(t1[0]) , 1 )
```

<a id="sym-1706915"></a>

## boost::numeric::odeint::mkl_operations::scale_sum4::scale_sum4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mkl/mkl_operations.hpp, строка 113 · function

```
boost::numeric::odeint::mkl_operations::scale_sum4::scale_sum4(const Fac1 alpha1,const Fac2 alpha2,const Fac3 alpha3,const Fac4 alpha4)
```

AST · строки 113–114

```
114 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 )
114 Пустое тело функции.
```

<a id="sym-1706916"></a>

## boost::numeric::odeint::mkl_operations::scale_sum4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mkl/mkl_operations.hpp, строка 117 · function

```
void boost::numeric::odeint::mkl_operations::scale_sum4::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5) const
```

AST · строки 117–133

```
121 Объявляет — const int n = t1.size();
123 Если ( &(t2[0]) != &(t1[0]) )
125   Вызывает cblas_dcopy( n , &(t2[0]) , 1 , &(t1[0]) , 1 )
128 Вызывает cblas_dscal( n , m_alpha1 , &(t1[0]) , 1 )
129 Вызывает cblas_daxpy( n , m_alpha2 , &(t3[0]) , 1 , &(t1[0]) , 1 )
131 Вызывает cblas_daxpy( n , m_alpha3 , &(t4[0]) , 1 , &(t1[0]) , 1 )
132 Вызывает cblas_daxpy( n , m_alpha4 , &(t5[0]) , 1 , &(t1[0]) , 1 )
```

<a id="sym-1706917"></a>

## boost::numeric::odeint::mkl_operations::scale_sum5::scale_sum5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mkl/mkl_operations.hpp, строка 151 · function

```
boost::numeric::odeint::mkl_operations::scale_sum5::scale_sum5(const Fac1 alpha1,const Fac2 alpha2,const Fac3 alpha3,const Fac4 alpha4,const Fac5 alpha5)
```

AST · строки 151–152

```
152 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 )
152 Пустое тело функции.
```

<a id="sym-1706918"></a>

## boost::numeric::odeint::mkl_operations::scale_sum5::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mkl/mkl_operations.hpp, строка 155 · function

```
void boost::numeric::odeint::mkl_operations::scale_sum5::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6) const
```

AST · строки 155–172

```
159 Объявляет — const int n = t1.size();
161 Если ( &(t2[0]) != &(t1[0]) )
163   Вызывает cblas_dcopy( n , &(t2[0]) , 1 , &(t1[0]) , 1 )
166 Вызывает cblas_dscal( n , m_alpha1 , &(t1[0]) , 1 )
167 Вызывает cblas_daxpy( n , m_alpha2 , &(t3[0]) , 1 , &(t1[0]) , 1 )
169 Вызывает cblas_daxpy( n , m_alpha3 , &(t4[0]) , 1 , &(t1[0]) , 1 )
170 Вызывает cblas_daxpy( n , m_alpha4 , &(t5[0]) , 1 , &(t1[0]) , 1 )
171 Вызывает cblas_daxpy( n , m_alpha5 , &(t6[0]) , 1 , &(t1[0]) , 1 )
```

<a id="sym-1706919"></a>

## boost::numeric::odeint::mpi_nested_algebra::BOOST_ODEINT_GEN_FOR_EACH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_nested_algebra.hpp, строка 41 · function

```
boost::numeric::odeint::mpi_nested_algebra::BOOST_ODEINT_GEN_FOR_EACH(BOOST_ODEINT_GEN_BODY)
```

Границы Ctags · строки 41–53

```
48 Операция — typedef typename norm_result_type< typename NestedState::value_type >::type result_type;
50 Объявляет — result_type value = InnerAlgebra::norm_inf( s() );
52 Возвращает boost::mpi::all_reduce(s.world, value, boost::mpi::maximum<result_type>())
```

<a id="sym-1706920"></a>

## boost::numeric::odeint::mpi_state::mpi_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_state.hpp, строка 48 · function

```
boost::numeric::odeint::mpi_state::mpi_state()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1706921"></a>

## boost::numeric::odeint::mpi_state::mpi_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_state.hpp, строка 49 · function

```
boost::numeric::odeint::mpi_state::mpi_state(boost::mpi::communicator comm)
```

AST · строки 49–49

```
49 Инициализирует — : world(comm)
49 Пустое тело функции.
```

<a id="sym-1706922"></a>

## boost::numeric::odeint::mpi_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_state.hpp, строка 51 · function

```
InnerState & boost::numeric::odeint::mpi_state::operator ()()
```

Границы Ctags · строки 51–51

```
51 Возвращает m_data
```

<a id="sym-1706923"></a>

## boost::numeric::odeint::mpi_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_state.hpp, строка 52 · function

```
const InnerState & boost::numeric::odeint::mpi_state::operator ()() const
```

Границы Ctags · строки 52–52

```
52 Возвращает m_data
```

<a id="sym-1706924"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_state.hpp, строка 66 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const mpi_state<InnerState1> & x,const mpi_state<InnerState2> & y)
```

AST · строки 66–70

```
68 Объявляет — const bool local = boost::numeric::odeint::same_size(x(), y());
69 Возвращает boost::mpi::all_reduce(x.world, local, mpi::bitwise_and<bool>())
```

<a id="sym-1706925"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_state.hpp, строка 77 · function

```
void boost::numeric::odeint::resize_impl::resize(mpi_state<InnerState1> & x,const mpi_state<InnerState2> & y)
```

AST · строки 77–81

```
80 Вызывает boost::numeric::odeint::resize(x(), y())
```

<a id="sym-1706926"></a>

## boost::numeric::odeint::copy_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_state.hpp, строка 89 · function

```
void boost::numeric::odeint::copy_impl::copy(const mpi_state<InnerState1> & from,mpi_state<InnerState2> & to)
```

AST · строки 89–93

```
92 Вызывает boost::numeric::odeint::copy(from(), to())
```

<a id="sym-1706927"></a>

## boost::numeric::odeint::split_impl::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_vector_state.hpp, строка 44 · function

```
void boost::numeric::odeint::split_impl::split(const Source & from,mpi_state<InnerState> & to)
```

AST · строки 44–58

```
46 Объявляет — std::vector< InnerState > pieces;
47 Если (to.world.rank() == 0)
48   Объявляет — const size_t num = static_cast<size_t>(to.world.size());
49   Вызывает pieces.resize(num)
50   Цикл — for(size_t i = 0 ; i < num ; i++)
51     Объявляет — iterator_range<iterator> part = detail::make_split_range(from, i, num);
52     Вызывает boost::numeric::odeint::resize(pieces[i], part)
53     Вызывает boost::numeric::odeint::copy(part, pieces[i])
57 Вызывает boost::mpi::scatter(to.world, pieces, to(), 0)
```

<a id="sym-1706928"></a>

## boost::numeric::odeint::unsplit_impl::unsplit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mpi/mpi_vector_state.hpp, строка 69 · function

```
void boost::numeric::odeint::unsplit_impl::unsplit(const mpi_state<InnerState> & from,Target & to)
```

AST · строки 69–85

```
71 Объявляет — std::vector< InnerState > pieces;
73 Вызывает boost::mpi::gather(from.world, from(), pieces, 0)
74 Если (from.world.rank() == 0)
76   Объявляет — size_t total_size = 0;
77   Цикл — for(size_t i = 0 ; i < pieces.size() ; i++)
78     Обновляет total_size операцией += с boost::size(pieces[i])
79   Вызывает BOOST_NUMERIC_ODEINT_ASSERT( total_size <= boost::size(to) )
81   Объявляет — iterator out = boost::begin(to);
82   Цикл — for(size_t i = 0 ; i < pieces.size() ; i++)
83     Записывает в out значение boost::copy(pieces[i], out)
```

<a id="sym-1706929"></a>

## boost::numeric::odeint::implicit_euler_mtl4::implicit_euler_mtl4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/implicit_euler_mtl4.hpp, строка 61 · function

```
boost::numeric::odeint::implicit_euler_mtl4::implicit_euler_mtl4(const value_type epsilon=1E-6)
```

AST · строки 61–65

```
62 Инициализирует — : m_epsilon( epsilon ) , m_resizer() , m_dxdt() , m_x() , m_identity() , m_jacobi()
65 Пустое тело функции.
```

<a id="sym-1706930"></a>

## boost::numeric::odeint::implicit_euler_mtl4::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/implicit_euler_mtl4.hpp, строка 69 · function

```
void boost::numeric::odeint::implicit_euler_mtl4::do_step(System system,state_type & x,time_type t,time_type dt)
```

AST · строки 69–104

```
71 Операция — typedef typename odeint::unwrap_reference< System >::type system_type;
72 Операция — typedef typename odeint::unwrap_reference< typename system_type::first_type >::type deriv_func_type;
73 Операция — typedef typename odeint::unwrap_reference< typename system_type::second_type >::type jacobi_func_type;
74 Объявляет — system_type &sys = system;
75 Объявляет — deriv_func_type &deriv_func = sys.first;
76 Объявляет — jacobi_func_type &jacobi_func = sys.second;
78 Вызывает m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
80 Записывает в m_identity.m_v значение 1
82 Обновляет t операцией += с dt
83 Записывает в m_x.m_v значение x
85 Вызывает deriv_func( x , m_dxdt.m_v , t )
86 Вызывает jacobi_func( x , m_jacobi.m_v , t )
89 Обновляет m_dxdt.m_v операцией *= с -dt
91 Обновляет m_jacobi.m_v операцией *= с dt
92 Обновляет m_jacobi.m_v операцией -= с m_identity.m_v
98 Объявляет — itl::pc::ilu_0<matrix_type> L( m_jacobi.m_v );
100 Вызывает solve( m_jacobi.m_v , m_x.m_v , m_dxdt.m_v , L )
101 Обновляет x операцией += с m_x.m_v
```

<a id="sym-1706931"></a>

## boost::numeric::odeint::implicit_euler_mtl4::do_step::__anon002c878d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/implicit_euler_mtl4.hpp, строка 78 · function

```
boost::numeric::odeint::implicit_euler_mtl4::do_step::__anon002c878d0102(auto&& arg)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [this]
78 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1706932"></a>

## boost::numeric::odeint::implicit_euler_mtl4::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/implicit_euler_mtl4.hpp, строка 108 · function

```
void boost::numeric::odeint::implicit_euler_mtl4::adjust_size(const StateType & x)
```

Передаёт управление resize_impl с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает resize_impl( x )
```

<a id="sym-1706933"></a>

## boost::numeric::odeint::implicit_euler_mtl4::solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/implicit_euler_mtl4.hpp, строка 123 · function

```
void boost::numeric::odeint::implicit_euler_mtl4::solve(const LinearOperator & A,HilbertSpaceX & x,const HilbertSpaceB & b,const Preconditioner & L,int max_iteractions=500)
```

AST · строки 123–130

```
127 Объявляет — itl::basic_iteration< double > iter( b , max_iteractions , 1e-6 );
128 Вызывает itl::bicgstab( A , x , b , L , iter )
```

<a id="sym-1706934"></a>

## boost::numeric::odeint::implicit_euler_mtl4::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/implicit_euler_mtl4.hpp, строка 134 · function

```
bool boost::numeric::odeint::implicit_euler_mtl4::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 134–142

```
136 Объявляет — bool resized = false;
137 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
138 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x , x , typename is_resizeable<state_type>::type() )
139 Обновляет resized операцией |= с adjust_size_by_resizeability( m_identity , x , typename is_resizeable<matrix_type>::type() )
140 Обновляет resized операцией |= с adjust_size_by_resizeability( m_jacobi , x , typename is_resizeable<matrix_type>::type() )
141 Возвращает resized
```

<a id="sym-1706935"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_algebra_dispatcher.hpp, строка 59 · function

```
Value boost::numeric::odeint::vector_space_norm_inf::operator ()(const mtl::dense_vector<Value,Parameters> & x) const
```

Возвращает результат mtl::infinity_norm с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает mtl::infinity_norm(x)
```

<a id="sym-1706936"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_algebra_dispatcher.hpp, строка 69 · function

```
Value boost::numeric::odeint::vector_space_norm_inf::operator ()(const mtl::dense2D<Value,Parameters> & x) const
```

Возвращает результат mtl::infinity_norm с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает mtl::infinity_norm(x)
```

<a id="sym-1706937"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_algebra_dispatcher.hpp, строка 79 · function

```
Value boost::numeric::odeint::vector_space_norm_inf::operator ()(const mtl::morton_dense<Value,BitMask,Parameters> & x) const
```

Возвращает результат mtl::infinity_norm с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает mtl::infinity_norm(x)
```

<a id="sym-1706938"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_algebra_dispatcher.hpp, строка 89 · function

```
Value boost::numeric::odeint::vector_space_norm_inf::operator ()(const mtl::compressed2D<Value,Parameters> & x) const
```

Возвращает результат mtl::infinity_norm с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает mtl::infinity_norm(x)
```

<a id="sym-1706939"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_resize.hpp, строка 61 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const mtl::dense_vector<Value,Parameters> & v1,const mtl::dense_vector<Value,Parameters> & v2)
```

AST · строки 61–65

```
64 Возвращает mtl::size( v1 ) == mtl::size( v2 )
```

<a id="sym-1706940"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_resize.hpp, строка 71 · function

```
void boost::numeric::odeint::resize_impl::resize(mtl::dense_vector<Value,Parameters> & v1,const mtl::dense_vector<Value,Parameters> & v2)
```

AST · строки 71–75

```
74 Вызывает v1.change_dim( mtl::size( v2 ) )
```

<a id="sym-1706941"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_resize.hpp, строка 83 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const mtl::dense2D<Value,MatrixParameters> & m,const mtl::dense_vector<Value,VectorParameters> & v)
```

AST · строки 83–87

```
86 Возвращает ( ( mtl::size( v ) == m.num_cols() ) && ( mtl::size( v ) == m.num_rows() ) )
```

<a id="sym-1706942"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_resize.hpp, строка 93 · function

```
void boost::numeric::odeint::resize_impl::resize(mtl::dense2D<Value,MatrixParameters> & m,const mtl::dense_vector<Value,VectorParameters> & v)
```

AST · строки 93–97

```
96 Вызывает m.change_dim( mtl::size( v ) , mtl::size( v ) , false )
```

<a id="sym-1706943"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_resize.hpp, строка 106 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const mtl::compressed2D<Value,MatrixParameters> & m,const mtl::dense_vector<Value,VectorParameters> & v)
```

AST · строки 106–110

```
109 Возвращает ( ( mtl::size( v ) == m.num_cols() ) && ( mtl::size( v ) == m.num_rows() ) )
```

<a id="sym-1706944"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/mtl4/mtl4_resize.hpp, строка 116 · function

```
void boost::numeric::odeint::resize_impl::resize(mtl::compressed2D<Value,MatrixParameters> & m,const mtl::dense_vector<Value,VectorParameters> & v)
```

AST · строки 116–120

```
119 Вызывает m.change_dim( mtl::size( v ) , mtl::size( v ) )
```

<a id="sym-1706945"></a>

## boost::numeric::odeint::copy_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/nt2/nt2_copy.hpp, строка 24 · function

```
void boost::numeric::odeint::copy_impl::copy(const nt2::container::table<T,S> & v1,nt2::container::table<T,S> & v2)
```

Выполняет присваивание v2 из v1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–29

```
28 Записывает в v2 значение v1
```

<a id="sym-1706946"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/nt2/nt2_norm_inf.hpp, строка 24 · function

```
result_type boost::numeric::odeint::vector_space_norm_inf::operator ()(const nt2::container::table<T,S> & v1) const
```

AST · строки 24–27

```
26 Возвращает nt2::globalmax(nt2::abs(v1))
```

<a id="sym-1706947"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/nt2/nt2_resize.hpp, строка 32 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const nt2::container::table<T,S> & v1,const nt2::container::table<T,S> & v2)
```

AST · строки 32–37

```
36 Возвращает v1.extent() == v2.extent()
```

<a id="sym-1706948"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/nt2/nt2_resize.hpp, строка 45 · function

```
void boost::numeric::odeint::resize_impl::resize(nt2::container::table<T,S> & v1,const nt2::container::table<T,S> & v2)
```

AST · строки 45–50

```
49 Вызывает v1.resize( v2.extent() )
```

<a id="sym-1706949"></a>

## boost::numeric::odeint::openmp_nested_algebra::BOOST_ODEINT_GEN_FOR_EACH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_nested_algebra.hpp, строка 54 · function

```
boost::numeric::odeint::openmp_nested_algebra::BOOST_ODEINT_GEN_FOR_EACH(BOOST_ODEINT_GEN_BODY)
```

Границы Ctags · строки 54–272

```
262 Операция — typedef typename boost::range_iterator<const NestedState>::type iterator;
263 Операция — typedef typename std::iterator_traits<iterator>::value_type value_type;
264 Операция — typedef typename norm_result_type<value_type>::type result_type;
265 Объявляет — result_type init = static_cast< result_type >( 0 );
266 Объявляет — const size_t len = boost::size(s);
267 Объявляет — iterator beg = boost::begin(s);
268 Операция — # pragma omp parallel for reduction(max: init) schedule(dynamic)
269 Цикл — for( size_t i = 0 ; i < len ; i++ )
270   Записывает в init значение (std::max)( init , InnerAlgebra::norm_inf( beg[i] ) )
271 Возвращает init
```

<a id="sym-1706950"></a>

## boost::numeric::odeint::openmp_range_algebra::BOOST_ODEINT_GEN_FOR_EACH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_range_algebra.hpp, строка 49 · function

```
boost::numeric::odeint::openmp_range_algebra::BOOST_ODEINT_GEN_FOR_EACH(BOOST_ODEINT_GEN_BODY)
```

Границы Ctags · строки 49–267

```
257 Объявляет — using std::max;
258 Объявляет — using std::abs;
259 Операция — typedef typename norm_result_type< S >::type result_type;
260 Объявляет — result_type init = static_cast< result_type >( 0 );
261 Объявляет — const size_t len = boost::size(s);
262 Объявляет — typename boost::range_iterator<const S>::type beg = boost::begin(s);
263 Операция — # pragma omp parallel for reduction(max: init) schedule(dynamic)
264 Цикл — for( size_t i = 0 ; i < len ; ++i )
265   Записывает в init значение max( init , abs( beg[i] ) )
266 Возвращает init
```

<a id="sym-1706951"></a>

## boost::numeric::odeint::openmp_state::openmp_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_state.hpp, строка 42 · function

```
boost::numeric::odeint::openmp_state::openmp_state()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1706952"></a>

## boost::numeric::odeint::openmp_state::openmp_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_state.hpp, строка 44 · function

```
boost::numeric::odeint::openmp_state::openmp_state(size_t n,const std::vector<T> & val=std::vector<T> ())
```

AST · строки 44–45

```
45 Инициализирует — : std::vector< std::vector< T > >(n, val)
45 Пустое тело функции.
```

<a id="sym-1706953"></a>

## boost::numeric::odeint::openmp_state::openmp_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_state.hpp, строка 48 · function

```
boost::numeric::odeint::openmp_state::openmp_state(InputIterator first,InputIterator last)
```

AST · строки 48–49

```
49 Инициализирует — : std::vector< std::vector< T > >(first, last)
49 Пустое тело функции.
```

<a id="sym-1706954"></a>

## boost::numeric::odeint::openmp_state::openmp_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_state.hpp, строка 51 · function

```
boost::numeric::odeint::openmp_state::openmp_state(const std::vector<std::vector<T>> & orig)
```

AST · строки 51–52

```
52 Инициализирует — : std::vector< std::vector< T > >(orig)
52 Пустое тело функции.
```

<a id="sym-1706955"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_state.hpp, строка 66 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const openmp_state<T> & x,const openmp_state<T> & y)
```

AST · строки 66–72

```
68 Если ( x.size() != y.size() )
68   Возвращает false
69 Цикл — for( size_t i = 0 ; i != x.size() ; i++ )
70   Если ( x[i].size() != y[i].size() )
70     Возвращает false
71 Возвращает true
```

<a id="sym-1706956"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_state.hpp, строка 79 · function

```
void boost::numeric::odeint::resize_impl::resize(openmp_state<T> & x,const openmp_state<T> & y)
```

AST · строки 79–85

```
81 Вызывает x.resize( y.size() )
82 Операция — # pragma omp parallel for schedule(dynamic)
83 Цикл — for(size_t i = 0 ; i < x.size() ; i++)
84   Вызывает x[i].resize( y[i].size() )
```

<a id="sym-1706957"></a>

## boost::numeric::odeint::copy_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_state.hpp, строка 93 · function

```
void boost::numeric::odeint::copy_impl::copy(const openmp_state<T> & from,openmp_state<T> & to)
```

AST · строки 93–98

```
95 Операция — # pragma omp parallel for schedule(dynamic)
96 Цикл — for(size_t i = 0 ; i < from.size() ; i++)
97   Вызывает std::copy( from[i].begin() , from[i].end() , to.begin() )
```

<a id="sym-1706958"></a>

## boost::numeric::odeint::split_impl::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_state.hpp, строка 111 · function

```
void boost::numeric::odeint::split_impl::split(const SourceContainer & from,openmp_state<typename SourceContainer::value_type> & to)
```

AST · строки 111–125

```
113 Если (to.size() == 0)
113   Вызывает to.resize( omp_get_max_threads() )
114 Объявляет — const size_t part = from.size() / to.size();
115 Операция — # pragma omp parallel for schedule(dynamic)
116 Цикл — for(size_t i = 0 ; i < to.size() ; i++)
117   Операция — typedef typename SourceContainer::const_iterator it_t;
118   Объявляет — const it_t begin = from.begin() + i * part;
119   Объявляет — it_t end = begin + part;
121   Если (i + 1 == to.size() || end > from.end())
121     Записывает в end значение from.end()
122   Вызывает to[i].resize(end - begin)
123   Вызывает std::copy(begin, end, to[i].begin())
```

<a id="sym-1706959"></a>

## boost::numeric::odeint::unsplit_impl::unsplit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/openmp/openmp_state.hpp, строка 134 · function

```
void boost::numeric::odeint::unsplit_impl::unsplit(const openmp_state<typename TargetContainer::value_type> & from,TargetContainer & to)
```

AST · строки 134–145

```
137 Объявляет — size_t total_size = 0;
138 Цикл — for(size_t i = 0 ; i < from.size() ; i++)
139   Обновляет total_size операцией += с from[i].size()
140 Вызывает to.resize( total_size )
142 Объявляет — typename TargetContainer::iterator out = to.begin();
143 Цикл — for(size_t i = 0 ; i < from.size() ; i++)
144   Записывает в out значение std::copy(from[i].begin(), from[i].end(), out)
```

<a id="sym-1706960"></a>

## boost::numeric::odeint::detail::maximum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 41 · function

```
__host__ __device__ Value boost::numeric::odeint::detail::maximum::operator ()(const Fac1 t1,const Fac2 t2) const
```

AST · строки 41–44

```
43 Возвращает ( abs( t1 ) < abs( t2 ) ) ? t2 : t1
```

<a id="sym-1706961"></a>

## boost::numeric::odeint::thrust_algebra::for_each1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 65 · function

```
void boost::numeric::odeint::thrust_algebra::for_each1(StateType & s,Operation op)
```

AST · строки 65–68

```
67 Вызывает thrust::for_each( boost::begin(s) , boost::end(s) , op )
```

<a id="sym-1706962"></a>

## boost::numeric::odeint::thrust_algebra::for_each2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 71 · function

```
void boost::numeric::odeint::thrust_algebra::for_each2(StateType1 & s1,StateType2 & s2,Operation op)
```

AST · строки 71–79

```
73 Вызывает thrust::for_each( thrust::make_zip_iterator( thrust::make_tuple( boost::begin(s1) , boost::begin(s2) ) ) , thrust::make_zip_iterator( thrust::make_tuple( boost::end(s1) , boost::end(s2) ) ) , op)
```

<a id="sym-1706963"></a>

## boost::numeric::odeint::thrust_algebra::for_each3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 82 · function

```
void boost::numeric::odeint::thrust_algebra::for_each3(StateType1 & s1,StateType2 & s2,StateType3 & s3,Operation op)
```

AST · строки 82–92

```
84 Вызывает thrust::for_each( thrust::make_zip_iterator( thrust::make_tuple( boost::begin(s1) , boost::begin(s2) , boost::begin(s3) ) ) , thrust::make_zip_iterator( thrust::make_tuple( boost::end(s1) , boost::end(s2) , boost::end(s3) ) ) , op)
```

<a id="sym-1706964"></a>

## boost::numeric::odeint::thrust_algebra::for_each4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 96 · function

```
void boost::numeric::odeint::thrust_algebra::for_each4(StateType1 & s1,StateType2 & s2,StateType3 & s3,StateType4 & s4,Operation op)
```

AST · строки 96–109

```
99 Вызывает thrust::for_each( thrust::make_zip_iterator( thrust::make_tuple( boost::begin(s1) , boost::begin(s2) , boost::begin(s3) , boost::begin(s4) ) ) , thrust::make_zip_iterator( thrust::make_tuple( boost::end(s1) , boost::end(s2) , boost::end(s3) , boost::end(s4) ) ) , op)
```

<a id="sym-1706965"></a>

## boost::numeric::odeint::thrust_algebra::for_each5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 113 · function

```
void boost::numeric::odeint::thrust_algebra::for_each5(StateType1 & s1,StateType2 & s2,StateType3 & s3,StateType4 & s4,StateType5 & s5,Operation op)
```

AST · строки 113–128

```
116 Вызывает thrust::for_each( thrust::make_zip_iterator( thrust::make_tuple( boost::begin(s1) , boost::begin(s2) , boost::begin(s3) , boost::begin(s4) , boost::begin(s5) ) ) , thrust::make_zip_iterator( thrust::make_tuple( boost::end(s1) , boost::end(s2) , boost::end(s3) , boost::end(s4) , boost::end(s5) ) ) , op)
```

<a id="sym-1706966"></a>

## boost::numeric::odeint::thrust_algebra::for_each6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 132 · function

```
void boost::numeric::odeint::thrust_algebra::for_each6(StateType1 & s1,StateType2 & s2,StateType3 & s3,StateType4 & s4,StateType5 & s5,StateType6 & s6,Operation op)
```

AST · строки 132–149

```
135 Вызывает thrust::for_each( thrust::make_zip_iterator( thrust::make_tuple( boost::begin(s1) , boost::begin(s2) , boost::begin(s3) , boost::begin(s4) , boost::begin(s5) , boost::begin(s6) ) ) , thrust::make_zip_iterator( thrust::make_tuple( boost::end(s1) , boost::end(s2) , boost::end(s3) , boost::end(s4) , boost::end(s5) , boost::end(s6) ) ) , op)
```

<a id="sym-1706967"></a>

## boost::numeric::odeint::thrust_algebra::for_each7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 153 · function

```
void boost::numeric::odeint::thrust_algebra::for_each7(StateType1 & s1,StateType2 & s2,StateType3 & s3,StateType4 & s4,StateType5 & s5,StateType6 & s6,StateType7 & s7,Operation op)
```

AST · строки 153–172

```
156 Вызывает thrust::for_each( thrust::make_zip_iterator( thrust::make_tuple( boost::begin(s1) , boost::begin(s2) , boost::begin(s3) , boost::begin(s4) , boost::begin(s5) , boost::begin(s6) , boost::begin(s7) ) ) , thrust::make_zip_iterator( thrust::make_tuple( boost::end(s1) , boost::end(s2) , boost::end(s3) , boost::end(s4) , boost::end(s5) , boost::end(s6) , boost::end(s7) ) ) , op)
```

<a id="sym-1706968"></a>

## boost::numeric::odeint::thrust_algebra::for_each8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 176 · function

```
void boost::numeric::odeint::thrust_algebra::for_each8(StateType1 & s1,StateType2 & s2,StateType3 & s3,StateType4 & s4,StateType5 & s5,StateType6 & s6,StateType7 & s7,StateType8 & s8,Operation op)
```

AST · строки 176–197

```
179 Вызывает thrust::for_each( thrust::make_zip_iterator( thrust::make_tuple( boost::begin(s1) , boost::begin(s2) , boost::begin(s3) , boost::begin(s4) , boost::begin(s5) , boost::begin(s6) , boost::begin(s7) , boost::begin(s8) ) ) , thrust::make_zip_iterator( thrust::make_tuple( boost::end(s1) , boost::end(s2) , boost::end(s3) , boost::end(s4) , boost::end(s5) , boost::end(s6) , boost::end(s7) , boost::end(s8) ) ) , op)
```

<a id="sym-1706969"></a>

## boost::numeric::odeint::thrust_algebra::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_algebra.hpp, строка 200 · function

```
S::value_type boost::numeric::odeint::thrust_algebra::norm_inf(const S & s)
```

AST · строки 200–206

```
202 Операция — typedef typename S::value_type value_type;
203 Возвращает thrust::reduce( boost::begin( s ) , boost::end( s ) , static_cast<value_type>(0) , detail::maximum<value_type>() )
```

<a id="sym-1706970"></a>

## boost::numeric::odeint::thrust_operations::scale_sum2::scale_sum2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 38 · function

```
boost::numeric::odeint::thrust_operations::scale_sum2::scale_sum2(const Fac1 alpha1,const Fac2 alpha2)
```

AST · строки 38–39

```
39 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 )
39 Пустое тело функции.
```

<a id="sym-1706971"></a>

## boost::numeric::odeint::thrust_operations::scale_sum2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 43 · function

```
__host__ __device__ void boost::numeric::odeint::thrust_operations::scale_sum2::operator ()(Tuple t) const
```

AST · строки 43–46

```
45 Записывает в thrust::get<0>(t) значение m_alpha1 * thrust::get<1>(t) + m_alpha2 * thrust::get<2>(t)
```

<a id="sym-1706972"></a>

## boost::numeric::odeint::thrust_operations::scale_sum_swap2::scale_sum_swap2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 55 · function

```
boost::numeric::odeint::thrust_operations::scale_sum_swap2::scale_sum_swap2(const Fac1 alpha1,const Fac2 alpha2)
```

AST · строки 55–56

```
56 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 )
56 Пустое тело функции.
```

<a id="sym-1706973"></a>

## boost::numeric::odeint::thrust_operations::scale_sum_swap2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 60 · function

```
__host__ __device__ void boost::numeric::odeint::thrust_operations::scale_sum_swap2::operator ()(Tuple t) const
```

AST · строки 60–65

```
62 Объявляет — typename thrust::tuple_element<0,Tuple>::type tmp = thrust::get<0>(t);
63 Записывает в thrust::get<0>(t) значение m_alpha1 * thrust::get<1>(t) + m_alpha2 * thrust::get<2>(t)
64 Записывает в thrust::get<1>(t) значение tmp
```

<a id="sym-1706974"></a>

## boost::numeric::odeint::thrust_operations::scale_sum3::scale_sum3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 75 · function

```
boost::numeric::odeint::thrust_operations::scale_sum3::scale_sum3(const Fac1 alpha1,const Fac2 alpha2,const Fac3 alpha3)
```

AST · строки 75–76

```
76 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 )
76 Пустое тело функции.
```

<a id="sym-1706975"></a>

## boost::numeric::odeint::thrust_operations::scale_sum3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 80 · function

```
__host__ __device__ void boost::numeric::odeint::thrust_operations::scale_sum3::operator ()(Tuple t) const
```

AST · строки 80–85

```
82 Записывает в thrust::get<0>(t) значение m_alpha1 * thrust::get<1>(t) + m_alpha2 * thrust::get<2>(t) + m_alpha3 * thrust::get<3>(t)
```

<a id="sym-1706976"></a>

## boost::numeric::odeint::thrust_operations::scale_sum4::scale_sum4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 97 · function

```
boost::numeric::odeint::thrust_operations::scale_sum4::scale_sum4(const Fac1 alpha1,const Fac2 alpha2,const Fac3 alpha3,const Fac4 alpha4)
```

AST · строки 97–98

```
98 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 )
98 Пустое тело функции.
```

<a id="sym-1706977"></a>

## boost::numeric::odeint::thrust_operations::scale_sum4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 102 · function

```
__host__ __device__ void boost::numeric::odeint::thrust_operations::scale_sum4::operator ()(Tuple t) const
```

AST · строки 102–108

```
104 Записывает в thrust::get<0>(t) значение m_alpha1 * thrust::get<1>(t) + m_alpha2 * thrust::get<2>(t) + m_alpha3 * thrust::get<3>(t) + m_alpha4 * thrust::get<4>(t)
```

<a id="sym-1706978"></a>

## boost::numeric::odeint::thrust_operations::scale_sum5::scale_sum5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 122 · function

```
boost::numeric::odeint::thrust_operations::scale_sum5::scale_sum5(const Fac1 alpha1,const Fac2 alpha2,const Fac3 alpha3,const Fac4 alpha4,const Fac5 alpha5)
```

AST · строки 122–125

```
124 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 )
125 Пустое тело функции.
```

<a id="sym-1706979"></a>

## boost::numeric::odeint::thrust_operations::scale_sum5::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 129 · function

```
__host__ __device__ void boost::numeric::odeint::thrust_operations::scale_sum5::operator ()(Tuple t) const
```

AST · строки 129–136

```
131 Записывает в thrust::get<0>(t) значение m_alpha1 * thrust::get<1>(t) + m_alpha2 * thrust::get<2>(t) + m_alpha3 * thrust::get<3>(t) + m_alpha4 * thrust::get<4>(t) + m_alpha5 * thrust::get<5>(t)
```

<a id="sym-1706980"></a>

## boost::numeric::odeint::thrust_operations::scale_sum6::scale_sum6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 151 · function

```
boost::numeric::odeint::thrust_operations::scale_sum6::scale_sum6(const Fac1 alpha1,const Fac2 alpha2,const Fac3 alpha3,const Fac4 alpha4,const Fac5 alpha5,const Fac6 alpha6)
```

AST · строки 151–154

```
153 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 )
154 Пустое тело функции.
```

<a id="sym-1706981"></a>

## boost::numeric::odeint::thrust_operations::scale_sum6::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 158 · function

```
__host__ __device__ void boost::numeric::odeint::thrust_operations::scale_sum6::operator ()(Tuple t) const
```

AST · строки 158–166

```
160 Записывает в thrust::get<0>(t) значение m_alpha1 * thrust::get<1>(t) + m_alpha2 * thrust::get<2>(t) + m_alpha3 * thrust::get<3>(t) + m_alpha4 * thrust::get<4>(t) + m_alpha5 * thrust::get<5>(t) + m_alpha6 * thrust::get<6>(t)
```

<a id="sym-1706982"></a>

## boost::numeric::odeint::thrust_operations::scale_sum7::scale_sum7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 182 · function

```
boost::numeric::odeint::thrust_operations::scale_sum7::scale_sum7(const Fac1 alpha1,const Fac2 alpha2,const Fac3 alpha3,const Fac4 alpha4,const Fac5 alpha5,const Fac6 alpha6,const Fac7 alpha7)
```

AST · строки 182–185

```
184 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 ) , m_alpha6( alpha6 ) , m_alpha7( alpha7 )
185 Пустое тело функции.
```

<a id="sym-1706983"></a>

## boost::numeric::odeint::thrust_operations::scale_sum7::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 189 · function

```
__host__ __device__ void boost::numeric::odeint::thrust_operations::scale_sum7::operator ()(Tuple t) const
```

AST · строки 189–198

```
191 Записывает в thrust::get<0>(t) значение m_alpha1 * thrust::get<1>(t) + m_alpha2 * thrust::get<2>(t) + m_alpha3 * thrust::get<3>(t) + m_alpha4 * thrust::get<4>(t) + m_alpha5 * thrust::get<5>(t) + m_alpha6 * thrust::get<6>(t) + m_alpha7 * thrust::get<7>(t)
```

<a id="sym-1706984"></a>

## boost::numeric::odeint::thrust_operations::rel_error::rel_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 209 · function

```
boost::numeric::odeint::thrust_operations::rel_error::rel_error(const Fac1 eps_abs,const Fac1 eps_rel,const Fac1 a_x,const Fac1 a_dxdt)
```

AST · строки 209–210

```
210 Инициализирует — : m_eps_abs( eps_abs ) , m_eps_rel( eps_rel ) , m_a_x( a_x ) , m_a_dxdt( a_dxdt )
210 Пустое тело функции.
```

<a id="sym-1706985"></a>

## boost::numeric::odeint::thrust_operations::rel_error::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/thrust/thrust_operations.hpp, строка 215 · function

```
__host__ __device__ void boost::numeric::odeint::thrust_operations::rel_error::operator ()(Tuple t) const
```

AST · строки 215–220

```
217 Объявляет — using std::abs;
218 Записывает в thrust::get< 0 >( t ) значение abs( thrust::get< 0 >( t ) ) / ( m_eps_abs + m_eps_rel * ( m_a_x * abs( thrust::get< 1 >( t ) + m_a_dxdt * abs( thrust::get< 2 >( t ) ) ) ) )
```

<a id="sym-1706986"></a>

## vex::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_abs.hpp, строка 36 · function

```
vex::abs(const multivector<T,N> & arg)
```

AST · строки 36–41

```
37 Возвращает boost::proto::make_expr<boost::proto::tag::function>( abs_func(), boost::ref(arg) )
```

<a id="sym-1706987"></a>

## vex::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_abs.hpp, строка 52 · function

```
vex::abs(const multivector<T,N> & arg)
```

AST · строки 52–57

```
53 Возвращает boost::proto::make_expr<boost::proto::tag::function>( fabs_func(), boost::ref(arg) )
```

<a id="sym-1706988"></a>

## boost::numeric::odeint::copy_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_copy.hpp, строка 33 · function

```
void boost::numeric::odeint::copy_impl::copy(const vex::vector<T1> & from,vex::vector<T2> & to)
```

Выполняет присваивание to из from. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в to значение from
```

<a id="sym-1706989"></a>

## boost::numeric::odeint::copy_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_copy.hpp, строка 42 · function

```
void boost::numeric::odeint::copy_impl::copy(const vex::multivector<T1,N> & from,vex::multivector<T2,N> & to)
```

Выполняет присваивание to из from. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в to значение from
```

<a id="sym-1706990"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_norm_inf.hpp, строка 39 · function

```
T boost::numeric::odeint::vector_space_norm_inf::operator ()(const vex::vector<T> & x) const
```

AST · строки 39–43

```
40 Объявляет — const auto &max = vex::get_reductor<T, vex::MAX>(x.queue_list());
42 Возвращает max( fabs(x) )
```

<a id="sym-1706991"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_norm_inf.hpp, строка 51 · function

```
T boost::numeric::odeint::vector_space_norm_inf::operator ()(const vex::multivector<T,N> & x) const
```

AST · строки 51–59

```
52 Объявляет — const auto &max = vex::get_reductor<T, vex::MAX>(x.queue_list());
55 Объявляет — auto m = max( fabs(x) );
58 Возвращает *std::max_element(m.begin(), m.end())
```

<a id="sym-1706992"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_resize.hpp, строка 46 · function

```
void boost::numeric::odeint::resize_impl::resize(vex::vector<T> & x1,const vex::vector<T> & x2)
```

AST · строки 46–49

```
48 Вызывает x1.resize( x2.queue_list() , x2.size() )
```

<a id="sym-1706993"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_resize.hpp, строка 55 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const vex::vector<T> & x1,const vex::vector<T> & x2)
```

AST · строки 55–58

```
57 Возвращает x1.size() == x2.size()
```

<a id="sym-1706994"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_resize.hpp, строка 74 · function

```
void boost::numeric::odeint::resize_impl::resize(vex::multivector<T,N> & x1,const vex::multivector<T,N> & x2)
```

AST · строки 74–77

```
76 Вызывает x1.resize( x2.queue_list() , x2.size() )
```

<a id="sym-1706995"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_resize.hpp, строка 83 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const vex::multivector<T,N> & x1,const vex::multivector<T,N> & x2)
```

AST · строки 83–86

```
85 Возвращает x1.size() == x2.size()
```

<a id="sym-1706996"></a>

## boost::numeric::odeint::same_instance_impl::same_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_same_instance.hpp, строка 33 · function

```
bool boost::numeric::odeint::same_instance_impl::same_instance(const vex::vector<T> & x1,const vex::vector<T> & x2)
```

AST · строки 33–38

```
35 Возвращает static_cast<const vex::vector<T>*>(&x1) == static_cast<const vex::vector<T>*>(&x2)
```

<a id="sym-1706997"></a>

## boost::numeric::odeint::same_instance_impl::same_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/vexcl/vexcl_same_instance.hpp, строка 44 · function

```
bool boost::numeric::odeint::same_instance_impl::same_instance(const vex::multivector<T,N> & x1,const vex::multivector<T,N> & x2)
```

AST · строки 44–49

```
46 Возвращает static_cast<const vex::multivector<T, N>*>(&x1) == static_cast<const vex::multivector<T, N>*>(&x2)
```

<a id="sym-1706998"></a>

## boost::numeric::odeint::viennacl_operations::scale_sum2::scale_sum2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_operations.hpp, строка 43 · function

```
boost::numeric::odeint::viennacl_operations::scale_sum2::scale_sum2(Fac1 alpha1,Fac2 alpha2)
```

AST · строки 43–45

```
44 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 )
45 Пустое тело функции.
```

<a id="sym-1706999"></a>

## boost::numeric::odeint::viennacl_operations::scale_sum2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_operations.hpp, строка 48 · function

```
void boost::numeric::odeint::viennacl_operations::scale_sum2::operator ()(viennacl::vector<T1> & v1,const viennacl::vector<T2> & v2,const viennacl::vector<T3> & v3) const
```

AST с фрагментами · строки 48–68

```
53 Объявляет — using namespace viennacl;
55 Объявляет — static generator::symbolic_vector <0, T1> sym_v1;
56 Объявляет — static generator::symbolic_vector <1, T2> sym_v2;
57 Объявляет — static generator::symbolic_vector <2, T3> sym_v3;
58 Объявляет — static generator::cpu_symbolic_scalar<3, Fac1> sym_a1;
59 Объявляет — static generator::cpu_symbolic_scalar<4, Fac2> sym_a2;
61 Объявляет — static generator::custom_operation op( sym_v1 = sym_a1 * sym_v2 + sym_a2 * sym_v3, "scale_sum2" );
67 Вызывает ocl::enqueue( op(v1, v2, v3, m_alpha1, m_alpha2) )
```

<a id="sym-1707000"></a>

## boost::numeric::odeint::viennacl_operations::scale_sum3::scale_sum3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_operations.hpp, строка 81 · function

```
boost::numeric::odeint::viennacl_operations::scale_sum3::scale_sum3(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3)
```

AST · строки 81–83

```
82 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 )
83 Пустое тело функции.
```

