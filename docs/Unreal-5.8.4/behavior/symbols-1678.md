# Записи 1677001–1678000

[По модулям](README.md) · [Предыдущий том](symbols-1677.md) · [Следующий том](symbols-1679.md)

<a id="sym-1677001"></a>

## boost::io::ostream_joiner::ostream_joiner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/ostream_joiner.hpp, строка 56 · function

```
boost::io::ostream_joiner::ostream_joiner(ostream_type & output,const Delim & delim)
```

AST · строки 56–59

```
57 Инициализирует — : output_(detail::osj_address(output)) , delim_(delim) , first_(true)
59 Пустое тело функции.
```

<a id="sym-1677002"></a>

## boost::io::ostream_joiner::ostream_joiner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/ostream_joiner.hpp, строка 62 · function

```
boost::io::ostream_joiner::ostream_joiner(ostream_type & output,Delim && delim)
```

AST · строки 62–65

```
63 Инициализирует — : output_(detail::osj_address(output)) , delim_(std::move(delim)) , first_(true)
65 Пустое тело функции.
```

<a id="sym-1677003"></a>

## boost::io::ostream_joiner::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/ostream_joiner.hpp, строка 69 · function

```
ostream_joiner & boost::io::ostream_joiner::operator =(const T & value)
```

Границы Ctags · строки 69–76

```
70 Если (!first_)
71   Операция — *output_ << delim_
73 Записывает в first_ значение false
74 Операция — *output_ << value
75 Возвращает *this
```

<a id="sym-1677004"></a>

## boost::io::ostream_joiner::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/ostream_joiner.hpp, строка 78 · function

```
ostream_joiner & boost::io::ostream_joiner::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 78–80

```
79 Возвращает *this
```

<a id="sym-1677005"></a>

## boost::io::ostream_joiner::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/ostream_joiner.hpp, строка 82 · function

```
ostream_joiner & boost::io::ostream_joiner::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 82–84

```
83 Возвращает *this
```

<a id="sym-1677006"></a>

## boost::io::ostream_joiner::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/ostream_joiner.hpp, строка 86 · function

```
ostream_joiner & boost::io::ostream_joiner::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 86–88

```
87 Возвращает *this
```

<a id="sym-1677007"></a>

## boost::io::make_ostream_joiner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/ostream_joiner.hpp, строка 100 · function

```
ostream_joiner<typename std::decay<Delim>::type,Char,Traits> boost::io::make_ostream_joiner(std::basic_ostream<Char,Traits> & output,Delim && delim)
```

AST · строки 100–104

```
102 Возвращает ostream_joiner<typename std::decay<Delim>::type, Char, Traits>(output, std::forward<Delim>(delim))
```

<a id="sym-1677008"></a>

## boost::io::make_ostream_joiner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/ostream_joiner.hpp, строка 108 · function

```
ostream_joiner<Delim,Char,Traits> boost::io::make_ostream_joiner(std::basic_ostream<Char,Traits> & output,const Delim & delim)
```

AST · строки 108–112

```
111 Возвращает ostream_joiner<Delim, Char, Traits>(output, delim)
```

<a id="sym-1677009"></a>

## boost::io::ostream_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/ostream_put.hpp, строка 19 · function

```
std::basic_ostream<charT,traits> & boost::io::ostream_put(std::basic_ostream<charT,traits> & os,const charT * data,std::size_t size)
```

AST · строки 19–45

```
22 Операция — typedef std::basic_ostream<charT, traits> stream;
23 Объявляет — detail::ostream_guard<charT, traits> guard(os);
24 Объявляет — typename stream::sentry entry(os);
25 Если (entry)
26   Объявляет — std::basic_streambuf<charT, traits>& buf = *os.rdbuf();
27   Объявляет — std::size_t width = static_cast<std::size_t>(os.width());
28   Если (width <= size)
29     Если (static_cast<std::size_t>(buf.sputn(data, size)) != size)
30       Возвращает os
32   Иначе
32     Если ((os.flags() & stream::adjustfield) == stream::left)
33       Если (static_cast<std::size_t>(buf.sputn(data, size)) != size || !detail::buffer_fill(buf, os.fill(), width - size))
35         Возвращает os
37     Иначе
37       Если (!detail::buffer_fill(buf, os.fill(), width - size) || static_cast<std::size_t>(buf.sputn(data, size)) != size)
39         Возвращает os
41   Вызывает os.width(0)
43 Вызывает guard.release()
44 Возвращает os
```

<a id="sym-1677010"></a>

## boost::io::detail::quoted_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 37 · function

```
quoted_state<Char> boost::io::detail::quoted_start(const Char * string,Char escape,Char delim)
```

AST · строки 37–47

```
39 Объявляет — const Char* end = string;
40 Объявляет — std::size_t count = 2;
41 Цикл — for (Char ch; (ch = *end) != 0; ++end)
42   Обновляет count операцией += с 1 + (ch == escape || ch == delim)
44 Объявляет — quoted_state<Char> state = { string, static_cast<std::size_t>(end - string), count };
46 Возвращает state
```

<a id="sym-1677011"></a>

## boost::io::detail::quoted_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 51 · function

```
quoted_state<Char> boost::io::detail::quoted_start(const String * string,Char escape,Char delim)
```

AST · строки 51–62

```
53 Объявляет — const Char* begin = string->data();
54 Объявляет — std::size_t size = string->size();
55 Объявляет — std::size_t count = 2;
56 Цикл — for (const Char *it = begin, *end = begin + size; it != end; ++it)
57   Объявляет — Char ch = *it;
58   Обновляет count операцией += с 1 + (ch == escape || ch == delim)
60 Объявляет — quoted_state<Char> state = { begin, size, count };
61 Возвращает state
```

<a id="sym-1677012"></a>

## boost::io::detail::quoted_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 66 · function

```
bool boost::io::detail::quoted_put(std::basic_streambuf<Char,Traits> & buf,const Char * string,std::size_t size,std::size_t count,Char escape,Char delim)
```

AST · строки 66–89

```
69 Если (buf.sputc(delim) == Traits::eof())
70   Возвращает false
72 Если (size == count)
73   Если (static_cast<std::size_t>(buf.sputn(string, size)) != size)
74     Возвращает false
76 Иначе
77   Цикл — for (const Char* end = string + size; string != end; ++string)
78     Объявляет — Char ch = *string;
79     Если ((ch == escape || ch == delim) && buf.sputc(escape) == Traits::eof())
81       Возвращает false
83     Если (buf.sputc(ch) == Traits::eof())
84       Возвращает false
88 Возвращает buf.sputc(delim) != Traits::eof()
```

<a id="sym-1677013"></a>

## boost::io::detail::quoted_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 93 · function

```
std::basic_ostream<Char,Traits> & boost::io::detail::quoted_out(std::basic_ostream<Char,Traits> & os,String * string,Char escape,Char delim)
```

AST · строки 93–126

```
96 Операция — typedef std::basic_ostream<Char, Traits> stream;
97 Объявляет — ostream_guard<Char, Traits> guard(os);
98 Объявляет — typename stream::sentry entry(os);
99 Если (entry)
100   Объявляет — quoted_state<Char> state = boost::io::detail::quoted_start(string, escape, delim);
102   Объявляет — std::basic_streambuf<Char, Traits>& buf = *os.rdbuf();
103   Объявляет — std::size_t width = static_cast<std::size_t>(os.width());
104   Если (width <= state.count)
105     Если (!boost::io::detail::quoted_put(buf, state.string, state.size, state.count, escape, delim))
107       Возвращает os
109   Иначе
109     Если ((os.flags() & stream::adjustfield) == stream::left)
110       Если (!boost::io::detail::quoted_put(buf, state.string, state.size, state.count, escape, delim) || !boost::io::detail::buffer_fill(buf, os.fill(), width - state.count))
114         Возвращает os
116     Иначе
116       Если (!boost::io::detail::buffer_fill(buf, os.fill(), width - state.count) || !boost::io::detail::quoted_put(buf, state.string, state.size, state.count, escape, delim))
120         Возвращает os
122   Вызывает os.width(0)
124 Вызывает guard.release()
125 Возвращает os
```

<a id="sym-1677014"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 130 · function

```
std::basic_ostream<Char,Traits> & boost::io::detail::operator <<(std::basic_ostream<Char,Traits> & os,const quoted_proxy<const Char *,Char> & proxy)
```

Возвращает результат boost::io::detail::quoted_out с аргументами os, proxy.string, proxy.escape, proxy.delim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–135

```
133 Возвращает boost::io::detail::quoted_out(os, proxy.string, proxy.escape, proxy.delim)
```

<a id="sym-1677015"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 139 · function

```
std::basic_ostream<Char,Traits> & boost::io::detail::operator <<(std::basic_ostream<Char,Traits> & os,const quoted_proxy<const std::basic_string<Char,Traits,Alloc> *,Char> & proxy)
```

Возвращает результат boost::io::detail::quoted_out с аргументами os, proxy.string, proxy.escape, proxy.delim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–145

```
143 Возвращает boost::io::detail::quoted_out(os, proxy.string, proxy.escape, proxy.delim)
```

<a id="sym-1677016"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 149 · function

```
std::basic_ostream<Char,Traits> & boost::io::detail::operator <<(std::basic_ostream<Char,Traits> & os,const quoted_proxy<std::basic_string<Char,Traits,Alloc> *,Char> & proxy)
```

Возвращает результат boost::io::detail::quoted_out с аргументами os, proxy.string, proxy.escape, proxy.delim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–154

```
152 Возвращает boost::io::detail::quoted_out(os, proxy.string, proxy.escape, proxy.delim)
```

<a id="sym-1677017"></a>

## boost::io::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 158 · function

```
std::basic_istream<Char,Traits> & boost::io::detail::operator >>(std::basic_istream<Char,Traits> & is,const quoted_proxy<std::basic_string<Char,Traits,Alloc> *,Char> & proxy)
```

AST · строки 158–181

```
161 Объявляет — Char ch;
162 Если (!(is >> ch))
163   Возвращает is
165 Если (ch != proxy.delim)
166   Вызывает is.unget()
167   Возвращает is >> *proxy.string
170 Объявляет — boost::io::ios_flags_saver ifs(is);
171 Вызывает std::noskipws(is)
172 Вызывает proxy.string->clear()
173 Цикл с условием — while ((is >> ch) && ch != proxy.delim)
174   Если (ch == proxy.escape && !(is >> ch))
175     Выходит из ближайшего цикла или switch — break;
177   Вызывает proxy.string->push_back(ch)
180 Возвращает is
```

<a id="sym-1677018"></a>

## boost::io::quoted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 188 · function

```
detail::quoted_proxy<const std::basic_string<Char,Traits,Alloc> *,Char> boost::io::quoted(const std::basic_string<Char,Traits,Alloc> & s,Char escape='\\',Char delim='\"')
```

AST · строки 188–194

```
191 Объявляет — detail::quoted_proxy<const std::basic_string<Char, Traits, Alloc>*, Char> proxy = { &s, escape, delim };
193 Возвращает proxy
```

<a id="sym-1677019"></a>

## boost::io::quoted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 198 · function

```
detail::quoted_proxy<std::basic_string<Char,Traits,Alloc> *,Char> boost::io::quoted(std::basic_string<Char,Traits,Alloc> & s,Char escape='\\',Char delim='\"')
```

AST · строки 198–204

```
201 Объявляет — detail::quoted_proxy<std::basic_string<Char, Traits, Alloc>*, Char> proxy = { &s, escape, delim };
203 Возвращает proxy
```

<a id="sym-1677020"></a>

## boost::io::quoted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/io/quoted.hpp, строка 208 · function

```
detail::quoted_proxy<const Char *,Char> boost::io::quoted(const Char * s,Char escape='\\',Char delim='\"')
```

AST · строки 208–212

```
210 Объявляет — detail::quoted_proxy<const Char*, Char> proxy = { s, escape, delim };
211 Возвращает proxy
```

<a id="sym-1677021"></a>

## boost::iostreams::detail::chain_base::chain_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 131 · function

```
boost::iostreams::detail::chain_base::chain_base()
```

AST · строки 131–131

```
131 Инициализирует — : pimpl_(new chain_impl)
131 Пустое тело функции.
```

<a id="sym-1677022"></a>

## boost::iostreams::detail::chain_base::chain_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 132 · function

```
boost::iostreams::detail::chain_base::chain_base(const chain_base & rhs)
```

AST · строки 132–132

```
132 Инициализирует — : pimpl_(rhs.pimpl_)
132 Пустое тело функции.
```

<a id="sym-1677023"></a>

## boost::iostreams::detail::chain_base::set_device_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 144 · function

```
void boost::iostreams::detail::chain_base::set_device_buffer_size(std::streamsize n)
```

Выполняет присваивание pimpl_->device_buffer_size_ из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–145

```
145 Записывает в pimpl_->device_buffer_size_ значение n
```

<a id="sym-1677024"></a>

## boost::iostreams::detail::chain_base::set_filter_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 150 · function

```
void boost::iostreams::detail::chain_base::set_filter_buffer_size(std::streamsize n)
```

Выполняет присваивание pimpl_->filter_buffer_size_ из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–151

```
151 Записывает в pimpl_->filter_buffer_size_ значение n
```

<a id="sym-1677025"></a>

## boost::iostreams::detail::chain_base::set_pback_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 156 · function

```
void boost::iostreams::detail::chain_base::set_pback_size(std::streamsize n)
```

Выполняет присваивание pimpl_->pback_size_ из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–157

```
157 Записывает в pimpl_->pback_size_ значение n
```

<a id="sym-1677026"></a>

## boost::iostreams::detail::chain_base::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 161 · prototype

```
std::streamsize boost::iostreams::detail::chain_base::read(char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677082)

<a id="sym-1677027"></a>

## boost::iostreams::detail::chain_base::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 162 · prototype

```
std::streamsize boost::iostreams::detail::chain_base::write(const char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677083)

<a id="sym-1677028"></a>

## boost::iostreams::detail::chain_base::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 163 · prototype

```
std::streampos boost::iostreams::detail::chain_base::seek(stream_offset off,BOOST_IOS::seekdir way)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677084)

<a id="sym-1677029"></a>

## boost::iostreams::detail::chain_base::component_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 167 · function

```
const boost::core::typeinfo & boost::iostreams::detail::chain_base::component_type(int n) const
```

Границы Ctags · строки 167–172

```
169 Если (static_cast<size_type>(n) >= size())
170   Вызывает boost::throw_exception(std::out_of_range("bad chain offset"))
171 Возвращает (*boost::next(list().begin(), n))->component_type()
```

<a id="sym-1677030"></a>

## boost::iostreams::detail::chain_base::component_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 176 · function

```
const boost::core::typeinfo & boost::iostreams::detail::chain_base::component_type() const
```

Возвращает результат component_type с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–176

```
176 Возвращает component_type(N)
```

<a id="sym-1677031"></a>

## boost::iostreams::detail::chain_base::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 179 · function

```
T * boost::iostreams::detail::chain_base::component(int n) const
```

AST · строки 179–179

```
179 Возвращает component(n, boost::type<T>())
```

<a id="sym-1677032"></a>

## boost::iostreams::detail::chain_base::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 183 · function

```
T * boost::iostreams::detail::chain_base::component() const
```

AST · строки 183–183

```
183 Возвращает component<T>(N)
```

<a id="sym-1677033"></a>

## boost::iostreams::detail::chain_base::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 189 · function

```
T * boost::iostreams::detail::chain_base::component(int n,boost::type<T>) const
```

AST · строки 189–198

```
191 Если (static_cast<size_type>(n) >= size())
192   Вызывает boost::throw_exception(std::out_of_range("bad chain offset"))
193 Объявляет — streambuf_type* link = *boost::next(list().begin(), n);
194 Если (BOOST_IOSTREAMS_COMPARE_TYPE_ID(link->component_type(), BOOST_CORE_TYPEID(T)))
195   Возвращает static_cast<T*>(link->component_impl())
196 Иначе
197   Возвращает 0
```

<a id="sym-1677034"></a>

## boost::iostreams::detail::chain_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 204 · function

```
streambuf_type & boost::iostreams::detail::chain_base::front()
```

Границы Ctags · строки 204–204

```
204 Возвращает *list().front()
```

<a id="sym-1677035"></a>

## boost::iostreams::detail::chain_base::BOOST_IOSTREAMS_DEFINE_PUSH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 205 · prototype

```
boost::iostreams::detail::chain_base::BOOST_IOSTREAMS_DEFINE_PUSH(push,mode,char_type,push_impl)
```

[Одноимённые определения макроса](macros.md#macro-98)

<a id="sym-1677036"></a>

## boost::iostreams::detail::chain_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 207 · function

```
bool boost::iostreams::detail::chain_base::empty() const
```

AST · строки 207–207

```
207 Возвращает list().empty()
```

<a id="sym-1677037"></a>

## boost::iostreams::detail::chain_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 208 · function

```
size_type boost::iostreams::detail::chain_base::size() const
```

AST · строки 208–208

```
208 Возвращает list().size()
```

<a id="sym-1677038"></a>

## boost::iostreams::detail::chain_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 209 · prototype

```
void boost::iostreams::detail::chain_base::reset()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677085)

<a id="sym-1677039"></a>

## boost::iostreams::detail::chain_base::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 215 · prototype

```
bool boost::iostreams::detail::chain_base::is_complete() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677086)

Комментарий исходника

```
Returns true if this chain is non-empty and its final link
is a source or sink, i.e., if it is ready to perform i/o.
```

<a id="sym-1677040"></a>

## boost::iostreams::detail::chain_base::auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 216 · prototype

```
bool boost::iostreams::detail::chain_base::auto_close() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677087)

<a id="sym-1677041"></a>

## boost::iostreams::detail::chain_base::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 217 · prototype

```
void boost::iostreams::detail::chain_base::set_auto_close(bool close)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677088)

<a id="sym-1677042"></a>

## boost::iostreams::detail::chain_base::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 218 · function

```
bool boost::iostreams::detail::chain_base::sync()
```

AST · строки 218–218

```
218 Возвращает front().BOOST_IOSTREAMS_PUBSYNC() != -1
```

<a id="sym-1677043"></a>

## boost::iostreams::detail::chain_base::strict_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 219 · prototype

```
bool boost::iostreams::detail::chain_base::strict_sync()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677089)

<a id="sym-1677044"></a>

## boost::iostreams::detail::chain_base::push_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 222 · function

```
void boost::iostreams::detail::chain_base::push_impl(const T & t,std::streamsize buffer_size=-1,std::streamsize pback_size=-1)
```

AST · строки 222–272

```
225 Операция — typedef typename iostreams::category_of<T>::type category;
226 Операция — typedef typename unwrap_ios<T>::type component_type;
227 Операция — typedef stream_buffer< component_type, BOOST_IOSTREAMS_CHAR_TRAITS(char_type), Alloc, Mode > streambuf_t;
232 Операция — typedef typename list_type::iterator iterator;
233 Вызывает BOOST_STATIC_ASSERT((is_convertible<category, Mode>::value))
234 Если (is_complete())
235   Вызывает boost::throw_exception(std::logic_error("chain complete"))
236 Объявляет — streambuf_type* prev = !empty() ? list().back() : 0;
237 Записывает в buffer_size значение buffer_size != -1 ? buffer_size : iostreams::optimal_buffer_size(t)
241 Записывает в pback_size значение pback_size != -1 ? pback_size : pimpl_->pback_size_
246 Ветка препроцессора — #if defined(BOOST_NO_CXX11_SMART_PTR)
248   Объявляет — std::auto_ptr<streambuf_t> buf(new streambuf_t(t, buffer_size, pback_size));
251   Ветка препроцессора — #else
253     Объявляет — std::unique_ptr<streambuf_t> buf(new streambuf_t(t, buffer_size, pback_size));
258 Вызывает list().push_back(buf.get())
259 Вызывает buf.release()
260 Если (is_device<component_type>::value)
261   Обновляет pimpl_->flags_ операцией |= с f_complete | f_open
262   Цикл — for ( iterator first = list().begin(), last = list().end(); first != last; ++first )
267     Вызывает (*first)->set_needs_close()
270 Если (prev)
270   Вызывает prev->set_next(list().back())
271 Вызывает notify()
```

<a id="sym-1677045"></a>

## boost::iostreams::detail::chain_base::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 274 · function

```
list_type & boost::iostreams::detail::chain_base::list()
```

Границы Ctags · строки 274–274

```
274 Возвращает pimpl_->links_
```

<a id="sym-1677046"></a>

## boost::iostreams::detail::chain_base::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 275 · function

```
const list_type & boost::iostreams::detail::chain_base::list() const
```

Границы Ctags · строки 275–275

```
275 Возвращает pimpl_->links_
```

<a id="sym-1677047"></a>

## boost::iostreams::detail::chain_base::register_client

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 276 · function

```
void boost::iostreams::detail::chain_base::register_client(client_type * client)
```

Выполняет присваивание pimpl_->client_ из client. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–276

```
276 Записывает в pimpl_->client_ значение client
```

<a id="sym-1677048"></a>

## boost::iostreams::detail::chain_base::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 277 · function

```
void boost::iostreams::detail::chain_base::notify()
```

AST · строки 277–277

```
277 Если (pimpl_->client_)
277   Вызывает pimpl_->client_->notify()
```

<a id="sym-1677049"></a>

## boost::iostreams::detail::chain_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 281 · function

```
void boost::iostreams::detail::chain_base::close(streambuf_type * b,BOOST_IOS::openmode m)
```

AST · строки 281–286

```
283 Если (m == BOOST_IOS::out && is_convertible<Mode, output>::value)
284   Вызывает b->BOOST_IOSTREAMS_PUBSYNC()
285 Вызывает b->close(m)
```

<a id="sym-1677050"></a>

## boost::iostreams::detail::chain_base::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 288 · function

```
void boost::iostreams::detail::chain_base::set_next(streambuf_type * b,streambuf_type * next)
```

Передаёт управление b->set_next с аргументами next. Сам вызов записан как отдельная инструкция.

AST · строки 288–289

```
289 Вызывает b->set_next(next)
```

<a id="sym-1677051"></a>

## boost::iostreams::detail::chain_base::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 291 · function

```
void boost::iostreams::detail::chain_base::set_auto_close(streambuf_type * b,bool close)
```

Передаёт управление b->set_auto_close с аргументами close. Сам вызов записан как отдельная инструкция.

AST · строки 291–292

```
292 Вызывает b->set_auto_close(close)
```

<a id="sym-1677052"></a>

## boost::iostreams::detail::chain_base::closer::closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 297 · function

```
boost::iostreams::detail::chain_base::closer::closer(BOOST_IOS::openmode m)
```

AST · строки 297–297

```
297 Инициализирует — : mode_(m)
297 Пустое тело функции.
```

<a id="sym-1677053"></a>

## boost::iostreams::detail::chain_base::closer::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 298 · function

```
void boost::iostreams::detail::chain_base::closer::operator () (streambuf_type * b)
```

Передаёт управление close с аргументами b, mode_. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает close(b, mode_)
```

<a id="sym-1677054"></a>

## boost::iostreams::detail::chain_base::chain_impl::chain_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 313 · function

```
boost::iostreams::detail::chain_base::chain_impl::chain_impl()
```

AST · строки 313–318

```
314 Инициализирует — : client_(0), device_buffer_size_(default_device_buffer_size), filter_buffer_size_(default_filter_buffer_size), pback_size_(default_pback_buffer_size), flags_(f_auto_close)
318 Пустое тело функции.
```

<a id="sym-1677055"></a>

## boost::iostreams::detail::chain_base::chain_impl::~chain_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 319 · function

```
boost::iostreams::detail::chain_base::chain_impl::~chain_impl()
```

AST · строки 319–323

```
321 Защищённый блок — try
321   Вызывает close()
321   Обработчик исключения — catch (...)
322 Защищённый блок — try
322   Вызывает reset()
322   Обработчик исключения — catch (...)
```

<a id="sym-1677056"></a>

## boost::iostreams::detail::chain_base::chain_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 324 · function

```
void boost::iostreams::detail::chain_base::chain_impl::close()
```

AST · строки 324–353

```
326 Если ((flags_ & f_open) != 0)
327   Обновляет flags_ операцией &= с ~f_open
328   Объявляет — stream_buffer< basic_null_device<Ch, Mode> > null;
329   Если ((flags_ & f_complete) == 0)
330     Вызывает null.open(basic_null_device<Ch, Mode>())
331     Вызывает set_next(links_.back(), &null)
333   Вызывает links_.front()->BOOST_IOSTREAMS_PUBSYNC()
334   Защищённый блок — try
335     Вызывает boost::iostreams::detail::execute_foreach( links_.rbegin(), links_.rend(), closer(BOOST_IOS::in) )
339     Обработчик исключения — catch (...)
340       Защищённый блок — try
341         Вызывает boost::iostreams::detail::execute_foreach( links_.begin(), links_.end(), closer(BOOST_IOS::out) )
345         Обработчик исключения — catch (...)
346       Выбрасывает исключение — throw;
348   Вызывает boost::iostreams::detail::execute_foreach( links_.begin(), links_.end(), closer(BOOST_IOS::out) )
```

<a id="sym-1677057"></a>

## boost::iostreams::detail::chain_base::chain_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 354 · function

```
void boost::iostreams::detail::chain_base::chain_impl::reset()
```

AST · строки 354–374

```
356 Операция — typedef typename list_type::iterator iterator;
357 Цикл — for ( iterator first = links_.begin(), last = links_.end(); first != last; ++first )
362   Если ( (flags_ & f_complete) == 0 || (flags_ & f_auto_close) == 0 )
365     Вызывает set_auto_close(*first, false)
367   Объявляет — streambuf_type* buf = 0;
368   Вызывает std::swap(buf, *first)
369   Операция — delete buf
371 Вызывает links_.clear()
372 Обновляет flags_ операцией &= с ~f_complete
373 Обновляет flags_ операцией &= с ~f_open
```

<a id="sym-1677058"></a>

## boost::iostreams::detail::chain_client::chain_client

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 454 · function

```
boost::iostreams::detail::chain_client::chain_client(chain_type * chn=0)
```

AST · строки 454–454

```
454 Инициализирует — : chain_(chn )
454 Пустое тело функции.
```

<a id="sym-1677059"></a>

## boost::iostreams::detail::chain_client::chain_client

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 455 · function

```
boost::iostreams::detail::chain_client::chain_client(chain_client * client)
```

AST · строки 455–455

```
455 Инициализирует — : chain_(client->chain_)
455 Пустое тело функции.
```

<a id="sym-1677060"></a>

## boost::iostreams::detail::chain_client::~chain_client

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 456 · function

```
boost::iostreams::detail::chain_client::~chain_client()
```

AST · строки 456–456

```
456 Пустое тело функции.
```

<a id="sym-1677061"></a>

## boost::iostreams::detail::chain_client::component_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 458 · function

```
const boost::core::typeinfo & boost::iostreams::detail::chain_client::component_type(int n) const
```

Возвращает результат chain_->component_type с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 458–459

```
459 Возвращает chain_->component_type(n)
```

<a id="sym-1677062"></a>

## boost::iostreams::detail::chain_client::component_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 463 · function

```
const boost::core::typeinfo & boost::iostreams::detail::chain_client::component_type() const
```

Границы Ctags с фрагментами · строки 463–464

```
464 Возвращает chain_->BOOST_NESTED_TEMPLATE
464 Вызывает component_type<N>()
```

<a id="sym-1677063"></a>

## boost::iostreams::detail::chain_client::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 467 · function

```
T * boost::iostreams::detail::chain_client::component(int n) const
```

AST с фрагментами · строки 467–468

```
468 Возвращает chain_->BOOST_NESTED_TEMPLATE component<T>(n)
```

<a id="sym-1677064"></a>

## boost::iostreams::detail::chain_client::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 472 · function

```
T * boost::iostreams::detail::chain_client::component() const
```

AST с фрагментами · строки 472–473

```
473 Возвращает chain_->BOOST_NESTED_TEMPLATE
473 Вызывает component<N, T>()
```

<a id="sym-1677065"></a>

## boost::iostreams::detail::chain_client::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 475 · function

```
bool boost::iostreams::detail::chain_client::is_complete() const
```

Возвращает результат chain_->is_complete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает chain_->is_complete()
```

<a id="sym-1677066"></a>

## boost::iostreams::detail::chain_client::auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 476 · function

```
bool boost::iostreams::detail::chain_client::auto_close() const
```

Возвращает результат chain_->auto_close без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–476

```
476 Возвращает chain_->auto_close()
```

<a id="sym-1677067"></a>

## boost::iostreams::detail::chain_client::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 477 · function

```
void boost::iostreams::detail::chain_client::set_auto_close(bool close)
```

Передаёт управление chain_->set_auto_close с аргументами close. Сам вызов записан как отдельная инструкция.

AST · строки 477–477

```
477 Вызывает chain_->set_auto_close(close)
```

<a id="sym-1677068"></a>

## boost::iostreams::detail::chain_client::strict_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 478 · function

```
bool boost::iostreams::detail::chain_client::strict_sync()
```

Возвращает результат chain_->strict_sync без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает chain_->strict_sync()
```

<a id="sym-1677069"></a>

## boost::iostreams::detail::chain_client::set_device_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 479 · function

```
void boost::iostreams::detail::chain_client::set_device_buffer_size(std::streamsize n)
```

Передаёт управление chain_->set_device_buffer_size с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 479–480

```
480 Вызывает chain_->set_device_buffer_size(n)
```

<a id="sym-1677070"></a>

## boost::iostreams::detail::chain_client::set_filter_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 481 · function

```
void boost::iostreams::detail::chain_client::set_filter_buffer_size(std::streamsize n)
```

Передаёт управление chain_->set_filter_buffer_size с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 481–482

```
482 Вызывает chain_->set_filter_buffer_size(n)
```

<a id="sym-1677071"></a>

## boost::iostreams::detail::chain_client::set_pback_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 483 · function

```
void boost::iostreams::detail::chain_client::set_pback_size(std::streamsize n)
```

Передаёт управление chain_->set_pback_size с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 483–483

```
483 Вызывает chain_->set_pback_size(n)
```

<a id="sym-1677072"></a>

## boost::iostreams::detail::chain_client::BOOST_IOSTREAMS_DEFINE_PUSH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 484 · function

```
boost::iostreams::detail::chain_client::BOOST_IOSTREAMS_DEFINE_PUSH(push,mode,char_type,push_impl)
```

Передаёт управление chain_->pop без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 484–485

```
485 Вызывает chain_->pop()
```

<a id="sym-1677073"></a>

## boost::iostreams::detail::chain_client::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 486 · function

```
bool boost::iostreams::detail::chain_client::empty() const
```

Возвращает результат chain_->empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–486

```
486 Возвращает chain_->empty()
```

<a id="sym-1677074"></a>

## boost::iostreams::detail::chain_client::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 487 · function

```
size_type boost::iostreams::detail::chain_client::size() const
```

Возвращает результат chain_->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает chain_->size()
```

<a id="sym-1677075"></a>

## boost::iostreams::detail::chain_client::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 488 · function

```
void boost::iostreams::detail::chain_client::reset()
```

Передаёт управление chain_->reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 488–488

```
488 Вызывает chain_->reset()
```

<a id="sym-1677076"></a>

## boost::iostreams::detail::chain_client::filters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 491 · function

```
chain_type boost::iostreams::detail::chain_client::filters()
```

AST · строки 491–491

```
491 Возвращает *chain_
```

<a id="sym-1677077"></a>

## boost::iostreams::detail::chain_client::filters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 492 · function

```
chain_type boost::iostreams::detail::chain_client::filters() const
```

AST · строки 492–492

```
492 Возвращает *chain_
```

<a id="sym-1677078"></a>

## boost::iostreams::detail::chain_client::push_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 495 · function

```
void boost::iostreams::detail::chain_client::push_impl(const T & t BOOST_IOSTREAMS_PUSH_PARAMS ())
```

AST с фрагментами · строки 495–496

```
496 Вызывает chain_->push(t BOOST_IOSTREAMS_PUSH_ARGS())
```

<a id="sym-1677079"></a>

## boost::iostreams::detail::chain_client::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 497 · function

```
chain_type & boost::iostreams::detail::chain_client::ref()
```

Границы Ctags · строки 497–497

```
497 Возвращает *chain_
```

<a id="sym-1677080"></a>

## boost::iostreams::detail::chain_client::set_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 498 · function

```
void boost::iostreams::detail::chain_client::set_chain(chain_type * c)
```

AST · строки 498–499

```
499 Записывает в chain_ значение c
499 Вызывает chain_->register_client(this)
```

<a id="sym-1677081"></a>

## boost::iostreams::detail::chain_client::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 507 · function

```
void boost::iostreams::detail::chain_client::notify()
```

AST · строки 507–507

```
507 Пустое тело функции.
```

<a id="sym-1677082"></a>

## boost::iostreams::detail::chain_base::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 515 · function

```
std::streamsize boost::iostreams::detail::chain_base::read(char_type * s,std::streamsize n)
```

AST · строки 515–517

```
517 Возвращает iostreams::read(*list().front(), s, n)
```

<a id="sym-1677083"></a>

## boost::iostreams::detail::chain_base::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 520 · function

```
std::streamsize boost::iostreams::detail::chain_base::write(const char_type * s,std::streamsize n)
```

AST · строки 520–522

```
522 Возвращает iostreams::write(*list().front(), s, n)
```

<a id="sym-1677084"></a>

## boost::iostreams::detail::chain_base::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 525 · function

```
std::streampos boost::iostreams::detail::chain_base::seek(stream_offset off,BOOST_IOS::seekdir way)
```

AST · строки 525–527

```
527 Возвращает iostreams::seek(*list().front(), off, way)
```

<a id="sym-1677085"></a>

## boost::iostreams::detail::chain_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 530 · function

```
void boost::iostreams::detail::chain_base::reset()
```

AST · строки 530–535

```
532 Объявляет — using namespace std;
533 Вызывает pimpl_->close()
534 Вызывает pimpl_->reset()
```

<a id="sym-1677086"></a>

## boost::iostreams::detail::chain_base::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 538 · function

```
bool boost::iostreams::detail::chain_base::is_complete() const
```

AST · строки 538–541

```
540 Возвращает (pimpl_->flags_ & f_complete) != 0
```

<a id="sym-1677087"></a>

## boost::iostreams::detail::chain_base::auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 544 · function

```
bool boost::iostreams::detail::chain_base::auto_close() const
```

AST · строки 544–547

```
546 Возвращает (pimpl_->flags_ & f_auto_close) != 0
```

<a id="sym-1677088"></a>

## boost::iostreams::detail::chain_base::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 550 · function

```
void boost::iostreams::detail::chain_base::set_auto_close(bool close)
```

AST · строки 550–555

```
552 Записывает в pimpl_->flags_ значение (pimpl_->flags_ & ~f_auto_close) | (close ? f_auto_close : 0)
```

<a id="sym-1677089"></a>

## boost::iostreams::detail::chain_base::strict_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 558 · function

```
bool boost::iostreams::detail::chain_base::strict_sync()
```

AST · строки 558–571

```
560 Операция — typedef typename list_type::iterator iterator;
561 Объявляет — bool result = true;
562 Цикл — for ( iterator first = list().begin(), last = list().end(); first != last; ++first )
567   Объявляет — bool s = (*first)->strict_sync();
568   Записывает в result значение result && s
570 Возвращает result
```

<a id="sym-1677090"></a>

## boost::iostreams::detail::chain_base::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/chain.hpp, строка 574 · function

```
void boost::iostreams::detail::chain_base::pop()
```

AST · строки 574–588

```
576 Вызывает BOOST_ASSERT(!empty())
577 Если (auto_close())
578   Вызывает pimpl_->close()
579 Объявляет — streambuf_type* buf = 0;
580 Вызывает std::swap(buf, list().back())
581 Вызывает buf->set_auto_close(false)
582 Вызывает buf->set_next(0)
583 Операция — delete buf
584 Вызывает list().pop_back()
585 Обновляет pimpl_->flags_ операцией &= с ~f_complete
586 Если (auto_close() || list().empty())
587   Обновляет pimpl_->flags_ операцией &= с ~f_open
```

<a id="sym-1677091"></a>

## boost::iostreams::char_traits::newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 51 · function

```
char boost::iostreams::char_traits::newline()
```

AST · строки 51–51

```
51 Возвращает '\n'
```

<a id="sym-1677092"></a>

## boost::iostreams::char_traits::good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 52 · function

```
int boost::iostreams::char_traits::good()
```

AST · строки 52–52

```
52 Возвращает '\n'
```

<a id="sym-1677093"></a>

## boost::iostreams::char_traits::would_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 53 · function

```
int boost::iostreams::char_traits::would_block()
```

AST · строки 53–53

```
53 Возвращает WOULD_BLOCK
```

<a id="sym-1677094"></a>

## boost::iostreams::char_traits::is_good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 54 · function

```
bool boost::iostreams::char_traits::is_good(int c)
```

AST · строки 54–54

```
54 Возвращает c != EOF && c != WOULD_BLOCK
```

<a id="sym-1677095"></a>

## boost::iostreams::char_traits::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 55 · function

```
bool boost::iostreams::char_traits::is_eof(int c)
```

Результат определяет оператор == для левого операнда c и правого операнда EOF.

AST · строки 55–55

```
55 Возвращает c == EOF
```

<a id="sym-1677096"></a>

## boost::iostreams::char_traits::would_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 56 · function

```
bool boost::iostreams::char_traits::would_block(int c)
```

Результат определяет оператор == для левого операнда c и правого операнда WOULD_BLOCK.

AST · строки 56–56

```
56 Возвращает c == WOULD_BLOCK
```

<a id="sym-1677097"></a>

## boost::iostreams::char_traits::newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 62 · function

```
wchar_t boost::iostreams::char_traits::newline()
```

AST · строки 62–62

```
62 Возвращает L'\n'
```

<a id="sym-1677098"></a>

## boost::iostreams::char_traits::good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 63 · function

```
std::wint_t boost::iostreams::char_traits::good()
```

AST · строки 63–63

```
63 Возвращает L'\n'
```

<a id="sym-1677099"></a>

## boost::iostreams::char_traits::would_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 64 · function

```
std::wint_t boost::iostreams::char_traits::would_block()
```

AST · строки 64–64

```
64 Возвращает WWOULD_BLOCK
```

<a id="sym-1677100"></a>

## boost::iostreams::char_traits::is_good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 65 · function

```
bool boost::iostreams::char_traits::is_good(std::wint_t c)
```

AST · строки 65–65

```
65 Возвращает c != WEOF && c != WWOULD_BLOCK
```

<a id="sym-1677101"></a>

## boost::iostreams::char_traits::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 66 · function

```
bool boost::iostreams::char_traits::is_eof(std::wint_t c)
```

Результат определяет оператор == для левого операнда c и правого операнда WEOF.

AST · строки 66–66

```
66 Возвращает c == WEOF
```

<a id="sym-1677102"></a>

## boost::iostreams::char_traits::would_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/char_traits.hpp, строка 67 · function

```
bool boost::iostreams::char_traits::would_block(std::wint_t c)
```

Результат определяет оператор == для левого операнда c и правого операнда WWOULD_BLOCK.

AST · строки 67–67

```
67 Возвращает c == WWOULD_BLOCK
```

<a id="sym-1677103"></a>

## boost::iostreams::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 42 · function

```
int_type_of<T>::type boost::iostreams::get_if(T & t)
```

AST · строки 42–46

```
44 Операция — typedef typename detail::dispatch<T, input, output>::type tag;
45 Возвращает detail::read_write_if_impl<tag>::get(t)
```

<a id="sym-1677104"></a>

## boost::iostreams::read_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 50 · function

```
std::streamsize boost::iostreams::read_if(T & t,typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 50–54

```
52 Операция — typedef typename detail::dispatch<T, input, output>::type tag;
53 Возвращает detail::read_write_if_impl<tag>::read(t, s, n)
```

<a id="sym-1677105"></a>

## boost::iostreams::put_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 57 · function

```
bool boost::iostreams::put_if(T & t,typename char_type_of<T>::type c)
```

AST · строки 57–61

```
59 Операция — typedef typename detail::dispatch<T, output, input>::type tag;
60 Возвращает detail::read_write_if_impl<tag>::put(t, c)
```

<a id="sym-1677106"></a>

## boost::iostreams::write_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 64 · function

```
std::streamsize boost::iostreams::write_if(T & t,const typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 64–69

```
67 Операция — typedef typename detail::dispatch<T, output, input>::type tag;
68 Возвращает detail::read_write_if_impl<tag>::write(t, s, n)
```

<a id="sym-1677107"></a>

## boost::iostreams::seek_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 73 · function

```
std::streampos boost::iostreams::seek_if(T & t,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 73–79

```
76 Объявляет — using namespace detail;
77 Операция — typedef typename dispatch<T, random_access, any_tag>::type tag;
78 Возвращает seek_if_impl<tag>::seek(t, off, way, which)
```

<a id="sym-1677108"></a>

## boost::iostreams::detail::read_write_if_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 88 · function

```
int_type_of<T>::type boost::iostreams::detail::read_write_if_impl::get(T & t)
```

Возвращает результат iostreams::get с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–89

```
89 Возвращает iostreams::get(t)
```

<a id="sym-1677109"></a>

## boost::iostreams::detail::read_write_if_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 93 · function

```
std::streamsize boost::iostreams::detail::read_write_if_impl::read(T & t,typename char_type_of<T>::type * s,std::streamsize n)
```

Возвращает результат iostreams::read с аргументами t, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–94

```
94 Возвращает iostreams::read(t, s, n)
```

<a id="sym-1677110"></a>

## boost::iostreams::detail::read_write_if_impl::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 97 · function

```
bool boost::iostreams::detail::read_write_if_impl::put(T &,typename char_type_of<T>::type)
```

AST с фрагментами · строки 97–99

```
98 Вызывает boost::throw_exception(cant_write())
99 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(false)
```

<a id="sym-1677111"></a>

## boost::iostreams::detail::read_write_if_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 103 · function

```
std::streamsize boost::iostreams::detail::read_write_if_impl::write(T &,const typename char_type_of<T>::type *,std::streamsize)
```

AST с фрагментами · строки 103–105

```
104 Вызывает boost::throw_exception(cant_write())
105 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(0)
```

<a id="sym-1677112"></a>

## boost::iostreams::detail::read_write_if_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 111 · function

```
int_type_of<T>::type boost::iostreams::detail::read_write_if_impl::get(T &)
```

AST с фрагментами · строки 111–113

```
112 Вызывает boost::throw_exception(cant_read())
113 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(0)
```

<a id="sym-1677113"></a>

## boost::iostreams::detail::read_write_if_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 117 · function

```
std::streamsize boost::iostreams::detail::read_write_if_impl::read(T &,typename char_type_of<T>::type *,std::streamsize)
```

AST с фрагментами · строки 117–119

```
118 Вызывает boost::throw_exception(cant_read())
119 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(0)
```

<a id="sym-1677114"></a>

## boost::iostreams::detail::read_write_if_impl::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 122 · function

```
bool boost::iostreams::detail::read_write_if_impl::put(T & t,typename char_type_of<T>::type c)
```

Возвращает результат iostreams::put с аргументами t, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–123

```
123 Возвращает iostreams::put(t, c)
```

<a id="sym-1677115"></a>

## boost::iostreams::detail::read_write_if_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 127 · function

```
std::streamsize boost::iostreams::detail::read_write_if_impl::write(T & t,const typename char_type_of<T>::type * s,std::streamsize n)
```

Возвращает результат iostreams::write с аргументами t, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–129

```
129 Возвращает iostreams::write(t, s, n)
```

<a id="sym-1677116"></a>

## boost::iostreams::detail::seek_if_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 138 · function

```
std::streampos boost::iostreams::detail::seek_if_impl::seek(T & t,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

Возвращает результат iostreams::seek с аргументами t, off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–140

```
140 Возвращает iostreams::seek(t, off, way, which)
```

<a id="sym-1677117"></a>

## boost::iostreams::detail::seek_if_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/checked_operations.hpp, строка 147 · function

```
std::streampos boost::iostreams::detail::seek_if_impl::seek(T &,stream_offset,BOOST_IOS::seekdir,BOOST_IOS::openmode)
```

AST с фрагментами · строки 147–149

```
148 Вызывает boost::throw_exception(cant_seek())
149 Объявляет — BOOST_IOSTREAMS_UNREACHABLE_RETURN(std::streampos())
```

<a id="sym-1677118"></a>

## boost::iostreams::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 38 · prototype

```
void boost::iostreams::close(T & t)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677123)

<a id="sym-1677119"></a>

## boost::iostreams::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 41 · prototype

```
void boost::iostreams::close(T & t,BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677124)

<a id="sym-1677120"></a>

## boost::iostreams::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 44 · prototype

```
void boost::iostreams::close(T & t,Sink & snk,BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677125)

<a id="sym-1677121"></a>

## boost::iostreams::detail::close_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 49 · function

```
void boost::iostreams::detail::close_all(T & t)
```

AST · строки 49–60

```
51 Защищённый блок — try
52   Вызывает boost::iostreams::close(t, BOOST_IOS::in)
53   Обработчик исключения — catch (...)
54     Защищённый блок — try
55       Вызывает boost::iostreams::close(t, BOOST_IOS::out)
56       Обработчик исключения — catch (...)
57     Выбрасывает исключение — throw;
59 Вызывает boost::iostreams::close(t, BOOST_IOS::out)
```

<a id="sym-1677122"></a>

## boost::iostreams::detail::close_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 63 · function

```
void boost::iostreams::detail::close_all(T & t,Sink & snk)
```

AST · строки 63–74

```
65 Защищённый блок — try
66   Вызывает boost::iostreams::close(t, snk, BOOST_IOS::in)
67   Обработчик исключения — catch (...)
68     Защищённый блок — try
69       Вызывает boost::iostreams::close(t, snk, BOOST_IOS::out)
70       Обработчик исключения — catch (...)
71     Выбрасывает исключение — throw;
73 Вызывает boost::iostreams::close(t, snk, BOOST_IOS::out)
```

<a id="sym-1677123"></a>

## boost::iostreams::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 90 · function

```
void boost::iostreams::close(T & t)
```

Передаёт управление detail::close_all с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает detail::close_all(t)
```

<a id="sym-1677124"></a>

## boost::iostreams::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 93 · function

```
void boost::iostreams::close(T & t,BOOST_IOS::openmode which)
```

AST · строки 93–104

```
95 Ветка препроцессора — #ifdef BOOST_IOSTREAMS_STRICT
96   Вызывает BOOST_ASSERT(which == BOOST_IOS::in || which == BOOST_IOS::out)
97   Ветка препроцессора — #else
98     Если (which == (BOOST_IOS::in | BOOST_IOS::out))
99       Вызывает detail::close_all(t)
100       Завершает вызов без значения
103 Вызывает detail::close_impl<T>::close(detail::unwrap(t), which)
```

<a id="sym-1677125"></a>

## boost::iostreams::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 107 · function

```
void boost::iostreams::close(T & t,Sink & snk,BOOST_IOS::openmode which)
```

AST · строки 107–118

```
109 Ветка препроцессора — #ifdef BOOST_IOSTREAMS_STRICT
110   Вызывает BOOST_ASSERT(which == BOOST_IOS::in || which == BOOST_IOS::out)
111   Ветка препроцессора — #else
112     Если (which == (BOOST_IOS::in | BOOST_IOS::out))
113       Вызывает detail::close_all(t, snk)
114       Завершает вызов без значения
117 Вызывает detail::close_impl<T>::close(detail::unwrap(t), snk, which)
```

<a id="sym-1677126"></a>

## boost::iostreams::detail::close_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 167 · function

```
void boost::iostreams::detail::close_impl::close(T & t,BOOST_IOS::openmode which)
```

AST · строки 167–171

```
169 Если (which == BOOST_IOS::out)
170   Вызывает iostreams::flush(t)
```

<a id="sym-1677127"></a>

## boost::iostreams::detail::close_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 174 · function

```
void boost::iostreams::detail::close_impl::close(T & t,Sink & snk,BOOST_IOS::openmode which)
```

AST · строки 174–180

```
176 Если (which == BOOST_IOS::out)
177   Объявляет — non_blocking_adapter<Sink> nb(snk);
178   Вызывает iostreams::flush(t, nb)
```

<a id="sym-1677128"></a>

## boost::iostreams::detail::close_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 186 · function

```
void boost::iostreams::detail::close_impl::close(T & t)
```

Передаёт управление t.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает t.close()
```

<a id="sym-1677129"></a>

## boost::iostreams::detail::close_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 191 · function

```
void boost::iostreams::detail::close_impl::close(T & t,BOOST_IOS::openmode which)
```

AST · строки 191–195

```
193 Если (which == BOOST_IOS::out)
194   Вызывает t.close()
```

<a id="sym-1677130"></a>

## boost::iostreams::detail::close_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 201 · function

```
void boost::iostreams::detail::close_impl::close(T & t,BOOST_IOS::openmode which)
```

AST · строки 201–208

```
203 Операция — typedef typename category_of<T>::type category;
204 Объявляет — const bool in = is_convertible<category, input>::value && !is_convertible<category, output>::value;
206 Если (in == (which == BOOST_IOS::in) && t.is_complete())
207   Вызывает t.pop()
```

<a id="sym-1677131"></a>

## boost::iostreams::detail::close_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 214 · function

```
void boost::iostreams::detail::close_impl::close(T & t,BOOST_IOS::openmode which)
```

AST · строки 214–221

```
216 Операция — typedef typename category_of<T>::type category;
217 Объявляет — const bool in = is_convertible<category, input>::value && !is_convertible<category, output>::value;
219 Если (in == (which == BOOST_IOS::in))
220   Вызывает t.close()
```

<a id="sym-1677132"></a>

## boost::iostreams::detail::close_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 223 · function

```
void boost::iostreams::detail::close_impl::close(T & t,Sink & snk,BOOST_IOS::openmode which)
```

AST · строки 223–232

```
225 Операция — typedef typename category_of<T>::type category;
226 Объявляет — const bool in = is_convertible<category, input>::value && !is_convertible<category, output>::value;
228 Если (in == (which == BOOST_IOS::in))
229   Объявляет — non_blocking_adapter<Sink> nb(snk);
230   Вызывает t.close(nb)
```

<a id="sym-1677133"></a>

## boost::iostreams::detail::close_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 238 · function

```
void boost::iostreams::detail::close_impl::close(T & t,BOOST_IOS::openmode which)
```

Передаёт управление t.close с аргументами which. Сам вызов записан как отдельная инструкция.

AST · строки 238–238

```
238 Вызывает t.close(which)
```

<a id="sym-1677134"></a>

## boost::iostreams::detail::close_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/close.hpp, строка 240 · function

```
void boost::iostreams::detail::close_impl::close(T & t,Sink & snk,BOOST_IOS::openmode which)
```

AST · строки 240–244

```
242 Объявляет — non_blocking_adapter<Sink> nb(snk);
243 Вызывает t.close(nb, which)
```

<a id="sym-1677135"></a>

## boost::iostreams::code_conversion_error::code_conversion_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 57 · function

```
boost::iostreams::code_conversion_error::code_conversion_error()
```

AST · строки 57–59

```
58 Инициализирует — : BOOST_IOSTREAMS_FAILURE("code conversion error")
59 Пустое тело функции.
```

<a id="sym-1677136"></a>

## boost::iostreams::detail::strncpy_if_same_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 73 · function

```
Ch * boost::iostreams::detail::strncpy_if_same_impl::copy(Ch * tgt,const Ch * src,std::streamsize n)
```

AST с фрагментами · строки 73–74

```
74 Возвращает BOOST_IOSTREAMS_CHAR_TRAITS(Ch)::copy(tgt, src, n)
```

<a id="sym-1677137"></a>

## boost::iostreams::detail::strncpy_if_same_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 80 · function

```
Tgt * boost::iostreams::detail::strncpy_if_same_impl::copy(Tgt * tgt,const Src *,std::streamsize)
```

AST · строки 80–80

```
80 Возвращает tgt
```

<a id="sym-1677138"></a>

## boost::iostreams::detail::strncpy_if_same

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 84 · function

```
Tgt * boost::iostreams::detail::strncpy_if_same(Tgt * tgt,const Src * src,std::streamsize n)
```

AST · строки 84–88

```
86 Операция — typedef strncpy_if_same_impl<is_same<Src, Tgt>::value> impl;
87 Возвращает impl::copy(tgt, src, n)
```

<a id="sym-1677139"></a>

## boost::iostreams::detail::conversion_buffer::conversion_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 102 · function

```
boost::iostreams::detail::conversion_buffer::conversion_buffer()
```

AST · строки 102–109

```
103 Инициализирует — : buffer< BOOST_DEDUCED_TYPENAME detail::codecvt_extern<Codecvt>::type, Alloc >(0)
108 Вызывает reset()
```

<a id="sym-1677140"></a>

## boost::iostreams::detail::conversion_buffer::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 110 · function

```
state_type & boost::iostreams::detail::conversion_buffer::state()
```

Границы Ctags · строки 110–110

```
110 Возвращает state_
```

<a id="sym-1677141"></a>

## boost::iostreams::detail::conversion_buffer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 111 · function

```
void boost::iostreams::detail::conversion_buffer::reset()
```

AST · строки 111–116

```
113 Если (this->size())
114   Вызывает this->set(0, 0)
115 Записывает в state_ значение state_type()
```

<a id="sym-1677142"></a>

## boost::iostreams::detail::code_converter_impl::code_converter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 147 · function

```
boost::iostreams::detail::code_converter_impl::code_converter_impl()
```

AST · строки 147–147

```
147 Инициализирует — : cvt_(), flags_(0)
147 Пустое тело функции.
```

<a id="sym-1677143"></a>

## boost::iostreams::detail::code_converter_impl::~code_converter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 149 · function

```
boost::iostreams::detail::code_converter_impl::~code_converter_impl()
```

AST · строки 149–154

```
151 Защищённый блок — try
152   Если (flags_ & f_open)
152     Вызывает close()
153   Обработчик исключения — catch (...)
```

<a id="sym-1677144"></a>

## boost::iostreams::detail::code_converter_impl::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 157 · function

```
void boost::iostreams::detail::code_converter_impl::open(const T & dev,std::streamsize buffer_size)
```

AST · строки 157–175

```
159 Если (flags_ & f_open)
160   Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("already open"))
161 Если (buffer_size == -1)
162   Записывает в buffer_size значение default_filter_buffer_size
163 Объявляет — std::streamsize max_length = cvt_.get().max_length();
164 Записывает в buffer_size значение (std::max)(buffer_size, 2 * max_length)
165 Если (can_read::value)
166   Вызывает buf_.first().resize(buffer_size)
167   Вызывает buf_.first().set(0, 0)
169 Если (can_write::value && !is_double::value)
170   Вызывает buf_.second().resize(buffer_size)
171   Вызывает buf_.second().set(0, 0)
173 Вызывает dev_.reset(concept_adapter<device_type>(dev))
174 Записывает в flags_ значение f_open
```

<a id="sym-1677145"></a>

## boost::iostreams::detail::code_converter_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 177 · function

```
void boost::iostreams::detail::code_converter_impl::close()
```

AST · строки 177–183

```
179 Вызывает detail::execute_all( detail::call_member_close(*this, BOOST_IOS::in), detail::call_member_close(*this, BOOST_IOS::out) )
```

<a id="sym-1677146"></a>

## boost::iostreams::detail::code_converter_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 185 · function

```
void boost::iostreams::detail::code_converter_impl::close(BOOST_IOS::openmode which)
```

AST · строки 185–201

```
187 Если (which == BOOST_IOS::in && (flags_ & f_input_closed) == 0)
188   Обновляет flags_ операцией |= с f_input_closed
189   Вызывает iostreams::close(dev(), BOOST_IOS::in)
191 Если (which == BOOST_IOS::out && (flags_ & f_output_closed) == 0)
192   Обновляет flags_ операцией |= с f_output_closed
193   Вызывает detail::execute_all( detail::flush_buffer(buf_.second(), dev(), can_write::value), detail::call_close(dev(), BOOST_IOS::out), detail::call_reset(dev_), detail::call_reset(buf_.first()), detail::call_reset(buf_.second()) )
```

<a id="sym-1677147"></a>

## boost::iostreams::detail::code_converter_impl::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 203 · function

```
bool boost::iostreams::detail::code_converter_impl::is_open() const
```

AST · строки 203–203

```
203 Возвращает (flags_ & f_open) != 0
```

<a id="sym-1677148"></a>

## boost::iostreams::detail::code_converter_impl::dev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 205 · function

```
device_type & boost::iostreams::detail::code_converter_impl::dev()
```

Границы Ctags · строки 205–205

```
205 Возвращает **dev_
```

<a id="sym-1677149"></a>

## boost::iostreams::code_converter_base::code_converter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 234 · function

```
boost::iostreams::code_converter_base::code_converter_base()
```

AST · строки 234–234

```
234 Инициализирует — : pimpl_(new impl_type)
234 Пустое тело функции.
```

<a id="sym-1677150"></a>

## boost::iostreams::code_converter::code_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 266 · function

```
boost::iostreams::code_converter::code_converter()
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1677151"></a>

## boost::iostreams::code_converter::BOOST_IOSTREAMS_FORWARD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 267 · function

```
boost::iostreams::code_converter::BOOST_IOSTREAMS_FORWARD(code_converter,open_impl,Device,BOOST_IOSTREAMS_CONVERTER_PARAMS,BOOST_IOSTREAMS_CONVERTER_ARGS)
```

Возвращает результат this->pimpl_->is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 267–273

```
273 Возвращает this->pimpl_->is_open()
```

<a id="sym-1677152"></a>

## boost::iostreams::code_converter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 274 · function

```
void boost::iostreams::code_converter::close(BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 274–275

```
275 Вызывает impl().close(which)
```

<a id="sym-1677153"></a>

## boost::iostreams::code_converter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 279 · prototype

```
std::streamsize boost::iostreams::code_converter::read(char_type *,std::streamsize)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677164)

<a id="sym-1677154"></a>

## boost::iostreams::code_converter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 280 · prototype

```
std::streamsize boost::iostreams::code_converter::write(const char_type *,std::streamsize)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677165)

<a id="sym-1677155"></a>

## boost::iostreams::code_converter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 281 · function

```
void boost::iostreams::code_converter::imbue(const std::locale & loc)
```

AST · строки 281–281

```
281 Вызывает impl().cvt_.imbue(loc)
```

<a id="sym-1677156"></a>

## boost::iostreams::code_converter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 285 · function

```
Device & boost::iostreams::code_converter::operator *()
```

Границы Ctags · строки 285–285

```
285 Возвращает detail::unwrap_direct(dev())
```

<a id="sym-1677157"></a>

## boost::iostreams::code_converter::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 286 · function

```
Device * boost::iostreams::code_converter::operator ->()
```

AST · строки 286–286

```
286 Возвращает &detail::unwrap_direct(dev())
```

<a id="sym-1677158"></a>

## boost::iostreams::code_converter::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 289 · function

```
void boost::iostreams::code_converter::open_impl(const T & t BOOST_IOSTREAMS_CONVERTER_PARAMS ())
```

AST с фрагментами · строки 289–292

```
291 Вызывает impl().open(t BOOST_IOSTREAMS_CONVERTER_ARGS())
```

<a id="sym-1677159"></a>

## boost::iostreams::code_converter::cvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 294 · function

```
const codecvt_type & boost::iostreams::code_converter::cvt()
```

Границы Ctags · строки 294–294

```
294 Возвращает impl().cvt_.get()
```

<a id="sym-1677160"></a>

## boost::iostreams::code_converter::dev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 295 · function

```
device_type & boost::iostreams::code_converter::dev()
```

Границы Ctags · строки 295–295

```
295 Возвращает impl().dev()
```

<a id="sym-1677161"></a>

## boost::iostreams::code_converter::in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 296 · function

```
buffer_type & boost::iostreams::code_converter::in()
```

Границы Ctags · строки 296–296

```
296 Возвращает impl().buf_.first()
```

<a id="sym-1677162"></a>

## boost::iostreams::code_converter::out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 297 · function

```
buffer_type & boost::iostreams::code_converter::out()
```

Границы Ctags · строки 297–297

```
297 Возвращает impl().buf_.second()
```

<a id="sym-1677163"></a>

## boost::iostreams::code_converter::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 298 · function

```
impl_type & boost::iostreams::code_converter::impl()
```

Границы Ctags · строки 298–298

```
298 Возвращает *this->pimpl_
```

<a id="sym-1677164"></a>

## boost::iostreams::code_converter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 306 · function

```
std::streamsize boost::iostreams::code_converter::read(char_type * s,std::streamsize n)
```

AST · строки 306–357

```
309 Объявляет — const extern_type* next;
310 Объявляет — intern_type* nint;
311 Объявляет — std::streamsize total = 0;
312 Объявляет — int status = iostreams::char_traits<char>::good();
313 Объявляет — bool partial = false;
314 Объявляет — buffer_type& buf = in();
316 Тело цикла — do
319   Если (buf.ptr() == buf.eptr() || partial)
320     Записывает в status значение buf.fill(dev())
321     Если (buf.ptr() == buf.eptr())
322       Выходит из ближайшего цикла или switch — break;
323     Записывает в partial значение false
327   Объявляет — std::codecvt_base::result result = cvt().in( buf.state(), buf.ptr(), buf.eptr(), next, s + total, s + n, nint );
331   Обновляет buf.ptr() операцией += с next - buf.ptr()
332   Записывает в total значение static_cast<std::streamsize>(nint - s)
334   Выбор ветви — switch (result)
335     Ветка std::codecvt_base::partial
336       Записывает в partial значение true
337       Выходит из ближайшего цикла или switch — break;
338     Ветка std::codecvt_base::ok
339       Выходит из ближайшего цикла или switch — break;
340     Ветка std::codecvt_base::noconv
342       Объявляет — std::streamsize amt = std::min<std::streamsize>(next - buf.ptr(), n - total);
344       Вызывает detail::strncpy_if_same(s + total, buf.ptr(), amt)
345       Обновляет total операцией += с amt
347       Выходит из ближайшего цикла или switch — break;
348     Ветка std::codecvt_base::error
349     Ветка default
350       Записывает в buf.state() значение state_type()
351       Вызывает boost::throw_exception(code_conversion_error())
316 Условие продолжения — (total < n && status != EOF && status != WOULD_BLOCK)
356 Возвращает total == 0 && status == EOF ? -1 : total
```

<a id="sym-1677165"></a>

## boost::iostreams::code_converter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/code_converter.hpp, строка 360 · function

```
std::streamsize boost::iostreams::code_converter::write(const char_type * s,std::streamsize n)
```

AST · строки 360–409

```
363 Объявляет — buffer_type& buf = out();
364 Объявляет — extern_type* next;
365 Объявляет — const intern_type* nint;
366 Объявляет — std::streamsize total = 0;
367 Объявляет — bool partial = false;
369 Цикл с условием — while (total < n)
372   Если (buf.eptr() == buf.end() || partial)
373     Если (!buf.flush(dev()))
374       Выходит из ближайшего цикла или switch — break;
375     Записывает в partial значение false
379   Объявляет — std::codecvt_base::result result = cvt().out( buf.state(), s + total, s + n, nint, buf.eptr(), buf.end(), next );
383   Объявляет — int progress = (int) (next - buf.eptr());
384   Обновляет buf.eptr() операцией += с progress
386   Выбор ветви — switch (result)
387     Ветка std::codecvt_base::partial
388       Записывает в partial значение true
389       Операция — BOOST_FALLTHROUGH
390     Ветка std::codecvt_base::ok
391       Записывает в total значение static_cast<std::streamsize>(nint - s)
392       Выходит из ближайшего цикла или switch — break;
393     Ветка std::codecvt_base::noconv
395       Объявляет — std::streamsize amt = std::min<std::streamsize>( nint - total - s, buf.end() - buf.eptr() );
398       Вызывает detail::strncpy_if_same(buf.eptr(), s + total, amt)
399       Обновляет total операцией += с amt
401       Выходит из ближайшего цикла или switch — break;
402     Ветка std::codecvt_base::error
403     Ветка default
404       Записывает в buf.state() значение state_type()
405       Вызывает boost::throw_exception(code_conversion_error())
408 Возвращает total
```

<a id="sym-1677166"></a>

## boost::iostreams::detail::combined_device::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 60 · prototype

```
boost::iostreams::detail::combined_device::BOOST_STATIC_ASSERT(is_device<Source>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1677167"></a>

## boost::iostreams::detail::combined_device::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 61 · prototype

```
boost::iostreams::detail::combined_device::BOOST_STATIC_ASSERT(is_device<Sink>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1677168"></a>

## boost::iostreams::detail::combined_device::combined_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 65 · prototype

```
boost::iostreams::detail::combined_device::combined_device(const Source & src,const Sink & snk)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677182)

<a id="sym-1677169"></a>

## boost::iostreams::detail::combined_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 66 · prototype

```
std::streamsize boost::iostreams::detail::combined_device::read(char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677183)

<a id="sym-1677170"></a>

## boost::iostreams::detail::combined_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 67 · prototype

```
std::streamsize boost::iostreams::detail::combined_device::write(const char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677184)

<a id="sym-1677171"></a>

## boost::iostreams::detail::combined_device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 68 · prototype

```
void boost::iostreams::detail::combined_device::close(BOOST_IOS::openmode)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677185)

<a id="sym-1677172"></a>

## boost::iostreams::detail::combined_device::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 70 · prototype

```
void boost::iostreams::detail::combined_device::imbue(const std::locale & loc)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677186)

<a id="sym-1677173"></a>

## boost::iostreams::detail::combined_filter::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 99 · prototype

```
boost::iostreams::detail::combined_filter::BOOST_STATIC_ASSERT(is_filter<InputFilter>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1677174"></a>

## boost::iostreams::detail::combined_filter::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 100 · prototype

```
boost::iostreams::detail::combined_filter::BOOST_STATIC_ASSERT(is_filter<OutputFilter>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1677175"></a>

## boost::iostreams::detail::combined_filter::combined_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 104 · prototype

```
boost::iostreams::detail::combined_filter::combined_filter(const InputFilter & in,const OutputFilter & out)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677187)

<a id="sym-1677176"></a>

## boost::iostreams::detail::combined_filter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 107 · function

```
std::streamsize boost::iostreams::detail::combined_filter::read(Source & src,char_type * s,std::streamsize n)
```

Возвращает результат boost::iostreams::read с аргументами in_, src, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–108

```
108 Возвращает boost::iostreams::read(in_, src, s, n)
```

<a id="sym-1677177"></a>

## boost::iostreams::detail::combined_filter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 111 · function

```
std::streamsize boost::iostreams::detail::combined_filter::write(Sink & snk,const char_type * s,std::streamsize n)
```

Возвращает результат boost::iostreams::write с аргументами out_, snk, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–112

```
112 Возвращает boost::iostreams::write(out_, snk, s, n)
```

<a id="sym-1677178"></a>

## boost::iostreams::detail::combined_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 115 · function

```
void boost::iostreams::detail::combined_filter::close(Sink & snk,BOOST_IOS::openmode which)
```

AST · строки 115–131

```
117 Если (which == BOOST_IOS::in)
118   Если (is_convertible<in_category, dual_use>::value)
119     Вызывает iostreams::close(in_, snk, BOOST_IOS::in)
120   Иначе
121     Вызывает detail::close_all(in_, snk)
124 Если (which == BOOST_IOS::out)
125   Если (is_convertible<out_category, dual_use>::value)
126     Вызывает iostreams::close(out_, snk, BOOST_IOS::out)
127   Иначе
128     Вызывает detail::close_all(out_, snk)
```

<a id="sym-1677179"></a>

## boost::iostreams::detail::combined_filter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 133 · prototype

```
void boost::iostreams::detail::combined_filter::imbue(const std::locale & loc)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677188)

<a id="sym-1677180"></a>

## boost::iostreams::combination::combination

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 162 · function

```
boost::iostreams::combination::combination(const in_type & in,const out_type & out)
```

AST · строки 162–163

```
163 Инициализирует — : base_type(in, out)
163 Пустое тело функции.
```

<a id="sym-1677181"></a>

## boost::iostreams::combine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 190 · function

```
detail::combine_traits<In,Out>::type boost::iostreams::combine(const In & in,const Out & out)
```

AST · строки 190–194

```
192 Операция — typedef typename detail::combine_traits<In, Out>::type return_type;
193 Возвращает return_type(in, out)
```

<a id="sym-1677182"></a>

## boost::iostreams::detail::combined_device::combined_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 203 · function

```
boost::iostreams::detail::combined_device::combined_device(const Source & src,const Sink & snk)
```

AST · строки 203–205

```
205 Инициализирует — : src_(src), sink_(snk)
205 Пустое тело функции.
```

<a id="sym-1677183"></a>

## boost::iostreams::detail::combined_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 209 · function

```
std::streamsize boost::iostreams::detail::combined_device::read(char_type * s,std::streamsize n)
```

Возвращает результат iostreams::read с аргументами src_, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–210

```
210 Возвращает iostreams::read(src_, s, n)
```

<a id="sym-1677184"></a>

## boost::iostreams::detail::combined_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 214 · function

```
std::streamsize boost::iostreams::detail::combined_device::write(const char_type * s,std::streamsize n)
```

Возвращает результат iostreams::write с аргументами sink_, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–215

```
215 Возвращает iostreams::write(sink_, s, n)
```

<a id="sym-1677185"></a>

## boost::iostreams::detail::combined_device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 219 · function

```
void boost::iostreams::detail::combined_device::close(BOOST_IOS::openmode which)
```

AST · строки 219–225

```
221 Если (which == BOOST_IOS::in)
222   Вызывает detail::close_all(src_)
223 Если (which == BOOST_IOS::out)
224   Вызывает detail::close_all(sink_)
```

<a id="sym-1677186"></a>

## boost::iostreams::detail::combined_device::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 229 · function

```
void boost::iostreams::detail::combined_device::imbue(const std::locale & loc)
```

AST · строки 229–233

```
231 Вызывает iostreams::imbue(src_, loc)
232 Вызывает iostreams::imbue(sink_, loc)
```

<a id="sym-1677187"></a>

## boost::iostreams::detail::combined_filter::combined_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 239 · function

```
boost::iostreams::detail::combined_filter::combined_filter(const InputFilter & in,const OutputFilter & out)
```

AST · строки 239–241

```
240 Инициализирует — : in_(in), out_(out)
241 Пустое тело функции.
```

<a id="sym-1677188"></a>

## boost::iostreams::detail::combined_filter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/combine.hpp, строка 245 · function

```
void boost::iostreams::detail::combined_filter::imbue(const std::locale & loc)
```

AST · строки 245–250

```
248 Вызывает iostreams::imbue(in_, loc)
249 Вызывает iostreams::imbue(out_, loc)
```

<a id="sym-1677189"></a>

## boost::iostreams::detail::composite_device::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 77 · prototype

```
boost::iostreams::detail::composite_device::BOOST_STATIC_ASSERT(is_filter<Filter>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

Употребления имени в той же области · [строка 422](symbols-1678.md#sym-1677234) · [строка 454](symbols-1678.md#sym-1677235)

<a id="sym-1677190"></a>

## boost::iostreams::detail::composite_device::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 78 · prototype

```
boost::iostreams::detail::composite_device::BOOST_STATIC_ASSERT(is_device<Device>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

Употребления имени в той же области · [строка 422](symbols-1678.md#sym-1677234) · [строка 454](symbols-1678.md#sym-1677235)

<a id="sym-1677191"></a>

## boost::iostreams::detail::composite_device::composite_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 89 · prototype

```
boost::iostreams::detail::composite_device::composite_device(const Filter & flt,param_type dev)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677230)

<a id="sym-1677192"></a>

## boost::iostreams::detail::composite_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 90 · prototype

```
std::streamsize boost::iostreams::detail::composite_device::read(char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677231)

<a id="sym-1677193"></a>

## boost::iostreams::detail::composite_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 91 · prototype

```
std::streamsize boost::iostreams::detail::composite_device::write(const char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677232)

<a id="sym-1677194"></a>

## boost::iostreams::detail::composite_device::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 92 · prototype

```
std::streampos boost::iostreams::detail::composite_device::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677233)

<a id="sym-1677195"></a>

## boost::iostreams::detail::composite_device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 96 · prototype

```
void boost::iostreams::detail::composite_device::close()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677234)

<a id="sym-1677196"></a>

## boost::iostreams::detail::composite_device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 97 · prototype

```
void boost::iostreams::detail::composite_device::close(BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677235)

<a id="sym-1677197"></a>

## boost::iostreams::detail::composite_device::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 98 · prototype

```
bool boost::iostreams::detail::composite_device::flush()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677236)

<a id="sym-1677198"></a>

## boost::iostreams::detail::composite_device::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 99 · prototype

```
std::streamsize boost::iostreams::detail::composite_device::optimal_buffer_size() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677237)

<a id="sym-1677199"></a>

## boost::iostreams::detail::composite_device::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 102 · function

```
void boost::iostreams::detail::composite_device::imbue(const Locale & loc)
```

AST · строки 102–106

```
104 Вызывает iostreams::imbue(filter_, loc)
105 Вызывает iostreams::imbue(device_, loc)
```

<a id="sym-1677200"></a>

## boost::iostreams::detail::composite_device::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 108 · function

```
Filter & boost::iostreams::detail::composite_device::first()
```

Границы Ctags · строки 108–108

```
108 Возвращает filter_
```

<a id="sym-1677201"></a>

## boost::iostreams::detail::composite_device::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 109 · function

```
Device & boost::iostreams::detail::composite_device::second()
```

Границы Ctags · строки 109–109

```
109 Возвращает device_
```

<a id="sym-1677202"></a>

## boost::iostreams::detail::composite_filter::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 145 · prototype

```
boost::iostreams::detail::composite_filter::BOOST_STATIC_ASSERT(is_filter<Filter1>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

Употребления имени в той же области · [строка 188](symbols-1678.md#sym-1677208) · [строка 219](symbols-1678.md#sym-1677209)

<a id="sym-1677203"></a>

## boost::iostreams::detail::composite_filter::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 146 · prototype

```
boost::iostreams::detail::composite_filter::BOOST_STATIC_ASSERT(is_filter<Filter2>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

Употребления имени в той же области · [строка 188](symbols-1678.md#sym-1677208) · [строка 219](symbols-1678.md#sym-1677209)

<a id="sym-1677204"></a>

## boost::iostreams::detail::composite_filter::composite_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 158 · function

```
boost::iostreams::detail::composite_filter::composite_filter(const Filter1 & filter1,const Filter2 & filter2)
```

AST · строки 158–160

```
159 Инициализирует — : filter1_(filter1), filter2_(filter2)
160 Пустое тело функции.
```

<a id="sym-1677205"></a>

## boost::iostreams::detail::composite_filter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 163 · function

```
std::streamsize boost::iostreams::detail::composite_filter::read(Source & src,char_type * s,std::streamsize n)
```

AST · строки 163–167

```
165 Объявляет — composite_device<filter_ref, Source> cmp(boost::ref(filter2_), src);
166 Возвращает iostreams::read(filter1_, cmp, s, n)
```

<a id="sym-1677206"></a>

## boost::iostreams::detail::composite_filter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 170 · function

```
std::streamsize boost::iostreams::detail::composite_filter::write(Sink & snk,const char_type * s,std::streamsize n)
```

AST · строки 170–174

```
172 Объявляет — composite_device<filter_ref, Sink> cmp(boost::ref(filter2_), snk);
173 Возвращает iostreams::write(filter1_, cmp, s, n)
```

<a id="sym-1677207"></a>

## boost::iostreams::detail::composite_filter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 177 · function

```
std::streampos boost::iostreams::detail::composite_filter::seek(Device & dev,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 177–183

```
181 Объявляет — composite_device<filter_ref, Device> cmp(boost::ref(filter2_), dev);
182 Возвращает iostreams::seek(filter1_, cmp, off, way, which)
```

<a id="sym-1677208"></a>

## boost::iostreams::detail::composite_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 186 · function

```
void boost::iostreams::detail::composite_filter::close(Device & dev)
```

AST · строки 186–214

```
188 Вызывает BOOST_STATIC_ASSERT((!is_convertible<category, two_sequence>::value))
189 Вызывает BOOST_STATIC_ASSERT((!is_convertible<category, dual_use>::value))
192 Объявляет — composite_device<filter_ref, Device> cmp(boost::ref(filter2_), dev);
196 Если (!is_convertible<first_mode, dual_use>::value)
197   Вызывает detail::execute_all( detail::call_close(filter2_, dev, BOOST_IOS::in), detail::call_close(filter1_, cmp, BOOST_IOS::in), detail::call_close(filter1_, cmp, BOOST_IOS::out), detail::call_close(filter2_, dev, BOOST_IOS::out) )
203 Иначе
203   Если (is_convertible<second_mode, input>::value)
204     Вызывает detail::execute_all( detail::call_close(filter2_, dev, BOOST_IOS::in), detail::call_close(filter1_, cmp, BOOST_IOS::in) )
208   Иначе
209     Вызывает detail::execute_all( detail::call_close(filter1_, cmp, BOOST_IOS::out), detail::call_close(filter2_, dev, BOOST_IOS::out) )
```

<a id="sym-1677209"></a>

## boost::iostreams::detail::composite_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 217 · function

```
void boost::iostreams::detail::composite_filter::close(Device & dev,BOOST_IOS::openmode which)
```

AST · строки 217–248

```
219 Вызывает BOOST_STATIC_ASSERT( (is_convertible<category, two_sequence>::value) || (is_convertible<category, dual_use>::value) )
225 Объявляет — composite_device<filter_ref, Device> cmp(boost::ref(filter2_), dev);
228 Если ( which == BOOST_IOS::in && ( !is_convertible<first_mode, dual_use>::value || is_convertible<second_mode, input>::value ) )
232   Вызывает detail::execute_all( detail::call_close(filter2_, dev, BOOST_IOS::in), detail::call_close(filter1_, cmp, BOOST_IOS::in) )
239 Если ( which == BOOST_IOS::out && ( !is_convertible<first_mode, dual_use>::value || is_convertible<second_mode, output>::value ) )
243   Вызывает detail::execute_all( detail::call_close(filter1_, cmp, BOOST_IOS::out), detail::call_close(filter2_, dev, BOOST_IOS::out) )
```

<a id="sym-1677210"></a>

## boost::iostreams::detail::composite_filter::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 251 · function

```
bool boost::iostreams::detail::composite_filter::flush(Device & dev)
```

AST · строки 251–255

```
253 Объявляет — composite_device<Filter2, Device> cmp(filter2_, dev);
254 Возвращает iostreams::flush(filter1_, cmp)
```

<a id="sym-1677211"></a>

## boost::iostreams::detail::composite_filter::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 257 · function

```
std::streamsize boost::iostreams::detail::composite_filter::optimal_buffer_size() const
```

AST · строки 257–262

```
259 Объявляет — std::streamsize first = iostreams::optimal_buffer_size(filter1_);
260 Объявляет — std::streamsize second = iostreams::optimal_buffer_size(filter2_);
261 Возвращает first < second ? second : first
```

<a id="sym-1677212"></a>

## boost::iostreams::detail::composite_filter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 265 · function

```
void boost::iostreams::detail::composite_filter::imbue(const Locale & loc)
```

AST · строки 265–269

```
267 Вызывает iostreams::imbue(filter1_, loc)
268 Вызывает iostreams::imbue(filter2_, loc)
```

<a id="sym-1677213"></a>

## boost::iostreams::detail::composite_filter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 271 · function

```
Filter1 & boost::iostreams::detail::composite_filter::first()
```

Границы Ctags · строки 271–271

```
271 Возвращает filter1_
```

<a id="sym-1677214"></a>

## boost::iostreams::detail::composite_filter::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 272 · function

```
Filter2 & boost::iostreams::detail::composite_filter::second()
```

Границы Ctags · строки 272–272

```
272 Возвращает filter2_
```

<a id="sym-1677215"></a>

## boost::iostreams::composite::composite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 293 · function

```
boost::iostreams::composite::composite(const Filter & flt,param_type dev)
```

AST · строки 293–295

```
294 Инициализирует — : base(flt, dev)
295 Пустое тело функции.
```

<a id="sym-1677216"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 308 · function

```
composite<Filter,FilterOrDevice> boost::iostreams::compose(const Filter & filter,const FilterOrDevice & fod BOOST_IOSTREAMS_DISABLE_IF_STREAM (FilterOrDevice))
```

AST · строки 308–310

```
310 Возвращает composite<Filter, FilterOrDevice>(filter, fod)
```

<a id="sym-1677217"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 314 · function

```
composite<Filter,std::basic_streambuf<Ch,Tr>> boost::iostreams::compose(const Filter & filter,std::basic_streambuf<Ch,Tr> & sb)
```

AST · строки 314–315

```
315 Возвращает composite< Filter, std::basic_streambuf<Ch, Tr> >(filter, sb)
```

<a id="sym-1677218"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 319 · function

```
composite<Filter,std::basic_istream<Ch,Tr>> boost::iostreams::compose(const Filter & filter,std::basic_istream<Ch,Tr> & is)
```

AST · строки 319–320

```
320 Возвращает composite< Filter, std::basic_istream<Ch, Tr> >(filter, is)
```

<a id="sym-1677219"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 324 · function

```
composite<Filter,std::basic_ostream<Ch,Tr>> boost::iostreams::compose(const Filter & filter,std::basic_ostream<Ch,Tr> & os)
```

AST · строки 324–325

```
325 Возвращает composite< Filter, std::basic_ostream<Ch, Tr> >(filter, os)
```

<a id="sym-1677220"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 329 · function

```
composite<Filter,std::basic_iostream<Ch,Tr>> boost::iostreams::compose(const Filter & filter,std::basic_iostream<Ch,Tr> & io)
```

AST · строки 329–330

```
330 Возвращает composite< Filter, std::basic_iostream<Ch, Tr> >(filter, io)
```

<a id="sym-1677221"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 336 · function

```
composite<Filter,FilterOrDevice> boost::iostreams::compose(const Filter & filter,const FilterOrDevice & fod BOOST_IOSTREAMS_DISABLE_IF_STREAM (FilterOrDevice))
```

AST · строки 336–338

```
338 Возвращает composite<Filter, FilterOrDevice>(filter, fod)
```

<a id="sym-1677222"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 342 · function

```
composite<Filter,std::streambuf> boost::iostreams::compose(const Filter & filter,std::streambuf & sb)
```

AST · строки 342–343

```
343 Возвращает composite<Filter, std::streambuf>(filter, sb)
```

<a id="sym-1677223"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 347 · function

```
composite<Filter,std::istream> boost::iostreams::compose(const Filter & filter,std::istream & is)
```

AST · строки 347–348

```
348 Возвращает composite<Filter, std::istream>(filter, is)
```

<a id="sym-1677224"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 352 · function

```
composite<Filter,std::ostream> boost::iostreams::compose(const Filter & filter,std::ostream & os)
```

AST · строки 352–353

```
353 Возвращает composite<Filter, std::ostream>(filter, os)
```

<a id="sym-1677225"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 357 · function

```
composite<Filter,std::iostream> boost::iostreams::compose(const Filter & filter,std::iostream & io)
```

AST · строки 357–358

```
358 Возвращает composite<Filter, std::iostream>(filter, io)
```

<a id="sym-1677226"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 365 · function

```
composite<Filter,Stream> boost::iostreams::compose(const Filter & flt,const Stream & strm,mpl::true_)
```

AST · строки 365–368

```
367 Возвращает composite<Filter, Stream>(flt, const_cast<Stream&>(strm))
```

<a id="sym-1677227"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 372 · function

```
composite<Filter,FilterOrDevice> boost::iostreams::compose(const Filter & flt,const FilterOrDevice & fod,mpl::false_)
```

AST · строки 372–373

```
373 Возвращает composite<Filter, FilterOrDevice>(flt, fod)
```

<a id="sym-1677228"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 377 · function

```
composite<Filter,FilterOrDevice> boost::iostreams::compose(const Filter & flt,const FilterOrDevice & fod BOOST_IOSTREAMS_DISABLE_IF_STREAM (T))
```

AST · строки 377–379

```
379 Возвращает compose(flt, fod, is_std_io<FilterOrDevice>())
```

<a id="sym-1677229"></a>

## boost::iostreams::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 386 · function

```
composite<Filter,FilterOrDevice> boost::iostreams::compose(const Filter & filter,FilterOrDevice & fod)
```

AST · строки 386–387

```
387 Возвращает composite<Filter, FilterOrDevice>(filter, fod)
```

<a id="sym-1677230"></a>

## boost::iostreams::detail::composite_device::composite_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 399 · function

```
boost::iostreams::detail::composite_device::composite_device(const Filter & flt,param_type dev)
```

AST · строки 399–402

```
401 Инициализирует — : filter_(flt), device_(dev)
402 Пустое тело функции.
```

<a id="sym-1677231"></a>

## boost::iostreams::detail::composite_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 405 · function

```
std::streamsize boost::iostreams::detail::composite_device::read(char_type * s,std::streamsize n)
```

Возвращает результат iostreams::read с аргументами filter_, device_, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–407

```
407 Возвращает iostreams::read(filter_, device_, s, n)
```

<a id="sym-1677232"></a>

## boost::iostreams::detail::composite_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 410 · function

```
std::streamsize boost::iostreams::detail::composite_device::write(const char_type * s,std::streamsize n)
```

Возвращает результат iostreams::write с аргументами filter_, device_, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–412

```
412 Возвращает iostreams::write(filter_, device_, s, n)
```

<a id="sym-1677233"></a>

## boost::iostreams::detail::composite_device::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 415 · function

```
std::streampos boost::iostreams::detail::composite_device::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

Возвращает результат iostreams::seek с аргументами filter_, device_, off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–417

```
417 Возвращает iostreams::seek(filter_, device_, off, way, which)
```

<a id="sym-1677234"></a>

## boost::iostreams::detail::composite_device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 420 · function

```
void boost::iostreams::detail::composite_device::close()
```

AST · строки 420–449

```
422 Вызывает BOOST_STATIC_ASSERT((!is_convertible<Mode, two_sequence>::value))
423 Вызывает BOOST_STATIC_ASSERT( !(is_convertible<filter_mode, dual_use>::value) || !(is_convertible<device_mode, input>::value) || !(is_convertible<device_mode, output>::value) )
431 Если (!is_convertible<filter_mode, dual_use>::value)
432   Вызывает detail::execute_all( detail::call_close(device_, BOOST_IOS::in), detail::call_close(filter_, device_, BOOST_IOS::in), detail::call_close(filter_, device_, BOOST_IOS::out), detail::call_close(device_, BOOST_IOS::out) )
438 Иначе
438   Если (is_convertible<device_mode, input>::value)
439     Вызывает detail::execute_all( detail::call_close(device_, BOOST_IOS::in), detail::call_close(filter_, device_, BOOST_IOS::in) )
443   Иначе
444     Вызывает detail::execute_all( detail::call_close(filter_, device_, BOOST_IOS::out), detail::call_close(device_, BOOST_IOS::out) )
```

<a id="sym-1677235"></a>

## boost::iostreams::detail::composite_device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 452 · function

```
void boost::iostreams::detail::composite_device::close(BOOST_IOS::openmode which)
```

AST · строки 452–472

```
454 Вызывает BOOST_STATIC_ASSERT((is_convertible<Mode, two_sequence>::value))
455 Вызывает BOOST_STATIC_ASSERT(!(is_convertible<filter_mode, dual_use>::value))
458 Если (which == BOOST_IOS::in)
459   Вызывает detail::execute_all( detail::call_close(device_, BOOST_IOS::in), detail::call_close(filter_, device_, BOOST_IOS::in) )
466 Если (which == BOOST_IOS::out)
467   Вызывает detail::execute_all( detail::call_close(filter_, device_, BOOST_IOS::out), detail::call_close(device_, BOOST_IOS::out) )
```

<a id="sym-1677236"></a>

## boost::iostreams::detail::composite_device::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 475 · function

```
bool boost::iostreams::detail::composite_device::flush()
```

AST · строки 475–480

```
477 Объявляет — bool r1 = iostreams::flush(filter_, device_);
478 Объявляет — bool r2 = iostreams::flush(device_);
479 Возвращает r1 && r2
```

<a id="sym-1677237"></a>

## boost::iostreams::detail::composite_device::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/compose.hpp, строка 484 · function

```
std::streamsize boost::iostreams::detail::composite_device::optimal_buffer_size() const
```

Возвращает результат iostreams::optimal_buffer_size с аргументами device_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–485

```
485 Возвращает iostreams::optimal_buffer_size(device_)
```

<a id="sym-1677238"></a>

## boost::iostreams::device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/concepts.hpp, строка 38 · function

```
void boost::iostreams::device::close()
```

AST · строки 38–42

```
40 Объявляет — using namespace detail;
41 Вызывает BOOST_STATIC_ASSERT((!is_convertible<Mode, two_sequence>::value))
```

<a id="sym-1677239"></a>

## boost::iostreams::device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/concepts.hpp, строка 44 · function

```
void boost::iostreams::device::close(BOOST_IOS::openmode)
```

AST · строки 44–48

```
46 Объявляет — using namespace detail;
47 Вызывает BOOST_STATIC_ASSERT((is_convertible<Mode, two_sequence>::value))
```

<a id="sym-1677240"></a>

## boost::iostreams::device::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/concepts.hpp, строка 51 · function

```
void boost::iostreams::device::imbue(const Locale &)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1677241"></a>

## boost::iostreams::filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/concepts.hpp, строка 75 · function

```
void boost::iostreams::filter::close(Device &)
```

AST · строки 75–80

```
77 Объявляет — using namespace detail;
78 Вызывает BOOST_STATIC_ASSERT((!is_convertible<Mode, two_sequence>::value))
79 Вызывает BOOST_STATIC_ASSERT((!is_convertible<Mode, dual_use>::value))
```

<a id="sym-1677242"></a>

## boost::iostreams::filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/concepts.hpp, строка 83 · function

```
void boost::iostreams::filter::close(Device &,BOOST_IOS::openmode)
```

AST · строки 83–90

```
85 Объявляет — using namespace detail;
86 Вызывает BOOST_STATIC_ASSERT( (is_convertible<Mode, two_sequence>::value) || (is_convertible<Mode, dual_use>::value) )
```

<a id="sym-1677243"></a>

## boost::iostreams::filter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/concepts.hpp, строка 93 · function

```
void boost::iostreams::filter::imbue(const Locale &)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1677244"></a>

## boost::iostreams::detail::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 54 · function

```
std::streamsize boost::iostreams::detail::copy_impl(Source & src,Sink & snk,std::streamsize,mpl::true_,mpl::true_)
```

AST · строки 54–69

```
58 Объявляет — using namespace std;
59 Операция — typedef typename char_type_of<Source>::type char_type;
60 Операция — typedef std::pair<char_type*, char_type*> pair_type;
61 Объявляет — pair_type p1 = iostreams::input_sequence(src);
62 Объявляет — pair_type p2 = iostreams::output_sequence(snk);
63 Объявляет — std::streamsize total = static_cast<std::streamsize>( (std::min)(p1.second - p1.first, p2.second - p2.first) );
67 Вызывает std::copy(p1.first, p1.first + total, p2.first)
68 Возвращает total
```

<a id="sym-1677245"></a>

## boost::iostreams::detail::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 73 · function

```
std::streamsize boost::iostreams::detail::copy_impl(Source & src,Sink & snk,std::streamsize,mpl::true_,mpl::false_)
```

AST · строки 73–90

```
77 Объявляет — using namespace std;
78 Операция — typedef typename char_type_of<Source>::type char_type;
79 Операция — typedef std::pair<char_type*, char_type*> pair_type;
80 Объявляет — pair_type p = iostreams::input_sequence(src);
81 Объявляет — std::streamsize size, total;
82 Цикл — for ( total = 0, size = static_cast<std::streamsize>(p.second - p.first); total < size; )
85   Объявляет — std::streamsize amt = iostreams::write(snk, p.first + total, size - total);
87   Обновляет total операцией += с amt
89 Возвращает total
```

<a id="sym-1677246"></a>

## boost::iostreams::detail::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 94 · function

```
std::streamsize boost::iostreams::detail::copy_impl(Source & src,Sink & snk,std::streamsize buffer_size,mpl::false_,mpl::true_)
```

AST · строки 94–119

```
98 Операция — typedef typename char_type_of<Source>::type char_type;
99 Операция — typedef std::pair<char_type*, char_type*> pair_type;
100 Объявляет — detail::basic_buffer<char_type> buf(buffer_size);
101 Объявляет — pair_type p = snk.output_sequence();
102 Объявляет — std::streamsize total = 0;
103 Объявляет — std::ptrdiff_t capacity = p.second - p.first;
104 Цикл с условием — while (true)
105   Объявляет — std::streamsize amt = iostreams::read( src, buf.data(), buffer_size < capacity - total ? buffer_size : static_cast<std::streamsize>(capacity - total) );
113   Если (amt == -1)
114     Выходит из ближайшего цикла или switch — break;
115   Вызывает std::copy(buf.data(), buf.data() + amt, p.first + total)
116   Обновляет total операцией += с amt
118 Возвращает total
```

<a id="sym-1677247"></a>

## boost::iostreams::detail::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 123 · function

```
std::streamsize boost::iostreams::detail::copy_impl(Source & src,Sink & snk,std::streamsize buffer_size,mpl::false_,mpl::false_)
```

AST · строки 123–141

```
127 Операция — typedef typename char_type_of<Source>::type char_type;
128 Объявляет — detail::basic_buffer<char_type> buf(buffer_size);
129 Объявляет — non_blocking_adapter<Sink> nb(snk);
130 Объявляет — std::streamsize total = 0;
131 Объявляет — bool done = false;
132 Цикл с условием — while (!done)
133   Объявляет — std::streamsize amt;
134   Записывает в done значение (amt = iostreams::read(src, buf.data(), buffer_size)) == -1
135   Если (amt != -1)
136     Вызывает iostreams::write(nb, buf.data(), amt)
137     Обновляет total операцией += с amt
140 Возвращает total
```

<a id="sym-1677248"></a>

## boost::iostreams::detail::copy_operation::copy_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 153 · function

```
boost::iostreams::detail::copy_operation::copy_operation(Source & src,Sink & snk,std::streamsize buffer_size)
```

AST · строки 153–155

```
154 Инициализирует — : src_(src), snk_(snk), buffer_size_(buffer_size)
155 Пустое тело функции.
```

<a id="sym-1677249"></a>

## boost::iostreams::detail::copy_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 156 · function

```
std::streamsize boost::iostreams::detail::copy_operation::operator ()()
```

AST · строки 156–160

```
158 Возвращает copy_impl( src_, snk_, buffer_size_, is_direct<Source>(), is_direct<Sink>() )
```

<a id="sym-1677250"></a>

## boost::iostreams::detail::copy_operation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 162 · prototype

```
copy_operation & boost::iostreams::detail::copy_operation::operator =(const copy_operation &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677251"></a>

## boost::iostreams::detail::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 173 · function

```
std::streamsize boost::iostreams::detail::copy_impl(Source src,Sink snk,std::streamsize buffer_size)
```

AST · строки 173–184

```
175 Объявляет — using namespace std;
176 Операция — typedef typename char_type_of<Source>::type src_char;
177 Операция — typedef typename char_type_of<Sink>::type snk_char;
178 Вызывает BOOST_STATIC_ASSERT((is_same<src_char, snk_char>::value))
179 Возвращает detail::execute_all( copy_operation<Source, Sink>(src, snk, buffer_size), detail::call_close_all(src), detail::call_close_all(snk) )
```

<a id="sym-1677252"></a>

## boost::iostreams::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 194 · function

```
std::streamsize boost::iostreams::copy(const Source & src,const Sink & snk,std::streamsize buffer_size=default_device_buffer_size BOOST_IOSTREAMS_DISABLE_IF_STREAM (Source)BOOST_IOSTREAMS_DISABLE_IF_STREAM (Sink))
```

AST · строки 194–203

```
199 Операция — typedef typename char_type_of<Source>::type char_type;
200 Возвращает detail::copy_impl( detail::resolve<input, char_type>(src), detail::resolve<output, char_type>(snk), buffer_size )
```

<a id="sym-1677253"></a>

## boost::iostreams::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 209 · function

```
std::streamsize boost::iostreams::copy(Source & src,const Sink & snk,std::streamsize buffer_size=default_device_buffer_size BOOST_IOSTREAMS_ENABLE_IF_STREAM (Source)BOOST_IOSTREAMS_DISABLE_IF_STREAM (Sink))
```

AST · строки 209–218

```
214 Операция — typedef typename char_type_of<Source>::type char_type;
215 Возвращает detail::copy_impl( detail::wrap(src), detail::resolve<output, char_type>(snk), buffer_size )
```

<a id="sym-1677254"></a>

## boost::iostreams::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 224 · function

```
std::streamsize boost::iostreams::copy(const Source & src,Sink & snk,std::streamsize buffer_size=default_device_buffer_size BOOST_IOSTREAMS_DISABLE_IF_STREAM (Source)BOOST_IOSTREAMS_ENABLE_IF_STREAM (Sink))
```

AST · строки 224–232

```
229 Операция — typedef typename char_type_of<Source>::type char_type;
230 Возвращает detail::copy_impl( detail::resolve<input, char_type>(src), detail::wrap(snk), buffer_size )
```

<a id="sym-1677255"></a>

## boost::iostreams::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/copy.hpp, строка 238 · function

```
std::streamsize boost::iostreams::copy(Source & src,Sink & snk,std::streamsize buffer_size=default_device_buffer_size BOOST_IOSTREAMS_ENABLE_IF_STREAM (Source)BOOST_IOSTREAMS_ENABLE_IF_STREAM (Sink))
```

AST · строки 238–244

```
243 Возвращает detail::copy_impl(detail::wrap(src), detail::wrap(snk), buffer_size)
```

<a id="sym-1677256"></a>

## boost::iostreams::detail::absolute_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/absolute_path.hpp, строка 30 · function

```
std::string boost::iostreams::detail::absolute_path(const std::string & path)
```

AST · строки 30–42

```
32 Ветка препроцессора — #ifdef BOOST_IOSTREAMS_WINDOWS
33   Возвращает path.size() && (path[0] == '/' || path[0] == '\\') || path.size() > 1 && std::isalpha(path[0]) && path[1] == ':' ? path : current_directory() + '\\' + path
37   Ветка препроцессора — #else // #ifdef BOOST_IOSTREAMS_WINDOWS
38     Возвращает path.size() && (path[0] == '/') ? path : current_directory() + '/' + path
```

<a id="sym-1677257"></a>

## boost::iostreams::detail::prot_::prot_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/access_control.hpp, строка 36 · function

```
boost::iostreams::detail::prot_::prot_()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1677258"></a>

## boost::iostreams::detail::prot_::prot_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/access_control.hpp, строка 37 · function

```
boost::iostreams::detail::prot_::prot_(V v)
```

AST · строки 37–37

```
37 Инициализирует — : U(v)
37 Пустое тело функции.
```

<a id="sym-1677259"></a>

## boost::iostreams::detail::pub_::pub_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/access_control.hpp, строка 42 · function

```
boost::iostreams::detail::pub_::pub_()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1677260"></a>

## boost::iostreams::detail::pub_::pub_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/access_control.hpp, строка 43 · function

```
boost::iostreams::detail::pub_::pub_(V v)
```

AST · строки 43–43

```
43 Инициализирует — : U(v)
43 Пустое тело функции.
```

<a id="sym-1677261"></a>

## boost::iostreams::access_control::access_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/access_control.hpp, строка 79 · function

```
boost::iostreams::access_control::access_control()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1677262"></a>

## boost::iostreams::access_control::access_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/access_control.hpp, строка 80 · function

```
boost::iostreams::access_control::access_control(U u)
```

AST · строки 80–80

```
80 Инициализирует — : Base(u)
80 Пустое тело функции.
```

<a id="sym-1677263"></a>

## boost::iostreams::detail::concept_adapter::concept_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 65 · function

```
boost::iostreams::detail::concept_adapter::concept_adapter(const reference_wrapper<T> & ref)
```

AST · строки 65–66

```
65 Инициализирует — : t_(ref.get())
66 Вызывает BOOST_STATIC_ASSERT(is_std_io<T>::value)
```

<a id="sym-1677264"></a>

## boost::iostreams::detail::concept_adapter::concept_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 67 · function

```
boost::iostreams::detail::concept_adapter::concept_adapter(const T & t)
```

AST · строки 67–68

```
67 Инициализирует — : t_(t)
68 Вызывает BOOST_STATIC_ASSERT(!is_std_io<T>::value)
```

<a id="sym-1677265"></a>

## boost::iostreams::detail::concept_adapter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 70 · function

```
T & boost::iostreams::detail::concept_adapter::operator *()
```

Границы Ctags · строки 70–70

```
70 Возвращает t_
```

<a id="sym-1677266"></a>

## boost::iostreams::detail::concept_adapter::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 71 · function

```
T * boost::iostreams::detail::concept_adapter::operator ->()
```

Применяет унарный оператор & к t_ и возвращает результат.

AST · строки 71–71

```
71 Возвращает &t_
```

<a id="sym-1677267"></a>

## boost::iostreams::detail::concept_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 73 · function

```
std::streamsize boost::iostreams::detail::concept_adapter::read(char_type * s,std::streamsize n)
```

AST · строки 73–74

```
74 Возвращает this->read(s, n, (basic_null_source<char_type>*) 0)
```

<a id="sym-1677268"></a>

## boost::iostreams::detail::concept_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 77 · function

```
std::streamsize boost::iostreams::detail::concept_adapter::read(char_type * s,std::streamsize n,Source * src)
```

Возвращает результат input_impl::read с аргументами t_, src, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–78

```
78 Возвращает input_impl::read(t_, src, s, n)
```

<a id="sym-1677269"></a>

## boost::iostreams::detail::concept_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 80 · function

```
std::streamsize boost::iostreams::detail::concept_adapter::write(const char_type * s,std::streamsize n)
```

AST · строки 80–81

```
81 Возвращает this->write(s, n, (basic_null_sink<char_type>*) 0)
```

<a id="sym-1677270"></a>

## boost::iostreams::detail::concept_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 84 · function

```
std::streamsize boost::iostreams::detail::concept_adapter::write(const char_type * s,std::streamsize n,Sink * snk)
```

Возвращает результат output_impl::write с аргументами t_, snk, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–85

```
85 Возвращает output_impl::write(t_, snk, s, n)
```

<a id="sym-1677271"></a>

## boost::iostreams::detail::concept_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 87 · function

```
std::streampos boost::iostreams::detail::concept_adapter::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

AST · строки 87–92

```
90 Возвращает this->seek( off, way, which, (basic_null_device<char_type, seekable>*) 0)
```

<a id="sym-1677272"></a>

## boost::iostreams::detail::concept_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 95 · function

```
std::streampos boost::iostreams::detail::concept_adapter::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which,Device * dev)
```

Возвращает результат any_impl::seek с аргументами t_, dev, off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
97 Возвращает any_impl::seek(t_, dev, off, way, which)
```

<a id="sym-1677273"></a>

## boost::iostreams::detail::concept_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 99 · function

```
void boost::iostreams::detail::concept_adapter::close(BOOST_IOS::openmode which)
```

AST · строки 99–100

```
100 Вызывает this->close(which, (basic_null_device<char_type, seekable>*) 0)
```

<a id="sym-1677274"></a>

## boost::iostreams::detail::concept_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 103 · function

```
void boost::iostreams::detail::concept_adapter::close(BOOST_IOS::openmode which,Device * dev)
```

Передаёт управление any_impl::close с аргументами t_, dev, which. Сам вызов записан как отдельная инструкция.

AST · строки 103–104

```
104 Вызывает any_impl::close(t_, dev, which)
```

<a id="sym-1677275"></a>

## boost::iostreams::detail::concept_adapter::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 107 · function

```
bool boost::iostreams::detail::concept_adapter::flush(Device * dev)
```

AST · строки 107–113

```
109 Объявляет — bool result = any_impl::flush(t_, dev);
110 Если (dev && dev->BOOST_IOSTREAMS_PUBSYNC() == -1)
111   Записывает в result значение false
112 Возвращает result
```

<a id="sym-1677276"></a>

## boost::iostreams::detail::concept_adapter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 116 · function

```
void boost::iostreams::detail::concept_adapter::imbue(const Locale & loc)
```

Передаёт управление iostreams::imbue с аргументами t_, loc. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает iostreams::imbue(t_, loc)
```

<a id="sym-1677277"></a>

## boost::iostreams::detail::concept_adapter::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 118 · function

```
std::streamsize boost::iostreams::detail::concept_adapter::optimal_buffer_size() const
```

Возвращает результат iostreams::optimal_buffer_size с аргументами t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–119

```
119 Возвращает iostreams::optimal_buffer_size(t_)
```

<a id="sym-1677278"></a>

## boost::iostreams::detail::concept_adapter::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 121 · prototype

```
boost::iostreams::detail::concept_adapter::BOOST_DELETED_FUNCTION(concept_adapter & operator=(const concept_adapter &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1677279"></a>

## boost::iostreams::detail::device_wrapper_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 131 · function

```
std::streampos boost::iostreams::detail::device_wrapper_impl::seek(Device & dev,Dummy *,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

AST · строки 131–136

```
134 Операция — typedef typename category_of<Device>::type category;
135 Возвращает seek(dev, off, way, which, category())
```

<a id="sym-1677280"></a>

## boost::iostreams::detail::device_wrapper_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 140 · function

```
std::streampos boost::iostreams::detail::device_wrapper_impl::seek(Device &,stream_offset,BOOST_IOS::seekdir,BOOST_IOS::openmode,any_tag)
```

AST с фрагментами · строки 140–145

```
143 Вызывает boost::throw_exception(cant_seek())
144 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(0)
```

<a id="sym-1677281"></a>

## boost::iostreams::detail::device_wrapper_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 149 · function

```
std::streampos boost::iostreams::detail::device_wrapper_impl::seek(Device & dev,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which,random_access)
```

Возвращает результат iostreams::seek с аргументами dev, off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–154

```
153 Возвращает iostreams::seek(dev, off, way, which)
```

<a id="sym-1677282"></a>

## boost::iostreams::detail::device_wrapper_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 157 · function

```
void boost::iostreams::detail::device_wrapper_impl::close(Device & dev,Dummy *,BOOST_IOS::openmode which)
```

Передаёт управление iostreams::close с аргументами dev, which. Сам вызов записан как отдельная инструкция.

AST · строки 157–158

```
158 Вызывает iostreams::close(dev, which)
```

<a id="sym-1677283"></a>

## boost::iostreams::detail::device_wrapper_impl::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 161 · function

```
bool boost::iostreams::detail::device_wrapper_impl::flush(Device & dev,Dummy *)
```

Возвращает результат iostreams::flush с аргументами dev. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–162

```
162 Возвращает iostreams::flush(dev)
```

<a id="sym-1677284"></a>

## boost::iostreams::detail::device_wrapper_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 170 · function

```
std::streamsize boost::iostreams::detail::device_wrapper_impl::read(Device & dev,Dummy *,typename char_type_of<Device>::type * s,std::streamsize n)
```

Возвращает результат iostreams::read с аргументами dev, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
172 Возвращает iostreams::read(dev, s, n)
```

<a id="sym-1677285"></a>

## boost::iostreams::detail::device_wrapper_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 176 · function

```
std::streamsize boost::iostreams::detail::device_wrapper_impl::write(Device &,Dummy *,const typename char_type_of<Device>::type *,std::streamsize)
```

AST с фрагментами · строки 176–179

```
178 Вызывает boost::throw_exception(cant_write())
179 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(0)
```

<a id="sym-1677286"></a>

## boost::iostreams::detail::device_wrapper_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 186 · function

```
std::streamsize boost::iostreams::detail::device_wrapper_impl::read(Device &,Dummy *,typename char_type_of<Device>::type *,std::streamsize)
```

AST с фрагментами · строки 186–188

```
187 Вызывает boost::throw_exception(cant_read())
188 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(0)
```

<a id="sym-1677287"></a>

## boost::iostreams::detail::device_wrapper_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 192 · function

```
std::streamsize boost::iostreams::detail::device_wrapper_impl::write(Device & dev,Dummy *,const typename char_type_of<Device>::type * s,std::streamsize n)
```

Возвращает результат iostreams::write с аргументами dev, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–194

```
194 Возвращает iostreams::write(dev, s, n)
```

<a id="sym-1677288"></a>

## boost::iostreams::detail::flt_wrapper_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 203 · function

```
std::streampos boost::iostreams::detail::flt_wrapper_impl::seek(Filter & f,Device * dev,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

AST · строки 203–208

```
206 Операция — typedef typename category_of<Filter>::type category;
207 Возвращает seek(f, dev, off, way, which, category())
```

<a id="sym-1677289"></a>

## boost::iostreams::detail::flt_wrapper_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 212 · function

```
std::streampos boost::iostreams::detail::flt_wrapper_impl::seek(Filter &,Device *,stream_offset,BOOST_IOS::seekdir,BOOST_IOS::openmode,any_tag)
```

AST с фрагментами · строки 212–215

```
214 Вызывает boost::throw_exception(cant_seek())
215 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(0)
```

<a id="sym-1677290"></a>

## boost::iostreams::detail::flt_wrapper_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 219 · function

```
std::streampos boost::iostreams::detail::flt_wrapper_impl::seek(Filter & f,Device * dev,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which,random_access tag)
```

AST · строки 219–225

```
223 Операция — typedef typename category_of<Filter>::type category;
224 Возвращает seek(f, dev, off, way, which, tag, category())
```

<a id="sym-1677291"></a>

## boost::iostreams::detail::flt_wrapper_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 229 · function

```
std::streampos boost::iostreams::detail::flt_wrapper_impl::seek(Filter & f,Device * dev,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode,random_access,any_tag)
```

Возвращает результат f.seek с аргументами *dev, off, way. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
232 Возвращает f.seek(*dev, off, way)
```

<a id="sym-1677292"></a>

## boost::iostreams::detail::flt_wrapper_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 236 · function

```
std::streampos boost::iostreams::detail::flt_wrapper_impl::seek(Filter & f,Device * dev,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which,random_access,two_sequence)
```

Возвращает результат f.seek с аргументами *dev, off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
239 Возвращает f.seek(*dev, off, way, which)
```

<a id="sym-1677293"></a>

## boost::iostreams::detail::flt_wrapper_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 242 · function

```
void boost::iostreams::detail::flt_wrapper_impl::close(Filter & f,Device * dev,BOOST_IOS::openmode which)
```

Передаёт управление iostreams::close с аргументами f, *dev, which. Сам вызов записан как отдельная инструкция.

AST · строки 242–243

```
243 Вызывает iostreams::close(f, *dev, which)
```

<a id="sym-1677294"></a>

## boost::iostreams::detail::flt_wrapper_impl::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 246 · function

```
bool boost::iostreams::detail::flt_wrapper_impl::flush(Filter & f,Device * dev)
```

Возвращает результат iostreams::flush с аргументами f, *dev. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–247

```
247 Возвращает iostreams::flush(f, *dev)
```

<a id="sym-1677295"></a>

## boost::iostreams::detail::flt_wrapper_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 254 · function

```
std::streamsize boost::iostreams::detail::flt_wrapper_impl::read(Filter & f,Source * src,typename char_type_of<Filter>::type * s,std::streamsize n)
```

Возвращает результат iostreams::read с аргументами f, *src, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–256

```
256 Возвращает iostreams::read(f, *src, s, n)
```

<a id="sym-1677296"></a>

## boost::iostreams::detail::flt_wrapper_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 260 · function

```
std::streamsize boost::iostreams::detail::flt_wrapper_impl::write(Filter &,Sink *,const typename char_type_of<Filter>::type *,std::streamsize)
```

AST с фрагментами · строки 260–263

```
262 Вызывает boost::throw_exception(cant_write())
263 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(0)
```

<a id="sym-1677297"></a>

## boost::iostreams::detail::flt_wrapper_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 270 · function

```
std::streamsize boost::iostreams::detail::flt_wrapper_impl::read(Filter &,Source *,typename char_type_of<Filter>::type *,std::streamsize)
```

AST с фрагментами · строки 270–272

```
271 Вызывает boost::throw_exception(cant_read())
272 Вызывает BOOST_IOSTREAMS_UNREACHABLE_RETURN(0)
```

<a id="sym-1677298"></a>

## boost::iostreams::detail::flt_wrapper_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/concept_adapter.hpp, строка 276 · function

```
std::streamsize boost::iostreams::detail::flt_wrapper_impl::write(Filter & f,Sink * snk,const typename char_type_of<Filter>::type * s,std::streamsize n)
```

Возвращает результат iostreams::write с аргументами f, *snk, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–278

```
278 Возвращает iostreams::write(f, *snk, s, n)
```

<a id="sym-1677299"></a>

## boost::iostreams::detail::device_adapter::device_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/device_adapter.hpp, строка 36 · function

```
boost::iostreams::detail::device_adapter::device_adapter(param_type t)
```

AST · строки 36–36

```
36 Инициализирует — : t_(t)
36 Пустое тело функции.
```

<a id="sym-1677300"></a>

## boost::iostreams::detail::device_adapter::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/device_adapter.hpp, строка 37 · function

```
T & boost::iostreams::detail::device_adapter::component()
```

Границы Ctags · строки 37–37

```
37 Возвращает t_
```

<a id="sym-1677301"></a>

## boost::iostreams::detail::device_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/device_adapter.hpp, строка 39 · function

```
void boost::iostreams::detail::device_adapter::close()
```

Передаёт управление detail::close_all с аргументами t_. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает detail::close_all(t_)
```

<a id="sym-1677302"></a>

## boost::iostreams::detail::device_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/device_adapter.hpp, строка 44 · function

```
void boost::iostreams::detail::device_adapter::close(BOOST_IOS::openmode which)
```

Передаёт управление iostreams::close с аргументами t_, which. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает iostreams::close(t_, which)
```

<a id="sym-1677303"></a>

## boost::iostreams::detail::device_adapter::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/device_adapter.hpp, строка 49 · function

```
bool boost::iostreams::detail::device_adapter::flush()
```

Возвращает результат iostreams::flush с аргументами t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает iostreams::flush(t_)
```

<a id="sym-1677304"></a>

## boost::iostreams::detail::device_adapter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/device_adapter.hpp, строка 55 · function

```
void boost::iostreams::detail::device_adapter::imbue(const Locale & loc)
```

Передаёт управление iostreams::imbue с аргументами t_, loc. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает iostreams::imbue(t_, loc)
```

<a id="sym-1677305"></a>

## boost::iostreams::detail::device_adapter::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/device_adapter.hpp, строка 57 · function

```
std::streamsize boost::iostreams::detail::device_adapter::optimal_buffer_size() const
```

Возвращает результат iostreams::optimal_buffer_size с аргументами t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–58

```
58 Возвращает iostreams::optimal_buffer_size(t_)
```

<a id="sym-1677306"></a>

## boost::iostreams::detail::direct_adapter_base::direct_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 58 · prototype

```
boost::iostreams::detail::direct_adapter_base::direct_adapter_base(const Direct & d)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677328)

<a id="sym-1677307"></a>

## boost::iostreams::detail::direct_adapter_base::pointers::pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 61 · function

```
boost::iostreams::detail::direct_adapter_base::pointers::pointers()
```

AST · строки 61–61

```
61 Инициализирует — : beg(0), ptr(0), end(0)
61 Пустое тело функции.
```

<a id="sym-1677308"></a>

## boost::iostreams::detail::direct_adapter_base::init_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 64 · prototype

```
void boost::iostreams::detail::direct_adapter_base::init_input(mpl::true_)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677329)

<a id="sym-1677309"></a>

## boost::iostreams::detail::direct_adapter_base::init_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 65 · function

```
void boost::iostreams::detail::direct_adapter_base::init_input(mpl::false_)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1677310"></a>

## boost::iostreams::detail::direct_adapter_base::init_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 66 · prototype

```
void boost::iostreams::detail::direct_adapter_base::init_output(mpl::true_)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677330)

<a id="sym-1677311"></a>

## boost::iostreams::detail::direct_adapter_base::init_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 67 · function

```
void boost::iostreams::detail::direct_adapter_base::init_output(mpl::false_)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1677312"></a>

## boost::iostreams::detail::direct_adapter::direct_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 87 · function

```
boost::iostreams::detail::direct_adapter::direct_adapter(const Direct & d)
```

AST · строки 87–87

```
87 Инициализирует — : base_type(d)
87 Пустое тело функции.
```

<a id="sym-1677313"></a>

## boost::iostreams::detail::direct_adapter::direct_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 88 · function

```
boost::iostreams::detail::direct_adapter::direct_adapter(const direct_adapter & d)
```

AST · строки 88–88

```
88 Инициализирует — : base_type(d)
88 Пустое тело функции.
```

<a id="sym-1677314"></a>

## boost::iostreams::detail::direct_adapter::direct_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 99 · function

```
boost::iostreams::detail::direct_adapter::direct_adapter(const U & u)
```

AST · строки 99–101

```
100 Инициализирует — : base_type(forward(u, is_direct<U>()))
101 Пустое тело функции.
```

<a id="sym-1677315"></a>

## boost::iostreams::detail::direct_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 116 · prototype

```
std::streamsize boost::iostreams::detail::direct_adapter::read(char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677331)

<a id="sym-1677316"></a>

## boost::iostreams::detail::direct_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 117 · prototype

```
std::streamsize boost::iostreams::detail::direct_adapter::write(const char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677332)

<a id="sym-1677317"></a>

## boost::iostreams::detail::direct_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 118 · prototype

```
std::streampos boost::iostreams::detail::direct_adapter::seek(stream_offset,BOOST_IOS::seekdir,BOOST_IOS::openmode=BOOST_IOS::in|BOOST_IOS::out)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677333)

<a id="sym-1677318"></a>

## boost::iostreams::detail::direct_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 120 · prototype

```
void boost::iostreams::detail::direct_adapter::close()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677334)

<a id="sym-1677319"></a>

## boost::iostreams::detail::direct_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 121 · prototype

```
void boost::iostreams::detail::direct_adapter::close(BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677335)

<a id="sym-1677320"></a>

## boost::iostreams::detail::direct_adapter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 123 · prototype

```
void boost::iostreams::detail::direct_adapter::imbue(const std::locale &)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677336)

<a id="sym-1677321"></a>

## boost::iostreams::detail::direct_adapter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 128 · function

```
Direct & boost::iostreams::detail::direct_adapter::operator *()
```

Границы Ctags · строки 128–128

```
128 Возвращает d_
```

<a id="sym-1677322"></a>

## boost::iostreams::detail::direct_adapter::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 129 · function

```
Direct * boost::iostreams::detail::direct_adapter::operator ->()
```

Применяет унарный оператор & к d_ и возвращает результат.

AST · строки 129–129

```
129 Возвращает &d_
```

<a id="sym-1677323"></a>

## boost::iostreams::detail::direct_adapter::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 133 · function

```
Direct boost::iostreams::detail::direct_adapter::forward(const U & u,mpl::true_)
```

AST · строки 133–133

```
133 Возвращает u
```

<a id="sym-1677324"></a>

## boost::iostreams::detail::direct_adapter::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 135 · function

```
Direct boost::iostreams::detail::direct_adapter::forward(const U & u,mpl::false_)
```

Возвращает результат Direct с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает Direct(u)
```

<a id="sym-1677325"></a>

## boost::iostreams::detail::wrap_direct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 152 · function

```
wrap_direct_traits<Device>::type boost::iostreams::detail::wrap_direct(Device dev)
```

AST · строки 152–156

```
154 Операция — typedef typename wrap_direct_traits<Device>::type type;
155 Возвращает type(dev)
```

<a id="sym-1677326"></a>

## boost::iostreams::detail::unwrap_direct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 159 · function

```
Device & boost::iostreams::detail::unwrap_direct(Device & d)
```

Границы Ctags · строки 159–159

```
159 Возвращает d
```

<a id="sym-1677327"></a>

## boost::iostreams::detail::unwrap_direct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 162 · function

```
Device & boost::iostreams::detail::unwrap_direct(direct_adapter<Device> & d)
```

Границы Ctags · строки 162–162

```
162 Возвращает *d
```

<a id="sym-1677328"></a>

## boost::iostreams::detail::direct_adapter_base::direct_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 167 · function

```
boost::iostreams::detail::direct_adapter_base::direct_adapter_base(const Direct & d)
```

AST · строки 167–171

```
167 Инициализирует — : d_(d)
169 Вызывает init_input(is_convertible<category, input>())
170 Вызывает init_output(is_convertible<category, output>())
```

<a id="sym-1677329"></a>

## boost::iostreams::detail::direct_adapter_base::init_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 174 · function

```
void boost::iostreams::detail::direct_adapter_base::init_input(mpl::true_)
```

AST · строки 174–180

```
176 Объявляет — std::pair<char_type*, char_type*> seq = iostreams::input_sequence(d_);
177 Записывает в ptrs_.first().beg значение seq.first
178 Записывает в ptrs_.first().ptr значение seq.first
179 Записывает в ptrs_.first().end значение seq.second
```

<a id="sym-1677330"></a>

## boost::iostreams::detail::direct_adapter_base::init_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 183 · function

```
void boost::iostreams::detail::direct_adapter_base::init_output(mpl::true_)
```

AST · строки 183–189

```
185 Объявляет — std::pair<char_type*, char_type*> seq = iostreams::output_sequence(d_);
186 Записывает в ptrs_.second().beg значение seq.first
187 Записывает в ptrs_.second().ptr значение seq.first
188 Записывает в ptrs_.second().end значение seq.second
```

<a id="sym-1677331"></a>

## boost::iostreams::detail::direct_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 194 · function

```
std::streamsize boost::iostreams::detail::direct_adapter::read(char_type * s,std::streamsize n)
```

AST · строки 194–205

```
197 Объявляет — using namespace std;
198 Объявляет — pointers& get = ptrs_.first();
199 Объявляет — std::streamsize avail = static_cast<std::streamsize>(get.end - get.ptr);
201 Объявляет — std::streamsize result = (std::min)(n, avail);
202 Вызывает std::copy(get.ptr, get.ptr + result, s)
203 Обновляет get.ptr операцией += с result
204 Возвращает result != 0 ? result : -1
```

<a id="sym-1677332"></a>

## boost::iostreams::detail::direct_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 208 · function

```
std::streamsize boost::iostreams::detail::direct_adapter::write(const char_type * s,std::streamsize n)
```

AST · строки 208–218

```
211 Объявляет — using namespace std;
212 Объявляет — pointers& put = ptrs_.second();
213 Если (n > static_cast<std::streamsize>(put.end - put.ptr))
214   Вызывает boost::throw_exception(write_area_exhausted())
215 Вызывает std::copy(s, s + n, put.ptr)
216 Обновляет put.ptr операцией += с n
217 Возвращает n
```

<a id="sym-1677333"></a>

## boost::iostreams::detail::direct_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 221 · function

```
std::streampos boost::iostreams::detail::direct_adapter::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

AST · строки 221–256

```
225 Объявляет — using namespace std;
226 Объявляет — pointers& get = ptrs_.first();
227 Объявляет — pointers& put = ptrs_.second();
228 Если (way == BOOST_IOS::cur && get.ptr != put.ptr)
229   Вызывает boost::throw_exception(bad_seek())
230 Объявляет — ptrdiff_t next = 0;
231 Если ((which & BOOST_IOS::in) || !is_double::value)
232   Если (way == BOOST_IOS::beg)
233     Записывает в next значение off
234   Иначе
234     Если (way == BOOST_IOS::cur)
235       Записывает в next значение get.ptr - get.beg + off
236     Иначе
237       Записывает в next значение get.end - get.beg + off
238   Если (next >= 0 && next <= get.end - get.beg)
239     Записывает в get.ptr значение get.beg + next
240   Иначе
241     Вызывает boost::throw_exception(bad_seek())
243 Если ((which & BOOST_IOS::out) && is_double::value)
244   Если (way == BOOST_IOS::beg)
245     Записывает в next значение off
246   Иначе
246     Если (way == BOOST_IOS::cur)
247       Записывает в next значение put.ptr - put.beg + off
248     Иначе
249       Записывает в next значение put.end - put.beg + off
250   Если (next >= 0 && next <= put.end - put.beg)
251     Записывает в put.ptr значение put.beg + next
252   Иначе
253     Вызывает boost::throw_exception(bad_seek())
255 Возвращает offset_to_position(next)
```

<a id="sym-1677334"></a>

## boost::iostreams::detail::direct_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 259 · function

```
void boost::iostreams::detail::direct_adapter::close()
```

AST · строки 259–263

```
261 Вызывает BOOST_STATIC_ASSERT((!is_convertible<category, two_sequence>::value))
262 Вызывает detail::close_all(d_)
```

<a id="sym-1677335"></a>

## boost::iostreams::detail::direct_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 266 · function

```
void boost::iostreams::detail::direct_adapter::close(BOOST_IOS::openmode which)
```

AST · строки 266–270

```
268 Вызывает BOOST_STATIC_ASSERT((is_convertible<category, two_sequence>::value))
269 Вызывает boost::iostreams::close(d_, which)
```

<a id="sym-1677336"></a>

## boost::iostreams::detail::direct_adapter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/direct_adapter.hpp, строка 274 · function

```
void boost::iostreams::detail::direct_adapter::imbue(const std::locale & loc)
```

Передаёт управление boost::iostreams::imbue с аргументами d_, loc. Сам вызов записан как отдельная инструкция.

AST · строки 274–275

```
275 Вызывает boost::iostreams::imbue(d_, loc)
```

<a id="sym-1677337"></a>

## boost::iostreams::detail::filter_adapter::filter_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/filter_adapter.hpp, строка 35 · function

```
boost::iostreams::detail::filter_adapter::filter_adapter(param_type t)
```

AST · строки 35–35

```
35 Инициализирует — : t_(t)
35 Пустое тело функции.
```

<a id="sym-1677338"></a>

## boost::iostreams::detail::filter_adapter::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/filter_adapter.hpp, строка 36 · function

```
T & boost::iostreams::detail::filter_adapter::component()
```

Границы Ctags · строки 36–36

```
36 Возвращает t_
```

<a id="sym-1677339"></a>

## boost::iostreams::detail::filter_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/filter_adapter.hpp, строка 39 · function

```
void boost::iostreams::detail::filter_adapter::close(Device & dev)
```

Передаёт управление detail::close_all с аргументами t_, dev. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает detail::close_all(t_, dev)
```

<a id="sym-1677340"></a>

## boost::iostreams::detail::filter_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/filter_adapter.hpp, строка 45 · function

```
void boost::iostreams::detail::filter_adapter::close(Device & dev,BOOST_IOS::openmode which)
```

Передаёт управление iostreams::close с аргументами t_, dev, which. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает iostreams::close(t_, dev, which)
```

<a id="sym-1677341"></a>

## boost::iostreams::detail::filter_adapter::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/filter_adapter.hpp, строка 51 · function

```
void boost::iostreams::detail::filter_adapter::flush(Device & dev)
```

Возвращает результат iostreams::flush с аргументами t_, dev. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает iostreams::flush(t_, dev)
```

<a id="sym-1677342"></a>

## boost::iostreams::detail::filter_adapter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/filter_adapter.hpp, строка 57 · function

```
void boost::iostreams::detail::filter_adapter::imbue(const Locale & loc)
```

Передаёт управление iostreams::imbue с аргументами t_, loc. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает iostreams::imbue(t_, loc)
```

<a id="sym-1677343"></a>

## boost::iostreams::detail::filter_adapter::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/filter_adapter.hpp, строка 59 · function

```
std::streamsize boost::iostreams::detail::filter_adapter::optimal_buffer_size() const
```

Возвращает результат iostreams::optimal_buffer_size с аргументами t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–60

```
60 Возвращает iostreams::optimal_buffer_size(t_)
```

<a id="sym-1677344"></a>

## boost::iostreams::detail::mode_adapter::mode_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 44 · function

```
boost::iostreams::detail::mode_adapter::mode_adapter(const component_type & t)
```

AST · строки 44–44

```
44 Инициализирует — : t_(t)
44 Пустое тело функции.
```

<a id="sym-1677345"></a>

## boost::iostreams::detail::mode_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 48 · prototype

```
std::streamsize boost::iostreams::detail::mode_adapter::read(char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677357)

<a id="sym-1677346"></a>

## boost::iostreams::detail::mode_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 49 · prototype

```
std::streamsize boost::iostreams::detail::mode_adapter::write(const char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677358)

<a id="sym-1677347"></a>

## boost::iostreams::detail::mode_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 50 · prototype

```
std::streampos boost::iostreams::detail::mode_adapter::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677359)

<a id="sym-1677348"></a>

## boost::iostreams::detail::mode_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 53 · prototype

```
void boost::iostreams::detail::mode_adapter::close()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677360)

<a id="sym-1677349"></a>

## boost::iostreams::detail::mode_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 54 · prototype

```
void boost::iostreams::detail::mode_adapter::close(BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677361)

<a id="sym-1677350"></a>

## boost::iostreams::detail::mode_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 59 · function

```
std::streamsize boost::iostreams::detail::mode_adapter::read(Source & src,char_type * s,std::streamsize n)
```

Возвращает результат iostreams::read с аргументами t_, src, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–60

```
60 Возвращает iostreams::read(t_, src, s, n)
```

<a id="sym-1677351"></a>

## boost::iostreams::detail::mode_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 63 · function

```
std::streamsize boost::iostreams::detail::mode_adapter::write(Sink & snk,const char_type * s,std::streamsize n)
```

Возвращает результат iostreams::write с аргументами t_, snk, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–64

```
64 Возвращает iostreams::write(t_, snk, s, n)
```

<a id="sym-1677352"></a>

## boost::iostreams::detail::mode_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 67 · function

```
std::streampos boost::iostreams::detail::mode_adapter::seek(Device & dev,stream_offset off,BOOST_IOS::seekdir way)
```

Возвращает результат iostreams::seek с аргументами t_, dev, off, way. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–68

```
68 Возвращает iostreams::seek(t_, dev, off, way)
```

<a id="sym-1677353"></a>

## boost::iostreams::detail::mode_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 71 · function

```
std::streampos boost::iostreams::detail::mode_adapter::seek(Device & dev,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

Возвращает результат iostreams::seek с аргументами t_, dev, off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
73 Возвращает iostreams::seek(t_, dev, off, way, which)
```

<a id="sym-1677354"></a>

## boost::iostreams::detail::mode_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 76 · function

```
void boost::iostreams::detail::mode_adapter::close(Device & dev)
```

Передаёт управление detail::close_all с аргументами t_, dev. Сам вызов записан как отдельная инструкция.

AST · строки 76–77

```
77 Вызывает detail::close_all(t_, dev)
```

<a id="sym-1677355"></a>

## boost::iostreams::detail::mode_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 80 · function

```
void boost::iostreams::detail::mode_adapter::close(Device & dev,BOOST_IOS::openmode which)
```

Передаёт управление iostreams::close с аргументами t_, dev, which. Сам вызов записан как отдельная инструкция.

AST · строки 80–81

```
81 Вызывает iostreams::close(t_, dev, which)
```

<a id="sym-1677356"></a>

## boost::iostreams::detail::mode_adapter::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 84 · function

```
void boost::iostreams::detail::mode_adapter::imbue(const Locale & loc)
```

Передаёт управление iostreams::imbue с аргументами t_, loc. Сам вызов записан как отдельная инструкция.

AST · строки 84–85

```
85 Вызывает iostreams::imbue(t_, loc)
```

<a id="sym-1677357"></a>

## boost::iostreams::detail::mode_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 93 · function

```
std::streamsize boost::iostreams::detail::mode_adapter::read(char_type * s,std::streamsize n)
```

Возвращает результат boost::iostreams::read с аргументами t_, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
95 Возвращает boost::iostreams::read(t_, s, n)
```

<a id="sym-1677358"></a>

## boost::iostreams::detail::mode_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 98 · function

```
std::streamsize boost::iostreams::detail::mode_adapter::write(const char_type * s,std::streamsize n)
```

Возвращает результат boost::iostreams::write с аргументами t_, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
100 Возвращает boost::iostreams::write(t_, s, n)
```

<a id="sym-1677359"></a>

## boost::iostreams::detail::mode_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 103 · function

```
std::streampos boost::iostreams::detail::mode_adapter::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

Возвращает результат boost::iostreams::seek с аргументами t_, off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
105 Возвращает boost::iostreams::seek(t_, off, way, which)
```

<a id="sym-1677360"></a>

## boost::iostreams::detail::mode_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 108 · function

```
void boost::iostreams::detail::mode_adapter::close()
```

Передаёт управление detail::close_all с аргументами t_. Сам вызов записан как отдельная инструкция.

AST · строки 108–109

```
109 Вызывает detail::close_all(t_)
```

<a id="sym-1677361"></a>

## boost::iostreams::detail::mode_adapter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/mode_adapter.hpp, строка 112 · function

```
void boost::iostreams::detail::mode_adapter::close(BOOST_IOS::openmode which)
```

Передаёт управление iostreams::close с аргументами t_, which. Сам вызов записан как отдельная инструкция.

AST · строки 112–113

```
113 Вызывает iostreams::close(t_, which)
```

<a id="sym-1677362"></a>

## boost::iostreams::non_blocking_adapter::non_blocking_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/non_blocking_adapter.hpp, строка 26 · function

```
boost::iostreams::non_blocking_adapter::non_blocking_adapter(Device & dev)
```

AST · строки 26–26

```
26 Инициализирует — : device_(dev)
26 Пустое тело функции.
```

<a id="sym-1677363"></a>

## boost::iostreams::non_blocking_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/non_blocking_adapter.hpp, строка 27 · function

```
std::streamsize boost::iostreams::non_blocking_adapter::read(char_type * s,std::streamsize n)
```

AST · строки 27–37

```
29 Объявляет — std::streamsize result = 0;
30 Цикл с условием — while (result < n)
31   Объявляет — std::streamsize amt = iostreams::read(device_, s + result, n - result);
32   Если (amt == -1)
33     Выходит из ближайшего цикла или switch — break;
34   Обновляет result операцией += с amt
36 Возвращает result != 0 ? result : -1
```

<a id="sym-1677364"></a>

## boost::iostreams::non_blocking_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/non_blocking_adapter.hpp, строка 38 · function

```
std::streamsize boost::iostreams::non_blocking_adapter::write(const char_type * s,std::streamsize n)
```

AST · строки 38–50

```
40 Объявляет — std::streamsize result = 0;
41 Цикл с условием — while (result < n)
42   Объявляет — std::streamsize amt = iostreams::write(device_, s + result, n - result);
45   Если (amt == -1)
46     Выходит из ближайшего цикла или switch — break;
47   Обновляет result операцией += с amt
49 Возвращает result
```

<a id="sym-1677365"></a>

## boost::iostreams::non_blocking_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/non_blocking_adapter.hpp, строка 51 · function

```
std::streampos boost::iostreams::non_blocking_adapter::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

Возвращает результат iostreams::seek с аргументами device_, off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
54 Возвращает iostreams::seek(device_, off, way, which)
```

<a id="sym-1677366"></a>

## boost::iostreams::non_blocking_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/non_blocking_adapter.hpp, строка 56 · prototype

```
non_blocking_adapter & boost::iostreams::non_blocking_adapter::operator =(const non_blocking_adapter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677367"></a>

## boost::iostreams::detail::output_iterator_adapter::output_iterator_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/output_iterator_adapter.hpp, строка 29 · function

```
boost::iostreams::detail::output_iterator_adapter::output_iterator_adapter(OutIt out)
```

AST · строки 29–29

```
29 Инициализирует — : out_(out)
29 Пустое тело функции.
```

<a id="sym-1677368"></a>

## boost::iostreams::detail::output_iterator_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/output_iterator_adapter.hpp, строка 30 · function

```
std::streamsize boost::iostreams::detail::output_iterator_adapter::write(const char_type * s,std::streamsize n)
```

AST · строки 30–34

```
32 Вызывает std::copy(s, s + n, out_)
33 Возвращает n
```

<a id="sym-1677369"></a>

## boost::iostreams::detail::range_adapter::range_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 63 · prototype

```
boost::iostreams::detail::range_adapter::range_adapter(const Range & rng)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677374)

<a id="sym-1677370"></a>

## boost::iostreams::detail::range_adapter::range_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 64 · prototype

```
boost::iostreams::detail::range_adapter::range_adapter(iterator first,iterator last)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677375)

<a id="sym-1677371"></a>

## boost::iostreams::detail::range_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 65 · prototype

```
std::streamsize boost::iostreams::detail::range_adapter::read(char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677376)

<a id="sym-1677372"></a>

## boost::iostreams::detail::range_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 66 · prototype

```
std::streamsize boost::iostreams::detail::range_adapter::write(const char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677377)

<a id="sym-1677373"></a>

## boost::iostreams::detail::range_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 67 · prototype

```
std::streampos boost::iostreams::detail::range_adapter::seek(stream_offset off,BOOST_IOS::seekdir way)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677378)

<a id="sym-1677374"></a>

## boost::iostreams::detail::range_adapter::range_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 75 · function

```
boost::iostreams::detail::range_adapter::range_adapter(const Range & rng)
```

AST · строки 75–76

```
76 Инициализирует — : first_(rng.begin()), cur_(rng.begin()), last_(rng.end())
76 Пустое тело функции.
```

<a id="sym-1677375"></a>

## boost::iostreams::detail::range_adapter::range_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 79 · function

```
boost::iostreams::detail::range_adapter::range_adapter(iterator first,iterator last)
```

AST · строки 79–80

```
80 Инициализирует — : first_(first), cur_(first), last_(last)
80 Пустое тело функции.
```

<a id="sym-1677376"></a>

## boost::iostreams::detail::range_adapter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 83 · function

```
std::streamsize boost::iostreams::detail::range_adapter::read(char_type * s,std::streamsize n)
```

Возвращает результат impl::read с аргументами cur_, last_, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–85

```
85 Возвращает impl::read(cur_, last_, s, n)
```

<a id="sym-1677377"></a>

## boost::iostreams::detail::range_adapter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 88 · function

```
std::streamsize boost::iostreams::detail::range_adapter::write(const char_type * s,std::streamsize n)
```

Возвращает результат impl::write с аргументами cur_, last_, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
90 Возвращает impl::write(cur_, last_, s, n)
```

<a id="sym-1677378"></a>

## boost::iostreams::detail::range_adapter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 94 · function

```
std::streampos boost::iostreams::detail::range_adapter::seek(stream_offset off,BOOST_IOS::seekdir way)
```

AST · строки 94–99

```
97 Вызывает impl::seek(first_, cur_, last_, off, way)
98 Возвращает offset_to_position(cur_ - first_)
```

<a id="sym-1677379"></a>

## boost::iostreams::detail::range_adapter_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 106 · function

```
std::streamsize boost::iostreams::detail::range_adapter_impl::read(Iter & cur,Iter & last,Ch * s,std::streamsize n)
```

AST · строки 106–112

```
109 Объявляет — std::streamsize rem = n;
110 Цикл с условием — while (cur != last && rem-- > 0)
110   Записывает в *s++ значение *cur++
111 Возвращает n - rem != 0 ? n - rem : -1
```

<a id="sym-1677380"></a>

## boost::iostreams::detail::range_adapter_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 115 · function

```
std::streamsize boost::iostreams::detail::range_adapter_impl::write(Iter & cur,Iter & last,const Ch * s,std::streamsize n)
```

AST · строки 115–122

```
118 Цикл с условием — while (cur != last && n-- > 0)
118   Записывает в *cur++ значение *s++
119 Если (cur == last && n > 0)
120   Вызывает boost::throw_exception(write_area_exhausted())
121 Возвращает n
```

<a id="sym-1677381"></a>

## boost::iostreams::detail::range_adapter_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 128 · function

```
std::streamsize boost::iostreams::detail::range_adapter_impl::read(Iter & cur,Iter & last,Ch * s,std::streamsize n)
```

AST · строки 128–137

```
131 Объявляет — std::streamsize result = (std::min)(static_cast<std::streamsize>(last - cur), n);
133 Если (result)
134   Вызывает std::copy(cur, cur + result, s)
135 Обновляет cur операцией += с result
136 Возвращает result != 0 ? result : -1
```

<a id="sym-1677382"></a>

## boost::iostreams::detail::range_adapter_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 140 · function

```
std::streamsize boost::iostreams::detail::range_adapter_impl::write(Iter & cur,Iter & last,const Ch * s,std::streamsize n)
```

AST · строки 140–150

```
143 Объявляет — std::streamsize count = (std::min)(static_cast<std::streamsize>(last - cur), n);
145 Вызывает std::copy(s, s + count, cur)
146 Обновляет cur операцией += с count
147 Если (count < n)
148   Вызывает boost::throw_exception(write_area_exhausted())
149 Возвращает n
```

<a id="sym-1677383"></a>

## boost::iostreams::detail::range_adapter_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/adapter/range_adapter.hpp, строка 153 · function

```
void boost::iostreams::detail::range_adapter_impl::seek(Iter & first,Iter & cur,Iter & last,stream_offset off,BOOST_IOS::seekdir way)
```

AST · строки 153–180

```
157 Объявляет — using namespace std;
158 Выбор ветви — switch (way)
159   Ветка BOOST_IOS::beg
160     Если (off > last - first || off < 0)
161       Вызывает boost::throw_exception(bad_seek())
162     Записывает в cur значение first + off
163     Выходит из ближайшего цикла или switch — break;
164   Ветка BOOST_IOS::cur
166     Объявляет — std::ptrdiff_t newoff = cur - first + off;
167     Если (newoff > last - first || newoff < 0)
168       Вызывает boost::throw_exception(bad_seek())
169     Обновляет cur операцией += с off
170     Выходит из ближайшего цикла или switch — break;
172   Ветка BOOST_IOS::end
173     Если (last - first + off < 0 || off > 0)
174       Вызывает boost::throw_exception(bad_seek())
175     Записывает в cur значение last + off
176     Выходит из ближайшего цикла или switch — break;
177   Ветка default
178     Вызывает BOOST_ASSERT(0)
```

<a id="sym-1677384"></a>

## boost::iostreams::detail::add_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/add_facet.hpp, строка 34 · function

```
std::locale boost::iostreams::detail::add_facet(const std::locale & l,Facet * f)
```

AST с фрагментами · строки 34–45

```
36 Возвращает #if BOOST_WORKAROUND(BOOST_DINKUMWARE_STDLIB, == 1) || \ defined(BOOST_IOSTREMS_STLPORT_WITH_OLD_DINKUMWARE) \ /**/
40 Вызывает std::locale(std::_Addfac(l, f))
41 Операция — #else
43 Вызывает std::locale(l, f)
44 Операция — #endif
```

<a id="sym-1677385"></a>

## boost::iostreams::detail::forward_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/forward.hpp, строка 19 · prototype

```
boost::iostreams::detail::forward_impl::BOOST_STATIC_CONSTANT(bool,value=(!is_same<U,Device>::value &&!is_same<U,reference_wrapper<Device>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1677386"></a>

## boost::iostreams::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 39 · function

```
boost::iostreams::stream::stream()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1677387"></a>

## boost::iostreams::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 41 · function

```
boost::iostreams::stream::stream(const U0 & u0)
```

AST · строки 41–44

```
43 Вызывает open_impl(detail::forward<Device, U0>(), u0)
```

<a id="sym-1677388"></a>

## boost::iostreams::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 46 · function

```
boost::iostreams::stream::stream(const U0 & u0,const U1 & u1)
```

AST · строки 46–49

```
48 Вызывает open_impl(detail::forward<Device, U0>(), u0, u1)
```

<a id="sym-1677389"></a>

## boost::iostreams::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 51 · function

```
boost::iostreams::stream::stream(const U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 51–54

```
53 Вызывает open_impl(detail::forward<Device, U0>(), u0, u1, u2)
```

<a id="sym-1677390"></a>

## boost::iostreams::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 57 · function

```
boost::iostreams::stream::stream(U0 & u0)
```

AST · строки 57–60

```
59 Вызывает open_impl(detail::forward<Device, U0>(), u0)
```

<a id="sym-1677391"></a>

## boost::iostreams::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 62 · function

```
boost::iostreams::stream::stream(U0 & u0,const U1 & u1)
```

AST · строки 62–65

```
64 Вызывает open_impl(detail::forward<Device, U0>(), u0, u1)
```

<a id="sym-1677392"></a>

## boost::iostreams::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 67 · function

```
boost::iostreams::stream::stream(U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 67–70

```
69 Вызывает open_impl(detail::forward<Device, U0>(), u0, u1, u2)
```

<a id="sym-1677393"></a>

## boost::iostreams::stream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 73 · function

```
void boost::iostreams::stream::open(const U0 & u0)
```

AST · строки 73–76

```
75 Вызывает open_impl(detail::forward<Device, U0>(), u0)
```

<a id="sym-1677394"></a>

## boost::iostreams::stream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 78 · function

```
void boost::iostreams::stream::open(const U0 & u0,const U1 & u1)
```

AST · строки 78–81

```
80 Вызывает open_impl(detail::forward<Device, U0>(), u0, u1)
```

<a id="sym-1677395"></a>

## boost::iostreams::stream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 83 · function

```
void boost::iostreams::stream::open(const U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 83–86

```
85 Вызывает open_impl(detail::forward<Device, U0>(), u0, u1, u2)
```

<a id="sym-1677396"></a>

## boost::iostreams::stream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 89 · function

```
void boost::iostreams::stream::open(U0 & u0)
```

AST · строки 89–92

```
91 Вызывает open_impl(detail::forward<Device, U0>(), u0)
```

<a id="sym-1677397"></a>

## boost::iostreams::stream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 94 · function

```
void boost::iostreams::stream::open(U0 & u0,const U1 & u1)
```

AST · строки 94–97

```
96 Вызывает open_impl(detail::forward<Device, U0>(), u0, u1)
```

<a id="sym-1677398"></a>

## boost::iostreams::stream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 99 · function

```
void boost::iostreams::stream::open(U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 99–102

```
101 Вызывает open_impl(detail::forward<Device, U0>(), u0, u1, u2)
```

<a id="sym-1677399"></a>

## boost::iostreams::stream::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 104 · function

```
bool boost::iostreams::stream::is_open() const
```

Возвращает результат this->member.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает this->member.is_open()
```

<a id="sym-1677400"></a>

## boost::iostreams::stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 105 · function

```
void boost::iostreams::stream::close()
```

Передаёт управление this->member.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает this->member.close()
```

<a id="sym-1677401"></a>

## boost::iostreams::stream::auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 106 · function

```
bool boost::iostreams::stream::auto_close() const
```

Возвращает результат this->member.auto_close без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает this->member.auto_close()
```

<a id="sym-1677402"></a>

## boost::iostreams::stream::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 107 · function

```
void boost::iostreams::stream::set_auto_close(bool close)
```

Передаёт управление this->member.set_auto_close с аргументами close. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает this->member.set_auto_close(close)
```

<a id="sym-1677403"></a>

## boost::iostreams::stream::strict_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 108 · function

```
bool boost::iostreams::stream::strict_sync()
```

Возвращает результат this->member.strict_sync без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает this->member.strict_sync()
```

<a id="sym-1677404"></a>

## boost::iostreams::stream::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 109 · function

```
Device & boost::iostreams::stream::operator *()
```

Границы Ctags · строки 109–109

```
109 Возвращает *this->member
```

<a id="sym-1677405"></a>

## boost::iostreams::stream::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 110 · function

```
Device * boost::iostreams::stream::operator ->()
```

AST · строки 110–110

```
110 Возвращает &*this->member
```

<a id="sym-1677406"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 113 · function

```
void boost::iostreams::stream::open_impl(mpl::false_,const U0 & u0)
```

AST · строки 113–117

```
115 Вызывает this->clear()
116 Вызывает this->member.open(u0)
```

<a id="sym-1677407"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 120 · function

```
void boost::iostreams::stream::open_impl(mpl::false_,U0 & u0)
```

AST · строки 120–124

```
122 Вызывает this->clear()
123 Вызывает this->member.open(detail::wrap(u0))
```

<a id="sym-1677408"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 127 · function

```
void boost::iostreams::stream::open_impl(mpl::true_,const U0 & u0)
```

AST · строки 127–131

```
129 Вызывает this->clear()
130 Вызывает this->member.open(Device(const_cast<U0&>(u0)))
```

<a id="sym-1677409"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 134 · function

```
void boost::iostreams::stream::open_impl(mpl::true_,U0 & u0)
```

AST · строки 134–138

```
136 Вызывает this->clear()
137 Вызывает this->member.open(Device(u0))
```

<a id="sym-1677410"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 141 · function

```
void boost::iostreams::stream::open_impl(mpl::false_,const U0 & u0,const U1 & u1)
```

AST · строки 141–145

```
143 Вызывает this->clear()
144 Вызывает this->member.open(u0, u1)
```

<a id="sym-1677411"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 147 · function

```
void boost::iostreams::stream::open_impl(mpl::true_,const U0 & u0,const U1 & u1)
```

AST · строки 147–151

```
149 Вызывает this->clear()
150 Вызывает this->member.open(Device(const_cast<U0&>(u0), u1))
```

<a id="sym-1677412"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 154 · function

```
void boost::iostreams::stream::open_impl(mpl::true_,U0 & u0,const U1 & u1)
```

AST · строки 154–158

```
156 Вызывает this->clear()
157 Вызывает this->member.open(Device(u0, u1))
```

<a id="sym-1677413"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 161 · function

```
void boost::iostreams::stream::open_impl(mpl::false_,const U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 161–165

```
163 Вызывает this->clear()
164 Вызывает this->member.open(u0, u1, u2)
```

<a id="sym-1677414"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 167 · function

```
void boost::iostreams::stream::open_impl(mpl::true_,const U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 167–171

```
169 Вызывает this->clear()
170 Вызывает this->member.open(Device(const_cast<U0&>(u0), u1, u2))
```

<a id="sym-1677415"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream.hpp, строка 174 · function

```
void boost::iostreams::stream::open_impl(mpl::true_,U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 174–178

```
176 Вызывает this->clear()
177 Вызывает this->member.open(Device(u0, u1, u2))
```

<a id="sym-1677416"></a>

## boost::iostreams::stream_buffer::stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 47 · function

```
Tr boost::iostreams::stream_buffer::stream_buffer()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1677417"></a>

## boost::iostreams::stream_buffer::~stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 48 · function

```
boost::iostreams::stream_buffer::~stream_buffer()
```

AST · строки 48–54

```
50 Защищённый блок — try
51   Если (this->is_open() && this->auto_close())
52     Вызывает this->close()
53   Обработчик исключения — catch (...)
```

<a id="sym-1677418"></a>

## boost::iostreams::stream_buffer::stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 56 · function

```
boost::iostreams::stream_buffer::stream_buffer(const U0 & u0)
```

AST · строки 56–59

```
58 Вызывает open_impl(detail::forward<T, U0>(), u0)
```

<a id="sym-1677419"></a>

## boost::iostreams::stream_buffer::stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 61 · function

```
boost::iostreams::stream_buffer::stream_buffer(const U0 & u0,const U1 & u1)
```

AST · строки 61–64

```
63 Вызывает open_impl(detail::forward<T, U0>(), u0, u1)
```

<a id="sym-1677420"></a>

## boost::iostreams::stream_buffer::stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 66 · function

```
boost::iostreams::stream_buffer::stream_buffer(const U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 66–69

```
68 Вызывает open_impl(detail::forward<T, U0>(), u0, u1, u2)
```

<a id="sym-1677421"></a>

## boost::iostreams::stream_buffer::stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 72 · function

```
boost::iostreams::stream_buffer::stream_buffer(U0 & u0)
```

AST · строки 72–75

```
74 Вызывает open_impl(detail::forward<T, U0>(), u0)
```

<a id="sym-1677422"></a>

## boost::iostreams::stream_buffer::stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 77 · function

```
boost::iostreams::stream_buffer::stream_buffer(U0 & u0,const U1 & u1)
```

AST · строки 77–80

```
79 Вызывает open_impl(detail::forward<T, U0>(), u0, u1)
```

<a id="sym-1677423"></a>

## boost::iostreams::stream_buffer::stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 82 · function

```
boost::iostreams::stream_buffer::stream_buffer(U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 82–85

```
84 Вызывает open_impl(detail::forward<T, U0>(), u0, u1, u2)
```

<a id="sym-1677424"></a>

## boost::iostreams::stream_buffer::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 88 · function

```
void boost::iostreams::stream_buffer::open(const U0 & u0)
```

AST · строки 88–91

```
90 Вызывает open_impl(detail::forward<T, U0>(), u0)
```

<a id="sym-1677425"></a>

## boost::iostreams::stream_buffer::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 93 · function

```
void boost::iostreams::stream_buffer::open(const U0 & u0,const U1 & u1)
```

AST · строки 93–96

```
95 Вызывает open_impl(detail::forward<T, U0>(), u0, u1)
```

<a id="sym-1677426"></a>

## boost::iostreams::stream_buffer::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 98 · function

```
void boost::iostreams::stream_buffer::open(const U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 98–101

```
100 Вызывает open_impl(detail::forward<T, U0>(), u0, u1, u2)
```

<a id="sym-1677427"></a>

## boost::iostreams::stream_buffer::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 104 · function

```
void boost::iostreams::stream_buffer::open(U0 & u0)
```

AST · строки 104–107

```
106 Вызывает open_impl(detail::forward<T, U0>(), u0)
```

<a id="sym-1677428"></a>

## boost::iostreams::stream_buffer::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 109 · function

```
void boost::iostreams::stream_buffer::open(U0 & u0,const U1 & u1)
```

AST · строки 109–112

```
111 Вызывает open_impl(detail::forward<T, U0>(), u0, u1)
```

<a id="sym-1677429"></a>

## boost::iostreams::stream_buffer::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 114 · function

```
void boost::iostreams::stream_buffer::open(U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 114–117

```
116 Вызывает open_impl(detail::forward<T, U0>(), u0, u1, u2)
```

<a id="sym-1677430"></a>

## boost::iostreams::stream_buffer::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 119 · function

```
T & boost::iostreams::stream_buffer::operator *()
```

Границы Ctags · строки 119–119

```
119 Возвращает *this->component()
```

<a id="sym-1677431"></a>

## boost::iostreams::stream_buffer::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 120 · function

```
T * boost::iostreams::stream_buffer::operator ->()
```

Возвращает результат this->component без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает this->component()
```

<a id="sym-1677432"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 123 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::false_,const U0 & u0)
```

AST · строки 123–126

```
125 Вызывает base_type::open(const_cast<U0&>(u0), -1, -1)
```

<a id="sym-1677433"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 129 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::false_,U0 & u0)
```

AST · строки 129–132

```
131 Вызывает base_type::open(detail::wrap(u0), -1, -1)
```

<a id="sym-1677434"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 135 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::true_,const U0 & u0)
```

AST · строки 135–138

```
137 Вызывает base_type::open(T(const_cast<U0&>(u0)), -1, -1)
```

<a id="sym-1677435"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 141 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::true_,U0 & u0)
```

AST · строки 141–144

```
143 Вызывает base_type::open(T(u0), -1, -1)
```

<a id="sym-1677436"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 147 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::false_,const U0 & u0,const U1 & u1)
```

Передаёт управление base_type::open с аргументами u0, u1, -1. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает base_type::open(u0, u1, -1)
```

<a id="sym-1677437"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 152 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::true_,const U0 & u0,const U1 & u1)
```

AST · строки 152–155

```
154 Вызывает base_type::open(T(const_cast<U0&>(u0), u1), -1, -1)
```

<a id="sym-1677438"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 158 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::true_,U0 & u0,const U1 & u1)
```

AST · строки 158–161

```
160 Вызывает base_type::open(T(u0, u1), -1, -1)
```

<a id="sym-1677439"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 164 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::false_,const U0 & u0,const U1 & u1,const U2 & u2)
```

Передаёт управление base_type::open с аргументами u0, u1, u2. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает base_type::open(u0, u1, u2)
```

<a id="sym-1677440"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 169 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::true_,const U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 169–172

```
171 Вызывает base_type::open(T(const_cast<U0&>(u0), u1, u2), -1, -1)
```

<a id="sym-1677441"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 175 · function

```
void boost::iostreams::stream_buffer::open_impl(mpl::true_,U0 & u0,const U1 & u1,const U2 & u2)
```

AST · строки 175–178

```
177 Вызывает base_type::open(T(u0, u1, u2), -1, -1)
```

<a id="sym-1677442"></a>

## boost::iostreams::stream_buffer::check_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/broken_overload_resolution/stream_buffer.hpp, строка 180 · function

```
void boost::iostreams::stream_buffer::check_open()
```

AST · строки 180–184

```
182 Если (this->is_open())
183   Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("already open"))
```

<a id="sym-1677443"></a>

## boost::iostreams::detail::basic_buffer::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 51 · prototype

```
Ch * boost::iostreams::detail::basic_buffer::allocate(std::streamsize buffer_size)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677467)

<a id="sym-1677444"></a>

## boost::iostreams::detail::basic_buffer::basic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 53 · prototype

```
boost::iostreams::detail::basic_buffer::basic_buffer()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677466)

<a id="sym-1677445"></a>

## boost::iostreams::detail::basic_buffer::basic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 54 · prototype

```
boost::iostreams::detail::basic_buffer::basic_buffer(std::streamsize buffer_size)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677468)

<a id="sym-1677446"></a>

## boost::iostreams::detail::basic_buffer::~basic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 55 · prototype

```
boost::iostreams::detail::basic_buffer::~basic_buffer()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677469)

<a id="sym-1677447"></a>

## boost::iostreams::detail::basic_buffer::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 56 · prototype

```
void boost::iostreams::detail::basic_buffer::resize(std::streamsize buffer_size)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677470)

<a id="sym-1677448"></a>

## boost::iostreams::detail::basic_buffer::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 57 · function

```
Ch * boost::iostreams::detail::basic_buffer::begin() const
```

AST · строки 57–57

```
57 Возвращает buf_
```

<a id="sym-1677449"></a>

## boost::iostreams::detail::basic_buffer::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 58 · function

```
Ch * boost::iostreams::detail::basic_buffer::end() const
```

AST · строки 58–58

```
58 Возвращает buf_ + size_
```

<a id="sym-1677450"></a>

## boost::iostreams::detail::basic_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 59 · function

```
Ch * boost::iostreams::detail::basic_buffer::data() const
```

AST · строки 59–59

```
59 Возвращает buf_
```

<a id="sym-1677451"></a>

## boost::iostreams::detail::basic_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 60 · function

```
std::streamsize boost::iostreams::detail::basic_buffer::size() const
```

AST · строки 60–60

```
60 Возвращает size_
```

<a id="sym-1677452"></a>

## boost::iostreams::detail::basic_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 61 · prototype

```
void boost::iostreams::detail::basic_buffer::swap(basic_buffer & rhs)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677471)

<a id="sym-1677453"></a>

## boost::iostreams::detail::basic_buffer::basic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 64 · prototype

```
boost::iostreams::detail::basic_buffer::basic_buffer(const basic_buffer &)
```

Комментарий исходника

```
Disallow copying and assignment.
```

<a id="sym-1677454"></a>

## boost::iostreams::detail::basic_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 65 · prototype

```
basic_buffer & boost::iostreams::detail::basic_buffer::operator =(const basic_buffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677455"></a>

## boost::iostreams::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 71 · function

```
void boost::iostreams::detail::swap(basic_buffer<Ch,Alloc> & lhs,basic_buffer<Ch,Alloc> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 71–72

```
72 Вызывает lhs.swap(rhs)
```

<a id="sym-1677456"></a>

## boost::iostreams::detail::buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 92 · prototype

```
boost::iostreams::detail::buffer::buffer(std::streamsize buffer_size)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677472)

<a id="sym-1677457"></a>

## boost::iostreams::detail::buffer::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 93 · function

```
Ch * & boost::iostreams::detail::buffer::ptr()
```

Границы Ctags · строки 93–93

```
93 Возвращает ptr_
```

<a id="sym-1677458"></a>

## boost::iostreams::detail::buffer::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 94 · function

```
const_pointer & boost::iostreams::detail::buffer::ptr() const
```

Границы Ctags · строки 94–94

```
94 Возвращает ptr_
```

<a id="sym-1677459"></a>

## boost::iostreams::detail::buffer::eptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 95 · function

```
Ch * & boost::iostreams::detail::buffer::eptr()
```

Границы Ctags · строки 95–95

```
95 Возвращает eptr_
```

<a id="sym-1677460"></a>

## boost::iostreams::detail::buffer::eptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 96 · function

```
const_pointer & boost::iostreams::detail::buffer::eptr() const
```

Границы Ctags · строки 96–96

```
96 Возвращает eptr_
```

<a id="sym-1677461"></a>

## boost::iostreams::detail::buffer::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 97 · prototype

```
void boost::iostreams::detail::buffer::set(std::streamsize ptr,std::streamsize end)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677473)

<a id="sym-1677462"></a>

## boost::iostreams::detail::buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 98 · prototype

```
void boost::iostreams::detail::buffer::swap(buffer & rhs)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677474)

<a id="sym-1677463"></a>

## boost::iostreams::detail::buffer::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 102 · function

```
int_type_of<Source>::type boost::iostreams::detail::buffer::fill(Source & src)
```

AST · строки 102–123

```
104 Объявляет — using namespace std;
105 Объявляет — std::streamsize keep;
106 Если ((keep = static_cast<std::streamsize>(eptr_ - ptr_)) > 0)
107   Вызывает traits_type::move( this->data(), ptr_, static_cast<size_t>(keep) )
112 Вызывает set(0, keep)
113 Объявляет — std::streamsize result = iostreams::read(src, this->data() + keep, this->size() - keep);
115 Если (result != -1)
116   Вызывает this->set(0, keep + result)
117 Возвращает result == -1 ? traits_type::eof() : result == 0 ? traits_type::would_block() : traits_type::good()
```

<a id="sym-1677464"></a>

## boost::iostreams::detail::buffer::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 127 · function

```
bool boost::iostreams::detail::buffer::flush(Sink & dest)
```

AST · строки 127–139

```
129 Объявляет — using namespace std;
130 Объявляет — std::streamsize amt = static_cast<std::streamsize>(eptr_ - ptr_);
131 Объявляет — std::streamsize result = iostreams::write_if(dest, ptr_, amt);
132 Если (result < amt)
133   Вызывает traits_type::move( this->data(), ptr_ + static_cast<size_t>(result), static_cast<size_t>(amt - result) )
137 Вызывает this->set(0, amt - result)
138 Возвращает result != 0
```

<a id="sym-1677465"></a>

## boost::iostreams::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 145 · function

```
void boost::iostreams::detail::swap(buffer<Ch,Alloc> & lhs,buffer<Ch,Alloc> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 145–146

```
146 Вызывает lhs.swap(rhs)
```

<a id="sym-1677466"></a>

## boost::iostreams::detail::basic_buffer::basic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 151 · function

```
boost::iostreams::detail::basic_buffer::basic_buffer()
```

AST · строки 151–151

```
151 Инициализирует — : buf_(0), size_(0)
151 Пустое тело функции.
```

<a id="sym-1677467"></a>

## boost::iostreams::detail::basic_buffer::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 154 · function

```
Ch * boost::iostreams::detail::basic_buffer::allocate(std::streamsize buffer_size)
```

AST с фрагментами · строки 154–164

```
156 Ветка препроцессора — #if defined(BOOST_NO_CXX11_ALLOCATOR) || defined(BOOST_NO_STD_ALLOCATOR)
157   Возвращает static_cast<Ch*>(allocator_type().allocate( static_cast<BOOST_DEDUCED_TYPENAME Alloc::size_type>(buffer_size), 0))
159   Ветка препроцессора — #else
160     Объявляет — allocator_type alloc;
161     Возвращает static_cast<Ch*>(allocator_traits::allocate(alloc, static_cast<BOOST_DEDUCED_TYPENAME allocator_traits::size_type>(buffer_size)))
```

<a id="sym-1677468"></a>

## boost::iostreams::detail::basic_buffer::basic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 167 · function

```
boost::iostreams::detail::basic_buffer::basic_buffer(std::streamsize buffer_size)
```

AST · строки 167–170

```
168 Инициализирует — : buf_(allocate(buffer_size)), size_(buffer_size)
170 Пустое тело функции.
```

<a id="sym-1677469"></a>

## boost::iostreams::detail::basic_buffer::~basic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 173 · function

```
boost::iostreams::detail::basic_buffer::~basic_buffer()
```

AST с фрагментами · строки 173–185

```
175 Если (buf_)
176   Ветка препроцессора — #if defined(BOOST_NO_CXX11_ALLOCATOR) || defined(BOOST_NO_STD_ALLOCATOR)
177     Вызывает allocator_type().deallocate(buf_, static_cast<BOOST_DEDUCED_TYPENAME Alloc::size_type>(size_))
179     Ветка препроцессора — #else
180       Объявляет — allocator_type alloc;
181       Вызывает allocator_traits::deallocate(alloc, buf_, static_cast<BOOST_DEDUCED_TYPENAME allocator_traits::size_type>(size_))
```

<a id="sym-1677470"></a>

## boost::iostreams::detail::basic_buffer::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 188 · function

```
void boost::iostreams::detail::basic_buffer::resize(std::streamsize buffer_size)
```

AST · строки 188–195

```
190 Если (size_ != buffer_size)
191   Объявляет — basic_buffer<Ch, Alloc> temp(buffer_size);
192   Вызывает std::swap(size_, temp.size_)
193   Вызывает std::swap(buf_, temp.buf_)
```

<a id="sym-1677471"></a>

## boost::iostreams::detail::basic_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 198 · function

```
void boost::iostreams::detail::basic_buffer::swap(basic_buffer & rhs)
```

AST · строки 198–202

```
200 Вызывает std::swap(buf_, rhs.buf_)
201 Вызывает std::swap(size_, rhs.size_)
```

<a id="sym-1677472"></a>

## boost::iostreams::detail::buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 207 · function

```
boost::iostreams::detail::buffer::buffer(std::streamsize buffer_size)
```

AST · строки 207–208

```
208 Инициализирует — : basic_buffer<Ch, Alloc>(buffer_size), ptr_(data()), eptr_(data() + buffer_size)
208 Пустое тело функции.
```

<a id="sym-1677473"></a>

## boost::iostreams::detail::buffer::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 211 · function

```
void boost::iostreams::detail::buffer::set(std::streamsize ptr,std::streamsize end)
```

AST · строки 211–215

```
213 Записывает в ptr_ значение data() + ptr
214 Записывает в eptr_ значение data() + end
```

<a id="sym-1677474"></a>

## boost::iostreams::detail::buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/buffer.hpp, строка 218 · function

```
void boost::iostreams::detail::buffer::swap(buffer & rhs)
```

AST · строки 218–223

```
220 Вызывает base::swap(rhs)
221 Вызывает std::swap(ptr_, rhs.ptr_)
222 Вызывает std::swap(eptr_, rhs.eptr_)
```

<a id="sym-1677475"></a>

## boost::iostreams::detail::char_traits::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/char_traits.hpp, строка 43 · function

```
int boost::iostreams::detail::char_traits::compare(const char * lhs,const char * rhs,std::size_t n)
```

Возвращает результат std::strncmp с аргументами lhs, rhs, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–44

```
44 Возвращает std::strncmp(lhs, rhs, n)
```

<a id="sym-1677476"></a>

## boost::iostreams::detail::char_traits::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/char_traits.hpp, строка 45 · function

```
char * boost::iostreams::detail::char_traits::copy(char * dest,const char * src,std::size_t n)
```

AST · строки 45–46

```
46 Возвращает static_cast<char*>(std::memcpy(dest, src, n))
```

<a id="sym-1677477"></a>

## boost::iostreams::detail::char_traits::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/char_traits.hpp, строка 47 · function

```
char * boost::iostreams::detail::char_traits::move(char * dest,const char * src,std::size_t n)
```

AST · строки 47–48

```
48 Возвращает static_cast<char*>(std::memmove(dest, src, n))
```

<a id="sym-1677478"></a>

## boost::iostreams::detail::char_traits::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/char_traits.hpp, строка 49 · function

```
const char * boost::iostreams::detail::char_traits::find(const char * s,std::size_t n,const char & c)
```

AST · строки 49–50

```
50 Возвращает (const char*) (const void*) std::memchr(s, c, n)
```

<a id="sym-1677479"></a>

## boost::iostreams::detail::char_traits::to_char_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/char_traits.hpp, строка 51 · function

```
char boost::iostreams::detail::char_traits::to_char_type(const int & c)
```

AST · строки 51–51

```
51 Возвращает c
```

<a id="sym-1677480"></a>

## boost::iostreams::detail::char_traits::to_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/char_traits.hpp, строка 52 · function

```
int boost::iostreams::detail::char_traits::to_int_type(const char & c)
```

AST · строки 52–52

```
52 Возвращает c
```

<a id="sym-1677481"></a>

## boost::iostreams::detail::char_traits::eq_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/char_traits.hpp, строка 53 · function

```
bool boost::iostreams::detail::char_traits::eq_int_type(const int & lhs,const int & rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 53–54

```
54 Возвращает lhs == rhs
```

<a id="sym-1677482"></a>

## boost::iostreams::detail::char_traits::eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/char_traits.hpp, строка 55 · function

```
int boost::iostreams::detail::char_traits::eof()
```

AST · строки 55–55

```
55 Возвращает EOF
```

<a id="sym-1677483"></a>

## boost::iostreams::detail::char_traits::not_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/char_traits.hpp, строка 56 · function

```
int boost::iostreams::detail::char_traits::not_eof(const int & c)
```

AST · строки 56–56

```
56 Возвращает c != EOF ? c : '\n'
```

<a id="sym-1677484"></a>

## boost::iostreams::detail::codecvt_impl::codecvt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 85 · function

```
boost::iostreams::detail::codecvt_impl::codecvt_impl(std::size_t refs=0)
```

AST · строки 85–85

```
85 Инициализирует — : std::locale::facet(refs)
85 Пустое тело функции.
```

<a id="sym-1677485"></a>

## boost::iostreams::detail::codecvt_impl::in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 88 · function

```
std::codecvt_base::result boost::iostreams::detail::codecvt_impl::in(State & state,const Extern * first1,const Extern * last1,const Extern * & next1,Intern * first2,Intern * last2,Intern * & next2) const
```

Возвращает результат do_in с аргументами state, first1, last1, next1, first2, last2, next2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–93

```
92 Возвращает do_in(state, first1, last1, next1, first2, last2, next2)
```

<a id="sym-1677486"></a>

## boost::iostreams::detail::codecvt_impl::out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 96 · function

```
std::codecvt_base::result boost::iostreams::detail::codecvt_impl::out(State & state,const Intern * first1,const Intern * last1,const Intern * & next1,Extern * first2,Extern * last2,Extern * & next2) const
```

Возвращает результат do_out с аргументами state, first1, last1, next1, first2, last2, next2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–101

```
100 Возвращает do_out(state, first1, last1, next1, first2, last2, next2)
```

<a id="sym-1677487"></a>

## boost::iostreams::detail::codecvt_impl::unshift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 104 · function

```
std::codecvt_base::result boost::iostreams::detail::codecvt_impl::unshift(State & state,Extern * first2,Extern * last2,Extern * & next2) const
```

Возвращает результат do_unshift с аргументами state, first2, last2, next2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает do_unshift(state, first2, last2, next2)
```

<a id="sym-1677488"></a>

## boost::iostreams::detail::codecvt_impl::always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 109 · function

```
bool boost::iostreams::detail::codecvt_impl::always_noconv() const
```

Возвращает результат do_always_noconv без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает do_always_noconv()
```

<a id="sym-1677489"></a>

## boost::iostreams::detail::codecvt_impl::max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 111 · function

```
int boost::iostreams::detail::codecvt_impl::max_length() const
```

Возвращает результат do_max_length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает do_max_length()
```

<a id="sym-1677490"></a>

## boost::iostreams::detail::codecvt_impl::encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 113 · function

```
int boost::iostreams::detail::codecvt_impl::encoding() const
```

Возвращает результат do_encoding без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает do_encoding()
```

<a id="sym-1677491"></a>

## boost::iostreams::detail::codecvt_impl::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 115 · function

```
int boost::iostreams::detail::codecvt_impl::length(BOOST_IOSTREAMS_CODECVT_CV_QUALIFIER State & state,const Extern * first1,const Extern * last1,std::size_t len2) const
```

Возвращает результат do_length с аргументами state, first1, last1, len2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–120

```
119 Возвращает do_length(state, first1, last1, len2)
```

<a id="sym-1677492"></a>

## boost::iostreams::detail::codecvt_impl::do_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 123 · function

```
std::codecvt_base::result boost::iostreams::detail::codecvt_impl::do_in(State &,const Extern *,const Extern *,const Extern * &,Intern *,Intern *,Intern * &) const
```

AST · строки 123–127

```
126 Возвращает std::codecvt_base::noconv
```

<a id="sym-1677493"></a>

## boost::iostreams::detail::codecvt_impl::do_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 130 · function

```
std::codecvt_base::result boost::iostreams::detail::codecvt_impl::do_out(State &,const Intern *,const Intern *,const Intern * &,Extern *,Extern *,Extern * &) const
```

AST · строки 130–134

```
133 Возвращает std::codecvt_base::noconv
```

<a id="sym-1677494"></a>

## boost::iostreams::detail::codecvt_impl::do_unshift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 137 · function

```
std::codecvt_base::result boost::iostreams::detail::codecvt_impl::do_unshift(State &,Extern *,Extern *,Extern * &) const
```

AST · строки 137–140

```
139 Возвращает std::codecvt_base::ok
```

<a id="sym-1677495"></a>

## boost::iostreams::detail::codecvt_impl::do_always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 142 · function

```
bool boost::iostreams::detail::codecvt_impl::do_always_noconv() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-1677496"></a>

## boost::iostreams::detail::codecvt_impl::do_max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 144 · function

```
int boost::iostreams::detail::codecvt_impl::do_max_length() const
```

AST · строки 144–144

```
144 Возвращает 1
```

<a id="sym-1677497"></a>

## boost::iostreams::detail::codecvt_impl::do_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 146 · function

```
int boost::iostreams::detail::codecvt_impl::do_encoding() const
```

AST · строки 146–146

```
146 Возвращает 1
```

<a id="sym-1677498"></a>

## boost::iostreams::detail::codecvt_impl::do_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 148 · function

```
int boost::iostreams::detail::codecvt_impl::do_length(BOOST_IOSTREAMS_CODECVT_CV_QUALIFIER State &,const Extern * first1,const Extern * last1,std::size_t len2) const
```

AST · строки 148–153

```
152 Возвращает (std::min)(static_cast<std::size_t>(last1 - first1), len2)
```

<a id="sym-1677499"></a>

## boost::iostreams::detail::codecvt_helper::codecvt_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 198 · function

```
boost::iostreams::detail::codecvt_helper::codecvt_helper(std::size_t refs=0)
```

Границы Ctags · строки 198–204

```
204 Пустое тело функции.
```

<a id="sym-1677500"></a>

## boost::iostreams::detail::codecvt_helper::max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 206 · function

```
int boost::iostreams::detail::codecvt_helper::max_length() const
```

Возвращает результат do_max_length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает do_max_length()
```

<a id="sym-1677501"></a>

## boost::iostreams::detail::codecvt_helper::do_max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_helper.hpp, строка 208 · function

```
int boost::iostreams::detail::codecvt_helper::do_max_length() const
```

AST · строки 208–208

```
208 Возвращает 1
```

<a id="sym-1677502"></a>

## boost::iostreams::detail::codecvt_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_holder.hpp, строка 33 · function

```
const codecvt_type & boost::iostreams::detail::codecvt_holder::get() const
```

Границы Ctags · строки 33–33

```
33 Возвращает codecvt_
```

<a id="sym-1677503"></a>

## boost::iostreams::detail::codecvt_holder::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_holder.hpp, строка 34 · function

```
void boost::iostreams::detail::codecvt_holder::imbue(const std::locale &)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1677504"></a>

## boost::iostreams::detail::codecvt_holder::codecvt_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_holder.hpp, строка 41 · function

```
boost::iostreams::detail::codecvt_holder::codecvt_holder()
```

Передаёт управление reset_codecvt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает reset_codecvt()
```

<a id="sym-1677505"></a>

## boost::iostreams::detail::codecvt_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_holder.hpp, строка 42 · function

```
const codecvt_type & boost::iostreams::detail::codecvt_holder::get() const
```

Границы Ctags · строки 42–42

```
42 Возвращает *codecvt_
```

<a id="sym-1677506"></a>

## boost::iostreams::detail::codecvt_holder::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_holder.hpp, строка 43 · function

```
void boost::iostreams::detail::codecvt_holder::imbue(const std::locale & loc)
```

AST · строки 43–47

```
45 Записывает в loc_ значение loc
46 Вызывает reset_codecvt()
```

<a id="sym-1677507"></a>

## boost::iostreams::detail::codecvt_holder::reset_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/codecvt_holder.hpp, строка 48 · function

```
void boost::iostreams::detail::codecvt_holder::reset_codecvt()
```

AST · строки 48–56

```
50 Объявляет — using namespace std;
51 Ветка препроцессора — #ifndef BOOST_HAS_MACRO_USE_FACET
52   Записывает в codecvt_ значение & use_facet< codecvt_type >(loc_)
53   Ветка препроцессора — #else
54     Записывает в codecvt_ значение & _USE(loc_, codecvt_type)
```

<a id="sym-1677508"></a>

## boost::iostreams::detail::counted_array_source::counted_array_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/counted_array.hpp, строка 25 · function

```
boost::iostreams::detail::counted_array_source::counted_array_source(const Ch * buf,std::streamsize size)
```

AST · строки 25–27

```
26 Инициализирует — : buf_(buf), ptr_(0), end_(size)
27 Пустое тело функции.
```

<a id="sym-1677509"></a>

## boost::iostreams::detail::counted_array_source::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/counted_array.hpp, строка 28 · function

```
std::streamsize boost::iostreams::detail::counted_array_source::read(Ch * s,std::streamsize n)
```

AST · строки 28–39

```
30 Объявляет — using namespace std;
31 Объявляет — streamsize result = (std::min)(n, end_ - ptr_);
32 Вызывает char_traits<char_type>::copy( s, buf_ + ptr_, static_cast<size_t>(result) )
37 Обновляет ptr_ операцией += с result
38 Возвращает result
```

<a id="sym-1677510"></a>

## boost::iostreams::detail::counted_array_source::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/counted_array.hpp, строка 40 · function

```
std::streamsize boost::iostreams::detail::counted_array_source::count() const
```

AST · строки 40–40

```
40 Возвращает ptr_
```

<a id="sym-1677511"></a>

## boost::iostreams::detail::counted_array_sink::counted_array_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/counted_array.hpp, строка 51 · function

```
boost::iostreams::detail::counted_array_sink::counted_array_sink(Ch * buf,std::streamsize size)
```

AST · строки 51–53

```
52 Инициализирует — : buf_(buf), ptr_(0), end_(size)
53 Пустое тело функции.
```

<a id="sym-1677512"></a>

## boost::iostreams::detail::counted_array_sink::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/counted_array.hpp, строка 54 · function

```
std::streamsize boost::iostreams::detail::counted_array_sink::write(const Ch * s,std::streamsize n)
```

AST · строки 54–65

```
56 Объявляет — using namespace std;
57 Объявляет — std::streamsize result = (std::min)(n, end_ - ptr_);
58 Вызывает char_traits<char_type>::copy( buf_ + ptr_, s, static_cast<size_t>(result) )
63 Обновляет ptr_ операцией += с result
64 Возвращает result
```

<a id="sym-1677513"></a>

## boost::iostreams::detail::counted_array_sink::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/counted_array.hpp, строка 66 · function

```
std::streamsize boost::iostreams::detail::counted_array_sink::count() const
```

AST · строки 66–66

```
66 Возвращает ptr_
```

<a id="sym-1677514"></a>

## boost::iostreams::detail::current_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/current_directory.hpp, строка 39 · function

```
std::string boost::iostreams::detail::current_directory()
```

AST · строки 39–59

```
41 Ветка препроцессора — #ifdef BOOST_IOSTREAMS_WINDOWS
42   Объявляет — DWORD length;
43   Объявляет — basic_buffer<char> buf(MAX_PATH);
44   Цикл с условием — while (true)
45     Записывает в length значение ::GetCurrentDirectoryA(buf.size(), buf.data())
46     Если (!length)
47       Вызывает throw_system_failure("failed determining current directory")
48     Если (length < static_cast<DWORD>(buf.size()))
49       Выходит из ближайшего цикла или switch — break;
50     Вызывает buf.resize(buf.size() * 2)
52   Возвращает std::string(buf.data(), length)
53   Ветка препроцессора — #else // #ifdef BOOST_IOSTREAMS_WINDOWS
54     Объявляет — basic_buffer<char> buf(pathconf(".", _PC_PATH_MAX));
55     Если (!getcwd(buf.data(), static_cast<size_t>(buf.size())))
56       Вызывает throw_system_failure("failed determining current directory")
57     Возвращает std::string(buf.data())
```

<a id="sym-1677515"></a>

## boost::iostreams::detail::single_object_holder::single_object_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 43 · function

```
boost::iostreams::detail::single_object_holder::single_object_holder()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1677516"></a>

## boost::iostreams::detail::single_object_holder::single_object_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 44 · function

```
boost::iostreams::detail::single_object_holder::single_object_holder(param_type t)
```

AST · строки 44–44

```
44 Инициализирует — : first_(t)
44 Пустое тело функции.
```

<a id="sym-1677517"></a>

## boost::iostreams::detail::single_object_holder::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 45 · function

```
reference boost::iostreams::detail::single_object_holder::first()
```

AST · строки 45–45

```
45 Возвращает first_
```

<a id="sym-1677518"></a>

## boost::iostreams::detail::single_object_holder::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 46 · function

```
const_reference boost::iostreams::detail::single_object_holder::first() const
```

AST · строки 46–46

```
46 Возвращает first_
```

<a id="sym-1677519"></a>

## boost::iostreams::detail::single_object_holder::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 47 · function

```
reference boost::iostreams::detail::single_object_holder::second()
```

AST · строки 47–47

```
47 Возвращает first_
```

<a id="sym-1677520"></a>

## boost::iostreams::detail::single_object_holder::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 48 · function

```
const_reference boost::iostreams::detail::single_object_holder::second() const
```

AST · строки 48–48

```
48 Возвращает first_
```

<a id="sym-1677521"></a>

## boost::iostreams::detail::single_object_holder::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 49 · function

```
void boost::iostreams::detail::single_object_holder::swap(single_object_holder & o)
```

Передаёт управление std::swap с аргументами first_, o.first_. Сам вызов записан как отдельная инструкция.

AST · строки 49–50

```
50 Вызывает std::swap(first_, o.first_)
```

<a id="sym-1677522"></a>

## boost::iostreams::detail::double_object_holder::double_object_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 66 · function

```
boost::iostreams::detail::double_object_holder::double_object_holder()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1677523"></a>

## boost::iostreams::detail::double_object_holder::double_object_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 67 · function

```
boost::iostreams::detail::double_object_holder::double_object_holder(param_type t1,param_type t2)
```

AST · строки 67–68

```
68 Инициализирует — : first_(t1), second_(t2)
68 Пустое тело функции.
```

<a id="sym-1677524"></a>

## boost::iostreams::detail::double_object_holder::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 69 · function

```
reference boost::iostreams::detail::double_object_holder::first()
```

AST · строки 69–69

```
69 Возвращает first_
```

<a id="sym-1677525"></a>

## boost::iostreams::detail::double_object_holder::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 70 · function

```
const_reference boost::iostreams::detail::double_object_holder::first() const
```

AST · строки 70–70

```
70 Возвращает first_
```

<a id="sym-1677526"></a>

## boost::iostreams::detail::double_object_holder::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 71 · function

```
reference boost::iostreams::detail::double_object_holder::second()
```

AST · строки 71–71

```
71 Возвращает second_
```

<a id="sym-1677527"></a>

## boost::iostreams::detail::double_object_holder::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 72 · function

```
const_reference boost::iostreams::detail::double_object_holder::second() const
```

AST · строки 72–72

```
72 Возвращает second_
```

<a id="sym-1677528"></a>

## boost::iostreams::detail::double_object_holder::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 73 · function

```
void boost::iostreams::detail::double_object_holder::swap(double_object_holder & d)
```

AST · строки 73–77

```
75 Вызывает std::swap(first_, d.first_)
76 Вызывает std::swap(second_, d.second_)
```

<a id="sym-1677529"></a>

## boost::iostreams::detail::double_object::double_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 106 · function

```
boost::iostreams::detail::double_object::double_object()
```

AST · строки 106–106

```
106 Инициализирует — : base_type()
106 Пустое тело функции.
```

<a id="sym-1677530"></a>

## boost::iostreams::detail::double_object::double_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 107 · function

```
boost::iostreams::detail::double_object::double_object(param_type t1,param_type t2)
```

AST · строки 107–108

```
108 Инициализирует — : base_type(t1, t2)
108 Пустое тело функции.
```

<a id="sym-1677531"></a>

## boost::iostreams::detail::double_object::is_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/double_object.hpp, строка 109 · function

```
bool boost::iostreams::detail::double_object::is_double() const
```

AST · строки 109–109

```
109 Возвращает IsDouble::value
```

<a id="sym-1677532"></a>

## boost::iostreams::detail::cant_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/error.hpp, строка 19 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::cant_read()
```

Возвращает результат BOOST_IOSTREAMS_FAILURE с аргументами "no read access". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–20

```
20 Возвращает BOOST_IOSTREAMS_FAILURE("no read access")
```

<a id="sym-1677533"></a>

## boost::iostreams::detail::cant_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/error.hpp, строка 22 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::cant_write()
```

Возвращает результат BOOST_IOSTREAMS_FAILURE с аргументами "no write access". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–23

```
23 Возвращает BOOST_IOSTREAMS_FAILURE("no write access")
```

<a id="sym-1677534"></a>

## boost::iostreams::detail::cant_seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/error.hpp, строка 25 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::cant_seek()
```

Возвращает результат BOOST_IOSTREAMS_FAILURE с аргументами "no random access". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–26

```
26 Возвращает BOOST_IOSTREAMS_FAILURE("no random access")
```

<a id="sym-1677535"></a>

## boost::iostreams::detail::bad_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/error.hpp, строка 28 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::bad_read()
```

Возвращает результат BOOST_IOSTREAMS_FAILURE с аргументами "bad read". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–29

```
29 Возвращает BOOST_IOSTREAMS_FAILURE("bad read")
```

<a id="sym-1677536"></a>

## boost::iostreams::detail::bad_putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/error.hpp, строка 31 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::bad_putback()
```

Возвращает результат BOOST_IOSTREAMS_FAILURE с аргументами "putback buffer full". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–32

```
32 Возвращает BOOST_IOSTREAMS_FAILURE("putback buffer full")
```

<a id="sym-1677537"></a>

## boost::iostreams::detail::bad_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/error.hpp, строка 34 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::bad_write()
```

Возвращает результат BOOST_IOSTREAMS_FAILURE с аргументами "bad write". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–35

```
35 Возвращает BOOST_IOSTREAMS_FAILURE("bad write")
```

<a id="sym-1677538"></a>

## boost::iostreams::detail::write_area_exhausted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/error.hpp, строка 37 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::write_area_exhausted()
```

Возвращает результат BOOST_IOSTREAMS_FAILURE с аргументами "write area exhausted". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–38

```
38 Возвращает BOOST_IOSTREAMS_FAILURE("write area exhausted")
```

<a id="sym-1677539"></a>

## boost::iostreams::detail::bad_seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/error.hpp, строка 40 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::bad_seek()
```

Возвращает результат BOOST_IOSTREAMS_FAILURE с аргументами "bad seek". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–41

```
41 Возвращает BOOST_IOSTREAMS_FAILURE("bad seek")
```

<a id="sym-1677540"></a>

## boost::iostreams::detail::execute_traits_impl::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/execute.hpp, строка 53 · function

```
Result boost::iostreams::detail::execute_traits_impl::execute(Op op)
```

Возвращает результат op без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает op()
```

<a id="sym-1677541"></a>

## boost::iostreams::detail::execute_traits_impl::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/execute.hpp, строка 62 · function

```
int boost::iostreams::detail::execute_traits_impl::execute(Op op)
```

AST · строки 62–62

```
62 Вызывает op()
62 Возвращает 0
```

<a id="sym-1677542"></a>

## boost::iostreams::detail::execute_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/execute.hpp, строка 83 · function

```
execute_traits<Op>::result_type boost::iostreams::detail::execute_all(Op op)
```

AST · строки 83–86

```
85 Возвращает execute_traits<Op>::execute(op)
```

<a id="sym-1677543"></a>

## boost::iostreams::detail::execute_foreach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/execute.hpp, строка 116 · function

```
Op boost::iostreams::detail::execute_foreach(InIt first,InIt last,Op op)
```

AST · строки 116–131

```
118 Если (first == last)
119   Возвращает op
120 Защищённый блок — try
121   Вызывает op(*first)
122   Обработчик исключения — catch (...)
123     Защищённый блок — try
124       Операция — ++first
125       Вызывает boost::iostreams::detail::execute_foreach(first, last, op)
126       Обработчик исключения — catch (...)
127     Выбрасывает исключение — throw;
129 Операция — ++first
130 Возвращает boost::iostreams::detail::execute_foreach(first, last, op)
```

<a id="sym-1677544"></a>

## boost::iostreams::detail::device_close_operation::device_close_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 36 · function

```
boost::iostreams::detail::device_close_operation::device_close_operation(T & t,BOOST_IOS::openmode which)
```

AST · строки 36–38

```
37 Инициализирует — : t_(t), which_(which)
38 Пустое тело функции.
```

<a id="sym-1677545"></a>

## boost::iostreams::detail::device_close_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 39 · function

```
void boost::iostreams::detail::device_close_operation::operator ()() const
```

Передаёт управление boost::iostreams::close с аргументами t_, which_. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает boost::iostreams::close(t_, which_)
```

<a id="sym-1677546"></a>

## boost::iostreams::detail::device_close_operation::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 41 · prototype

```
boost::iostreams::detail::device_close_operation::BOOST_DELETED_FUNCTION(device_close_operation & operator=(const device_close_operation &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1677547"></a>

## boost::iostreams::detail::filter_close_operation::filter_close_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 50 · function

```
boost::iostreams::detail::filter_close_operation::filter_close_operation(T & t,Sink & snk,BOOST_IOS::openmode which)
```

AST · строки 50–52

```
51 Инициализирует — : t_(t), snk_(snk), which_(which)
52 Пустое тело функции.
```

<a id="sym-1677548"></a>

## boost::iostreams::detail::filter_close_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 53 · function

```
void boost::iostreams::detail::filter_close_operation::operator ()() const
```

Передаёт управление boost::iostreams::close с аргументами t_, snk_, which_. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает boost::iostreams::close(t_, snk_, which_)
```

<a id="sym-1677549"></a>

## boost::iostreams::detail::filter_close_operation::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 55 · prototype

```
boost::iostreams::detail::filter_close_operation::BOOST_DELETED_FUNCTION(filter_close_operation & operator=(const filter_close_operation &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1677550"></a>

## boost::iostreams::detail::call_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 63 · function

```
device_close_operation<T> boost::iostreams::detail::call_close(T & t,BOOST_IOS::openmode which)
```

AST · строки 63–64

```
64 Возвращает device_close_operation<T>(t, which)
```

<a id="sym-1677551"></a>

## boost::iostreams::detail::call_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 68 · function

```
filter_close_operation<T,Sink> boost::iostreams::detail::call_close(T & t,Sink & snk,BOOST_IOS::openmode which)
```

AST · строки 68–69

```
69 Возвращает filter_close_operation<T, Sink>(t, snk, which)
```

<a id="sym-1677552"></a>

## boost::iostreams::detail::device_close_all_operation::device_close_all_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 78 · function

```
boost::iostreams::detail::device_close_all_operation::device_close_all_operation(T & t)
```

AST · строки 78–78

```
78 Инициализирует — : t_(t)
78 Пустое тело функции.
```

<a id="sym-1677553"></a>

## boost::iostreams::detail::device_close_all_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 79 · function

```
void boost::iostreams::detail::device_close_all_operation::operator ()() const
```

Передаёт управление detail::close_all с аргументами t_. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает detail::close_all(t_)
```

<a id="sym-1677554"></a>

## boost::iostreams::detail::device_close_all_operation::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 81 · prototype

```
boost::iostreams::detail::device_close_all_operation::BOOST_DELETED_FUNCTION(device_close_all_operation & operator=(const device_close_all_operation &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1677555"></a>

## boost::iostreams::detail::filter_close_all_operation::filter_close_all_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 89 · function

```
boost::iostreams::detail::filter_close_all_operation::filter_close_all_operation(T & t,Sink & snk)
```

AST · строки 89–89

```
89 Инициализирует — : t_(t), snk_(snk)
89 Пустое тело функции.
```

<a id="sym-1677556"></a>

## boost::iostreams::detail::filter_close_all_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 90 · function

```
void boost::iostreams::detail::filter_close_all_operation::operator ()() const
```

Передаёт управление detail::close_all с аргументами t_, snk_. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает detail::close_all(t_, snk_)
```

<a id="sym-1677557"></a>

## boost::iostreams::detail::filter_close_all_operation::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 92 · prototype

```
boost::iostreams::detail::filter_close_all_operation::BOOST_DELETED_FUNCTION(filter_close_all_operation & operator=(const filter_close_all_operation &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1677558"></a>

## boost::iostreams::detail::call_close_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 98 · function

```
device_close_all_operation<T> boost::iostreams::detail::call_close_all(T & t)
```

AST · строки 98–99

```
99 Возвращает device_close_all_operation<T>(t)
```

<a id="sym-1677559"></a>

## boost::iostreams::detail::call_close_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 103 · function

```
filter_close_all_operation<T,Sink> boost::iostreams::detail::call_close_all(T & t,Sink & snk)
```

AST · строки 103–104

```
104 Возвращает filter_close_all_operation<T, Sink>(t, snk)
```

<a id="sym-1677560"></a>

## boost::iostreams::detail::member_close_operation::member_close_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 113 · function

```
boost::iostreams::detail::member_close_operation::member_close_operation(T & t,BOOST_IOS::openmode which)
```

AST · строки 113–115

```
114 Инициализирует — : t_(t), which_(which)
115 Пустое тело функции.
```

<a id="sym-1677561"></a>

## boost::iostreams::detail::member_close_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 116 · function

```
void boost::iostreams::detail::member_close_operation::operator ()() const
```

Передаёт управление t_.close с аргументами which_. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает t_.close(which_)
```

<a id="sym-1677562"></a>

## boost::iostreams::detail::member_close_operation::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 118 · prototype

```
boost::iostreams::detail::member_close_operation::BOOST_DELETED_FUNCTION(member_close_operation & operator=(const member_close_operation &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1677563"></a>

## boost::iostreams::detail::call_member_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 124 · function

```
member_close_operation<T> boost::iostreams::detail::call_member_close(T & t,BOOST_IOS::openmode which)
```

AST · строки 124–125

```
125 Возвращает member_close_operation<T>(t, which)
```

<a id="sym-1677564"></a>

## boost::iostreams::detail::reset_operation::reset_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 133 · function

```
boost::iostreams::detail::reset_operation::reset_operation(T & t)
```

AST · строки 133–133

```
133 Инициализирует — : t_(t)
133 Пустое тело функции.
```

<a id="sym-1677565"></a>

## boost::iostreams::detail::reset_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 134 · function

```
void boost::iostreams::detail::reset_operation::operator ()() const
```

Передаёт управление t_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–134

```
134 Вызывает t_.reset()
```

<a id="sym-1677566"></a>

## boost::iostreams::detail::reset_operation::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 136 · prototype

```
boost::iostreams::detail::reset_operation::BOOST_DELETED_FUNCTION(reset_operation & operator=(const reset_operation &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1677567"></a>

## boost::iostreams::detail::call_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 141 · function

```
reset_operation<T> boost::iostreams::detail::call_reset(T & t)
```

AST · строки 141–141

```
141 Возвращает reset_operation<T>(t)
```

<a id="sym-1677568"></a>

## boost::iostreams::detail::clear_flags_operation::clear_flags_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 149 · function

```
boost::iostreams::detail::clear_flags_operation::clear_flags_operation(T & t)
```

AST · строки 149–149

```
149 Инициализирует — : t_(t)
149 Пустое тело функции.
```

<a id="sym-1677569"></a>

## boost::iostreams::detail::clear_flags_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 150 · function

```
void boost::iostreams::detail::clear_flags_operation::operator ()() const
```

Выполняет присваивание t_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–150

```
150 Записывает в t_ значение 0
```

<a id="sym-1677570"></a>

## boost::iostreams::detail::clear_flags_operation::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 152 · prototype

```
boost::iostreams::detail::clear_flags_operation::BOOST_DELETED_FUNCTION(clear_flags_operation & operator=(const clear_flags_operation &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1677571"></a>

## boost::iostreams::detail::clear_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 157 · function

```
clear_flags_operation<T> boost::iostreams::detail::clear_flags(T & t)
```

AST · строки 157–158

```
158 Возвращает clear_flags_operation<T>(t)
```

<a id="sym-1677572"></a>

## boost::iostreams::detail::flush_buffer_operation::flush_buffer_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 167 · function

```
boost::iostreams::detail::flush_buffer_operation::flush_buffer_operation(Buffer & buf,Device & dev,bool flush)
```

AST · строки 167–169

```
168 Инициализирует — : buf_(buf), dev_(dev), flush_(flush)
169 Пустое тело функции.
```

<a id="sym-1677573"></a>

## boost::iostreams::detail::flush_buffer_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 170 · function

```
void boost::iostreams::detail::flush_buffer_operation::operator ()() const
```

AST · строки 170–174

```
172 Если (flush_)
173   Вызывает buf_.flush(dev_)
```

<a id="sym-1677574"></a>

## boost::iostreams::detail::flush_buffer_operation::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 176 · prototype

```
boost::iostreams::detail::flush_buffer_operation::BOOST_DELETED_FUNCTION(flush_buffer_operation & operator=(const flush_buffer_operation &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1677575"></a>

## boost::iostreams::detail::flush_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/functional.hpp, строка 184 · function

```
flush_buffer_operation<Buffer,Device> boost::iostreams::detail::flush_buffer(Buffer & buf,Device & dev,bool flush)
```

AST · строки 184–185

```
185 Возвращает flush_buffer_operation<Buffer, Device>(buf, dev, flush)
```

<a id="sym-1677576"></a>

## boost::iostreams::detail::is_dereferenceable_::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/is_dereferenceable.hpp, строка 35 · prototype

```
boost::iostreams::detail::is_dereferenceable_::any::any(T const &)
```

Комментарий исходника

```
any soaks up implicit conversions and makes the following
operator* less-preferred than any other such operator that
might be found via ADL.
```

<a id="sym-1677577"></a>

## boost::iostreams::detail::is_dereferenceable_::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/is_dereferenceable.hpp, строка 38 · prototype

```
tag boost::iostreams::detail::is_dereferenceable_::operator *(any const &)
```

Комментарий исходника

```
This is a last-resort operator* for when none other is found
```

<a id="sym-1677578"></a>

## boost::iostreams::detail::is_dereferenceable_::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/is_dereferenceable.hpp, строка 44 · prototype

```
tag boost::iostreams::detail::is_dereferenceable_::operator ,(tag,int)
```

Комментарий исходника

```
In case an operator++ is found that returns void, we'll use ++x,0
```

<a id="sym-1677579"></a>

## boost::iostreams::detail::is_dereferenceable_::check_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/is_dereferenceable.hpp, строка 49 · prototype

```
char (&)[2] boost::iostreams::detail::is_dereferenceable_::check_increment(tag)
```

Комментарий исходника

```
two check overloads help us identify which operator++ was picked
```

<a id="sym-1677580"></a>

## boost::iostreams::detail::is_dereferenceable_::check_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/is_dereferenceable.hpp, строка 52 · prototype

```
char boost::iostreams::detail::is_dereferenceable_::check_increment(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677581"></a>

## boost::iostreams::detail::is_dereferenceable_::impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/is_dereferenceable.hpp, строка 59 · prototype

```
boost::iostreams::detail::is_dereferenceable_::impl::BOOST_STATIC_CONSTANT(bool,value=sizeof (is_dereferenceable_::check_increment (BOOST_comma (* x,0)))==1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1677582"></a>

## boost::iostreams::detail::newline::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/newline.hpp, строка 22 · prototype

```
boost::iostreams::detail::newline::BOOST_STATIC_CONSTANT(char,value='\n')
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1677583"></a>

## boost::iostreams::detail::newline::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/newline.hpp, строка 27 · prototype

```
boost::iostreams::detail::newline::BOOST_STATIC_CONSTANT(wchar_t,value=L'\n')
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1677584"></a>

## boost::iostreams::detail::aligned_storage::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 42 · function

```
void const * boost::iostreams::detail::aligned_storage::address() const
```

AST · строки 42–42

```
42 Возвращает &dummy_.data[0]
```

<a id="sym-1677585"></a>

## boost::iostreams::detail::aligned_storage::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 43 · function

```
void * boost::iostreams::detail::aligned_storage::address()
```

AST · строки 43–43

```
43 Возвращает &dummy_.data[0]
```

<a id="sym-1677586"></a>

## boost::iostreams::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 50 · function

```
boost::iostreams::detail::optional::optional()
```

AST · строки 50–50

```
50 Инициализирует — : initialized_(false)
50 Пустое тело функции.
```

<a id="sym-1677587"></a>

## boost::iostreams::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 51 · function

```
boost::iostreams::detail::optional::optional(const T & t)
```

AST · строки 51–51

```
51 Инициализирует — : initialized_(false)
51 Вызывает reset(t)
```

<a id="sym-1677588"></a>

## boost::iostreams::detail::optional::~optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 52 · function

```
boost::iostreams::detail::optional::~optional()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает reset()
```

<a id="sym-1677589"></a>

## boost::iostreams::detail::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 53 · function

```
T & boost::iostreams::detail::optional::operator *()
```

Границы Ctags · строки 53–57

```
55 Вызывает BOOST_ASSERT(initialized_)
56 Возвращает *static_cast<T*>(address())
```

<a id="sym-1677590"></a>

## boost::iostreams::detail::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 58 · function

```
const T & boost::iostreams::detail::optional::operator *() const
```

Границы Ctags · строки 58–62

```
60 Вызывает BOOST_ASSERT(initialized_)
61 Возвращает *static_cast<const T*>(address())
```

<a id="sym-1677591"></a>

## boost::iostreams::detail::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 63 · function

```
T * boost::iostreams::detail::optional::operator ->()
```

AST · строки 63–67

```
65 Вызывает BOOST_ASSERT(initialized_)
66 Возвращает static_cast<T*>(address())
```

<a id="sym-1677592"></a>

## boost::iostreams::detail::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 68 · function

```
const T * boost::iostreams::detail::optional::operator ->() const
```

AST · строки 68–72

```
70 Вызывает BOOST_ASSERT(initialized_)
71 Возвращает static_cast<const T*>(address())
```

<a id="sym-1677593"></a>

## boost::iostreams::detail::optional::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 73 · function

```
T * boost::iostreams::detail::optional::get()
```

AST · строки 73–77

```
75 Вызывает BOOST_ASSERT(initialized_)
76 Возвращает static_cast<T*>(address())
```

<a id="sym-1677594"></a>

## boost::iostreams::detail::optional::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 78 · function

```
const T * boost::iostreams::detail::optional::get() const
```

AST · строки 78–82

```
80 Вызывает BOOST_ASSERT(initialized_)
81 Возвращает static_cast<const T*>(address())
```

<a id="sym-1677595"></a>

## boost::iostreams::detail::optional::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 83 · function

```
void boost::iostreams::detail::optional::reset()
```

AST с фрагментами · строки 83–96

```
85 Если (initialized_)
86   Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x564)) || \
89     Объявляет — T* t = static_cast<T*>(address());
90     Вызывает t->~T()
91     Ветка препроцессора — #else
92       Вызывает static_cast<T*>(address())->T::~T()
94   Записывает в initialized_ значение false
```

<a id="sym-1677596"></a>

## boost::iostreams::detail::optional::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 97 · function

```
void boost::iostreams::detail::optional::reset(const T & t)
```

AST · строки 97–102

```
99 Вызывает reset()
100 Операция — new (address()) T(t)
101 Записывает в initialized_ значение true
```

<a id="sym-1677597"></a>

## boost::iostreams::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 104 · prototype

```
boost::iostreams::detail::optional::optional(const optional &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677598"></a>

## boost::iostreams::detail::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 105 · prototype

```
optional & boost::iostreams::detail::optional::operator =(const optional &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677599"></a>

## boost::iostreams::detail::optional::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 106 · function

```
void * boost::iostreams::detail::optional::address()
```

Применяет унарный оператор & к storage_ и возвращает результат.

AST · строки 106–106

```
106 Возвращает &storage_
```

<a id="sym-1677600"></a>

## boost::iostreams::detail::optional::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/optional.hpp, строка 107 · function

```
const void * boost::iostreams::detail::optional::address() const
```

Применяет унарный оператор & к storage_ и возвращает результат.

AST · строки 107–107

```
107 Возвращает &storage_
```

<a id="sym-1677601"></a>

## boost::iostreams::detail::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 46 · function

```
boost::iostreams::detail::path::path()
```

AST · строки 46–46

```
46 Инициализирует — : narrow_(), wide_(), is_wide_(false)
46 Пустое тело функции.
```

<a id="sym-1677602"></a>

## boost::iostreams::detail::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 49 · function

```
boost::iostreams::detail::path::path(const std::string & p)
```

AST · строки 49–49

```
49 Инициализирует — : narrow_(p), wide_(), is_wide_(false)
49 Пустое тело функции.
```

<a id="sym-1677603"></a>

## boost::iostreams::detail::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 52 · function

```
boost::iostreams::detail::path::path(const char * p)
```

AST · строки 52–52

```
52 Инициализирует — : narrow_(p), wide_(), is_wide_(false)
52 Пустое тело функции.
```

<a id="sym-1677604"></a>

## boost::iostreams::detail::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 57 · function

```
boost::iostreams::detail::path::path(const Path & p,typename Path::external_string_type * =0)
```

AST · строки 57–60

```
59 Вызывает init(p.external_file_string())
```

<a id="sym-1677605"></a>

## boost::iostreams::detail::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 64 · function

```
boost::iostreams::detail::path::path(const Path & p,typename Path::codecvt_type * =0)
```

AST · строки 64–67

```
66 Вызывает init(p.native())
```

<a id="sym-1677606"></a>

## boost::iostreams::detail::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 70 · function

```
boost::iostreams::detail::path::path(const path & p)
```

AST · строки 70–72

```
71 Инициализирует — : narrow_(p.narrow_), wide_(p.wide_), is_wide_(p.is_wide_)
72 Пустое тело функции.
```

<a id="sym-1677607"></a>

## boost::iostreams::detail::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 75 · function

```
path & boost::iostreams::detail::path::operator =(const path & p)
```

Границы Ctags · строки 75–81

```
77 Записывает в narrow_ значение p.narrow_
78 Записывает в wide_ значение p.wide_
79 Записывает в is_wide_ значение p.is_wide_
80 Возвращает *this
```

<a id="sym-1677608"></a>

## boost::iostreams::detail::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 84 · function

```
path & boost::iostreams::detail::path::operator =(const std::string & p)
```

Границы Ctags · строки 84–90

```
86 Записывает в narrow_ значение p
87 Вызывает wide_.clear()
88 Записывает в is_wide_ значение false
89 Возвращает *this
```

<a id="sym-1677609"></a>

## boost::iostreams::detail::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 93 · function

```
path & boost::iostreams::detail::path::operator =(const char * p)
```

Границы Ctags · строки 93–99

```
95 Вызывает narrow_.assign(p)
96 Вызывает wide_.clear()
97 Записывает в is_wide_ значение false
98 Возвращает *this
```

<a id="sym-1677610"></a>

## boost::iostreams::detail::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 109 · function

```
sfinae<typename Path::external_string_type,path &>::type boost::iostreams::detail::path::operator =(const Path & p)
```

AST · строки 109–113

```
111 Вызывает init(p.external_file_string())
112 Возвращает *this
```

<a id="sym-1677611"></a>

## boost::iostreams::detail::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 119 · function

```
sfinae<typename Path::codecvt_type,path &>::type boost::iostreams::detail::path::operator =(const Path & p)
```

AST · строки 119–123

```
121 Вызывает init(p.native())
122 Возвращает *this
```

<a id="sym-1677612"></a>

## boost::iostreams::detail::path::is_wide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 125 · function

```
bool boost::iostreams::detail::path::is_wide() const
```

AST · строки 125–125

```
125 Возвращает is_wide_
```

<a id="sym-1677613"></a>

## boost::iostreams::detail::path::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 129 · function

```
const char * boost::iostreams::detail::path::c_str() const
```

Возвращает результат narrow_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает narrow_.c_str()
```

<a id="sym-1677614"></a>

## boost::iostreams::detail::path::c_wstr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 133 · function

```
const wchar_t * boost::iostreams::detail::path::c_wstr() const
```

Возвращает результат wide_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает wide_.c_str()
```

<a id="sym-1677615"></a>

## boost::iostreams::detail::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 138 · prototype

```
boost::iostreams::detail::path::path(const std::wstring &)
```

Комментарий исходника

```
For wide-character paths, use a boost::filesystem::wpath instead of a
std::wstring
```

<a id="sym-1677616"></a>

## boost::iostreams::detail::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 139 · prototype

```
path & boost::iostreams::detail::path::operator =(const std::wstring &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677617"></a>

## boost::iostreams::detail::path::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 141 · function

```
void boost::iostreams::detail::path::init(std::string const & file_path)
```

AST · строки 141–146

```
143 Записывает в narrow_ значение file_path
144 Вызывает wide_.clear()
145 Записывает в is_wide_ значение false
```

<a id="sym-1677618"></a>

## boost::iostreams::detail::path::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 148 · function

```
void boost::iostreams::detail::path::init(std::wstring const & file_path)
```

AST · строки 148–153

```
150 Вызывает narrow_.clear()
151 Записывает в wide_ значение file_path
152 Записывает в is_wide_ значение true
```

<a id="sym-1677619"></a>

## boost::iostreams::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/path.hpp, строка 160 · function

```
bool boost::iostreams::detail::operator ==(const path & lhs,const path & rhs)
```

AST · строки 160–165

```
162 Возвращает lhs.is_wide() ? rhs.is_wide() && std::wcscmp(lhs.c_wstr(), rhs.c_wstr()) == 0 : !rhs.is_wide() && std::strcmp(lhs.c_str(), rhs.c_str()) == 0
```

<a id="sym-1677620"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 61 · function

```
resolve_traits<Mode,Ch,T>::type boost::iostreams::detail::resolve(const T & t BOOST_IOSTREAMS_DISABLE_IF_STREAM (T),typename disable_if<is_iterator_range<T>>::type * =0)
```

AST · строки 61–77

```
75 Операция — typedef typename resolve_traits<Mode, Ch, T>::type return_type;
76 Возвращает return_type(t)
```

<a id="sym-1677621"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 81 · function

```
mode_adapter<Mode,std::basic_streambuf<Ch,Tr>> boost::iostreams::detail::resolve(std::basic_streambuf<Ch,Tr> & sb)
```

AST · строки 81–82

```
82 Возвращает mode_adapter< Mode, std::basic_streambuf<Ch, Tr> >(wrap(sb))
```

<a id="sym-1677622"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 86 · function

```
mode_adapter<Mode,std::basic_istream<Ch,Tr>> boost::iostreams::detail::resolve(std::basic_istream<Ch,Tr> & is)
```

AST · строки 86–87

```
87 Возвращает mode_adapter< Mode, std::basic_istream<Ch, Tr> >(wrap(is))
```

<a id="sym-1677623"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 91 · function

```
mode_adapter<Mode,std::basic_ostream<Ch,Tr>> boost::iostreams::detail::resolve(std::basic_ostream<Ch,Tr> & os)
```

AST · строки 91–92

```
92 Возвращает mode_adapter< Mode, std::basic_ostream<Ch, Tr> >(wrap(os))
```

<a id="sym-1677624"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 96 · function

```
mode_adapter<Mode,std::basic_iostream<Ch,Tr>> boost::iostreams::detail::resolve(std::basic_iostream<Ch,Tr> & io)
```

AST · строки 96–97

```
97 Возвращает mode_adapter< Mode, std::basic_iostream<Ch, Tr> >(wrap(io))
```

<a id="sym-1677625"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 100 · function

```
array_adapter<Mode,Ch> boost::iostreams::detail::resolve(Ch (& array)[N])
```

AST · строки 100–101

```
101 Возвращает array_adapter<Mode, Ch>(array)
```

<a id="sym-1677626"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 105 · function

```
range_adapter<Mode,boost::iterator_range<Iter>> boost::iostreams::detail::resolve(const boost::iterator_range<Iter> & rng)
```

AST · строки 105–106

```
106 Возвращает range_adapter< Mode, boost::iterator_range<Iter> >(rng)
```

<a id="sym-1677627"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 112 · function

```
resolve_traits<Mode,Ch,T>::type boost::iostreams::detail::resolve(const T & t BOOST_IOSTREAMS_DISABLE_IF_STREAM (T),typename disable_if<is_iterator_range<T>>::type * =0)
```

Границы Ctags · строки 112–121

```
119 Операция — typedef typename resolve_traits<Mode, Ch, T>::type return_type;
120 Возвращает return_type(t)
```

<a id="sym-1677628"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 125 · function

```
mode_adapter<Mode,std::streambuf> boost::iostreams::detail::resolve(std::streambuf & sb)
```

AST · строки 125–126

```
126 Возвращает mode_adapter<Mode, std::streambuf>(wrap(sb))
```

<a id="sym-1677629"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 130 · function

```
mode_adapter<Mode,std::istream> boost::iostreams::detail::resolve(std::istream & is)
```

AST · строки 130–131

```
131 Возвращает mode_adapter<Mode, std::istream>(wrap(is))
```

<a id="sym-1677630"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 135 · function

```
mode_adapter<Mode,std::ostream> boost::iostreams::detail::resolve(std::ostream & os)
```

AST · строки 135–136

```
136 Возвращает mode_adapter<Mode, std::ostream>(wrap(os))
```

<a id="sym-1677631"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 140 · function

```
mode_adapter<Mode,std::iostream> boost::iostreams::detail::resolve(std::iostream & io)
```

AST · строки 140–141

```
141 Возвращает mode_adapter<Mode, std::iostream>(wrap(io))
```

<a id="sym-1677632"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 144 · function

```
array_adapter<Mode,Ch> boost::iostreams::detail::resolve(Ch (& array)[N])
```

AST · строки 144–145

```
145 Возвращает array_adapter<Mode, Ch>(array)
```

<a id="sym-1677633"></a>

## boost::iostreams::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/resolve.hpp, строка 149 · function

```
range_adapter<Mode,boost::iterator_range<Iter>> boost::iostreams::detail::resolve(const boost::iterator_range<Iter> & rng)
```

AST · строки 149–150

```
150 Возвращает range_adapter< Mode, boost::iterator_range<Iter> >(rng)
```

<a id="sym-1677634"></a>

## boost::iostreams::detail::restricted_indirect_device::restricted_indirect_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 79 · prototype

```
boost::iostreams::detail::restricted_indirect_device::restricted_indirect_device(param_type dev,stream_offset off,stream_offset len=-1)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677651)

<a id="sym-1677635"></a>

## boost::iostreams::detail::restricted_indirect_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 81 · prototype

```
std::streamsize boost::iostreams::detail::restricted_indirect_device::read(char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677652)

<a id="sym-1677636"></a>

## boost::iostreams::detail::restricted_indirect_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 82 · prototype

```
std::streamsize boost::iostreams::detail::restricted_indirect_device::write(const char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677653)

<a id="sym-1677637"></a>

## boost::iostreams::detail::restricted_indirect_device::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 83 · prototype

```
std::streampos boost::iostreams::detail::restricted_indirect_device::seek(stream_offset off,BOOST_IOS::seekdir way)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677654)

<a id="sym-1677638"></a>

## boost::iostreams::detail::restricted_direct_device::restricted_direct_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 108 · prototype

```
boost::iostreams::detail::restricted_direct_device::restricted_direct_device(const Device & dev,stream_offset off,stream_offset len=-1)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677655)

<a id="sym-1677639"></a>

## boost::iostreams::detail::restricted_direct_device::input_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 110 · prototype

```
pair_type boost::iostreams::detail::restricted_direct_device::input_sequence()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677656)

<a id="sym-1677640"></a>

## boost::iostreams::detail::restricted_direct_device::output_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 111 · prototype

```
pair_type boost::iostreams::detail::restricted_direct_device::output_sequence()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677657)

<a id="sym-1677641"></a>

## boost::iostreams::detail::restricted_direct_device::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 113 · prototype

```
pair_type boost::iostreams::detail::restricted_direct_device::sequence(mpl::true_)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677658)

<a id="sym-1677642"></a>

## boost::iostreams::detail::restricted_direct_device::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 114 · prototype

```
pair_type boost::iostreams::detail::restricted_direct_device::sequence(mpl::false_)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677659)

<a id="sym-1677643"></a>

## boost::iostreams::detail::restricted_filter::restricted_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 138 · prototype

```
boost::iostreams::detail::restricted_filter::restricted_filter(const Filter & flt,stream_offset off,stream_offset len=-1)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677660)

<a id="sym-1677644"></a>

## boost::iostreams::detail::restricted_filter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 142 · function

```
std::streamsize boost::iostreams::detail::restricted_filter::read(Source & src,char_type * s,std::streamsize n)
```

AST · строки 142–156

```
144 Объявляет — using namespace std;
145 Если (!open_)
146   Вызывает open(src, BOOST_IOS::in)
147 Объявляет — std::streamsize amt = end_ != -1 ? (std::min) (n, static_cast<std::streamsize>(end_ - pos_)) : n;
151 Объявляет — std::streamsize result = iostreams::read(this->component(), src, s, amt);
153 Если (result != -1)
154   Обновляет pos_ операцией += с result
155 Возвращает result
```

<a id="sym-1677645"></a>

## boost::iostreams::detail::restricted_filter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 159 · function

```
std::streamsize boost::iostreams::detail::restricted_filter::write(Sink & snk,const char_type * s,std::streamsize n)
```

AST · строки 159–173

```
161 Если (!open_)
162   Вызывает open(snk, BOOST_IOS::out)
163 Если (end_ != -1 && pos_ + n >= end_)
164   Если (pos_ < end_)
165     Обновляет pos_ операцией += с iostreams::write(this->component(), snk, s, end_ - pos_)
167   Вызывает boost::throw_exception(bad_write())
169 Объявляет — std::streamsize result = iostreams::write(this->component(), snk, s, n);
171 Обновляет pos_ операцией += с result
172 Возвращает result
```

<a id="sym-1677646"></a>

## boost::iostreams::detail::restricted_filter::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 176 · function

```
std::streampos boost::iostreams::detail::restricted_filter::seek(Device & dev,stream_offset off,BOOST_IOS::seekdir way)
```

AST · строки 176–196

```
178 Объявляет — stream_offset next;
179 Если (way == BOOST_IOS::beg)
180   Записывает в next значение beg_ + off
181 Иначе
181   Если (way == BOOST_IOS::cur)
182     Записывает в next значение pos_ + off
183   Иначе
183     Если (end_ != -1)
184       Записывает в next значение end_ + off
185     Иначе
187       Записывает в pos_ значение this->component().seek(dev, off, BOOST_IOS::end)
188       Если (pos_ < beg_)
189         Вызывает boost::throw_exception(bad_seek())
190       Возвращает offset_to_position(pos_ - beg_)
192 Если (next < beg_ || (end_ != -1 && next >= end_))
193   Вызывает boost::throw_exception(bad_seek())
194 Записывает в pos_ значение this->component().seek(dev, next, BOOST_IOS::cur)
195 Возвращает offset_to_position(pos_ - beg_)
```

<a id="sym-1677647"></a>

## boost::iostreams::detail::restricted_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 199 · function

```
void boost::iostreams::detail::restricted_filter::close(Device & dev)
```

AST · строки 199–203

```
201 Записывает в open_ значение false
202 Вызывает detail::close_all(this->component(), dev)
```

<a id="sym-1677648"></a>

## boost::iostreams::detail::restricted_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 206 · function

```
void boost::iostreams::detail::restricted_filter::close(Device & dev,BOOST_IOS::openmode which)
```

AST · строки 206–210

```
208 Записывает в open_ значение false
209 Вызывает iostreams::close(this->component(), dev, which)
```

<a id="sym-1677649"></a>

## boost::iostreams::detail::restricted_filter::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 213 · function

```
void boost::iostreams::detail::restricted_filter::open(Device & dev,BOOST_IOS::openmode which)
```

AST · строки 213–219

```
215 Операция — typedef typename is_convertible<mode, dual_use>::type is_dual_use;
216 Записывает в open_ значение true
217 Записывает в which значение is_dual_use() ? which : (BOOST_IOS::in | BOOST_IOS::out)
218 Вызывает iostreams::skip(this->component(), dev, beg_, which)
```

<a id="sym-1677650"></a>

## boost::iostreams::restriction::restriction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 240 · function

```
boost::iostreams::restriction::restriction(param_type t,stream_offset off,stream_offset len=-1)
```

AST · строки 240–242

```
241 Инициализирует — : base_type(t, off, len)
242 Пустое тело функции.
```

<a id="sym-1677651"></a>

## boost::iostreams::detail::restricted_indirect_device::restricted_indirect_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 250 · function

```
boost::iostreams::detail::restricted_indirect_device::restricted_indirect_device(param_type dev,stream_offset off,stream_offset len)
```

AST · строки 250–258

```
252 Инициализирует — : device_adapter<Device>(dev), beg_(off), pos_(off), end_(len != -1 ? off + len : -1)
255 Если (len < -1 || off < 0)
256   Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("bad offset"))
257 Вызывает iostreams::skip(this->component(), off)
```

<a id="sym-1677652"></a>

## boost::iostreams::detail::restricted_indirect_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 261 · function

```
std::streamsize boost::iostreams::detail::restricted_indirect_device::read(char_type * s,std::streamsize n)
```

AST · строки 261–273

```
264 Объявляет — using namespace std;
265 Объявляет — std::streamsize amt = end_ != -1 ? (std::min) (n, static_cast<std::streamsize>(end_ - pos_)) : n;
269 Объявляет — std::streamsize result = iostreams::read(this->component(), s, amt);
270 Если (result != -1)
271   Обновляет pos_ операцией += с result
272 Возвращает result
```

<a id="sym-1677653"></a>

## boost::iostreams::detail::restricted_indirect_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 276 · function

```
std::streamsize boost::iostreams::detail::restricted_indirect_device::write(const char_type * s,std::streamsize n)
```

AST · строки 276–287

```
279 Если (end_ != -1 && pos_ + n >= end_)
280   Если (pos_ < end_)
281     Обновляет pos_ операцией += с iostreams::write(this->component(), s, end_ - pos_)
282   Вызывает boost::throw_exception(bad_write())
284 Объявляет — std::streamsize result = iostreams::write(this->component(), s, n);
285 Обновляет pos_ операцией += с result
286 Возвращает result
```

<a id="sym-1677654"></a>

## boost::iostreams::detail::restricted_indirect_device::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 290 · function

```
std::streampos boost::iostreams::detail::restricted_indirect_device::seek(stream_offset off,BOOST_IOS::seekdir way)
```

AST · строки 290–311

```
293 Объявляет — stream_offset next;
294 Если (way == BOOST_IOS::beg)
295   Записывает в next значение beg_ + off
296 Иначе
296   Если (way == BOOST_IOS::cur)
297     Записывает в next значение pos_ + off
298   Иначе
298     Если (end_ != -1)
299       Записывает в next значение end_ + off
300     Иначе
302       Записывает в pos_ значение iostreams::seek(this->component(), off, BOOST_IOS::end)
303       Если (pos_ < beg_)
304         Вызывает boost::throw_exception(bad_seek())
305       Возвращает offset_to_position(pos_ - beg_)
307 Если (next < beg_ || (end_ != -1 && next > end_))
308   Вызывает boost::throw_exception(bad_seek())
309 Записывает в pos_ значение iostreams::seek(this->component(), next - pos_, BOOST_IOS::cur)
310 Возвращает offset_to_position(pos_ - beg_)
```

<a id="sym-1677655"></a>

## boost::iostreams::detail::restricted_direct_device::restricted_direct_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 316 · function

```
boost::iostreams::detail::restricted_direct_device::restricted_direct_device(const Device & dev,stream_offset off,stream_offset len)
```

AST · строки 316–331

```
318 Инициализирует — : device_adapter<Device>(dev), beg_(0), end_(0)
320 Объявляет — std::pair<char_type*, char_type*> seq = sequence(is_convertible<category, input>());
322 Если ( off < 0 || len < -1 || (len != -1 && off + len > seq.second - seq.first) )
325   Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("bad offset"))
327 Записывает в beg_ значение seq.first + off
328 Записывает в end_ значение len != -1 ? seq.first + off + len : seq.second
```

<a id="sym-1677656"></a>

## boost::iostreams::detail::restricted_direct_device::input_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 335 · function

```
restricted_direct_device<Device>::pair_type boost::iostreams::detail::restricted_direct_device::input_sequence()
```

AST · строки 335–339

```
337 Вызывает BOOST_STATIC_ASSERT((is_convertible<category, input>::value))
338 Возвращает std::make_pair(beg_, end_)
```

<a id="sym-1677657"></a>

## boost::iostreams::detail::restricted_direct_device::output_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 343 · function

```
restricted_direct_device<Device>::pair_type boost::iostreams::detail::restricted_direct_device::output_sequence()
```

AST · строки 343–347

```
345 Вызывает BOOST_STATIC_ASSERT((is_convertible<category, output>::value))
346 Возвращает std::make_pair(beg_, end_)
```

<a id="sym-1677658"></a>

## boost::iostreams::detail::restricted_direct_device::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 351 · function

```
restricted_direct_device<Device>::pair_type boost::iostreams::detail::restricted_direct_device::sequence(mpl::true_)
```

AST · строки 351–352

```
352 Возвращает iostreams::input_sequence(this->component())
```

<a id="sym-1677659"></a>

## boost::iostreams::detail::restricted_direct_device::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 356 · function

```
restricted_direct_device<Device>::pair_type boost::iostreams::detail::restricted_direct_device::sequence(mpl::false_)
```

AST · строки 356–357

```
357 Возвращает iostreams::output_sequence(this->component())
```

<a id="sym-1677660"></a>

## boost::iostreams::detail::restricted_filter::restricted_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 362 · function

```
boost::iostreams::detail::restricted_filter::restricted_filter(const Filter & flt,stream_offset off,stream_offset len)
```

AST · строки 362–369

```
364 Инициализирует — : filter_adapter<Filter>(flt), beg_(off), pos_(off), end_(len != -1 ? off + len : -1), open_(false)
367 Если (len < -1 || off < 0)
368   Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("bad offset"))
```

<a id="sym-1677661"></a>

## boost::iostreams::BOOST_IOSTREAMS_RESTRICT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 389 · function

```
restriction<T> boost::iostreams::BOOST_IOSTREAMS_RESTRICT(const T & t,stream_offset off,stream_offset len=-1BOOST_IOSTREAMS_DISABLE_IF_STREAM (T))
```

AST · строки 389–391

```
391 Возвращает restriction<T>(t, off, len)
```

<a id="sym-1677662"></a>

## boost::iostreams::BOOST_IOSTREAMS_RESTRICT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 395 · function

```
restriction<std::basic_streambuf<Ch,Tr>> boost::iostreams::BOOST_IOSTREAMS_RESTRICT(std::basic_streambuf<Ch,Tr> & sb,stream_offset off,stream_offset len=-1)
```

AST · строки 395–397

```
397 Возвращает restriction< std::basic_streambuf<Ch, Tr> >(sb, off, len)
```

<a id="sym-1677663"></a>

## boost::iostreams::BOOST_IOSTREAMS_RESTRICT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 401 · function

```
restriction<std::basic_istream<Ch,Tr>> boost::iostreams::BOOST_IOSTREAMS_RESTRICT(std::basic_istream<Ch,Tr> & is,stream_offset off,stream_offset len=-1)
```

AST · строки 401–403

```
403 Возвращает restriction< std::basic_istream<Ch, Tr> >(is, off, len)
```

<a id="sym-1677664"></a>

## boost::iostreams::BOOST_IOSTREAMS_RESTRICT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 407 · function

```
restriction<std::basic_ostream<Ch,Tr>> boost::iostreams::BOOST_IOSTREAMS_RESTRICT(std::basic_ostream<Ch,Tr> & os,stream_offset off,stream_offset len=-1)
```

AST · строки 407–409

```
409 Возвращает restriction< std::basic_ostream<Ch, Tr> >(os, off, len)
```

<a id="sym-1677665"></a>

## boost::iostreams::BOOST_IOSTREAMS_RESTRICT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/restrict_impl.hpp, строка 413 · function

```
restriction<std::basic_iostream<Ch,Tr>> boost::iostreams::BOOST_IOSTREAMS_RESTRICT(std::basic_iostream<Ch,Tr> & io,stream_offset off,stream_offset len=-1)
```

AST · строки 413–415

```
415 Возвращает restriction< std::basic_iostream<Ch, Tr> >(io, off, len)
```

<a id="sym-1677666"></a>

## boost::iostreams::detail::chainbuf::chainbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 53 · function

```
boost::iostreams::detail::chainbuf::chainbuf()
```

Передаёт управление client_type::set_chain с аргументами &chain_. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает client_type::set_chain(&chain_)
```

<a id="sym-1677667"></a>

## boost::iostreams::detail::chainbuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 54 · function

```
int_type boost::iostreams::detail::chainbuf::underflow()
```

AST · строки 54–55

```
55 Объявляет — sentry t(this);
55 Возвращает translate(delegate().underflow())
```

<a id="sym-1677668"></a>

## boost::iostreams::detail::chainbuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 56 · function

```
int_type boost::iostreams::detail::chainbuf::pbackfail(int_type c)
```

AST · строки 56–57

```
57 Объявляет — sentry t(this);
57 Возвращает translate(delegate().pbackfail(c))
```

<a id="sym-1677669"></a>

## boost::iostreams::detail::chainbuf::xsgetn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 58 · function

```
std::streamsize boost::iostreams::detail::chainbuf::xsgetn(char_type * s,std::streamsize n)
```

AST · строки 58–59

```
59 Объявляет — sentry t(this);
59 Возвращает delegate().xsgetn(s, n)
```

<a id="sym-1677670"></a>

## boost::iostreams::detail::chainbuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 60 · function

```
int_type boost::iostreams::detail::chainbuf::overflow(int_type c)
```

AST · строки 60–61

```
61 Объявляет — sentry t(this);
61 Возвращает translate(delegate().overflow(c))
```

<a id="sym-1677671"></a>

## boost::iostreams::detail::chainbuf::xsputn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 62 · function

```
std::streamsize boost::iostreams::detail::chainbuf::xsputn(const char_type * s,std::streamsize n)
```

AST · строки 62–63

```
63 Объявляет — sentry t(this);
63 Возвращает delegate().xsputn(s, n)
```

<a id="sym-1677672"></a>

## boost::iostreams::detail::chainbuf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 64 · function

```
int boost::iostreams::detail::chainbuf::sync()
```

AST · строки 64–64

```
64 Объявляет — sentry t(this);
64 Возвращает delegate().sync()
```

<a id="sym-1677673"></a>

## boost::iostreams::detail::chainbuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 65 · function

```
pos_type boost::iostreams::detail::chainbuf::seekoff(off_type off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 65–68

```
68 Объявляет — sentry t(this);
68 Возвращает delegate().seekoff(off, way, which)
```

<a id="sym-1677674"></a>

## boost::iostreams::detail::chainbuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 69 · function

```
pos_type boost::iostreams::detail::chainbuf::seekpos(pos_type sp,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 69–72

```
72 Объявляет — sentry t(this);
72 Возвращает delegate().seekpos(sp, which)
```

<a id="sym-1677675"></a>

## boost::iostreams::detail::chainbuf::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 84 · function

```
chain_traits::int_type boost::iostreams::detail::chainbuf::translate(typename std_traits::int_type c)
```

AST · строки 84–85

```
85 Возвращает translate_int_type<std_traits, chain_traits>(c)
```

<a id="sym-1677676"></a>

## boost::iostreams::detail::chainbuf::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 87 · function

```
delegate_type & boost::iostreams::detail::chainbuf::delegate()
```

Границы Ctags · строки 87–88

```
88 Возвращает static_cast<delegate_type&>(chain_.front())
```

<a id="sym-1677677"></a>

## boost::iostreams::detail::chainbuf::get_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 89 · function

```
void boost::iostreams::detail::chainbuf::get_pointers()
```

AST · строки 89–94

```
91 Вызывает this->setg(delegate().eback(), delegate().gptr(), delegate().egptr())
92 Вызывает this->setp(delegate().pbase(), delegate().epptr())
93 Вызывает this->pbump((int) (delegate().pptr() - delegate().pbase()))
```

<a id="sym-1677678"></a>

## boost::iostreams::detail::chainbuf::set_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 95 · function

```
void boost::iostreams::detail::chainbuf::set_pointers()
```

AST · строки 95–100

```
97 Вызывает delegate().setg(this->eback(), this->gptr(), this->egptr())
98 Вызывает delegate().setp(this->pbase(), this->epptr())
99 Вызывает delegate().pbump((int) (this->pptr() - this->pbase()))
```

<a id="sym-1677679"></a>

## boost::iostreams::detail::chainbuf::sentry::sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 102 · function

```
boost::iostreams::detail::chainbuf::sentry::sentry(chainbuf<Chain,Mode,Access> * buf)
```

AST · строки 102–103

```
102 Инициализирует — : buf_(buf)
103 Вызывает buf_->set_pointers()
```

<a id="sym-1677680"></a>

## boost::iostreams::detail::chainbuf::sentry::~sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/chainbuf.hpp, строка 104 · function

```
boost::iostreams::detail::chainbuf::sentry::~sentry()
```

Передаёт управление buf_->get_pointers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает buf_->get_pointers()
```

<a id="sym-1677681"></a>

## boost::iostreams::detail::direct_streambuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 59 · prototype

```
void boost::iostreams::detail::direct_streambuf::open(const T & t,std::streamsize buffer_size,std::streamsize pback_size)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677707)

<a id="sym-1677682"></a>

## boost::iostreams::detail::direct_streambuf::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 61 · prototype

```
bool boost::iostreams::detail::direct_streambuf::is_open() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677708)

<a id="sym-1677683"></a>

## boost::iostreams::detail::direct_streambuf::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 62 · prototype

```
void boost::iostreams::detail::direct_streambuf::close()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677709)

<a id="sym-1677684"></a>

## boost::iostreams::detail::direct_streambuf::auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 63 · function

```
bool boost::iostreams::detail::direct_streambuf::auto_close() const
```

AST · строки 63–63

```
63 Возвращает auto_close_
```

<a id="sym-1677685"></a>

## boost::iostreams::detail::direct_streambuf::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 64 · function

```
void boost::iostreams::detail::direct_streambuf::set_auto_close(bool close)
```

Выполняет присваивание auto_close_ из close. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в auto_close_ значение close
```

<a id="sym-1677686"></a>

## boost::iostreams::detail::direct_streambuf::strict_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 65 · function

```
bool boost::iostreams::detail::direct_streambuf::strict_sync()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-1677687"></a>

## boost::iostreams::detail::direct_streambuf::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 68 · function

```
T * boost::iostreams::detail::direct_streambuf::component()
```

Возвращает результат storage_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает storage_.get()
```

<a id="sym-1677688"></a>

## boost::iostreams::detail::direct_streambuf::direct_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 71 · prototype

```
base_type boost::iostreams::detail::direct_streambuf::direct_streambuf()
```

Реализация для этой записи пока не установлена.

<a id="sym-1677689"></a>

## boost::iostreams::detail::direct_streambuf::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 76 · prototype

```
void boost::iostreams::detail::direct_streambuf::close_impl(BOOST_IOS::openmode m)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677715)

Комментарий исходника

```
Declared in linked_streambuf.
```

<a id="sym-1677690"></a>

## boost::iostreams::detail::direct_streambuf::component_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 77 · function

```
const boost::core::typeinfo & boost::iostreams::detail::direct_streambuf::component_type() const
```

Возвращает результат BOOST_CORE_TYPEID с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–77

```
77 Возвращает BOOST_CORE_TYPEID(T)
```

<a id="sym-1677691"></a>

## boost::iostreams::detail::direct_streambuf::component_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 78 · function

```
void * boost::iostreams::detail::direct_streambuf::component_impl()
```

Возвращает результат component без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает component()
```

<a id="sym-1677692"></a>

## boost::iostreams::detail::direct_streambuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 84 · prototype

```
int_type boost::iostreams::detail::direct_streambuf::underflow()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677710)

Комментарий исходника

```
Declared in basic_streambuf.
```

<a id="sym-1677693"></a>

## boost::iostreams::detail::direct_streambuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 85 · prototype

```
int_type boost::iostreams::detail::direct_streambuf::pbackfail(int_type c)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677711)

<a id="sym-1677694"></a>

## boost::iostreams::detail::direct_streambuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 86 · prototype

```
int_type boost::iostreams::detail::direct_streambuf::overflow(int_type c)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677712)

<a id="sym-1677695"></a>

## boost::iostreams::detail::direct_streambuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 87 · prototype

```
pos_type boost::iostreams::detail::direct_streambuf::seekoff(off_type off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677713)

<a id="sym-1677696"></a>

## boost::iostreams::detail::direct_streambuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 89 · prototype

```
pos_type boost::iostreams::detail::direct_streambuf::seekpos(pos_type sp,BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677714)

<a id="sym-1677697"></a>

## boost::iostreams::detail::direct_streambuf::seek_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 91 · prototype

```
pos_type boost::iostreams::detail::direct_streambuf::seek_impl(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677716)

<a id="sym-1677698"></a>

## boost::iostreams::detail::direct_streambuf::init_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 93 · function

```
void boost::iostreams::detail::direct_streambuf::init_input(any_tag)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1677699"></a>

## boost::iostreams::detail::direct_streambuf::init_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 94 · prototype

```
void boost::iostreams::detail::direct_streambuf::init_input(input)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677717)

<a id="sym-1677700"></a>

## boost::iostreams::detail::direct_streambuf::init_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 95 · function

```
void boost::iostreams::detail::direct_streambuf::init_output(any_tag)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1677701"></a>

## boost::iostreams::detail::direct_streambuf::init_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 96 · prototype

```
void boost::iostreams::detail::direct_streambuf::init_output(output)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677718)

<a id="sym-1677702"></a>

## boost::iostreams::detail::direct_streambuf::init_get_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 97 · prototype

```
void boost::iostreams::detail::direct_streambuf::init_get_area()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677719)

<a id="sym-1677703"></a>

## boost::iostreams::detail::direct_streambuf::init_put_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 98 · prototype

```
void boost::iostreams::detail::direct_streambuf::init_put_area()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677720)

<a id="sym-1677704"></a>

## boost::iostreams::detail::direct_streambuf::one_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 99 · prototype

```
bool boost::iostreams::detail::direct_streambuf::one_head() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677721)

<a id="sym-1677705"></a>

## boost::iostreams::detail::direct_streambuf::two_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 100 · prototype

```
bool boost::iostreams::detail::direct_streambuf::two_head() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677722)

<a id="sym-1677706"></a>

## boost::iostreams::detail::direct_streambuf::direct_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 109 · function

```
boost::iostreams::detail::direct_streambuf::direct_streambuf()
```

AST · строки 109–111

```
110 Инициализирует — : ibeg_(0), iend_(0), obeg_(0), oend_(0), auto_close_(true)
111 Вызывает this->set_true_eof(true)
```

<a id="sym-1677707"></a>

## boost::iostreams::detail::direct_streambuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 114 · function

```
void boost::iostreams::detail::direct_streambuf::open(const T & t,std::streamsize,std::streamsize)
```

AST · строки 114–123

```
117 Вызывает storage_.reset(t)
118 Вызывает init_input(category())
119 Вызывает init_output(category())
120 Вызывает setg(0, 0, 0)
121 Вызывает setp(0, 0)
122 Вызывает this->set_needs_close()
```

<a id="sym-1677708"></a>

## boost::iostreams::detail::direct_streambuf::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 126 · function

```
bool boost::iostreams::detail::direct_streambuf::is_open() const
```

AST · строки 126–127

```
127 Возвращает ibeg_ != 0 || obeg_ != 0
```

<a id="sym-1677709"></a>

## boost::iostreams::detail::direct_streambuf::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 130 · function

```
void boost::iostreams::detail::direct_streambuf::close()
```

AST · строки 130–136

```
132 Объявляет — base_type* self = this;
133 Вызывает detail::execute_all( detail::call_member_close(*self, BOOST_IOS::in), detail::call_member_close(*self, BOOST_IOS::out), detail::call_reset(storage_) )
```

<a id="sym-1677710"></a>

## boost::iostreams::detail::direct_streambuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 140 · function

```
direct_streambuf<T,Tr>::int_type boost::iostreams::detail::direct_streambuf::underflow()
```

AST · строки 140–149

```
142 Если (!ibeg_)
143   Вызывает boost::throw_exception(cant_read())
144 Если (!gptr())
145   Вызывает init_get_area()
146 Возвращает gptr() != iend_ ? traits_type::to_int_type(*gptr()) : traits_type::eof()
```

<a id="sym-1677711"></a>

## boost::iostreams::detail::direct_streambuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 153 · function

```
direct_streambuf<T,Tr>::int_type boost::iostreams::detail::direct_streambuf::pbackfail(int_type c)
```

AST · строки 153–165

```
155 Объявляет — using namespace std;
156 Если (!ibeg_)
157   Вызывает boost::throw_exception(cant_read())
158 Если (gptr() != 0 && gptr() != ibeg_)
159   Вызывает gbump(-1)
160   Если (!traits_type::eq_int_type(c, traits_type::eof()))
161     Записывает в *gptr() значение traits_type::to_char_type(c)
162   Возвращает traits_type::not_eof(c)
164 Вызывает boost::throw_exception(bad_putback())
```

<a id="sym-1677712"></a>

## boost::iostreams::detail::direct_streambuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 169 · function

```
direct_streambuf<T,Tr>::int_type boost::iostreams::detail::direct_streambuf::overflow(int_type c)
```

AST · строки 169–185

```
171 Объявляет — using namespace std;
172 Если (!obeg_)
173   Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("no write access"))
174 Если (!pptr())
174   Вызывает init_put_area()
175 Если (!traits_type::eq_int_type(c, traits_type::eof()))
176   Если (pptr() == oend_)
177     Вызывает boost::throw_exception( BOOST_IOSTREAMS_FAILURE("write area exhausted") )
180   Записывает в *pptr() значение traits_type::to_char_type(c)
181   Вызывает pbump(1)
182   Возвращает c
184 Возвращает traits_type::not_eof(c)
```

<a id="sym-1677713"></a>

## boost::iostreams::detail::direct_streambuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 189 · function

```
direct_streambuf<T,Tr>::pos_type boost::iostreams::detail::direct_streambuf::seekoff(off_type off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

Возвращает результат seek_impl с аргументами off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
191 Возвращает seek_impl(off, way, which)
```

<a id="sym-1677714"></a>

## boost::iostreams::detail::direct_streambuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 195 · function

```
direct_streambuf<T,Tr>::pos_type boost::iostreams::detail::direct_streambuf::seekpos(pos_type sp,BOOST_IOS::openmode which)
```

AST · строки 195–199

```
198 Возвращает seek_impl(position_to_offset(sp), BOOST_IOS::beg, which)
```

<a id="sym-1677715"></a>

## boost::iostreams::detail::direct_streambuf::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 202 · function

```
void boost::iostreams::detail::direct_streambuf::close_impl(BOOST_IOS::openmode which)
```

AST · строки 202–214

```
204 Если (which == BOOST_IOS::in && ibeg_ != 0)
205   Вызывает setg(0, 0, 0)
206   Записывает в ibeg_ значение iend_ = 0
208 Если (which == BOOST_IOS::out && obeg_ != 0)
209   Вызывает sync()
210   Вызывает setp(0, 0)
211   Записывает в obeg_ значение oend_ = 0
213 Вызывает boost::iostreams::close(*storage_, which)
```

<a id="sym-1677716"></a>

## boost::iostreams::detail::direct_streambuf::seek_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 217 · function

```
direct_streambuf<T,Tr>::pos_type boost::iostreams::detail::direct_streambuf::seek_impl(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

AST · строки 217–257

```
220 Объявляет — using namespace std;
221 Объявляет — BOOST_IOS::openmode both = BOOST_IOS::in | BOOST_IOS::out;
222 Если (two_head() && (which & both) == both)
223   Вызывает boost::throw_exception(bad_seek())
224 Объявляет — stream_offset result = -1;
225 Объявляет — bool one = one_head();
226 Если (one && (pptr() != 0 || gptr()== 0))
227   Вызывает init_get_area()
228 Если (one || ((which & BOOST_IOS::in) != 0 && ibeg_ != 0))
229   Если (!gptr())
229     Вызывает setg(ibeg_, ibeg_, iend_)
230   Объявляет — ptrdiff_t next = 0;
231   Выбор ветви — switch (way)
232     Ветка BOOST_IOS::beg
232       Записывает в next значение off
232       Выходит из ближайшего цикла или switch — break;
233     Ветка BOOST_IOS::cur
233       Записывает в next значение (gptr() - ibeg_) + off
233       Выходит из ближайшего цикла или switch — break;
234     Ветка BOOST_IOS::end
234       Записывает в next значение (iend_ - ibeg_) + off
234       Выходит из ближайшего цикла или switch — break;
235     Ветка default
235       Вызывает BOOST_ASSERT(0)
237   Если (next < 0 || next > (iend_ - ibeg_))
238     Вызывает boost::throw_exception(bad_seek())
239   Вызывает setg(ibeg_, ibeg_ + next, iend_)
240   Записывает в result значение next
242 Если (!one && (which & BOOST_IOS::out) != 0 && obeg_ != 0)
243   Если (!pptr())
243     Вызывает setp(obeg_, oend_)
244   Объявляет — ptrdiff_t next = 0;
245   Выбор ветви — switch (way)
246     Ветка BOOST_IOS::beg
246       Записывает в next значение off
246       Выходит из ближайшего цикла или switch — break;
247     Ветка BOOST_IOS::cur
247       Записывает в next значение (pptr() - obeg_) + off
247       Выходит из ближайшего цикла или switch — break;
248     Ветка BOOST_IOS::end
248       Записывает в next значение (oend_ - obeg_) + off
248       Выходит из ближайшего цикла или switch — break;
249     Ветка default
249       Вызывает BOOST_ASSERT(0)
251   Если (next < 0 || next > (oend_ - obeg_))
252     Вызывает boost::throw_exception(bad_seek())
253   Вызывает pbump(static_cast<int>(next - (pptr() - obeg_)))
254   Записывает в result значение next
256 Возвращает offset_to_position(result)
```

<a id="sym-1677717"></a>

## boost::iostreams::detail::direct_streambuf::init_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 260 · function

```
void boost::iostreams::detail::direct_streambuf::init_input(input)
```

AST · строки 260–265

```
262 Объявляет — std::pair<char_type*, char_type*> p = input_sequence(*storage_);
263 Записывает в ibeg_ значение p.first
264 Записывает в iend_ значение p.second
```

<a id="sym-1677718"></a>

## boost::iostreams::detail::direct_streambuf::init_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 268 · function

```
void boost::iostreams::detail::direct_streambuf::init_output(output)
```

AST · строки 268–273

```
270 Объявляет — std::pair<char_type*, char_type*> p = output_sequence(*storage_);
271 Записывает в obeg_ значение p.first
272 Записывает в oend_ значение p.second
```

<a id="sym-1677719"></a>

## boost::iostreams::detail::direct_streambuf::init_get_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 276 · function

```
void boost::iostreams::detail::direct_streambuf::init_get_area()
```

AST · строки 276–283

```
278 Вызывает setg(ibeg_, ibeg_, iend_)
279 Если (one_head() && pptr())
280   Вызывает gbump(static_cast<int>(pptr() - obeg_))
281   Вызывает setp(0, 0)
```

<a id="sym-1677720"></a>

## boost::iostreams::detail::direct_streambuf::init_put_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 286 · function

```
void boost::iostreams::detail::direct_streambuf::init_put_area()
```

AST · строки 286–293

```
288 Вызывает setp(obeg_, oend_)
289 Если (one_head() && gptr())
290   Вызывает pbump(static_cast<int>(gptr() - ibeg_))
291   Вызывает setg(0, 0, 0)
```

<a id="sym-1677721"></a>

## boost::iostreams::detail::direct_streambuf::one_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 296 · function

```
bool boost::iostreams::detail::direct_streambuf::one_head() const
```

AST · строки 296–297

```
297 Возвращает ibeg_ && obeg_ && ibeg_ == obeg_
```

<a id="sym-1677722"></a>

## boost::iostreams::detail::direct_streambuf::two_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/direct_streambuf.hpp, строка 300 · function

```
bool boost::iostreams::detail::direct_streambuf::two_head() const
```

AST · строки 300–301

```
301 Возвращает ibeg_ && obeg_ && ibeg_ != obeg_
```

<a id="sym-1677723"></a>

## boost::iostreams::detail::indirect_streambuf::indirect_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 64 · prototype

```
boost::iostreams::detail::indirect_streambuf::indirect_streambuf()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677755)

<a id="sym-1677724"></a>

## boost::iostreams::detail::indirect_streambuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 66 · prototype

```
void boost::iostreams::detail::indirect_streambuf::open(const T & t BOOST_IOSTREAMS_PUSH_PARAMS ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1677725"></a>

## boost::iostreams::detail::indirect_streambuf::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 67 · prototype

```
bool boost::iostreams::detail::indirect_streambuf::is_open() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677757)

<a id="sym-1677726"></a>

## boost::iostreams::detail::indirect_streambuf::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 68 · prototype

```
void boost::iostreams::detail::indirect_streambuf::close()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677758)

<a id="sym-1677727"></a>

## boost::iostreams::detail::indirect_streambuf::auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 69 · prototype

```
bool boost::iostreams::detail::indirect_streambuf::auto_close() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677759)

<a id="sym-1677728"></a>

## boost::iostreams::detail::indirect_streambuf::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 70 · prototype

```
void boost::iostreams::detail::indirect_streambuf::set_auto_close(bool close)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677760)

<a id="sym-1677729"></a>

## boost::iostreams::detail::indirect_streambuf::strict_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 71 · prototype

```
bool boost::iostreams::detail::indirect_streambuf::strict_sync()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677766)

<a id="sym-1677730"></a>

## boost::iostreams::detail::indirect_streambuf::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 74 · function

```
T * boost::iostreams::detail::indirect_streambuf::component()
```

AST · строки 74–74

```
74 Возвращает &*obj()
```

<a id="sym-1677731"></a>

## boost::iostreams::detail::indirect_streambuf::BOOST_IOSTREAMS_USING_PROTECTED_STREAMBUF_MEMBERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 76 · prototype

```
boost::iostreams::detail::indirect_streambuf::BOOST_IOSTREAMS_USING_PROTECTED_STREAMBUF_MEMBERS(base_type)
```

[Одноимённые определения макроса](macros.md#macro-99)

<a id="sym-1677732"></a>

## boost::iostreams::detail::indirect_streambuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 86 · prototype

```
int_type boost::iostreams::detail::indirect_streambuf::underflow()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677762)

<a id="sym-1677733"></a>

## boost::iostreams::detail::indirect_streambuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 87 · prototype

```
int_type boost::iostreams::detail::indirect_streambuf::pbackfail(int_type c)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677763)

<a id="sym-1677734"></a>

## boost::iostreams::detail::indirect_streambuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 88 · prototype

```
int_type boost::iostreams::detail::indirect_streambuf::overflow(int_type c)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677764)

<a id="sym-1677735"></a>

## boost::iostreams::detail::indirect_streambuf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 89 · prototype

```
int boost::iostreams::detail::indirect_streambuf::sync()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677765)

<a id="sym-1677736"></a>

## boost::iostreams::detail::indirect_streambuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 90 · prototype

```
pos_type boost::iostreams::detail::indirect_streambuf::seekoff(off_type off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677767)

<a id="sym-1677737"></a>

## boost::iostreams::detail::indirect_streambuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 92 · prototype

```
pos_type boost::iostreams::detail::indirect_streambuf::seekpos(pos_type sp,BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677768)

<a id="sym-1677738"></a>

## boost::iostreams::detail::indirect_streambuf::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 95 · prototype

```
void boost::iostreams::detail::indirect_streambuf::set_next(streambuf_type * next)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677770)

Комментарий исходника

```
Declared in linked_streambuf.
```

<a id="sym-1677739"></a>

## boost::iostreams::detail::indirect_streambuf::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 96 · prototype

```
void boost::iostreams::detail::indirect_streambuf::close_impl(BOOST_IOS::openmode m)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677771)

<a id="sym-1677740"></a>

## boost::iostreams::detail::indirect_streambuf::component_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 97 · function

```
const boost::core::typeinfo & boost::iostreams::detail::indirect_streambuf::component_type() const
```

Возвращает результат BOOST_CORE_TYPEID с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает BOOST_CORE_TYPEID(T)
```

<a id="sym-1677741"></a>

## boost::iostreams::detail::indirect_streambuf::component_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 98 · function

```
void * boost::iostreams::detail::indirect_streambuf::component_impl()
```

Возвращает результат component без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает component()
```

<a id="sym-1677742"></a>

## boost::iostreams::detail::indirect_streambuf::obj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 103 · function

```
wrapper & boost::iostreams::detail::indirect_streambuf::obj()
```

Границы Ctags · строки 103–103

```
103 Возвращает *storage_
```

<a id="sym-1677743"></a>

## boost::iostreams::detail::indirect_streambuf::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 104 · function

```
streambuf_type * boost::iostreams::detail::indirect_streambuf::next() const
```

AST · строки 104–104

```
104 Возвращает next_
```

<a id="sym-1677744"></a>

## boost::iostreams::detail::indirect_streambuf::in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 105 · function

```
buffer_type & boost::iostreams::detail::indirect_streambuf::in()
```

Возвращает результат buffer_.first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 105–105

```
105 Возвращает buffer_.first()
```

<a id="sym-1677745"></a>

## boost::iostreams::detail::indirect_streambuf::out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 106 · function

```
buffer_type & boost::iostreams::detail::indirect_streambuf::out()
```

Возвращает результат buffer_.second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–106

```
106 Возвращает buffer_.second()
```

<a id="sym-1677746"></a>

## boost::iostreams::detail::indirect_streambuf::can_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 107 · function

```
bool boost::iostreams::detail::indirect_streambuf::can_read() const
```

AST · строки 107–107

```
107 Возвращает is_convertible<Mode, input>::value
```

<a id="sym-1677747"></a>

## boost::iostreams::detail::indirect_streambuf::can_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 108 · function

```
bool boost::iostreams::detail::indirect_streambuf::can_write() const
```

AST · строки 108–108

```
108 Возвращает is_convertible<Mode, output>::value
```

<a id="sym-1677748"></a>

## boost::iostreams::detail::indirect_streambuf::output_buffered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 109 · function

```
bool boost::iostreams::detail::indirect_streambuf::output_buffered() const
```

AST · строки 109–109

```
109 Возвращает (flags_ & f_output_buffered) != 0
```

<a id="sym-1677749"></a>

## boost::iostreams::detail::indirect_streambuf::shared_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 110 · function

```
bool boost::iostreams::detail::indirect_streambuf::shared_buffer() const
```

AST · строки 110–110

```
110 Возвращает is_convertible<Mode, seekable>::value || is_convertible<Mode, dual_seekable>::value
```

<a id="sym-1677750"></a>

## boost::iostreams::detail::indirect_streambuf::set_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 111 · function

```
void boost::iostreams::detail::indirect_streambuf::set_flags(int f)
```

Выполняет присваивание flags_ из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в flags_ значение f
```

<a id="sym-1677751"></a>

## boost::iostreams::detail::indirect_streambuf::init_get_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 115 · prototype

```
void boost::iostreams::detail::indirect_streambuf::init_get_area()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677773)

<a id="sym-1677752"></a>

## boost::iostreams::detail::indirect_streambuf::init_put_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 116 · prototype

```
void boost::iostreams::detail::indirect_streambuf::init_put_area()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677774)

<a id="sym-1677753"></a>

## boost::iostreams::detail::indirect_streambuf::seek_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 120 · prototype

```
pos_type boost::iostreams::detail::indirect_streambuf::seek_impl(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677769)

<a id="sym-1677754"></a>

## boost::iostreams::detail::indirect_streambuf::sync_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 122 · prototype

```
void boost::iostreams::detail::indirect_streambuf::sync_impl()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677772)

<a id="sym-1677755"></a>

## boost::iostreams::detail::indirect_streambuf::indirect_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 146 · function

```
boost::iostreams::detail::indirect_streambuf::indirect_streambuf()
```

AST · строки 146–147

```
147 Инициализирует — : next_(0), pback_size_(0), flags_(f_auto_close)
147 Пустое тело функции.
```

<a id="sym-1677756"></a>

## boost::iostreams::detail::indirect_streambuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 152 · function

```
void boost::iostreams::detail::indirect_streambuf::open(const T & t,std::streamsize buffer_size,std::streamsize pback_size)
```

AST · строки 152–191

```
155 Объявляет — using namespace std;
158 Записывает в buffer_size значение (buffer_size != -1) ? buffer_size : iostreams::optimal_buffer_size(t)
162 Записывает в pback_size значение (pback_size != -1) ? pback_size : default_pback_buffer_size
168 Если (can_read())
169   Записывает в pback_size_ значение (std::max)(std::streamsize(2), pback_size)
170   Объявляет — std::streamsize size = pback_size_ + ( buffer_size ? buffer_size: std::streamsize(1) );
173   Вызывает in().resize(static_cast<int>(size))
174   Если (!shared_buffer())
175     Вызывает init_get_area()
179 Если (can_write() && !shared_buffer())
180   Если (buffer_size != std::streamsize(0))
181     Вызывает out().resize(static_cast<int>(buffer_size))
182   Вызывает init_put_area()
185 Вызывает storage_.reset(wrapper(t))
186 Обновляет flags_ операцией |= с f_open
187 Если (can_write() && buffer_size > 1)
188   Обновляет flags_ операцией |= с f_output_buffered
189 Вызывает this->set_true_eof(false)
190 Вызывает this->set_needs_close()
```

<a id="sym-1677757"></a>

## boost::iostreams::detail::indirect_streambuf::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 194 · function

```
bool boost::iostreams::detail::indirect_streambuf::is_open() const
```

AST · строки 194–195

```
195 Возвращает (flags_ & f_open) != 0
```

<a id="sym-1677758"></a>

## boost::iostreams::detail::indirect_streambuf::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 198 · function

```
void boost::iostreams::detail::indirect_streambuf::close()
```

AST · строки 198–208

```
200 Объявляет — using namespace std;
201 Объявляет — base_type* self = this;
202 Вызывает detail::execute_all( detail::call_member_close(*self, BOOST_IOS::in), detail::call_member_close(*self, BOOST_IOS::out), detail::call_reset(storage_), detail::clear_flags(flags_) )
```

<a id="sym-1677759"></a>

## boost::iostreams::detail::indirect_streambuf::auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 211 · function

```
bool boost::iostreams::detail::indirect_streambuf::auto_close() const
```

AST · строки 211–212

```
212 Возвращает (flags_ & f_auto_close) != 0
```

<a id="sym-1677760"></a>

## boost::iostreams::detail::indirect_streambuf::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 215 · function

```
void boost::iostreams::detail::indirect_streambuf::set_auto_close(bool close)
```

AST · строки 215–216

```
216 Записывает в flags_ значение (flags_ & ~f_auto_close) | (close ? f_auto_close : 0)
```

<a id="sym-1677761"></a>

## boost::iostreams::detail::indirect_streambuf::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 222 · function

```
void boost::iostreams::detail::indirect_streambuf::imbue(const std::locale & loc)
```

AST · строки 222–229

```
224 Если (is_open())
225   Вызывает obj().imbue(loc)
226   Если (next_)
227     Вызывает next_->pubimbue(loc)
```

<a id="sym-1677762"></a>

## boost::iostreams::detail::indirect_streambuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 234 · function

```
indirect_streambuf<T,Tr,Alloc,Mode>::int_type boost::iostreams::detail::indirect_streambuf::underflow()
```

AST · строки 234–265

```
236 Объявляет — using namespace std;
237 Если (!gptr())
237   Вызывает init_get_area()
238 Объявляет — buffer_type& buf = in();
239 Если (gptr() < egptr())
239   Возвращает traits_type::to_int_type(*gptr())
242 Объявляет — std::streamsize keep = (std::min)( static_cast<std::streamsize>(gptr() - eback()), pback_size_ );
245 Если (keep)
246   Вызывает traits_type::move( buf.data() + (pback_size_ - keep), gptr() - keep, keep )
250 Вызывает setg( buf.data() + pback_size_ - keep, buf.data() + pback_size_, buf.data() + pback_size_ )
255 Объявляет — std::streamsize chars = obj().read(buf.data() + pback_size_, buf.size() - pback_size_, next_);
257 Если (chars == -1)
258   Вызывает this->set_true_eof(true)
259   Записывает в chars значение 0
261 Вызывает setg(eback(), gptr(), buf.data() + pback_size_ + chars)
262 Возвращает chars != 0 ? traits_type::to_int_type(*gptr()) : traits_type::eof()
```

<a id="sym-1677763"></a>

## boost::iostreams::detail::indirect_streambuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 269 · function

```
indirect_streambuf<T,Tr,Alloc,Mode>::int_type boost::iostreams::detail::indirect_streambuf::pbackfail(int_type c)
```

AST · строки 269–279

```
271 Если (gptr() != eback())
272   Вызывает gbump(-1)
273   Если (!traits_type::eq_int_type(c, traits_type::eof()))
274     Записывает в *gptr() значение traits_type::to_char_type(c)
275   Возвращает traits_type::not_eof(c)
276 Иначе
277   Вызывает boost::throw_exception(bad_putback())
```

<a id="sym-1677764"></a>

## boost::iostreams::detail::indirect_streambuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 283 · function

```
indirect_streambuf<T,Tr,Alloc,Mode>::int_type boost::iostreams::detail::indirect_streambuf::overflow(int_type c)
```

AST · строки 283–306

```
285 Если ( (output_buffered() && pptr() == 0) || (shared_buffer() && gptr() != 0) )
288   Вызывает init_put_area()
290 Если (!traits_type::eq_int_type(c, traits_type::eof()))
291   Если (output_buffered())
292     Если (pptr() == epptr())
293       Вызывает sync_impl()
294       Если (pptr() == epptr())
295         Возвращает traits_type::eof()
297     Записывает в *pptr() значение traits_type::to_char_type(c)
298     Вызывает pbump(1)
299   Иначе
300     Объявляет — char_type d = traits_type::to_char_type(c);
301     Если (obj().write(&d, 1, next_) != 1)
302       Возвращает traits_type::eof()
305 Возвращает traits_type::not_eof(c)
```

<a id="sym-1677765"></a>

## boost::iostreams::detail::indirect_streambuf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 309 · function

```
int boost::iostreams::detail::indirect_streambuf::sync()
```

AST · строки 309–316

```
311 Защищённый блок — try
312   Вызывает sync_impl()
313   Вызывает obj().flush(next_)
314   Возвращает 0
315   Обработчик исключения — catch (...)
315     Возвращает -1
```

<a id="sym-1677766"></a>

## boost::iostreams::detail::indirect_streambuf::strict_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 319 · function

```
bool boost::iostreams::detail::indirect_streambuf::strict_sync()
```

AST · строки 319–325

```
321 Защищённый блок — try
322   Вызывает sync_impl()
323   Возвращает obj().flush(next_)
324   Обработчик исключения — catch (...)
324     Возвращает false
```

<a id="sym-1677767"></a>

## boost::iostreams::detail::indirect_streambuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 329 · function

```
indirect_streambuf<T,Tr,Alloc,Mode>::pos_type boost::iostreams::detail::indirect_streambuf::seekoff(off_type off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

Возвращает результат seek_impl с аргументами off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–331

```
331 Возвращает seek_impl(off, way, which)
```

<a id="sym-1677768"></a>

## boost::iostreams::detail::indirect_streambuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 335 · function

```
indirect_streambuf<T,Tr,Alloc,Mode>::pos_type boost::iostreams::detail::indirect_streambuf::seekpos(pos_type sp,BOOST_IOS::openmode which)
```

AST · строки 335–339

```
338 Возвращает seek_impl(position_to_offset(sp), BOOST_IOS::beg, which)
```

<a id="sym-1677769"></a>

## boost::iostreams::detail::indirect_streambuf::seek_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 343 · function

```
indirect_streambuf<T,Tr,Alloc,Mode>::pos_type boost::iostreams::detail::indirect_streambuf::seek_impl(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

AST · строки 343–375

```
346 Если ( gptr() != 0 && way == BOOST_IOS::cur && which == BOOST_IOS::in && eback() - gptr() <= off && off <= egptr() - gptr() )
349   Вызывает gbump(static_cast<int>(off))
350   Возвращает obj().seek(stream_offset(0), BOOST_IOS::cur, BOOST_IOS::in, next_) - static_cast<off_type>(egptr() - gptr())
353 Если (pptr() != 0)
354   Вызывает this->BOOST_IOSTREAMS_PUBSYNC()
355 Если (way == BOOST_IOS::cur && gptr())
356   Обновляет off операцией -= с static_cast<off_type>(egptr() - gptr())
357 Объявляет — bool two_head = is_convertible<category, dual_seekable>::value || is_convertible<category, bidirectional_seekable>::value;
359 Если (two_head)
360   Объявляет — BOOST_IOS::openmode both = BOOST_IOS::in | BOOST_IOS::out;
361   Если ((which & both) == both)
362     Вызывает boost::throw_exception(bad_seek())
363   Если (which & BOOST_IOS::in)
364     Вызывает setg(0, 0, 0)
366   Если (which & BOOST_IOS::out)
367     Вызывает setp(0, 0)
370 Иначе
371   Вызывает setg(0, 0, 0)
372   Вызывает setp(0, 0)
374 Возвращает obj().seek(off, way, which, next_)
```

<a id="sym-1677770"></a>

## boost::iostreams::detail::indirect_streambuf::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 378 · function

```
void boost::iostreams::detail::indirect_streambuf::set_next(streambuf_type * next)
```

Выполняет присваивание next_ из next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–380

```
380 Записывает в next_ значение next
```

<a id="sym-1677771"></a>

## boost::iostreams::detail::indirect_streambuf::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 383 · function

```
void boost::iostreams::detail::indirect_streambuf::close_impl(BOOST_IOS::openmode which)
```

AST · строки 383–405

```
386 Если (which == BOOST_IOS::in && is_convertible<Mode, input>::value)
387   Вызывает setg(0, 0, 0)
389 Если (which == BOOST_IOS::out && is_convertible<Mode, output>::value)
390   Вызывает sync()
391   Вызывает setp(0, 0)
393 Ветка препроцессора — #if defined(BOOST_MSVC)
394   Операция — #pragma warning(push)
395   Операция — #pragma warning(disable: 4127) // conditional expression is constant
397 Если ( !is_convertible<category, dual_use>::value || is_convertible<Mode, input>::value == (which == BOOST_IOS::in) )
400   Вызывает obj().close(which, next_)
402 Ветка препроцессора — #if defined(BOOST_MSVC)
403   Операция — #pragma warning(pop)
```

<a id="sym-1677772"></a>

## boost::iostreams::detail::indirect_streambuf::sync_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 410 · function

```
void boost::iostreams::detail::indirect_streambuf::sync_impl()
```

AST · строки 410–422

```
412 Объявляет — std::streamsize avail, amt;
413 Если ((avail = static_cast<std::streamsize>(pptr() - pbase())) > 0)
414   Если ((amt = obj().write(pbase(), avail, next())) == avail)
415     Вызывает setp(out().begin(), out().end())
416   Иначе
417     Объявляет — const char_type* ptr = pptr();
418     Вызывает setp(out().begin() + amt, out().end())
419     Вызывает pbump(static_cast<int>(ptr - pptr()))
```

<a id="sym-1677773"></a>

## boost::iostreams::detail::indirect_streambuf::init_get_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 425 · function

```
void boost::iostreams::detail::indirect_streambuf::init_get_area()
```

AST · строки 425–432

```
427 Если (shared_buffer() && pptr() != 0)
428   Вызывает sync_impl()
429   Вызывает setp(0, 0)
431 Вызывает setg(in().begin(), in().begin(), in().begin())
```

<a id="sym-1677774"></a>

## boost::iostreams::detail::indirect_streambuf::init_put_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/indirect_streambuf.hpp, строка 435 · function

```
void boost::iostreams::detail::indirect_streambuf::init_put_area()
```

AST · строки 435–446

```
437 Объявляет — using namespace std;
438 Если (shared_buffer() && gptr() != 0)
439   Вызывает obj().seek(static_cast<off_type>(gptr() - egptr()), BOOST_IOS::cur, BOOST_IOS::in, next_)
440   Вызывает setg(0, 0, 0)
442 Если (output_buffered())
443   Вызывает setp(out().begin(), out().end())
444 Иначе
445   Вызывает setp(0, 0)
```

<a id="sym-1677775"></a>

## boost::iostreams::detail::linked_streambuf::linked_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 43 · function

```
boost::iostreams::detail::linked_streambuf::linked_streambuf()
```

AST · строки 43–43

```
43 Инициализирует — : flags_(0)
43 Пустое тело функции.
```

<a id="sym-1677776"></a>

## boost::iostreams::detail::linked_streambuf::set_true_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 44 · function

```
void boost::iostreams::detail::linked_streambuf::set_true_eof(bool eof)
```

AST · строки 44–47

```
46 Записывает в flags_ значение (flags_ & ~f_true_eof) | (eof ? f_true_eof : 0)
```

<a id="sym-1677777"></a>

## boost::iostreams::detail::linked_streambuf::true_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 52 · function

```
bool boost::iostreams::detail::linked_streambuf::true_eof() const
```

AST · строки 52–52

```
52 Возвращает (flags_ & f_true_eof) != 0
```

<a id="sym-1677778"></a>

## boost::iostreams::detail::linked_streambuf::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 70 · function

```
void boost::iostreams::detail::linked_streambuf::close(BOOST_IOS::openmode which)
```

AST · строки 70–84

```
72 Если ( which == BOOST_IOS::in && (flags_ & f_input_closed) == 0 )
75   Обновляет flags_ операцией |= с f_input_closed
76   Вызывает close_impl(which)
78 Если ( which == BOOST_IOS::out && (flags_ & f_output_closed) == 0 )
81   Обновляет flags_ операцией |= с f_output_closed
82   Вызывает close_impl(which)
```

<a id="sym-1677779"></a>

## boost::iostreams::detail::linked_streambuf::set_needs_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 85 · function

```
void boost::iostreams::detail::linked_streambuf::set_needs_close()
```

AST · строки 85–88

```
87 Обновляет flags_ операцией &= с ~(f_input_closed | f_output_closed)
```

<a id="sym-1677780"></a>

## boost::iostreams::detail::linked_streambuf::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 89 · function

```
void boost::iostreams::detail::linked_streambuf::set_next(linked_streambuf<Ch,Tr> *)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1677781"></a>

## boost::iostreams::detail::linked_streambuf::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 90 · prototype

```
void boost::iostreams::detail::linked_streambuf::close_impl(BOOST_IOS::openmode)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1677782"></a>

## boost::iostreams::detail::linked_streambuf::auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 91 · prototype

```
bool boost::iostreams::detail::linked_streambuf::auto_close() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1677783"></a>

## boost::iostreams::detail::linked_streambuf::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 92 · prototype

```
void boost::iostreams::detail::linked_streambuf::set_auto_close(bool)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1677784"></a>

## boost::iostreams::detail::linked_streambuf::strict_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 93 · prototype

```
bool boost::iostreams::detail::linked_streambuf::strict_sync()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1677785"></a>

## boost::iostreams::detail::linked_streambuf::component_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 94 · prototype

```
const boost::core::typeinfo & boost::iostreams::detail::linked_streambuf::component_type() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1677786"></a>

## boost::iostreams::detail::linked_streambuf::component_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/streambuf/linked_streambuf.hpp, строка 95 · prototype

```
void * boost::iostreams::detail::linked_streambuf::component_impl()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1677787"></a>

## boost::iostreams::detail::system_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/system_failure.hpp, строка 39 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::system_failure(const char * msg)
```

AST · строки 39–71

```
41 Объявляет — std::string result;
42 Ветка препроцессора — #ifdef BOOST_IOSTREAMS_WINDOWS
43   Объявляет — DWORD err;
44   Объявляет — LPVOID lpMsgBuf;
45   Если ( (err = ::GetLastError()) != NO_ERROR && ::FormatMessageA( FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_FROM_SYSTEM, NULL, err, MAKELANGID(LANG_NEUTRAL, SUBLANG_DEFAULT), (LPSTR) &lpMsgBuf, 0, NULL ) != 0 )
55     Вызывает result.reserve(std::strlen(msg) + 2 + std::strlen((LPSTR)lpMsgBuf))
56     Вызывает result.append(msg)
57     Вызывает result.append(": ")
58     Вызывает result.append((LPSTR) lpMsgBuf)
59     Вызывает ::LocalFree(lpMsgBuf)
60   Иначе
61     Обновляет result операцией += с msg
63   Ветка препроцессора — #else
64     Объявляет — const char* system_msg = errno ? strerror(errno) : "";
65     Вызывает result.reserve(std::strlen(msg) + 2 + std::strlen(system_msg))
66     Вызывает result.append(msg)
67     Вызывает result.append(": ")
68     Вызывает result.append(system_msg)
70 Возвращает BOOST_IOSTREAMS_FAILURE(result)
```

<a id="sym-1677788"></a>

## boost::iostreams::detail::system_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/system_failure.hpp, строка 73 · function

```
BOOST_IOSTREAMS_FAILURE boost::iostreams::detail::system_failure(const std::string & msg)
```

AST · строки 73–74

```
74 Возвращает system_failure(msg.c_str())
```

<a id="sym-1677789"></a>

## boost::iostreams::detail::throw_system_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/system_failure.hpp, строка 76 · function

```
void boost::iostreams::detail::throw_system_failure(const char * msg)
```

AST · строки 76–77

```
77 Вызывает boost::throw_exception(system_failure(msg))
```

<a id="sym-1677790"></a>

## boost::iostreams::detail::throw_system_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/system_failure.hpp, строка 79 · function

```
void boost::iostreams::detail::throw_system_failure(const std::string & msg)
```

AST · строки 79–80

```
80 Вызывает boost::throw_exception(system_failure(msg))
```

<a id="sym-1677791"></a>

## boost::iostreams::detail::translate_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/translate_int_type.hpp, строка 29 · function

```
TargetTr::int_type boost::iostreams::detail::translate_int_type(typename SourceTr::int_type c)
```

AST · строки 29–33

```
31 Операция — typedef translate_int_type_impl<is_same<SourceTr, TargetTr>::value> impl;
32 Возвращает impl::template inner<SourceTr, TargetTr>::translate(c)
```

<a id="sym-1677792"></a>

## boost::iostreams::detail::translate_int_type_impl::inner::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/translate_int_type.hpp, строка 42 · function

```
TargetTr::int_type boost::iostreams::detail::translate_int_type_impl::inner::translate(typename SourceTr::int_type c)
```

AST · строки 42–42

```
42 Возвращает c
```

<a id="sym-1677793"></a>

## boost::iostreams::detail::translate_int_type_impl::inner::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/translate_int_type.hpp, строка 51 · function

```
TargetTr::int_type boost::iostreams::detail::translate_int_type_impl::inner::translate(typename SourceTr::int_type c)
```

AST · строки 51–56

```
53 Возвращает SourceTr::eq_int_type(SourceTr::eof()) ? TargetTr::eof() : TargetTr::to_int_type(SourceTr::to_char_type(c))
```

<a id="sym-1677794"></a>

## boost::iostreams::detail::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 52 · function

```
T boost::iostreams::detail::wrap(const T & t BOOST_IOSTREAMS_DISABLE_IF_STREAM (T))
```

AST · строки 52–53

```
53 Возвращает t
```

<a id="sym-1677795"></a>

## boost::iostreams::detail::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 57 · function

```
wrapped_type<T>::type boost::iostreams::detail::wrap(T & t BOOST_IOSTREAMS_ENABLE_IF_STREAM (T))
```

Возвращает результат boost::ref с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57–57

```
57 Возвращает boost::ref(t)
```

<a id="sym-1677796"></a>

## boost::iostreams::detail::wrap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 61 · function

```
wrapped_type<T>::type boost::iostreams::detail::wrap_impl(const T & t,mpl::true_)
```

AST · строки 61–61

```
61 Возвращает boost::ref(const_cast<T&>(t))
```

<a id="sym-1677797"></a>

## boost::iostreams::detail::wrap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 65 · function

```
wrapped_type<T>::type boost::iostreams::detail::wrap_impl(T & t,mpl::true_)
```

Возвращает результат boost::ref с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает boost::ref(t)
```

<a id="sym-1677798"></a>

## boost::iostreams::detail::wrap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 69 · function

```
wrapped_type<T>::type boost::iostreams::detail::wrap_impl(const T & t,mpl::false_)
```

AST · строки 69–69

```
69 Возвращает t
```

<a id="sym-1677799"></a>

## boost::iostreams::detail::wrap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 73 · function

```
wrapped_type<T>::type boost::iostreams::detail::wrap_impl(T & t,mpl::false_)
```

AST · строки 73–73

```
73 Возвращает t
```

<a id="sym-1677800"></a>

## boost::iostreams::detail::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 77 · function

```
wrapped_type<T>::type boost::iostreams::detail::wrap(const T & t)
```

AST · строки 77–77

```
77 Возвращает wrap_impl(t, is_std_io<T>())
```

<a id="sym-1677801"></a>

## boost::iostreams::detail::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 81 · function

```
wrapped_type<T>::type boost::iostreams::detail::wrap(T & t)
```

AST · строки 81–81

```
81 Возвращает wrap_impl(t, is_std_io<T>())
```

<a id="sym-1677802"></a>

## boost::iostreams::detail::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 88 · function

```
unwrapped_type<T>::type & boost::iostreams::detail::unwrap(const reference_wrapper<T> & ref)
```

Возвращает результат ref.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает ref.get()
```

<a id="sym-1677803"></a>

## boost::iostreams::detail::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 91 · function

```
unwrapped_type<T>::type & boost::iostreams::detail::unwrap(T & t)
```

Границы Ctags · строки 91–91

```
91 Возвращает t
```

<a id="sym-1677804"></a>

## boost::iostreams::detail::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/detail/wrap_unwrap.hpp, строка 94 · function

```
const typename unwrapped_type<T>::type & boost::iostreams::detail::unwrap(const T & t)
```

Границы Ctags · строки 94–94

```
94 Возвращает t
```

<a id="sym-1677805"></a>

## boost::iostreams::detail::array_adapter::array_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 39 · prototype

```
boost::iostreams::detail::array_adapter::array_adapter(char_type * begin,char_type * end)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677812)

<a id="sym-1677806"></a>

## boost::iostreams::detail::array_adapter::array_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 40 · prototype

```
boost::iostreams::detail::array_adapter::array_adapter(char_type * begin,std::size_t length)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677813)

<a id="sym-1677807"></a>

## boost::iostreams::detail::array_adapter::array_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 41 · prototype

```
boost::iostreams::detail::array_adapter::array_adapter(const char_type * begin,const char_type * end)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677814)

<a id="sym-1677808"></a>

## boost::iostreams::detail::array_adapter::array_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 42 · prototype

```
boost::iostreams::detail::array_adapter::array_adapter(const char_type * begin,std::size_t length)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677815)

<a id="sym-1677809"></a>

## boost::iostreams::detail::array_adapter::array_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 44 · function

```
boost::iostreams::detail::array_adapter::array_adapter(char_type (& ar)[N])
```

AST · строки 44–46

```
45 Инициализирует — : begin_(ar), end_(ar + N)
46 Пустое тело функции.
```

<a id="sym-1677810"></a>

## boost::iostreams::detail::array_adapter::input_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 47 · prototype

```
pair_type boost::iostreams::detail::array_adapter::input_sequence()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677816)

<a id="sym-1677811"></a>

## boost::iostreams::detail::array_adapter::output_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 48 · prototype

```
pair_type boost::iostreams::detail::array_adapter::output_sequence()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677817)

<a id="sym-1677812"></a>

## boost::iostreams::detail::array_adapter::array_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 90 · function

```
boost::iostreams::detail::array_adapter::array_adapter(char_type * begin,char_type * end)
```

AST · строки 90–93

```
92 Инициализирует — : begin_(begin), end_(end)
93 Пустое тело функции.
```

<a id="sym-1677813"></a>

## boost::iostreams::detail::array_adapter::array_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 96 · function

```
boost::iostreams::detail::array_adapter::array_adapter(char_type * begin,std::size_t length)
```

AST · строки 96–99

```
98 Инициализирует — : begin_(begin), end_(begin + length)
99 Пустое тело функции.
```

<a id="sym-1677814"></a>

## boost::iostreams::detail::array_adapter::array_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 102 · function

```
boost::iostreams::detail::array_adapter::array_adapter(const char_type * begin,const char_type * end)
```

AST · строки 102–106

```
104 Инициализирует — : begin_(const_cast<char_type*>(begin)), // Treated as read-only. end_(const_cast<char_type*>(end))
106 Вызывает BOOST_STATIC_ASSERT((!is_convertible<Mode, output>::value))
```

<a id="sym-1677815"></a>

## boost::iostreams::detail::array_adapter::array_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 109 · function

```
boost::iostreams::detail::array_adapter::array_adapter(const char_type * begin,std::size_t length)
```

AST · строки 109–113

```
111 Инициализирует — : begin_(const_cast<char_type*>(begin)), // Treated as read-only. end_(const_cast<char_type*>(begin) + length)
113 Вызывает BOOST_STATIC_ASSERT((!is_convertible<Mode, output>::value))
```

<a id="sym-1677816"></a>

## boost::iostreams::detail::array_adapter::input_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 117 · function

```
array_adapter<Mode,Ch>::pair_type boost::iostreams::detail::array_adapter::input_sequence()
```

AST · строки 117–119

```
118 Вызывает BOOST_STATIC_ASSERT((is_convertible<Mode, input>::value))
119 Возвращает pair_type(begin_, end_)
```

<a id="sym-1677817"></a>

## boost::iostreams::detail::array_adapter::output_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/array.hpp, строка 123 · function

```
array_adapter<Mode,Ch>::pair_type boost::iostreams::detail::array_adapter::output_sequence()
```

AST · строки 123–125

```
124 Вызывает BOOST_STATIC_ASSERT((is_convertible<Mode, output>::value))
125 Возвращает pair_type(begin_, end_)
```

<a id="sym-1677818"></a>

## boost::iostreams::back_insert_device::back_insert_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/back_inserter.hpp, строка 25 · function

```
boost::iostreams::back_insert_device::back_insert_device(Container & cnt)
```

AST · строки 25–25

```
25 Инициализирует — : container(&cnt)
25 Пустое тело функции.
```

<a id="sym-1677819"></a>

## boost::iostreams::back_insert_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/back_inserter.hpp, строка 26 · function

```
std::streamsize boost::iostreams::back_insert_device::write(const char_type * s,std::streamsize n)
```

AST · строки 26–30

```
28 Вызывает container->insert(container->end(), s, s + n)
29 Возвращает n
```

<a id="sym-1677820"></a>

## boost::iostreams::back_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/back_inserter.hpp, строка 36 · function

```
back_insert_device<Container> boost::iostreams::back_inserter(Container & cnt)
```

AST · строки 36–37

```
37 Возвращает back_insert_device<Container>(cnt)
```

<a id="sym-1677821"></a>

## boost::iostreams::basic_file::basic_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 41 · prototype

```
boost::iostreams::basic_file::basic_file(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out,BOOST_IOS::openmode base_mode=BOOST_IOS::in|BOOST_IOS::out)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677837)

<a id="sym-1677822"></a>

## boost::iostreams::basic_file::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 46 · prototype

```
std::streamsize boost::iostreams::basic_file::read(char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677838)

<a id="sym-1677823"></a>

## boost::iostreams::basic_file::putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 47 · prototype

```
bool boost::iostreams::basic_file::putback(char_type c)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677839)

<a id="sym-1677824"></a>

## boost::iostreams::basic_file::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 48 · prototype

```
std::streamsize boost::iostreams::basic_file::write(const char_type * s,std::streamsize n)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677840)

<a id="sym-1677825"></a>

## boost::iostreams::basic_file::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 49 · prototype

```
std::streampos boost::iostreams::basic_file::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677841)

<a id="sym-1677826"></a>

## boost::iostreams::basic_file::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 52 · prototype

```
void boost::iostreams::basic_file::open(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out,BOOST_IOS::openmode base_mode=BOOST_IOS::in|BOOST_IOS::out)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677842)

<a id="sym-1677827"></a>

## boost::iostreams::basic_file::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 57 · prototype

```
bool boost::iostreams::basic_file::is_open() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677843)

<a id="sym-1677828"></a>

## boost::iostreams::basic_file::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 58 · prototype

```
void boost::iostreams::basic_file::close()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677844)

<a id="sym-1677829"></a>

## boost::iostreams::basic_file::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 59 · prototype

```
bool boost::iostreams::basic_file::flush()
```

[Разбор связанной реализации](symbols-1678.md#sym-1677845)

<a id="sym-1677830"></a>

## boost::iostreams::basic_file::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 61 · function

```
void boost::iostreams::basic_file::imbue(const std::locale & loc)
```

Передаёт управление pimpl_->file_.pubimbue с аргументами loc. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает pimpl_->file_.pubimbue(loc)
```

<a id="sym-1677831"></a>

## boost::iostreams::basic_file::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 65 · function

```
boost::iostreams::basic_file::impl::impl(const std::string & path,BOOST_IOS::openmode mode)
```

AST · строки 65–66

```
66 Вызывает file_.open(path.c_str(), mode)
```

<a id="sym-1677832"></a>

## boost::iostreams::basic_file::impl::~impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 67 · function

```
boost::iostreams::basic_file::impl::~impl()
```

AST · строки 67–67

```
67 Если (file_.is_open())
67   Вызывает file_.close()
```

<a id="sym-1677833"></a>

## boost::iostreams::basic_file_source::basic_file_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 89 · function

```
boost::iostreams::basic_file_source::basic_file_source(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::in)
```

AST · строки 89–93

```
92 Инициализирует — : basic_file<Ch>(path, mode & ~BOOST_IOS::out, BOOST_IOS::in)
93 Пустое тело функции.
```

<a id="sym-1677834"></a>

## boost::iostreams::basic_file_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 94 · function

```
void boost::iostreams::basic_file_source::open(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::in)
```

AST · строки 94–98

```
97 Вызывает basic_file<Ch>::open(path, mode & ~BOOST_IOS::out, BOOST_IOS::in)
```

<a id="sym-1677835"></a>

## boost::iostreams::basic_file_sink::basic_file_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 118 · function

```
boost::iostreams::basic_file_sink::basic_file_sink(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::out)
```

AST · строки 118–121

```
120 Инициализирует — : basic_file<Ch>(path, mode & ~BOOST_IOS::in, BOOST_IOS::out)
121 Пустое тело функции.
```

<a id="sym-1677836"></a>

## boost::iostreams::basic_file_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 122 · function

```
void boost::iostreams::basic_file_sink::open(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::out)
```

AST · строки 122–126

```
125 Вызывает basic_file<Ch>::open(path, mode & ~BOOST_IOS::in, BOOST_IOS::out)
```

<a id="sym-1677837"></a>

## boost::iostreams::basic_file::basic_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 135 · function

```
boost::iostreams::basic_file::basic_file(const std::string & path,BOOST_IOS::openmode mode,BOOST_IOS::openmode base_mode)
```

Передаёт управление open с аргументами path, mode, base_mode. Сам вызов записан как отдельная инструкция.

AST · строки 135–140

```
139 Вызывает open(path, mode, base_mode)
```

<a id="sym-1677838"></a>

## boost::iostreams::basic_file::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 143 · function

```
std::streamsize boost::iostreams::basic_file::read(char_type * s,std::streamsize n)
```

AST · строки 143–148

```
146 Объявляет — std::streamsize result = pimpl_->file_.sgetn(s, n);
147 Возвращает result != 0 ? result : -1
```

<a id="sym-1677839"></a>

## boost::iostreams::basic_file::putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 151 · function

```
bool boost::iostreams::basic_file::putback(char_type c)
```

AST · строки 151–154

```
153 Возвращает !!pimpl_->file_.sputbackc(c)
```

<a id="sym-1677840"></a>

## boost::iostreams::basic_file::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 157 · function

```
std::streamsize boost::iostreams::basic_file::write(const char_type * s,std::streamsize n)
```

Возвращает результат pimpl_->file_.sputn с аргументами s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–159

```
159 Возвращает pimpl_->file_.sputn(s, n)
```

<a id="sym-1677841"></a>

## boost::iostreams::basic_file::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 162 · function

```
std::streampos boost::iostreams::basic_file::seek(stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode)
```

Возвращает результат iostreams::seek с аргументами pimpl_->file_, off, way. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
165 Возвращает iostreams::seek(pimpl_->file_, off, way)
```

<a id="sym-1677842"></a>

## boost::iostreams::basic_file::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 168 · function

```
void boost::iostreams::basic_file::open(const std::string & path,BOOST_IOS::openmode mode,BOOST_IOS::openmode base_mode)
```

AST · строки 168–173

```
172 Вызывает pimpl_.reset(new impl(path, mode | base_mode))
```

<a id="sym-1677843"></a>

## boost::iostreams::basic_file::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 176 · function

```
bool boost::iostreams::basic_file::is_open() const
```

Возвращает результат pimpl_->file_.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает pimpl_->file_.is_open()
```

<a id="sym-1677844"></a>

## boost::iostreams::basic_file::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 179 · function

```
void boost::iostreams::basic_file::close()
```

Передаёт управление pimpl_->file_.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает pimpl_->file_.close()
```

<a id="sym-1677845"></a>

## boost::iostreams::basic_file::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file.hpp, строка 182 · function

```
bool boost::iostreams::basic_file::flush()
```

AST · строки 182–183

```
183 Возвращает pimpl_->file_.BOOST_IOSTREAMS_PUBSYNC() == 0
```

<a id="sym-1677846"></a>

## boost::iostreams::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 62 · prototype

```
boost::iostreams::file_descriptor::file_descriptor()
```

Комментарий исходника

```
Default constructor
```

<a id="sym-1677847"></a>

## boost::iostreams::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 65 · prototype

```
boost::iostreams::file_descriptor::file_descriptor(handle_type fd,file_descriptor_flags)
```

Комментарий исходника

```
Constructors taking file desciptors
```

<a id="sym-1677848"></a>

## boost::iostreams::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 67 · prototype

```
boost::iostreams::file_descriptor::file_descriptor(int fd,file_descriptor_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677849"></a>

## boost::iostreams::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 72 · prototype

```
boost::iostreams::file_descriptor::file_descriptor(handle_type fd,bool close_on_exit=false)
```

Комментарий исходника

```
Constructors taking file desciptors
```

<a id="sym-1677850"></a>

## boost::iostreams::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 74 · prototype

```
boost::iostreams::file_descriptor::file_descriptor(int fd,bool close_on_exit=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677851"></a>

## boost::iostreams::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 79 · prototype

```
boost::iostreams::file_descriptor::file_descriptor(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out)
```

Комментарий исходника

```
Constructor taking a std:: string
```

<a id="sym-1677852"></a>

## boost::iostreams::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 84 · prototype

```
boost::iostreams::file_descriptor::file_descriptor(const char * path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out)
```

Комментарий исходника

```
Constructor taking a C-style string
```

<a id="sym-1677853"></a>

## boost::iostreams::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 90 · function

```
boost::iostreams::file_descriptor::file_descriptor(const Path & path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 90–96

```
94 Вызывает init()
95 Вызывает open(detail::path(path), mode)
```

<a id="sym-1677854"></a>

## boost::iostreams::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 99 · prototype

```
boost::iostreams::file_descriptor::file_descriptor(const file_descriptor & other)
```

Комментарий исходника

```
Copy constructor
```

<a id="sym-1677855"></a>

## boost::iostreams::file_descriptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 102 · prototype

```
void boost::iostreams::file_descriptor::open(handle_type fd,file_descriptor_flags)
```

Употребления имени в той же области · [строка 95](symbols-1678.md#sym-1677853)

Комментарий исходника

```
open overloads taking file descriptors
```

<a id="sym-1677856"></a>

## boost::iostreams::file_descriptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 104 · prototype

```
void boost::iostreams::file_descriptor::open(int fd,file_descriptor_flags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 95](symbols-1678.md#sym-1677853)

<a id="sym-1677857"></a>

## boost::iostreams::file_descriptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 109 · prototype

```
void boost::iostreams::file_descriptor::open(handle_type fd,bool close_on_exit=false)
```

Употребления имени в той же области · [строка 95](symbols-1678.md#sym-1677853)

Комментарий исходника

```
open overloads taking file descriptors
```

<a id="sym-1677858"></a>

## boost::iostreams::file_descriptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 111 · prototype

```
void boost::iostreams::file_descriptor::open(int fd,bool close_on_exit=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 95](symbols-1678.md#sym-1677853)

<a id="sym-1677859"></a>

## boost::iostreams::file_descriptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 116 · prototype

```
void boost::iostreams::file_descriptor::open(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out)
```

Употребления имени в той же области · [строка 95](symbols-1678.md#sym-1677853)

Комментарий исходника

```
open overload taking a std::string
```

<a id="sym-1677860"></a>

## boost::iostreams::file_descriptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 121 · prototype

```
void boost::iostreams::file_descriptor::open(const char * path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out)
```

Употребления имени в той же области · [строка 95](symbols-1678.md#sym-1677853)

Комментарий исходника

```
open overload taking C-style string
```

<a id="sym-1677861"></a>

## boost::iostreams::file_descriptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 127 · function

```
void boost::iostreams::file_descriptor::open(const Path & path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 127–130

```
130 Вызывает open(detail::path(path), mode)
```

<a id="sym-1677862"></a>

## boost::iostreams::file_descriptor::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 132 · prototype

```
bool boost::iostreams::file_descriptor::is_open() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677863"></a>

## boost::iostreams::file_descriptor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 133 · prototype

```
void boost::iostreams::file_descriptor::close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1677864"></a>

## boost::iostreams::file_descriptor::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 134 · prototype

```
std::streamsize boost::iostreams::file_descriptor::read(char_type * s,std::streamsize n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677865"></a>

## boost::iostreams::file_descriptor::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 135 · prototype

```
std::streamsize boost::iostreams::file_descriptor::write(const char_type * s,std::streamsize n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677866"></a>

## boost::iostreams::file_descriptor::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 136 · prototype

```
std::streampos boost::iostreams::file_descriptor::seek(stream_offset off,BOOST_IOS::seekdir way)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677867"></a>

## boost::iostreams::file_descriptor::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 137 · prototype

```
handle_type boost::iostreams::file_descriptor::handle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677868"></a>

## boost::iostreams::file_descriptor::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 139 · prototype

```
void boost::iostreams::file_descriptor::init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 94](symbols-1678.md#sym-1677853)

<a id="sym-1677869"></a>

## boost::iostreams::file_descriptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 142 · prototype

```
void boost::iostreams::file_descriptor::open(const detail::path & path,BOOST_IOS::openmode,BOOST_IOS::openmode=BOOST_IOS::openmode (0))
```

Употребления имени в той же области · [строка 95](symbols-1678.md#sym-1677853)

Комментарий исходника

```
open overload taking a detail::path
```

<a id="sym-1677870"></a>

## boost::iostreams::file_descriptor_source::file_descriptor_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 170 · function

```
boost::iostreams::file_descriptor_source::file_descriptor_source()
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1677871"></a>

## boost::iostreams::file_descriptor_source::file_descriptor_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 173 · prototype

```
boost::iostreams::file_descriptor_source::file_descriptor_source(handle_type fd,file_descriptor_flags)
```

Комментарий исходника

```
Constructors taking file desciptors
```

<a id="sym-1677872"></a>

## boost::iostreams::file_descriptor_source::file_descriptor_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 175 · prototype

```
boost::iostreams::file_descriptor_source::file_descriptor_source(int fd,file_descriptor_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677873"></a>

## boost::iostreams::file_descriptor_source::file_descriptor_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 180 · prototype

```
boost::iostreams::file_descriptor_source::file_descriptor_source(handle_type fd,bool close_on_exit=false)
```

Комментарий исходника

```
Constructors taking file desciptors
```

<a id="sym-1677874"></a>

## boost::iostreams::file_descriptor_source::file_descriptor_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 182 · prototype

```
boost::iostreams::file_descriptor_source::file_descriptor_source(int fd,bool close_on_exit=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677875"></a>

## boost::iostreams::file_descriptor_source::file_descriptor_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 187 · prototype

```
boost::iostreams::file_descriptor_source::file_descriptor_source(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::in)
```

Комментарий исходника

```
Constructor taking a std:: string
```

<a id="sym-1677876"></a>

## boost::iostreams::file_descriptor_source::file_descriptor_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 191 · prototype

```
boost::iostreams::file_descriptor_source::file_descriptor_source(const char * path,BOOST_IOS::openmode mode=BOOST_IOS::in)
```

Комментарий исходника

```
Constructor taking a C-style string
```

<a id="sym-1677877"></a>

## boost::iostreams::file_descriptor_source::file_descriptor_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 196 · function

```
boost::iostreams::file_descriptor_source::file_descriptor_source(const Path & path,BOOST_IOS::openmode mode=BOOST_IOS::in)
```

AST · строки 196–198

```
198 Вызывает open(detail::path(path), mode)
```

<a id="sym-1677878"></a>

## boost::iostreams::file_descriptor_source::file_descriptor_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 201 · prototype

```
boost::iostreams::file_descriptor_source::file_descriptor_source(const file_descriptor_source & other)
```

Комментарий исходника

```
Copy constructor
```

<a id="sym-1677879"></a>

## boost::iostreams::file_descriptor_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 204 · prototype

```
void boost::iostreams::file_descriptor_source::open(handle_type fd,file_descriptor_flags)
```

Употребления имени в той же области · [строка 198](symbols-1678.md#sym-1677877)

Комментарий исходника

```
Constructors taking file desciptors
```

<a id="sym-1677880"></a>

## boost::iostreams::file_descriptor_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 206 · prototype

```
void boost::iostreams::file_descriptor_source::open(int fd,file_descriptor_flags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 198](symbols-1678.md#sym-1677877)

<a id="sym-1677881"></a>

## boost::iostreams::file_descriptor_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 211 · prototype

```
void boost::iostreams::file_descriptor_source::open(handle_type fd,bool close_on_exit=false)
```

Употребления имени в той же области · [строка 198](symbols-1678.md#sym-1677877)

Комментарий исходника

```
open overloads taking file descriptors
```

<a id="sym-1677882"></a>

## boost::iostreams::file_descriptor_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 213 · prototype

```
void boost::iostreams::file_descriptor_source::open(int fd,bool close_on_exit=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 198](symbols-1678.md#sym-1677877)

<a id="sym-1677883"></a>

## boost::iostreams::file_descriptor_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 218 · prototype

```
void boost::iostreams::file_descriptor_source::open(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::in)
```

Употребления имени в той же области · [строка 198](symbols-1678.md#sym-1677877)

Комментарий исходника

```
open overload taking a std::string
```

<a id="sym-1677884"></a>

## boost::iostreams::file_descriptor_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 221 · prototype

```
void boost::iostreams::file_descriptor_source::open(const char * path,BOOST_IOS::openmode mode=BOOST_IOS::in)
```

Употребления имени в той же области · [строка 198](symbols-1678.md#sym-1677877)

Комментарий исходника

```
open overload taking C-style string
```

<a id="sym-1677885"></a>

## boost::iostreams::file_descriptor_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 225 · prototype

```
void boost::iostreams::file_descriptor_source::open(const Path & path,BOOST_IOS::openmode mode=BOOST_IOS::in)
```

Употребления имени в той же области · [строка 198](symbols-1678.md#sym-1677877)

Комментарий исходника

```
open overload taking a Boost.Filesystem path
```

<a id="sym-1677886"></a>

## boost::iostreams::file_descriptor_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 229 · prototype

```
void boost::iostreams::file_descriptor_source::open(const detail::path & path,BOOST_IOS::openmode)
```

Употребления имени в той же области · [строка 198](symbols-1678.md#sym-1677877)

Комментарий исходника

```
open overload taking a detail::path
```

<a id="sym-1677887"></a>

## boost::iostreams::file_descriptor_sink::file_descriptor_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 252 · function

```
boost::iostreams::file_descriptor_sink::file_descriptor_sink()
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-1677888"></a>

## boost::iostreams::file_descriptor_sink::file_descriptor_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 255 · prototype

```
boost::iostreams::file_descriptor_sink::file_descriptor_sink(handle_type fd,file_descriptor_flags)
```

Комментарий исходника

```
Constructors taking file desciptors
```

<a id="sym-1677889"></a>

## boost::iostreams::file_descriptor_sink::file_descriptor_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 257 · prototype

```
boost::iostreams::file_descriptor_sink::file_descriptor_sink(int fd,file_descriptor_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677890"></a>

## boost::iostreams::file_descriptor_sink::file_descriptor_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 262 · prototype

```
boost::iostreams::file_descriptor_sink::file_descriptor_sink(handle_type fd,bool close_on_exit=false)
```

Комментарий исходника

```
Constructors taking file desciptors
```

<a id="sym-1677891"></a>

## boost::iostreams::file_descriptor_sink::file_descriptor_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 264 · prototype

```
boost::iostreams::file_descriptor_sink::file_descriptor_sink(int fd,bool close_on_exit=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677892"></a>

## boost::iostreams::file_descriptor_sink::file_descriptor_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 269 · prototype

```
boost::iostreams::file_descriptor_sink::file_descriptor_sink(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::out)
```

Комментарий исходника

```
Constructor taking a std:: string
```

<a id="sym-1677893"></a>

## boost::iostreams::file_descriptor_sink::file_descriptor_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 273 · prototype

```
boost::iostreams::file_descriptor_sink::file_descriptor_sink(const char * path,BOOST_IOS::openmode mode=BOOST_IOS::out)
```

Комментарий исходника

```
Constructor taking a C-style string
```

<a id="sym-1677894"></a>

## boost::iostreams::file_descriptor_sink::file_descriptor_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 278 · function

```
boost::iostreams::file_descriptor_sink::file_descriptor_sink(const Path & path,BOOST_IOS::openmode mode=BOOST_IOS::out)
```

AST · строки 278–280

```
280 Вызывает open(detail::path(path), mode)
```

<a id="sym-1677895"></a>

## boost::iostreams::file_descriptor_sink::file_descriptor_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 283 · prototype

```
boost::iostreams::file_descriptor_sink::file_descriptor_sink(const file_descriptor_sink & other)
```

Комментарий исходника

```
Copy constructor
```

<a id="sym-1677896"></a>

## boost::iostreams::file_descriptor_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 286 · prototype

```
void boost::iostreams::file_descriptor_sink::open(handle_type fd,file_descriptor_flags)
```

Употребления имени в той же области · [строка 280](symbols-1678.md#sym-1677894)

Комментарий исходника

```
open overloads taking file descriptors
```

<a id="sym-1677897"></a>

## boost::iostreams::file_descriptor_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 288 · prototype

```
void boost::iostreams::file_descriptor_sink::open(int fd,file_descriptor_flags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 280](symbols-1678.md#sym-1677894)

<a id="sym-1677898"></a>

## boost::iostreams::file_descriptor_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 293 · prototype

```
void boost::iostreams::file_descriptor_sink::open(handle_type fd,bool close_on_exit=false)
```

Употребления имени в той же области · [строка 280](symbols-1678.md#sym-1677894)

Комментарий исходника

```
open overloads taking file descriptors
```

<a id="sym-1677899"></a>

## boost::iostreams::file_descriptor_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 295 · prototype

```
void boost::iostreams::file_descriptor_sink::open(int fd,bool close_on_exit=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 280](symbols-1678.md#sym-1677894)

<a id="sym-1677900"></a>

## boost::iostreams::file_descriptor_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 300 · prototype

```
void boost::iostreams::file_descriptor_sink::open(const std::string & path,BOOST_IOS::openmode mode=BOOST_IOS::out)
```

Употребления имени в той же области · [строка 280](symbols-1678.md#sym-1677894)

Комментарий исходника

```
open overload taking a std::string
```

<a id="sym-1677901"></a>

## boost::iostreams::file_descriptor_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 304 · prototype

```
void boost::iostreams::file_descriptor_sink::open(const char * path,BOOST_IOS::openmode mode=BOOST_IOS::out)
```

Употребления имени в той же области · [строка 280](symbols-1678.md#sym-1677894)

Комментарий исходника

```
open overload taking C-style string
```

<a id="sym-1677902"></a>

## boost::iostreams::file_descriptor_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 309 · function

```
void boost::iostreams::file_descriptor_sink::open(const Path & path,BOOST_IOS::openmode mode=BOOST_IOS::out)
```

AST · строки 309–311

```
311 Вызывает open(detail::path(path), mode)
```

<a id="sym-1677903"></a>

## boost::iostreams::file_descriptor_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/file_descriptor.hpp, строка 315 · prototype

```
void boost::iostreams::file_descriptor_sink::open(const detail::path & path,BOOST_IOS::openmode)
```

Употребления имени в той же области · [строка 280](symbols-1678.md#sym-1677894)

Комментарий исходника

```
open overload taking a detail::path
```

<a id="sym-1677904"></a>

## boost::iostreams::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 62 · prototype

```
mapped_file_base::mapmode boost::iostreams::operator |(mapped_file_base::mapmode a,mapped_file_base::mapmode b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677905"></a>

## boost::iostreams::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 65 · prototype

```
mapped_file_base::mapmode boost::iostreams::operator &(mapped_file_base::mapmode a,mapped_file_base::mapmode b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677906"></a>

## boost::iostreams::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 68 · prototype

```
mapped_file_base::mapmode boost::iostreams::operator ^(mapped_file_base::mapmode a,mapped_file_base::mapmode b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677907"></a>

## boost::iostreams::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 71 · prototype

```
mapped_file_base::mapmode boost::iostreams::operator ~(mapped_file_base::mapmode a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677908"></a>

## boost::iostreams::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 74 · prototype

```
mapped_file_base::mapmode boost::iostreams::operator |=(mapped_file_base::mapmode & a,mapped_file_base::mapmode b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677909"></a>

## boost::iostreams::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 77 · prototype

```
mapped_file_base::mapmode boost::iostreams::operator &=(mapped_file_base::mapmode & a,mapped_file_base::mapmode b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677910"></a>

## boost::iostreams::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 80 · prototype

```
mapped_file_base::mapmode boost::iostreams::operator ^=(mapped_file_base::mapmode & a,mapped_file_base::mapmode b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677911"></a>

## boost::iostreams::detail::mapped_file_params_base::mapped_file_params_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 87 · function

```
boost::iostreams::detail::mapped_file_params_base::mapped_file_params_base()
```

AST · строки 87–91

```
88 Инициализирует — : flags(static_cast<mapped_file_base::mapmode>(0)), mode(), offset(0), length(static_cast<std::size_t>(-1)), new_file_size(0), hint(0)
91 Пустое тело функции.
```

<a id="sym-1677912"></a>

## boost::iostreams::detail::mapped_file_params_base::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 94 · prototype

```
void boost::iostreams::detail::mapped_file_params_base::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1677913"></a>

## boost::iostreams::basic_mapped_file_params::basic_mapped_file_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 125 · function

```
boost::iostreams::basic_mapped_file_params::basic_mapped_file_params()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1677914"></a>

## boost::iostreams::basic_mapped_file_params::basic_mapped_file_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 128 · function

```
boost::iostreams::basic_mapped_file_params::basic_mapped_file_params(const Path & p)
```

AST · строки 128–128

```
128 Инициализирует — : path(p)
128 Пустое тело функции.
```

<a id="sym-1677915"></a>

## boost::iostreams::basic_mapped_file_params::basic_mapped_file_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 132 · function

```
boost::iostreams::basic_mapped_file_params::basic_mapped_file_params(const PathT & p)
```

AST · строки 132–132

```
132 Инициализирует — : path(p)
132 Пустое тело функции.
```

<a id="sym-1677916"></a>

## boost::iostreams::basic_mapped_file_params::basic_mapped_file_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 135 · function

```
boost::iostreams::basic_mapped_file_params::basic_mapped_file_params(const basic_mapped_file_params & other)
```

AST · строки 135–137

```
136 Инициализирует — : base_type(other), path(other.path)
137 Пустое тело функции.
```

<a id="sym-1677917"></a>

## boost::iostreams::basic_mapped_file_params::basic_mapped_file_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 141 · function

```
boost::iostreams::basic_mapped_file_params::basic_mapped_file_params(const basic_mapped_file_params<PathT> & other)
```

AST · строки 141–143

```
142 Инициализирует — : base_type(other), path(other.path)
143 Пустое тело функции.
```

<a id="sym-1677918"></a>

## boost::iostreams::mapped_file_source::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 171 · prototype

```
boost::iostreams::mapped_file_source::BOOST_STATIC_CONSTANT(size_type,max_length=static_cast<size_type> (-1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1677919"></a>

## boost::iostreams::mapped_file_source::mapped_file_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 174 · prototype

```
boost::iostreams::mapped_file_source::mapped_file_source()
```

Комментарий исходника

```
Default constructor
```

<a id="sym-1677920"></a>

## boost::iostreams::mapped_file_source::mapped_file_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 178 · prototype

```
boost::iostreams::mapped_file_source::mapped_file_source(const basic_mapped_file_params<Path> & p)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677968)

Комментарий исходника

```
Constructor taking a parameters object
```

<a id="sym-1677921"></a>

## boost::iostreams::mapped_file_source::mapped_file_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 182 · prototype

```
boost::iostreams::mapped_file_source::mapped_file_source(const Path & path,size_type length=max_length,boost::intmax_t offset=0)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677969)

Комментарий исходника

```
Constructor taking a list of parameters
```

<a id="sym-1677922"></a>

## boost::iostreams::mapped_file_source::mapped_file_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 187 · prototype

```
boost::iostreams::mapped_file_source::mapped_file_source(const mapped_file_source & other)
```

Комментарий исходника

```
Copy Constructor
```

<a id="sym-1677923"></a>

## boost::iostreams::mapped_file_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 192 · prototype

```
void boost::iostreams::mapped_file_source::open(const basic_mapped_file_params<Path> & p)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677970)

<a id="sym-1677924"></a>

## boost::iostreams::mapped_file_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 195 · prototype

```
void boost::iostreams::mapped_file_source::open(const Path & path,size_type length=max_length,boost::intmax_t offset=0)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677971)

<a id="sym-1677925"></a>

## boost::iostreams::mapped_file_source::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 199 · prototype

```
bool boost::iostreams::mapped_file_source::is_open() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677926"></a>

## boost::iostreams::mapped_file_source::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 200 · prototype

```
void boost::iostreams::mapped_file_source::close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1677927"></a>

## boost::iostreams::mapped_file_source::operator safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 201 · prototype

```
boost::iostreams::mapped_file_source::operator safe_bool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677928"></a>

## boost::iostreams::mapped_file_source::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 202 · prototype

```
bool boost::iostreams::mapped_file_source::operator !() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677929"></a>

## boost::iostreams::mapped_file_source::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 203 · prototype

```
mapmode boost::iostreams::mapped_file_source::flags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677930"></a>

## boost::iostreams::mapped_file_source::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 207 · prototype

```
size_type boost::iostreams::mapped_file_source::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677931"></a>

## boost::iostreams::mapped_file_source::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 208 · prototype

```
const char * boost::iostreams::mapped_file_source::data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677932"></a>

## boost::iostreams::mapped_file_source::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 209 · prototype

```
iterator boost::iostreams::mapped_file_source::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677933"></a>

## boost::iostreams::mapped_file_source::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 210 · prototype

```
iterator boost::iostreams::mapped_file_source::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1677934"></a>

## boost::iostreams::mapped_file_source::alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 216 · prototype

```
int boost::iostreams::mapped_file_source::alignment()
```

Комментарий исходника

```
Returns the allocation granularity for virtual memory. Values passed
as offsets must be multiples of this value.
```

<a id="sym-1677935"></a>

## boost::iostreams::mapped_file_source::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 219 · prototype

```
void boost::iostreams::mapped_file_source::init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 391](symbols-1678.md#sym-1677968) · [строка 396](symbols-1678.md#sym-1677969)

<a id="sym-1677936"></a>

## boost::iostreams::mapped_file_source::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 220 · prototype

```
void boost::iostreams::mapped_file_source::open_impl(const param_type & p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 410](symbols-1678.md#sym-1677970)

<a id="sym-1677937"></a>

## boost::iostreams::mapped_file::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 244 · prototype

```
boost::iostreams::mapped_file::BOOST_STATIC_CONSTANT(size_type,max_length=delegate_type::max_length)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1677938"></a>

## boost::iostreams::mapped_file::mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 247 · function

```
boost::iostreams::mapped_file::mapped_file()
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1677939"></a>

## boost::iostreams::mapped_file::mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 251 · prototype

```
boost::iostreams::mapped_file::mapped_file(const basic_mapped_file_params<Path> & p)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677972)

Комментарий исходника

```
Construstor taking a parameters object
```

<a id="sym-1677940"></a>

## boost::iostreams::mapped_file::mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 255 · prototype

```
boost::iostreams::mapped_file::mapped_file(const Path & path,mapmode flags,size_type length=max_length,stream_offset offset=0)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677973)

Комментарий исходника

```
Constructor taking a list of parameters
```

<a id="sym-1677941"></a>

## boost::iostreams::mapped_file::mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 263 · prototype

```
boost::iostreams::mapped_file::mapped_file(const Path & path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out,size_type length=max_length,stream_offset offset=0)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677974)

Комментарий исходника

```
Constructor taking a list of parameters, including a
std::ios_base::openmode (deprecated)
```

<a id="sym-1677942"></a>

## boost::iostreams::mapped_file::mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 270 · prototype

```
boost::iostreams::mapped_file::mapped_file(const mapped_file & other)
```

Комментарий исходника

```
Copy Constructor
```

<a id="sym-1677943"></a>

## boost::iostreams::mapped_file::operator mapped_file_source&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 274 · function

```
boost::iostreams::mapped_file::operator mapped_file_source&()
```

Границы Ctags · строки 274–274

```
274 Возвращает delegate_
```

<a id="sym-1677944"></a>

## boost::iostreams::mapped_file::operator const mapped_file_source&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 275 · function

```
boost::iostreams::mapped_file::operator const mapped_file_source&() const
```

Границы Ctags · строки 275–275

```
275 Возвращает delegate_
```

<a id="sym-1677945"></a>

## boost::iostreams::mapped_file::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 281 · prototype

```
void boost::iostreams::mapped_file::open(const basic_mapped_file_params<Path> & p)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677975)

Комментарий исходника

```
open overload taking a parameters object
```

<a id="sym-1677946"></a>

## boost::iostreams::mapped_file::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 285 · prototype

```
void boost::iostreams::mapped_file::open(const Path & path,mapmode mode,size_type length=max_length,stream_offset offset=0)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677976)

Комментарий исходника

```
open overload taking a list of parameters
```

<a id="sym-1677947"></a>

## boost::iostreams::mapped_file::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 293 · prototype

```
void boost::iostreams::mapped_file::open(const Path & path,BOOST_IOS::openmode mode=BOOST_IOS::in|BOOST_IOS::out,size_type length=max_length,stream_offset offset=0)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677977)

Комментарий исходника

```
open overload taking a list of parameters, including a
std::ios_base::openmode (deprecated)
```

<a id="sym-1677948"></a>

## boost::iostreams::mapped_file::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 299 · function

```
bool boost::iostreams::mapped_file::is_open() const
```

Возвращает результат delegate_.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает delegate_.is_open()
```

<a id="sym-1677949"></a>

## boost::iostreams::mapped_file::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 300 · function

```
void boost::iostreams::mapped_file::close()
```

Передаёт управление delegate_.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 300–300

```
300 Вызывает delegate_.close()
```

<a id="sym-1677950"></a>

## boost::iostreams::mapped_file::operator safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 301 · function

```
boost::iostreams::mapped_file::operator safe_bool() const
```

Границы Ctags · строки 301–301

```
301 Возвращает delegate_
```

<a id="sym-1677951"></a>

## boost::iostreams::mapped_file::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 302 · function

```
bool boost::iostreams::mapped_file::operator !() const
```

Возвращает результат применения оператора ! к delegate_.

AST · строки 302–302

```
302 Возвращает !delegate_
```

<a id="sym-1677952"></a>

## boost::iostreams::mapped_file::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 303 · function

```
mapmode boost::iostreams::mapped_file::flags() const
```

Возвращает результат delegate_.flags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает delegate_.flags()
```

<a id="sym-1677953"></a>

## boost::iostreams::mapped_file::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 307 · function

```
size_type boost::iostreams::mapped_file::size() const
```

Возвращает результат delegate_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает delegate_.size()
```

<a id="sym-1677954"></a>

## boost::iostreams::mapped_file::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 308 · prototype

```
char * boost::iostreams::mapped_file::data() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677978)

<a id="sym-1677955"></a>

## boost::iostreams::mapped_file::const_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 309 · function

```
const char * boost::iostreams::mapped_file::const_data() const
```

Возвращает результат delegate_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает delegate_.data()
```

<a id="sym-1677956"></a>

## boost::iostreams::mapped_file::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 310 · function

```
iterator boost::iostreams::mapped_file::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает data()
```

<a id="sym-1677957"></a>

## boost::iostreams::mapped_file::const_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 311 · function

```
const_iterator boost::iostreams::mapped_file::const_begin() const
```

Возвращает результат const_data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает const_data()
```

<a id="sym-1677958"></a>

## boost::iostreams::mapped_file::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 312 · prototype

```
iterator boost::iostreams::mapped_file::end() const
```

[Разбор связанной реализации](symbols-1678.md#sym-1677979)

<a id="sym-1677959"></a>

## boost::iostreams::mapped_file::const_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 313 · function

```
const_iterator boost::iostreams::mapped_file::const_end() const
```

AST · строки 313–313

```
313 Возвращает const_data() + size()
```

<a id="sym-1677960"></a>

## boost::iostreams::mapped_file::alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 319 · function

```
int boost::iostreams::mapped_file::alignment()
```

Возвращает результат mapped_file_source::alignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает mapped_file_source::alignment()
```

<a id="sym-1677961"></a>

## boost::iostreams::mapped_file::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 323 · prototype

```
void boost::iostreams::mapped_file::resize(stream_offset new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1677962"></a>

## boost::iostreams::mapped_file_sink::mapped_file_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 359 · function

```
boost::iostreams::mapped_file_sink::mapped_file_sink()
```

AST · строки 359–359

```
359 Пустое тело функции.
```

<a id="sym-1677963"></a>

## boost::iostreams::mapped_file_sink::mapped_file_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 363 · prototype

```
boost::iostreams::mapped_file_sink::mapped_file_sink(const basic_mapped_file_params<Path> & p)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677980)

Комментарий исходника

```
Constructor taking a parameters object
```

<a id="sym-1677964"></a>

## boost::iostreams::mapped_file_sink::mapped_file_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 367 · prototype

```
boost::iostreams::mapped_file_sink::mapped_file_sink(const Path & path,size_type length=max_length,boost::intmax_t offset=0,mapmode flags=readwrite)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677981)

Комментарий исходника

```
Constructor taking a list of parameters
```

<a id="sym-1677965"></a>

## boost::iostreams::mapped_file_sink::mapped_file_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 373 · prototype

```
boost::iostreams::mapped_file_sink::mapped_file_sink(const mapped_file_sink & other)
```

Комментарий исходника

```
Copy Constructor
```

<a id="sym-1677966"></a>

## boost::iostreams::mapped_file_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 377 · prototype

```
void boost::iostreams::mapped_file_sink::open(const basic_mapped_file_params<Path> & p)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677982)

Комментарий исходника

```
open overload taking a parameters object
```

<a id="sym-1677967"></a>

## boost::iostreams::mapped_file_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 381 · prototype

```
void boost::iostreams::mapped_file_sink::open(const Path & path,size_type length=max_length,boost::intmax_t offset=0,mapmode flags=readwrite)
```

[Разбор связанной реализации](symbols-1678.md#sym-1677983)

Комментарий исходника

```
open overload taking a list of parameters
```

<a id="sym-1677968"></a>

## boost::iostreams::mapped_file_source::mapped_file_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 390 · function

```
boost::iostreams::mapped_file_source::mapped_file_source(const basic_mapped_file_params<Path> & p)
```

AST · строки 390–391

```
391 Вызывает init()
391 Вызывает open(p)
```

<a id="sym-1677969"></a>

## boost::iostreams::mapped_file_source::mapped_file_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 394 · function

```
boost::iostreams::mapped_file_source::mapped_file_source(const Path & path,size_type length,boost::intmax_t offset)
```

AST · строки 394–396

```
396 Вызывает init()
396 Вызывает open(path, length, offset)
```

<a id="sym-1677970"></a>

## boost::iostreams::mapped_file_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 399 · function

```
void boost::iostreams::mapped_file_source::open(const basic_mapped_file_params<Path> & p)
```

AST · строки 399–411

```
401 Объявляет — param_type params(p);
402 Если (params.flags)
403   Если (params.flags != mapped_file::readonly)
404     Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("invalid flags"))
405 Иначе
406   Если (params.mode & BOOST_IOS::out)
407     Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("invalid mode"))
408   Обновляет params.mode операцией |= с BOOST_IOS::in
410 Вызывает open_impl(params)
```

<a id="sym-1677971"></a>

## boost::iostreams::mapped_file_source::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 414 · function

```
void boost::iostreams::mapped_file_source::open(const Path & path,size_type length,boost::intmax_t offset)
```

AST · строки 414–421

```
417 Объявляет — param_type p(path);
418 Записывает в p.length значение length
419 Записывает в p.offset значение offset
420 Вызывает open(p)
```

<a id="sym-1677972"></a>

## boost::iostreams::mapped_file::mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 426 · function

```
boost::iostreams::mapped_file::mapped_file(const basic_mapped_file_params<Path> & p)
```

Передаёт управление open с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 426–427

```
427 Вызывает open(p)
```

<a id="sym-1677973"></a>

## boost::iostreams::mapped_file::mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 430 · function

```
boost::iostreams::mapped_file::mapped_file(const Path & path,mapmode flags,size_type length,stream_offset offset)
```

Передаёт управление open с аргументами path, flags, length, offset. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
433 Вызывает open(path, flags, length, offset)
```

<a id="sym-1677974"></a>

## boost::iostreams::mapped_file::mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 436 · function

```
boost::iostreams::mapped_file::mapped_file(const Path & path,BOOST_IOS::openmode mode,size_type length,stream_offset offset)
```

Передаёт управление open с аргументами path, mode, length, offset. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
439 Вызывает open(path, mode, length, offset)
```

<a id="sym-1677975"></a>

## boost::iostreams::mapped_file::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 442 · function

```
void boost::iostreams::mapped_file::open(const basic_mapped_file_params<Path> & p)
```

Передаёт управление delegate_.open_impl с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 442–443

```
443 Вызывает delegate_.open_impl(p)
```

<a id="sym-1677976"></a>

## boost::iostreams::mapped_file::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 446 · function

```
void boost::iostreams::mapped_file::open(const Path & path,mapmode flags,size_type length,stream_offset offset)
```

AST · строки 446–455

```
450 Объявляет — param_type p(path);
451 Записывает в p.flags значение flags
452 Записывает в p.length значение length
453 Записывает в p.offset значение offset
454 Вызывает open(p)
```

<a id="sym-1677977"></a>

## boost::iostreams::mapped_file::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 458 · function

```
void boost::iostreams::mapped_file::open(const Path & path,BOOST_IOS::openmode mode,size_type length,stream_offset offset)
```

AST · строки 458–467

```
462 Объявляет — param_type p(path);
463 Записывает в p.mode значение mode
464 Записывает в p.length значение length
465 Записывает в p.offset значение offset
466 Вызывает open(p)
```

<a id="sym-1677978"></a>

## boost::iostreams::mapped_file::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 469 · function

```
char * boost::iostreams::mapped_file::data() const
```

AST · строки 469–470

```
470 Возвращает (flags() != readonly) ? const_cast<char*>(delegate_.data()) : 0
```

<a id="sym-1677979"></a>

## boost::iostreams::mapped_file::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 472 · function

```
mapped_file::iterator boost::iostreams::mapped_file::end() const
```

AST · строки 472–473

```
473 Возвращает (flags() != readonly) ? data() + size() : 0
```

<a id="sym-1677980"></a>

## boost::iostreams::mapped_file_sink::mapped_file_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 478 · function

```
boost::iostreams::mapped_file_sink::mapped_file_sink(const basic_mapped_file_params<Path> & p)
```

Передаёт управление open с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 478–479

```
479 Вызывает open(p)
```

<a id="sym-1677981"></a>

## boost::iostreams::mapped_file_sink::mapped_file_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 482 · function

```
boost::iostreams::mapped_file_sink::mapped_file_sink(const Path & path,size_type length,boost::intmax_t offset,mapmode flags)
```

Передаёт управление open с аргументами path, length, offset, flags. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
485 Вызывает open(path, length, offset, flags)
```

<a id="sym-1677982"></a>

## boost::iostreams::mapped_file_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 488 · function

```
void boost::iostreams::mapped_file_sink::open(const basic_mapped_file_params<Path> & p)
```

AST · строки 488–500

```
490 Объявляет — param_type params(p);
491 Если (params.flags)
492   Если (params.flags & mapped_file::readonly)
493     Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("invalid flags"))
494 Иначе
495   Если (params.mode & BOOST_IOS::in)
496     Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("invalid mode"))
497   Обновляет params.mode операцией |= с BOOST_IOS::out
499 Вызывает mapped_file::open(params)
```

<a id="sym-1677983"></a>

## boost::iostreams::mapped_file_sink::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 503 · function

```
void boost::iostreams::mapped_file_sink::open(const Path & path,size_type length,boost::intmax_t offset,mapmode flags)
```

AST · строки 503–512

```
507 Объявляет — param_type p(path);
508 Записывает в p.flags значение flags
509 Записывает в p.length значение length
510 Записывает в p.offset значение offset
511 Вызывает open(p)
```

<a id="sym-1677984"></a>

## boost::iostreams::operations::input_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 521 · function

```
std::pair<char *,char * > boost::iostreams::operations::input_sequence(mapped_file_source & src)
```

AST · строки 521–525

```
523 Возвращает std::make_pair( const_cast<char*>(src.begin()), const_cast<char*>(src.end()) )
```

<a id="sym-1677985"></a>

## boost::iostreams::operations::input_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 533 · function

```
std::pair<char *,char * > boost::iostreams::operations::input_sequence(mapped_file & file)
```

AST · строки 533–536

```
535 Возвращает std::make_pair(file.begin(), file.end())
```

<a id="sym-1677986"></a>

## boost::iostreams::operations::output_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 538 · function

```
std::pair<char *,char * > boost::iostreams::operations::output_sequence(mapped_file & file)
```

AST · строки 538–541

```
540 Возвращает std::make_pair(file.begin(), file.end())
```

<a id="sym-1677987"></a>

## boost::iostreams::operations::output_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 549 · function

```
std::pair<char *,char * > boost::iostreams::operations::output_sequence(mapped_file_sink & sink)
```

AST · строки 549–552

```
551 Возвращает std::make_pair(sink.begin(), sink.end())
```

<a id="sym-1677988"></a>

## boost::iostreams::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 558 · function

```
mapped_file::mapmode boost::iostreams::operator |(mapped_file::mapmode a,mapped_file::mapmode b)
```

AST · строки 558–562

```
560 Возвращает static_cast<mapped_file::mapmode> (static_cast<int>(a) | static_cast<int>(b))
```

<a id="sym-1677989"></a>

## boost::iostreams::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 565 · function

```
mapped_file::mapmode boost::iostreams::operator &(mapped_file::mapmode a,mapped_file::mapmode b)
```

AST · строки 565–569

```
567 Возвращает static_cast<mapped_file::mapmode> (static_cast<int>(a) & static_cast<int>(b))
```

<a id="sym-1677990"></a>

## boost::iostreams::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 572 · function

```
mapped_file::mapmode boost::iostreams::operator ^(mapped_file::mapmode a,mapped_file::mapmode b)
```

AST · строки 572–576

```
574 Возвращает static_cast<mapped_file::mapmode> (static_cast<int>(a) ^ static_cast<int>(b))
```

<a id="sym-1677991"></a>

## boost::iostreams::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 579 · function

```
mapped_file::mapmode boost::iostreams::operator ~(mapped_file::mapmode a)
```

AST · строки 579–582

```
581 Возвращает static_cast<mapped_file::mapmode>(~static_cast<int>(a))
```

<a id="sym-1677992"></a>

## boost::iostreams::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 585 · function

```
mapped_file::mapmode boost::iostreams::operator |=(mapped_file::mapmode & a,mapped_file::mapmode b)
```

AST · строки 585–588

```
587 Возвращает a = a | b
```

<a id="sym-1677993"></a>

## boost::iostreams::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 591 · function

```
mapped_file::mapmode boost::iostreams::operator &=(mapped_file::mapmode & a,mapped_file::mapmode b)
```

AST · строки 591–594

```
593 Возвращает a = a & b
```

<a id="sym-1677994"></a>

## boost::iostreams::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/mapped_file.hpp, строка 597 · function

```
mapped_file::mapmode boost::iostreams::operator ^=(mapped_file::mapmode & a,mapped_file::mapmode b)
```

AST · строки 597–600

```
599 Возвращает a = a ^ b
```

<a id="sym-1677995"></a>

## boost::iostreams::basic_null_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/null.hpp, строка 32 · function

```
std::streamsize boost::iostreams::basic_null_device::read(Ch *,std::streamsize)
```

AST · строки 32–32

```
32 Возвращает -1
```

<a id="sym-1677996"></a>

## boost::iostreams::basic_null_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/null.hpp, строка 33 · function

```
std::streamsize boost::iostreams::basic_null_device::write(const Ch *,std::streamsize n)
```

AST · строки 33–33

```
33 Возвращает n
```

<a id="sym-1677997"></a>

## boost::iostreams::basic_null_device::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/null.hpp, строка 34 · function

```
std::streampos boost::iostreams::basic_null_device::seek(stream_offset,BOOST_IOS::seekdir,BOOST_IOS::openmode=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 34–37

```
37 Возвращает -1
```

<a id="sym-1677998"></a>

## boost::iostreams::basic_null_device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/null.hpp, строка 38 · function

```
void boost::iostreams::basic_null_device::close()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1677999"></a>

## boost::iostreams::basic_null_device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/device/null.hpp, строка 39 · function

```
void boost::iostreams::basic_null_device::close(BOOST_IOS::openmode)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1678000"></a>

## boost::iostreams::aggregate_filter::aggregate_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 54 · function

```
boost::iostreams::aggregate_filter::aggregate_filter()
```

AST · строки 54–54

```
54 Инициализирует — : ptr_(0), state_(0)
54 Пустое тело функции.
```

