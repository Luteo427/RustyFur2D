# Записи 1682001–1683000

[По модулям](README.md) · [Предыдущий том](symbols-1682.md) · [Следующий том](symbols-1684.md)

<a id="sym-1682001"></a>

## boost::detail::lcast::optimized_src_stream::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 128 · function

```
const CharT * boost::detail::lcast::optimized_src_stream::cbegin() const
```

AST · строки 128–130

```
129 Возвращает start
```

<a id="sym-1682002"></a>

## boost::detail::lcast::optimized_src_stream::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 132 · function

```
const CharT * boost::detail::lcast::optimized_src_stream::cend() const
```

AST · строки 132–134

```
133 Возвращает finish
```

<a id="sym-1682003"></a>

## boost::detail::lcast::optimized_src_stream::shl_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 137 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_char(CharT ch)
```

AST · строки 137–141

```
138 Вызывает Traits::assign(buffer[0], ch)
139 Записывает в finish значение start + 1
140 Возвращает true
```

<a id="sym-1682004"></a>

## boost::detail::lcast::optimized_src_stream::shl_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 145 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_char(T ch)
```

AST · строки 145–158

```
146 Операция — static_assert(sizeof(T) <= sizeof(CharT), "boost::lexical_cast does not support narrowing of char types." "Use boost::locale instead" );
149 Ветка препроцессора — #ifndef BOOST_LEXICAL_CAST_ASSUME_C_LOCALE
150   Объявляет — std::locale loc;
151   Объявляет — CharT const w = BOOST_USE_FACET(std::ctype<CharT>, loc).widen(ch);
152   Ветка препроцессора — #else
153     Объявляет — CharT const w = static_cast<CharT>(ch);
155 Вызывает Traits::assign(buffer[0], w)
156 Записывает в finish значение start + 1
157 Возвращает true
```

<a id="sym-1682005"></a>

## boost::detail::lcast::optimized_src_stream::shl_char_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 161 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_char_array(CharT const * str_value)
```

AST · строки 161–165

```
162 Записывает в start значение str_value
163 Записывает в finish значение start + Traits::length(str_value)
164 Возвращает true
```

<a id="sym-1682006"></a>

## boost::detail::lcast::optimized_src_stream::shl_char_array_limited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 167 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_char_array_limited(CharT const * str,std::size_t max_size)
```

AST · строки 167–175

```
168 Записывает в start значение str
169 Записывает в finish значение start
170 Объявляет — const auto zero = Traits::to_char_type(0);
171 Цикл с условием — while (finish < start + max_size && zero != *finish)
172   Операция — ++ finish
174 Возвращает true
```

<a id="sym-1682007"></a>

## boost::detail::lcast::optimized_src_stream::shl_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 178 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_unsigned(const T n)
```

AST · строки 178–183

```
179 Объявляет — CharT* tmp_finish = buffer + CharacterBufferSize;
180 Записывает в start значение lcast_put_unsigned<Traits, T, CharT>(n, tmp_finish).convert()
181 Записывает в finish значение tmp_finish
182 Возвращает true
```

<a id="sym-1682008"></a>

## boost::detail::lcast::optimized_src_stream::shl_signed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 186 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_signed(const T n)
```

AST · строки 186–198

```
187 Объявляет — CharT* tmp_finish = buffer + CharacterBufferSize;
188 Операция — typedef typename boost::make_unsigned<T>::type utype;
189 Объявляет — CharT* tmp_start = lcast_put_unsigned<Traits, utype, CharT>(lcast_to_unsigned(n), tmp_finish).convert();
190 Если (n < 0)
191   Операция — --tmp_start
192   Объявляет — CharT const minus = lcast_char_constants<CharT>::minus;
193   Вызывает Traits::assign(*tmp_start, minus)
195 Записывает в start значение tmp_start
196 Записывает в finish значение tmp_finish
197 Возвращает true
```

<a id="sym-1682009"></a>

## boost::detail::lcast::optimized_src_stream::shl_real_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 200 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_real_type(float val,char * begin)
```

AST · строки 200–206

```
201 Объявляет — const double val_as_double = val;
202 Записывает в finish значение start + boost::core::snprintf(begin, CharacterBufferSize, "%.*g", static_cast<int>(boost::detail::lcast_precision<float>::value), val_as_double)
205 Возвращает finish > start
```

<a id="sym-1682010"></a>

## boost::detail::lcast::optimized_src_stream::shl_real_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 208 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_real_type(double val,char * begin)
```

AST · строки 208–213

```
209 Записывает в finish значение start + boost::core::snprintf(begin, CharacterBufferSize, "%.*g", static_cast<int>(boost::detail::lcast_precision<double>::value), val)
212 Возвращает finish > start
```

<a id="sym-1682011"></a>

## boost::detail::lcast::optimized_src_stream::shl_real_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 216 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_real_type(long double val,char * begin)
```

AST · строки 216–221

```
217 Записывает в finish значение start + boost::core::snprintf(begin, CharacterBufferSize, "%.*Lg", static_cast<int>(boost::detail::lcast_precision<long double>::value), val )
220 Возвращает finish > start
```

<a id="sym-1682012"></a>

## boost::detail::lcast::optimized_src_stream::shl_real_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 223 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_real_type(long double val,char * begin)
```

AST · строки 223–225

```
224 Возвращает shl_real_type(static_cast<double>(val), begin)
```

<a id="sym-1682013"></a>

## boost::detail::lcast::optimized_src_stream::shl_real_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 229 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_real_type(float val,wchar_t * begin)
```

AST · строки 229–237

```
230 Объявляет — const double val_as_double = val;
231 Записывает в finish значение start + boost::core::swprintf( begin, CharacterBufferSize, L"%.*g", static_cast<int>(boost::detail::lcast_precision<float>::value), val_as_double )
236 Возвращает finish > start
```

<a id="sym-1682014"></a>

## boost::detail::lcast::optimized_src_stream::shl_real_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 239 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_real_type(double val,wchar_t * begin)
```

AST · строки 239–246

```
240 Записывает в finish значение start + boost::core::swprintf( begin, CharacterBufferSize, L"%.*g", static_cast<int>(boost::detail::lcast_precision<double>::value), val )
245 Возвращает finish > start
```

<a id="sym-1682015"></a>

## boost::detail::lcast::optimized_src_stream::shl_real_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 248 · function

```
bool boost::detail::lcast::optimized_src_stream::shl_real_type(long double val,wchar_t * begin)
```

AST · строки 248–255

```
249 Записывает в finish значение start + boost::core::swprintf( begin, CharacterBufferSize, L"%.*Lg", static_cast<int>(boost::detail::lcast_precision<long double>::value), val )
254 Возвращает finish > start
```

<a id="sym-1682016"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 269 · function

```
bool boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<std::basic_string<CharT,CharTraits,Alloc>> x)
```

AST · строки 269–273

```
270 Записывает в start значение x.payload.data()
271 Записывает в finish значение start + x.payload.length()
272 Возвращает true
```

<a id="sym-1682017"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 276 · function

```
bool boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<boost::container::basic_string<CharT,CharTraits,Alloc>> x)
```

AST · строки 276–280

```
277 Записывает в start значение x.payload.data()
278 Записывает в finish значение start + x.payload.length()
279 Возвращает true
```

<a id="sym-1682018"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 282 · function

```
bool boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<bool> x)
```

AST · строки 282–287

```
283 Объявляет — CharT const czero = lcast_char_constants<CharT>::zero;
284 Вызывает Traits::assign(buffer[0], Traits::to_char_type(czero + x.payload))
285 Записывает в finish значение start + 1
286 Возвращает true
```

<a id="sym-1682019"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 289 · function

```
bool boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<boost::conversion::detail::buffer_view<CharT>> x)
```

AST · строки 289–293

```
290 Записывает в start значение x.payload.begin
291 Записывает в finish значение x.payload.end
292 Возвращает true
```

<a id="sym-1682020"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 297 · function

```
enable_if_compatible_char_t<C> boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<boost::iterator_range<C * >> x)
```

AST · строки 297–300

```
298 Объявляет — auto buf = boost::conversion::detail::make_buffer_view(x.payload.begin(), x.payload.end());
299 Возвращает stream_in(lcast::exact<decltype(buf)>{buf})
```

<a id="sym-1682021"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 302 · function

```
bool boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<char> x)
```

Возвращает результат shl_char с аргументами x.payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает shl_char(x.payload)
```

<a id="sym-1682022"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 303 · function

```
bool boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<unsigned char> x)
```

AST · строки 303–303

```
303 Возвращает shl_char(static_cast<char>(x.payload))
```

<a id="sym-1682023"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 304 · function

```
bool boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<signed char> x)
```

AST · строки 304–304

```
304 Возвращает shl_char(static_cast<char>(x.payload))
```

<a id="sym-1682024"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 308 · function

```
boost::enable_if_c<boost::detail::is_character<C>::value,bool>::type boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<C> x)
```

Возвращает результат shl_char с аргументами x.payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает shl_char(x.payload)
```

<a id="sym-1682025"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 312 · function

```
enable_if_compatible_char_t<Type> boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<Type * > x)
```

AST · строки 312–312

```
312 Возвращает shl_char_array(reinterpret_cast<CharT const*>(x.payload))
```

<a id="sym-1682026"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 316 · function

```
boost::enable_if_c<boost::is_signed<Type>::value &&!boost::is_enum<Type>::value,bool>::type boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<Type> x)
```

Возвращает результат shl_signed с аргументами x.payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–316

```
316 Возвращает shl_signed(x.payload)
```

<a id="sym-1682027"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 320 · function

```
boost::enable_if_c<boost::is_unsigned<Type>::value &&!boost::is_enum<Type>::value,bool>::type boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<Type> x)
```

Возвращает результат shl_unsigned с аргументами x.payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает shl_unsigned(x.payload)
```

<a id="sym-1682028"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 323 · function

```
decltype(shl_real_type (x.payload,buffer)) boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<Type> x)
```

AST · строки 323–331

```
324 Объявляет — const CharT* inf_nan = detail::get_inf_nan(x.payload, CharT());
325 Если (inf_nan)
326   Записывает в start значение inf_nan
327   Записывает в finish значение start + Traits::length(inf_nan)
328   Возвращает true
330 Возвращает shl_real_type(x.payload, buffer)
```

<a id="sym-1682029"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 335 · function

```
enable_if_compatible_char_t<C> boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<boost::array<C,N>> x)
```

AST · строки 335–337

```
336 Возвращает shl_char_array_limited(reinterpret_cast<const CharT*>(x.payload.data()), N)
```

<a id="sym-1682030"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 341 · function

```
enable_if_compatible_char_t<C> boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<std::array<C,N>> x)
```

AST · строки 341–343

```
342 Возвращает shl_char_array_limited(reinterpret_cast<const CharT*>(x.payload.data()), N)
```

<a id="sym-1682031"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 348 · function

```
enable_if_compatible_char_t<C> boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<std::basic_string_view<C,CharTraits>> x)
```

AST · строки 348–352

```
349 Записывает в start значение reinterpret_cast<const CharT*>(x.payload.data())
350 Записывает в finish значение start + x.payload.size()
351 Возвращает true
```

<a id="sym-1682032"></a>

## boost::detail::lcast::optimized_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 356 · function

```
enable_if_compatible_char_t<C> boost::detail::lcast::optimized_src_stream::stream_in(lcast::exact<boost::basic_string_view<C,CharTraits>> x)
```

AST · строки 356–360

```
357 Записывает в start значение reinterpret_cast<const CharT*>(x.payload.data())
358 Записывает в finish значение start + x.payload.size()
359 Возвращает true
```

<a id="sym-1682033"></a>

## boost::detail::lcast::ios_src_stream::ios_src_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 375 · prototype

```
boost::detail::lcast::ios_src_stream::ios_src_stream(ios_src_stream &&)
```

Явное объявление · строки 375–375

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1682034"></a>

## boost::detail::lcast::ios_src_stream::ios_src_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 376 · prototype

```
boost::detail::lcast::ios_src_stream::ios_src_stream(const ios_src_stream &)
```

Явное объявление · строки 376–376

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1682035"></a>

## boost::detail::lcast::ios_src_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 377 · prototype

```
ios_src_stream & boost::detail::lcast::ios_src_stream::operator =(ios_src_stream &&)
```

Явное объявление · строки 377–377

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1682036"></a>

## boost::detail::lcast::ios_src_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 378 · prototype

```
ios_src_stream & boost::detail::lcast::ios_src_stream::operator =(const ios_src_stream &)
```

Явное объявление · строки 378–378

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1682037"></a>

## boost::detail::lcast::ios_src_stream::ios_src_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 380 · function

```
boost::detail::lcast::ios_src_stream::ios_src_stream()
```

AST · строки 380–380

```
380 Инициализирует — : out_buffer(), out_stream(&out_buffer)
380 Пустое тело функции.
```

<a id="sym-1682038"></a>

## boost::detail::lcast::ios_src_stream::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 382 · function

```
const CharT * boost::detail::lcast::ios_src_stream::cbegin() const
```

AST · строки 382–384

```
383 Возвращает start
```

<a id="sym-1682039"></a>

## boost::detail::lcast::ios_src_stream::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 386 · function

```
const CharT * boost::detail::lcast::ios_src_stream::cend() const
```

AST · строки 386–388

```
387 Возвращает finish
```

<a id="sym-1682040"></a>

## boost::detail::lcast::ios_src_stream::get_rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 390 · function

```
const deduced_out_buffer_t * boost::detail::lcast::ios_src_stream::get_rdbuf() const
```

AST · строки 390–394

```
391 Возвращает static_cast<deduced_out_buffer_t*>( out_stream.rdbuf() )
```

<a id="sym-1682041"></a>

## boost::detail::lcast::ios_src_stream::shl_input_streamable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 397 · function

```
bool boost::detail::lcast::ios_src_stream::shl_input_streamable(InputStreamable & input)
```

AST с фрагментами · строки 397–418

```
398 Ветка препроцессора — #if defined(BOOST_NO_STRINGSTREAM) || defined(BOOST_NO_STD_LOCALE)
401   Операция — static_assert(boost::is_same<char, CharT>::value, "");
404 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
405   Вызывает out_stream.exceptions(std::ios::badbit)
406   Защищённый блок — try
407     Операция — #endif
408     Объявляет — bool const result = !(out_stream << input).fail();
409     Объявляет — const auto* const p = get_rdbuf();
410     Записывает в start значение p->pbase()
411     Записывает в finish значение p->pptr()
412     Возвращает result
413     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
414     Обработчик исключения — catch (const ::std::ios_base::failure& /*f*/)
415       Возвращает false
```

<a id="sym-1682042"></a>

## boost::detail::lcast::ios_src_stream::shl_char_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 421 · function

```
bool boost::detail::lcast::ios_src_stream::shl_char_array(T const * str_value)
```

AST · строки 421–426

```
422 Операция — static_assert(sizeof(T) <= sizeof(CharT), "boost::lexical_cast does not support narrowing of char types." "Use boost::locale instead" );
425 Возвращает shl_input_streamable(str_value)
```

<a id="sym-1682043"></a>

## boost::detail::lcast::ios_src_stream::shl_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 429 · function

```
bool boost::detail::lcast::ios_src_stream::shl_real(T val)
```

AST · строки 429–439

```
430 Объявляет — const CharT* inf_nan = detail::get_inf_nan(val, CharT());
431 Если (inf_nan)
432   Записывает в start значение inf_nan
433   Записывает в finish значение start + Traits::length(inf_nan)
434   Возвращает true
437 Вызывает lcast_set_precision(out_stream, &val)
438 Возвращает shl_input_streamable(val)
```

<a id="sym-1682044"></a>

## boost::detail::lcast::ios_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 444 · function

```
boost::enable_if_c<boost::detail::is_character<Type>::value && sizeof (char)==sizeof (Type),bool>::type boost::detail::lcast::ios_src_stream::stream_in(lcast::exact<const Type * > x)
```

AST · строки 444–444

```
444 Возвращает shl_char_array(reinterpret_cast<char const*>(x.payload))
```

<a id="sym-1682045"></a>

## boost::detail::lcast::ios_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 448 · function

```
boost::enable_if_c<boost::detail::is_character<Type>::value && sizeof (char)!=sizeof (Type),bool>::type boost::detail::lcast::ios_src_stream::stream_in(lcast::exact<const Type * > x)
```

Возвращает результат shl_char_array с аргументами x.payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает shl_char_array(x.payload)
```

<a id="sym-1682046"></a>

## boost::detail::lcast::ios_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 450 · function

```
bool boost::detail::lcast::ios_src_stream::stream_in(lcast::exact<float> x)
```

Возвращает результат shl_real с аргументами x.payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–450

```
450 Возвращает shl_real(x.payload)
```

<a id="sym-1682047"></a>

## boost::detail::lcast::ios_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 451 · function

```
bool boost::detail::lcast::ios_src_stream::stream_in(lcast::exact<double> x)
```

Возвращает результат shl_real с аргументами x.payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает shl_real(x.payload)
```

<a id="sym-1682048"></a>

## boost::detail::lcast::ios_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 452 · function

```
bool boost::detail::lcast::ios_src_stream::stream_in(lcast::exact<long double> x)
```

AST · строки 452–458

```
453 Ветка препроцессора — #ifndef __MINGW32__
454   Возвращает shl_real(x.payload)
455   Ветка препроцессора — #else
456     Возвращает shl_real(static_cast<double>(x.payload))
```

<a id="sym-1682049"></a>

## boost::detail::lcast::ios_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 462 · function

```
boost::enable_if_c<boost::detail::is_character<C>::value,bool>::type boost::detail::lcast::ios_src_stream::stream_in(lcast::exact<iterator_range<C * >> x)
```

AST · строки 462–465

```
463 Объявляет — auto buf = boost::conversion::detail::make_buffer_view(x.payload.begin(), x.payload.end());
464 Возвращает stream_in(lcast::exact<decltype(buf)>{buf})
```

<a id="sym-1682050"></a>

## boost::detail::lcast::ios_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 469 · function

```
boost::enable_if_c<boost::detail::is_character<C>::value,bool>::type boost::detail::lcast::ios_src_stream::stream_in(lcast::exact<iterator_range<const C * >> x)
```

AST · строки 469–472

```
470 Объявляет — auto buf = boost::conversion::detail::make_buffer_view(x.payload.begin(), x.payload.end());
471 Возвращает stream_in(lcast::exact<decltype(buf)>{buf})
```

<a id="sym-1682051"></a>

## boost::detail::lcast::ios_src_stream::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 475 · function

```
bool boost::detail::lcast::ios_src_stream::stream_in(lcast::exact<InStreamable> x)
```

Возвращает результат shl_input_streamable с аргументами x.payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает shl_input_streamable(x.payload)
```

<a id="sym-1682052"></a>

## boost::detail::lcast::to_target_stream::to_target_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 486 · prototype

```
boost::detail::lcast::to_target_stream::to_target_stream(to_target_stream &&)
```

Явное объявление · строки 486–486

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1682053"></a>

## boost::detail::lcast::to_target_stream::to_target_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 487 · prototype

```
boost::detail::lcast::to_target_stream::to_target_stream(const to_target_stream &)
```

Явное объявление · строки 487–487

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1682054"></a>

## boost::detail::lcast::to_target_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 488 · prototype

```
to_target_stream & boost::detail::lcast::to_target_stream::operator =(to_target_stream &&)
```

Явное объявление · строки 488–488

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1682055"></a>

## boost::detail::lcast::to_target_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 489 · prototype

```
to_target_stream & boost::detail::lcast::to_target_stream::operator =(const to_target_stream &)
```

Явное объявление · строки 489–489

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1682056"></a>

## boost::detail::lcast::to_target_stream::to_target_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 491 · function

```
boost::detail::lcast::to_target_stream::to_target_stream(const CharT * begin,const CharT * end)
```

AST · строки 491–494

```
492 Инициализирует — : start(begin) , finish(end)
494 Пустое тело функции.
```

<a id="sym-1682057"></a>

## boost::detail::lcast::to_target_stream::shr_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 501 · function

```
bool boost::detail::lcast::to_target_stream::shr_unsigned(Type & output)
```

AST · строки 501–519

```
502 Если (start == finish)
502   Возвращает false
503 Объявляет — CharT const minus = lcast_char_constants<CharT>::minus;
504 Объявляет — CharT const plus = lcast_char_constants<CharT>::plus;
505 Объявляет — bool const has_minus = Traits::eq(minus, *start);
508 Если (has_minus || Traits::eq(plus, *start))
509   Операция — ++start
512 Объявляет — bool const succeed = lcast_ret_unsigned<Traits, Type, CharT>(output, start, finish).convert();
514 Если (has_minus)
515   Записывает в output значение static_cast<Type>(0u - output)
518 Возвращает succeed
```

<a id="sym-1682058"></a>

## boost::detail::lcast::to_target_stream::shr_signed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 525 · function

```
bool boost::detail::lcast::to_target_stream::shr_signed(Type & output)
```

AST · строки 525–549

```
526 Если (start == finish)
526   Возвращает false
527 Объявляет — CharT const minus = lcast_char_constants<CharT>::minus;
528 Объявляет — CharT const plus = lcast_char_constants<CharT>::plus;
529 Операция — typedef typename make_unsigned<Type>::type utype;
530 Объявляет — utype out_tmp = 0;
531 Объявляет — bool const has_minus = Traits::eq(minus, *start);
534 Если (has_minus || Traits::eq(plus, *start))
535   Операция — ++start
538 Объявляет — bool succeed = lcast_ret_unsigned<Traits, utype, CharT>(out_tmp, start, finish).convert();
539 Если (has_minus)
540   Объявляет — utype const comp_val = (static_cast<utype>(1) << std::numeric_limits<Type>::digits);
541   Записывает в succeed значение succeed && out_tmp<=comp_val
542   Записывает в output значение static_cast<Type>(0u - out_tmp)
543 Иначе
544   Объявляет — utype const comp_val = static_cast<utype>((std::numeric_limits<Type>::max)());
545   Записывает в succeed значение succeed && out_tmp<=comp_val
546   Записывает в output значение static_cast<Type>(out_tmp)
548 Возвращает succeed
```

<a id="sym-1682059"></a>

## boost::detail::lcast::to_target_stream::shr_using_base_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 552 · function

```
bool boost::detail::lcast::to_target_stream::shr_using_base_class(InputStreamable & output)
```

AST с фрагментами · строки 552–596

```
554 Операция — static_assert( !boost::is_pointer<InputStreamable>::value, "boost::lexical_cast can not convert to pointers" );
559 Ветка препроцессора — #if defined(BOOST_NO_STRINGSTREAM) || defined(BOOST_NO_STD_LOCALE)
560   Операция — static_assert(boost::is_same<char, CharT>::value, "boost::lexical_cast can not convert, because your STL library does not " "support such conversions. Try updating it." );
566 Ветка препроцессора — #if defined(BOOST_NO_STRINGSTREAM)
567   Объявляет — std::istrstream stream(start, static_cast<std::istrstream::streamsize>(finish - start));
568   Ветка препроцессора — #else
569     Операция — typedef detail::lcast::buffer_t<CharT, Traits> buffer_t;
570     Объявляет — buffer_t buf;
573     Вызывает buf.setbuf(const_cast<CharT*>(start), static_cast<typename buffer_t::streamsize>(finish - start))
574     Ветка препроцессора — #if defined(BOOST_NO_STD_LOCALE)
575       Объявляет — std::istream stream(&buf);
576       Ветка препроцессора — #else
577         Объявляет — std::basic_istream<CharT, Traits> stream(&buf);
581 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
582   Вызывает stream.exceptions(std::ios::badbit)
583   Защищённый блок — try
584     Операция — #endif
585     Вызывает stream.unsetf(std::ios::skipws)
586     Вызывает lcast_set_precision(stream, static_cast<InputStreamable*>(0))
588     Возвращает (stream >> output) && (stream.get() == Traits::eof())
591     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
592     Обработчик исключения — catch (const ::std::ios_base::failure& /*f*/)
593       Возвращает false
```

<a id="sym-1682060"></a>

## boost::detail::lcast::to_target_stream::shr_xchar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 599 · function

```
bool boost::detail::lcast::to_target_stream::shr_xchar(T & output)
```

AST · строки 599–610

```
600 Операция — static_assert(sizeof(CharT) == sizeof(T), "boost::lexical_cast does not support narrowing of character types." "Use boost::locale instead" );
603 Объявляет — bool const ok = (finish - start == 1);
604 Если (ok)
605   Объявляет — CharT out;
606   Вызывает Traits::assign(out, *start)
607   Записывает в output значение static_cast<T>(out)
609 Возвращает ok
```

<a id="sym-1682061"></a>

## boost::detail::lcast::to_target_stream::shr_std_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 613 · function

```
bool boost::detail::lcast::to_target_stream::shr_std_array(ArrayT & output)
```

AST · строки 613–622

```
614 Объявляет — const std::size_t size = static_cast<std::size_t>(finish - start);
615 Если (size > N - 1)
616   Возвращает false
619 Вызывает std::memcpy(&output[0], start, size * sizeof(CharT))
620 Записывает в output[size] значение Traits::to_char_type(0)
621 Возвращает true
```

<a id="sym-1682062"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 625 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(unsigned short & output)
```

Возвращает результат shr_unsigned с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–625

```
625 Возвращает shr_unsigned(output)
```

<a id="sym-1682063"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 626 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(unsigned int & output)
```

Возвращает результат shr_unsigned с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–626

```
626 Возвращает shr_unsigned(output)
```

<a id="sym-1682064"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 627 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(unsigned long int & output)
```

Возвращает результат shr_unsigned с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–627

```
627 Возвращает shr_unsigned(output)
```

<a id="sym-1682065"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 628 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(short & output)
```

Возвращает результат shr_signed с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–628

```
628 Возвращает shr_signed(output)
```

<a id="sym-1682066"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 629 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(int & output)
```

Возвращает результат shr_signed с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–629

```
629 Возвращает shr_signed(output)
```

<a id="sym-1682067"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 630 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(long int & output)
```

Возвращает результат shr_signed с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–630

```
630 Возвращает shr_signed(output)
```

<a id="sym-1682068"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 632 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(boost::ulong_long_type & output)
```

Возвращает результат shr_unsigned с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–632

```
632 Возвращает shr_unsigned(output)
```

<a id="sym-1682069"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 633 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(boost::long_long_type & output)
```

Возвращает результат shr_signed с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–633

```
633 Возвращает shr_signed(output)
```

<a id="sym-1682070"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 635 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(unsigned __int64 & output)
```

Возвращает результат shr_unsigned с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–635

```
635 Возвращает shr_unsigned(output)
```

<a id="sym-1682071"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 636 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(__int64 & output)
```

Возвращает результат shr_signed с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–636

```
636 Возвращает shr_signed(output)
```

<a id="sym-1682072"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 640 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(boost::uint128_type & output)
```

Возвращает результат shr_unsigned с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–640

```
640 Возвращает shr_unsigned(output)
```

<a id="sym-1682073"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 641 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(boost::int128_type & output)
```

Возвращает результат shr_signed с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–641

```
641 Возвращает shr_signed(output)
```

<a id="sym-1682074"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 644 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(char & output)
```

Возвращает результат shr_xchar с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–644

```
644 Возвращает shr_xchar(output)
```

<a id="sym-1682075"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 645 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(unsigned char & output)
```

Возвращает результат shr_xchar с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–645

```
645 Возвращает shr_xchar(output)
```

<a id="sym-1682076"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 646 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(signed char & output)
```

Возвращает результат shr_xchar с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–646

```
646 Возвращает shr_xchar(output)
```

<a id="sym-1682077"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 648 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(wchar_t & output)
```

Возвращает результат shr_xchar с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–648

```
648 Возвращает shr_xchar(output)
```

<a id="sym-1682078"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 651 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(char16_t & output)
```

Возвращает результат shr_xchar с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–651

```
651 Возвращает shr_xchar(output)
```

<a id="sym-1682079"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 654 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(char32_t & output)
```

Возвращает результат shr_xchar с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–654

```
654 Возвращает shr_xchar(output)
```

<a id="sym-1682080"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 657 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(std::basic_string<CharT,CharTraits,Alloc> & str)
```

AST · строки 657–659

```
658 Вызывает str.assign(start, finish)
658 Возвращает true
```

<a id="sym-1682081"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 662 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(boost::container::basic_string<CharT,CharTraits,Alloc> & str)
```

AST · строки 662–664

```
663 Вызывает str.assign(start, finish)
663 Возвращает true
```

<a id="sym-1682082"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 667 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(std::array<C,N> & output)
```

AST · строки 667–670

```
668 Операция — static_assert(sizeof(C) == sizeof(CharT), "");
669 Возвращает shr_std_array<N>(output)
```

<a id="sym-1682083"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 673 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(boost::array<C,N> & output)
```

AST · строки 673–676

```
674 Операция — static_assert(sizeof(C) == sizeof(CharT), "");
675 Возвращает shr_std_array<N>(output)
```

<a id="sym-1682084"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 678 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(bool & output)
```

AST · строки 678–709

```
679 Записывает в output значение false
681 Если (start == finish)
681   Возвращает false
682 Объявляет — CharT const zero = lcast_char_constants<CharT>::zero;
683 Объявляет — CharT const plus = lcast_char_constants<CharT>::plus;
684 Объявляет — CharT const minus = lcast_char_constants<CharT>::minus;
686 Объявляет — const CharT* const dec_finish = finish - 1;
687 Записывает в output значение Traits::eq(*dec_finish, zero + 1)
688 Если (!output && !Traits::eq(*dec_finish, zero))
689   Возвращает false
692 Если (start == dec_finish)
692   Возвращает true
695 Если (Traits::eq(plus, *start) || (Traits::eq(minus, *start) && !output))
696   Операция — ++ start
700 Цикл с условием — while (start != dec_finish)
701   Если (!Traits::eq(zero, *start))
702     Возвращает false
705   Операция — ++ start
708 Возвращает true
```

<a id="sym-1682085"></a>

## boost::detail::lcast::to_target_stream::float_types_converter_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 714 · function

```
bool boost::detail::lcast::to_target_stream::float_types_converter_internal(T & output)
```

AST · строки 714–738

```
715 Если (parse_inf_nan(start, finish, output))
715   Возвращает true
716 Объявляет — bool const return_value = shr_using_base_class(output);
724 Объявляет — CharT const minus = lcast_char_constants<CharT>::minus;
725 Объявляет — CharT const plus = lcast_char_constants<CharT>::plus;
726 Объявляет — CharT const capital_e = lcast_char_constants<CharT>::capital_e;
727 Объявляет — CharT const lowercase_e = lcast_char_constants<CharT>::lowercase_e;
728 Если ( return_value && ( Traits::eq(*(finish-1), lowercase_e) // 1.0e || Traits::eq(*(finish-1), capital_e) // 1.0E || Traits::eq(*(finish-1), minus) // 1.0e- or 1.0E- || Traits::eq(*(finish-1), plus) // 1.0e+ or 1.0E+ ) )
735   Возвращает false
737 Возвращает return_value
```

<a id="sym-1682086"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 741 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(float & output)
```

Возвращает результат float_types_converter_internal с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–741

```
741 Возвращает float_types_converter_internal(output)
```

<a id="sym-1682087"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 742 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(double & output)
```

Возвращает результат float_types_converter_internal с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–742

```
742 Возвращает float_types_converter_internal(output)
```

<a id="sym-1682088"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 743 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(long double & output)
```

Возвращает результат float_types_converter_internal с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–743

```
743 Возвращает float_types_converter_internal(output)
```

<a id="sym-1682089"></a>

## boost::detail::lcast::to_target_stream::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 748 · function

```
bool boost::detail::lcast::to_target_stream::stream_out(InputStreamable & output)
```

Возвращает результат shr_using_base_class с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–750

```
749 Возвращает shr_using_base_class(output)
```

<a id="sym-1682090"></a>

## boost::detail::ios_numeric_comparer_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_numeric.hpp, строка 39 · function

```
bool boost::detail::ios_numeric_comparer_float(Source x,Source y)
```

AST · строки 39–44

```
40 Возвращает x == y || (boost::core::isnan(x) && boost::core::isnan(y)) || (x < (std::numeric_limits<Target>::min)())
```

<a id="sym-1682091"></a>

## boost::detail::is_out_of_range_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_numeric.hpp, строка 47 · function

```
bool boost::detail::is_out_of_range_for(T value)
```

AST · строки 47–50

```
48 Возвращает value > static_cast<T>((std::numeric_limits<RangeType>::max)()) || value < static_cast<T>((std::numeric_limits<RangeType>::min)())
```

<a id="sym-1682092"></a>

## boost::detail::noexcept_numeric_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_numeric.hpp, строка 57 · function

```
boost::enable_if_c<!boost::is_floating_point<Source>::value &&!boost::is_floating_point<Target>::value,bool>::type boost::detail::noexcept_numeric_convert(Source arg,Target & result)
```

AST · строки 57–65

```
58 Объявляет — const Target target_tmp = static_cast<Target>(arg);
59 Объявляет — const Source arg_restored = static_cast<Source>(target_tmp);
60 Если (arg == arg_restored)
61   Записывает в result значение target_tmp
62   Возвращает true
64 Возвращает false
```

<a id="sym-1682093"></a>

## boost::detail::noexcept_numeric_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_numeric.hpp, строка 71 · function

```
boost::enable_if_c<!boost::is_floating_point<Source>::value && boost::is_floating_point<Target>::value,bool>::type boost::detail::noexcept_numeric_convert(Source arg,Target & result)
```

AST · строки 71–75

```
72 Объявляет — const Target target_tmp = static_cast<Target>(arg);
73 Записывает в result значение target_tmp
74 Возвращает true
```

<a id="sym-1682094"></a>

## boost::detail::noexcept_numeric_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_numeric.hpp, строка 82 · function

```
boost::enable_if_c<boost::is_floating_point<Source>::value && boost::is_floating_point<Target>::value,bool>::type boost::detail::noexcept_numeric_convert(Source arg,Target & result)
```

AST · строки 82–91

```
83 Объявляет — const Target target_tmp = static_cast<Target>(arg);
84 Объявляет — const Source arg_restored = static_cast<Source>(target_tmp);
85 Если (detail::ios_numeric_comparer_float<Source, Target>(arg, arg_restored))
86   Записывает в result значение target_tmp
87   Возвращает true
90 Возвращает false
```

<a id="sym-1682095"></a>

## boost::detail::noexcept_numeric_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_numeric.hpp, строка 97 · function

```
boost::enable_if_c<boost::is_floating_point<Source>::value &&!boost::is_floating_point<Target>::value,bool>::type boost::detail::noexcept_numeric_convert(Source arg,Target & result)
```

AST · строки 97–110

```
98 Если (detail::is_out_of_range_for<Target>(arg))
99   Возвращает false
102 Объявляет — const Target target_tmp = static_cast<Target>(arg);
103 Объявляет — const Source arg_restored = static_cast<Source>(target_tmp);
104 Если (detail::ios_numeric_comparer_float<Source, Target>(arg, arg_restored))
105   Записывает в result значение target_tmp
106   Возвращает true
109 Возвращает false
```

<a id="sym-1682096"></a>

## boost::detail::lexical_cast_dynamic_num_not_ignoring_minus::try_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_numeric.hpp, строка 115 · function

```
bool boost::detail::lexical_cast_dynamic_num_not_ignoring_minus::try_convert(Source arg,Target & result)
```

AST · строки 115–117

```
116 Возвращает boost::detail::noexcept_numeric_convert<Target, Source >(arg, result)
```

<a id="sym-1682097"></a>

## boost::detail::lexical_cast_dynamic_num_ignoring_minus::try_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_numeric.hpp, строка 126 · function

```
bool boost::detail::lexical_cast_dynamic_num_ignoring_minus::try_convert(Source arg,Target & result)
```

AST · строки 126–143

```
127 Операция — typedef typename boost::conditional< boost::is_float<Source>::value, boost::type_identity<Source>, boost::make_unsigned<Source> >::type usource_lazy_t;
132 Операция — typedef typename usource_lazy_t::type usource_t;
134 Если (arg < 0)
135   Объявляет — const bool res = boost::detail::noexcept_numeric_convert<Target, usource_t>( static_cast<usource_t>(0u - static_cast<usource_t>(arg)), result );
138   Записывает в result значение static_cast<Target>(0u - result)
139   Возвращает res
140 Иначе
141   Возвращает boost::detail::noexcept_numeric_convert<Target, usource_t>(arg, result)
```

<a id="sym-1682098"></a>

## boost::detail::dynamic_num_converter_impl::try_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_numeric.hpp, строка 167 · function

```
bool boost::detail::dynamic_num_converter_impl::try_convert(Source arg,Target & result)
```

AST · строки 167–178

```
168 Операция — typedef typename boost::conditional< boost::is_unsigned<Target>::value && (boost::is_signed<Source>::value || boost::is_float<Source>::value) && !(boost::is_same<Source, bool>::value) && !(boost::is_same<Target, bool>::value), lexical_cast_dynamic_num_ignoring_minus, lexical_cast_dynamic_num_not_ignoring_minus >::type caster_type;
177 Возвращает caster_type::try_convert(arg, result)
```

<a id="sym-1682099"></a>

## boost::detail::lc_iequal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 42 · function

```
bool boost::detail::lc_iequal(const CharT * val,const CharT * lcase,const CharT * ucase,unsigned int len)
```

AST · строки 42–48

```
43 Цикл — for( unsigned int i=0; i < len; ++i )
44   Если ( val[i] != lcase[i] && val[i] != ucase[i] )
44     Возвращает false
47 Возвращает true
```

<a id="sym-1682100"></a>

## boost::detail::parse_inf_nan_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 52 · function

```
bool boost::detail::parse_inf_nan_impl(const CharT * begin,const CharT * end,T & value,const CharT * lc_NAN,const CharT * lc_nan,const CharT * lc_INFINITY,const CharT * lc_infinity,const CharT opening_brace,const CharT closing_brace)
```

AST · строки 52–100

```
57 Если (begin == end)
57   Возвращает false
58 Объявляет — const CharT minus = lcast_char_constants<CharT>::minus;
59 Объявляет — const CharT plus = lcast_char_constants<CharT>::plus;
60 Объявляет — const int inifinity_size = 8;
63 Объявляет — bool const has_minus = (*begin == minus);
64 Если (has_minus || *begin == plus)
65   Операция — ++ begin
68 Если (end - begin < 3)
68   Возвращает false
69 Если (lc_iequal(begin, lc_nan, lc_NAN, 3))
70   Обновляет begin операцией += с 3
71   Если (end != begin)
74     Если (end - begin < 2)
74       Возвращает false
75     Операция — -- end
76     Если (*begin != opening_brace || *end != closing_brace)
76       Возвращает false
79   Если ( !has_minus )
79     Записывает в value значение std::numeric_limits<T>::quiet_NaN()
80   Иначе
80     Записывает в value значение boost::core::copysign(std::numeric_limits<T>::quiet_NaN(), static_cast<T>(-1))
81   Возвращает true
82 Иначе
82   Если ( ( /* 'INF' or 'inf' */ end - begin == 3 // 3 == sizeof('inf') - 1 && lc_iequal(begin, lc_infinity, lc_INFINITY, 3) ) || ( /* 'INFINITY' or 'infinity' */ end - begin == inifinity_size && lc_iequal(begin, lc_infinity, lc_INFINITY, inifinity_size) ) )
94     Если ( !has_minus )
94       Записывает в value значение std::numeric_limits<T>::infinity()
95     Иначе
95       Записывает в value значение -std::numeric_limits<T>::infinity()
96     Возвращает true
99 Возвращает false
```

<a id="sym-1682101"></a>

## boost::detail::get_inf_nan_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 103 · function

```
const CharT * boost::detail::get_inf_nan_impl(T value,const CharT * lc_nan,const CharT * lc_minus_nan,const CharT * lc_infinity,const CharT * lc_minus_infinity)
```

AST · строки 103–122

```
109 Если (boost::core::isnan(value))
110   Если (boost::core::signbit(value))
111     Возвращает lc_minus_nan
113   Возвращает lc_nan
114 Иначе
114   Если (boost::core::isinf(value))
115     Если (boost::core::signbit(value))
116       Возвращает lc_minus_infinity
118     Возвращает lc_infinity
121 Возвращает nullptr
```

<a id="sym-1682102"></a>

## boost::detail::parse_inf_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 127 · function

```
bool boost::detail::parse_inf_nan(const wchar_t * begin,const wchar_t * end,T & value)
```

AST · строки 127–132

```
128 Возвращает parse_inf_nan_impl(begin, end, value , L"NAN", L"nan" , L"INFINITY", L"infinity" , L'(', L')')
```

<a id="sym-1682103"></a>

## boost::detail::get_inf_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 135 · function

```
const wchar_t * boost::detail::get_inf_nan(T value,wchar_t)
```

Возвращает результат detail::get_inf_nan_impl с аргументами value, L"nan", L"-nan", L"inf", L"-inf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает detail::get_inf_nan_impl(value, L"nan", L"-nan", L"inf", L"-inf")
```

<a id="sym-1682104"></a>

## boost::detail::parse_inf_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 142 · function

```
bool boost::detail::parse_inf_nan(const char16_t * begin,const char16_t * end,T & value)
```

AST · строки 142–147

```
143 Возвращает parse_inf_nan_impl(begin, end, value , u"NAN", u"nan" , u"INFINITY", u"infinity" , u'(', u')')
```

<a id="sym-1682105"></a>

## boost::detail::get_inf_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 150 · function

```
const char16_t * boost::detail::get_inf_nan(T value,char16_t)
```

Возвращает результат detail::get_inf_nan_impl с аргументами value, u"nan", u"-nan", u"inf", u"-inf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–152

```
151 Возвращает detail::get_inf_nan_impl(value, u"nan", u"-nan", u"inf", u"-inf")
```

<a id="sym-1682106"></a>

## boost::detail::parse_inf_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 156 · function

```
bool boost::detail::parse_inf_nan(const char32_t * begin,const char32_t * end,T & value)
```

AST · строки 156–161

```
157 Возвращает parse_inf_nan_impl(begin, end, value , U"NAN", U"nan" , U"INFINITY", U"infinity" , U'(', U')')
```

<a id="sym-1682107"></a>

## boost::detail::get_inf_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 164 · function

```
const char32_t * boost::detail::get_inf_nan(T value,char32_t)
```

Возвращает результат detail::get_inf_nan_impl с аргументами value, U"nan", U"-nan", U"inf", U"-inf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–166

```
165 Возвращает detail::get_inf_nan_impl(value, U"nan", U"-nan", U"inf", U"-inf")
```

<a id="sym-1682108"></a>

## boost::detail::parse_inf_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 170 · function

```
bool boost::detail::parse_inf_nan(const CharT * begin,const CharT * end,T & value)
```

AST · строки 170–175

```
171 Возвращает parse_inf_nan_impl(begin, end, value , "NAN", "nan" , "INFINITY", "infinity" , '(', ')')
```

<a id="sym-1682109"></a>

## boost::detail::get_inf_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/inf_nan.hpp, строка 178 · function

```
const char * boost::detail::get_inf_nan(T value,char)
```

Возвращает результат detail::get_inf_nan_impl с аргументами value, "nan", "-nan", "inf", "-inf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает detail::get_inf_nan_impl(value, "nan", "-nan", "inf", "-inf")
```

<a id="sym-1682110"></a>

## boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_char_constants.hpp, строка 34 · prototype

```
boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT(Char,zero=static_cast<Char> ('0'))
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
We check in tests assumption that static casted character is
equal to correctly written C++ literal: U'0' == static_cast<char32_t>('0')
```

<a id="sym-1682111"></a>

## boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_char_constants.hpp, строка 35 · prototype

```
boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT(Char,minus=static_cast<Char> ('-'))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682112"></a>

## boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_char_constants.hpp, строка 36 · prototype

```
boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT(Char,plus=static_cast<Char> ('+'))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682113"></a>

## boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_char_constants.hpp, строка 37 · prototype

```
boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT(Char,lowercase_e=static_cast<Char> ('e'))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682114"></a>

## boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_char_constants.hpp, строка 38 · prototype

```
boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT(Char,capital_e=static_cast<Char> ('E'))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682115"></a>

## boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_char_constants.hpp, строка 39 · prototype

```
boost::detail::lcast_char_constants::BOOST_STATIC_CONSTANT(Char,c_decimal_separator=static_cast<Char> ('.'))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682116"></a>

## boost::detail::lcast_to_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_unsigned_converters.hpp, строка 63 · function

```
boost::make_unsigned<T>::type boost::detail::lcast_to_unsigned(const T value)
```

AST · строки 63–68

```
64 Операция — typedef typename boost::make_unsigned<T>::type result_type;
65 Возвращает value < 0 ? static_cast<result_type>(0u - static_cast<result_type>(value)) : static_cast<result_type>(value)
```

<a id="sym-1682117"></a>

## boost::detail::lcast_put_unsigned::lcast_put_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_unsigned_converters.hpp, строка 86 · function

```
boost::detail::lcast_put_unsigned::lcast_put_unsigned(const T n_param,CharT * finish)
```

AST · строки 86–93

```
87 Инициализирует — : m_value(n_param), m_finish(finish) , m_czero(lcast_char_constants<CharT>::zero), m_zero(Traits::to_int_type(m_czero))
90 Ветка препроцессора — #ifndef BOOST_NO_LIMITS_COMPILE_TIME_CONSTANTS
91   Операция — static_assert(!std::numeric_limits<T>::is_signed, "");
```

<a id="sym-1682118"></a>

## boost::detail::lcast_put_unsigned::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_unsigned_converters.hpp, строка 95 · function

```
CharT * boost::detail::lcast_put_unsigned::convert()
```

AST · строки 95–140

```
96 Ветка препроцессора — #ifndef BOOST_LEXICAL_CAST_ASSUME_C_LOCALE
97   Объявляет — std::locale loc;
98   Если (loc == std::locale::classic())
99     Возвращает main_convert_loop()
102   Операция — typedef std::numpunct<CharT> numpunct;
103   Объявляет — numpunct const& np = BOOST_USE_FACET(numpunct, loc);
104   Объявляет — std::string const grouping = np.grouping();
105   Объявляет — std::string::size_type const grouping_size = grouping.size();
107   Если (!grouping_size || grouping[0] <= 0)
108     Возвращает main_convert_loop()
111   Ветка препроцессора — #ifndef BOOST_NO_LIMITS_COMPILE_TIME_CONSTANTS
113     Операция — static_assert(std::numeric_limits<T>::digits10 < CHAR_MAX, "");
115   Объявляет — CharT const thousands_sep = np.thousands_sep();
116   Объявляет — std::string::size_type group = 0;
117   Объявляет — char last_grp_size = grouping[0];
118   Объявляет — char left = last_grp_size;
120   Тело цикла — do
121     Если (left == 0)
122       Операция — ++group
123       Если (group < grouping_size)
124         Объявляет — char const grp_size = grouping[group];
125         Записывает в last_grp_size значение (grp_size <= 0 ? static_cast<char>(CHAR_MAX) : grp_size)
128       Записывает в left значение last_grp_size
129       Операция — --m_finish
130       Вызывает Traits::assign(*m_finish, thousands_sep)
133     Операция — --left
120   Условие продолжения — (main_convert_iteration())
136   Возвращает m_finish
137   Ветка препроцессора — #else
138     Возвращает main_convert_loop()
```

<a id="sym-1682119"></a>

## boost::detail::lcast_put_unsigned::main_convert_iteration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_unsigned_converters.hpp, строка 143 · function

```
bool boost::detail::lcast_put_unsigned::main_convert_iteration()
```

AST · строки 143–149

```
144 Операция — --m_finish
145 Объявляет — int_type const digit = static_cast<int_type>(m_value % 10U);
146 Вызывает Traits::assign(*m_finish, Traits::to_char_type(m_zero + digit))
147 Обновляет m_value операцией /= с 10
148 Возвращает !!m_value
```

<a id="sym-1682120"></a>

## boost::detail::lcast_put_unsigned::main_convert_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_unsigned_converters.hpp, строка 151 · function

```
CharT * boost::detail::lcast_put_unsigned::main_convert_loop()
```

AST · строки 151–154

```
152 Цикл с условием — while (main_convert_iteration())
152   Операция — ;
153 Возвращает m_finish
```

<a id="sym-1682121"></a>

## boost::detail::lcast_ret_unsigned::lcast_ret_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_unsigned_converters.hpp, строка 169 · function

```
boost::detail::lcast_ret_unsigned::lcast_ret_unsigned(T & value,const CharT * const begin,const CharT * end)
```

AST · строки 169–184

```
170 Инициализирует — : m_multiplier_overflowed(false), m_multiplier(1), m_value(value), m_begin(begin), m_end(end)
172 Ветка препроцессора — #ifndef BOOST_NO_LIMITS_COMPILE_TIME_CONSTANTS
173   Операция — static_assert(!std::numeric_limits<T>::is_signed, "");
180   Операция — static_assert(std::numeric_limits<T>::is_specialized, "std::numeric_limits are not specialized for integral type passed to boost::lexical_cast" );
```

<a id="sym-1682122"></a>

## boost::detail::lcast_ret_unsigned::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_unsigned_converters.hpp, строка 186 · function

```
bool boost::detail::lcast_ret_unsigned::convert()
```

AST · строки 186–252

```
187 Объявляет — CharT const czero = lcast_char_constants<CharT>::zero;
188 Операция — --m_end
189 Записывает в m_value значение static_cast<T>(0)
191 Если (m_begin > m_end || *m_end < czero || *m_end >= czero + 10)
192   Возвращает false
193 Записывает в m_value значение static_cast<T>(*m_end - czero)
194 Операция — --m_end
196 Ветка препроцессора — #ifdef BOOST_LEXICAL_CAST_ASSUME_C_LOCALE
197   Возвращает main_convert_loop()
198   Ветка препроцессора — #else
199     Объявляет — std::locale loc;
200     Если (loc == std::locale::classic())
201       Возвращает main_convert_loop()
204     Операция — typedef std::numpunct<CharT> numpunct;
205     Объявляет — numpunct const& np = BOOST_USE_FACET(numpunct, loc);
206     Объявляет — std::string const& grouping = np.grouping();
207     Объявляет — std::string::size_type const grouping_size = grouping.size();
212     Если (!grouping_size || grouping[0] <= 0)
213       Возвращает main_convert_loop()
216     Объявляет — unsigned char current_grouping = 0;
217     Объявляет — CharT const thousands_sep = np.thousands_sep();
218     Объявляет — char remained = static_cast<char>(grouping[current_grouping] - 1);
220     Цикл — for (;m_end >= m_begin; --m_end)
222       Если (remained)
223         Если (!main_convert_iteration())
224           Возвращает false
226         Операция — --remained
227       Иначе
228         Если ( !Traits::eq(*m_end, thousands_sep) )
241           Возвращает main_convert_loop()
242         Иначе
243           Если (m_begin == m_end)
243             Возвращает false
244           Если (current_grouping < grouping_size - 1)
244             Операция — ++current_grouping
245           Записывает в remained значение grouping[current_grouping]
250     Возвращает true
```

<a id="sym-1682123"></a>

## boost::detail::lcast_ret_unsigned::main_convert_iteration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_unsigned_converters.hpp, строка 260 · function

```
bool boost::detail::lcast_ret_unsigned::main_convert_iteration()
```

AST · строки 260–283

```
261 Объявляет — CharT const czero = lcast_char_constants<CharT>::zero;
262 Объявляет — T const maxv = (std::numeric_limits<T>::max)();
264 Записывает в m_multiplier_overflowed значение m_multiplier_overflowed || (maxv/10 < m_multiplier)
265 Записывает в m_multiplier значение static_cast<T>(m_multiplier * 10)
267 Объявляет — T const dig_value = static_cast<T>(*m_end - czero);
268 Объявляет — T const new_sub_value = static_cast<T>(m_multiplier * dig_value);
272 Если (*m_end < czero || *m_end >= czero + 10 // checking for correct digit || (dig_value && ( // checking for overflow of ... m_multiplier_overflowed // ... multiplier || static_cast<T>(maxv / dig_value) < m_multiplier // ... subvalue || static_cast<T>(maxv - new_sub_value) < m_value // ... whole expression )) )
278   Возвращает false
280 Записывает в m_value значение static_cast<T>(m_value + new_sub_value)
282 Возвращает true
```

<a id="sym-1682124"></a>

## boost::detail::lcast_ret_unsigned::main_convert_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/lcast_unsigned_converters.hpp, строка 285 · function

```
bool boost::detail::lcast_ret_unsigned::main_convert_loop()
```

AST · строки 285–293

```
286 Цикл — for ( ; m_end >= m_begin; --m_end)
287   Если (!main_convert_iteration())
288     Возвращает false
292 Возвращает true
```

<a id="sym-1682125"></a>

## boost::conversion::detail::try_lexical_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/try_lexical_convert.hpp, строка 50 · function

```
bool boost::conversion::detail::try_lexical_convert(const Source & arg,Target & result)
```

AST · строки 50–68

```
52 Операция — static_assert( !boost::is_volatile<Source>::value, "Boost.LexicalCast does not support volatile input");
56 Операция — typedef typename boost::detail::array_to_pointer_decay<Source>::type src;
58 Операция — typedef boost::detail::is_arithmetic_and_not_xchars<Target, src > shall_we_copy_with_dynamic_check_t;
61 Операция — typedef typename boost::conditional< shall_we_copy_with_dynamic_check_t::value, boost::detail::dynamic_num_converter_impl<Target, src >, boost::detail::lexical_converter_impl<Target, src > >::type caster_type;
67 Возвращает caster_type::try_convert(arg, result)
```

<a id="sym-1682126"></a>

## boost::conversion::detail::try_lexical_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/try_lexical_convert.hpp, строка 71 · function

```
bool boost::conversion::detail::try_lexical_convert(const CharacterT * chars,std::size_t count,Target & result)
```

AST · строки 71–81

```
73 Операция — static_assert( boost::detail::is_character<CharacterT>::value, "This overload of try_lexical_convert is meant to be used only with arrays of characters." );
77 Возвращает ::boost::conversion::detail::try_lexical_convert( ::boost::conversion::detail::make_buffer_view(chars, chars + count), result )
```

<a id="sym-1682127"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 42 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_specialized=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682128"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 44 · function

```
BOOST_LLT min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 44–44

```
44 Возвращает 0x8000000000000000i64
```

<a id="sym-1682129"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 45 · function

```
BOOST_LLT max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 45–45

```
45 Возвращает 0x7FFFFFFFFFFFFFFFi64
```

<a id="sym-1682130"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 47 · function

```
BOOST_LLT min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 47–47

```
47 Возвращает LLONG_MIN
```

<a id="sym-1682131"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 48 · function

```
BOOST_LLT max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 48–48

```
48 Возвращает LLONG_MAX
```

<a id="sym-1682132"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 50 · function

```
BOOST_LLT min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 50–50

```
50 Возвращает LONGLONG_MIN
```

<a id="sym-1682133"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 51 · function

```
BOOST_LLT max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 51–51

```
51 Возвращает LONGLONG_MAX
```

<a id="sym-1682134"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 53 · function

```
BOOST_LLT min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 53–53

```
53 Возвращает 1LL << (sizeof(BOOST_LLT) * CHAR_BIT - 1)
```

<a id="sym-1682135"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 54 · function

```
BOOST_LLT max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 54–54

```
54 Возвращает ~(min)()
```

<a id="sym-1682136"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 56 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,digits=sizeof (BOOST_LLT)* CHAR_BIT-1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682137"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 57 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,digits10=(CHAR_BIT * sizeof (BOOST_LLT)-1)* 301L/1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682138"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 58 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_signed=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682139"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 59 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_integer=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682140"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 60 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_exact=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682141"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 61 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,radix=2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682142"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 62 · function

```
BOOST_LLT std::numeric_limits::epsilon()
```

Границы Ctags · строки 62–62

```
62 Возвращает 0
```

<a id="sym-1682143"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 63 · function

```
BOOST_LLT std::numeric_limits::round_error()
```

Границы Ctags · строки 63–63

```
63 Возвращает 0
```

<a id="sym-1682144"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 65 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,min_exponent=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682145"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 66 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,min_exponent10=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682146"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 67 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,max_exponent=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682147"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 68 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,max_exponent10=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682148"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 70 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_infinity=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682149"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 71 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_quiet_NaN=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682150"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 72 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_signaling_NaN=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682151"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 73 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_denorm=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682152"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 74 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_denorm_loss=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682153"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 75 · function

```
BOOST_LLT std::numeric_limits::infinity()
```

Границы Ctags · строки 75–75

```
75 Возвращает 0
```

<a id="sym-1682154"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 76 · function

```
BOOST_LLT std::numeric_limits::quiet_NaN()
```

Границы Ctags · строки 76–76

```
76 Возвращает 0
```

<a id="sym-1682155"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 77 · function

```
BOOST_LLT std::numeric_limits::signaling_NaN()
```

Границы Ctags · строки 77–77

```
77 Возвращает 0
```

<a id="sym-1682156"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 78 · function

```
BOOST_LLT std::numeric_limits::denorm_min()
```

Границы Ctags · строки 78–78

```
78 Возвращает 0
```

<a id="sym-1682157"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 80 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_iec559=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682158"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 81 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_bounded=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682159"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 82 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_modulo=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682160"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 84 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,traps=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682161"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 85 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,tinyness_before=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682162"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 86 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(float_round_style,round_style=round_toward_zero)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682163"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 95 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_specialized=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682164"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 97 · function

```
BOOST_ULLT min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 97–97

```
97 Возвращает 0ui64
```

<a id="sym-1682165"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 98 · function

```
BOOST_ULLT max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 98–98

```
98 Возвращает 0xFFFFFFFFFFFFFFFFui64
```

<a id="sym-1682166"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 100 · function

```
BOOST_ULLT min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 100–100

```
100 Возвращает ULLONG_MIN
```

<a id="sym-1682167"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 101 · function

```
BOOST_ULLT max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 101–101

```
101 Возвращает ULLONG_MAX
```

<a id="sym-1682168"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 103 · function

```
BOOST_ULLT min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 103–103

```
103 Возвращает ULONGLONG_MIN
```

<a id="sym-1682169"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 104 · function

```
BOOST_ULLT max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 104–104

```
104 Возвращает ULONGLONG_MAX
```

<a id="sym-1682170"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 106 · function

```
BOOST_ULLT min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 106–106

```
106 Возвращает 0uLL
```

<a id="sym-1682171"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 107 · function

```
BOOST_ULLT max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 107–107

```
107 Возвращает ~0uLL
```

<a id="sym-1682172"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 109 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,digits=sizeof (BOOST_LLT)* CHAR_BIT)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682173"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 110 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,digits10=(CHAR_BIT * sizeof (BOOST_LLT))* 301L/1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682174"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 111 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_signed=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682175"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 112 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_integer=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682176"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 113 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_exact=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682177"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 114 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,radix=2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682178"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 115 · function

```
BOOST_ULLT std::numeric_limits::epsilon()
```

Границы Ctags · строки 115–115

```
115 Возвращает 0
```

<a id="sym-1682179"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 116 · function

```
BOOST_ULLT std::numeric_limits::round_error()
```

Границы Ctags · строки 116–116

```
116 Возвращает 0
```

<a id="sym-1682180"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 118 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,min_exponent=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682181"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 119 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,min_exponent10=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682182"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 120 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,max_exponent=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682183"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 121 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(int,max_exponent10=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682184"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 123 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_infinity=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682185"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 124 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_quiet_NaN=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682186"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 125 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_signaling_NaN=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682187"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 126 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_denorm=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682188"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 127 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,has_denorm_loss=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682189"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 128 · function

```
BOOST_ULLT std::numeric_limits::infinity()
```

Границы Ctags · строки 128–128

```
128 Возвращает 0
```

<a id="sym-1682190"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 129 · function

```
BOOST_ULLT std::numeric_limits::quiet_NaN()
```

Границы Ctags · строки 129–129

```
129 Возвращает 0
```

<a id="sym-1682191"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 130 · function

```
BOOST_ULLT std::numeric_limits::signaling_NaN()
```

Границы Ctags · строки 130–130

```
130 Возвращает 0
```

<a id="sym-1682192"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 131 · function

```
BOOST_ULLT std::numeric_limits::denorm_min()
```

Границы Ctags · строки 131–131

```
131 Возвращает 0
```

<a id="sym-1682193"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 133 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_iec559=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682194"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 134 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_bounded=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682195"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 135 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,is_modulo=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682196"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 137 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,traps=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682197"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 138 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(bool,tinyness_before=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682198"></a>

## std::numeric_limits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/limits.hpp, строка 139 · prototype

```
std::numeric_limits::BOOST_STATIC_CONSTANT(float_round_style,round_style=round_toward_zero)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1682199"></a>

## boost::local_function::aux::member_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/local_function/aux_/member.hpp, строка 41 · function

```
T * boost::local_function::aux::member_addr(T & data)
```

Применяет унарный оператор & к data и возвращает результат.

AST · строки 41–41

```
41 Возвращает &data
```

<a id="sym-1682200"></a>

## boost::local_function::aux::member_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/local_function/aux_/member.hpp, строка 42 · function

```
T * boost::local_function::aux::member_addr(T * data)
```

AST · строки 42–42

```
42 Возвращает data
```

<a id="sym-1682201"></a>

## boost::local_function::aux::member_deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/local_function/aux_/member.hpp, строка 45 · function

```
T & boost::local_function::aux::member_deref(T & data)
```

Границы Ctags · строки 45–45

```
45 Возвращает data
```

<a id="sym-1682202"></a>

## boost::local_function::aux::member_deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/local_function/aux_/member.hpp, строка 46 · function

```
T & boost::local_function::aux::member_deref(T * data)
```

Границы Ctags · строки 46–46

```
46 Возвращает *data
```

<a id="sym-1682203"></a>

## boost::local_function::aux::no_unused_nobind_warning_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/local_function/aux_/nobind.hpp, строка 25 · prototype

```
void boost::local_function::aux::no_unused_nobind_warning_(nobind_t * ptr=& nobind)
```

Комментарий исходника

```
NOTE: Used only to get rid of unused static variable `nobind` (this function
is never actually called so it does not need to be defined).
```

<a id="sym-1682204"></a>

## boost::locale::boundary::boundary_point::boundary_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 50 · function

```
boost::locale::boundary::boundary_point::boundary_point()
```

AST · строки 50–50

```
50 Инициализирует — : rule_(0)
50 Пустое тело функции.
```

<a id="sym-1682205"></a>

## boost::locale::boundary::boundary_point::boundary_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 53 · function

```
boost::locale::boundary::boundary_point::boundary_point(iterator_type p,rule_type r)
```

AST · строки 53–53

```
53 Инициализирует — : iterator_(p), rule_(r)
53 Пустое тело функции.
```

<a id="sym-1682206"></a>

## boost::locale::boundary::boundary_point::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 56 · function

```
void boost::locale::boundary::boundary_point::iterator(iterator_type i)
```

Выполняет присваивание iterator_ из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в iterator_ значение i
```

<a id="sym-1682207"></a>

## boost::locale::boundary::boundary_point::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 58 · function

```
iterator_type boost::locale::boundary::boundary_point::iterator() const
```

AST · строки 58–58

```
58 Возвращает iterator_
```

<a id="sym-1682208"></a>

## boost::locale::boundary::boundary_point::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 61 · function

```
void boost::locale::boundary::boundary_point::rule(rule_type r)
```

Выполняет присваивание rule_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в rule_ значение r
```

<a id="sym-1682209"></a>

## boost::locale::boundary::boundary_point::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 63 · function

```
rule_type boost::locale::boundary::boundary_point::rule() const
```

AST · строки 63–63

```
63 Возвращает rule_
```

<a id="sym-1682210"></a>

## boost::locale::boundary::boundary_point::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 66 · function

```
bool boost::locale::boundary::boundary_point::operator ==(const boundary_point & other) const
```

AST · строки 66–69

```
68 Возвращает iterator_ == other.iterator_ && rule_ = other.rule_
```

<a id="sym-1682211"></a>

## boost::locale::boundary::boundary_point::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 71 · function

```
bool boost::locale::boundary::boundary_point::operator !=(const boundary_point & other) const
```

AST · строки 71–71

```
71 Возвращает !(*this == other)
```

<a id="sym-1682212"></a>

## boost::locale::boundary::boundary_point::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 74 · function

```
bool boost::locale::boundary::boundary_point::operator ==(const iterator_type & other) const
```

Результат определяет оператор == для левого операнда iterator_ и правого операнда other.

AST · строки 74–74

```
74 Возвращает iterator_ == other
```

<a id="sym-1682213"></a>

## boost::locale::boundary::boundary_point::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 76 · function

```
bool boost::locale::boundary::boundary_point::operator !=(const iterator_type & other) const
```

Результат определяет оператор != для левого операнда iterator_ и правого операнда other.

AST · строки 76–76

```
76 Возвращает iterator_ != other
```

<a id="sym-1682214"></a>

## boost::locale::boundary::boundary_point::operator iterator_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 79 · function

```
boost::locale::boundary::boundary_point::operator iterator_type() const
```

Границы Ctags · строки 79–79

```
79 Возвращает iterator_
```

<a id="sym-1682215"></a>

## boost::locale::boundary::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 88 · function

```
bool boost::locale::boundary::operator ==(const BaseIterator & l,const boundary_point<BaseIterator> & r)
```

Результат определяет оператор == для левого операнда r и правого операнда l.

AST · строки 88–91

```
90 Возвращает r == l
```

<a id="sym-1682216"></a>

## boost::locale::boundary::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/boundary_point.hpp, строка 94 · function

```
bool boost::locale::boundary::operator !=(const BaseIterator & l,const boundary_point<BaseIterator> & r)
```

Результат определяет оператор != для левого операнда r и правого операнда l.

AST · строки 94–97

```
96 Возвращает r != l
```

<a id="sym-1682217"></a>

## boost::locale::boundary::break_info::break_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/facets.hpp, строка 33 · function

```
boost::locale::boundary::break_info::break_info()
```

AST · строки 33–33

```
33 Инициализирует — : offset(0), rule(0)
33 Пустое тело функции.
```

<a id="sym-1682218"></a>

## boost::locale::boundary::break_info::break_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/facets.hpp, строка 37 · function

```
boost::locale::boundary::break_info::break_info(size_t v)
```

AST · строки 37–37

```
37 Инициализирует — : offset(v), rule(0)
37 Пустое тело функции.
```

<a id="sym-1682219"></a>

## boost::locale::boundary::break_info::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/facets.hpp, строка 47 · function

```
bool boost::locale::boundary::break_info::operator <(const break_info & other) const
```

Результат определяет оператор < для левого операнда offset и правого операнда other.offset.

AST · строки 47–47

```
47 Возвращает offset < other.offset
```

<a id="sym-1682220"></a>

## boost::locale::boundary::boundary_indexing::BOOST_LOCALE_ASSERT_IS_SUPPORTED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/facets.hpp, строка 60 · prototype

```
boost::locale::boundary::boundary_indexing::BOOST_LOCALE_ASSERT_IS_SUPPORTED(Char)
```

[Одноимённые определения макроса](macros.md#macro-101)

<a id="sym-1682221"></a>

## boost::locale::boundary::boundary_indexing::boundary_indexing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/facets.hpp, строка 64 · function

```
boost::locale::boundary::boundary_indexing::boundary_indexing(size_t refs=0)
```

AST · строки 64–64

```
64 Инициализирует — : std::locale::facet(refs)
64 Пустое тело функции.
```

<a id="sym-1682222"></a>

## boost::locale::boundary::boundary_indexing::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/facets.hpp, строка 71 · prototype

```
index_type boost::locale::boundary::boundary_indexing::map(boundary_type t,const Char * begin,const Char * end) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682223"></a>

## boost::locale::boundary::detail::get_boundary_indexing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 44 · function

```
const boundary_indexing<Char> & boost::locale::boundary::detail::get_boundary_indexing(const std::locale & l)
```

Границы Ctags · строки 44–50

```
46 Операция — using facet_type = boundary_indexing<Char>;
47 Если (!std::has_facet<facet_type>(l))
48   Выбрасывает исключение — throw std::runtime_error("Locale was generated without segmentation support!");
49 Возвращает std::use_facet<facet_type>(l)
```

<a id="sym-1682224"></a>

## boost::locale::boundary::detail::mapping_traits::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 56 · function

```
index_type boost::locale::boundary::detail::mapping_traits::map(boundary_type t,IteratorType b,IteratorType e,const std::locale & l)
```

AST · строки 56–60

```
58 Объявляет — std::basic_string<char_type> str(b, e);
59 Возвращает get_boundary_indexing<char_type>(l).map(t, str.c_str(), str.c_str() + str.size())
```

<a id="sym-1682225"></a>

## boost::locale::boundary::detail::mapping_traits::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 77 · function

```
index_type boost::locale::boundary::detail::mapping_traits::map(boundary_type t,IteratorType b,IteratorType e,const std::locale & l)
```

AST · строки 77–97

```
79 Объявляет — index_type result;
86 Если (linear_iterator_traits<char_type, IteratorType>::is_linear && b != e)
87   Объявляет — const char_type* begin = &*b;
88   Объявляет — const char_type* end = begin + (e - b);
89   Объявляет — index_type tmp = get_boundary_indexing<char_type>(l).map(t, begin, end);
90   Вызывает result.swap(tmp)
91 Иначе
92   Объявляет — std::basic_string<char_type> str(b, e);
93   Объявляет — index_type tmp = get_boundary_indexing<char_type>(l).map(t, str.c_str(), str.c_str() + str.size());
94   Вызывает result.swap(tmp)
96 Возвращает result
```

<a id="sym-1682226"></a>

## boost::locale::boundary::detail::mapping::mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 106 · function

```
boost::locale::boundary::detail::mapping::mapping(boundary_type type,base_iterator begin,base_iterator end,const std::locale & loc)
```

AST · строки 106–111

```
106 Инициализирует — : index_(new index_type()), begin_(begin), end_(end)
109 Объявляет — index_type idx = detail::mapping_traits<base_iterator>::map(type, begin, end, loc);
110 Вызывает index_->swap(idx)
```

<a id="sym-1682227"></a>

## boost::locale::boundary::detail::mapping::mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 113 · function

```
boost::locale::boundary::detail::mapping::mapping()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1682228"></a>

## boost::locale::boundary::detail::mapping::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 115 · function

```
const index_type & boost::locale::boundary::detail::mapping::index() const
```

Границы Ctags · строки 115–115

```
115 Возвращает *index_
```

<a id="sym-1682229"></a>

## boost::locale::boundary::detail::mapping::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 117 · function

```
base_iterator boost::locale::boundary::detail::mapping::begin() const
```

AST · строки 117–117

```
117 Возвращает begin_
```

<a id="sym-1682230"></a>

## boost::locale::boundary::detail::mapping::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 119 · function

```
base_iterator boost::locale::boundary::detail::mapping::end() const
```

AST · строки 119–119

```
119 Возвращает end_
```

<a id="sym-1682231"></a>

## boost::locale::boundary::detail::segment_index_iterator::segment_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 136 · function

```
boost::locale::boundary::detail::segment_index_iterator::segment_index_iterator()
```

AST · строки 136–136

```
136 Инициализирует — : current_(0, 0), map_(nullptr), mask_(0), full_select_(false)
136 Пустое тело функции.
```

<a id="sym-1682232"></a>

## boost::locale::boundary::detail::segment_index_iterator::segment_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 138 · function

```
boost::locale::boundary::detail::segment_index_iterator::segment_index_iterator(base_iterator p,const mapping_type * map,rule_type mask,bool full_select)
```

AST · строки 138–142

```
138 Инициализирует — : map_(map), mask_(mask), full_select_(full_select)
141 Вызывает set(p)
```

<a id="sym-1682233"></a>

## boost::locale::boundary::detail::segment_index_iterator::segment_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 143 · function

```
boost::locale::boundary::detail::segment_index_iterator::segment_index_iterator(bool is_begin,const mapping_type * map,rule_type mask,bool full_select)
```

AST · строки 143–150

```
143 Инициализирует — : map_(map), mask_(mask), full_select_(full_select)
146 Если (is_begin)
147   Вызывает set_begin()
148 Иначе
149   Вызывает set_end()
```

<a id="sym-1682234"></a>

## boost::locale::boundary::detail::segment_index_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 152 · function

```
const segment_type & boost::locale::boundary::detail::segment_index_iterator::dereference() const
```

Границы Ctags · строки 152–152

```
152 Возвращает value_
```

<a id="sym-1682235"></a>

## boost::locale::boundary::detail::segment_index_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 154 · function

```
bool boost::locale::boundary::detail::segment_index_iterator::equal(const segment_index_iterator & other) const
```

AST · строки 154–157

```
156 Возвращает map_ == other.map_ && current_.second == other.current_.second
```

<a id="sym-1682236"></a>

## boost::locale::boundary::detail::segment_index_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 159 · function

```
void boost::locale::boundary::detail::segment_index_iterator::increment()
```

AST · строки 159–180

```
161 Объявляет — std::pair<size_t, size_t> next = current_;
162 Если (full_select_)
163   Записывает в next.first значение next.second
164   Цикл с условием — while(next.second < size())
165     Операция — next.second++
166     Если (valid_offset(next.second))
167       Выходит из ближайшего цикла или switch — break;
169   Если (next.second == size())
170     Записывает в next.first значение next.second - 1
171 Иначе
172   Цикл с условием — while(next.second < size())
173     Записывает в next.first значение next.second
174     Операция — next.second++
175     Если (valid_offset(next.second))
176       Выходит из ближайшего цикла или switch — break;
179 Вызывает update_current(next)
```

<a id="sym-1682237"></a>

## boost::locale::boundary::detail::segment_index_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 182 · function

```
void boost::locale::boundary::detail::segment_index_iterator::decrement()
```

AST · строки 182–206

```
184 Объявляет — std::pair<size_t, size_t> next = current_;
185 Если (full_select_)
186   Цикл с условием — while(next.second > 1)
187     Операция — next.second--
188     Если (valid_offset(next.second))
189       Выходит из ближайшего цикла или switch — break;
191   Записывает в next.first значение next.second
192   Цикл с условием — while(next.first > 0)
193     Операция — next.first--
194     Если (valid_offset(next.first))
195       Выходит из ближайшего цикла или switch — break;
197 Иначе
198   Цикл с условием — while(next.second > 1)
199     Операция — next.second--
200     Если (valid_offset(next.second))
201       Выходит из ближайшего цикла или switch — break;
203   Записывает в next.first значение next.second - 1
205 Вызывает update_current(next)
```

<a id="sym-1682238"></a>

## boost::locale::boundary::detail::segment_index_iterator::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 209 · function

```
void boost::locale::boundary::detail::segment_index_iterator::set_end()
```

AST · строки 209–214

```
211 Записывает в current_.first значение size() - 1
212 Записывает в current_.second значение size()
213 Записывает в value_ значение segment_type(map_->end(), map_->end(), 0)
```

<a id="sym-1682239"></a>

## boost::locale::boundary::detail::segment_index_iterator::set_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 215 · function

```
void boost::locale::boundary::detail::segment_index_iterator::set_begin()
```

AST · строки 215–220

```
217 Записывает в current_.first значение current_.second = 0
218 Записывает в value_ значение segment_type(map_->begin(), map_->begin(), 0)
219 Вызывает increment()
```

<a id="sym-1682240"></a>

## boost::locale::boundary::detail::segment_index_iterator::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 222 · function

```
void boost::locale::boundary::detail::segment_index_iterator::set(base_iterator p)
```

AST · строки 222–247

```
224 Объявляет — const auto b = map_->index().begin(), e = map_->index().end();
225 Объявляет — auto boundary_point = std::upper_bound(b, e, break_info(std::distance(map_->begin(), p)));
226 Цикл с условием — while(boundary_point != e && (boundary_point->rule & mask_) == 0)
227   Операция — ++boundary_point
229 Записывает в current_.first значение current_.second = boundary_point - b
231 Если (full_select_)
232   Цикл с условием — while(current_.first > 0)
233     Операция — current_.first--
234     Если (valid_offset(current_.first))
235       Выходит из ближайшего цикла или switch — break;
237 Иначе
238   Если (current_.first > 0)
239     Операция — current_.first--
241 Записывает в value_.first значение map_->begin()
242 Вызывает std::advance(value_.first, get_offset(current_.first))
243 Записывает в value_.second значение value_.first
244 Вызывает std::advance(value_.second, get_offset(current_.second) - get_offset(current_.first))
246 Вызывает update_rule()
```

<a id="sym-1682241"></a>

## boost::locale::boundary::detail::segment_index_iterator::update_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 249 · function

```
void boost::locale::boundary::detail::segment_index_iterator::update_current(std::pair<size_t,size_t> pos)
```

AST · строки 249–257

```
251 Объявляет — std::ptrdiff_t first_diff = get_offset(pos.first) - get_offset(current_.first);
252 Объявляет — std::ptrdiff_t second_diff = get_offset(pos.second) - get_offset(current_.second);
253 Вызывает std::advance(value_.first, first_diff)
254 Вызывает std::advance(value_.second, second_diff)
255 Записывает в current_ значение pos
256 Вызывает update_rule()
```

<a id="sym-1682242"></a>

## boost::locale::boundary::detail::segment_index_iterator::update_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 259 · function

```
void boost::locale::boundary::detail::segment_index_iterator::update_rule()
```

AST · строки 259–263

```
261 Если (current_.second != size())
262   Вызывает value_.rule(index()[current_.second].rule)
```

<a id="sym-1682243"></a>

## boost::locale::boundary::detail::segment_index_iterator::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 264 · function

```
size_t boost::locale::boundary::detail::segment_index_iterator::get_offset(size_t ind) const
```

AST · строки 264–269

```
266 Если (ind == size())
267   Возвращает index().back().offset
268 Возвращает index()[ind].offset
```

<a id="sym-1682244"></a>

## boost::locale::boundary::detail::segment_index_iterator::valid_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 271 · function

```
bool boost::locale::boundary::detail::segment_index_iterator::valid_offset(size_t offset) const
```

AST · строки 271–275

```
273 Возвращает offset == 0 || offset == size() // make sure we not acess index[size] || (index()[offset].rule & mask_) != 0
```

<a id="sym-1682245"></a>

## boost::locale::boundary::detail::segment_index_iterator::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 277 · function

```
size_t boost::locale::boundary::detail::segment_index_iterator::size() const
```

AST · строки 277–277

```
277 Возвращает index().size()
```

<a id="sym-1682246"></a>

## boost::locale::boundary::detail::segment_index_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 279 · function

```
const index_type & boost::locale::boundary::detail::segment_index_iterator::index() const
```

Возвращает результат map_->index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 279–279

```
279 Возвращает map_->index()
```

<a id="sym-1682247"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::boundary_point_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 298 · function

```
boost::locale::boundary::detail::boundary_point_index_iterator::boundary_point_index_iterator()
```

AST · строки 298–298

```
298 Инициализирует — : current_(0), map_(nullptr), mask_(0)
298 Пустое тело функции.
```

<a id="sym-1682248"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::boundary_point_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 300 · function

```
boost::locale::boundary::detail::boundary_point_index_iterator::boundary_point_index_iterator(bool is_begin,const mapping_type * map,rule_type mask)
```

AST · строки 300–307

```
300 Инициализирует — : map_(map), mask_(mask)
303 Если (is_begin)
304   Вызывает set_begin()
305 Иначе
306   Вызывает set_end()
```

<a id="sym-1682249"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::boundary_point_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 308 · function

```
boost::locale::boundary::detail::boundary_point_index_iterator::boundary_point_index_iterator(base_iterator p,const mapping_type * map,rule_type mask)
```

AST · строки 308–312

```
308 Инициализирует — : map_(map), mask_(mask)
311 Вызывает set(p)
```

<a id="sym-1682250"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 314 · function

```
const boundary_point_type & boost::locale::boundary::detail::boundary_point_index_iterator::dereference() const
```

Границы Ctags · строки 314–314

```
314 Возвращает value_
```

<a id="sym-1682251"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 316 · function

```
bool boost::locale::boundary::detail::boundary_point_index_iterator::equal(const boundary_point_index_iterator & other) const
```

AST · строки 316–319

```
318 Возвращает map_ == other.map_ && current_ == other.current_
```

<a id="sym-1682252"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 321 · function

```
void boost::locale::boundary::detail::boundary_point_index_iterator::increment()
```

AST · строки 321–330

```
323 Объявляет — size_t next = current_;
324 Цикл с условием — while(next < size())
325   Операция — next++
326   Если (valid_offset(next))
327     Выходит из ближайшего цикла или switch — break;
329 Вызывает update_current(next)
```

<a id="sym-1682253"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 332 · function

```
void boost::locale::boundary::detail::boundary_point_index_iterator::decrement()
```

AST · строки 332–341

```
334 Объявляет — size_t next = current_;
335 Цикл с условием — while(next > 0)
336   Операция — next--
337   Если (valid_offset(next))
338     Выходит из ближайшего цикла или switch — break;
340 Вызывает update_current(next)
```

<a id="sym-1682254"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 344 · function

```
void boost::locale::boundary::detail::boundary_point_index_iterator::set_end()
```

AST · строки 344–348

```
346 Записывает в current_ значение size()
347 Записывает в value_ значение boundary_point_type(map_->end(), 0)
```

<a id="sym-1682255"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::set_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 349 · function

```
void boost::locale::boundary::detail::boundary_point_index_iterator::set_begin()
```

AST · строки 349–353

```
351 Записывает в current_ значение 0
352 Записывает в value_ значение boundary_point_type(map_->begin(), 0)
```

<a id="sym-1682256"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 355 · function

```
void boost::locale::boundary::detail::boundary_point_index_iterator::set(base_iterator p)
```

AST · строки 355–374

```
357 Объявляет — size_t dist = std::distance(map_->begin(), p);
359 Объявляет — const auto b = index().begin(), e = index().end();
360 Объявляет — const auto ptr = std::lower_bound(b, e, break_info(dist));
362 Если (ptr == e)
363   Записывает в current_ значение size() - 1
364 Иначе
365   Записывает в current_ значение ptr - b
367 Цикл с условием — while(!valid_offset(current_))
368   Операция — current_++
370 Объявляет — std::ptrdiff_t diff = get_offset(current_) - dist;
371 Вызывает std::advance(p, diff)
372 Вызывает value_.iterator(p)
373 Вызывает update_rule()
```

<a id="sym-1682257"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::update_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 376 · function

```
void boost::locale::boundary::detail::boundary_point_index_iterator::update_current(size_t pos)
```

AST · строки 376–384

```
378 Объявляет — std::ptrdiff_t diff = get_offset(pos) - get_offset(current_);
379 Объявляет — base_iterator i = value_.iterator();
380 Вызывает std::advance(i, diff)
381 Записывает в current_ значение pos
382 Вызывает value_.iterator(i)
383 Вызывает update_rule()
```

<a id="sym-1682258"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::update_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 386 · function

```
void boost::locale::boundary::detail::boundary_point_index_iterator::update_rule()
```

AST · строки 386–390

```
388 Если (current_ != size())
389   Вызывает value_.rule(index()[current_].rule)
```

<a id="sym-1682259"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 391 · function

```
size_t boost::locale::boundary::detail::boundary_point_index_iterator::get_offset(size_t ind) const
```

AST · строки 391–396

```
393 Если (ind == size())
394   Возвращает index().back().offset
395 Возвращает index()[ind].offset
```

<a id="sym-1682260"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::valid_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 398 · function

```
bool boost::locale::boundary::detail::boundary_point_index_iterator::valid_offset(size_t offset) const
```

AST · строки 398–402

```
400 Возвращает offset == 0 || offset + 1 >= size() // last and first are always valid regardless of mark || (index()[offset].rule & mask_) != 0
```

<a id="sym-1682261"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 404 · function

```
size_t boost::locale::boundary::detail::boundary_point_index_iterator::size() const
```

AST · строки 404–404

```
404 Возвращает index().size()
```

<a id="sym-1682262"></a>

## boost::locale::boundary::detail::boundary_point_index_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 406 · function

```
const index_type & boost::locale::boundary::detail::boundary_point_index_iterator::index() const
```

Возвращает результат map_->index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 406–406

```
406 Возвращает map_->index()
```

<a id="sym-1682263"></a>

## boost::locale::boundary::segment_index::segment_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 511 · function

```
boost::locale::boundary::segment_index::segment_index()
```

AST · строки 511–511

```
511 Инициализирует — : mask_(0xFFFFFFFFu), full_select_(false)
511 Пустое тело функции.
```

<a id="sym-1682264"></a>

## boost::locale::boundary::segment_index::segment_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 514 · function

```
boost::locale::boundary::segment_index::segment_index(boundary_type type,base_iterator begin,base_iterator end,rule_type mask,const std::locale & loc=std::locale ())
```

AST · строки 514–521

```
518 Инициализирует — : map_(type, begin, end, loc), mask_(mask), full_select_(false)
521 Пустое тело функции.
```

<a id="sym-1682265"></a>

## boost::locale::boundary::segment_index::segment_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 524 · function

```
boost::locale::boundary::segment_index::segment_index(boundary_type type,base_iterator begin,base_iterator end,const std::locale & loc=std::locale ())
```

AST · строки 524–530

```
527 Инициализирует — : map_(type, begin, end, loc), mask_(0xFFFFFFFFu), full_select_(false)
530 Пустое тело функции.
```

<a id="sym-1682266"></a>

## boost::locale::boundary::segment_index::segment_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 540 · prototype

```
boost::locale::boundary::segment_index::segment_index(const boundary_point_index<base_iterator> &)
```

Комментарий исходника

```
Create a segment_index from a \ref boundary_point_index. It copies all indexing information
and used default rule (all possible segments)

This operation is very cheap, so if you use boundary_point_index and segment_index on same text
range it is much better to create one from another rather then indexing the same
range twice.

\note \ref rule() flags are not copied
```

<a id="sym-1682267"></a>

## boost::locale::boundary::segment_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 550 · prototype

```
segment_index & boost::locale::boundary::segment_index::operator =(const boundary_point_index<base_iterator> &)
```

Комментарий исходника

```
Copy an index from a \ref boundary_point_index. It copies all indexing information
and uses the default rule (all possible segments)

This operation is very cheap, so if you use boundary_point_index and segment_index on same text
range it is much better to create one from another rather then indexing the same
range twice.

\note \ref rule() flags are not copied
```

<a id="sym-1682268"></a>

## boost::locale::boundary::segment_index::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 556 · function

```
void boost::locale::boundary::segment_index::map(boundary_type type,base_iterator begin,base_iterator end,const std::locale & loc=std::locale ())
```

AST · строки 556–559

```
558 Записывает в map_ значение mapping_type(type, begin, end, loc)
```

<a id="sym-1682269"></a>

## boost::locale::boundary::segment_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 568 · function

```
iterator boost::locale::boundary::segment_index::begin() const
```

Возвращает результат iterator с аргументами true, &map_, mask_, full_select_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает iterator(true, &map_, mask_, full_select_)
```

<a id="sym-1682270"></a>

## boost::locale::boundary::segment_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 578 · function

```
iterator boost::locale::boundary::segment_index::end() const
```

Возвращает результат iterator с аргументами false, &map_, mask_, full_select_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает iterator(false, &map_, mask_, full_select_)
```

<a id="sym-1682271"></a>

## boost::locale::boundary::segment_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 598 · function

```
iterator boost::locale::boundary::segment_index::find(base_iterator p) const
```

Возвращает результат iterator с аргументами p, &map_, mask_, full_select_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает iterator(p, &map_, mask_, full_select_)
```

<a id="sym-1682272"></a>

## boost::locale::boundary::segment_index::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 604 · function

```
rule_type boost::locale::boundary::segment_index::rule() const
```

AST · строки 604–607

```
606 Возвращает mask_
```

<a id="sym-1682273"></a>

## boost::locale::boundary::segment_index::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 609 · function

```
void boost::locale::boundary::segment_index::rule(rule_type v)
```

Выполняет присваивание mask_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 609–612

```
611 Записывает в mask_ значение v
```

<a id="sym-1682274"></a>

## boost::locale::boundary::segment_index::full_select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 624 · function

```
bool boost::locale::boundary::segment_index::full_select() const
```

AST · строки 624–627

```
626 Возвращает full_select_
```

<a id="sym-1682275"></a>

## boost::locale::boundary::segment_index::full_select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 639 · function

```
void boost::locale::boundary::segment_index::full_select(bool v)
```

Выполняет присваивание full_select_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 639–642

```
641 Записывает в full_select_ значение v
```

<a id="sym-1682276"></a>

## boost::locale::boundary::boundary_point_index::boundary_point_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 734 · function

```
boost::locale::boundary::boundary_point_index::boundary_point_index()
```

AST · строки 734–734

```
734 Инициализирует — : mask_(0xFFFFFFFFu)
734 Пустое тело функции.
```

<a id="sym-1682277"></a>

## boost::locale::boundary::boundary_point_index::boundary_point_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 738 · function

```
boost::locale::boundary::boundary_point_index::boundary_point_index(boundary_type type,base_iterator begin,base_iterator end,rule_type mask,const std::locale & loc=std::locale ())
```

AST · строки 738–745

```
742 Инициализирует — : map_(type, begin, end, loc), mask_(mask)
745 Пустое тело функции.
```

<a id="sym-1682278"></a>

## boost::locale::boundary::boundary_point_index::boundary_point_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 748 · function

```
boost::locale::boundary::boundary_point_index::boundary_point_index(boundary_type type,base_iterator begin,base_iterator end,const std::locale & loc=std::locale ())
```

AST · строки 748–754

```
751 Инициализирует — : map_(type, begin, end, loc), mask_(0xFFFFFFFFu)
754 Пустое тело функции.
```

<a id="sym-1682279"></a>

## boost::locale::boundary::boundary_point_index::boundary_point_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 764 · prototype

```
boost::locale::boundary::boundary_point_index::boundary_point_index(const segment_index<base_iterator> & other)
```

Комментарий исходника

```
Create a boundary_point_index from a \ref segment_index. It copies all indexing information
and uses the default rule (all possible %boundary points)

This operation is very cheap, so if you use boundary_point_index and segment_index on the same text
range it is much better to create one from another rather then indexing the same
range twice.

\note \ref rule() flags are not copied
```

<a id="sym-1682280"></a>

## boost::locale::boundary::boundary_point_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 773 · prototype

```
boundary_point_index & boost::locale::boundary::boundary_point_index::operator =(const segment_index<base_iterator> & other)
```

Комментарий исходника

```
Copy a boundary_point_index from a \ref segment_index. It copies all indexing information
and keeps the current \ref rule() unchanged

This operation is very cheap, so if you use boundary_point_index and segment_index on the same text
range it is much better to create one from another rather then indexing the same
range twice.

\note \ref rule() flags are not copied
```

<a id="sym-1682281"></a>

## boost::locale::boundary::boundary_point_index::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 779 · function

```
void boost::locale::boundary::boundary_point_index::map(boundary_type type,base_iterator begin,base_iterator end,const std::locale & loc=std::locale ())
```

AST · строки 779–782

```
781 Записывает в map_ значение mapping_type(type, begin, end, loc)
```

<a id="sym-1682282"></a>

## boost::locale::boundary::boundary_point_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 791 · function

```
iterator boost::locale::boundary::boundary_point_index::begin() const
```

Возвращает результат iterator с аргументами true, &map_, mask_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает iterator(true, &map_, mask_)
```

<a id="sym-1682283"></a>

## boost::locale::boundary::boundary_point_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 803 · function

```
iterator boost::locale::boundary::boundary_point_index::end() const
```

Возвращает результат iterator с аргументами false, &map_, mask_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает iterator(false, &map_, mask_)
```

<a id="sym-1682284"></a>

## boost::locale::boundary::boundary_point_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 819 · function

```
iterator boost::locale::boundary::boundary_point_index::find(base_iterator p) const
```

Возвращает результат iterator с аргументами p, &map_, mask_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает iterator(p, &map_, mask_)
```

<a id="sym-1682285"></a>

## boost::locale::boundary::boundary_point_index::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 825 · function

```
rule_type boost::locale::boundary::boundary_point_index::rule() const
```

AST · строки 825–828

```
827 Возвращает mask_
```

<a id="sym-1682286"></a>

## boost::locale::boundary::boundary_point_index::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 830 · function

```
void boost::locale::boundary::boundary_point_index::rule(rule_type v)
```

Выполняет присваивание mask_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 830–833

```
832 Записывает в mask_ значение v
```

<a id="sym-1682287"></a>

## boost::locale::boundary::segment_index::segment_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 844 · function

```
boost::locale::boundary::segment_index::segment_index(const boundary_point_index<BaseIterator> & other)
```

AST · строки 844–846

```
844 Инициализирует — : map_(other.map_), mask_(0xFFFFFFFFu), full_select_(false)
846 Пустое тело функции.
```

<a id="sym-1682288"></a>

## boost::locale::boundary::boundary_point_index::boundary_point_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 849 · function

```
boost::locale::boundary::boundary_point_index::boundary_point_index(const segment_index<BaseIterator> & other)
```

AST · строки 849–851

```
849 Инициализирует — : map_(other.map_), mask_(0xFFFFFFFFu)
851 Пустое тело функции.
```

<a id="sym-1682289"></a>

## boost::locale::boundary::segment_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 854 · function

```
segment_index<BaseIterator> & boost::locale::boundary::segment_index::operator =(const boundary_point_index<BaseIterator> & other)
```

Границы Ctags · строки 854–858

```
856 Записывает в map_ значение other.map_
857 Возвращает *this
```

<a id="sym-1682290"></a>

## boost::locale::boundary::boundary_point_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/index.hpp, строка 862 · function

```
boundary_point_index<BaseIterator> & boost::locale::boundary::boundary_point_index::operator =(const segment_index<BaseIterator> & other)
```

AST · строки 862–866

```
864 Записывает в map_ значение other.map_
865 Возвращает *this
```

<a id="sym-1682291"></a>

## boost::locale::boundary::detail::compare_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 25 · function

```
int boost::locale::boundary::detail::compare_text(LeftIterator l_begin,LeftIterator l_end,RightIterator r_begin,RightIterator r_end)
```

AST · строки 25–46

```
27 Операция — typedef LeftIterator left_iterator;
28 Операция — typedef typename std::iterator_traits<left_iterator>::value_type char_type;
29 Операция — typedef std::char_traits<char_type> traits;
30 Цикл с условием — while(l_begin != l_end && r_begin != r_end)
31   Объявляет — char_type lchar = *l_begin++;
32   Объявляет — char_type rchar = *r_begin++;
33   Если (traits::eq(lchar, rchar))
34     Переходит к следующей итерации — continue;
35   Если (traits::lt(lchar, rchar))
36     Возвращает -1
37   Иначе
38     Возвращает 1
40 Если (l_begin == l_end && r_begin == r_end)
41   Возвращает 0
42 Если (l_begin == l_end)
43   Возвращает -1
44 Иначе
45   Возвращает 1
```

<a id="sym-1682292"></a>

## boost::locale::boundary::detail::compare_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 49 · function

```
int boost::locale::boundary::detail::compare_text(const Left & l,const Right & r)
```

AST · строки 49–52

```
51 Возвращает compare_text(l.begin(), l.end(), r.begin(), r.end())
```

<a id="sym-1682293"></a>

## boost::locale::boundary::detail::compare_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 55 · function

```
int boost::locale::boundary::detail::compare_string(const Left & l,const Char * begin)
```

AST · строки 55–58

```
57 Возвращает compare_text(l.begin(), l.end(), begin, util::str_end(begin))
```

<a id="sym-1682294"></a>

## boost::locale::boundary::detail::compare_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 61 · function

```
int boost::locale::boundary::detail::compare_string(const Char * begin,const Right & r)
```

AST · строки 61–64

```
63 Возвращает compare_text(begin, util::str_end(begin), r.begin(), r.end())
```

<a id="sym-1682295"></a>

## boost::locale::boundary::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 106 · function

```
boost::locale::boundary::segment::segment()
```

AST · строки 106–106

```
106 Инициализирует — : rule_(0)
106 Пустое тело функции.
```

<a id="sym-1682296"></a>

## boost::locale::boundary::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 108 · function

```
boost::locale::boundary::segment::segment(iterator b,iterator e,rule_type r)
```

AST · строки 108–108

```
108 Инициализирует — : std::pair<IteratorType, IteratorType>(b, e), rule_(r)
108 Пустое тело функции.
```

<a id="sym-1682297"></a>

## boost::locale::boundary::segment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 110 · function

```
void boost::locale::boundary::segment::begin(const iterator & v)
```

Выполняет присваивание this->first из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в this->first значение v
```

<a id="sym-1682298"></a>

## boost::locale::boundary::segment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 112 · function

```
void boost::locale::boundary::segment::end(const iterator & v)
```

Выполняет присваивание this->second из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в this->second значение v
```

<a id="sym-1682299"></a>

## boost::locale::boundary::segment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 115 · function

```
IteratorType boost::locale::boundary::segment::begin() const
```

AST · строки 115–115

```
115 Возвращает this->first
```

<a id="sym-1682300"></a>

## boost::locale::boundary::segment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 117 · function

```
IteratorType boost::locale::boundary::segment::end() const
```

AST · строки 117–117

```
117 Возвращает this->second
```

<a id="sym-1682301"></a>

## boost::locale::boundary::segment::operator std::basic_string<char_type,T,A>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 121 · function

```
boost::locale::boundary::segment::operator std::basic_string<char_type,T,A>() const
```

Границы Ctags · строки 121–124

```
123 Возвращает std::basic_string<char_type, T, A>(this->first, this->second)
```

<a id="sym-1682302"></a>

## boost::locale::boundary::segment::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 127 · function

```
string_type boost::locale::boundary::segment::str() const
```

AST · строки 127–127

```
127 Возвращает string_type(begin(), end())
```

<a id="sym-1682303"></a>

## boost::locale::boundary::segment::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 130 · function

```
size_t boost::locale::boundary::segment::length() const
```

AST · строки 130–130

```
130 Возвращает std::distance(begin(), end())
```

<a id="sym-1682304"></a>

## boost::locale::boundary::segment::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 133 · function

```
bool boost::locale::boundary::segment::empty() const
```

AST · строки 133–133

```
133 Возвращает begin() == end()
```

<a id="sym-1682305"></a>

## boost::locale::boundary::segment::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 136 · function

```
rule_type boost::locale::boundary::segment::rule() const
```

AST · строки 136–136

```
136 Возвращает rule_
```

<a id="sym-1682306"></a>

## boost::locale::boundary::segment::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 138 · function

```
void boost::locale::boundary::segment::rule(rule_type r)
```

Выполняет присваивание rule_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в rule_ значение r
```

<a id="sym-1682307"></a>

## boost::locale::boundary::segment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 143 · function

```
bool boost::locale::boundary::segment::operator ==(const segment & other) const
```

AST · строки 143–143

```
143 Возвращает detail::compare_text(*this, other) == 0
```

<a id="sym-1682308"></a>

## boost::locale::boundary::segment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 145 · function

```
bool boost::locale::boundary::segment::operator !=(const segment & other) const
```

AST · строки 145–145

```
145 Возвращает detail::compare_text(*this, other) != 0
```

<a id="sym-1682309"></a>

## boost::locale::boundary::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 153 · function

```
bool boost::locale::boundary::operator ==(const segment<IteratorL> & l,const segment<IteratorR> & r)
```

AST · строки 153–156

```
155 Возвращает detail::compare_text(l, r) == 0
```

<a id="sym-1682310"></a>

## boost::locale::boundary::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 159 · function

```
bool boost::locale::boundary::operator !=(const segment<IteratorL> & l,const segment<IteratorR> & r)
```

AST · строки 159–162

```
161 Возвращает detail::compare_text(l, r) != 0
```

<a id="sym-1682311"></a>

## boost::locale::boundary::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 166 · function

```
bool boost::locale::boundary::operator <(const segment<IteratorL> & l,const segment<IteratorR> & r)
```

AST · строки 166–169

```
168 Возвращает detail::compare_text(l, r) < 0
```

<a id="sym-1682312"></a>

## boost::locale::boundary::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 172 · function

```
bool boost::locale::boundary::operator <=(const segment<IteratorL> & l,const segment<IteratorR> & r)
```

AST · строки 172–175

```
174 Возвращает detail::compare_text(l, r) <= 0
```

<a id="sym-1682313"></a>

## boost::locale::boundary::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 178 · function

```
bool boost::locale::boundary::operator >(const segment<IteratorL> & l,const segment<IteratorR> & r)
```

AST · строки 178–181

```
180 Возвращает detail::compare_text(l, r) > 0
```

<a id="sym-1682314"></a>

## boost::locale::boundary::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 184 · function

```
bool boost::locale::boundary::operator >=(const segment<IteratorL> & l,const segment<IteratorR> & r)
```

AST · строки 184–187

```
186 Возвращает detail::compare_text(l, r) >= 0
```

<a id="sym-1682315"></a>

## boost::locale::boundary::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 191 · function

```
bool boost::locale::boundary::operator ==(const std::basic_string<CharType,Traits,Alloc> & l,const segment<IteratorR> & r)
```

AST · строки 191–194

```
193 Возвращает detail::compare_text(l, r) == 0
```

<a id="sym-1682316"></a>

## boost::locale::boundary::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 197 · function

```
bool boost::locale::boundary::operator !=(const std::basic_string<CharType,Traits,Alloc> & l,const segment<IteratorR> & r)
```

AST · строки 197–200

```
199 Возвращает detail::compare_text(l, r) != 0
```

<a id="sym-1682317"></a>

## boost::locale::boundary::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 204 · function

```
bool boost::locale::boundary::operator <(const std::basic_string<CharType,Traits,Alloc> & l,const segment<IteratorR> & r)
```

AST · строки 204–207

```
206 Возвращает detail::compare_text(l, r) < 0
```

<a id="sym-1682318"></a>

## boost::locale::boundary::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 210 · function

```
bool boost::locale::boundary::operator <=(const std::basic_string<CharType,Traits,Alloc> & l,const segment<IteratorR> & r)
```

AST · строки 210–213

```
212 Возвращает detail::compare_text(l, r) <= 0
```

<a id="sym-1682319"></a>

## boost::locale::boundary::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 216 · function

```
bool boost::locale::boundary::operator >(const std::basic_string<CharType,Traits,Alloc> & l,const segment<IteratorR> & r)
```

AST · строки 216–219

```
218 Возвращает detail::compare_text(l, r) > 0
```

<a id="sym-1682320"></a>

## boost::locale::boundary::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 222 · function

```
bool boost::locale::boundary::operator >=(const std::basic_string<CharType,Traits,Alloc> & l,const segment<IteratorR> & r)
```

AST · строки 222–225

```
224 Возвращает detail::compare_text(l, r) >= 0
```

<a id="sym-1682321"></a>

## boost::locale::boundary::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 229 · function

```
bool boost::locale::boundary::operator ==(const segment<Iterator> & l,const std::basic_string<CharType,Traits,Alloc> & r)
```

AST · строки 229–232

```
231 Возвращает detail::compare_text(l, r) == 0
```

<a id="sym-1682322"></a>

## boost::locale::boundary::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 235 · function

```
bool boost::locale::boundary::operator !=(const segment<Iterator> & l,const std::basic_string<CharType,Traits,Alloc> & r)
```

AST · строки 235–238

```
237 Возвращает detail::compare_text(l, r) != 0
```

<a id="sym-1682323"></a>

## boost::locale::boundary::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 242 · function

```
bool boost::locale::boundary::operator <(const segment<Iterator> & l,const std::basic_string<CharType,Traits,Alloc> & r)
```

AST · строки 242–245

```
244 Возвращает detail::compare_text(l, r) < 0
```

<a id="sym-1682324"></a>

## boost::locale::boundary::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 248 · function

```
bool boost::locale::boundary::operator <=(const segment<Iterator> & l,const std::basic_string<CharType,Traits,Alloc> & r)
```

AST · строки 248–251

```
250 Возвращает detail::compare_text(l, r) <= 0
```

<a id="sym-1682325"></a>

## boost::locale::boundary::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 254 · function

```
bool boost::locale::boundary::operator >(const segment<Iterator> & l,const std::basic_string<CharType,Traits,Alloc> & r)
```

AST · строки 254–257

```
256 Возвращает detail::compare_text(l, r) > 0
```

<a id="sym-1682326"></a>

## boost::locale::boundary::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 260 · function

```
bool boost::locale::boundary::operator >=(const segment<Iterator> & l,const std::basic_string<CharType,Traits,Alloc> & r)
```

AST · строки 260–263

```
262 Возвращает detail::compare_text(l, r) >= 0
```

<a id="sym-1682327"></a>

## boost::locale::boundary::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 267 · function

```
bool boost::locale::boundary::operator ==(const CharType * l,const segment<IteratorR> & r)
```

AST · строки 267–270

```
269 Возвращает detail::compare_string(l, r) == 0
```

<a id="sym-1682328"></a>

## boost::locale::boundary::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 273 · function

```
bool boost::locale::boundary::operator !=(const CharType * l,const segment<IteratorR> & r)
```

AST · строки 273–276

```
275 Возвращает detail::compare_string(l, r) != 0
```

<a id="sym-1682329"></a>

## boost::locale::boundary::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 280 · function

```
bool boost::locale::boundary::operator <(const CharType * l,const segment<IteratorR> & r)
```

AST · строки 280–283

```
282 Возвращает detail::compare_string(l, r) < 0
```

<a id="sym-1682330"></a>

## boost::locale::boundary::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 286 · function

```
bool boost::locale::boundary::operator <=(const CharType * l,const segment<IteratorR> & r)
```

AST · строки 286–289

```
288 Возвращает detail::compare_string(l, r) <= 0
```

<a id="sym-1682331"></a>

## boost::locale::boundary::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 292 · function

```
bool boost::locale::boundary::operator >(const CharType * l,const segment<IteratorR> & r)
```

AST · строки 292–295

```
294 Возвращает detail::compare_string(l, r) > 0
```

<a id="sym-1682332"></a>

## boost::locale::boundary::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 298 · function

```
bool boost::locale::boundary::operator >=(const CharType * l,const segment<IteratorR> & r)
```

AST · строки 298–301

```
300 Возвращает detail::compare_string(l, r) >= 0
```

<a id="sym-1682333"></a>

## boost::locale::boundary::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 305 · function

```
bool boost::locale::boundary::operator ==(const segment<Iterator> & l,const CharType * r)
```

AST · строки 305–308

```
307 Возвращает detail::compare_string(l, r) == 0
```

<a id="sym-1682334"></a>

## boost::locale::boundary::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 311 · function

```
bool boost::locale::boundary::operator !=(const segment<Iterator> & l,const CharType * r)
```

AST · строки 311–314

```
313 Возвращает detail::compare_string(l, r) != 0
```

<a id="sym-1682335"></a>

## boost::locale::boundary::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 318 · function

```
bool boost::locale::boundary::operator <(const segment<Iterator> & l,const CharType * r)
```

AST · строки 318–321

```
320 Возвращает detail::compare_string(l, r) < 0
```

<a id="sym-1682336"></a>

## boost::locale::boundary::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 324 · function

```
bool boost::locale::boundary::operator <=(const segment<Iterator> & l,const CharType * r)
```

AST · строки 324–327

```
326 Возвращает detail::compare_string(l, r) <= 0
```

<a id="sym-1682337"></a>

## boost::locale::boundary::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 330 · function

```
bool boost::locale::boundary::operator >(const segment<Iterator> & l,const CharType * r)
```

AST · строки 330–333

```
332 Возвращает detail::compare_string(l, r) > 0
```

<a id="sym-1682338"></a>

## boost::locale::boundary::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 336 · function

```
bool boost::locale::boundary::operator >=(const segment<Iterator> & l,const CharType * r)
```

AST · строки 336–339

```
338 Возвращает detail::compare_string(l, r) >= 0
```

<a id="sym-1682339"></a>

## boost::locale::boundary::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/segment.hpp, строка 367 · function

```
std::basic_ostream<CharType,TraitsType> & boost::locale::boundary::operator <<(std::basic_ostream<CharType,TraitsType> & out,const segment<Iterator> & seg)
```

Границы Ctags · строки 367–373

```
370 Перебор — for(const auto& p : seg)
371   Операция — out << p
372 Возвращает out
```

<a id="sym-1682340"></a>

## boost::locale::boundary::boundary_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/boundary/types.hpp, строка 91 · function

```
rule_type boost::locale::boundary::boundary_rule(boundary_type t)
```

AST · строки 91–100

```
93 Выбор ветви — switch(t)
94   Ветка character
94     Возвращает character_mask
95   Ветка word
95     Возвращает word_mask
96   Ветка sentence
96     Возвращает sentence_mask
97   Ветка line
97     Возвращает line_mask
99 Возвращает 0
```

<a id="sym-1682341"></a>

## boost::locale::collator::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 60 · function

```
int boost::locale::collator::compare(collate_level level,const char_type * b1,const char_type * e1,const char_type * b2,const char_type * e2) const
```

Возвращает результат do_compare с аргументами level, b1, e1, b2, e2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–67

```
66 Возвращает do_compare(level, b1, e1, b2, e2)
```

<a id="sym-1682342"></a>

## boost::locale::collator::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 71 · function

```
int boost::locale::collator::compare(const char_type * b1,const char_type * e1,const char_type * b2,const char_type * e2) const
```

Возвращает результат compare с аргументами collate_level::identical, b1, e1, b2, e2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает compare(collate_level::identical, b1, e1, b2, e2)
```

<a id="sym-1682343"></a>

## boost::locale::collator::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 85 · function

```
string_type boost::locale::collator::transform(collate_level level,const char_type * b,const char_type * e) const
```

Возвращает результат do_transform с аргументами level, b, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает do_transform(level, b, e)
```

<a id="sym-1682344"></a>

## boost::locale::collator::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 92 · function

```
string_type boost::locale::collator::transform(const char_type * b,const char_type * e) const
```

Возвращает результат transform с аргументами collate_level::identical, b, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает transform(collate_level::identical, b, e)
```

<a id="sym-1682345"></a>

## boost::locale::collator::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 102 · function

```
long boost::locale::collator::hash(collate_level level,const char_type * b,const char_type * e) const
```

Возвращает результат do_hash с аргументами level, b, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает do_hash(level, b, e)
```

<a id="sym-1682346"></a>

## boost::locale::collator::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 106 · function

```
long boost::locale::collator::hash(const char_type * b,const char_type * e) const
```

Возвращает результат hash с аргументами collate_level::identical, b, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает hash(collate_level::identical, b, e)
```

<a id="sym-1682347"></a>

## boost::locale::collator::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 112 · function

```
int boost::locale::collator::compare(collate_level level,const string_type & l,const string_type & r) const
```

AST · строки 112–115

```
114 Возвращает do_compare(level, l.data(), l.data() + l.size(), r.data(), r.data() + r.size())
```

<a id="sym-1682348"></a>

## boost::locale::collator::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 120 · function

```
long boost::locale::collator::hash(collate_level level,const string_type & s) const
```

AST · строки 120–123

```
122 Возвращает do_hash(level, s.data(), s.data() + s.size())
```

<a id="sym-1682349"></a>

## boost::locale::collator::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 132 · function

```
string_type boost::locale::collator::transform(collate_level level,const string_type & s) const
```

AST · строки 132–135

```
134 Возвращает do_transform(level, s.data(), s.data() + s.size())
```

<a id="sym-1682350"></a>

## boost::locale::collator::collator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 139 · function

```
boost::locale::collator::collator(size_t refs=0)
```

AST · строки 139–139

```
139 Инициализирует — : std::locale::facet(refs)
139 Пустое тело функции.
```

<a id="sym-1682351"></a>

## boost::locale::collator::do_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 143 · prototype

```
int boost::locale::collator::do_compare(collate_level level,const char_type * b1,const char_type * e1,const char_type * b2,const char_type * e2) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682352"></a>

## boost::locale::collator::do_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 150 · prototype

```
string_type boost::locale::collator::do_transform(collate_level level,const char_type * b,const char_type * e) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682353"></a>

## boost::locale::collator::do_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 152 · prototype

```
long boost::locale::collator::do_hash(collate_level level,const char_type * b,const char_type * e) const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682354"></a>

## boost::locale::comparator::comparator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 171 · function

```
boost::locale::comparator::comparator(const std::locale & l=std::locale (),collate_level level=default_level)
```

AST · строки 171–173

```
171 Инициализирует — : locale_(l), collator_(std::use_facet<collator<CharType>>(locale_)), level_(level)
173 Пустое тело функции.
```

<a id="sym-1682355"></a>

## boost::locale::comparator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/collator.hpp, строка 176 · function

```
bool boost::locale::comparator::operator ()(const std::basic_string<CharType> & left,const std::basic_string<CharType> & right) const
```

AST · строки 176–179

```
178 Возвращает collator_.compare(level_, left, right) < 0
```

<a id="sym-1682356"></a>

## boost::locale::converter::BOOST_LOCALE_ASSERT_IS_SUPPORTED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 48 · prototype

```
boost::locale::converter::BOOST_LOCALE_ASSERT_IS_SUPPORTED(Char)
```

[Одноимённые определения макроса](macros.md#macro-101)

<a id="sym-1682357"></a>

## boost::locale::converter::converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 52 · function

```
boost::locale::converter::converter(size_t refs=0)
```

AST · строки 52–52

```
52 Инициализирует — : std::locale::facet(refs)
52 Пустое тело функции.
```

<a id="sym-1682358"></a>

## boost::locale::converter::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 56 · prototype

```
std::basic_string<Char> boost::locale::converter::convert(conversion_type how,const Char * begin,const Char * end,int flags=0) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682359"></a>

## boost::locale::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 76 · function

```
std::basic_string<CharType> boost::locale::normalize(const CharType * begin,const CharType * end,norm_type n=norm_default,const std::locale & loc=std::locale ())
```

AST · строки 76–82

```
81 Возвращает std::use_facet<converter<CharType>>(loc).convert(converter_base::normalization, begin, end, n)
```

<a id="sym-1682360"></a>

## boost::locale::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 92 · function

```
std::basic_string<CharType> boost::locale::normalize(const std::basic_string<CharType> & str,norm_type n=norm_default,const std::locale & loc=std::locale ())
```

AST · строки 92–97

```
96 Возвращает normalize(str.data(), str.data() + str.size(), n, loc)
```

<a id="sym-1682361"></a>

## boost::locale::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 108 · function

```
std::basic_string<CharType> boost::locale::normalize(const CharType * str,norm_type n=norm_default,const std::locale & loc=std::locale ())
```

AST · строки 108–111

```
110 Возвращает normalize(str, util::str_end(str), n, loc)
```

<a id="sym-1682362"></a>

## boost::locale::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 120 · function

```
std::basic_string<CharType> boost::locale::to_upper(const CharType * begin,const CharType * end,const std::locale & loc=std::locale ())
```

AST · строки 120–123

```
122 Возвращает std::use_facet<converter<CharType>>(loc).convert(converter_base::upper_case, begin, end)
```

<a id="sym-1682363"></a>

## boost::locale::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 129 · function

```
std::basic_string<CharType> boost::locale::to_upper(const std::basic_string<CharType> & str,const std::locale & loc=std::locale ())
```

AST · строки 129–132

```
131 Возвращает to_upper(str.data(), str.data() + str.size(), loc)
```

<a id="sym-1682364"></a>

## boost::locale::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 138 · function

```
std::basic_string<CharType> boost::locale::to_upper(const CharType * str,const std::locale & loc=std::locale ())
```

AST · строки 138–141

```
140 Возвращает to_upper(str, util::str_end(str), loc)
```

<a id="sym-1682365"></a>

## boost::locale::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 150 · function

```
std::basic_string<CharType> boost::locale::to_lower(const CharType * begin,const CharType * end,const std::locale & loc=std::locale ())
```

AST · строки 150–153

```
152 Возвращает std::use_facet<converter<CharType>>(loc).convert(converter_base::lower_case, begin, end)
```

<a id="sym-1682366"></a>

## boost::locale::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 159 · function

```
std::basic_string<CharType> boost::locale::to_lower(const std::basic_string<CharType> & str,const std::locale & loc=std::locale ())
```

AST · строки 159–162

```
161 Возвращает to_lower(str.data(), str.data() + str.size(), loc)
```

<a id="sym-1682367"></a>

## boost::locale::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 168 · function

```
std::basic_string<CharType> boost::locale::to_lower(const CharType * str,const std::locale & loc=std::locale ())
```

AST · строки 168–171

```
170 Возвращает to_lower(str, util::str_end(str), loc)
```

<a id="sym-1682368"></a>

## boost::locale::to_title

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 180 · function

```
std::basic_string<CharType> boost::locale::to_title(const CharType * begin,const CharType * end,const std::locale & loc=std::locale ())
```

AST · строки 180–183

```
182 Возвращает std::use_facet<converter<CharType>>(loc).convert(converter_base::title_case, begin, end)
```

<a id="sym-1682369"></a>

## boost::locale::to_title

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 189 · function

```
std::basic_string<CharType> boost::locale::to_title(const std::basic_string<CharType> & str,const std::locale & loc=std::locale ())
```

AST · строки 189–192

```
191 Возвращает to_title(str.data(), str.data() + str.size(), loc)
```

<a id="sym-1682370"></a>

## boost::locale::to_title

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 198 · function

```
std::basic_string<CharType> boost::locale::to_title(const CharType * str,const std::locale & loc=std::locale ())
```

AST · строки 198–201

```
200 Возвращает to_title(str, util::str_end(str), loc)
```

<a id="sym-1682371"></a>

## boost::locale::fold_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 210 · function

```
std::basic_string<CharType> boost::locale::fold_case(const CharType * begin,const CharType * end,const std::locale & loc=std::locale ())
```

AST · строки 210–213

```
212 Возвращает std::use_facet<converter<CharType>>(loc).convert(converter_base::case_folding, begin, end)
```

<a id="sym-1682372"></a>

## boost::locale::fold_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 219 · function

```
std::basic_string<CharType> boost::locale::fold_case(const std::basic_string<CharType> & str,const std::locale & loc=std::locale ())
```

AST · строки 219–223

```
222 Возвращает fold_case(str.data(), str.data() + str.size(), loc)
```

<a id="sym-1682373"></a>

## boost::locale::fold_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/conversion.hpp, строка 229 · function

```
std::basic_string<CharType> boost::locale::fold_case(const CharType * str,const std::locale & loc=std::locale ())
```

AST · строки 229–232

```
231 Возвращает fold_case(str, util::str_end(str), loc)
```

<a id="sym-1682374"></a>

## boost::locale::date_time_error::date_time_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 34 · function

```
boost::locale::date_time_error::date_time_error(const std::string & e)
```

AST · строки 34–34

```
34 Инициализирует — : std::runtime_error(e)
34 Пустое тело функции.
```

<a id="sym-1682375"></a>

## boost::locale::date_time_period::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 47 · function

```
date_time_period boost::locale::date_time_period::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 47–47

```
47 Возвращает *this
```

<a id="sym-1682376"></a>

## boost::locale::date_time_period::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 49 · function

```
date_time_period boost::locale::date_time_period::operator -() const
```

Возвращает результат date_time_period с аргументами type, -value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает date_time_period(type, -value)
```

<a id="sym-1682377"></a>

## boost::locale::date_time_period::date_time_period

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 52 · function

```
boost::locale::date_time_period::date_time_period(period::period_type f=period::period_type (),int v=1)
```

AST · строки 52–52

```
52 Инициализирует — : type(f), value(v)
52 Пустое тело функции.
```

<a id="sym-1682378"></a>

## boost::locale::period::invalid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 57 · function

```
period_type boost::locale::period::invalid()
```

Возвращает результат period_type с аргументами marks::invalid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает period_type(marks::invalid)
```

<a id="sym-1682379"></a>

## boost::locale::period::era

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 62 · function

```
period_type boost::locale::period::era()
```

Возвращает результат period_type с аргументами marks::era. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает period_type(marks::era)
```

<a id="sym-1682380"></a>

## boost::locale::period::year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 67 · function

```
period_type boost::locale::period::year()
```

Возвращает результат period_type с аргументами marks::year. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает period_type(marks::year)
```

<a id="sym-1682381"></a>

## boost::locale::period::extended_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 72 · function

```
period_type boost::locale::period::extended_year()
```

Возвращает результат period_type с аргументами marks::extended_year. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает period_type(marks::extended_year)
```

<a id="sym-1682382"></a>

## boost::locale::period::month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 77 · function

```
period_type boost::locale::period::month()
```

Возвращает результат period_type с аргументами marks::month. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает period_type(marks::month)
```

<a id="sym-1682383"></a>

## boost::locale::period::day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 82 · function

```
period_type boost::locale::period::day()
```

Возвращает результат period_type с аргументами marks::day. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает period_type(marks::day)
```

<a id="sym-1682384"></a>

## boost::locale::period::day_of_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 87 · function

```
period_type boost::locale::period::day_of_year()
```

Возвращает результат period_type с аргументами marks::day_of_year. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает period_type(marks::day_of_year)
```

<a id="sym-1682385"></a>

## boost::locale::period::day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 97 · function

```
period_type boost::locale::period::day_of_week()
```

Возвращает результат period_type с аргументами marks::day_of_week. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает period_type(marks::day_of_week)
```

<a id="sym-1682386"></a>

## boost::locale::period::day_of_week_in_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 103 · function

```
period_type boost::locale::period::day_of_week_in_month()
```

Возвращает результат period_type с аргументами marks::day_of_week_in_month. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает period_type(marks::day_of_week_in_month)
```

<a id="sym-1682387"></a>

## boost::locale::period::day_of_week_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 108 · function

```
period_type boost::locale::period::day_of_week_local()
```

Возвращает результат period_type с аргументами marks::day_of_week_local. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает period_type(marks::day_of_week_local)
```

<a id="sym-1682388"></a>

## boost::locale::period::hour

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 113 · function

```
period_type boost::locale::period::hour()
```

Возвращает результат period_type с аргументами marks::hour. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает period_type(marks::hour)
```

<a id="sym-1682389"></a>

## boost::locale::period::hour_12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 118 · function

```
period_type boost::locale::period::hour_12()
```

Возвращает результат period_type с аргументами marks::hour_12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает period_type(marks::hour_12)
```

<a id="sym-1682390"></a>

## boost::locale::period::am_pm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 123 · function

```
period_type boost::locale::period::am_pm()
```

Возвращает результат period_type с аргументами marks::am_pm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает period_type(marks::am_pm)
```

<a id="sym-1682391"></a>

## boost::locale::period::minute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 128 · function

```
period_type boost::locale::period::minute()
```

Возвращает результат period_type с аргументами marks::minute. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает period_type(marks::minute)
```

<a id="sym-1682392"></a>

## boost::locale::period::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 133 · function

```
period_type boost::locale::period::second()
```

Возвращает результат period_type с аргументами marks::second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает period_type(marks::second)
```

<a id="sym-1682393"></a>

## boost::locale::period::week_of_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 138 · function

```
period_type boost::locale::period::week_of_year()
```

Возвращает результат period_type с аргументами marks::week_of_year. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает period_type(marks::week_of_year)
```

<a id="sym-1682394"></a>

## boost::locale::period::week_of_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 143 · function

```
period_type boost::locale::period::week_of_month()
```

Возвращает результат period_type с аргументами marks::week_of_month. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает period_type(marks::week_of_month)
```

<a id="sym-1682395"></a>

## boost::locale::period::first_day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 148 · function

```
period_type boost::locale::period::first_day_of_week()
```

Возвращает результат period_type с аргументами marks::first_day_of_week. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает period_type(marks::first_day_of_week)
```

<a id="sym-1682396"></a>

## boost::locale::period::era

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 154 · function

```
date_time_period boost::locale::period::era(int v)
```

AST · строки 154–157

```
156 Возвращает date_time_period(era(), v)
```

<a id="sym-1682397"></a>

## boost::locale::period::year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 159 · function

```
date_time_period boost::locale::period::year(int v)
```

AST · строки 159–162

```
161 Возвращает date_time_period(year(), v)
```

<a id="sym-1682398"></a>

## boost::locale::period::extended_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 164 · function

```
date_time_period boost::locale::period::extended_year(int v)
```

AST · строки 164–167

```
166 Возвращает date_time_period(extended_year(), v)
```

<a id="sym-1682399"></a>

## boost::locale::period::month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 169 · function

```
date_time_period boost::locale::period::month(int v)
```

AST · строки 169–172

```
171 Возвращает date_time_period(month(), v)
```

<a id="sym-1682400"></a>

## boost::locale::period::day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 174 · function

```
date_time_period boost::locale::period::day(int v)
```

AST · строки 174–177

```
176 Возвращает date_time_period(day(), v)
```

<a id="sym-1682401"></a>

## boost::locale::period::day_of_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 179 · function

```
date_time_period boost::locale::period::day_of_year(int v)
```

AST · строки 179–182

```
181 Возвращает date_time_period(day_of_year(), v)
```

<a id="sym-1682402"></a>

## boost::locale::period::day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 189 · function

```
date_time_period boost::locale::period::day_of_week(int v)
```

AST · строки 189–192

```
191 Возвращает date_time_period(day_of_week(), v)
```

<a id="sym-1682403"></a>

## boost::locale::period::day_of_week_in_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 195 · function

```
date_time_period boost::locale::period::day_of_week_in_month(int v)
```

AST · строки 195–198

```
197 Возвращает date_time_period(day_of_week_in_month(), v)
```

<a id="sym-1682404"></a>

## boost::locale::period::day_of_week_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 200 · function

```
date_time_period boost::locale::period::day_of_week_local(int v)
```

AST · строки 200–203

```
202 Возвращает date_time_period(day_of_week_local(), v)
```

<a id="sym-1682405"></a>

## boost::locale::period::hour

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 205 · function

```
date_time_period boost::locale::period::hour(int v)
```

AST · строки 205–208

```
207 Возвращает date_time_period(hour(), v)
```

<a id="sym-1682406"></a>

## boost::locale::period::hour_12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 210 · function

```
date_time_period boost::locale::period::hour_12(int v)
```

AST · строки 210–213

```
212 Возвращает date_time_period(hour_12(), v)
```

<a id="sym-1682407"></a>

## boost::locale::period::am_pm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 215 · function

```
date_time_period boost::locale::period::am_pm(int v)
```

AST · строки 215–218

```
217 Возвращает date_time_period(am_pm(), v)
```

<a id="sym-1682408"></a>

## boost::locale::period::minute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 220 · function

```
date_time_period boost::locale::period::minute(int v)
```

AST · строки 220–223

```
222 Возвращает date_time_period(minute(), v)
```

<a id="sym-1682409"></a>

## boost::locale::period::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 225 · function

```
date_time_period boost::locale::period::second(int v)
```

AST · строки 225–228

```
227 Возвращает date_time_period(second(), v)
```

<a id="sym-1682410"></a>

## boost::locale::period::week_of_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 230 · function

```
date_time_period boost::locale::period::week_of_year(int v)
```

AST · строки 230–233

```
232 Возвращает date_time_period(week_of_year(), v)
```

<a id="sym-1682411"></a>

## boost::locale::period::week_of_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 235 · function

```
date_time_period boost::locale::period::week_of_month(int v)
```

AST · строки 235–238

```
237 Возвращает date_time_period(week_of_month(), v)
```

<a id="sym-1682412"></a>

## boost::locale::period::first_day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 240 · function

```
date_time_period boost::locale::period::first_day_of_week(int v)
```

AST · строки 240–243

```
242 Возвращает date_time_period(first_day_of_week(), v)
```

<a id="sym-1682413"></a>

## boost::locale::period::january

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 246 · function

```
date_time_period boost::locale::period::january()
```

AST · строки 246–249

```
248 Возвращает date_time_period(month(), 0)
```

<a id="sym-1682414"></a>

## boost::locale::period::february

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 251 · function

```
date_time_period boost::locale::period::february()
```

AST · строки 251–254

```
253 Возвращает date_time_period(month(), 1)
```

<a id="sym-1682415"></a>

## boost::locale::period::march

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 256 · function

```
date_time_period boost::locale::period::march()
```

AST · строки 256–259

```
258 Возвращает date_time_period(month(), 2)
```

<a id="sym-1682416"></a>

## boost::locale::period::april

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 261 · function

```
date_time_period boost::locale::period::april()
```

AST · строки 261–264

```
263 Возвращает date_time_period(month(), 3)
```

<a id="sym-1682417"></a>

## boost::locale::period::may

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 266 · function

```
date_time_period boost::locale::period::may()
```

AST · строки 266–269

```
268 Возвращает date_time_period(month(), 4)
```

<a id="sym-1682418"></a>

## boost::locale::period::june

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 271 · function

```
date_time_period boost::locale::period::june()
```

AST · строки 271–274

```
273 Возвращает date_time_period(month(), 5)
```

<a id="sym-1682419"></a>

## boost::locale::period::july

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 276 · function

```
date_time_period boost::locale::period::july()
```

AST · строки 276–279

```
278 Возвращает date_time_period(month(), 6)
```

<a id="sym-1682420"></a>

## boost::locale::period::august

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 281 · function

```
date_time_period boost::locale::period::august()
```

AST · строки 281–284

```
283 Возвращает date_time_period(month(), 7)
```

<a id="sym-1682421"></a>

## boost::locale::period::september

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 286 · function

```
date_time_period boost::locale::period::september()
```

AST · строки 286–289

```
288 Возвращает date_time_period(month(), 8)
```

<a id="sym-1682422"></a>

## boost::locale::period::october

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 291 · function

```
date_time_period boost::locale::period::october()
```

AST · строки 291–294

```
293 Возвращает date_time_period(month(), 9)
```

<a id="sym-1682423"></a>

## boost::locale::period::november

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 296 · function

```
date_time_period boost::locale::period::november()
```

AST · строки 296–299

```
298 Возвращает date_time_period(month(), 10)
```

<a id="sym-1682424"></a>

## boost::locale::period::december

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 301 · function

```
date_time_period boost::locale::period::december()
```

AST · строки 301–304

```
303 Возвращает date_time_period(month(), 11)
```

<a id="sym-1682425"></a>

## boost::locale::period::sunday

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 307 · function

```
date_time_period boost::locale::period::sunday()
```

AST · строки 307–310

```
309 Возвращает date_time_period(day_of_week(), 1)
```

<a id="sym-1682426"></a>

## boost::locale::period::monday

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 312 · function

```
date_time_period boost::locale::period::monday()
```

AST · строки 312–315

```
314 Возвращает date_time_period(day_of_week(), 2)
```

<a id="sym-1682427"></a>

## boost::locale::period::tuesday

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 317 · function

```
date_time_period boost::locale::period::tuesday()
```

AST · строки 317–320

```
319 Возвращает date_time_period(day_of_week(), 3)
```

<a id="sym-1682428"></a>

## boost::locale::period::wednesday

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 322 · function

```
date_time_period boost::locale::period::wednesday()
```

AST · строки 322–325

```
324 Возвращает date_time_period(day_of_week(), 4)
```

<a id="sym-1682429"></a>

## boost::locale::period::thursday

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 327 · function

```
date_time_period boost::locale::period::thursday()
```

AST · строки 327–330

```
329 Возвращает date_time_period(day_of_week(), 5)
```

<a id="sym-1682430"></a>

## boost::locale::period::friday

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 332 · function

```
date_time_period boost::locale::period::friday()
```

AST · строки 332–335

```
334 Возвращает date_time_period(day_of_week(), 6)
```

<a id="sym-1682431"></a>

## boost::locale::period::saturday

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 337 · function

```
date_time_period boost::locale::period::saturday()
```

AST · строки 337–340

```
339 Возвращает date_time_period(day_of_week(), 7)
```

<a id="sym-1682432"></a>

## boost::locale::period::am

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 342 · function

```
date_time_period boost::locale::period::am()
```

AST · строки 342–345

```
344 Возвращает date_time_period(am_pm(), 0)
```

<a id="sym-1682433"></a>

## boost::locale::period::pm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 347 · function

```
date_time_period boost::locale::period::pm()
```

AST · строки 347–350

```
349 Возвращает date_time_period(am_pm(), 1)
```

<a id="sym-1682434"></a>

## boost::locale::period::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 353 · function

```
date_time_period boost::locale::period::operator +(period::period_type f)
```

Возвращает результат date_time_period с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает date_time_period(f)
```

<a id="sym-1682435"></a>

## boost::locale::period::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 358 · function

```
date_time_period boost::locale::period::operator -(period::period_type f)
```

Возвращает результат date_time_period с аргументами f, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает date_time_period(f, -1)
```

<a id="sym-1682436"></a>

## boost::locale::period::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 365 · function

```
date_time_period boost::locale::period::operator *(period::period_type f,T v)
```

Возвращает результат date_time_period с аргументами f, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает date_time_period(f, v)
```

<a id="sym-1682437"></a>

## boost::locale::period::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 372 · function

```
date_time_period boost::locale::period::operator *(T v,period::period_type f)
```

Возвращает результат date_time_period с аргументами f, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает date_time_period(f, v)
```

<a id="sym-1682438"></a>

## boost::locale::period::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 378 · function

```
date_time_period boost::locale::period::operator *(T v,date_time_period f)
```

Возвращает результат date_time_period с аргументами f.type, f.value * v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает date_time_period(f.type, f.value * v)
```

<a id="sym-1682439"></a>

## boost::locale::period::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 385 · function

```
date_time_period boost::locale::period::operator *(date_time_period f,T v)
```

Возвращает результат date_time_period с аргументами f.type, f.value * v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает date_time_period(f.type, f.value * v)
```

<a id="sym-1682440"></a>

## boost::locale::date_time_period_set::date_time_period_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 399 · prototype

```
boost::locale::date_time_period_set::date_time_period_set()
```

Явное объявление · строки 399–399

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682441"></a>

## boost::locale::date_time_period_set::date_time_period_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 402 · function

```
boost::locale::date_time_period_set::date_time_period_set(period::period_type f)
```

AST · строки 402–402

```
402 Записывает в basic_[0] значение date_time_period(f)
```

<a id="sym-1682442"></a>

## boost::locale::date_time_period_set::date_time_period_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 405 · function

```
boost::locale::date_time_period_set::date_time_period_set(const date_time_period & fl)
```

AST · строки 405–405

```
405 Записывает в basic_[0] значение fl
```

<a id="sym-1682443"></a>

## boost::locale::date_time_period_set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 408 · function

```
void boost::locale::date_time_period_set::add(date_time_period f)
```

AST · строки 408–415

```
410 Объявляет — const size_t n = size();
411 Если (n < basic_.size())
412   Записывает в basic_[n] значение f
413 Иначе
414   Вызывает periods_.push_back(f)
```

<a id="sym-1682444"></a>

## boost::locale::date_time_period_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 418 · function

```
size_t boost::locale::date_time_period_set::size() const
```

AST · строки 418–425

```
420 Цикл — for(size_t i = 0; i < basic_.size(); ++i)
421   Если (basic_[i].type == period::period_type())
422     Возвращает i
424 Возвращает basic_.size() + periods_.size()
```

<a id="sym-1682445"></a>

## boost::locale::date_time_period_set::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 428 · function

```
const date_time_period & boost::locale::date_time_period_set::operator [](size_t n) const
```

Границы Ctags · строки 428–436

```
430 Если (n >= size())
431   Выбрасывает исключение — throw std::out_of_range("Invalid index to date_time_period");
432 Если (n < basic_.size())
433   Возвращает basic_[n]
434 Иначе
435   Возвращает periods_[n - basic_.size()]
```

<a id="sym-1682446"></a>

## boost::locale::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 444 · function

```
date_time_period_set boost::locale::operator +(const date_time_period_set & a,const date_time_period_set & b)
```

AST · строки 444–450

```
446 Объявляет — date_time_period_set s(a);
447 Цикл — for(unsigned i = 0; i < b.size(); i++)
448   Вызывает s.add(b[i])
449 Возвращает s
```

<a id="sym-1682447"></a>

## boost::locale::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 453 · function

```
date_time_period_set boost::locale::operator -(const date_time_period_set & a,const date_time_period_set & b)
```

AST · строки 453–459

```
455 Объявляет — date_time_period_set s(a);
456 Цикл — for(unsigned i = 0; i < b.size(); i++)
457   Вызывает s.add(-b[i])
458 Возвращает s
```

<a id="sym-1682448"></a>

## boost::locale::calendar::calendar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 472 · prototype

```
boost::locale::calendar::calendar(std::ios_base & ios)
```

Комментарий исходника

```
Create calendar taking locale and timezone information from ios_base instance.

\throws std::bad_cast: \a ios does not have a locale with installed \ref calendar_facet
facet installed
```

<a id="sym-1682449"></a>

## boost::locale::calendar::calendar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 477 · prototype

```
boost::locale::calendar::calendar(const std::locale & l,const std::string & zone)
```

Комментарий исходника

```
Create calendar with locale \a l and time_zone \a zone

\throws std::bad_cast: \a l does not have \ref calendar_facet facet installed
```

<a id="sym-1682450"></a>

## boost::locale::calendar::calendar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 482 · prototype

```
boost::locale::calendar::calendar(const std::locale & l)
```

Комментарий исходника

```
Create calendar with locale \a l and default timezone

\throws std::bad_cast: \a l does not have \ref calendar_facet facet installed
```

<a id="sym-1682451"></a>

## boost::locale::calendar::calendar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 488 · prototype

```
boost::locale::calendar::calendar(const std::string & zone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682452"></a>

## boost::locale::calendar::calendar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 493 · prototype

```
boost::locale::calendar::calendar()
```

Комментарий исходника

```
Create calendar with default locale and timezone

\throws std::bad_cast: global locale does not have \ref calendar_facet facet installed
```

<a id="sym-1682453"></a>

## boost::locale::calendar::~calendar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 494 · prototype

```
boost::locale::calendar::~calendar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682454"></a>

## boost::locale::calendar::calendar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 497 · prototype

```
boost::locale::calendar::calendar(const calendar & other)
```

Комментарий исходника

```
copy calendar
```

<a id="sym-1682455"></a>

## boost::locale::calendar::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 499 · prototype

```
calendar & boost::locale::calendar::operator =(const calendar & other)
```

Комментарий исходника

```
assign calendar
```

<a id="sym-1682456"></a>

## boost::locale::calendar::minimum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 502 · prototype

```
int boost::locale::calendar::minimum(period::period_type f) const
```

Комментарий исходника

```
Get minimum value for period f, For example for period::day it is 1.
```

<a id="sym-1682457"></a>

## boost::locale::calendar::greatest_minimum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 505 · prototype

```
int boost::locale::calendar::greatest_minimum(period::period_type f) const
```

Комментарий исходника

```
Get greatest possible minimum value for period f, For example for period::day it is 1, but may be different
for other calendars.
```

<a id="sym-1682458"></a>

## boost::locale::calendar::maximum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 507 · prototype

```
int boost::locale::calendar::maximum(period::period_type f) const
```

Комментарий исходника

```
Get maximum value for period f, For example for Gregorian calendar's maximum period::day it is 31.
```

<a id="sym-1682459"></a>

## boost::locale::calendar::least_maximum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 509 · prototype

```
int boost::locale::calendar::least_maximum(period::period_type f) const
```

Комментарий исходника

```
Get least maximum value for period f, For example for Gregorian calendar's maximum period::day it is 28.
```

<a id="sym-1682460"></a>

## boost::locale::calendar::first_day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 512 · prototype

```
int boost::locale::calendar::first_day_of_week() const
```

Комментарий исходника

```
Get first day of week for specific calendar, for example for US it is 1 - Sunday for France it is 2 - Monday
```

<a id="sym-1682461"></a>

## boost::locale::calendar::get_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 515 · prototype

```
const std::locale & boost::locale::calendar::get_locale() const
```

Комментарий исходника

```
get calendar's locale
```

<a id="sym-1682462"></a>

## boost::locale::calendar::get_time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 517 · prototype

```
const std::string & boost::locale::calendar::get_time_zone() const
```

Комментарий исходника

```
get calendar's time zone
```

<a id="sym-1682463"></a>

## boost::locale::calendar::is_gregorian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 520 · prototype

```
bool boost::locale::calendar::is_gregorian() const
```

Комментарий исходника

```
Check if the calendar is Gregorian
```

<a id="sym-1682464"></a>

## boost::locale::calendar::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 523 · prototype

```
bool boost::locale::calendar::operator ==(const calendar & other) const
```

Комментарий исходника

```
Compare calendars for equivalence: i.e. calendar types, time zones etc.
```

<a id="sym-1682465"></a>

## boost::locale::calendar::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 525 · prototype

```
bool boost::locale::calendar::operator !=(const calendar & other) const
```

Комментарий исходника

```
Opposite of ==
```

<a id="sym-1682466"></a>

## boost::locale::date_time::date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 563 · prototype

```
boost::locale::date_time::date_time()
```

Комментарий исходника

```
Default constructor, uses default calendar initialized date_time object to current time.

\throws std::bad_cast: Global locale does not have \ref calendar_facet facet installed
```

<a id="sym-1682467"></a>

## boost::locale::date_time::date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 566 · prototype

```
boost::locale::date_time::date_time(const date_time & other)
```

Комментарий исходника

```
Copy a date_time
```

<a id="sym-1682468"></a>

## boost::locale::date_time::date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 568 · prototype

```
boost::locale::date_time::date_time(date_time &&)
```

Явное объявление · строки 568–568

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682469"></a>

## boost::locale::date_time::date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 571 · prototype

```
boost::locale::date_time::date_time(const date_time & other,const date_time_period_set & set)
```

Комментарий исходника

```
copy date_time and change some fields according to the \a set
```

<a id="sym-1682470"></a>

## boost::locale::date_time::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 574 · prototype

```
date_time & boost::locale::date_time::operator =(const date_time & other)
```

Комментарий исходника

```
assign the date_time
```

<a id="sym-1682471"></a>

## boost::locale::date_time::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 576 · prototype

```
date_time & boost::locale::date_time::operator =(date_time &&)
```

Явное объявление · строки 576–576

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1682472"></a>

## boost::locale::date_time::date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 581 · prototype

```
boost::locale::date_time::date_time(double time)
```

Комментарий исходника

```
Create a date_time object using POSIX time \a time and default calendar

\throws std::bad_cast: Global locale does not have \ref calendar_facet facet installed
```

<a id="sym-1682473"></a>

## boost::locale::date_time::date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 584 · prototype

```
boost::locale::date_time::date_time(double time,const calendar & cal)
```

Комментарий исходника

```
Create a date_time object using POSIX time \a time and calendar \a cal
```

<a id="sym-1682474"></a>

## boost::locale::date_time::date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 587 · prototype

```
boost::locale::date_time::date_time(const calendar & cal)
```

Комментарий исходника

```
Create a date_time object using calendar \a cal and initializes it to current time.
```

<a id="sym-1682475"></a>

## boost::locale::date_time::date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 592 · prototype

```
boost::locale::date_time::date_time(const date_time_period_set & set)
```

Комментарий исходника

```
Create a date_time object using default calendar and define values given in \a set

\throws std::bad_cast: Global locale does not have \ref calendar_facet facet installed
```

<a id="sym-1682476"></a>

## boost::locale::date_time::date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 595 · prototype

```
boost::locale::date_time::date_time(const date_time_period_set & set,const calendar & cal)
```

Комментарий исходника

```
Create a date_time object using calendar \a cal and define values given in \a set
```

<a id="sym-1682477"></a>

## boost::locale::date_time::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 598 · prototype

```
date_time & boost::locale::date_time::operator =(const date_time_period_set & f)
```

Комментарий исходника

```
assign values to various periods in set \a f
```

<a id="sym-1682478"></a>

## boost::locale::date_time::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 601 · prototype

```
void boost::locale::date_time::set(period::period_type f,int v)
```

Комментарий исходника

```
set specific period \a f value to \a v
```

<a id="sym-1682479"></a>

## boost::locale::date_time::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 604 · prototype

```
int boost::locale::date_time::get(period::period_type f) const
```

Комментарий исходника

```
get specific period \a f value
```

<a id="sym-1682480"></a>

## boost::locale::date_time::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 606 · function

```
int boost::locale::date_time::operator /(period::period_type f) const
```

Возвращает результат get с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–606

```
606 Возвращает get(f)
```

<a id="sym-1682481"></a>

## boost::locale::date_time::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 609 · function

```
date_time boost::locale::date_time::operator +(period::period_type f) const
```

AST · строки 609–609

```
609 Возвращает *this + date_time_period(f)
```

<a id="sym-1682482"></a>

## boost::locale::date_time::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 611 · function

```
date_time boost::locale::date_time::operator -(period::period_type f) const
```

AST · строки 611–611

```
611 Возвращает *this - date_time_period(f)
```

<a id="sym-1682483"></a>

## boost::locale::date_time::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 613 · function

```
date_time & boost::locale::date_time::operator +=(period::period_type f)
```

Границы Ctags · строки 613–613

```
613 Возвращает *this += date_time_period(f)
```

<a id="sym-1682484"></a>

## boost::locale::date_time::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 615 · function

```
date_time & boost::locale::date_time::operator -=(period::period_type f)
```

Границы Ctags · строки 615–615

```
615 Возвращает *this -= date_time_period(f)
```

<a id="sym-1682485"></a>

## boost::locale::date_time::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 618 · function

```
date_time boost::locale::date_time::operator <<(period::period_type f) const
```

AST · строки 618–618

```
618 Возвращает *this << date_time_period(f)
```

<a id="sym-1682486"></a>

## boost::locale::date_time::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 620 · function

```
date_time boost::locale::date_time::operator >>(period::period_type f) const
```

AST · строки 620–620

```
620 Возвращает *this >> date_time_period(f)
```

<a id="sym-1682487"></a>

## boost::locale::date_time::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 622 · function

```
date_time & boost::locale::date_time::operator <<=(period::period_type f)
```

Границы Ctags · строки 622–622

```
622 Возвращает *this <<= date_time_period(f)
```

<a id="sym-1682488"></a>

## boost::locale::date_time::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 624 · function

```
date_time & boost::locale::date_time::operator >>=(period::period_type f)
```

Границы Ctags · строки 624–624

```
624 Возвращает *this >>= date_time_period(f)
```

<a id="sym-1682489"></a>

## boost::locale::date_time::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 627 · prototype

```
date_time boost::locale::date_time::operator +(const date_time_period & v) const
```

Комментарий исходника

```
add date_time_period to the current date_time
```

<a id="sym-1682490"></a>

## boost::locale::date_time::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 629 · prototype

```
date_time boost::locale::date_time::operator -(const date_time_period & v) const
```

Комментарий исходника

```
subtract date_time_period from the current date_time
```

<a id="sym-1682491"></a>

## boost::locale::date_time::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 631 · prototype

```
date_time & boost::locale::date_time::operator +=(const date_time_period & v)
```

Комментарий исходника

```
add date_time_period to the current date_time
```

<a id="sym-1682492"></a>

## boost::locale::date_time::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 633 · prototype

```
date_time & boost::locale::date_time::operator -=(const date_time_period & v)
```

Комментарий исходника

```
subtract date_time_period from the current date_time
```

<a id="sym-1682493"></a>

## boost::locale::date_time::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 636 · prototype

```
date_time boost::locale::date_time::operator <<(const date_time_period & v) const
```

Комментарий исходника

```
roll current date_time forward by date_time_period v
```

<a id="sym-1682494"></a>

## boost::locale::date_time::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 638 · prototype

```
date_time boost::locale::date_time::operator >>(const date_time_period & v) const
```

Комментарий исходника

```
roll current date_time backward by date_time_period v
```

<a id="sym-1682495"></a>

## boost::locale::date_time::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 640 · prototype

```
date_time & boost::locale::date_time::operator <<=(const date_time_period & v)
```

Комментарий исходника

```
roll current date_time forward by date_time_period v
```

<a id="sym-1682496"></a>

## boost::locale::date_time::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 642 · prototype

```
date_time & boost::locale::date_time::operator >>=(const date_time_period & v)
```

Комментарий исходника

```
roll current date_time backward by date_time_period v
```

<a id="sym-1682497"></a>

## boost::locale::date_time::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 645 · prototype

```
date_time boost::locale::date_time::operator +(const date_time_period_set & v) const
```

Комментарий исходника

```
add date_time_period_set v to the current date_time
```

<a id="sym-1682498"></a>

## boost::locale::date_time::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 647 · prototype

```
date_time boost::locale::date_time::operator -(const date_time_period_set & v) const
```

Комментарий исходника

```
subtract date_time_period_set v from the current date_time
```

<a id="sym-1682499"></a>

## boost::locale::date_time::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 649 · prototype

```
date_time & boost::locale::date_time::operator +=(const date_time_period_set & v)
```

Комментарий исходника

```
add date_time_period_set v to the current date_time
```

<a id="sym-1682500"></a>

## boost::locale::date_time::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 651 · prototype

```
date_time & boost::locale::date_time::operator -=(const date_time_period_set & v)
```

Комментарий исходника

```
subtract date_time_period_set v from the current date_time
```

<a id="sym-1682501"></a>

## boost::locale::date_time::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 654 · prototype

```
date_time boost::locale::date_time::operator <<(const date_time_period_set & v) const
```

Комментарий исходника

```
roll current date_time forward by date_time_period_set v
```

<a id="sym-1682502"></a>

## boost::locale::date_time::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 656 · prototype

```
date_time boost::locale::date_time::operator >>(const date_time_period_set & v) const
```

Комментарий исходника

```
roll current date_time backward by date_time_period_set v
```

<a id="sym-1682503"></a>

## boost::locale::date_time::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 658 · prototype

```
date_time & boost::locale::date_time::operator <<=(const date_time_period_set & v)
```

Комментарий исходника

```
roll current date_time forward by date_time_period_set v
```

<a id="sym-1682504"></a>

## boost::locale::date_time::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 660 · prototype

```
date_time & boost::locale::date_time::operator >>=(const date_time_period_set & v)
```

Комментарий исходника

```
roll current date_time backward by date_time_period_set v
```

<a id="sym-1682505"></a>

## boost::locale::date_time::time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 665 · prototype

```
double boost::locale::date_time::time() const
```

Комментарий исходника

```
Get POSIX time

The POSIX time is number of seconds since January 1st, 1970 00:00 UTC, ignoring leap seconds.
```

<a id="sym-1682506"></a>

## boost::locale::date_time::time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 670 · prototype

```
void boost::locale::date_time::time(double v)
```

Комментарий исходника

```
Set POSIX time

The POSIX time is number of seconds since January 1st, 1970 00:00 UTC, ignoring leap seconds.
This time can be fetched from Operating system clock using C function time, gettimeofday and others.
```

<a id="sym-1682507"></a>

## boost::locale::date_time::timezone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 673 · prototype

```
std::string boost::locale::date_time::timezone() const
```

Комментарий исходника

```
Get the name of the associated timezone
```

<a id="sym-1682508"></a>

## boost::locale::date_time::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 676 · prototype

```
bool boost::locale::date_time::operator ==(const date_time & other) const
```

Комментарий исходника

```
compare date_time in the timeline (ignores difference in calendar, timezone etc)
```

<a id="sym-1682509"></a>

## boost::locale::date_time::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 678 · prototype

```
bool boost::locale::date_time::operator !=(const date_time & other) const
```

Комментарий исходника

```
compare date_time in the timeline (ignores difference in calendar, timezone etc)
```

<a id="sym-1682510"></a>

## boost::locale::date_time::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 680 · prototype

```
bool boost::locale::date_time::operator <(const date_time & other) const
```

Комментарий исходника

```
compare date_time in the timeline (ignores difference in calendar, timezone etc)
```

<a id="sym-1682511"></a>

## boost::locale::date_time::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 682 · prototype

```
bool boost::locale::date_time::operator >(const date_time & other) const
```

Комментарий исходника

```
compare date_time in the timeline (ignores difference in calendar, timezone etc)
```

<a id="sym-1682512"></a>

## boost::locale::date_time::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 684 · prototype

```
bool boost::locale::date_time::operator <=(const date_time & other) const
```

Комментарий исходника

```
compare date_time in the timeline (ignores difference in calendar, timezone etc)
```

<a id="sym-1682513"></a>

## boost::locale::date_time::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 686 · prototype

```
bool boost::locale::date_time::operator >=(const date_time & other) const
```

Комментарий исходника

```
compare date_time in the timeline (ignores difference in calendar, timezone etc)
```

<a id="sym-1682514"></a>

## boost::locale::date_time::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 689 · prototype

```
void boost::locale::date_time::swap(date_time & other)
```

Комментарий исходника

```
swaps two dates - efficient, does not throw
```

<a id="sym-1682515"></a>

## boost::locale::date_time::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 692 · prototype

```
int boost::locale::date_time::difference(const date_time & other,period::period_type f) const
```

Комментарий исходника

```
calculate the distance from this date_time to \a other in terms of periods \a f
```

<a id="sym-1682516"></a>

## boost::locale::date_time::minimum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 695 · prototype

```
int boost::locale::date_time::minimum(period::period_type f) const
```

Комментарий исходника

```
Get minimal possible value for *this time point for a period \a f.
```

<a id="sym-1682517"></a>

## boost::locale::date_time::maximum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 698 · prototype

```
int boost::locale::date_time::maximum(period::period_type f) const
```

Комментарий исходника

```
Get minimal possible value for *this time point for a period \a f. For example
in February maximum(day) may be 28 or 29, in January maximum(day)==31
```

<a id="sym-1682518"></a>

## boost::locale::date_time::is_in_daylight_saving_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 701 · prototype

```
bool boost::locale::date_time::is_in_daylight_saving_time() const
```

Комментарий исходника

```
Check if *this time point is in daylight saving time
```

<a id="sym-1682519"></a>

## boost::locale::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 707 · function

```
void boost::locale::swap(date_time & left,date_time & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 707–710

```
709 Вызывает left.swap(right)
```

<a id="sym-1682520"></a>

## boost::locale::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 724 · function

```
std::basic_ostream<CharType> & boost::locale::operator <<(std::basic_ostream<CharType> & out,const date_time & t)
```

Границы Ctags · строки 724–737

```
726 Объявляет — const double time_point = t.time();
727 Объявляет — ios_info& info = ios_info::get(out);
728 Объявляет — const uint64_t display_flags = info.display_flags();
729 Если (as::detail::is_datetime_display_flags(display_flags))
730   Операция — out << time_point
731 Иначе
732   Вызывает info.display_flags(flags::datetime)
733   Операция — out << time_point
734   Вызывает info.display_flags(display_flags)
736 Возвращает out
```

<a id="sym-1682521"></a>

## boost::locale::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 743 · function

```
std::basic_istream<CharType> & boost::locale::operator >>(std::basic_istream<CharType> & in,date_time & t)
```

Границы Ctags · строки 743–757

```
745 Объявляет — double v;
746 Объявляет — const uint64_t display_flags = ios_info::get(in).display_flags();
747 Если (as::detail::is_datetime_display_flags(display_flags))
748   Операция — in >> v
749 Иначе
750   Вызывает ios_info::get(in).display_flags(flags::datetime)
751   Операция — in >> v
752   Вызывает ios_info::get(in).display_flags(display_flags)
754 Если (!in.fail())
755   Вызывает t.time(v)
756 Возвращает in
```

<a id="sym-1682522"></a>

## boost::locale::date_time_duration::date_time_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 774 · function

```
boost::locale::date_time_duration::date_time_duration(const date_time & first,const date_time & second)
```

AST · строки 774–774

```
774 Инициализирует — : s_(first), e_(second)
774 Пустое тело функции.
```

<a id="sym-1682523"></a>

## boost::locale::date_time_duration::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 777 · function

```
int boost::locale::date_time_duration::get(period::period_type f) const
```

AST · строки 777–777

```
777 Возвращает start().difference(end(), f)
```

<a id="sym-1682524"></a>

## boost::locale::date_time_duration::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 779 · function

```
int boost::locale::date_time_duration::operator /(period::period_type f) const
```

AST · строки 779–779

```
779 Возвращает start().difference(end(), f)
```

<a id="sym-1682525"></a>

## boost::locale::date_time_duration::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 782 · function

```
const date_time & boost::locale::date_time_duration::start() const
```

Границы Ctags · строки 782–782

```
782 Возвращает s_
```

<a id="sym-1682526"></a>

## boost::locale::date_time_duration::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 784 · function

```
const date_time & boost::locale::date_time_duration::end() const
```

Границы Ctags · строки 784–784

```
784 Возвращает e_
```

<a id="sym-1682527"></a>

## boost::locale::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 796 · function

```
date_time_duration boost::locale::operator -(const date_time & later,const date_time & earlier)
```

Возвращает результат date_time_duration с аргументами earlier, later. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 796–799

```
798 Возвращает date_time_duration(earlier, later)
```

<a id="sym-1682528"></a>

## boost::locale::period::era

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 803 · function

```
int boost::locale::period::era(const date_time & dt)
```

AST · строки 803–806

```
805 Возвращает dt.get(era())
```

<a id="sym-1682529"></a>

## boost::locale::period::year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 809 · function

```
int boost::locale::period::year(const date_time & dt)
```

AST · строки 809–812

```
811 Возвращает dt.get(year())
```

<a id="sym-1682530"></a>

## boost::locale::period::extended_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 815 · function

```
int boost::locale::period::extended_year(const date_time & dt)
```

AST · строки 815–818

```
817 Возвращает dt.get(extended_year())
```

<a id="sym-1682531"></a>

## boost::locale::period::month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 820 · function

```
int boost::locale::period::month(const date_time & dt)
```

AST · строки 820–823

```
822 Возвращает dt.get(month())
```

<a id="sym-1682532"></a>

## boost::locale::period::day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 825 · function

```
int boost::locale::period::day(const date_time & dt)
```

AST · строки 825–828

```
827 Возвращает dt.get(day())
```

<a id="sym-1682533"></a>

## boost::locale::period::day_of_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 830 · function

```
int boost::locale::period::day_of_year(const date_time & dt)
```

AST · строки 830–833

```
832 Возвращает dt.get(day_of_year())
```

<a id="sym-1682534"></a>

## boost::locale::period::day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 840 · function

```
int boost::locale::period::day_of_week(const date_time & dt)
```

AST · строки 840–843

```
842 Возвращает dt.get(day_of_week())
```

<a id="sym-1682535"></a>

## boost::locale::period::day_of_week_in_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 847 · function

```
int boost::locale::period::day_of_week_in_month(const date_time & dt)
```

AST · строки 847–850

```
849 Возвращает dt.get(day_of_week_in_month())
```

<a id="sym-1682536"></a>

## boost::locale::period::day_of_week_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 853 · function

```
int boost::locale::period::day_of_week_local(const date_time & dt)
```

AST · строки 853–856

```
855 Возвращает dt.get(day_of_week_local())
```

<a id="sym-1682537"></a>

## boost::locale::period::hour

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 858 · function

```
int boost::locale::period::hour(const date_time & dt)
```

AST · строки 858–861

```
860 Возвращает dt.get(hour())
```

<a id="sym-1682538"></a>

## boost::locale::period::hour_12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 863 · function

```
int boost::locale::period::hour_12(const date_time & dt)
```

AST · строки 863–866

```
865 Возвращает dt.get(hour_12())
```

<a id="sym-1682539"></a>

## boost::locale::period::am_pm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 868 · function

```
int boost::locale::period::am_pm(const date_time & dt)
```

AST · строки 868–871

```
870 Возвращает dt.get(am_pm())
```

<a id="sym-1682540"></a>

## boost::locale::period::minute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 873 · function

```
int boost::locale::period::minute(const date_time & dt)
```

AST · строки 873–876

```
875 Возвращает dt.get(minute())
```

<a id="sym-1682541"></a>

## boost::locale::period::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 878 · function

```
int boost::locale::period::second(const date_time & dt)
```

AST · строки 878–881

```
880 Возвращает dt.get(second())
```

<a id="sym-1682542"></a>

## boost::locale::period::week_of_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 883 · function

```
int boost::locale::period::week_of_year(const date_time & dt)
```

AST · строки 883–886

```
885 Возвращает dt.get(week_of_year())
```

<a id="sym-1682543"></a>

## boost::locale::period::week_of_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 888 · function

```
int boost::locale::period::week_of_month(const date_time & dt)
```

AST · строки 888–891

```
890 Возвращает dt.get(week_of_month())
```

<a id="sym-1682544"></a>

## boost::locale::period::first_day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 894 · function

```
int boost::locale::period::first_day_of_week(const date_time & dt)
```

AST · строки 894–897

```
896 Возвращает dt.get(first_day_of_week())
```

<a id="sym-1682545"></a>

## boost::locale::period::era

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 901 · function

```
int boost::locale::period::era(const date_time_duration & dt)
```

AST · строки 901–904

```
903 Возвращает dt.get(era())
```

<a id="sym-1682546"></a>

## boost::locale::period::year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 906 · function

```
int boost::locale::period::year(const date_time_duration & dt)
```

AST · строки 906–909

```
908 Возвращает dt.get(year())
```

<a id="sym-1682547"></a>

## boost::locale::period::extended_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 912 · function

```
int boost::locale::period::extended_year(const date_time_duration & dt)
```

AST · строки 912–915

```
914 Возвращает dt.get(extended_year())
```

<a id="sym-1682548"></a>

## boost::locale::period::month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 917 · function

```
int boost::locale::period::month(const date_time_duration & dt)
```

AST · строки 917–920

```
919 Возвращает dt.get(month())
```

<a id="sym-1682549"></a>

## boost::locale::period::day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 922 · function

```
int boost::locale::period::day(const date_time_duration & dt)
```

AST · строки 922–925

```
924 Возвращает dt.get(day())
```

<a id="sym-1682550"></a>

## boost::locale::period::day_of_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 927 · function

```
int boost::locale::period::day_of_year(const date_time_duration & dt)
```

AST · строки 927–930

```
929 Возвращает dt.get(day_of_year())
```

<a id="sym-1682551"></a>

## boost::locale::period::day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 932 · function

```
int boost::locale::period::day_of_week(const date_time_duration & dt)
```

AST · строки 932–935

```
934 Возвращает dt.get(day_of_week())
```

<a id="sym-1682552"></a>

## boost::locale::period::day_of_week_in_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 938 · function

```
int boost::locale::period::day_of_week_in_month(const date_time_duration & dt)
```

AST · строки 938–941

```
940 Возвращает dt.get(day_of_week_in_month())
```

<a id="sym-1682553"></a>

## boost::locale::period::day_of_week_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 943 · function

```
int boost::locale::period::day_of_week_local(const date_time_duration & dt)
```

AST · строки 943–946

```
945 Возвращает dt.get(day_of_week_local())
```

<a id="sym-1682554"></a>

## boost::locale::period::hour

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 948 · function

```
int boost::locale::period::hour(const date_time_duration & dt)
```

AST · строки 948–951

```
950 Возвращает dt.get(hour())
```

<a id="sym-1682555"></a>

## boost::locale::period::hour_12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 953 · function

```
int boost::locale::period::hour_12(const date_time_duration & dt)
```

AST · строки 953–956

```
955 Возвращает dt.get(hour_12())
```

<a id="sym-1682556"></a>

## boost::locale::period::am_pm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 958 · function

```
int boost::locale::period::am_pm(const date_time_duration & dt)
```

AST · строки 958–961

```
960 Возвращает dt.get(am_pm())
```

<a id="sym-1682557"></a>

## boost::locale::period::minute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 963 · function

```
int boost::locale::period::minute(const date_time_duration & dt)
```

AST · строки 963–966

```
965 Возвращает dt.get(minute())
```

<a id="sym-1682558"></a>

## boost::locale::period::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 968 · function

```
int boost::locale::period::second(const date_time_duration & dt)
```

AST · строки 968–971

```
970 Возвращает dt.get(second())
```

<a id="sym-1682559"></a>

## boost::locale::period::week_of_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 973 · function

```
int boost::locale::period::week_of_year(const date_time_duration & dt)
```

AST · строки 973–976

```
975 Возвращает dt.get(week_of_year())
```

<a id="sym-1682560"></a>

## boost::locale::period::week_of_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 978 · function

```
int boost::locale::period::week_of_month(const date_time_duration & dt)
```

AST · строки 978–981

```
980 Возвращает dt.get(week_of_month())
```

<a id="sym-1682561"></a>

## boost::locale::period::first_day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time.hpp, строка 983 · function

```
int boost::locale::period::first_day_of_week(const date_time_duration & dt)
```

AST · строки 983–986

```
985 Возвращает dt.get(first_day_of_week())
```

<a id="sym-1682562"></a>

## boost::locale::period::period_type::period_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 69 · function

```
boost::locale::period::period_type::period_type(marks::period_mark m=marks::invalid)
```

AST · строки 69–69

```
69 Инициализирует — : mark_(m)
69 Пустое тело функции.
```

<a id="sym-1682563"></a>

## boost::locale::period::period_type::mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 72 · function

```
marks::period_mark boost::locale::period::period_type::mark() const
```

AST · строки 72–72

```
72 Возвращает mark_
```

<a id="sym-1682564"></a>

## boost::locale::period::period_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 75 · function

```
bool boost::locale::period::period_type::operator ==(const period_type & other) const
```

AST · строки 75–75

```
75 Возвращает mark() == other.mark()
```

<a id="sym-1682565"></a>

## boost::locale::period::period_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 77 · function

```
bool boost::locale::period::period_type::operator !=(const period_type & other) const
```

AST · строки 77–77

```
77 Возвращает mark() != other.mark()
```

<a id="sym-1682566"></a>

## boost::locale::abstract_calendar::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 122 · prototype

```
abstract_calendar * boost::locale::abstract_calendar::clone() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682567"></a>

## boost::locale::abstract_calendar::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 132 · prototype

```
void boost::locale::abstract_calendar::set_value(period::marks::period_mark m,int value)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682568"></a>

## boost::locale::abstract_calendar::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 135 · prototype

```
void boost::locale::abstract_calendar::normalize()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682569"></a>

## boost::locale::abstract_calendar::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 138 · prototype

```
int boost::locale::abstract_calendar::get_value(period::marks::period_mark m,value_type v) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682570"></a>

## boost::locale::abstract_calendar::set_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 141 · prototype

```
void boost::locale::abstract_calendar::set_time(const posix_time & p)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682571"></a>

## boost::locale::abstract_calendar::get_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 143 · prototype

```
posix_time boost::locale::abstract_calendar::get_time() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682572"></a>

## boost::locale::abstract_calendar::get_time_ms

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 145 · prototype

```
double boost::locale::abstract_calendar::get_time_ms() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682573"></a>

## boost::locale::abstract_calendar::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 148 · prototype

```
void boost::locale::abstract_calendar::set_option(calendar_option_type opt,int v)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682574"></a>

## boost::locale::abstract_calendar::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 150 · prototype

```
int boost::locale::abstract_calendar::get_option(calendar_option_type opt) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682575"></a>

## boost::locale::abstract_calendar::adjust_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 154 · prototype

```
void boost::locale::abstract_calendar::adjust_value(period::marks::period_mark m,update_type u,int difference)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682576"></a>

## boost::locale::abstract_calendar::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 157 · prototype

```
int boost::locale::abstract_calendar::difference(const abstract_calendar & other,period::marks::period_mark m) const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682577"></a>

## boost::locale::abstract_calendar::set_timezone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 160 · prototype

```
void boost::locale::abstract_calendar::set_timezone(const std::string & tz)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682578"></a>

## boost::locale::abstract_calendar::get_timezone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 162 · prototype

```
std::string boost::locale::abstract_calendar::get_timezone() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682579"></a>

## boost::locale::abstract_calendar::same

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 165 · prototype

```
bool boost::locale::abstract_calendar::same(const abstract_calendar * other) const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682580"></a>

## boost::locale::abstract_calendar::~abstract_calendar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 167 · prototype

```
boost::locale::abstract_calendar::~abstract_calendar()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682581"></a>

## boost::locale::calendar_facet::calendar_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 174 · function

```
boost::locale::calendar_facet::calendar_facet(size_t refs=0)
```

AST · строки 174–174

```
174 Инициализирует — : std::locale::facet(refs)
174 Пустое тело функции.
```

<a id="sym-1682582"></a>

## boost::locale::calendar_facet::create_calendar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/date_time_facet.hpp, строка 176 · prototype

```
abstract_calendar * boost::locale::calendar_facet::create_calendar() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682583"></a>

## boost::locale::detail::any_string::base::~base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 22 · prototype

```
boost::locale::detail::any_string::base::~base()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682584"></a>

## boost::locale::detail::any_string::base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 23 · prototype

```
base * boost::locale::detail::any_string::base::clone() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682585"></a>

## boost::locale::detail::any_string::base::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 26 · prototype

```
boost::locale::detail::any_string::base::base()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682586"></a>

## boost::locale::detail::any_string::base::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 27 · prototype

```
boost::locale::detail::any_string::base::base(const base &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682587"></a>

## boost::locale::detail::any_string::base::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 28 · prototype

```
boost::locale::detail::any_string::base::base(base &&)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1682588"></a>

## boost::locale::detail::any_string::base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 29 · prototype

```
base & boost::locale::detail::any_string::base::operator =(const base &)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1682589"></a>

## boost::locale::detail::any_string::base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 30 · prototype

```
base & boost::locale::detail::any_string::base::operator =(base &&)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1682590"></a>

## boost::locale::detail::any_string::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 34 · function

```
boost::locale::detail::any_string::impl::impl(const core::basic_string_view<Char> value)
```

AST · строки 34–34

```
34 Инициализирует — : s(value)
34 Пустое тело функции.
```

<a id="sym-1682591"></a>

## boost::locale::detail::any_string::impl::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 35 · function

```
impl * boost::locale::detail::any_string::impl::clone() const
```

AST · строки 35–35

```
35 Возвращает new impl(*this)
```

<a id="sym-1682592"></a>

## boost::locale::detail::any_string::any_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 42 · prototype

```
boost::locale::detail::any_string::any_string()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682593"></a>

## boost::locale::detail::any_string::any_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 43 · function

```
boost::locale::detail::any_string::any_string(const any_string & other)
```

AST · строки 43–43

```
43 Инициализирует — : s_(other.s_ ? other.s_->clone() : nullptr)
43 Пустое тело функции.
```

<a id="sym-1682594"></a>

## boost::locale::detail::any_string::any_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 44 · prototype

```
boost::locale::detail::any_string::any_string(any_string &&)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682595"></a>

## boost::locale::detail::any_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 45 · function

```
any_string & boost::locale::detail::any_string::operator =(any_string other)
```

Границы Ctags · строки 45–49

```
47 Вызывает s_.swap(other.s_)
48 Возвращает *this
```

<a id="sym-1682596"></a>

## boost::locale::detail::any_string::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 52 · function

```
void boost::locale::detail::any_string::set(const core::basic_string_view<Char> s)
```

AST · строки 52–56

```
54 Вызывает BOOST_ASSERT(!s.empty())
55 Вызывает s_.reset(new impl<Char>(s))
```

<a id="sym-1682597"></a>

## boost::locale::detail::any_string::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/any_string.hpp, строка 59 · function

```
std::basic_string<Char> boost::locale::detail::any_string::get() const
```

AST · строки 59–64

```
61 Если (!s_)
62   Выбрасывает исключение — throw std::bad_cast();
63 Возвращает dynamic_cast<const impl<Char>&>(*s_).s
```

<a id="sym-1682598"></a>

## boost::locale::conv::detail::charset_converter::~charset_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/encoding.hpp, строка 25 · prototype

```
boost::locale::conv::detail::charset_converter::~charset_converter()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682599"></a>

## boost::locale::conv::detail::charset_converter::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/encoding.hpp, строка 26 · prototype

```
string_type boost::locale::conv::detail::charset_converter::convert(const CharIn * begin,const CharIn * end)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682600"></a>

## boost::locale::conv::detail::charset_converter::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/encoding.hpp, строка 27 · function

```
string_type boost::locale::conv::detail::charset_converter::convert(const core::basic_string_view<CharIn> text)
```

AST · строки 27–30

```
29 Возвращает convert(text.data(), text.data() + text.length())
```

<a id="sym-1682601"></a>

## boost::locale::conv::detail::make_utf_encoder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/encoding.hpp, строка 45 · prototype

```
BOOST_LOCALE_DECL std::unique_ptr<utf_encoder<Char>> boost::locale::conv::detail::make_utf_encoder(const std::string & charset,method_type how,conv_backend impl=conv_backend::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682602"></a>

## boost::locale::conv::detail::make_utf_decoder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/encoding.hpp, строка 48 · prototype

```
BOOST_LOCALE_DECL std::unique_ptr<utf_decoder<Char>> boost::locale::conv::detail::make_utf_decoder(const std::string & charset,method_type how,conv_backend impl=conv_backend::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682603"></a>

## boost::locale::conv::detail::make_narrow_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/detail/encoding.hpp, строка 50 · prototype

```
BOOST_LOCALE_DECL std::unique_ptr<narrow_converter> boost::locale::conv::detail::make_narrow_converter(const std::string & src_encoding,const std::string & target_encoding,method_type how,conv_backend impl=conv_backend::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682604"></a>

## boost::locale::conv::to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 40 · prototype

```
BOOST_LOCALE_DECL std::basic_string<CharType> boost::locale::conv::to_utf(const char * begin,const char * end,const std::string & charset,method_type how=default_method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682605"></a>

## boost::locale::conv::from_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 48 · prototype

```
BOOST_LOCALE_DECL std::string boost::locale::conv::from_utf(const CharType * begin,const CharType * end,const std::string & charset,method_type how=default_method)
```

Комментарий исходника

```
convert UTF text in range [begin,end) to text encoded with \a charset according to policy \a how

\throws invalid_charset_error: Character set is not supported
\throws conversion_error: Conversion failed (e.g. \a how is \c stop and any character cannot be
encoded or decoded)
```

<a id="sym-1682606"></a>

## boost::locale::conv::to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 60 · function

```
std::basic_string<CharType> boost::locale::conv::to_utf(const std::string & text,const std::string & charset,method_type how=default_method)
```

AST · строки 60–63

```
62 Возвращает to_utf<CharType>(text.c_str(), text.c_str() + text.size(), charset, how)
```

<a id="sym-1682607"></a>

## boost::locale::conv::to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 72 · function

```
std::basic_string<CharType> boost::locale::conv::to_utf(const char * text,const std::string & charset,method_type how=default_method)
```

AST · строки 72–75

```
74 Возвращает to_utf<CharType>(text, util::str_end(text), charset, how)
```

<a id="sym-1682608"></a>

## boost::locale::conv::to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 86 · function

```
std::basic_string<CharType> boost::locale::conv::to_utf(const char * begin,const char * end,const std::locale & loc,method_type how=default_method)
```

AST · строки 86–89

```
88 Возвращает to_utf<CharType>(begin, end, std::use_facet<info>(loc).encoding(), how)
```

<a id="sym-1682609"></a>

## boost::locale::conv::to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 99 · function

```
std::basic_string<CharType> boost::locale::conv::to_utf(const std::string & text,const std::locale & loc,method_type how=default_method)
```

AST · строки 99–102

```
101 Возвращает to_utf<CharType>(text, std::use_facet<info>(loc).encoding(), how)
```

<a id="sym-1682610"></a>

## boost::locale::conv::to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 111 · function

```
std::basic_string<CharType> boost::locale::conv::to_utf(const char * text,const std::locale & loc,method_type how=default_method)
```

AST · строки 111–114

```
113 Возвращает to_utf<CharType>(text, std::use_facet<info>(loc).encoding(), how)
```

<a id="sym-1682611"></a>

## boost::locale::conv::from_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 123 · function

```
std::string boost::locale::conv::from_utf(const std::basic_string<CharType> & text,const std::string & charset,method_type how=default_method)
```

AST · строки 123–126

```
125 Возвращает from_utf(text.c_str(), text.c_str() + text.size(), charset, how)
```

<a id="sym-1682612"></a>

## boost::locale::conv::from_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 134 · function

```
std::string boost::locale::conv::from_utf(const CharType * text,const std::string & charset,method_type how=default_method)
```

AST · строки 134–137

```
136 Возвращает from_utf(text, util::str_end(text), charset, how)
```

<a id="sym-1682613"></a>

## boost::locale::conv::from_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 147 · function

```
std::string boost::locale::conv::from_utf(const CharType * begin,const CharType * end,const std::locale & loc,method_type how=default_method)
```

AST · строки 147–150

```
149 Возвращает from_utf(begin, end, std::use_facet<info>(loc).encoding(), how)
```

<a id="sym-1682614"></a>

## boost::locale::conv::from_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 160 · function

```
std::string boost::locale::conv::from_utf(const std::basic_string<CharType> & text,const std::locale & loc,method_type how=default_method)
```

AST · строки 160–163

```
162 Возвращает from_utf(text, std::use_facet<info>(loc).encoding(), how)
```

<a id="sym-1682615"></a>

## boost::locale::conv::from_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 172 · function

```
std::string boost::locale::conv::from_utf(const CharType * text,const std::locale & loc,method_type how=default_method)
```

AST · строки 172–175

```
174 Возвращает from_utf(text, std::use_facet<info>(loc).encoding(), how)
```

<a id="sym-1682616"></a>

## boost::locale::conv::between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 184 · prototype

```
BOOST_LOCALE_DECL std::string boost::locale::conv::between(const char * begin,const char * end,const std::string & to_encoding,const std::string & from_encoding,method_type how=default_method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682617"></a>

## boost::locale::conv::between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 196 · function

```
std::string boost::locale::conv::between(const char * text,const std::string & to_encoding,const std::string & from_encoding,method_type how=default_method)
```

AST · строки 196–202

```
201 Возвращает between(text, util::str_end(text), to_encoding, from_encoding, how)
```

<a id="sym-1682618"></a>

## boost::locale::conv::between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 210 · function

```
std::string boost::locale::conv::between(const std::string & text,const std::string & to_encoding,const std::string & from_encoding,method_type how=default_method)
```

AST · строки 210–216

```
215 Возвращает between(text.c_str(), text.c_str() + text.size(), to_encoding, from_encoding, how)
```

<a id="sym-1682619"></a>

## boost::locale::conv::utf_encoder::utf_encoder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 233 · function

```
boost::locale::conv::utf_encoder::utf_encoder(const std::string & charset,method_type how=default_method)
```

AST · строки 233–235

```
233 Инициализирует — : impl_(detail::make_utf_encoder<CharType>(charset, how))
235 Пустое тело функции.
```

<a id="sym-1682620"></a>

## boost::locale::conv::utf_encoder::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 240 · function

```
string_type boost::locale::conv::utf_encoder::convert(const char * begin,const char * end) const
```

Возвращает результат impl_->convert с аргументами begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает impl_->convert(begin, end)
```

<a id="sym-1682621"></a>

## boost::locale::conv::utf_encoder::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 244 · function

```
string_type boost::locale::conv::utf_encoder::convert(const core::string_view text) const
```

Возвращает результат impl_->convert с аргументами text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает impl_->convert(text)
```

<a id="sym-1682622"></a>

## boost::locale::conv::utf_encoder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 248 · function

```
string_type boost::locale::conv::utf_encoder::operator ()(const core::string_view text) const
```

Возвращает результат convert с аргументами text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает convert(text)
```

<a id="sym-1682623"></a>

## boost::locale::conv::utf_decoder::utf_decoder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 264 · function

```
boost::locale::conv::utf_decoder::utf_decoder(const std::string & charset,method_type how=default_method)
```

AST · строки 264–266

```
264 Инициализирует — : impl_(detail::make_utf_decoder<CharType>(charset, how))
266 Пустое тело функции.
```

<a id="sym-1682624"></a>

## boost::locale::conv::utf_decoder::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 271 · function

```
std::string boost::locale::conv::utf_decoder::convert(const CharType * begin,const CharType * end) const
```

Возвращает результат impl_->convert с аргументами begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает impl_->convert(begin, end)
```

<a id="sym-1682625"></a>

## boost::locale::conv::utf_decoder::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 275 · function

```
std::string boost::locale::conv::utf_decoder::convert(const stringview_type & text) const
```

Возвращает результат impl_->convert с аргументами text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает impl_->convert(text)
```

<a id="sym-1682626"></a>

## boost::locale::conv::utf_decoder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 279 · function

```
std::string boost::locale::conv::utf_decoder::operator ()(const stringview_type & text) const
```

Возвращает результат convert с аргументами text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает convert(text)
```

<a id="sym-1682627"></a>

## boost::locale::conv::narrow_converter::narrow_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 289 · function

```
boost::locale::conv::narrow_converter::narrow_converter(const std::string & src_encoding,const std::string & target_encoding,method_type how=default_method)
```

AST · строки 289–293

```
291 Инициализирует — : impl_(detail::make_narrow_converter(src_encoding, target_encoding, how))
293 Пустое тело функции.
```

<a id="sym-1682628"></a>

## boost::locale::conv::narrow_converter::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 298 · function

```
std::string boost::locale::conv::narrow_converter::convert(const char * begin,const char * end) const
```

Возвращает результат impl_->convert с аргументами begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает impl_->convert(begin, end)
```

<a id="sym-1682629"></a>

## boost::locale::conv::narrow_converter::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 302 · function

```
std::string boost::locale::conv::narrow_converter::convert(const core::string_view text) const
```

Возвращает результат impl_->convert с аргументами text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает impl_->convert(text)
```

<a id="sym-1682630"></a>

## boost::locale::conv::narrow_converter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding.hpp, строка 306 · function

```
std::string boost::locale::conv::narrow_converter::operator ()(const core::string_view text) const
```

Возвращает результат convert с аргументами text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает convert(text)
```

<a id="sym-1682631"></a>

## boost::locale::conv::conversion_error::conversion_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding_errors.hpp, строка 27 · function

```
boost::locale::conv::conversion_error::conversion_error()
```

AST · строки 27–27

```
27 Инициализирует — : std::runtime_error("Conversion failed")
27 Пустое тело функции.
```

<a id="sym-1682632"></a>

## boost::locale::conv::invalid_charset_error::invalid_charset_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding_errors.hpp, строка 35 · function

```
boost::locale::conv::invalid_charset_error::invalid_charset_error(const std::string & charset)
```

AST · строки 35–37

```
35 Инициализирует — : std::runtime_error("Invalid or unsupported charset: " + charset)
37 Пустое тело функции.
```

<a id="sym-1682633"></a>

## boost::locale::conv::utf_to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding_utf.hpp, строка 34 · function

```
std::basic_string<CharOut,std::char_traits<CharOut>,Alloc> boost::locale::conv::utf_to_utf(const CharIn * begin,const CharIn * end,method_type how=default_method,const Alloc & alloc=Alloc ())
```

AST · строки 34–48

```
36 Объявляет — std::basic_string<CharOut, std::char_traits<CharOut>, Alloc> result(alloc);
37 Вызывает result.reserve(end - begin)
38 Объявляет — auto inserter = std::back_inserter(result);
39 Цикл с условием — while(begin != end)
40   Объявляет — const utf::code_point c = utf::utf_traits<CharIn>::decode(begin, end);
41   Если (c == utf::illegal || c == utf::incomplete)
42     Если (how == stop)
43       Выбрасывает исключение — throw conversion_error();
44   Иначе
45     Вызывает utf::utf_traits<CharOut>::encode(c, inserter)
47 Возвращает result
```

<a id="sym-1682634"></a>

## boost::locale::conv::utf_to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding_utf.hpp, строка 54 · function

```
std::basic_string<CharOut,std::char_traits<CharOut>,Alloc> boost::locale::conv::utf_to_utf(const CharIn * begin,const CharIn * end,const Alloc & alloc)
```

AST · строки 54–57

```
56 Возвращает utf_to_utf<CharOut>(begin, end, skip, alloc)
```

<a id="sym-1682635"></a>

## boost::locale::conv::utf_to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding_utf.hpp, строка 64 · function

```
std::basic_string<CharOut,std::char_traits<CharOut>,Alloc> boost::locale::conv::utf_to_utf(const CharIn * str,method_type how=default_method,const Alloc & alloc=Alloc ())
```

AST · строки 64–67

```
66 Возвращает utf_to_utf<CharOut>(str, util::str_end(str), how, alloc)
```

<a id="sym-1682636"></a>

## boost::locale::conv::utf_to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding_utf.hpp, строка 80 · function

```
detail::enable_if_allocator_for<Alloc,CharOut,std::basic_string<CharOut,std::char_traits<CharOut>,Alloc>> boost::locale::conv::utf_to_utf(const CharIn * str,const Alloc & alloc)
```

AST · строки 80–83

```
82 Возвращает utf_to_utf<CharOut>(str, skip, alloc)
```

<a id="sym-1682637"></a>

## boost::locale::conv::utf_to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding_utf.hpp, строка 98 · function

```
boost::locale::conv::utf_to_utf(const std::basic_string<CharIn,std::char_traits<CharIn>,Alloc> & str,method_type how=default_method)
```

AST · строки 98–104

```
100 Возвращает utf_to_utf<CharOut>(str.c_str(), str.c_str() + str.size(), how, detail::rebind_alloc<Alloc, CharOut>(str.get_allocator()))
```

<a id="sym-1682638"></a>

## boost::locale::conv::utf_to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding_utf.hpp, строка 118 · function

```
detail::enable_if_allocator_for<AllocIn,CharIn,std::basic_string<CharOut,std::char_traits<CharOut>,AllocOut>> boost::locale::conv::utf_to_utf(const std::basic_string<CharIn,std::char_traits<CharIn>,AllocIn> & str,method_type how=default_method,const AllocOut & alloc=AllocOut ())
```

AST · строки 118–123

```
122 Возвращает utf_to_utf<CharOut>(str.c_str(), str.c_str() + str.size(), how, alloc)
```

<a id="sym-1682639"></a>

## boost::locale::conv::utf_to_utf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/encoding_utf.hpp, строка 138 · function

```
detail::enable_if_allocator_for2<AllocIn,CharIn,AllocOut,CharOut,std::basic_string<CharOut,std::char_traits<CharOut>,AllocOut>> boost::locale::conv::utf_to_utf(const std::basic_string<CharIn,std::char_traits<CharIn>,AllocIn> & str,const AllocOut & alloc)
```

AST · строки 138–141

```
140 Возвращает utf_to_utf<CharOut>(str, skip, alloc)
```

<a id="sym-1682640"></a>

## boost::locale::detail::formattible::formattible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 40 · function

```
boost::locale::detail::formattible::formattible()
```

AST · строки 40–40

```
40 Инициализирует — : pointer_(nullptr), writer_(&formattible::void_write)
40 Пустое тело функции.
```

<a id="sym-1682641"></a>

## boost::locale::detail::formattible::formattible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 42 · prototype

```
boost::locale::detail::formattible::formattible(const formattible &)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682642"></a>

## boost::locale::detail::formattible::formattible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 43 · prototype

```
boost::locale::detail::formattible::formattible(formattible &&)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682643"></a>

## boost::locale::detail::formattible::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 44 · prototype

```
formattible & boost::locale::detail::formattible::operator =(const formattible &)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1682644"></a>

## boost::locale::detail::formattible::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 45 · prototype

```
formattible & boost::locale::detail::formattible::operator =(formattible &&)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1682645"></a>

## boost::locale::detail::formattible::formattible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 48 · function

```
boost::locale::detail::formattible::formattible(const Type & value)
```

AST · строки 48–52

```
50 Записывает в pointer_ значение static_cast<const void*>(&value)
51 Записывает в writer_ значение &write<Type>
```

<a id="sym-1682646"></a>

## boost::locale::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 54 · function

```
stream_type & boost::locale::detail::operator <<(stream_type & out,const formattible & fmt)
```

Границы Ctags · строки 54–58

```
56 Вызывает fmt.writer_(out, fmt.pointer_)
57 Возвращает out
```

<a id="sym-1682647"></a>

## boost::locale::detail::formattible::void_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 61 · function

```
void boost::locale::detail::formattible::void_write(stream_type & output,const void *)
```

AST · строки 61–65

```
63 Объявляет — CharType empty_string[1] = {0};
64 Операция — output << empty_string
```

<a id="sym-1682648"></a>

## boost::locale::detail::formattible::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 68 · function

```
void boost::locale::detail::formattible::write(stream_type & output,const void * ptr)
```

AST · строки 68–71

```
70 Операция — output << *static_cast<const Type*>(ptr)
```

<a id="sym-1682649"></a>

## boost::locale::detail::format_parser::format_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 79 · prototype

```
boost::locale::detail::format_parser::format_parser(std::ios_base & ios,void *,void (* imbuer)(void *,const std::locale &))
```

Вхождение вызова · строки 79–79

```
79 В теле другой функции вызывается format_parser(std::ios_base& ios, void*, void (*imbuer)(void*, const std::locale&)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1682650"></a>

## boost::locale::detail::format_parser::~format_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 80 · prototype

```
boost::locale::detail::format_parser::~format_parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682651"></a>

## boost::locale::detail::format_parser::format_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 81 · prototype

```
boost::locale::detail::format_parser::format_parser(const format_parser &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1682652"></a>

## boost::locale::detail::format_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 82 · prototype

```
format_parser & boost::locale::detail::format_parser::operator =(const format_parser &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1682653"></a>

## boost::locale::detail::format_parser::get_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 84 · prototype

```
unsigned boost::locale::detail::format_parser::get_position()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682654"></a>

## boost::locale::detail::format_parser::set_one_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 86 · prototype

```
void boost::locale::detail::format_parser::set_one_flag(const std::string & key,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682655"></a>

## boost::locale::detail::format_parser::set_flag_with_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 89 · function

```
void boost::locale::detail::format_parser::set_flag_with_str(const std::string & key,const std::basic_string<CharType> & value)
```

AST · строки 89–95

```
91 Если (key == "ftime" || key == "strftime")
92   Вызывает as::strftime(ios_)
93   Вызывает ios_info::get(ios_).date_time_pattern(value)
```

<a id="sym-1682656"></a>

## boost::locale::detail::format_parser::restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 96 · prototype

```
void boost::locale::detail::format_parser::restore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682657"></a>

## boost::locale::detail::format_parser::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 99 · prototype

```
void boost::locale::detail::format_parser::imbue(const std::locale &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682658"></a>

## boost::locale::basic_format::throw_if_params_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 182 · prototype

```
int boost::locale::basic_format::throw_if_params_bound() const
```

[Разбор связанной реализации](symbols-1683.md#sym-1682676)

<a id="sym-1682659"></a>

## boost::locale::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 195 · function

```
boost::locale::basic_format::basic_format(const string_type & format_string)
```

AST · строки 195–196

```
195 Инициализирует — : format_(format_string), translate_(false), parameters_count_(0)
196 Пустое тело функции.
```

<a id="sym-1682660"></a>

## boost::locale::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 199 · function

```
boost::locale::basic_format::basic_format(const message_type & trans)
```

AST · строки 199–199

```
199 Инициализирует — : message_(trans), translate_(true), parameters_count_(0)
199 Пустое тело функции.
```

<a id="sym-1682661"></a>

## boost::locale::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 202 · prototype

```
boost::locale::basic_format::basic_format(const basic_format & other)
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1682662"></a>

## boost::locale::basic_format::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 203 · prototype

```
void boost::locale::basic_format::operator =(const basic_format & other)
```

Явное объявление · строки 203–203

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1682663"></a>

## boost::locale::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 205 · function

```
boost::locale::basic_format::basic_format(basic_format && other)
```

AST · строки 205–208

```
205 Инициализирует — : message_((other.throw_if_params_bound(), std::move(other.message_))), format_(std::move(other.format_)), translate_(other.translate_), parameters_count_(0)
208 Пустое тело функции.
```

<a id="sym-1682664"></a>

## boost::locale::basic_format::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 209 · function

```
basic_format & boost::locale::basic_format::operator =(basic_format && other)
```

Границы Ctags · строки 209–218

```
211 Вызывает other.throw_if_params_bound()
212 Записывает в message_ значение std::move(other.message_)
213 Записывает в format_ значение std::move(other.format_)
214 Записывает в translate_ значение other.translate_
215 Записывает в parameters_count_ значение 0
216 Вызывает ext_params_.clear()
217 Возвращает *this
```

<a id="sym-1682665"></a>

## boost::locale::basic_format::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 235 · function

```
basic_format & boost::locale::basic_format::operator %(const Formattible & object)
```

Границы Ctags · строки 235–239

```
237 Вызывает add(formattible_type(object))
238 Возвращает *this
```

<a id="sym-1682666"></a>

## boost::locale::basic_format::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 242 · function

```
string_type boost::locale::basic_format::str(const std::locale & loc=std::locale ()) const
```

AST · строки 242–248

```
244 Объявляет — std::basic_ostringstream<CharType> buffer;
245 Вызывает buffer.imbue(loc)
246 Вызывает write(buffer)
247 Возвращает buffer.str()
```

<a id="sym-1682667"></a>

## boost::locale::basic_format::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 251 · function

```
void boost::locale::basic_format::write(stream_type & out) const
```

AST · строки 251–260

```
253 Объявляет — string_type format;
254 Если (translate_)
255   Записывает в format значение message_.str(out.getloc(), ios_info::get(out).domain_id())
256 Иначе
257   Записывает в format значение format_
259 Вызывает format_output(out, format)
```

<a id="sym-1682668"></a>

## boost::locale::basic_format::format_guard::format_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 265 · function

```
boost::locale::basic_format::format_guard::format_guard(detail::format_parser & fmt)
```

AST · строки 265–265

```
265 Инициализирует — : fmt_(fmt), restored_(false)
265 Пустое тело функции.
```

<a id="sym-1682669"></a>

## boost::locale::basic_format::format_guard::restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 266 · function

```
void boost::locale::basic_format::format_guard::restore()
```

AST · строки 266–272

```
268 Если (restored_)
269   Завершает вызов без значения
270 Вызывает fmt_.restore()
271 Записывает в restored_ значение true
```

<a id="sym-1682670"></a>

## boost::locale::basic_format::format_guard::~format_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 273 · function

```
boost::locale::basic_format::format_guard::~format_guard()
```

AST · строки 273–278

```
276 Защищённый блок — try
276   Вызывает restore()
276   Обработчик исключения — catch(...)
```

<a id="sym-1682671"></a>

## boost::locale::basic_format::format_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 285 · function

```
void boost::locale::basic_format::format_output(stream_type & out,const string_type & sformat) const
```

AST · строки 285–373

```
287 Объявляет — constexpr char_type obrk = '{';
288 Объявляет — constexpr char_type cbrk = '}';
289 Объявляет — constexpr char_type eq = '=';
290 Объявляет — constexpr char_type comma = ',';
291 Объявляет — constexpr char_type quote = '\'';
293 Объявляет — const size_t size = sformat.size();
294 Объявляет — const CharType* format = sformat.c_str();
295 Цикл — for(size_t pos = 0; format[pos];)
296   Если (format[pos] != obrk)
297     Если (format[pos] == cbrk && format[pos + 1] == cbrk)
299       Операция — out << cbrk
300       Обновляет pos операцией += с 2
301     Иначе
302       Операция — out << format[pos]
303       Операция — pos++
305     Переходит к следующей итерации — continue;
307   Операция — pos++
308   Если (format[pos] == obrk)
310     Операция — out << obrk
311     Операция — pos++
312     Переходит к следующей итерации — continue;
315   Объявляет — detail::format_parser fmt(out, static_cast<void*>(&out), &basic_format::imbue_locale);
317   Объявляет — format_guard guard(fmt);
319   Цикл с условием — while(pos < size)
320     Объявляет — std::string key;
321     Объявляет — std::string svalue;
322     Объявляет — string_type value;
323     Объявляет — bool use_svalue = true;
324     Цикл — for(char_type c = format[pos]; !(c == 0 || c == comma || c == eq || c == cbrk); c = format[++pos])
325       Обновляет key операцией += с static_cast<char>(c)
328     Если (format[pos] == eq)
329       Операция — pos++
330       Если (format[pos] == quote)
331         Операция — pos++
332         Записывает в use_svalue значение false
333         Цикл с условием — while(format[pos])
334           Если (format[pos] == quote)
335             Если (format[pos + 1] == quote)
336               Обновляет value операцией += с quote
337               Обновляет pos операцией += с 2
338             Иначе
339               Операция — pos++
340               Выходит из ближайшего цикла или switch — break;
342           Иначе
343             Обновляет value операцией += с format[pos]
344             Операция — pos++
347       Иначе
348         Объявляет — char_type c;
349         Цикл с условием — while((c = format[pos]) != 0 && c != comma && c != cbrk)
350           Обновляет svalue операцией += с static_cast<char>(c)
351           Операция — pos++
356     Если (use_svalue)
357       Вызывает fmt.set_one_flag(key, svalue)
358     Иначе
359       Вызывает fmt.set_flag_with_str(key, value)
361     Если (format[pos] == comma)
362       Операция — pos++
363     Иначе
364       Если (format[pos] == cbrk)
365         Объявляет — unsigned position = fmt.get_position();
366         Операция — out << get(position)
367         Операция — pos++
369       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1682672"></a>

## boost::locale::basic_format::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 375 · function

```
void boost::locale::basic_format::add(const formattible_type & param)
```

AST · строки 375–382

```
377 Если (parameters_count_ >= base_params_)
378   Вызывает ext_params_.push_back(param)
379 Иначе
380   Записывает в parameters_[parameters_count_] значение param
381 Операция — parameters_count_++
```

<a id="sym-1682673"></a>

## boost::locale::basic_format::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 384 · function

```
formattible_type boost::locale::basic_format::get(unsigned id) const
```

AST · строки 384–392

```
386 Если (id >= parameters_count_)
387   Возвращает formattible_type()
388 Иначе
388   Если (id >= base_params_)
389     Возвращает ext_params_[id - base_params_]
390   Иначе
391     Возвращает parameters_[id]
```

<a id="sym-1682674"></a>

## boost::locale::basic_format::imbue_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 394 · function

```
void boost::locale::basic_format::imbue_locale(void * ptr,const std::locale & l)
```

AST · строки 394–394

```
394 Вызывает static_cast<stream_type*>(ptr)->imbue(l)
```

<a id="sym-1682675"></a>

## boost::locale::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 411 · function

```
std::basic_ostream<CharType> & boost::locale::operator <<(std::basic_ostream<CharType> & out,const basic_format<CharType> & fmt)
```

Границы Ctags · строки 411–415

```
413 Вызывает fmt.write(out)
414 Возвращает out
```

<a id="sym-1682676"></a>

## boost::locale::basic_format::throw_if_params_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/format.hpp, строка 437 · function

```
int boost::locale::basic_format::throw_if_params_bound() const
```

AST · строки 437–442

```
439 Если (parameters_count_)
440   Выбрасывает исключение — throw std::invalid_argument("Can't move a basic_format with bound parameters");
441 Возвращает 0
```

<a id="sym-1682677"></a>

## boost::locale::ios_info::ios_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 88 · prototype

```
boost::locale::ios_info::ios_info()
```

Комментарий исходника

```
\cond INTERNAL
```

<a id="sym-1682678"></a>

## boost::locale::ios_info::ios_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 89 · prototype

```
boost::locale::ios_info::ios_info(const ios_info &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682679"></a>

## boost::locale::ios_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 90 · prototype

```
ios_info & boost::locale::ios_info::operator =(const ios_info &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682680"></a>

## boost::locale::ios_info::~ios_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 91 · prototype

```
boost::locale::ios_info::~ios_info()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682681"></a>

## boost::locale::ios_info::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 95 · prototype

```
ios_info & boost::locale::ios_info::get(std::ios_base & ios)
```

Комментарий исходника

```
Get ios_info instance for specific stream object
```

<a id="sym-1682682"></a>

## boost::locale::ios_info::display_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 98 · prototype

```
void boost::locale::ios_info::display_flags(uint64_t flags)
```

Комментарий исходника

```
Set flags that define how to format data, e.g. number, spell, currency etc.
```

<a id="sym-1682683"></a>

## boost::locale::ios_info::display_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 100 · prototype

```
uint64_t boost::locale::ios_info::display_flags() const
```

Комментарий исходника

```
Get flags that define how to format data, e.g. number, spell, currency etc.
```

<a id="sym-1682684"></a>

## boost::locale::ios_info::currency_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 103 · prototype

```
void boost::locale::ios_info::currency_flags(uint64_t flags)
```

Комментарий исходника

```
Set flags that define how to format currency
```

<a id="sym-1682685"></a>

## boost::locale::ios_info::currency_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 105 · prototype

```
uint64_t boost::locale::ios_info::currency_flags() const
```

Комментарий исходника

```
Get flags that define how to format currency
```

<a id="sym-1682686"></a>

## boost::locale::ios_info::date_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 108 · prototype

```
void boost::locale::ios_info::date_flags(uint64_t flags)
```

Комментарий исходника

```
Set flags that define how to format date
```

<a id="sym-1682687"></a>

## boost::locale::ios_info::date_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 110 · prototype

```
uint64_t boost::locale::ios_info::date_flags() const
```

Комментарий исходника

```
Get flags that define how to format date
```

<a id="sym-1682688"></a>

## boost::locale::ios_info::time_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 113 · prototype

```
void boost::locale::ios_info::time_flags(uint64_t flags)
```

Комментарий исходника

```
Set flags that define how to format time
```

<a id="sym-1682689"></a>

## boost::locale::ios_info::time_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 115 · prototype

```
uint64_t boost::locale::ios_info::time_flags() const
```

Комментарий исходника

```
Get flags that define how to format time
```

<a id="sym-1682690"></a>

## boost::locale::ios_info::domain_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 118 · prototype

```
void boost::locale::ios_info::domain_id(int)
```

Комментарий исходника

```
Set special message domain identification
```

<a id="sym-1682691"></a>

## boost::locale::ios_info::domain_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 120 · prototype

```
int boost::locale::ios_info::domain_id() const
```

Комментарий исходника

```
Get special message domain identification
```

<a id="sym-1682692"></a>

## boost::locale::ios_info::time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 123 · prototype

```
void boost::locale::ios_info::time_zone(const std::string &)
```

Комментарий исходника

```
Set time zone for formatting dates and time
```

<a id="sym-1682693"></a>

## boost::locale::ios_info::time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 125 · prototype

```
const std::string & boost::locale::ios_info::time_zone() const
```

Комментарий исходника

```
Get time zone for formatting dates and time
```

<a id="sym-1682694"></a>

## boost::locale::ios_info::date_time_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 129 · function

```
void boost::locale::ios_info::date_time_pattern(const std::basic_string<CharType> & str)
```

AST · строки 129–132

```
131 Вызывает datetime_.set<CharType>(str)
```

<a id="sym-1682695"></a>

## boost::locale::ios_info::date_time_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 135 · function

```
std::basic_string<CharType> boost::locale::ios_info::date_time_pattern() const
```

AST · строки 135–138

```
137 Возвращает datetime_.get<CharType>()
```

<a id="sym-1682696"></a>

## boost::locale::ios_info::on_imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 141 · prototype

```
void boost::locale::ios_info::on_imbue()
```

Комментарий исходника

```
\cond INTERNAL
```

<a id="sym-1682697"></a>

## boost::locale::as::posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 159 · function

```
std::ios_base & boost::locale::as::posix(std::ios_base & ios)
```

Границы Ctags · строки 159–163

```
161 Вызывает ios_info::get(ios).display_flags(flags::posix)
162 Возвращает ios
```

<a id="sym-1682698"></a>

## boost::locale::as::number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 167 · function

```
std::ios_base & boost::locale::as::number(std::ios_base & ios)
```

Границы Ctags · строки 167–171

```
169 Вызывает ios_info::get(ios).display_flags(flags::number)
170 Возвращает ios
```

<a id="sym-1682699"></a>

## boost::locale::as::currency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 174 · function

```
std::ios_base & boost::locale::as::currency(std::ios_base & ios)
```

Границы Ctags · строки 174–178

```
176 Вызывает ios_info::get(ios).display_flags(flags::currency)
177 Возвращает ios
```

<a id="sym-1682700"></a>

## boost::locale::as::percent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 181 · function

```
std::ios_base & boost::locale::as::percent(std::ios_base & ios)
```

Границы Ctags · строки 181–185

```
183 Вызывает ios_info::get(ios).display_flags(flags::percent)
184 Возвращает ios
```

<a id="sym-1682701"></a>

## boost::locale::as::date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 188 · function

```
std::ios_base & boost::locale::as::date(std::ios_base & ios)
```

Границы Ctags · строки 188–192

```
190 Вызывает ios_info::get(ios).display_flags(flags::date)
191 Возвращает ios
```

<a id="sym-1682702"></a>

## boost::locale::as::time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 195 · function

```
std::ios_base & boost::locale::as::time(std::ios_base & ios)
```

Границы Ctags · строки 195–199

```
197 Вызывает ios_info::get(ios).display_flags(flags::time)
198 Возвращает ios
```

<a id="sym-1682703"></a>

## boost::locale::as::datetime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 202 · function

```
std::ios_base & boost::locale::as::datetime(std::ios_base & ios)
```

Границы Ctags · строки 202–206

```
204 Вызывает ios_info::get(ios).display_flags(flags::datetime)
205 Возвращает ios
```

<a id="sym-1682704"></a>

## boost::locale::as::strftime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 210 · function

```
std::ios_base & boost::locale::as::strftime(std::ios_base & ios)
```

Границы Ctags · строки 210–214

```
212 Вызывает ios_info::get(ios).display_flags(flags::strftime)
213 Возвращает ios
```

<a id="sym-1682705"></a>

## boost::locale::as::spellout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 217 · function

```
std::ios_base & boost::locale::as::spellout(std::ios_base & ios)
```

Границы Ctags · строки 217–221

```
219 Вызывает ios_info::get(ios).display_flags(flags::spellout)
220 Возвращает ios
```

<a id="sym-1682706"></a>

## boost::locale::as::ordinal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 224 · function

```
std::ios_base & boost::locale::as::ordinal(std::ios_base & ios)
```

Границы Ctags · строки 224–228

```
226 Вызывает ios_info::get(ios).display_flags(flags::ordinal)
227 Возвращает ios
```

<a id="sym-1682707"></a>

## boost::locale::as::currency_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 231 · function

```
std::ios_base & boost::locale::as::currency_default(std::ios_base & ios)
```

Границы Ctags · строки 231–235

```
233 Вызывает ios_info::get(ios).currency_flags(flags::currency_default)
234 Возвращает ios
```

<a id="sym-1682708"></a>

## boost::locale::as::currency_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 238 · function

```
std::ios_base & boost::locale::as::currency_iso(std::ios_base & ios)
```

Границы Ctags · строки 238–242

```
240 Вызывает ios_info::get(ios).currency_flags(flags::currency_iso)
241 Возвращает ios
```

<a id="sym-1682709"></a>

## boost::locale::as::currency_national

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 245 · function

```
std::ios_base & boost::locale::as::currency_national(std::ios_base & ios)
```

Границы Ctags · строки 245–249

```
247 Вызывает ios_info::get(ios).currency_flags(flags::currency_national)
248 Возвращает ios
```

<a id="sym-1682710"></a>

## boost::locale::as::time_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 252 · function

```
std::ios_base & boost::locale::as::time_default(std::ios_base & ios)
```

Границы Ctags · строки 252–256

```
254 Вызывает ios_info::get(ios).time_flags(flags::time_default)
255 Возвращает ios
```

<a id="sym-1682711"></a>

## boost::locale::as::time_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 259 · function

```
std::ios_base & boost::locale::as::time_short(std::ios_base & ios)
```

Границы Ctags · строки 259–263

```
261 Вызывает ios_info::get(ios).time_flags(flags::time_short)
262 Возвращает ios
```

<a id="sym-1682712"></a>

## boost::locale::as::time_medium

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 266 · function

```
std::ios_base & boost::locale::as::time_medium(std::ios_base & ios)
```

Границы Ctags · строки 266–270

```
268 Вызывает ios_info::get(ios).time_flags(flags::time_medium)
269 Возвращает ios
```

<a id="sym-1682713"></a>

## boost::locale::as::time_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 273 · function

```
std::ios_base & boost::locale::as::time_long(std::ios_base & ios)
```

Границы Ctags · строки 273–277

```
275 Вызывает ios_info::get(ios).time_flags(flags::time_long)
276 Возвращает ios
```

<a id="sym-1682714"></a>

## boost::locale::as::time_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 280 · function

```
std::ios_base & boost::locale::as::time_full(std::ios_base & ios)
```

Границы Ctags · строки 280–284

```
282 Вызывает ios_info::get(ios).time_flags(flags::time_full)
283 Возвращает ios
```

<a id="sym-1682715"></a>

## boost::locale::as::date_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 287 · function

```
std::ios_base & boost::locale::as::date_default(std::ios_base & ios)
```

Границы Ctags · строки 287–291

```
289 Вызывает ios_info::get(ios).date_flags(flags::date_default)
290 Возвращает ios
```

<a id="sym-1682716"></a>

## boost::locale::as::date_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 294 · function

```
std::ios_base & boost::locale::as::date_short(std::ios_base & ios)
```

Границы Ctags · строки 294–298

```
296 Вызывает ios_info::get(ios).date_flags(flags::date_short)
297 Возвращает ios
```

<a id="sym-1682717"></a>

## boost::locale::as::date_medium

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 301 · function

```
std::ios_base & boost::locale::as::date_medium(std::ios_base & ios)
```

Границы Ctags · строки 301–305

```
303 Вызывает ios_info::get(ios).date_flags(flags::date_medium)
304 Возвращает ios
```

<a id="sym-1682718"></a>

## boost::locale::as::date_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 308 · function

```
std::ios_base & boost::locale::as::date_long(std::ios_base & ios)
```

Границы Ctags · строки 308–312

```
310 Вызывает ios_info::get(ios).date_flags(flags::date_long)
311 Возвращает ios
```

<a id="sym-1682719"></a>

## boost::locale::as::date_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 315 · function

```
std::ios_base & boost::locale::as::date_full(std::ios_base & ios)
```

Границы Ctags · строки 315–319

```
317 Вызывает ios_info::get(ios).date_flags(flags::date_full)
318 Возвращает ios
```

<a id="sym-1682720"></a>

## boost::locale::as::detail::is_datetime_display_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 323 · function

```
bool boost::locale::as::detail::is_datetime_display_flags(const uint64_t display_flags)
```

AST · строки 323–327

```
325 Возвращает (display_flags == flags::date || display_flags == flags::time || display_flags == flags::datetime || display_flags == flags::strftime)
```

<a id="sym-1682721"></a>

## boost::locale::as::detail::add_ftime::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 333 · function

```
void boost::locale::as::detail::add_ftime::apply(std::basic_ios<CharType> & ios) const
```

AST · строки 333–337

```
335 Вызывает ios_info::get(ios).date_time_pattern(ftime)
336 Вызывает as::strftime(ios)
```

<a id="sym-1682722"></a>

## boost::locale::as::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 341 · function

```
std::basic_ostream<CharType> & boost::locale::as::detail::operator <<(std::basic_ostream<CharType> & out,const add_ftime<CharType> & fmt)
```

Границы Ctags · строки 341–345

```
343 Вызывает fmt.apply(out)
344 Возвращает out
```

<a id="sym-1682723"></a>

## boost::locale::as::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 348 · function

```
std::basic_istream<CharType> & boost::locale::as::detail::operator >>(std::basic_istream<CharType> & in,const add_ftime<CharType> & fmt)
```

Границы Ctags · строки 348–352

```
350 Вызывает fmt.apply(in)
351 Возвращает in
```

<a id="sym-1682724"></a>

## boost::locale::as::ftime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 397 · function

```
unspecified_type boost::locale::as::ftime(const std::basic_string<CharType> & format)
```

AST · строки 397–402

```
399 Объявляет — detail::add_ftime<CharType> fmt;
400 Записывает в fmt.ftime значение format
401 Возвращает fmt
```

<a id="sym-1682725"></a>

## boost::locale::as::ftime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 411 · function

```
unspecified_type boost::locale::as::ftime(const CharType * format)
```

AST · строки 411–416

```
413 Объявляет — detail::add_ftime<CharType> fmt;
414 Записывает в fmt.ftime значение format
415 Возвращает fmt
```

<a id="sym-1682726"></a>

## boost::locale::as::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 424 · function

```
std::basic_ostream<CharType> & boost::locale::as::detail::operator <<(std::basic_ostream<CharType> & out,const set_timezone & fmt)
```

Границы Ctags · строки 424–428

```
426 Вызывает ios_info::get(out).time_zone(fmt.id)
427 Возвращает out
```

<a id="sym-1682727"></a>

## boost::locale::as::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 431 · function

```
std::basic_istream<CharType> & boost::locale::as::detail::operator >>(std::basic_istream<CharType> & in,const set_timezone & fmt)
```

Границы Ctags · строки 431–435

```
433 Вызывает ios_info::get(in).time_zone(fmt.id)
434 Возвращает in
```

<a id="sym-1682728"></a>

## boost::locale::as::gmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 440 · function

```
std::ios_base & boost::locale::as::gmt(std::ios_base & ios)
```

Границы Ctags · строки 440–444

```
442 Вызывает ios_info::get(ios).time_zone("GMT")
443 Возвращает ios
```

<a id="sym-1682729"></a>

## boost::locale::as::local_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 447 · function

```
std::ios_base & boost::locale::as::local_time(std::ios_base & ios)
```

Границы Ctags · строки 447–451

```
449 Вызывает ios_info::get(ios).time_zone(time_zone::global())
450 Возвращает ios
```

<a id="sym-1682730"></a>

## boost::locale::as::time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 460 · function

```
unspecified_type boost::locale::as::time_zone(const char * id)
```

AST · строки 460–465

```
462 Объявляет — detail::set_timezone tz;
463 Записывает в tz.id значение id
464 Возвращает tz
```

<a id="sym-1682731"></a>

## boost::locale::as::time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/formatting.hpp, строка 474 · function

```
unspecified_type boost::locale::as::time_zone(const std::string & id)
```

AST · строки 474–479

```
476 Объявляет — detail::set_timezone tz;
477 Записывает в tz.id значение id
478 Возвращает tz
```

<a id="sym-1682732"></a>

## boost::locale::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 104 · prototype

```
boost::locale::generator::generator()
```

Комментарий исходника

```
Create new generator using global localization_backend_manager
```

<a id="sym-1682733"></a>

## boost::locale::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 106 · prototype

```
boost::locale::generator::generator(const localization_backend_manager &)
```

Комментарий исходника

```
Create new generator using specific localization_backend_manager
```

<a id="sym-1682734"></a>

## boost::locale::generator::~generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 108 · prototype

```
boost::locale::generator::~generator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682735"></a>

## boost::locale::generator::categories

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 111 · prototype

```
void boost::locale::generator::categories(category_t cats)
```

Комментарий исходника

```
Set types of facets that should be generated, default all
```

<a id="sym-1682736"></a>

## boost::locale::generator::categories

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 113 · prototype

```
category_t boost::locale::generator::categories() const
```

Комментарий исходника

```
Get types of facets that should be generated, default all
```

<a id="sym-1682737"></a>

## boost::locale::generator::characters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 116 · prototype

```
void boost::locale::generator::characters(char_facet_t chars)
```

Комментарий исходника

```
Set the characters type for which the facets should be generated, default all supported
```

<a id="sym-1682738"></a>

## boost::locale::generator::characters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 118 · prototype

```
char_facet_t boost::locale::generator::characters() const
```

Комментарий исходника

```
Get the characters type for which the facets should be generated, default all supported
```

<a id="sym-1682739"></a>

## boost::locale::generator::add_messages_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 137 · prototype

```
void boost::locale::generator::add_messages_domain(const std::string & domain)
```

Комментарий исходника

```
Add a new domain of messages that would be generated. It should be set in order to enable
messages support.

Messages domain has following format: "name" or "name/encoding"
where name is the base name of the "mo" file where the catalog is stored
without ".mo" extension. For example for file \c /usr/share/locale/he/LC_MESSAGES/blog.mo
it would be \c blog.

You can optionally specify the encoding of the keys in the sources by adding "/encoding_name"
For example blog/cp1255.

If not defined all keys are assumed to be UTF-8 encoded.

\note When you select a domain for the program using dgettext or message API, you
do not specify the encoding part. So for example if the provided
domain name was "blog/windows-1255" then for translation
you should use dgettext("blog","Hello")
```

<a id="sym-1682740"></a>

## boost::locale::generator::set_default_messages_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 141 · prototype

```
void boost::locale::generator::set_default_messages_domain(const std::string & domain)
```

Комментарий исходника

```
Set default message domain. If this member was not called, the first added messages domain is used.
If the domain \a domain is not added yet it is added.
```

<a id="sym-1682741"></a>

## boost::locale::generator::clear_domains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 144 · prototype

```
void boost::locale::generator::clear_domains()
```

Комментарий исходника

```
Remove all added domains from the list
```

<a id="sym-1682742"></a>

## boost::locale::generator::add_messages_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 158 · prototype

```
void boost::locale::generator::add_messages_path(const std::string & path)
```

Комментарий исходника

```
Add a search path where dictionaries are looked in.

\note

- Under the Windows platform the path is treated as a path in the locale's encoding so
if you create locale "en_US.windows-1251" then path would be treated as cp1255,
and if it is en_US.UTF-8 it is treated as UTF-8. File name is always opened with
a wide file name as wide file names are the native file name on Windows.

- Under POSIX platforms all paths passed as-is regardless of encoding as narrow
encodings are the native encodings for POSIX platforms.
```

<a id="sym-1682743"></a>

## boost::locale::generator::clear_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 161 · prototype

```
void boost::locale::generator::clear_paths()
```

Комментарий исходника

```
Remove all added paths
```

<a id="sym-1682744"></a>

## boost::locale::generator::clear_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 164 · prototype

```
void boost::locale::generator::clear_cache()
```

Комментарий исходника

```
Remove all cached locales
```

<a id="sym-1682745"></a>

## boost::locale::generator::locale_cache_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 167 · prototype

```
void boost::locale::generator::locale_cache_enabled(bool on)
```

Комментарий исходника

```
Turn locale caching ON
```

<a id="sym-1682746"></a>

## boost::locale::generator::locale_cache_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 170 · prototype

```
bool boost::locale::generator::locale_cache_enabled() const
```

Комментарий исходника

```
Get locale cache option
```

<a id="sym-1682747"></a>

## boost::locale::generator::use_ansi_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 173 · prototype

```
bool boost::locale::generator::use_ansi_encoding() const
```

Комментарий исходника

```
Check if by default ANSI encoding is selected or UTF-8 onces. The default is false.
```

<a id="sym-1682748"></a>

## boost::locale::generator::use_ansi_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 180 · prototype

```
void boost::locale::generator::use_ansi_encoding(bool enc)
```

Комментарий исходника

```
Select ANSI encodings as default system encoding rather then UTF-8 by default
under Windows.

The default is the most portable and most powerful encoding, UTF-8, but the user
can select "system" one if dealing with legacy applications
```

<a id="sym-1682749"></a>

## boost::locale::generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 183 · prototype

```
std::locale boost::locale::generator::generate(const std::string & id) const
```

Комментарий исходника

```
Generate a locale with id \a id
```

<a id="sym-1682750"></a>

## boost::locale::generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 186 · prototype

```
std::locale boost::locale::generator::generate(const std::locale & base,const std::string & id) const
```

Комментарий исходника

```
Generate a locale with id \a id. Use \a base as a locale to which all facets are added,
instead of std::locale::classic().
```

<a id="sym-1682751"></a>

## boost::locale::generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 188 · function

```
std::locale boost::locale::generator::operator ()(const std::string & id) const
```

Возвращает результат generate с аргументами id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает generate(id)
```

<a id="sym-1682752"></a>

## boost::locale::generator::set_all_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 191 · prototype

```
void boost::locale::generator::set_all_options(localization_backend & backend,const std::string & id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1682753"></a>

## boost::locale::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 197 · function

```
char_facet_t boost::locale::operator |(const char_facet_t lhs,const char_facet_t rhs)
```

AST · строки 197–200

```
199 Возвращает char_facet_t(static_cast<uint32_t>(lhs) | static_cast<uint32_t>(rhs))
```

<a id="sym-1682754"></a>

## boost::locale::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 201 · function

```
char_facet_t boost::locale::operator ^(const char_facet_t lhs,const char_facet_t rhs)
```

AST · строки 201–204

```
203 Возвращает char_facet_t(static_cast<uint32_t>(lhs) ^ static_cast<uint32_t>(rhs))
```

<a id="sym-1682755"></a>

## boost::locale::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 205 · function

```
bool boost::locale::operator &(const char_facet_t lhs,const char_facet_t rhs)
```

AST · строки 205–208

```
207 Возвращает (static_cast<uint32_t>(lhs) & static_cast<uint32_t>(rhs)) != 0u
```

<a id="sym-1682756"></a>

## boost::locale::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 210 · function

```
BOOST_CXX14_CONSTEXPR char_facet_t & boost::locale::operator ++(char_facet_t & v)
```

Границы Ctags · строки 210–213

```
212 Возвращает v = char_facet_t(static_cast<uint32_t>(v) ? static_cast<uint32_t>(v) << 1 : 1)
```

<a id="sym-1682757"></a>

## boost::locale::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 215 · function

```
category_t boost::locale::operator |(const category_t lhs,const category_t rhs)
```

AST · строки 215–218

```
217 Возвращает category_t(static_cast<uint32_t>(lhs) | static_cast<uint32_t>(rhs))
```

<a id="sym-1682758"></a>

## boost::locale::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 219 · function

```
category_t boost::locale::operator ^(const category_t lhs,const category_t rhs)
```

AST · строки 219–222

```
221 Возвращает category_t(static_cast<uint32_t>(lhs) ^ static_cast<uint32_t>(rhs))
```

<a id="sym-1682759"></a>

## boost::locale::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 223 · function

```
bool boost::locale::operator &(const category_t lhs,const category_t rhs)
```

AST · строки 223–226

```
225 Возвращает (static_cast<uint32_t>(lhs) & static_cast<uint32_t>(rhs)) != 0u
```

<a id="sym-1682760"></a>

## boost::locale::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generator.hpp, строка 228 · function

```
BOOST_CXX14_CONSTEXPR category_t & boost::locale::operator ++(category_t & v)
```

Границы Ctags · строки 228–231

```
230 Возвращает v = category_t(static_cast<uint32_t>(v) << 1)
```

<a id="sym-1682761"></a>

## boost::locale::detail::copy_uint16_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 20 · function

```
void boost::locale::detail::copy_uint16_t(void * dst,const void * src)
```

AST · строки 20–26

```
22 Объявляет — unsigned char* cdst = static_cast<unsigned char*>(dst);
23 Объявляет — const unsigned char* csrc = static_cast<const unsigned char*>(src);
24 Записывает в cdst[0] значение csrc[0]
25 Записывает в cdst[1] значение csrc[1]
```

<a id="sym-1682762"></a>

## boost::locale::detail::read_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 27 · function

```
uint16_t boost::locale::detail::read_state(const std::mbstate_t & src)
```

AST · строки 27–32

```
29 Объявляет — uint16_t dst;
30 Вызывает copy_uint16_t(&dst, &src)
31 Возвращает dst
```

<a id="sym-1682763"></a>

## boost::locale::detail::write_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 33 · function

```
void boost::locale::detail::write_state(std::mbstate_t & dst,const uint16_t src)
```

Передаёт управление copy_uint16_t с аргументами &dst, &src. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает copy_uint16_t(&dst, &src)
```

<a id="sym-1682764"></a>

## boost::locale::generic_codecvt::generic_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 165 · function

```
boost::locale::generic_codecvt::generic_codecvt(size_t refs=0)
```

AST · строки 165–165

```
165 Инициализирует — : std::codecvt<CharType, char, std::mbstate_t>(refs)
165 Пустое тело функции.
```

<a id="sym-1682765"></a>

## boost::locale::generic_codecvt::implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 166 · function

```
const CodecvtImpl & boost::locale::generic_codecvt::implementation() const
```

Границы Ctags · строки 166–166

```
166 Возвращает *static_cast<const CodecvtImpl*>(this)
```

<a id="sym-1682766"></a>

## boost::locale::generic_codecvt::do_unshift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 169 · function

```
std::codecvt_base::result boost::locale::generic_codecvt::do_unshift(std::mbstate_t & s,char * from,char *,char * & next) const
```

AST · строки 169–175

```
171 Если (*reinterpret_cast<char*>(&s) != 0)
172   Возвращает std::codecvt_base::error
173 Записывает в next значение from
174 Возвращает std::codecvt_base::ok
```

<a id="sym-1682767"></a>

## boost::locale::generic_codecvt::do_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 176 · function

```
int boost::locale::generic_codecvt::do_encoding() const
```

AST · строки 176–176

```
176 Возвращает 0
```

<a id="sym-1682768"></a>

## boost::locale::generic_codecvt::do_max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 177 · function

```
int boost::locale::generic_codecvt::do_max_length() const
```

AST · строки 177–177

```
177 Возвращает implementation().max_encoding_length()
```

<a id="sym-1682769"></a>

## boost::locale::generic_codecvt::do_always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 178 · function

```
bool boost::locale::generic_codecvt::do_always_noconv() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–178

```
178 Возвращает false
```

<a id="sym-1682770"></a>

## boost::locale::generic_codecvt::do_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 180 · function

```
int boost::locale::generic_codecvt::do_length(std::mbstate_t & std_state,const char * from,const char * from_end,size_t max) const
```

AST · строки 180–202

```
182 Объявляет — bool state = *reinterpret_cast<char*>(&std_state) != 0;
183 Объявляет — const char* save_from = from;
185 Объявляет — auto cvt_state = implementation().initial_state(to_unicode_state);
186 Цикл с условием — while(max > 0 && from < from_end)
187   Объявляет — const char* prev_from = from;
188   Объявляет — const utf::code_point ch = implementation().to_unicode(cvt_state, from, from_end);
189   Если (ch == boost::locale::utf::incomplete || ch == boost::locale::utf::illegal)
190     Записывает в from значение prev_from
191     Выходит из ближайшего цикла или switch — break;
193   Операция — max--
194   Если (ch > 0xFFFF)
195     Если (!state)
196       Записывает в from значение prev_from
197     Записывает в state значение !state
200 Записывает в *reinterpret_cast<char*>(&std_state) значение state
201 Возвращает static_cast<int>(from - save_from)
```

<a id="sym-1682771"></a>

## boost::locale::generic_codecvt::do_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 204 · function

```
std::codecvt_base::result boost::locale::generic_codecvt::do_in(std::mbstate_t & std_state,const char * from,const char * from_end,const char * & from_next,uchar * to,uchar * to_end,uchar * & to_next) const
```

AST · строки 204–266

```
212 Объявляет — std::codecvt_base::result r = std::codecvt_base::ok;
219 Объявляет — bool state = *reinterpret_cast<char*>(&std_state) != 0;
220 Объявляет — auto cvt_state = implementation().initial_state(to_unicode_state);
221 Цикл с условием — while(to < to_end && from < from_end)
222   Объявляет — const char* from_saved = from;
224   Объявляет — utf::code_point ch = implementation().to_unicode(cvt_state, from, from_end);
226   Если (ch == boost::locale::utf::illegal)
227     Записывает в from значение from_saved
228     Записывает в r значение std::codecvt_base::error
229     Выходит из ближайшего цикла или switch — break;
231   Если (ch == boost::locale::utf::incomplete)
232     Записывает в from значение from_saved
233     Записывает в r значение std::codecvt_base::partial
234     Выходит из ближайшего цикла или switch — break;
237   Если (ch <= 0xFFFF)
238     Записывает в *to++ значение static_cast<uchar>(ch)
239   Иначе
249     Обновляет ch операцией -= с 0x10000
250     Объявляет — std::uint16_t w1 = static_cast<std::uint16_t>(0xD800 | (ch >> 10));
251     Объявляет — std::uint16_t w2 = static_cast<std::uint16_t>(0xDC00 | (ch & 0x3FF));
252     Если (!state)
253       Записывает в from значение from_saved
254       Записывает в *to++ значение w1
255     Иначе
256       Записывает в *to++ значение w2
257     Записывает в state значение !state
260 Записывает в from_next значение from
261 Записывает в to_next значение to
262 Если (r == std::codecvt_base::ok && (from != from_end || state))
263   Записывает в r значение std::codecvt_base::partial
264 Записывает в *reinterpret_cast<char*>(&std_state) значение state
265 Возвращает r
```

<a id="sym-1682772"></a>

## boost::locale::generic_codecvt::do_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 268 · function

```
std::codecvt_base::result boost::locale::generic_codecvt::do_out(std::mbstate_t & std_state,const uchar * from,const uchar * from_end,const uchar * & from_next,char * to,char * to_end,char * & to_next) const
```

AST · строки 268–344

```
276 Объявляет — std::codecvt_base::result r = std::codecvt_base::ok;
283 Объявляет — std::uint16_t state = detail::read_state(std_state);
284 Объявляет — auto cvt_state = implementation().initial_state(from_unicode_state);
285 Цикл с условием — while(to < to_end && from < from_end)
286   Объявляет — utf::code_point ch = 0;
287   Если (state != 0)
291     Объявляет — std::uint16_t w1 = state;
292     Объявляет — std::uint16_t w2 = *from;
295     Если (0xDC00 <= w2 && w2 <= 0xDFFF)
296       Объявляет — std::uint16_t vh = w1 - 0xD800;
297       Объявляет — std::uint16_t vl = w2 - 0xDC00;
298       Записывает в ch значение ((uint32_t(vh) << 10) | vl) + 0x10000
299     Иначе
301       Записывает в r значение std::codecvt_base::error
302       Выходит из ближайшего цикла или switch — break;
304   Иначе
305     Записывает в ch значение *from
306     Если (0xD800 <= ch && ch <= 0xDBFF)
311       Записывает в state значение static_cast<uint16_t>(ch)
312       Операция — from++
313       Переходит к следующей итерации — continue;
314     Иначе
314       Если (0xDC00 <= ch && ch <= 0xDFFF)
318         Записывает в r значение std::codecvt_base::error
319         Выходит из ближайшего цикла или switch — break;
322   Если (!boost::locale::utf::is_valid_codepoint(ch))
323     Записывает в r значение std::codecvt_base::error
324     Выходит из ближайшего цикла или switch — break;
326   Объявляет — const utf::code_point len = implementation().from_unicode(cvt_state, ch, to, to_end);
327   Если (len == boost::locale::utf::incomplete)
328     Записывает в r значение std::codecvt_base::partial
329     Выходит из ближайшего цикла или switch — break;
330   Иначе
330     Если (len == boost::locale::utf::illegal)
331       Записывает в r значение std::codecvt_base::error
332       Выходит из ближайшего цикла или switch — break;
333     Иначе
334       Обновляет to операцией += с len
335   Записывает в state значение 0
336   Операция — from++
338 Записывает в from_next значение from
339 Записывает в to_next значение to
340 Если (r == std::codecvt_base::ok && (from != from_end || state != 0))
341   Записывает в r значение std::codecvt_base::partial
342 Вызывает detail::write_state(std_state, state)
343 Возвращает r
```

<a id="sym-1682773"></a>

## boost::locale::generic_codecvt::generic_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 357 · function

```
boost::locale::generic_codecvt::generic_codecvt(size_t refs=0)
```

AST · строки 357–357

```
357 Инициализирует — : std::codecvt<CharType, char, std::mbstate_t>(refs)
357 Пустое тело функции.
```

<a id="sym-1682774"></a>

## boost::locale::generic_codecvt::implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 359 · function

```
const CodecvtImpl & boost::locale::generic_codecvt::implementation() const
```

Границы Ctags · строки 359–359

```
359 Возвращает *static_cast<const CodecvtImpl*>(this)
```

<a id="sym-1682775"></a>

## boost::locale::generic_codecvt::do_unshift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 363 · function

```
std::codecvt_base::result boost::locale::generic_codecvt::do_unshift(std::mbstate_t &,char * from,char *,char * & next) const
```

AST · строки 363–367

```
365 Записывает в next значение from
366 Возвращает std::codecvt_base::ok
```

<a id="sym-1682776"></a>

## boost::locale::generic_codecvt::do_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 368 · function

```
int boost::locale::generic_codecvt::do_encoding() const
```

AST · строки 368–368

```
368 Возвращает 0
```

<a id="sym-1682777"></a>

## boost::locale::generic_codecvt::do_max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 369 · function

```
int boost::locale::generic_codecvt::do_max_length() const
```

AST · строки 369–369

```
369 Возвращает implementation().max_encoding_length()
```

<a id="sym-1682778"></a>

## boost::locale::generic_codecvt::do_always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 370 · function

```
bool boost::locale::generic_codecvt::do_always_noconv() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 370–370

```
370 Возвращает false
```

<a id="sym-1682779"></a>

## boost::locale::generic_codecvt::do_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 372 · function

```
int boost::locale::generic_codecvt::do_length(std::mbstate_t &,const char * from,const char * from_end,size_t max) const
```

AST · строки 372–387

```
374 Объявляет — const char* start_from = from;
375 Объявляет — auto cvt_state = implementation().initial_state(to_unicode_state);
376 Цикл с условием — while(max > 0 && from < from_end)
377   Объявляет — const char* save_from = from;
378   Объявляет — const utf::code_point ch = implementation().to_unicode(cvt_state, from, from_end);
379   Если (ch == boost::locale::utf::incomplete || ch == boost::locale::utf::illegal)
380     Записывает в from значение save_from
381     Выходит из ближайшего цикла или switch — break;
383   Операция — max--
386 Возвращает static_cast<int>(from - start_from)
```

<a id="sym-1682780"></a>

## boost::locale::generic_codecvt::do_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 389 · function

```
std::codecvt_base::result boost::locale::generic_codecvt::do_in(std::mbstate_t &,const char * from,const char * from_end,const char * & from_next,uchar * to,uchar * to_end,uchar * & to_next) const
```

AST · строки 389–422

```
397 Объявляет — std::codecvt_base::result r = std::codecvt_base::ok;
399 Объявляет — auto cvt_state = implementation().initial_state(to_unicode_state);
400 Цикл с условием — while(to < to_end && from < from_end)
401   Объявляет — const char* from_saved = from;
403   Объявляет — const utf::code_point ch = implementation().to_unicode(cvt_state, from, from_end);
405   Если (ch == boost::locale::utf::illegal)
406     Записывает в r значение std::codecvt_base::error
407     Записывает в from значение from_saved
408     Выходит из ближайшего цикла или switch — break;
410   Если (ch == boost::locale::utf::incomplete)
411     Записывает в r значение std::codecvt_base::partial
412     Записывает в from значение from_saved
413     Выходит из ближайшего цикла или switch — break;
415   Записывает в *to++ значение ch
417 Записывает в from_next значение from
418 Записывает в to_next значение to
419 Если (r == std::codecvt_base::ok && from != from_end)
420   Записывает в r значение std::codecvt_base::partial
421 Возвращает r
```

<a id="sym-1682781"></a>

## boost::locale::generic_codecvt::do_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 424 · function

```
std::codecvt_base::result boost::locale::generic_codecvt::do_out(std::mbstate_t &,const uchar * from,const uchar * from_end,const uchar * & from_next,char * to,char * to_end,char * & to_next) const
```

AST · строки 424–456

```
432 Объявляет — std::codecvt_base::result r = std::codecvt_base::ok;
433 Объявляет — auto cvt_state = implementation().initial_state(from_unicode_state);
434 Цикл с условием — while(to < to_end && from < from_end)
435   Объявляет — const std::uint32_t ch = *from;
436   Если (!boost::locale::utf::is_valid_codepoint(ch))
437     Записывает в r значение std::codecvt_base::error
438     Выходит из ближайшего цикла или switch — break;
440   Объявляет — const utf::code_point len = implementation().from_unicode(cvt_state, ch, to, to_end);
441   Если (len == boost::locale::utf::incomplete)
442     Записывает в r значение std::codecvt_base::partial
443     Выходит из ближайшего цикла или switch — break;
444   Иначе
444     Если (len == boost::locale::utf::illegal)
445       Записывает в r значение std::codecvt_base::error
446       Выходит из ближайшего цикла или switch — break;
448   Обновляет to операцией += с len
449   Операция — from++
451 Записывает в from_next значение from
452 Записывает в to_next значение to
453 Если (r == std::codecvt_base::ok && from != from_end)
454   Записывает в r значение std::codecvt_base::partial
455 Возвращает r
```

<a id="sym-1682782"></a>

## boost::locale::generic_codecvt::implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 465 · function

```
const CodecvtImpl & boost::locale::generic_codecvt::implementation() const
```

Границы Ctags · строки 465–465

```
465 Возвращает *static_cast<const CodecvtImpl*>(this)
```

<a id="sym-1682783"></a>

## boost::locale::generic_codecvt::generic_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/generic_codecvt.hpp, строка 467 · function

```
boost::locale::generic_codecvt::generic_codecvt(size_t refs=0)
```

AST · строки 467–467

```
467 Инициализирует — : std::codecvt<char, char, std::mbstate_t>(refs)
467 Пустое тело функции.
```

<a id="sym-1682784"></a>

## boost::locale::gnu_gettext::messages_info::messages_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/gnu_gettext.hpp, строка 37 · function

```
boost::locale::gnu_gettext::messages_info::messages_info()
```

AST · строки 37–37

```
37 Инициализирует — : language("C"), locale_category("LC_MESSAGES")
37 Пустое тело функции.
```

<a id="sym-1682785"></a>

## boost::locale::gnu_gettext::messages_info::domain::domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/gnu_gettext.hpp, строка 56 · prototype

```
boost::locale::gnu_gettext::messages_info::domain::domain()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682786"></a>

## boost::locale::gnu_gettext::messages_info::domain::domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/gnu_gettext.hpp, строка 62 · function

```
boost::locale::gnu_gettext::messages_info::domain::domain(const std::string & n)
```

AST · строки 62–72

```
64 Объявляет — const size_t pos = n.find('/');
65 Если (pos == std::string::npos)
66   Записывает в name значение n
67   Записывает в encoding значение "UTF-8"
68 Иначе
69   Записывает в name значение n.substr(0, pos)
70   Записывает в encoding значение n.substr(pos + 1)
```

<a id="sym-1682787"></a>

## boost::locale::gnu_gettext::messages_info::domain::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/gnu_gettext.hpp, строка 75 · function

```
bool boost::locale::gnu_gettext::messages_info::domain::operator ==(const domain & other) const
```

Результат определяет оператор == для левого операнда name и правого операнда other.name.

AST · строки 75–75

```
75 Возвращает name == other.name
```

<a id="sym-1682788"></a>

## boost::locale::gnu_gettext::messages_info::domain::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/gnu_gettext.hpp, строка 77 · function

```
bool boost::locale::gnu_gettext::messages_info::domain::operator !=(const domain & other) const
```

AST · строки 77–77

```
77 Возвращает !(*this == other)
```

<a id="sym-1682789"></a>

## boost::locale::gnu_gettext::messages_info::get_catalog_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/gnu_gettext.hpp, строка 103 · prototype

```
std::vector<std::string> boost::locale::gnu_gettext::messages_info::get_catalog_paths() const
```

Комментарий исходника

```
Get paths to folders which may contain catalog files
```

<a id="sym-1682790"></a>

## boost::locale::gnu_gettext::messages_info::get_lang_folders

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/gnu_gettext.hpp, строка 107 · prototype

```
std::vector<std::string> boost::locale::gnu_gettext::messages_info::get_lang_folders() const
```

Комментарий исходника

```
Get a list of folder names for the language, country and variant
```

<a id="sym-1682791"></a>

## boost::locale::gnu_gettext::create_messages_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/gnu_gettext.hpp, строка 113 · prototype

```
BOOST_LOCALE_DECL message_format<CharType> * boost::locale::gnu_gettext::create_messages_facet(const messages_info & info)
```

Комментарий исходника

```
Create a message_format facet using GNU Gettext catalogs. It uses \a info structure to get
information about where to read them from and uses it for character set conversion (if needed)
```

<a id="sym-1682792"></a>

## boost::locale::hold_ptr::hold_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 20 · function

```
boost::locale::hold_ptr::hold_ptr()
```

AST · строки 20–20

```
20 Инициализирует — : ptr_(nullptr)
20 Пустое тело функции.
```

<a id="sym-1682793"></a>

## boost::locale::hold_ptr::hold_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 23 · function

```
boost::locale::hold_ptr::hold_ptr(T * v)
```

AST · строки 23–23

```
23 Инициализирует — : ptr_(v)
23 Пустое тело функции.
```

<a id="sym-1682794"></a>

## boost::locale::hold_ptr::~hold_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 26 · function

```
boost::locale::hold_ptr::~hold_ptr()
```

AST · строки 26–26

```
26 Операция — delete ptr_
```

<a id="sym-1682795"></a>

## boost::locale::hold_ptr::hold_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 29 · prototype

```
boost::locale::hold_ptr::hold_ptr(const hold_ptr &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1682796"></a>

## boost::locale::hold_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 30 · prototype

```
hold_ptr & boost::locale::hold_ptr::operator =(const hold_ptr &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1682797"></a>

## boost::locale::hold_ptr::hold_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 32 · function

```
boost::locale::hold_ptr::hold_ptr(hold_ptr && other)
```

AST · строки 32–32

```
32 Инициализирует — : ptr_(exchange(other.ptr_, nullptr))
32 Пустое тело функции.
```

<a id="sym-1682798"></a>

## boost::locale::hold_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 33 · function

```
hold_ptr & boost::locale::hold_ptr::operator =(hold_ptr && other)
```

Границы Ctags · строки 33–37

```
35 Вызывает swap(other)
36 Возвращает *this
```

<a id="sym-1682799"></a>

## boost::locale::hold_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 40 · function

```
T const * boost::locale::hold_ptr::get() const
```

AST · строки 40–40

```
40 Возвращает ptr_
```

<a id="sym-1682800"></a>

## boost::locale::hold_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 42 · function

```
T * boost::locale::hold_ptr::get()
```

AST · строки 42–42

```
42 Возвращает ptr_
```

<a id="sym-1682801"></a>

## boost::locale::hold_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 45 · function

```
boost::locale::hold_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 45–45

```
45 Возвращает ptr_ != nullptr
```

<a id="sym-1682802"></a>

## boost::locale::hold_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 48 · function

```
T const & boost::locale::hold_ptr::operator *() const
```

Границы Ctags · строки 48–48

```
48 Возвращает *ptr_
```

<a id="sym-1682803"></a>

## boost::locale::hold_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 50 · function

```
T & boost::locale::hold_ptr::operator *()
```

Границы Ctags · строки 50–50

```
50 Возвращает *ptr_
```

<a id="sym-1682804"></a>

## boost::locale::hold_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 53 · function

```
T const * boost::locale::hold_ptr::operator ->() const
```

AST · строки 53–53

```
53 Возвращает ptr_
```

<a id="sym-1682805"></a>

## boost::locale::hold_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 55 · function

```
T * boost::locale::hold_ptr::operator ->()
```

AST · строки 55–55

```
55 Возвращает ptr_
```

<a id="sym-1682806"></a>

## boost::locale::hold_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 58 · function

```
T * boost::locale::hold_ptr::release()
```

Возвращает результат exchange с аргументами ptr_, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает exchange(ptr_, nullptr)
```

<a id="sym-1682807"></a>

## boost::locale::hold_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 61 · function

```
void boost::locale::hold_ptr::reset(T * p=nullptr)
```

AST · строки 61–66

```
63 Если (ptr_)
64   Операция — delete ptr_
65 Записывает в ptr_ значение p
```

<a id="sym-1682808"></a>

## boost::locale::hold_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/hold_ptr.hpp, строка 69 · function

```
void boost::locale::hold_ptr::swap(hold_ptr & other)
```

AST · строки 69–69

```
69 Записывает в ptr_ значение exchange(other.ptr_, ptr_)
```

<a id="sym-1682809"></a>

## boost::locale::info::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/info.hpp, строка 43 · function

```
boost::locale::info::info(size_t refs=0)
```

AST · строки 43–43

```
43 Инициализирует — : std::locale::facet(refs)
43 Пустое тело функции.
```

<a id="sym-1682810"></a>

## boost::locale::info::language

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/info.hpp, строка 45 · function

```
std::string boost::locale::info::language() const
```

Возвращает результат get_string_property с аргументами language_property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает get_string_property(language_property)
```

<a id="sym-1682811"></a>

## boost::locale::info::country

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/info.hpp, строка 47 · function

```
std::string boost::locale::info::country() const
```

Возвращает результат get_string_property с аргументами country_property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает get_string_property(country_property)
```

<a id="sym-1682812"></a>

## boost::locale::info::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/info.hpp, строка 49 · function

```
std::string boost::locale::info::variant() const
```

Возвращает результат get_string_property с аргументами variant_property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает get_string_property(variant_property)
```

<a id="sym-1682813"></a>

## boost::locale::info::encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/info.hpp, строка 51 · function

```
std::string boost::locale::info::encoding() const
```

Возвращает результат get_string_property с аргументами encoding_property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает get_string_property(encoding_property)
```

<a id="sym-1682814"></a>

## boost::locale::info::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/info.hpp, строка 54 · function

```
std::string boost::locale::info::name() const
```

Возвращает результат get_string_property с аргументами name_property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает get_string_property(name_property)
```

<a id="sym-1682815"></a>

## boost::locale::info::utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/info.hpp, строка 57 · function

```
bool boost::locale::info::utf8() const
```

AST · строки 57–57

```
57 Возвращает get_integer_property(utf8_property) != 0
```

<a id="sym-1682816"></a>

## boost::locale::info::get_string_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/info.hpp, строка 61 · prototype

```
std::string boost::locale::info::get_string_property(string_property v) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682817"></a>

## boost::locale::info::get_integer_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/info.hpp, строка 63 · prototype

```
int boost::locale::info::get_integer_property(integer_property v) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682818"></a>

## boost::locale::localization_backend::localization_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 42 · prototype

```
boost::locale::localization_backend::localization_backend(const localization_backend &)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682819"></a>

## boost::locale::localization_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 43 · prototype

```
localization_backend & boost::locale::localization_backend::operator =(const localization_backend &)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1682820"></a>

## boost::locale::localization_backend::localization_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 46 · prototype

```
boost::locale::localization_backend::localization_backend()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682821"></a>

## boost::locale::localization_backend::~localization_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 47 · prototype

```
boost::locale::localization_backend::~localization_backend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682822"></a>

## boost::locale::localization_backend::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 50 · prototype

```
localization_backend * boost::locale::localization_backend::clone() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682823"></a>

## boost::locale::localization_backend::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 53 · prototype

```
void boost::locale::localization_backend::set_option(const std::string & name,const std::string & value)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682824"></a>

## boost::locale::localization_backend::clear_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 56 · prototype

```
void boost::locale::localization_backend::clear_options()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682825"></a>

## boost::locale::localization_backend::install

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 59 · prototype

```
std::locale boost::locale::localization_backend::install(const std::locale & base,category_t category,char_facet_t type)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682826"></a>

## boost::locale::localization_backend_manager::localization_backend_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 68 · prototype

```
boost::locale::localization_backend_manager::localization_backend_manager()
```

Комментарий исходника

```
New empty localization_backend_manager
```

<a id="sym-1682827"></a>

## boost::locale::localization_backend_manager::localization_backend_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 70 · prototype

```
boost::locale::localization_backend_manager::localization_backend_manager(const localization_backend_manager &)
```

Комментарий исходника

```
Copy localization_backend_manager
```

<a id="sym-1682828"></a>

## boost::locale::localization_backend_manager::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 72 · prototype

```
localization_backend_manager & boost::locale::localization_backend_manager::operator =(const localization_backend_manager &)
```

Комментарий исходника

```
Assign localization_backend_manager
```

<a id="sym-1682829"></a>

## boost::locale::localization_backend_manager::localization_backend_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 74 · prototype

```
boost::locale::localization_backend_manager::localization_backend_manager(localization_backend_manager &&)
```

Комментарий исходника

```
Move construct localization_backend_manager
```

<a id="sym-1682830"></a>

## boost::locale::localization_backend_manager::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 76 · prototype

```
localization_backend_manager & boost::locale::localization_backend_manager::operator =(localization_backend_manager &&)
```

Комментарий исходника

```
Move assign localization_backend_manager
```

<a id="sym-1682831"></a>

## boost::locale::localization_backend_manager::~localization_backend_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 79 · prototype

```
boost::locale::localization_backend_manager::~localization_backend_manager()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1682832"></a>

## boost::locale::localization_backend_manager::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 82 · prototype

```
std::unique_ptr<localization_backend> boost::locale::localization_backend_manager::create() const
```

Комментарий исходника

```
Create new localization backend according to current settings. Ownership is passed to caller
```

<a id="sym-1682833"></a>

## boost::locale::localization_backend_manager::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 85 · function

```
boost::locale::localization_backend_manager::get() const
```

Возвращает результат create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает create()
```

<a id="sym-1682834"></a>

## boost::locale::localization_backend_manager::get_unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 87 · function

```
boost::locale::localization_backend_manager::get_unique_ptr() const
```

Возвращает результат create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает create()
```

<a id="sym-1682835"></a>

## boost::locale::localization_backend_manager::add_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 92 · prototype

```
void boost::locale::localization_backend_manager::add_backend(const std::string & name,std::unique_ptr<localization_backend> backend)
```

Комментарий исходника

```
Add new backend to the manager, each backend should be uniquely defined by its name.

This library provides: "icu", "posix", "winapi" and "std" backends.
```

<a id="sym-1682836"></a>

## boost::locale::localization_backend_manager::adopt_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 96 · function

```
BOOST_DEPRECATED ("This function is deprecated, use 'add_backend' instead")void boost::locale::localization_backend_manager::adopt_backend(const std::string & name,localization_backend * backend)
```

AST · строки 96–96

```
96 Вызывает add_backend(name, std::unique_ptr<localization_backend>(backend))
```

<a id="sym-1682837"></a>

## boost::locale::localization_backend_manager::remove_all_backends

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 100 · prototype

```
void boost::locale::localization_backend_manager::remove_all_backends()
```

Комментарий исходника

```
Clear backend
```

<a id="sym-1682838"></a>

## boost::locale::localization_backend_manager::get_all_backends

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 103 · prototype

```
std::vector<std::string> boost::locale::localization_backend_manager::get_all_backends() const
```

Комментарий исходника

```
Get list of all available backends
```

<a id="sym-1682839"></a>

## boost::locale::localization_backend_manager::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 107 · prototype

```
void boost::locale::localization_backend_manager::select(const std::string & backend_name,category_t category=all_categories)
```

[Одноимённые определения макроса](macros.md#macro-2340)

Комментарий исходника

```
Select specific backend by name for a category \a category. It allows combining different
backends for user preferences.
```

<a id="sym-1682840"></a>

## boost::locale::localization_backend_manager::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 112 · prototype

```
localization_backend_manager boost::locale::localization_backend_manager::global(const localization_backend_manager &)
```

Комментарий исходника

```
Set new global backend manager, the old one is returned.

This function is thread safe
```

<a id="sym-1682841"></a>

## boost::locale::localization_backend_manager::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/localization_backend.hpp, строка 116 · prototype

```
localization_backend_manager boost::locale::localization_backend_manager::global()
```

Комментарий исходника

```
Get global backend manager

This function is thread safe
```

<a id="sym-1682842"></a>

## boost::locale::message_format::BOOST_LOCALE_ASSERT_IS_SUPPORTED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 50 · prototype

```
boost::locale::message_format::BOOST_LOCALE_ASSERT_IS_SUPPORTED(CharType)
```

[Одноимённые определения макроса](macros.md#macro-101)

<a id="sym-1682843"></a>

## boost::locale::message_format::message_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 59 · function

```
boost::locale::message_format::message_format(size_t refs=0)
```

AST · строки 59–59

```
59 Инициализирует — : std::locale::facet(refs)
59 Пустое тело функции.
```

<a id="sym-1682844"></a>

## boost::locale::message_format::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 68 · prototype

```
const char_type * boost::locale::message_format::get(int domain_id,const char_type * context,const char_type * id) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682845"></a>

## boost::locale::message_format::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 81 · prototype

```
const char_type * boost::locale::message_format::get(int domain_id,const char_type * context,const char_type * single_id,count_type n) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682846"></a>

## boost::locale::message_format::domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 84 · prototype

```
int boost::locale::message_format::domain(const std::string & domain) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682847"></a>

## boost::locale::message_format::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 92 · prototype

```
const char_type * boost::locale::message_format::convert(const char_type * msg,string_type & buffer) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1682848"></a>

## boost::locale::detail::is_us_ascii_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 98 · function

```
bool boost::locale::detail::is_us_ascii_char(char c)
```

AST · строки 98–102

```
101 Возвращает 0 < c && c < 0x7F
```

<a id="sym-1682849"></a>

## boost::locale::detail::is_us_ascii_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 103 · function

```
bool boost::locale::detail::is_us_ascii_string(const char * msg)
```

AST · строки 103–110

```
105 Цикл с условием — while(*msg)
106   Если (!is_us_ascii_char(*msg++))
107     Возвращает false
109 Возвращает true
```

<a id="sym-1682850"></a>

## boost::locale::detail::string_cast_traits::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 114 · function

```
const CharType * boost::locale::detail::string_cast_traits::cast(const CharType * msg,std::basic_string<CharType> &)
```

AST · строки 114–114

```
114 Возвращает msg
```

<a id="sym-1682851"></a>

## boost::locale::detail::string_cast_traits::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 119 · function

```
const char * boost::locale::detail::string_cast_traits::cast(const char * msg,std::string & buffer)
```

AST · строки 119–130

```
121 Если (is_us_ascii_string(msg))
122   Возвращает msg
123 Вызывает buffer.reserve(strlen(msg))
124 Объявляет — char c;
125 Цикл с условием — while((c = *msg++) != 0)
126   Если (is_us_ascii_char(c))
127     Обновляет buffer операцией += с c
129 Возвращает buffer.c_str()
```

<a id="sym-1682852"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 149 · function

```
boost::locale::basic_message::basic_message()
```

AST · строки 149–149

```
149 Инициализирует — : n_(0), c_id_(nullptr), c_context_(nullptr), c_plural_(nullptr)
149 Пустое тело функции.
```

<a id="sym-1682853"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 153 · function

```
boost::locale::basic_message::basic_message(const char_type * id)
```

AST · строки 153–153

```
153 Инициализирует — : n_(0), c_id_(id), c_context_(nullptr), c_plural_(nullptr)
153 Пустое тело функции.
```

<a id="sym-1682854"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 159 · function

```
boost::locale::basic_message::basic_message(const char_type * single,const char_type * plural,count_type n)
```

AST · строки 159–161

```
159 Инициализирует — : n_(n), c_id_(single), c_context_(nullptr), c_plural_(plural)
161 Пустое тело функции.
```

<a id="sym-1682855"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 166 · function

```
boost::locale::basic_message::basic_message(const char_type * context,const char_type * id)
```

AST · строки 166–168

```
166 Инициализирует — : n_(0), c_id_(id), c_context_(context), c_plural_(nullptr)
168 Пустое тело функции.
```

<a id="sym-1682856"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 174 · function

```
boost::locale::basic_message::basic_message(const char_type * context,const char_type * single,const char_type * plural,count_type n)
```

AST · строки 174–180

```
177 Инициализирует — : n_(n), c_id_(single), c_context_(context), c_plural_(plural)
180 Пустое тело функции.
```

<a id="sym-1682857"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 183 · function

```
boost::locale::basic_message::basic_message(const string_type & id)
```

AST · строки 183–185

```
183 Инициализирует — : n_(0), c_id_(nullptr), c_context_(nullptr), c_plural_(nullptr), id_(id)
185 Пустое тело функции.
```

<a id="sym-1682858"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 190 · function

```
boost::locale::basic_message::basic_message(const string_type & single,const string_type & plural,count_type number)
```

AST · строки 190–192

```
190 Инициализирует — : n_(number), c_id_(nullptr), c_context_(nullptr), c_plural_(nullptr), id_(single), plural_(plural)
192 Пустое тело функции.
```

<a id="sym-1682859"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 195 · function

```
boost::locale::basic_message::basic_message(const string_type & context,const string_type & id)
```

AST · строки 195–197

```
195 Инициализирует — : n_(0), c_id_(nullptr), c_context_(nullptr), c_plural_(nullptr), id_(id), context_(context)
197 Пустое тело функции.
```

<a id="sym-1682860"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 202 · function

```
boost::locale::basic_message::basic_message(const string_type & context,const string_type & single,const string_type & plural,count_type number)
```

AST · строки 202–208

```
205 Инициализирует — : n_(number), c_id_(nullptr), c_context_(nullptr), c_plural_(nullptr), id_(single), context_(context), plural_(plural)
208 Пустое тело функции.
```

<a id="sym-1682861"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 211 · prototype

```
boost::locale::basic_message::basic_message(const basic_message &)
```

Явное объявление · строки 211–211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682862"></a>

## boost::locale::basic_message::basic_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 212 · prototype

```
boost::locale::basic_message::basic_message(basic_message &&)
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1682863"></a>

## boost::locale::basic_message::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 215 · prototype

```
basic_message & boost::locale::basic_message::operator =(const basic_message &)
```

Явное объявление · строки 215–215

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1682864"></a>

## boost::locale::basic_message::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 217 · prototype

```
basic_message & boost::locale::basic_message::operator =(basic_message &&)
```

Явное объявление · строки 217–217

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1682865"></a>

## boost::locale::basic_message::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 221 · function

```
void boost::locale::basic_message::swap(basic_message & other)
```

AST · строки 221–231

```
223 Объявляет — using std::swap;
224 Вызывает swap(n_, other.n_)
225 Вызывает swap(c_id_, other.c_id_)
226 Вызывает swap(c_context_, other.c_context_)
227 Вызывает swap(c_plural_, other.c_plural_)
228 Вызывает swap(id_, other.id_)
229 Вызывает swap(context_, other.context_)
230 Вызывает swap(plural_, other.plural_)
```

<a id="sym-1682866"></a>

## boost::locale::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 232 · function

```
void boost::locale::swap(basic_message & x,basic_message & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 232–232

```
232 Вызывает x.swap(y)
```

<a id="sym-1682867"></a>

## boost::locale::basic_message::operator string_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 235 · function

```
boost::locale::basic_message::operator string_type() const
```

Возвращает результат str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 235–235

```
235 Возвращает str()
```

<a id="sym-1682868"></a>

## boost::locale::basic_message::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 238 · function

```
string_type boost::locale::basic_message::str() const
```

AST · строки 238–238

```
238 Возвращает str(std::locale())
```

<a id="sym-1682869"></a>

## boost::locale::basic_message::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 241 · function

```
string_type boost::locale::basic_message::str(const std::locale & locale) const
```

Возвращает результат str с аргументами locale, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает str(locale, 0)
```

<a id="sym-1682870"></a>

## boost::locale::basic_message::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 244 · function

```
string_type boost::locale::basic_message::str(const std::locale & locale,const std::string & domain_id) const
```

AST · строки 244–250

```
246 Объявляет — int id = 0;
247 Если (std::has_facet<facet_type>(locale))
248   Записывает в id значение std::use_facet<facet_type>(locale).domain(domain_id)
249 Возвращает str(locale, id)
```

<a id="sym-1682871"></a>

## boost::locale::basic_message::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 253 · function

```
string_type boost::locale::basic_message::str(const std::string & domain_id) const
```

AST · строки 253–253

```
253 Возвращает str(std::locale(), domain_id)
```

<a id="sym-1682872"></a>

## boost::locale::basic_message::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 256 · function

```
string_type boost::locale::basic_message::str(const std::locale & loc,int id) const
```

AST · строки 256–263

```
258 Объявляет — string_type buffer;
259 Объявляет — const char_type* ptr = write(loc, id, buffer);
260 Если (ptr != buffer.c_str())
261   Записывает в buffer значение ptr
262 Возвращает buffer
```

<a id="sym-1682873"></a>

## boost::locale::basic_message::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 267 · function

```
void boost::locale::basic_message::write(std::basic_ostream<char_type> & out) const
```

AST · строки 267–273

```
269 Объявляет — const std::locale& loc = out.getloc();
270 Объявляет — int id = ios_info::get(out).domain_id();
271 Объявляет — string_type buffer;
272 Операция — out << write(loc, id, buffer)
```

<a id="sym-1682874"></a>

## boost::locale::basic_message::plural

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 276 · function

```
const char_type * boost::locale::basic_message::plural() const
```

AST · строки 276–283

```
278 Если (c_plural_)
279   Возвращает c_plural_
280 Если (plural_.empty())
281   Возвращает nullptr
282 Возвращает plural_.c_str()
```

<a id="sym-1682875"></a>

## boost::locale::basic_message::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 284 · function

```
const char_type * boost::locale::basic_message::context() const
```

AST · строки 284–291

```
286 Если (c_context_)
287   Возвращает c_context_
288 Если (context_.empty())
289   Возвращает nullptr
290 Возвращает context_.c_str()
```

<a id="sym-1682876"></a>

## boost::locale::basic_message::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 293 · function

```
const char_type * boost::locale::basic_message::id() const
```

AST · строки 293–293

```
293 Возвращает c_id_ ? c_id_ : id_.c_str()
```

<a id="sym-1682877"></a>

## boost::locale::basic_message::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 295 · function

```
const char_type * boost::locale::basic_message::write(const std::locale & loc,int domain_id,string_type & buffer) const
```

AST · строки 295–327

```
297 Объявляет — static const char_type empty_string[1] = {0};
299 Объявляет — const char_type* id = this->id();
300 Объявляет — const char_type* context = this->context();
301 Объявляет — const char_type* plural = this->plural();
303 Если (*id == 0)
304   Возвращает empty_string
306 Объявляет — const facet_type* facet = nullptr;
307 Если (std::has_facet<facet_type>(loc))
308   Записывает в facet значение &std::use_facet<facet_type>(loc)
310 Объявляет — const char_type* translated = nullptr;
311 Если (facet)
312   Если (!plural)
313     Записывает в translated значение facet->get(domain_id, context, id)
314   Иначе
315     Записывает в translated значение facet->get(domain_id, context, id, n_)
318 Если (!translated)
319   Объявляет — const char_type* msg = plural ? (n_ == 1 ? id : plural) : id;
321   Если (facet)
322     Записывает в translated значение facet->convert(msg, buffer)
323   Иначе
324     Записывает в translated значение detail::string_cast_traits<char_type>::cast(msg, buffer)
326 Возвращает translated
```

<a id="sym-1682878"></a>

## boost::locale::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 359 · function

```
std::basic_ostream<CharType> & boost::locale::operator <<(std::basic_ostream<CharType> & out,const basic_message<CharType> & msg)
```

Границы Ctags · строки 359–363

```
361 Вызывает msg.write(out)
362 Возвращает out
```

<a id="sym-1682879"></a>

## boost::locale::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 370 · function

```
basic_message<CharType> boost::locale::translate(const CharType * msg)
```

AST · строки 370–373

```
372 Возвращает basic_message<CharType>(msg)
```

<a id="sym-1682880"></a>

## boost::locale::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 377 · function

```
basic_message<CharType> boost::locale::translate(const CharType * context,const CharType * msg)
```

AST · строки 377–380

```
379 Возвращает basic_message<CharType>(context, msg)
```

<a id="sym-1682881"></a>

## boost::locale::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 384 · function

```
basic_message<CharType> boost::locale::translate(const CharType * single,const CharType * plural,count_type n)
```

AST · строки 384–387

```
386 Возвращает basic_message<CharType>(single, plural, n)
```

<a id="sym-1682882"></a>

## boost::locale::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 392 · function

```
basic_message<CharType> boost::locale::translate(const CharType * context,const CharType * single,const CharType * plural,count_type n)
```

AST · строки 392–395

```
394 Возвращает basic_message<CharType>(context, single, plural, n)
```

<a id="sym-1682883"></a>

## boost::locale::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 399 · function

```
basic_message<CharType> boost::locale::translate(const std::basic_string<CharType> & msg)
```

AST · строки 399–402

```
401 Возвращает basic_message<CharType>(msg)
```

<a id="sym-1682884"></a>

## boost::locale::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 406 · function

```
basic_message<CharType> boost::locale::translate(const std::basic_string<CharType> & context,const std::basic_string<CharType> & msg)
```

AST · строки 406–410

```
409 Возвращает basic_message<CharType>(context, msg)
```

<a id="sym-1682885"></a>

## boost::locale::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 414 · function

```
basic_message<CharType> boost::locale::translate(const std::basic_string<CharType> & context,const std::basic_string<CharType> & single,const std::basic_string<CharType> & plural,count_type n)
```

AST · строки 414–420

```
419 Возвращает basic_message<CharType>(context, single, plural, n)
```

<a id="sym-1682886"></a>

## boost::locale::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 425 · function

```
basic_message<CharType> boost::locale::translate(const std::basic_string<CharType> & single,const std::basic_string<CharType> & plural,count_type n)
```

AST · строки 425–428

```
427 Возвращает basic_message<CharType>(single, plural, n)
```

<a id="sym-1682887"></a>

## boost::locale::gettext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 436 · function

```
std::basic_string<CharType> boost::locale::gettext(const CharType * id,const std::locale & loc=std::locale ())
```

AST · строки 436–439

```
438 Возвращает basic_message<CharType>(id).str(loc)
```

<a id="sym-1682888"></a>

## boost::locale::ngettext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 443 · function

```
std::basic_string<CharType> boost::locale::ngettext(const CharType * s,const CharType * p,count_type n,const std::locale & loc=std::locale ())
```

AST · строки 443–446

```
445 Возвращает basic_message<CharType>(s, p, n).str(loc)
```

<a id="sym-1682889"></a>

## boost::locale::dgettext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 450 · function

```
std::basic_string<CharType> boost::locale::dgettext(const char * domain,const CharType * id,const std::locale & loc=std::locale ())
```

AST · строки 450–453

```
452 Возвращает basic_message<CharType>(id).str(loc, domain)
```

<a id="sym-1682890"></a>

## boost::locale::dngettext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 457 · function

```
std::basic_string<CharType> boost::locale::dngettext(const char * domain,const CharType * s,const CharType * p,count_type n,const std::locale & loc=std::locale ())
```

AST · строки 457–464

```
463 Возвращает basic_message<CharType>(s, p, n).str(loc, domain)
```

<a id="sym-1682891"></a>

## boost::locale::pgettext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 469 · function

```
std::basic_string<CharType> boost::locale::pgettext(const CharType * context,const CharType * id,const std::locale & loc=std::locale ())
```

AST · строки 469–472

```
471 Возвращает basic_message<CharType>(context, id).str(loc)
```

<a id="sym-1682892"></a>

## boost::locale::npgettext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 476 · function

```
std::basic_string<CharType> boost::locale::npgettext(const CharType * context,const CharType * s,const CharType * p,count_type n,const std::locale & loc=std::locale ())
```

AST · строки 476–483

```
482 Возвращает basic_message<CharType>(context, s, p, n).str(loc)
```

<a id="sym-1682893"></a>

## boost::locale::dpgettext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 488 · function

```
std::basic_string<CharType> boost::locale::dpgettext(const char * domain,const CharType * context,const CharType * id,const std::locale & loc=std::locale ())
```

AST · строки 488–491

```
490 Возвращает basic_message<CharType>(context, id).str(loc, domain)
```

<a id="sym-1682894"></a>

## boost::locale::dnpgettext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 495 · function

```
std::basic_string<CharType> boost::locale::dnpgettext(const char * domain,const CharType * context,const CharType * s,const CharType * p,count_type n,const std::locale & loc=std::locale ())
```

AST · строки 495–503

```
502 Возвращает basic_message<CharType>(context, s, p, n).str(loc, domain)
```

<a id="sym-1682895"></a>

## boost::locale::as::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 514 · function

```
std::basic_ostream<CharType> & boost::locale::as::detail::operator <<(std::basic_ostream<CharType> & out,const set_domain & dom)
```

Границы Ctags · строки 514–519

```
516 Объявляет — int id = std::use_facet<message_format<CharType>>(out.getloc()).domain(dom.domain_id);
517 Вызывает ios_info::get(out).domain_id(id)
518 Возвращает out
```

<a id="sym-1682896"></a>

## boost::locale::as::domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/message.hpp, строка 537 · function

```
unspecified_type boost::locale::as::domain(const std::string & id)
```

AST · строки 537–541

```
539 Объявляет — detail::set_domain tmp = {id};
540 Возвращает tmp
```

<a id="sym-1682897"></a>

## boost::locale::time_zone::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/time_zone.hpp, строка 27 · prototype

```
BOOST_LOCALE_DECL std::string boost::locale::time_zone::global()
```

Комментарий исходника

```
Get global time zone identifier. If empty, system time zone is used
```

<a id="sym-1682898"></a>

## boost::locale::time_zone::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/time_zone.hpp, строка 29 · prototype

```
BOOST_LOCALE_DECL std::string boost::locale::time_zone::global(const std::string & new_tz)
```

Комментарий исходника

```
Set global time zone identifier returning previous one. If empty, system time zone is used
```

<a id="sym-1682899"></a>

## boost::locale::utf::is_valid_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 30 · function

```
bool boost::locale::utf::is_valid_codepoint(code_point v)
```

AST · строки 30–37

```
32 Если (v > 0x10FFFF)
33   Возвращает false
34 Если (0xD800 <= v && v <= 0xDFFF)
35   Возвращает false
36 Возвращает true
```

<a id="sym-1682900"></a>

## boost::locale::utf::utf_traits::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 60 · prototype

```
code_point boost::locale::utf::utf_traits::decode(Iterator & p,Iterator e)
```

[Разбор связанной реализации](symbols-1683.md#sym-1682911)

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

<a id="sym-1682901"></a>

## boost::locale::utf::utf_traits::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 73 · prototype

```
int boost::locale::utf::utf_traits::width(code_point value)
```

[Разбор связанной реализации](symbols-1683.md#sym-1682908)

Комментарий исходника

```
The width of specific code point in the code units.

Requirement: value is a valid Unicode code point
Returns value in range [1..max_width]
```

<a id="sym-1682902"></a>

## boost::locale::utf::utf_traits::trail_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 78 · prototype

```
int boost::locale::utf::utf_traits::trail_length(char_type c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1683.md#sym-1682907) · [вариант 2](symbols-1683.md#sym-1682917) · [вариант 3](symbols-1683.md#sym-1682924)

Комментарий исходника

```
Get the size of the trail part of variable length encoded sequence.

Returns -1 if C is not valid lead character
```

<a id="sym-1682903"></a>

## boost::locale::utf::utf_traits::is_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 80 · prototype

```
bool boost::locale::utf::utf_traits::is_trail(char_type c)
```

[Разбор связанной реализации](symbols-1683.md#sym-1682918)

Комментарий исходника

```
Returns true if c is trail code unit, always false for UTF-32
```

<a id="sym-1682904"></a>

## boost::locale::utf::utf_traits::is_lead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 82 · prototype

```
bool boost::locale::utf::utf_traits::is_lead(char_type c)
```

[Разбор связанной реализации](symbols-1683.md#sym-1682919)

Комментарий исходника

```
Returns true if c is lead code unit, always true of UTF-32
```

<a id="sym-1682905"></a>

## boost::locale::utf::utf_traits::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 93 · prototype

```
Iterator boost::locale::utf::utf_traits::encode(code_point value,Iterator out)
```

[Разбор связанной реализации](symbols-1683.md#sym-1682913)

Комментарий исходника

```
Convert valid Unicode code point \a value to the UTF sequence.

Requirements:

- \a value is valid code point
- \a out is an output iterator should be able to accept at least width(value) units

Returns the iterator past the last written code unit.
```

<a id="sym-1682906"></a>

## boost::locale::utf::utf_traits::decode_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 99 · prototype

```
code_point boost::locale::utf::utf_traits::decode_valid(Iterator & p)
```

[Разбор связанной реализации](symbols-1683.md#sym-1682912)

Комментарий исходника

```
Decodes valid UTF sequence that is pointed by p into code point.

If the sequence is invalid or points to end the behavior is undefined
```

<a id="sym-1682907"></a>

## boost::locale::utf::utf_traits::trail_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 111 · function

```
int boost::locale::utf::utf_traits::trail_length(char_type ci)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOCALE_UTF_HPP_INCLUDED
#ifdef BOOST_LOCALE_DOXYGEN → #else
```

AST · строки 111–125

```
113 Объявляет — unsigned char c = ci;
114 Если (c < 128)
115   Возвращает 0
116 Если (BOOST_UNLIKELY(c < 194))
117   Возвращает -1
118 Если (c < 224)
119   Возвращает 1
120 Если (c < 240)
121   Возвращает 2
122 Если (BOOST_LIKELY(c <= 244))
123   Возвращает 3
124 Возвращает -1
```

<a id="sym-1682908"></a>

## boost::locale::utf::utf_traits::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 129 · function

```
int boost::locale::utf::utf_traits::width(code_point value)
```

AST · строки 129–139

```
131 Если (value <= 0x7F)
132   Возвращает 1
133 Иначе
133   Если (value <= 0x7FF)
134     Возвращает 2
135   Иначе
135     Если (BOOST_LIKELY(value <= 0xFFFF))
136       Возвращает 3
137     Иначе
138       Возвращает 4
```

<a id="sym-1682909"></a>

## boost::locale::utf::utf_traits::is_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 141 · function

```
bool boost::locale::utf::utf_traits::is_trail(char_type ci)
```

AST · строки 141–145

```
143 Объявляет — unsigned char c = ci;
144 Возвращает (c & 0xC0) == 0x80
```

<a id="sym-1682910"></a>

## boost::locale::utf::utf_traits::is_lead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 147 · function

```
bool boost::locale::utf::utf_traits::is_lead(char_type ci)
```

AST · строки 147–147

```
147 Возвращает !is_trail(ci)
```

<a id="sym-1682911"></a>

## boost::locale::utf::utf_traits::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 150 · function

```
code_point boost::locale::utf::utf_traits::decode(Iterator & p,Iterator e)
```

AST · строки 150–208

```
152 Если (BOOST_UNLIKELY(p == e))
153   Возвращает incomplete
155 Объявляет — unsigned char lead = *p++;
158 Объявляет — int trail_size = trail_length(lead);
160 Если (BOOST_UNLIKELY(trail_size < 0))
161   Возвращает illegal
165 Если (trail_size == 0)
166   Возвращает lead
168 Объявляет — code_point c = lead & ((1 << (6 - trail_size)) - 1);
171 Объявляет — unsigned char tmp;
172 Выбор ветви — switch(trail_size)
173   Ветка 3
174     Если (BOOST_UNLIKELY(p == e))
175       Возвращает incomplete
176     Записывает в tmp значение *p++
177     Если (!is_trail(tmp))
178       Возвращает illegal
179     Записывает в c значение (c << 6) | (tmp & 0x3F)
180     Операция — BOOST_FALLTHROUGH
181   Ветка 2
182     Если (BOOST_UNLIKELY(p == e))
183       Возвращает incomplete
184     Записывает в tmp значение *p++
185     Если (!is_trail(tmp))
186       Возвращает illegal
187     Записывает в c значение (c << 6) | (tmp & 0x3F)
188     Операция — BOOST_FALLTHROUGH
189   Ветка 1
190     Если (BOOST_UNLIKELY(p == e))
191       Возвращает incomplete
192     Записывает в tmp значение *p++
193     Если (!is_trail(tmp))
194       Возвращает illegal
195     Записывает в c значение (c << 6) | (tmp & 0x3F)
200 Если (BOOST_UNLIKELY(!is_valid_codepoint(c)))
201   Возвращает illegal
204 Если (BOOST_UNLIKELY(width(c) != trail_size + 1))
205   Возвращает illegal
207 Возвращает c
```

<a id="sym-1682912"></a>

## boost::locale::utf::utf_traits::decode_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 211 · function

```
code_point boost::locale::utf::utf_traits::decode_valid(Iterator & p)
```

AST · строки 211–235

```
213 Объявляет — unsigned char lead = *p++;
214 Если (lead < 192)
215   Возвращает lead
217 Объявляет — int trail_size;
219 Если (lead < 224)
220   Записывает в trail_size значение 1
221 Иначе
221   Если (BOOST_LIKELY(lead < 240))
222     Записывает в trail_size значение 2
223   Иначе
224     Записывает в trail_size значение 3
226 Объявляет — code_point c = lead & ((1 << (6 - trail_size)) - 1);
228 Выбор ветви — switch(trail_size)
229   Ветка 3
229     Записывает в c значение (c << 6) | (static_cast<unsigned char>(*p++) & 0x3F)
229     Операция — BOOST_FALLTHROUGH
230   Ветка 2
230     Записывает в c значение (c << 6) | (static_cast<unsigned char>(*p++) & 0x3F)
230     Операция — BOOST_FALLTHROUGH
231   Ветка 1
231     Записывает в c значение (c << 6) | (static_cast<unsigned char>(*p++) & 0x3F)
234 Возвращает c
```

<a id="sym-1682913"></a>

## boost::locale::utf::utf_traits::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 238 · function

```
Iterator boost::locale::utf::utf_traits::encode(code_point value,Iterator out)
```

AST · строки 238–256

```
240 Если (value <= 0x7F)
241   Записывает в *out++ значение static_cast<char_type>(value)
242 Иначе
242   Если (value <= 0x7FF)
243     Записывает в *out++ значение static_cast<char_type>((value >> 6) | 0xC0)
244     Записывает в *out++ значение static_cast<char_type>((value & 0x3F) | 0x80)
245   Иначе
245     Если (BOOST_LIKELY(value <= 0xFFFF))
246       Записывает в *out++ значение static_cast<char_type>((value >> 12) | 0xE0)
247       Записывает в *out++ значение static_cast<char_type>(((value >> 6) & 0x3F) | 0x80)
248       Записывает в *out++ значение static_cast<char_type>((value & 0x3F) | 0x80)
249     Иначе
250       Записывает в *out++ значение static_cast<char_type>((value >> 18) | 0xF0)
251       Записывает в *out++ значение static_cast<char_type>(((value >> 12) & 0x3F) | 0x80)
252       Записывает в *out++ значение static_cast<char_type>(((value >> 6) & 0x3F) | 0x80)
253       Записывает в *out++ значение static_cast<char_type>((value & 0x3F) | 0x80)
255 Возвращает out
```

<a id="sym-1682914"></a>

## boost::locale::utf::utf_traits::is_first_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 264 · function

```
bool boost::locale::utf::utf_traits::is_first_surrogate(uint16_t x)
```

AST · строки 264–264

```
264 Возвращает 0xD800 <= x && x <= 0xDBFF
```

<a id="sym-1682915"></a>

## boost::locale::utf::utf_traits::is_second_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 265 · function

```
bool boost::locale::utf::utf_traits::is_second_surrogate(uint16_t x)
```

AST · строки 265–265

```
265 Возвращает 0xDC00 <= x && x <= 0xDFFF
```

<a id="sym-1682916"></a>

## boost::locale::utf::utf_traits::combine_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 266 · function

```
code_point boost::locale::utf::utf_traits::combine_surrogate(uint16_t w1,uint16_t w2)
```

AST · строки 266–269

```
268 Возвращает ((code_point(w1 & 0x3FF) << 10) | (w2 & 0x3FF)) + 0x10000
```

<a id="sym-1682917"></a>

## boost::locale::utf::utf_traits::trail_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 270 · function

```
int boost::locale::utf::utf_traits::trail_length(char_type c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOCALE_UTF_HPP_INCLUDED
#ifdef BOOST_LOCALE_DOXYGEN → #else
```

AST · строки 270–277

```
272 Если (is_first_surrogate(c))
273   Возвращает 1
274 Если (is_second_surrogate(c))
275   Возвращает -1
276 Возвращает 0
```

<a id="sym-1682918"></a>

## boost::locale::utf::utf_traits::is_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 280 · function

```
bool boost::locale::utf::utf_traits::is_trail(char_type c)
```

Возвращает результат is_second_surrogate с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает is_second_surrogate(c)
```

<a id="sym-1682919"></a>

## boost::locale::utf::utf_traits::is_lead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 282 · function

```
bool boost::locale::utf::utf_traits::is_lead(char_type c)
```

AST · строки 282–282

```
282 Возвращает !is_second_surrogate(c)
```

<a id="sym-1682920"></a>

## boost::locale::utf::utf_traits::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 285 · function

```
code_point boost::locale::utf::utf_traits::decode(It & current,It last)
```

AST · строки 285–300

```
287 Если (BOOST_UNLIKELY(current == last))
288   Возвращает incomplete
289 Объявляет — uint16_t w1 = *current++;
290 Если (BOOST_LIKELY(w1 < 0xD800 || 0xDFFF < w1))
291   Возвращает w1
292 Если (w1 > 0xDBFF)
293   Возвращает illegal
294 Если (current == last)
295   Возвращает incomplete
296 Объявляет — uint16_t w2 = *current++;
297 Если (w2 < 0xDC00 || 0xDFFF < w2)
298   Возвращает illegal
299 Возвращает combine_surrogate(w1, w2)
```

<a id="sym-1682921"></a>

## boost::locale::utf::utf_traits::decode_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 302 · function

```
code_point boost::locale::utf::utf_traits::decode_valid(It & current)
```

AST · строки 302–309

```
304 Объявляет — uint16_t w1 = *current++;
305 Если (BOOST_LIKELY(w1 < 0xD800 || 0xDFFF < w1))
306   Возвращает w1
307 Объявляет — uint16_t w2 = *current++;
308 Возвращает combine_surrogate(w1, w2)
```

<a id="sym-1682922"></a>

## boost::locale::utf::utf_traits::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 312 · function

```
int boost::locale::utf::utf_traits::width(code_point u)
```

AST · строки 312–312

```
312 Возвращает u >= 0x10000 ? 2 : 1
```

<a id="sym-1682923"></a>

## boost::locale::utf::utf_traits::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 314 · function

```
It boost::locale::utf::utf_traits::encode(code_point u,It out)
```

AST · строки 314–324

```
316 Если (BOOST_LIKELY(u <= 0xFFFF))
317   Записывает в *out++ значение static_cast<char_type>(u)
318 Иначе
319   Обновляет u операцией -= с 0x10000
320   Записывает в *out++ значение static_cast<char_type>(0xD800 | (u >> 10))
321   Записывает в *out++ значение static_cast<char_type>(0xDC00 | (u & 0x3FF))
323 Возвращает out
```

<a id="sym-1682924"></a>

## boost::locale::utf::utf_traits::trail_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 330 · function

```
int boost::locale::utf::utf_traits::trail_length(char_type c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOCALE_UTF_HPP_INCLUDED
#ifdef BOOST_LOCALE_DOXYGEN → #else
```

AST · строки 330–335

```
332 Если (is_valid_codepoint(c))
333   Возвращает 0
334 Возвращает -1
```

<a id="sym-1682925"></a>

## boost::locale::utf::utf_traits::is_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 336 · function

```
bool boost::locale::utf::utf_traits::is_trail(char_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 336–336

```
336 Возвращает false
```

<a id="sym-1682926"></a>

## boost::locale::utf::utf_traits::is_lead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 337 · function

```
bool boost::locale::utf::utf_traits::is_lead(char_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 337–337

```
337 Возвращает true
```

<a id="sym-1682927"></a>

## boost::locale::utf::utf_traits::decode_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 340 · function

```
code_point boost::locale::utf::utf_traits::decode_valid(It & current)
```

AST · строки 340–343

```
342 Возвращает *current++
```

<a id="sym-1682928"></a>

## boost::locale::utf::utf_traits::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 346 · function

```
code_point boost::locale::utf::utf_traits::decode(It & current,It last)
```

AST · строки 346–354

```
348 Если (BOOST_UNLIKELY(current == last))
349   Возвращает boost::locale::utf::incomplete
350 Объявляет — code_point c = *current++;
351 Если (BOOST_UNLIKELY(!is_valid_codepoint(c)))
352   Возвращает boost::locale::utf::illegal
353 Возвращает c
```

<a id="sym-1682929"></a>

## boost::locale::utf::utf_traits::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 356 · function

```
int boost::locale::utf::utf_traits::width(code_point)
```

AST · строки 356–356

```
356 Возвращает 1
```

<a id="sym-1682930"></a>

## boost::locale::utf::utf_traits::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf.hpp, строка 358 · function

```
It boost::locale::utf::utf_traits::encode(code_point u,It out)
```

AST · строки 358–362

```
360 Записывает в *out++ значение static_cast<char_type>(u)
361 Возвращает out
```

<a id="sym-1682931"></a>

## boost::locale::utf8_codecvt::utf8_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf8_codecvt.hpp, строка 25 · function

```
boost::locale::utf8_codecvt::utf8_codecvt(size_t refs=0)
```

AST · строки 25–25

```
25 Инициализирует — : generic_codecvt<CharType, utf8_codecvt<CharType>>(refs)
25 Пустое тело функции.
```

<a id="sym-1682932"></a>

## boost::locale::utf8_codecvt::max_encoding_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf8_codecvt.hpp, строка 27 · function

```
int boost::locale::utf8_codecvt::max_encoding_length()
```

AST · строки 27–27

```
27 Возвращает 4
```

<a id="sym-1682933"></a>

## boost::locale::utf8_codecvt::initial_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf8_codecvt.hpp, строка 29 · function

```
state_type boost::locale::utf8_codecvt::initial_state(generic_codecvt_base::initial_convertion_state)
```

Возвращает результат state_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает state_type()
```

<a id="sym-1682934"></a>

## boost::locale::utf8_codecvt::to_unicode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf8_codecvt.hpp, строка 33 · function

```
utf::code_point boost::locale::utf8_codecvt::to_unicode(state_type &,const char * & begin,const char * end)
```

AST · строки 33–41

```
35 Объявляет — const char* p = begin;
37 Объявляет — utf::code_point c = utf::utf_traits<char>::decode(p, end);
38 Если (c != utf::illegal && c != utf::incomplete)
39   Записывает в begin значение p
40 Возвращает c
```

<a id="sym-1682935"></a>

## boost::locale::utf8_codecvt::from_unicode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/utf8_codecvt.hpp, строка 43 · function

```
utf::len_or_error boost::locale::utf8_codecvt::from_unicode(state_type &,utf::code_point u,char * begin,const char * end)
```

AST · строки 43–51

```
45 Вызывает BOOST_ASSERT(utf::is_valid_codepoint(u))
46 Объявляет — const auto width = utf::utf_traits<char>::width(u);
47 Если (width > end - begin)
48   Возвращает utf::incomplete
49 Вызывает utf::utf_traits<char>::encode(u, begin)
50 Возвращает width
```

<a id="sym-1682936"></a>

## boost::locale::util::get_system_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 35 · prototype

```
BOOST_LOCALE_DECL std::string boost::locale::util::get_system_locale(bool use_utf8_on_windows=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682937"></a>

## boost::locale::util::create_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 53 · prototype

```
BOOST_LOCALE_DECL std::locale boost::locale::util::create_info(const std::locale & in,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682938"></a>

## boost::locale::util::base_converter::~base_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 78 · prototype

```
boost::locale::util::base_converter::~base_converter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682939"></a>

## boost::locale::util::base_converter::max_len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 82 · function

```
int boost::locale::util::base_converter::max_len() const
```

AST · строки 82–82

```
82 Возвращает 1
```

<a id="sym-1682940"></a>

## boost::locale::util::base_converter::is_thread_safe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 91 · function

```
bool boost::locale::util::base_converter::is_thread_safe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-1682941"></a>

## boost::locale::util::base_converter::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 94 · function

```
base_converter * boost::locale::util::base_converter::clone() const
```

AST · строки 94–98

```
96 Вызывает BOOST_ASSERT(typeid(*this) == typeid(base_converter))
97 Возвращает new base_converter()
```

<a id="sym-1682942"></a>

## boost::locale::util::base_converter::to_unicode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 114 · function

```
utf::code_point boost::locale::util::base_converter::to_unicode(const char * & begin,const char * end)
```

AST · строки 114–124

```
116 Если (begin == end)
117   Возвращает incomplete
118 Объявляет — unsigned char cp = *begin;
119 Если (cp <= 0x7F)
120   Операция — begin++
121   Возвращает cp
123 Возвращает illegal
```

<a id="sym-1682943"></a>

## boost::locale::util::base_converter::from_unicode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 136 · function

```
utf::len_or_error boost::locale::util::base_converter::from_unicode(utf::code_point u,char * begin,const char * end)
```

AST · строки 136–144

```
138 Если (begin == end)
139   Возвращает incomplete
140 Если (u >= 0x80)
141   Возвращает illegal
142 Записывает в *begin значение static_cast<char>(u)
143 Возвращает 1
```

<a id="sym-1682944"></a>

## boost::locale::util::create_utf8_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 149 · prototype

```
BOOST_LOCALE_DECL std::unique_ptr<base_converter> boost::locale::util::create_utf8_converter()
```

Комментарий исходника

```
This function creates a \a base_converter that can be used for conversion between UTF-8 and
Unicode code points
```

<a id="sym-1682945"></a>

## boost::locale::util::create_utf8_converter_unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 152 · function

```
boost::locale::util::create_utf8_converter_unique_ptr()
```

Возвращает результат create_utf8_converter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает create_utf8_converter()
```

<a id="sym-1682946"></a>

## boost::locale::util::create_simple_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 162 · prototype

```
BOOST_LOCALE_DECL std::unique_ptr<base_converter> boost::locale::util::create_simple_converter(const std::string & encoding)
```

Комментарий исходника

```
This function creates a \a base_converter that can be used for conversion between single byte
character encodings like ISO-8859-1, koi8-r, windows-1255 and Unicode code points,

If \a encoding is not supported, empty pointer is returned.
So you should check whether the returned pointer is valid/non-NULL
```

<a id="sym-1682947"></a>

## boost::locale::util::create_simple_converter_unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 165 · function

```
boost::locale::util::create_simple_converter_unique_ptr(const std::string & encoding)
```

Возвращает результат create_simple_converter с аргументами encoding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает create_simple_converter(encoding)
```

<a id="sym-1682948"></a>

## boost::locale::util::create_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 181 · prototype

```
BOOST_LOCALE_DECL std::locale boost::locale::util::create_codecvt(const std::locale & in,std::unique_ptr<base_converter> cvt,char_facet_t type)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-1683.md#sym-1682949)

<a id="sym-1682949"></a>

## boost::locale::util::create_codecvt_from_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 184 · function

```
boost::locale::util::create_codecvt_from_pointer(const std::locale & in,base_converter * cvt,char_facet_t type)
```

AST · строки 184–187

```
186 Возвращает create_codecvt(in, std::unique_ptr<base_converter>(cvt), type)
```

<a id="sym-1682950"></a>

## boost::locale::util::create_utf8_converter_new_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 190 · prototype

```
boost::locale::util::create_utf8_converter_new_ptr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682951"></a>

## boost::locale::util::create_simple_converter_new_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 193 · prototype

```
boost::locale::util::create_simple_converter_new_ptr(const std::string & encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682952"></a>

## boost::locale::util::create_utf8_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 198 · prototype

```
BOOST_LOCALE_DECL std::locale boost::locale::util::create_utf8_codecvt(const std::locale & in,char_facet_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682953"></a>

## boost::locale::util::create_simple_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util.hpp, строка 206 · prototype

```
BOOST_LOCALE_DECL std::locale boost::locale::util::create_simple_codecvt(const std::locale & in,const std::string & encoding,char_facet_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682954"></a>

## boost::locale::util::locale_data::locale_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 32 · prototype

```
boost::locale::util::locale_data::locale_data()
```

Комментарий исходника

```
Default to C locale with US-ASCII encoding
```

<a id="sym-1682955"></a>

## boost::locale::util::locale_data::locale_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 36 · prototype

```
boost::locale::util::locale_data::locale_data(const std::string & locale_name)
```

Комментарий исходника

```
Construct from the parsed locale \see \ref parse

\throws std::invalid_argument: parsing failed
```

<a id="sym-1682956"></a>

## boost::locale::util::locale_data::language

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 39 · function

```
const std::string & boost::locale::util::locale_data::language() const
```

Границы Ctags · строки 39–39

```
39 Возвращает language_
```

<a id="sym-1682957"></a>

## boost::locale::util::locale_data::script

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 41 · function

```
const std::string & boost::locale::util::locale_data::script() const
```

Границы Ctags · строки 41–41

```
41 Возвращает script_
```

<a id="sym-1682958"></a>

## boost::locale::util::locale_data::country

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 43 · function

```
const std::string & boost::locale::util::locale_data::country() const
```

Границы Ctags · строки 43–43

```
43 Возвращает country_
```

<a id="sym-1682959"></a>

## boost::locale::util::locale_data::encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 45 · function

```
const std::string & boost::locale::util::locale_data::encoding() const
```

Границы Ctags · строки 45–45

```
45 Возвращает encoding_
```

<a id="sym-1682960"></a>

## boost::locale::util::locale_data::encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 48 · prototype

```
locale_data & boost::locale::util::locale_data::encoding(std::string new_encoding,bool uppercase=true)
```

Комментарий исходника

```
Set encoding, will be made uppercase by default as-if it was parsed
Returns \c *this for chaining
```

<a id="sym-1682961"></a>

## boost::locale::util::locale_data::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 50 · function

```
const std::string & boost::locale::util::locale_data::variant() const
```

Границы Ctags · строки 50–50

```
50 Возвращает variant_
```

<a id="sym-1682962"></a>

## boost::locale::util::locale_data::is_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 52 · function

```
bool boost::locale::util::locale_data::is_utf8() const
```

AST · строки 52–52

```
52 Возвращает utf8_
```

<a id="sym-1682963"></a>

## boost::locale::util::locale_data::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 63 · prototype

```
bool boost::locale::util::locale_data::parse(const std::string & locale_name)
```

Комментарий исходника

```
Parse a locale identifier of the form `[language[_script][_territory][.codeset][@modifier]]`

Allows a dash as the delimiter: `[language-territory]`
Return true if the identifier is valid:
- `language` is given and consists of ASCII letters
- `script` is only considered if it consists of exactly 4 ASCII letters
- `territory`, if given, consists of ASCII letters (usually ISO-3166)
- Any field started by a delimiter (`_`, `-`, `.`, `@`) is not empty
Otherwise parsing is aborted. Valid values already parsed stay set, other are defaulted.
```

<a id="sym-1682964"></a>

## boost::locale::util::locale_data::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 67 · prototype

```
std::string boost::locale::util::locale_data::to_string() const
```

Комментарий исходника

```
Get a representation in the form `[language[_territory][.codeset][@modifier]]`
codeset is omitted if it is US-ASCII
```

<a id="sym-1682965"></a>

## boost::locale::util::locale_data::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 70 · prototype

```
void boost::locale::util::locale_data::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1682966"></a>

## boost::locale::util::locale_data::parse_from_lang

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 71 · prototype

```
bool boost::locale::util::locale_data::parse_from_lang(const std::string & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682967"></a>

## boost::locale::util::locale_data::parse_from_script

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 72 · prototype

```
bool boost::locale::util::locale_data::parse_from_script(const std::string & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682968"></a>

## boost::locale::util::locale_data::parse_from_country

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 73 · prototype

```
bool boost::locale::util::locale_data::parse_from_country(const std::string & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682969"></a>

## boost::locale::util::locale_data::parse_from_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 74 · prototype

```
bool boost::locale::util::locale_data::parse_from_encoding(const std::string & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682970"></a>

## boost::locale::util::locale_data::parse_from_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/locale_data.hpp, строка 75 · prototype

```
bool boost::locale::util::locale_data::parse_from_variant(const std::string & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1682971"></a>

## boost::locale::util::str_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/string.hpp, строка 16 · function

```
Char * boost::locale::util::str_end(Char * str)
```

AST · строки 16–21

```
18 Цикл с условием — while(*str)
19   Операция — ++str
20 Возвращает str
```

<a id="sym-1682972"></a>

## boost::locale::util::is_upper_ascii

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/string.hpp, строка 23 · function

```
bool boost::locale::util::is_upper_ascii(const char c)
```

AST · строки 23–26

```
25 Возвращает 'A' <= c && c <= 'Z'
```

<a id="sym-1682973"></a>

## boost::locale::util::is_lower_ascii

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/string.hpp, строка 28 · function

```
bool boost::locale::util::is_lower_ascii(const char c)
```

AST · строки 28–31

```
30 Возвращает 'a' <= c && c <= 'z'
```

<a id="sym-1682974"></a>

## boost::locale::util::is_numeric_ascii

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/string.hpp, строка 33 · function

```
bool boost::locale::util::is_numeric_ascii(const char c)
```

AST · строки 33–36

```
35 Возвращает '0' <= c && c <= '9'
```

<a id="sym-1682975"></a>

## boost::locale::util::to_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/locale/util/string.hpp, строка 39 · function

```
char boost::locale::util::to_char(unsigned char c)
```

AST · строки 39–42

```
41 Возвращает static_cast<char>((c - (std::numeric_limits<char>::min)()) + (std::numeric_limits<char>::min)())
```

<a id="sym-1682976"></a>

## boost::lockfree::detail::copy_convertible::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/copy_payload.hpp, строка 24 · function

```
void boost::lockfree::detail::copy_convertible::copy(T & t,U & u)
```

Выполняет присваивание u из t. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в u значение t
```

<a id="sym-1682977"></a>

## boost::lockfree::detail::copy_constructible_and_copyable::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/copy_payload.hpp, строка 33 · function

```
void boost::lockfree::detail::copy_constructible_and_copyable::copy(T & t,U & u)
```

AST · строки 33–36

```
35 Записывает в u значение U( t )
```

<a id="sym-1682978"></a>

## boost::lockfree::detail::copy_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/copy_payload.hpp, строка 40 · function

```
void boost::lockfree::detail::copy_payload(T & t,U & u)
```

AST · строки 40–45

```
42 Объявляет — static constexpr bool is_convertible = std::is_convertible< T, U >::value;
43 Операция — typedef std::conditional_t< is_convertible, copy_convertible, copy_constructible_and_copyable > copy_type;
44 Вызывает copy_type::copy( t, u )
```

<a id="sym-1682979"></a>

## boost::lockfree::detail::freelist_stack::freelist_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 53 · function

```
boost::lockfree::detail::freelist_stack::freelist_stack(Allocator const & alloc,std::size_t n=0)
```

AST · строки 53–66

```
53 Инициализирует — : Alloc( alloc ), pool_( tagged_node_ptr( NULL ) )
57 Цикл — for ( std::size_t i = 0; i != n; ++i )
58   Объявляет — T* node = Alloc::allocate( 1 );
59   Вызывает std::memset( (void*)node, 0, sizeof( T ) )
60   Ветка препроцессора — #ifdef BOOST_LOCKFREE_FREELIST_INIT_RUNS_DTOR
61     Вызывает destruct< false >( node )
62     Ветка препроцессора — #else
63       Вызывает deallocate< false >( node )
```

<a id="sym-1682980"></a>

## boost::lockfree::detail::freelist_stack::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 69 · function

```
void boost::lockfree::detail::freelist_stack::reserve(std::size_t count)
```

AST · строки 69–76

```
71 Цикл — for ( std::size_t i = 0; i != count; ++i )
72   Объявляет — T* node = Alloc::allocate( 1 );
73   Вызывает std::memset( (void*)node, 0, sizeof( T ) )
74   Вызывает deallocate< ThreadSafe >( node )
```

<a id="sym-1682981"></a>

## boost::lockfree::detail::freelist_stack::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 79 · function

```
T * boost::lockfree::detail::freelist_stack::construct(void)
```

AST · строки 79–85

```
81 Объявляет — T* node = allocate< ThreadSafe, Bounded >();
82 Если ( node )
83   Операция — new ( node ) T()
84 Возвращает node
```

<a id="sym-1682982"></a>

## boost::lockfree::detail::freelist_stack::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 88 · function

```
T * boost::lockfree::detail::freelist_stack::construct(const ArgumentType & arg)
```

AST · строки 88–94

```
90 Объявляет — T* node = allocate< ThreadSafe, Bounded >();
91 Если ( node )
92   Операция — new ( node ) T( arg )
93 Возвращает node
```

<a id="sym-1682983"></a>

## boost::lockfree::detail::freelist_stack::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 97 · function

```
T * boost::lockfree::detail::freelist_stack::construct(ArgumentType && arg)
```

AST · строки 97–103

```
99 Объявляет — T* node = allocate< ThreadSafe, Bounded >();
100 Если ( node )
101   Операция — new ( node ) T( std::forward< ArgumentType >( arg ) )
102 Возвращает node
```

<a id="sym-1682984"></a>

## boost::lockfree::detail::freelist_stack::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 106 · function

```
T * boost::lockfree::detail::freelist_stack::construct(ArgumentType1 && arg1,ArgumentType2 && arg2)
```

AST · строки 106–112

```
108 Объявляет — T* node = allocate< ThreadSafe, Bounded >();
109 Если ( node )
110   Операция — new ( node ) T( arg1, arg2 )
111 Возвращает node
```

<a id="sym-1682985"></a>

## boost::lockfree::detail::freelist_stack::destruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 115 · function

```
void boost::lockfree::detail::freelist_stack::destruct(tagged_node_handle const & tagged_ptr)
```

AST · строки 115–120

```
117 Объявляет — T* n = tagged_ptr.get_ptr();
118 Вызывает n->~T()
119 Вызывает deallocate< ThreadSafe >( n )
```

<a id="sym-1682986"></a>

## boost::lockfree::detail::freelist_stack::destruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 123 · function

```
void boost::lockfree::detail::freelist_stack::destruct(T * n)
```

AST · строки 123–127

```
125 Вызывает n->~T()
126 Вызывает deallocate< ThreadSafe >( n )
```

<a id="sym-1682987"></a>

## boost::lockfree::detail::freelist_stack::~freelist_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 129 · function

```
boost::lockfree::detail::freelist_stack::~freelist_stack(void)
```

AST · строки 129–139

```
131 Объявляет — tagged_node_ptr current = pool_.load();
133 Цикл с условием — while ( current )
134   Объявляет — freelist_node* current_ptr = current.get_ptr();
135   Если ( current_ptr )
136     Записывает в current значение current_ptr->next
137   Вызывает Alloc::deallocate( (T*)current_ptr, 1 )
```

<a id="sym-1682988"></a>

## boost::lockfree::detail::freelist_stack::is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 141 · function

```
bool boost::lockfree::detail::freelist_stack::is_lock_free(void) const
```

Возвращает результат pool_.is_lock_free без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает pool_.is_lock_free()
```

<a id="sym-1682989"></a>

## boost::lockfree::detail::freelist_stack::get_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 146 · function

```
T * boost::lockfree::detail::freelist_stack::get_handle(T * pointer) const
```

AST · строки 146–149

```
148 Возвращает pointer
```

<a id="sym-1682990"></a>

## boost::lockfree::detail::freelist_stack::get_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 151 · function

```
T * boost::lockfree::detail::freelist_stack::get_handle(tagged_node_handle const & handle) const
```

Возвращает результат get_pointer с аргументами  handle . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает get_pointer( handle )
```

<a id="sym-1682991"></a>

## boost::lockfree::detail::freelist_stack::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 156 · function

```
T * boost::lockfree::detail::freelist_stack::get_pointer(tagged_node_handle const & tptr) const
```

Возвращает результат tptr.get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает tptr.get_ptr()
```

<a id="sym-1682992"></a>

## boost::lockfree::detail::freelist_stack::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 161 · function

```
T * boost::lockfree::detail::freelist_stack::get_pointer(T * pointer) const
```

AST · строки 161–164

```
163 Возвращает pointer
```

<a id="sym-1682993"></a>

## boost::lockfree::detail::freelist_stack::null_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 166 · function

```
T * boost::lockfree::detail::freelist_stack::null_handle(void) const
```

AST · строки 166–169

```
168 Возвращает NULL
```

<a id="sym-1682994"></a>

## boost::lockfree::detail::freelist_stack::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 173 · function

```
T * boost::lockfree::detail::freelist_stack::allocate(void)
```

AST · строки 173–179

```
175 Если ( ThreadSafe )
176   Возвращает allocate_impl< Bounded >()
177 Иначе
178   Возвращает allocate_impl_unsafe< Bounded >()
```

<a id="sym-1682995"></a>

## boost::lockfree::detail::freelist_stack::allocate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 183 · function

```
T * boost::lockfree::detail::freelist_stack::allocate_impl(void)
```

AST · строки 183–205

```
185 Объявляет — tagged_node_ptr old_pool = pool_.load( memory_order_consume );
187 Цикл — for ( ;; )
188   Если ( !old_pool.get_ptr() )
189     Если ( !Bounded )
190       Объявляет — T* ptr = Alloc::allocate( 1 );
191       Вызывает std::memset( (void*)ptr, 0, sizeof( T ) )
192       Возвращает ptr
193     Иначе
194       Возвращает 0
197   Объявляет — freelist_node* new_pool_ptr = old_pool->next.get_ptr();
198   Объявляет — tagged_node_ptr new_pool( new_pool_ptr, old_pool.get_next_tag() );
200   Если ( pool_.compare_exchange_weak( old_pool, new_pool ) )
201     Объявляет — void* ptr = old_pool.get_ptr();
202     Возвращает reinterpret_cast< T* >( ptr )
```

<a id="sym-1682996"></a>

## boost::lockfree::detail::freelist_stack::allocate_impl_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 208 · function

```
T * boost::lockfree::detail::freelist_stack::allocate_impl_unsafe(void)
```

AST · строки 208–227

```
210 Объявляет — tagged_node_ptr old_pool = pool_.load( memory_order_relaxed );
212 Если ( !old_pool.get_ptr() )
213   Если ( !Bounded )
214     Объявляет — T* ptr = Alloc::allocate( 1 );
215     Вызывает std::memset( (void*)ptr, 0, sizeof( T ) )
216     Возвращает ptr
217   Иначе
218     Возвращает 0
221 Объявляет — freelist_node* new_pool_ptr = old_pool->next.get_ptr();
222 Объявляет — tagged_node_ptr new_pool( new_pool_ptr, old_pool.get_next_tag() );
224 Вызывает pool_.store( new_pool, memory_order_relaxed )
225 Объявляет — void* ptr = old_pool.get_ptr();
226 Возвращает reinterpret_cast< T* >( ptr )
```

<a id="sym-1682997"></a>

## boost::lockfree::detail::freelist_stack::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 231 · function

```
void boost::lockfree::detail::freelist_stack::deallocate(T * n)
```

AST · строки 231–237

```
233 Если ( ThreadSafe )
234   Вызывает deallocate_impl( n )
235 Иначе
236   Вызывает deallocate_impl_unsafe( n )
```

<a id="sym-1682998"></a>

## boost::lockfree::detail::freelist_stack::deallocate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 240 · function

```
void boost::lockfree::detail::freelist_stack::deallocate_impl(T * n)
```

AST · строки 240–253

```
242 Объявляет — void* node = n;
243 Объявляет — tagged_node_ptr old_pool = pool_.load( memory_order_consume );
244 Объявляет — freelist_node* new_pool_ptr = reinterpret_cast< freelist_node* >( node );
246 Цикл — for ( ;; )
247   Объявляет — tagged_node_ptr new_pool( new_pool_ptr, old_pool.get_tag() );
248   Вызывает new_pool->next.set_ptr( old_pool.get_ptr() )
250   Если ( pool_.compare_exchange_weak( old_pool, new_pool ) )
251     Завершает вызов без значения
```

<a id="sym-1682999"></a>

## boost::lockfree::detail::freelist_stack::deallocate_impl_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 255 · function

```
void boost::lockfree::detail::freelist_stack::deallocate_impl_unsafe(T * n)
```

AST · строки 255–265

```
257 Объявляет — void* node = n;
258 Объявляет — tagged_node_ptr old_pool = pool_.load( memory_order_relaxed );
259 Объявляет — freelist_node* new_pool_ptr = reinterpret_cast< freelist_node* >( node );
261 Объявляет — tagged_node_ptr new_pool( new_pool_ptr, old_pool.get_tag() );
262 Вызывает new_pool->next.set_ptr( old_pool.get_ptr() )
264 Вызывает pool_.store( new_pool, memory_order_relaxed )
```

<a id="sym-1683000"></a>

## boost::lockfree::detail::tagged_index::tagged_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 277 · function

```
boost::lockfree::detail::tagged_index::tagged_index(void)
```

AST · строки 277–278

```
278 Пустое тело функции.
```

