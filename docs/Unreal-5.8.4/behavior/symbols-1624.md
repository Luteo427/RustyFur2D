# Записи 1623001–1624000

[По модулям](README.md) · [Предыдущий том](symbols-1623.md) · [Следующий том](symbols-1625.md)

<a id="sym-1623001"></a>

## boost::beast::http::basic_fields::set_chunked_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 786 · prototype

```
void boost::beast::http::basic_fields::set_chunked_impl(bool value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623181)

<a id="sym-1623002"></a>

## boost::beast::http::basic_fields::set_content_length_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 791 · prototype

```
void boost::beast::http::basic_fields::set_content_length_impl(boost::optional<std::uint64_t> const & value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623182)

<a id="sym-1623003"></a>

## boost::beast::http::basic_fields::set_keep_alive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 797 · prototype

```
void boost::beast::http::basic_fields::set_keep_alive_impl(unsigned version,bool keep_alive)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623183)

<a id="sym-1623004"></a>

## boost::beast::http::basic_fields::try_create_new_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 805 · prototype

```
element * boost::beast::http::basic_fields::try_create_new_element(field name,string_view sname,string_view value,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623184)

<a id="sym-1623005"></a>

## boost::beast::http::basic_fields::new_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 812 · prototype

```
element & boost::beast::http::basic_fields::new_element(field name,string_view sname,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623185)

<a id="sym-1623006"></a>

## boost::beast::http::basic_fields::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 818 · prototype

```
void boost::beast::http::basic_fields::insert_element(element & e)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623186)

<a id="sym-1623007"></a>

## boost::beast::http::basic_fields::delete_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 821 · prototype

```
void boost::beast::http::basic_fields::delete_element(element & e)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623187)

<a id="sym-1623008"></a>

## boost::beast::http::basic_fields::set_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 824 · prototype

```
void boost::beast::http::basic_fields::set_element(element & e)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623188)

<a id="sym-1623009"></a>

## boost::beast::http::basic_fields::realloc_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 827 · prototype

```
void boost::beast::http::basic_fields::realloc_string(string_view & dest,string_view s)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623189)

<a id="sym-1623010"></a>

## boost::beast::http::basic_fields::realloc_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 830 · prototype

```
void boost::beast::http::basic_fields::realloc_target(string_view & dest,string_view s)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623190)

<a id="sym-1623011"></a>

## boost::beast::http::basic_fields::copy_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 835 · prototype

```
void boost::beast::http::basic_fields::copy_all(basic_fields<OtherAlloc> const &)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623191)

<a id="sym-1623012"></a>

## boost::beast::http::basic_fields::clear_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 838 · prototype

```
void boost::beast::http::basic_fields::clear_all()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623192)

<a id="sym-1623013"></a>

## boost::beast::http::basic_fields::delete_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 841 · prototype

```
void boost::beast::http::basic_fields::delete_list()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623193)

<a id="sym-1623014"></a>

## boost::beast::http::basic_fields::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 844 · prototype

```
void boost::beast::http::basic_fields::move_assign(basic_fields &,std::true_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623194)

<a id="sym-1623015"></a>

## boost::beast::http::basic_fields::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 847 · prototype

```
void boost::beast::http::basic_fields::move_assign(basic_fields &,std::false_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623195)

<a id="sym-1623016"></a>

## boost::beast::http::basic_fields::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 850 · prototype

```
void boost::beast::http::basic_fields::copy_assign(basic_fields const &,std::true_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623196)

<a id="sym-1623017"></a>

## boost::beast::http::basic_fields::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 853 · prototype

```
void boost::beast::http::basic_fields::copy_assign(basic_fields const &,std::false_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623197)

<a id="sym-1623018"></a>

## boost::beast::http::basic_fields::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 856 · prototype

```
void boost::beast::http::basic_fields::swap(basic_fields & other,std::true_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623198)

<a id="sym-1623019"></a>

## boost::beast::http::basic_fields::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 859 · prototype

```
void boost::beast::http::basic_fields::swap(basic_fields & other,std::false_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623199)

<a id="sym-1623020"></a>

## boost::beast::http::basic_parser::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.hpp, строка 25 · function

```
std::size_t boost::beast::http::basic_parser::put(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 25–57

```
28 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
31 Объявляет — auto const p = net::buffer_sequence_begin(buffers);
32 Объявляет — auto const last = net::buffer_sequence_end(buffers);
33 Если (p == last)
35   Записывает в ec значение {}
36   Возвращает 0
38 Если (std::next(p) == last)
41   Возвращает put(net::const_buffer(*p), ec)
43 Объявляет — auto const size = buffer_bytes(buffers);
44 Если (size <= max_stack_buffer)
45   Возвращает put_from_stack(size, buffers, ec)
46 Если (size > buf_len_)
49   Записывает в buf_ значение boost::make_unique_noinit<char[]>(size)
50   Записывает в buf_len_ значение size
53 Вызывает net::buffer_copy(net::buffer( buf_.get(), size), buffers)
55 Возвращает put(net::const_buffer{ buf_.get(), size}, ec)
```

<a id="sym-1623021"></a>

## boost::beast::http::basic_parser::content_length_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.hpp, строка 62 · function

```
boost::optional<std::uint64_t> boost::beast::http::basic_parser::content_length_unchecked() const
```

AST · строки 62–67

```
64 Если (f_ & flagContentLength)
65   Возвращает len0_
66 Возвращает boost::none
```

<a id="sym-1623022"></a>

## boost::beast::http::basic_parser::put_from_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.hpp, строка 73 · function

```
std::size_t boost::beast::http::basic_parser::put_from_stack(std::size_t size,ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 73–82

```
77 Объявляет — char buf[max_stack_buffer];
78 Вызывает net::buffer_copy(net::mutable_buffer( buf, sizeof(buf)), buffers)
80 Возвращает put(net::const_buffer{ buf, size}, ec)
```

<a id="sym-1623023"></a>

## boost::beast::http::basic_parser::keep_alive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 31 · function

```
bool boost::beast::http::basic_parser::keep_alive() const
```

AST · строки 31–45

```
33 Вызывает BOOST_ASSERT(is_header_done())
34 Если (f_ & flagHTTP11)
36   Если (f_ & flagConnectionClose)
37     Возвращает false
39 Иначе
41   Если (! (f_ & flagConnectionKeepAlive))
42     Возвращает false
44 Возвращает (f_ & flagNeedEOF) == 0
```

<a id="sym-1623024"></a>

## boost::beast::http::basic_parser::content_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 50 · function

```
boost::optional<std::uint64_t> boost::beast::http::basic_parser::content_length() const
```

AST · строки 50–54

```
52 Вызывает BOOST_ASSERT(is_header_done())
53 Возвращает content_length_unchecked()
```

<a id="sym-1623025"></a>

## boost::beast::http::basic_parser::content_length_remaining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 59 · function

```
boost::optional<std::uint64_t> boost::beast::http::basic_parser::content_length_remaining() const
```

AST · строки 59–65

```
61 Вызывает BOOST_ASSERT(is_header_done())
62 Если (! (f_ & flagContentLength))
63   Возвращает boost::none
64 Возвращает len_
```

<a id="sym-1623026"></a>

## boost::beast::http::basic_parser::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 70 · function

```
void boost::beast::http::basic_parser::skip(bool v)
```

AST · строки 70–77

```
72 Вызывает BOOST_ASSERT(! got_some())
73 Если (v)
74   Обновляет f_ операцией |= с flagSkipBody
75 Иначе
76   Обновляет f_ операцией &= с ~flagSkipBody
```

<a id="sym-1623027"></a>

## boost::beast::http::basic_parser::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 82 · function

```
std::size_t boost::beast::http::basic_parser::put(net::const_buffer buffer,error_code & ec)
```

AST · строки 82–197

```
90 Вызывает BOOST_ASSERT(!is_done())
91 Если (is_done())
93   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::stale_parser)
94   Возвращает 0
96 Объявляет — auto p = static_cast<char const*>(buffer.data());
97 Объявляет — auto n = buffer.size();
98 Объявляет — auto const p0 = p;
99 Объявляет — auto const p1 = p0 + n;
100 Записывает в ec значение {}
101 Операция — loop: switch(state_) { case state::nothing_yet: if(n == 0) { BOOST_BEAST_ASSIGN_EC(ec, error::need_more); return 0; } state_ = state::start_line; BOOST_FALLTHROUGH; case state::start_line: parse_start_line(p, n, ec); if(ec) goto done; BOOST_ASSERT(! is_done()); n = static_cast<std::size_t>(p1 - p); BOOST_FALLTHROUGH; case state::fields: parse_fields(p, n, ec); if(ec) goto done; finish_header(ec, is_request{}); if(ec) goto done; break; case state::body0: this->on_body_init_impl(content_length(), ec); if(ec) goto done; state_ = state::body; BOOST_FALLTHROUGH; case state::body: parse_body(p, n, ec); if(ec) goto done; break; case state::body_to_eof0: this->on_body_init_impl(content_length(), ec); if(ec) goto done; state_ = state::body_to_eof; BOOST_FALLTHROUGH; case state::body_to_eof: parse_body_to_eof(p, n, ec); if(ec) goto done; break; case state::chunk_header0: this->on_body_init_impl(content_length(), ec); if(ec) goto done; state_ = state::chunk_header; BOOST_FALLTHROUGH; case state::chunk_header: parse_chunk_header(p, n, ec); if(ec) goto done; if(state_ != state::trailer_fields) break; n = static_cast<std::size_t>(p1 - p); BOOST_FALLTHROUGH; case state::trailer_fields: parse_fields(p, n, ec); if(ec) goto done; state_ = state::complete; this->on_finish_impl(ec); goto done; case state::chunk_body: parse_chunk_body(p, n, ec); if(ec) goto done; break; case state::complete: ec = {}; goto done; }
190 Если (p < p1 && ! is_done() && eager())
192   Записывает в n значение static_cast<std::size_t>(p1 - p)
193   Переходит к метке — goto loop;
195 Операция — done: return static_cast<std::size_t>(p - p0);
```

<a id="sym-1623028"></a>

## boost::beast::http::basic_parser::put_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 202 · function

```
void boost::beast::http::basic_parser::put_eof(error_code & ec)
```

AST · строки 202–224

```
204 Вызывает BOOST_ASSERT(got_some())
205 Если ( state_ == state::start_line || state_ == state::fields)
208   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::partial_message)
209   Завершает вызов без значения
211 Если (f_ & (flagContentLength | flagChunked))
213   Если (state_ != state::complete)
215     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::partial_message)
216     Завершает вызов без значения
218   Записывает в ec значение {}
219   Завершает вызов без значения
221 Записывает в state_ значение state::complete
222 Записывает в ec значение {}
223 Вызывает this->on_finish_impl(ec)
```

<a id="sym-1623029"></a>

## boost::beast::http::basic_parser::inner_parse_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 229 · function

```
void boost::beast::http::basic_parser::inner_parse_start_line(char const * & in,char const * last,error_code & ec,std::true_type)
```

AST · строки 229–281

```
237 Объявляет — auto p = in;
239 Объявляет — string_view method;
240 Вызывает parse_method(p, last, method, ec)
241 Если (ec)
242   Завершает вызов без значения
244 Объявляет — string_view target;
245 Вызывает parse_target(p, last, target, ec)
246 Если (ec)
247   Завершает вызов без значения
249 Объявляет — int version = 0;
250 Вызывает parse_version(p, last, version, ec)
251 Если (ec)
252   Завершает вызов без значения
253 Если (version < 10 || version > 11)
255   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
256   Завершает вызов без значения
259 Если (p + 2 > last)
261   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
262   Завершает вызов без значения
264 Если (p[0] != '\r' || p[1] != '\n')
266   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
267   Завершает вызов без значения
269 Обновляет p операцией += с 2
271 Если (version >= 11)
272   Обновляет f_ операцией |= с flagHTTP11
274 Вызывает this->on_request_impl(string_to_verb(method), method, target, version, ec)
276 Если (ec)
277   Завершает вызов без значения
279 Записывает в in значение p
280 Записывает в state_ значение state::fields
```

<a id="sym-1623030"></a>

## boost::beast::http::basic_parser::inner_parse_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 286 · function

```
void boost::beast::http::basic_parser::inner_parse_start_line(char const * & in,char const * last,error_code & ec,std::false_type)
```

AST · строки 286–339

```
295 Объявляет — auto p = in;
297 Объявляет — int version = 0;
298 Вызывает parse_version(p, last, version, ec)
299 Если (ec)
300   Завершает вызов без значения
301 Если (version < 10 || version > 11)
303   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
304   Завершает вызов без значения
308 Если (p + 1 > last)
310   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
311   Завершает вызов без значения
313 Если (*p++ != ' ')
315   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
316   Завершает вызов без значения
319 Вызывает parse_status(p, last, status_, ec)
320 Если (ec)
321   Завершает вызов без значения
324 Объявляет — string_view reason;
325 Вызывает parse_reason(p, last, reason, ec)
326 Если (ec)
327   Завершает вызов без значения
329 Если (version >= 11)
330   Обновляет f_ операцией |= с flagHTTP11
332 Вызывает this->on_response_impl( status_, reason, version, ec)
334 Если (ec)
335   Завершает вызов без значения
337 Записывает в in значение p
338 Записывает в state_ значение state::fields
```

<a id="sym-1623031"></a>

## boost::beast::http::basic_parser::parse_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 344 · function

```
void boost::beast::http::basic_parser::parse_start_line(char const * & in,std::size_t n,error_code & ec)
```

AST · строки 344–356

```
347 Объявляет — auto const p0 = in;
349 Вызывает inner_parse_start_line(in, in + (std::min<std::size_t>) (n, header_limit_), ec, is_request{})
351 Если (ec == error::need_more && n >= header_limit_)
353   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::header_limit)
355 Обновляет header_limit_ операцией -= с static_cast<std::uint32_t>(in - p0)
```

<a id="sym-1623032"></a>

## boost::beast::http::basic_parser::inner_parse_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 361 · function

```
void boost::beast::http::basic_parser::inner_parse_fields(char const * & in,char const * last,error_code & ec)
```

AST · строки 361–397

```
364 Объявляет — string_view name;
365 Объявляет — string_view value;
367 Объявляет — beast::detail::char_buffer<max_obs_fold> buf;
368 Объявляет — auto p = in;
369 Цикл — for(;;)
371   Если (p + 2 > last)
373     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
374     Завершает вызов без значения
376   Если (p[0] == '\r')
378     Если (p[1] != '\n')
380       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_line_ending)
382     Записывает в in значение p + 2
383     Завершает вызов без значения
385   Вызывает parse_field(p, last, name, value, buf, ec)
386   Если (ec)
387     Завершает вызов без значения
388   Объявляет — auto const f = string_to_field(name);
389   Вызывает do_field(f, value, ec)
390   Если (ec)
391     Завершает вызов без значения
392   Вызывает this->on_field_impl(f, name, value, ec)
393   Если (ec)
394     Завершает вызов без значения
395   Записывает в in значение p
```

<a id="sym-1623033"></a>

## boost::beast::http::basic_parser::parse_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 402 · function

```
void boost::beast::http::basic_parser::parse_fields(char const * & in,std::size_t n,error_code & ec)
```

AST · строки 402–413

```
404 Объявляет — auto const p0 = in;
406 Вызывает inner_parse_fields(in, in + (std::min<std::size_t>) (n, header_limit_), ec)
408 Если (ec == error::need_more && n >= header_limit_)
410   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::header_limit)
412 Обновляет header_limit_ операцией -= с static_cast<std::uint32_t>(in - p0)
```

<a id="sym-1623034"></a>

## boost::beast::http::basic_parser::finish_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 418 · function

```
void boost::beast::http::basic_parser::finish_header(error_code & ec,std::true_type)
```

AST · строки 418–463

```
423 Если (f_ & flagSkipBody)
425   Записывает в state_ значение state::complete
427 Иначе
427   Если (f_ & flagContentLength)
429     Если (body_limit_.has_value() && len_ > body_limit_)
432       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::body_limit)
433       Завершает вызов без значения
435     Если (len_ > 0)
437       Обновляет f_ операцией |= с flagHasBody
438       Записывает в state_ значение state::body0
440     Иначе
442       Записывает в state_ значение state::complete
445   Иначе
445     Если (f_ & flagChunked)
447       Обновляет f_ операцией |= с flagHasBody
448       Записывает в state_ значение state::chunk_header0
450     Иначе
452       Записывает в len_ значение 0
453       Записывает в len0_ значение 0
454       Записывает в state_ значение state::complete
457 Записывает в ec значение {}
458 Вызывает this->on_header_impl(ec)
459 Если (ec)
460   Завершает вызов без значения
461 Если (state_ == state::complete)
462   Вызывает this->on_finish_impl(ec)
```

<a id="sym-1623035"></a>

## boost::beast::http::basic_parser::finish_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 468 · function

```
void boost::beast::http::basic_parser::finish_header(error_code & ec,std::false_type)
```

AST · строки 468–520

```
473 Если ( (f_ & flagSkipBody) || // e.g. response to a HEAD request status_ / 100 == 1 || // 1xx e.g. Continue status_ == 204 || // No Content status_ == 304)
481   Записывает в state_ значение state::complete
483 Иначе
483   Если (f_ & flagContentLength)
485     Если (len_ > 0)
487       Обновляет f_ операцией |= с flagHasBody
488       Записывает в state_ значение state::body0
490       Если (body_limit_.has_value() && len_ > body_limit_)
493         Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::body_limit)
494         Завершает вызов без значения
497     Иначе
499       Записывает в state_ значение state::complete
502   Иначе
502     Если (f_ & flagChunked)
504       Обновляет f_ операцией |= с flagHasBody
505       Записывает в state_ значение state::chunk_header0
507     Иначе
509       Обновляет f_ операцией |= с flagHasBody
510       Обновляет f_ операцией |= с flagNeedEOF
511       Записывает в state_ значение state::body_to_eof0
514 Записывает в ec значение {}
515 Вызывает this->on_header_impl(ec)
516 Если (ec)
517   Завершает вызов без значения
518 Если (state_ == state::complete)
519   Вызывает this->on_finish_impl(ec)
```

<a id="sym-1623036"></a>

## boost::beast::http::basic_parser::parse_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 525 · function

```
void boost::beast::http::basic_parser::parse_body(char const * & p,std::size_t n,error_code & ec)
```

AST · строки 525–539

```
528 Записывает в ec значение {}
529 Записывает в n значение this->on_body_impl(string_view{p, beast::detail::clamp(len_, n)}, ec)
531 Обновляет p операцией += с n
532 Обновляет len_ операцией -= с n
533 Если (ec)
534   Завершает вызов без значения
535 Если (len_ > 0)
536   Завершает вызов без значения
537 Записывает в state_ значение state::complete
538 Вызывает this->on_finish_impl(ec)
```

<a id="sym-1623037"></a>

## boost::beast::http::basic_parser::parse_body_to_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 544 · function

```
void boost::beast::http::basic_parser::parse_body_to_eof(char const * & p,std::size_t n,error_code & ec)
```

AST · строки 544–561

```
547 Если (body_limit_.has_value())
549   Если (n > *body_limit_)
551     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::body_limit)
552     Завершает вызов без значения
554   Обновляет *body_limit_ операцией -= с n
556 Записывает в ec значение {}
557 Записывает в n значение this->on_body_impl(string_view{p, n}, ec)
558 Обновляет p операцией += с n
559 Если (ec)
560   Завершает вызов без значения
```

<a id="sym-1623038"></a>

## boost::beast::http::basic_parser::parse_chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 566 · function

```
void boost::beast::http::basic_parser::parse_chunk_header(char const * & in,std::size_t n,error_code & ec)
```

AST · строки 566–652

```
583 Объявляет — auto p = in;
584 Объявляет — auto const pend = p + n;
586 Если (n < 2)
588   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
589   Завершает вызов без значения
591 Если (f_ & flagExpectCRLF)
596   Если (! parse_crlf(p))
598     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk)
599     Завершает вызов без значения
603 Объявляет — auto const eol = find_eol(p, pend, ec);
604 Если (ec)
605   Завершает вызов без значения
606 Если (! eol)
608   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
609   Завершает вызов без значения
612 Объявляет — std::uint64_t size;
613 Если (! parse_hex(p, size))
615   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk)
616   Завершает вызов без значения
618 Если (body_limit_.has_value())
620   Если (size > *body_limit_)
622     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::body_limit)
623     Завершает вызов без значения
625   Обновляет *body_limit_ операцией -= с size
628 Объявляет — auto const start = p;
629 Вызывает parse_chunk_extensions(p, pend, ec)
630 Если (ec)
631   Завершает вызов без значения
632 Если (p != eol - 2)
634   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
635   Завершает вызов без значения
637 Объявляет — auto const ext = make_string(start, p);
638 Вызывает this->on_chunk_header_impl(size, ext, ec)
639 Если (ec)
640   Завершает вызов без значения
642 Записывает в len_ значение size
643 Записывает в in значение eol
644 Обновляет f_ операцией |= с flagExpectCRLF
645 Если (size != 0)
647   Записывает в state_ значение state::chunk_body
648   Завершает вызов без значения
650 Записывает в state_ значение state::trailer_fields
651 Обновляет header_limit_ операцией += с 2
```

<a id="sym-1623039"></a>

## boost::beast::http::basic_parser::parse_chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 657 · function

```
void boost::beast::http::basic_parser::parse_chunk_body(char const * & p,std::size_t n,error_code & ec)
```

AST · строки 657–668

```
660 Записывает в ec значение {}
661 Записывает в n значение this->on_chunk_body_impl( len_, string_view{p, beast::detail::clamp(len_, n)}, ec)
664 Обновляет p операцией += с n
665 Обновляет len_ операцией -= с n
666 Если (len_ == 0)
667   Записывает в state_ значение state::chunk_header
```

<a id="sym-1623040"></a>

## boost::beast::http::basic_parser::do_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 673 · function

```
void boost::beast::http::basic_parser::do_field(field f,string_view value,error_code & ec)
```

AST · строки 673–808

```
676 Объявляет — using namespace beast::detail::string_literals;
678 Если (f == field::connection || f == field::proxy_connection)
681   Объявляет — auto const list = opt_token_list{value};
682   Если (! validate_list(list))
685     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_value)
686     Завершает вызов без значения
688   Перебор — for(auto const& s : list)
690     Если (beast::iequals("close"_sv, s))
692       Обновляет f_ операцией |= с flagConnectionClose
693       Переходит к следующей итерации — continue;
696     Если (beast::iequals("keep-alive"_sv, s))
698       Обновляет f_ операцией |= с flagConnectionKeepAlive
699       Переходит к следующей итерации — continue;
702     Если (beast::iequals("upgrade"_sv, s))
704       Обновляет f_ операцией |= с flagConnectionUpgrade
705       Переходит к следующей итерации — continue;
708   Записывает в ec значение {}
709   Завершает вызов без значения
713 Если (f == field::content_length)
715   Объявляет — auto bad_content_length = [&ec] { BOOST_BEAST_ASSIGN_EC(ec, error::bad_content_length); };
720   Объявляет — auto multiple_content_length = [&ec] { BOOST_BEAST_ASSIGN_EC(ec, error::multiple_content_length); };
726   Если (f_ & flagChunked)
727     Возвращает bad_content_length()
730   Объявляет — auto tokens_unprocessed = 1 + std::count(value.begin(), value.end(), ',');
732   Объявляет — auto tokens = opt_token_list(value);
733   Если (tokens.begin() == tokens.end() || !validate_list(tokens))
735     Возвращает bad_content_length()
737   Объявляет — auto existing = this->content_length_unchecked();
738   Перебор — for (auto tok : tokens)
740     Объявляет — std::uint64_t v;
741     Если (!parse_dec(tok, v))
742       Возвращает bad_content_length()
743     Операция — --tokens_unprocessed
744     Если (existing.has_value())
746       Если (v != *existing)
747         Возвращает multiple_content_length()
749     Иначе
751       Записывает в existing значение v
755   Если (tokens_unprocessed)
756     Возвращает bad_content_length()
758   Вызывает BOOST_ASSERT(existing.has_value())
759   Записывает в ec значение {}
760   Записывает в len_ значение *existing
761   Записывает в len0_ значение *existing
762   Обновляет f_ операцией |= с flagContentLength
763   Завершает вызов без значения
767 Если (f == field::transfer_encoding)
769   Если (f_ & flagChunked)
772     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_transfer_encoding)
773     Завершает вызов без значения
776   Если (f_ & flagContentLength)
779     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_transfer_encoding)
780     Завершает вызов без значения
783   Записывает в ec значение {}
784   Объявляет — auto const v = token_list{value};
785   Объявляет — auto const p = std::find_if(v.begin(), v.end(), [&](string_view const& s) { return beast::iequals("chunked"_sv, s); });
790   Если (p == v.end())
791     Завершает вызов без значения
792   Если (std::next(p) != v.end())
793     Завершает вызов без значения
794   Записывает в len_ значение 0
795   Обновляет f_ операцией |= с flagChunked
796   Завершает вызов без значения
800 Если (f == field::upgrade)
802   Записывает в ec значение {}
803   Обновляет f_ операцией |= с flagUpgrade
804   Завершает вызов без значения
807 Записывает в ec значение {}
```

<a id="sym-1623041"></a>

## boost::beast::http::basic_parser::do_field::__anon64de12bd0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 716 · function

```
boost::beast::http::basic_parser::do_field::__anon64de12bd0102
```

Лямбда AST · строки 716–718

```
715 Захват лямбды — [&ec]
717 Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_content_length)
```

<a id="sym-1623042"></a>

## boost::beast::http::basic_parser::do_field::__anon64de12bd0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 721 · function

```
boost::beast::http::basic_parser::do_field::__anon64de12bd0202
```

Лямбда AST · строки 721–723

```
720 Захват лямбды — [&ec]
722 Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::multiple_content_length)
```

<a id="sym-1623043"></a>

## boost::beast::http::basic_parser::do_field::__anon64de12bd0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/basic_parser.ipp, строка 787 · function

```
boost::beast::http::basic_parser::do_field::__anon64de12bd0302(string_view const& s)
```

Лямбда AST · строки 787–789

```
786 Захват лямбды — [&]
788 Возвращает beast::iequals("chunked"_sv, s)
```

<a id="sym-1623044"></a>

## boost::beast::http::chunk_header::chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 25 · function

```
boost::beast::http::chunk_header::chunk_header(std::size_t size)
```

AST · строки 25–32

```
26 Инициализирует — : view_( size, net::const_buffer{nullptr, 0}, chunk_crlf{})
31 Вызывает BOOST_ASSERT(size > 0)
```

<a id="sym-1623045"></a>

## boost::beast::http::chunk_header::chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 36 · function

```
boost::beast::http::chunk_header::chunk_header(std::size_t size,string_view extensions)
```

AST · строки 36–46

```
39 Инициализирует — : view_( size, net::const_buffer{ extensions.data(), extensions.size()}, chunk_crlf{})
45 Вызывает BOOST_ASSERT(size > 0)
```

<a id="sym-1623046"></a>

## boost::beast::http::chunk_header::chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 50 · function

```
boost::beast::http::chunk_header::chunk_header(std::size_t size,ChunkExtensions && extensions)
```

AST · строки 50–65

```
53 Инициализирует — : exts_(std::make_shared<detail::chunk_extensions_impl< typename std::decay<ChunkExtensions>::type>>( std::forward<ChunkExtensions>(extensions))) , view_( size, exts_->str(), chunk_crlf{})
61 Операция — static_assert( detail::is_chunk_extensions<ChunkExtensions>::value, "ChunkExtensions requirements not met");
64 Вызывает BOOST_ASSERT(size > 0)
```

<a id="sym-1623047"></a>

## boost::beast::http::chunk_header::chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 69 · function

```
boost::beast::http::chunk_header::chunk_header(std::size_t size,ChunkExtensions && extensions,Allocator const & allocator)
```

AST · строки 69–85

```
73 Инициализирует — : exts_(std::allocate_shared<detail::chunk_extensions_impl< typename std::decay<ChunkExtensions>::type>>(allocator, std::forward<ChunkExtensions>(extensions))) , view_( size, exts_->str(), chunk_crlf{})
81 Операция — static_assert( detail::is_chunk_extensions<ChunkExtensions>::value, "ChunkExtensions requirements not met");
84 Вызывает BOOST_ASSERT(size > 0)
```

<a id="sym-1623048"></a>

## boost::beast::http::chunk_body::chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 91 · function

```
boost::beast::http::chunk_body::chunk_body(ConstBufferSequence const & buffers)
```

AST · строки 91–99

```
92 Инициализирует — : view_( buffer_bytes(buffers), net::const_buffer{nullptr, 0}, chunk_crlf{}, buffers, chunk_crlf{})
98 Пустое тело функции.
```

<a id="sym-1623049"></a>

## boost::beast::http::chunk_body::chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 103 · function

```
boost::beast::http::chunk_body::chunk_body(ConstBufferSequence const & buffers,string_view extensions)
```

AST · строки 103–114

```
106 Инициализирует — : view_( buffer_bytes(buffers), net::const_buffer{ extensions.data(), extensions.size()}, chunk_crlf{}, buffers, chunk_crlf{})
113 Пустое тело функции.
```

<a id="sym-1623050"></a>

## boost::beast::http::chunk_body::chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 119 · function

```
boost::beast::http::chunk_body::chunk_body(ConstBufferSequence const & buffers,ChunkExtensions && extensions)
```

AST · строки 119–132

```
122 Инициализирует — : exts_(std::make_shared<detail::chunk_extensions_impl< typename std::decay<ChunkExtensions>::type>>( std::forward<ChunkExtensions>(extensions))) , view_( buffer_bytes(buffers), exts_->str(), chunk_crlf{}, buffers, chunk_crlf{})
131 Пустое тело функции.
```

<a id="sym-1623051"></a>

## boost::beast::http::chunk_body::chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 137 · function

```
boost::beast::http::chunk_body::chunk_body(ConstBufferSequence const & buffers,ChunkExtensions && extensions,Allocator const & allocator)
```

AST · строки 137–151

```
141 Инициализирует — : exts_(std::allocate_shared<detail::chunk_extensions_impl< typename std::decay<ChunkExtensions>::type>>(allocator, std::forward<ChunkExtensions>(extensions))) , view_( buffer_bytes(buffers), exts_->str(), chunk_crlf{}, buffers, chunk_crlf{})
150 Пустое тело функции.
```

<a id="sym-1623052"></a>

## boost::beast::http::chunk_last::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 159 · function

```
buffers_type boost::beast::http::chunk_last::prepare(Trailer const & trailer,Allocator const & allocator)
```

AST · строки 159–166

```
162 Объявляет — auto sp = std::allocate_shared<typename Trailer::writer>(allocator, trailer);
164 Записывает в sp_ значение sp
165 Возвращает sp->get()
```

<a id="sym-1623053"></a>

## boost::beast::http::chunk_last::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 171 · function

```
buffers_type boost::beast::http::chunk_last::prepare(Trailer const & trailer,std::true_type)
```

AST · строки 171–178

```
174 Объявляет — auto sp = std::make_shared< typename Trailer::writer>(trailer);
176 Записывает в sp_ значение sp
177 Возвращает sp->get()
```

<a id="sym-1623054"></a>

## boost::beast::http::chunk_last::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 183 · function

```
buffers_type boost::beast::http::chunk_last::prepare(Trailer const & trailer,std::false_type)
```

AST · строки 183–187

```
186 Возвращает trailer
```

<a id="sym-1623055"></a>

## boost::beast::http::chunk_last::chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 191 · function

```
boost::beast::http::chunk_last::chunk_last()
```

AST · строки 191–196

```
192 Инициализирует — : view_( detail::chunk_size0{}, Trailer{})
195 Пустое тело функции.
```

<a id="sym-1623056"></a>

## boost::beast::http::chunk_last::chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 200 · function

```
boost::beast::http::chunk_last::chunk_last(Trailer const & trailer)
```

AST · строки 200–205

```
201 Инициализирует — : view_( detail::chunk_size0{}, prepare(trailer, is_fields<Trailer>{}))
204 Пустое тело функции.
```

<a id="sym-1623057"></a>

## boost::beast::http::chunk_last::chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 210 · function

```
boost::beast::http::chunk_last::chunk_last(DeducedTrailer const & trailer,Allocator const & allocator)
```

AST · строки 210–216

```
212 Инициализирует — : view_( detail::chunk_size0{}, prepare(trailer, allocator))
215 Пустое тело функции.
```

<a id="sym-1623058"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 231 · function

```
boost::beast::http::basic_chunk_extensions::const_iterator::const_iterator(iter_type it)
```

AST · строки 231–234

```
232 Инициализирует — : it_(it)
233 Пустое тело функции.
```

<a id="sym-1623059"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 237 · prototype

```
void boost::beast::http::basic_chunk_extensions::const_iterator::increment()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623071)

<a id="sym-1623060"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 248 · prototype

```
boost::beast::http::basic_chunk_extensions::const_iterator::const_iterator()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623061"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 249 · prototype

```
boost::beast::http::basic_chunk_extensions::const_iterator::const_iterator(const_iterator && other)
```

Явное объявление · строки 249–249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623062"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 250 · prototype

```
boost::beast::http::basic_chunk_extensions::const_iterator::const_iterator(const_iterator const & other)
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623063"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 251 · prototype

```
const_iterator & boost::beast::http::basic_chunk_extensions::const_iterator::operator =(const_iterator && other)
```

Явное объявление · строки 251–251

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623064"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 252 · prototype

```
const_iterator & boost::beast::http::basic_chunk_extensions::const_iterator::operator =(const_iterator const & other)
```

Явное объявление · строки 252–252

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623065"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 255 · function

```
bool boost::beast::http::basic_chunk_extensions::const_iterator::operator ==(const_iterator const & other) const
```

Результат определяет оператор == для левого операнда it_ и правого операнда other.it_.

AST · строки 255–258

```
257 Возвращает it_ == other.it_
```

<a id="sym-1623066"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 261 · function

```
bool boost::beast::http::basic_chunk_extensions::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 261–264

```
263 Возвращает !(*this == other)
```

<a id="sym-1623067"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 267 · prototype

```
reference boost::beast::http::basic_chunk_extensions::const_iterator::operator *()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623072)

<a id="sym-1623068"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 270 · function

```
pointer boost::beast::http::basic_chunk_extensions::const_iterator::operator ->()
```

AST · строки 270–273

```
272 Возвращает &(**this)
```

<a id="sym-1623069"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 276 · function

```
const_iterator & boost::beast::http::basic_chunk_extensions::const_iterator::operator ++()
```

AST · строки 276–280

```
278 Вызывает increment()
279 Возвращает *this
```

<a id="sym-1623070"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 283 · function

```
const_iterator boost::beast::http::basic_chunk_extensions::const_iterator::operator ++(int)
```

AST · строки 283–288

```
285 Объявляет — auto temp = *this;
286 Вызывает increment()
287 Возвращает temp
```

<a id="sym-1623071"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 295 · function

```
void boost::beast::http::basic_chunk_extensions::const_iterator::increment()
```

AST · строки 295–302

```
297 Объявляет — using beast::detail::varint_read;
298 Объявляет — auto n = varint_read(it_);
299 Обновляет it_ операцией += с n
300 Записывает в n значение varint_read(it_)
301 Обновляет it_ операцией += с n
```

<a id="sym-1623072"></a>

## boost::beast::http::basic_chunk_extensions::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 308 · function

```
reference boost::beast::http::basic_chunk_extensions::const_iterator::operator *()
```

AST · строки 308–319

```
311 Объявляет — using beast::detail::varint_read;
312 Объявляет — auto it = it_;
313 Объявляет — auto n = varint_read(it);
314 Записывает в value_.first значение string_view{it, n}
315 Обновляет it операцией += с n
316 Записывает в n значение varint_read(it)
317 Записывает в value_.second значение string_view{it, n}
318 Возвращает value_
```

<a id="sym-1623073"></a>

## boost::beast::http::basic_chunk_extensions::do_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 327 · function

```
FwdIt boost::beast::http::basic_chunk_extensions::do_parse(FwdIt it,FwdIt last,error_code & ec)
```

AST · строки 327–558

```
342 Объявляет — using beast::detail::varint_size;
343 Объявляет — using beast::detail::varint_write;
344 Операция — using CharT = char;
345 Операция — using Traits = std::char_traits<CharT>;
346 Вызывает range_.reserve(static_cast<std::size_t>( std::distance(it, last) * 1.2))
348 Вызывает range_.resize(0)
349 Объявляет — auto const emit_string = [this](FwdIt from, FwdIt to) { auto const len = std::distance(from, to); auto const offset = range_.size(); range_.resize( offset + varint_size(len) + len); auto dest = &range_[offset]; varint_write(dest, len); Traits::copy(dest, from, len); };
363 Объявляет — auto const emit_string_plus_empty = [this](FwdIt from, FwdIt to) { auto const len = std::distance(from, to); auto const offset = range_.size(); range_.resize( offset + varint_size(len) + len + varint_size(0)); auto dest = &range_[offset]; varint_write(dest, len); Traits::copy(dest, from, len); dest += len; varint_write(dest, 0); };
380 Объявляет — auto const emit_empty_string = [this] { auto const offset = range_.size(); range_.resize(offset + varint_size(0)); auto dest = &range_[offset]; varint_write(dest, 0); };
388 Операция — loop: if(it == last) { ec = {}; return it; }
395 Если (*it == ' ' || *it == '\t')
397   Цикл — for(;;)
399     Операция — ++it
400     Если (it == last)
402       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
403       Возвращает it
405     Если (*it != ' ' && *it != '\t')
406       Выходит из ближайшего цикла или switch — break;
410 Если (*it != ';')
412   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
413   Возвращает it
415 Операция — semi: ++it;
418 Цикл — for(;;)
420   Если (it == last)
422     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
423     Возвращает it
425   Если (*it != ' ' && *it != '\t')
426     Выходит из ближайшего цикла или switch — break;
427   Операция — ++it
431 Если (! detail::is_token_char(*it))
433   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
434   Возвращает it
436 Объявляет — auto const first = it;
437 Цикл — for(;;)
439   Операция — ++it
440   Если (it == last)
442     Вызывает emit_string_plus_empty(first, it)
443     Возвращает it
445   Если (! detail::is_token_char(*it))
446     Выходит из ближайшего цикла или switch — break;
448 Вызывает emit_string(first, it)
451 Цикл — for(;;)
453   Если (*it != ' ' && *it != '\t')
454     Выходит из ближайшего цикла или switch — break;
455   Операция — ++it
456   Если (it == last)
458     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
459     Возвращает it
462 Если (*it == ';')
464   Вызывает emit_empty_string()
465   Переходит к метке — goto semi;
467 Если (*it != '=')
469   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
470   Возвращает it
472 Операция — ++it
474 Цикл — for(;;)
476   Если (it == last)
478     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
479     Возвращает it
481   Если (*it != ' ' && *it != '\t')
482     Выходит из ближайшего цикла или switch — break;
483   Операция — ++it
486 Если (*it != '"')
489   Если (! detail::is_token_char(*it))
491     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
492     Возвращает it
494   Объявляет — auto const first = it;
495   Цикл — for(;;)
497     Операция — ++it
498     Если (it == last)
499       Выходит из ближайшего цикла или switch — break;
500     Если (! detail::is_token_char(*it))
501       Выходит из ближайшего цикла или switch — break;
503   Вызывает emit_string(first, it)
504   Если (it == last)
505     Возвращает it
507 Иначе
510   Объявляет — auto const first = ++it;
512   Объявляет — std::size_t len = 0;
513   Цикл — for(;;)
515     Если (it == last)
517       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
518       Возвращает it
520     Если (*it == '"')
521       Выходит из ближайшего цикла или switch — break;
522     Если (*it == '\\')
524       Операция — ++it
525       Если (it == last)
527         Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
528         Возвращает it
531     Операция — ++len
532     Операция — ++it
535   Объявляет — auto const offset = range_.size();
536   Вызывает range_.resize( offset + varint_size(len) + len)
540   Объявляет — auto dest = &range_[offset];
541   Вызывает varint_write(dest, len)
542   Записывает в it значение first
543   Цикл — for(;;)
545     Вызывает BOOST_ASSERT(it != last)
546     Если (*it == '"')
547       Выходит из ближайшего цикла или switch — break;
548     Если (*it == '\\')
550       Операция — ++it
551       Вызывает BOOST_ASSERT(it != last)
553     Вызывает Traits::assign(*dest++, *it++)
555   Операция — ++it
557 Переходит к метке — goto loop;
```

<a id="sym-1623074"></a>

## boost::beast::http::basic_chunk_extensions::do_parse::__anon21d66fb40102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 351 · function

```
boost::beast::http::basic_chunk_extensions::do_parse::__anon21d66fb40102(FwdIt from, FwdIt to)
```

Лямбда AST · строки 351–362

```
350 Захват лямбды — [this]
352 Объявляет — auto const len = std::distance(from, to);
354 Объявляет — auto const offset = range_.size();
355 Вызывает range_.resize( offset + varint_size(len) + len)
359 Объявляет — auto dest = &range_[offset];
360 Вызывает varint_write(dest, len)
361 Вызывает Traits::copy(dest, from, len)
```

<a id="sym-1623075"></a>

## boost::beast::http::basic_chunk_extensions::do_parse::__anon21d66fb40202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 365 · function

```
boost::beast::http::basic_chunk_extensions::do_parse::__anon21d66fb40202(FwdIt from, FwdIt to)
```

Лямбда AST · строки 365–379

```
364 Захват лямбды — [this]
366 Объявляет — auto const len = std::distance(from, to);
368 Объявляет — auto const offset = range_.size();
369 Вызывает range_.resize( offset + varint_size(len) + len + varint_size(0))
374 Объявляет — auto dest = &range_[offset];
375 Вызывает varint_write(dest, len)
376 Вызывает Traits::copy(dest, from, len)
377 Обновляет dest операцией += с len
378 Вызывает varint_write(dest, 0)
```

<a id="sym-1623076"></a>

## boost::beast::http::basic_chunk_extensions::do_parse::__anon21d66fb40302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 382 · function

```
boost::beast::http::basic_chunk_extensions::do_parse::__anon21d66fb40302
```

Лямбда AST · строки 382–387

```
381 Захват лямбды — [this]
383 Объявляет — auto const offset = range_.size();
384 Вызывает range_.resize(offset + varint_size(0))
385 Объявляет — auto dest = &range_[offset];
386 Вызывает varint_write(dest, 0)
```

<a id="sym-1623077"></a>

## boost::beast::http::basic_chunk_extensions::do_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 563 · function

```
void boost::beast::http::basic_chunk_extensions::do_insert(string_view name,string_view value)
```

AST · строки 563–621

```
575 Если (value.empty())
577   Вызывает s_.reserve(1 + name.size())
578   Вызывает s_.push_back(';')
579   Вызывает s_.append(name.data(), name.size())
580   Завершает вызов без значения
583 Объявляет — bool is_token = true;
584 Перебор — for(auto const c : value)
586   Если (! detail::is_token_char(c))
588     Записывает в is_token значение false
589     Выходит из ближайшего цикла или switch — break;
592 Если (is_token)
595   Вызывает s_.reserve(1 + name.size() + 1 + value.size())
596   Вызывает s_.push_back(';')
597   Вызывает s_.append(name.data(), name.size())
598   Вызывает s_.push_back('=')
599   Вызывает s_.append(value.data(), value.size())
601 Иначе
604   Вызывает s_.reserve( 1 + name.size() + 1 + 1 + value.size() + 20 + 1)
607   Вызывает s_.push_back(';')
608   Вызывает s_.append(name.data(), name.size())
609   Вызывает s_.append("=\"", 2)
610   Перебор — for(auto const c : value)
612     Если (c == '\\')
613       Вызывает s_.append(R"(\\)", 2)
614     Иначе
614       Если (c == '\"')
615         Вызывает s_.append(R"(\")", 2)
616       Иначе
617         Вызывает s_.push_back(c)
619   Вызывает s_.push_back('"')
```

<a id="sym-1623078"></a>

## boost::beast::http::basic_chunk_extensions::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 626 · function

```
void boost::beast::http::basic_chunk_extensions::parse(string_view s,error_code & ec)
```

AST · строки 626–635

```
628 Вызывает do_parse(s.data(), s.data() + s.size(), ec)
629 Если (! ec)
631   Вызывает s_.clear()
632   Перебор — for(auto const& v : *this)
633     Вызывает do_insert(v.first, v.second)
```

<a id="sym-1623079"></a>

## boost::beast::http::basic_chunk_extensions::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 640 · function

```
void boost::beast::http::basic_chunk_extensions::insert(string_view name)
```

AST · строки 640–657

```
642 Вызывает do_insert(name, {})
644 Объявляет — using beast::detail::varint_size;
645 Объявляет — using beast::detail::varint_write;
646 Объявляет — auto const offset = range_.size();
647 Вызывает range_.resize( offset + varint_size(name.size()) + name.size() + varint_size(0))
652 Объявляет — auto dest = &range_[offset];
653 Вызывает varint_write(dest, name.size())
654 Вызывает std::memcpy(dest, name.data(), name.size())
655 Обновляет dest операцией += с name.size()
656 Вызывает varint_write(dest, 0)
```

<a id="sym-1623080"></a>

## boost::beast::http::basic_chunk_extensions::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 662 · function

```
void boost::beast::http::basic_chunk_extensions::insert(string_view name,string_view value)
```

AST · строки 662–681

```
664 Вызывает do_insert(name, value)
666 Объявляет — using beast::detail::varint_size;
667 Объявляет — using beast::detail::varint_write;
668 Объявляет — auto const offset = range_.size();
669 Вызывает range_.resize( offset + varint_size(name.size()) + name.size() + varint_size(value.size()) + value.size())
675 Объявляет — auto dest = &range_[offset];
676 Вызывает varint_write(dest, name.size())
677 Вызывает std::memcpy(dest, name.data(), name.size())
678 Обновляет dest операцией += с name.size()
679 Вызывает varint_write(dest, value.size())
680 Вызывает std::memcpy(dest, value.data(), value.size())
```

<a id="sym-1623081"></a>

## boost::beast::http::basic_chunk_extensions::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 686 · function

```
const_iterator boost::beast::http::basic_chunk_extensions::begin() const
```

AST · строки 686–690

```
689 Возвращает const_iterator{range_.data()}
```

<a id="sym-1623082"></a>

## boost::beast::http::basic_chunk_extensions::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/chunk_encode.hpp, строка 695 · function

```
const_iterator boost::beast::http::basic_chunk_extensions::end() const
```

AST · строки 695–700

```
698 Возвращает const_iterator{ range_.data() + range_.size()}
```

<a id="sym-1623083"></a>

## boost::beast::http::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/error.hpp, строка 31 · prototype

```
BOOST_BEAST_DECL error_code boost::beast::http::make_error_code(error ev)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623084"></a>

## boost::beast::http::detail::http_error_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/error.ipp, строка 25 · function

```
const char * boost::beast::http::detail::http_error_category::name() const
```

AST · строки 25–28

```
27 Возвращает "beast.http"
```

<a id="sym-1623085"></a>

## boost::beast::http::detail::http_error_category::http_error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/error.ipp, строка 30 · function

```
boost::beast::http::detail::http_error_category::http_error_category()
```

AST · строки 30–30

```
30 Инициализирует — : error_category(0x964627da815bf210u)
30 Пустое тело функции.
```

<a id="sym-1623086"></a>

## boost::beast::http::detail::http_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/error.ipp, строка 34 · function

```
BOOST_BEAST_DECL char const * boost::beast::http::detail::http_error_category::message(int ev,char *,std::size_t) const
```

AST · строки 34–70

```
36 Выбор ветви — switch(static_cast<error>(ev))
38   Ветка error::end_of_stream
38     Возвращает "end of stream"
39   Ветка error::partial_message
39     Возвращает "partial message"
40   Ветка error::need_more
40     Возвращает "need more"
41   Ветка error::unexpected_body
41     Возвращает "unexpected body"
42   Ветка error::need_buffer
42     Возвращает "need buffer"
43   Ветка error::end_of_chunk
43     Возвращает "end of chunk"
44   Ветка error::buffer_overflow
44     Возвращает "buffer overflow"
45   Ветка error::header_limit
45     Возвращает "header limit exceeded"
46   Ветка error::body_limit
46     Возвращает "body limit exceeded"
47   Ветка error::bad_alloc
47     Возвращает "bad alloc"
48   Ветка error::bad_line_ending
48     Возвращает "bad line ending"
49   Ветка error::bad_method
49     Возвращает "bad method"
50   Ветка error::bad_target
50     Возвращает "bad target"
51   Ветка error::bad_version
51     Возвращает "bad version"
52   Ветка error::bad_status
52     Возвращает "bad status"
53   Ветка error::bad_reason
53     Возвращает "bad reason"
54   Ветка error::bad_field
54     Возвращает "bad field"
55   Ветка error::bad_value
55     Возвращает "bad value"
56   Ветка error::bad_content_length
56     Возвращает "bad Content-Length"
57   Ветка error::bad_transfer_encoding
57     Возвращает "bad Transfer-Encoding"
58   Ветка error::bad_chunk
58     Возвращает "bad chunk"
59   Ветка error::bad_chunk_extension
59     Возвращает "bad chunk extension"
60   Ветка error::bad_obs_fold
60     Возвращает "bad obs-fold"
61   Ветка error::multiple_content_length
61     Возвращает "multiple Content-Length"
62   Ветка error::stale_parser
62     Возвращает "stale parser"
63   Ветка error::short_read
63     Возвращает "unexpected eof in body"
64   Ветка error::header_field_name_too_large
64     Возвращает "header field name too large"
65   Ветка error::header_field_value_too_large
65     Возвращает "header field value too large"
67   Ветка default
68     Возвращает "beast.http error"
```

<a id="sym-1623087"></a>

## boost::beast::http::detail::http_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/error.ipp, строка 73 · function

```
std::string boost::beast::http::detail::http_error_category::message(int ev) const
```

Возвращает результат message с аргументами ev, nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает message(ev, nullptr, 0)
```

<a id="sym-1623088"></a>

## boost::beast::http::detail::http_error_category::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/error.ipp, строка 79 · function

```
error_condition boost::beast::http::detail::http_error_category::default_error_condition(int ev) const
```

AST · строки 79–83

```
82 Возвращает error_condition{ev, *this}
```

<a id="sym-1623089"></a>

## boost::beast::http::detail::http_error_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/error.ipp, строка 86 · function

```
bool boost::beast::http::detail::http_error_category::equivalent(int ev,error_condition const & condition) const
```

AST · строки 86–92

```
90 Возвращает condition.value() == ev && &condition.category() == this
```

<a id="sym-1623090"></a>

## boost::beast::http::detail::http_error_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/error.ipp, строка 95 · function

```
bool boost::beast::http::detail::http_error_category::equivalent(error_code const & error,int ev) const
```

AST · строки 95–100

```
98 Возвращает error.value() == ev && &error.category() == this
```

<a id="sym-1623091"></a>

## boost::beast::http::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/error.ipp, строка 106 · function

```
error_code boost::beast::http::make_error_code(error ev)
```

AST · строки 106–111

```
108 Объявляет — static detail::http_error_category const cat{};
109 Возвращает error_code{static_cast< std::underlying_type<error>::type>(ev), cat}
```

<a id="sym-1623092"></a>

## boost::beast::http::detail::field_table::get_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 32 · function

```
std::uint32_t boost::beast::http::detail::field_table::get_chars(unsigned char const * p)
```

AST · строки 32–44

```
39 Возвращает p[0] | (p[1] << 8) | (p[2] << 16) | (p[3] << 24)
```

<a id="sym-1623093"></a>

## boost::beast::http::detail::field_table::digest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 52 · function

```
std::uint32_t boost::beast::http::detail::field_table::digest(string_view s)
```

AST · строки 52–76

```
54 Объявляет — std::uint32_t r = 0;
55 Объявляет — std::size_t n = s.size();
56 Объявляет — auto p = reinterpret_cast< unsigned char const*>(s.data());
60 Цикл с условием — while(n >= 4)
62   Объявляет — auto const v = get_chars(p);
63   Записывает в r значение (r * 5 + ( v | 0x20202020 ))
65   Обновляет p операцией += с 4
66   Обновляет n операцией -= с 4
69 Цикл с условием — while( n > 0 )
71   Записывает в r значение r * 5 + ( *p | 0x20 )
72   Операция — ++p
73   Операция — --n
75 Возвращает r
```

<a id="sym-1623094"></a>

## boost::beast::http::detail::field_table::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 82 · function

```
bool boost::beast::http::detail::field_table::equals(string_view lhs,string_view rhs)
```

AST · строки 82–106

```
84 Операция — using Int = std::uint32_t;
85 Объявляет — auto n = lhs.size();
86 Если (n != rhs.size())
87   Возвращает false
88 Объявляет — auto p1 = reinterpret_cast< unsigned char const*>(lhs.data());
90 Объявляет — auto p2 = reinterpret_cast< unsigned char const*>(rhs.data());
92 Объявляет — auto constexpr S = sizeof(Int);
93 Объявляет — auto constexpr Mask = static_cast<Int>( 0xDFDFDFDFDFDFDFDF & ~Int{0});
95 Цикл — for(; n >= S; p1 += S, p2 += S, n -= S)
97   Объявляет — Int const v1 = get_chars(p1);
98   Объявляет — Int const v2 = get_chars(p2);
99   Если ((v1 ^ v2) & Mask)
100     Возвращает false
102 Цикл — for(; n; ++p1, ++p2, --n)
103   Если (( *p1 ^ *p2) & 0xDF)
104     Возвращает false
105 Возвращает true
```

<a id="sym-1623095"></a>

## boost::beast::http::detail::field_table::field_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 118 · function

```
boost::beast::http::detail::field_table::field_table()
```

AST · строки 118–497

```
119 Инициализирует — : by_name_({{ // string constants "<unknown-field>", "A-IM", "Accept", "Accept-Additions", "Accept-Charset", "Accept-Datetime", "Accept-Encoding", "Accept-Features", "Accept-Language", "Accept-Patch", "Accept-Post", "Accept-Ranges", "Access-Control", "Access-Control-Allow-Credentials", "Access-Control-Allow-Headers", "Access-Control-Allow-Methods", "Access-Control-Allow-Origin", "Access-Control-Expose-Headers", "Access-Control-Max-Age", "Access-Control-Request-Headers", "Access-Control-Request-Method", "Age", "Allow", "ALPN", "Also-Control", "Alt-Svc", "Alt-Used", "Alternate-Recipient", "Alternates", "Apparently-To", "Apply-To-Redirect-Ref", "Approved", "Archive", "Archived-At", "Article-Names", "Article-Updates", "Authentication-Control", "Authentication-Info", "Authentication-Results", "Authorization", "Auto-Submitted", "Autoforwarded", "Autosubmitted", "Base", "Bcc", "Body", "C-Ext", "C-Man", "C-Opt", "C-PEP", "C-PEP-Info", "Cache-Control", "CalDAV-Timezones", "Cancel-Key", "Cancel-Lock", "Cc", "Close", "Comments", "Compliance", "Connection", "Content-Alternative", "Content-Base", "Content-Description", "Content-Disposition", "Content-Duration", "Content-Encoding", "Content-features", "Content-ID", "Content-Identifier", "Content-Language", "Content-Length", "Content-Location", "Content-MD5", "Content-Range", "Content-Return", "Content-Script-Type", "Content-Style-Type", "Content-Transfer-Encoding", "Content-Type", "Content-Version", "Control", "Conversion", "Conversion-With-Loss", "Cookie", "Cookie2", "Cost", "DASL", "Date", "Date-Received", "DAV", "Default-Style", "Deferred-Delivery", "Delivery-Date", "Delta-Base", "Depth", "Derived-From", "Destination", "Differential-ID", "Digest", "Discarded-X400-IPMS-Extensions", "Discarded-X400-MTS-Extensions", "Disclose-Recipients", "Disposition-Notification-Options", "Disposition-Notification-To", "Distribution", "DKIM-Signature", "DL-Expansion-History", "Downgraded-Bcc", "Downgraded-Cc", "Downgraded-Disposition-Notification-To", "Downgraded-Final-Recipient", "Downgraded-From", "Downgraded-In-Reply-To", "Downgraded-Mail-From", "Downgraded-Message-Id", "Downgraded-Original-Recipient", "Downgraded-Rcpt-To", "Downgraded-References", "Downgraded-Reply-To", "Downgraded-Resent-Bcc", "Downgraded-Resent-Cc", "Downgraded-Resent-From", "Downgraded-Resent-Reply-To", "Downgraded-Resent-Sender", "Downgraded-Resent-To", "Downgraded-Return-Path", "Downgraded-Sender", "Downgraded-To", "EDIINT-Features", "Eesst-Version", "Encoding", "Encrypted", "Errors-To", "ETag", "Expect", "Expires", "Expiry-Date", "Ext", "Followup-To", "Forwarded", "From", "Generate-Delivery-Report", "GetProfile", "Hobareg", "Host", "HTTP2-Settings", "If", "If-Match", "If-Modified-Since", "If-None-Match", "If-Range", "If-Schedule-Tag-Match", "If-Unmodified-Since", "IM", "Importance", "In-Reply-To", "Incomplete-Copy", "Injection-Date", "Injection-Info", "Jabber-ID", "Keep-Alive", "Keywords", "Label", "Language", "Last-Modified", "Latest-Delivery-Time", "Lines", "Link", "List-Archive", "List-Help", "List-ID", "List-Owner", "List-Post", "List-Subscribe", "List-Unsubscribe", "List-Unsubscribe-Post", "Location", "Lock-Token", "Man", "Max-Forwards", "Memento-Datetime", "Message-Context", "Message-ID", "Message-Type", "Meter", "Method-Check", "Method-Check-Expires", "MIME-Version", "MMHS-Acp127-Message-Identifier", "MMHS-Authorizing-Users", "MMHS-Codress-Message-Indicator", "MMHS-Copy-Precedence", "MMHS-Exempted-Address", "MMHS-Extended-Authorisation-Info", "MMHS-Handling-Instructions", "MMHS-Message-Instructions", "MMHS-Message-Type", "MMHS-Originator-PLAD", "MMHS-Originator-Reference", "MMHS-Other-Recipients-Indicator-CC", "MMHS-Other-Recipients-Indicator-To", "MMHS-Primary-Precedence", "MMHS-Subject-Indicator-Codes", "MT-Priority", "Negotiate", "Newsgroups", "NNTP-Posting-Date", "NNTP-Posting-Host", "Non-Compliance", "Obsoletes", "Opt", "Optional", "Optional-WWW-Authenticate", "Ordering-Type", "Organization", "Origin", "Original-Encoded-Information-Types", "Original-From", "Original-Message-ID", "Original-Recipient", "Original-Sender", "Original-Subject", "Originator-Return-Address", "Overwrite", "P3P", "Path", "PEP", "Pep-Info", "PICS-Label", "Position", "Posting-Version", "Pragma", "Prefer", "Preference-Applied", "Prevent-NonDelivery-Report", "Priority", "Privicon", "ProfileObject", "Protocol", "Protocol-Info", "Protocol-Query", "Protocol-Request", "Proxy-Authenticate", "Proxy-Authentication-Info", "Proxy-Authorization", "Proxy-Connection", "Proxy-Features", "Proxy-Instruction", "Public", "Public-Key-Pins", "Public-Key-Pins-Report-Only", "Range", "Received", "Received-SPF", "Redirect-Ref", "References", "Referer", "Referer-Root", "Relay-Version", "Reply-By", "Reply-To", "Require-Recipient-Valid-Since", "Resent-Bcc", "Resent-Cc", "Resent-Date", "Resent-From", "Resent-Message-ID", "Resent-Reply-To", "Resent-Sender", "Resent-To", "Resolution-Hint", "Resolver-Location", "Retry-After", "Return-Path", "Safe", "Schedule-Reply", "Schedule-Tag", "Sec-Fetch-Dest", "Sec-Fetch-Mode", "Sec-Fetch-Site", "Sec-Fetch-User", "Sec-WebSocket-Accept", "Sec-WebSocket-Extensions", "Sec-WebSocket-Key", "Sec-WebSocket-Protocol", "Sec-WebSocket-Version", "Security-Scheme", "See-Also", "Sender", "Sensitivity", "Server", "Set-Cookie", "Set-Cookie2", "SetProfile", "SIO-Label", "SIO-Label-History", "SLUG", "SoapAction", "Solicitation", "Status-URI", "Strict-Transport-Security", "Subject", "SubOK", "Subst", "Summary", "Supersedes", "Surrogate-Capability", "Surrogate-Control", "TCN", "TE", "Timeout", "Title", "To", "Topic", "Trailer", "Transfer-Encoding", "TTL", "UA-Color", "UA-Media", "UA-Pixels", "UA-Resolution", "UA-Windowpixels", "Upgrade", "Urgency", "URI", "User-Agent", "Variant-Vary", "Vary", "VBR-Info", "Version", "Via", "Want-Digest", "Warning", "WWW-Authenticate", "X-Archived-At", "X-Device-Accept", "X-Device-Accept-Charset", "X-Device-Accept-Encoding", "X-Device-Accept-Language", "X-Device-User-Agent", "X-Frame-Options", "X-Mittente", "X-PGP-Sig", "X-Ricevuta", "X-Riferimento-Message-ID", "X-TipoRicevuta", "X-Trasporto", "X-VerificaSicurezza", "X400-Content-Identifier", "X400-Content-Return", "X400-Content-Type", "X400-MTS-Identifier", "X400-Originator", "X400-Received", "X400-Recipients", "X400-Trace", "Xref" }})
480 Цикл — for(std::size_t i = 1, n = 256; i < n; ++i)
482   Объявляет — auto sv = by_name_[ i ];
483   Объявляет — auto h = digest(sv);
484   Объявляет — auto j = h % N;
485   Вызывает BOOST_ASSERT(map_[j][0] == 0)
486   Записывает в map_[j][0] значение static_cast<unsigned char>(i)
489 Цикл — for(std::size_t i = 256, n = by_name_.size(); i < n; ++i)
491   Объявляет — auto sv = by_name_[i];
492   Объявляет — auto h = digest(sv);
493   Объявляет — auto j = h % N;
494   Вызывает BOOST_ASSERT(map_[j][1] == 0)
495   Записывает в map_[j][1] значение static_cast<unsigned char>(i - 255)
```

<a id="sym-1623096"></a>

## boost::beast::http::detail::field_table::string_to_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 500 · function

```
field boost::beast::http::detail::field_table::string_to_field(string_view s) const
```

AST · строки 500–517

```
502 Объявляет — auto h = digest(s);
503 Объявляет — auto j = h % N;
504 Объявляет — int i = map_[j][0];
505 Объявляет — string_view s2 = by_name_[i];
506 Если (i != 0 && equals(s, s2))
507   Возвращает static_cast<field>(i)
508 Записывает в i значение map_[j][1]
509 Если (i == 0)
510   Возвращает field::unknown
511 Обновляет i операцией += с 255
512 Записывает в s2 значение by_name_[i]
514 Если (equals(s, s2))
515   Возвращает static_cast<field>(i)
516 Возвращает field::unknown
```

<a id="sym-1623097"></a>

## boost::beast::http::detail::field_table::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 527 · function

```
std::size_t boost::beast::http::detail::field_table::size() const
```

Возвращает результат by_name_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает by_name_.size()
```

<a id="sym-1623098"></a>

## boost::beast::http::detail::field_table::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 533 · function

```
const_iterator boost::beast::http::detail::field_table::begin() const
```

Возвращает результат by_name_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает by_name_.begin()
```

<a id="sym-1623099"></a>

## boost::beast::http::detail::field_table::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 539 · function

```
const_iterator boost::beast::http::detail::field_table::end() const
```

Возвращает результат by_name_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает by_name_.end()
```

<a id="sym-1623100"></a>

## boost::beast::http::detail::get_field_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 547 · function

```
BOOST_BEAST_DECL field_table const & boost::beast::http::detail::get_field_table()
```

AST · строки 547–551

```
549 Объявляет — static field_table const tab;
550 Возвращает tab
```

<a id="sym-1623101"></a>

## boost::beast::http::detail::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 555 · function

```
BOOST_BEAST_DECL string_view boost::beast::http::detail::to_string(field f)
```

AST · строки 555–560

```
557 Объявляет — auto const& v = get_field_table();
558 Вызывает BOOST_ASSERT(static_cast<unsigned>(f) < v.size())
559 Возвращает v.begin()[static_cast<unsigned>(f)]
```

<a id="sym-1623102"></a>

## boost::beast::http::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 565 · function

```
string_view boost::beast::http::to_string(field f)
```

Возвращает результат detail::to_string с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает detail::to_string(f)
```

<a id="sym-1623103"></a>

## boost::beast::http::string_to_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 571 · function

```
field boost::beast::http::string_to_field(string_view s)
```

AST · строки 571–574

```
573 Возвращает detail::get_field_table().string_to_field(s)
```

<a id="sym-1623104"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/field.ipp, строка 577 · function

```
std::ostream & boost::beast::http::operator <<(std::ostream & os,field f)
```

AST · строки 577–580

```
579 Возвращает os << to_string(f)
```

<a id="sym-1623105"></a>

## boost::beast::http::basic_fields::writer::field_iterator::field_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 48 · prototype

```
boost::beast::http::basic_fields::writer::field_iterator::field_iterator()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623106"></a>

## boost::beast::http::basic_fields::writer::field_iterator::field_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 49 · prototype

```
boost::beast::http::basic_fields::writer::field_iterator::field_iterator(field_iterator && other)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623107"></a>

## boost::beast::http::basic_fields::writer::field_iterator::field_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 50 · prototype

```
boost::beast::http::basic_fields::writer::field_iterator::field_iterator(field_iterator const & other)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623108"></a>

## boost::beast::http::basic_fields::writer::field_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 51 · prototype

```
field_iterator & boost::beast::http::basic_fields::writer::field_iterator::operator =(field_iterator && other)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623109"></a>

## boost::beast::http::basic_fields::writer::field_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 52 · prototype

```
field_iterator & boost::beast::http::basic_fields::writer::field_iterator::operator =(field_iterator const & other)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623110"></a>

## boost::beast::http::basic_fields::writer::field_iterator::field_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 55 · function

```
boost::beast::http::basic_fields::writer::field_iterator::field_iterator(iter_type it)
```

AST · строки 55–58

```
56 Инициализирует — : it_(it)
57 Пустое тело функции.
```

<a id="sym-1623111"></a>

## boost::beast::http::basic_fields::writer::field_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 61 · function

```
bool boost::beast::http::basic_fields::writer::field_iterator::operator ==(field_iterator const & other) const
```

Результат определяет оператор == для левого операнда it_ и правого операнда other.it_.

AST · строки 61–64

```
63 Возвращает it_ == other.it_
```

<a id="sym-1623112"></a>

## boost::beast::http::basic_fields::writer::field_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 67 · function

```
bool boost::beast::http::basic_fields::writer::field_iterator::operator !=(field_iterator const & other) const
```

AST · строки 67–70

```
69 Возвращает !(*this == other)
```

<a id="sym-1623113"></a>

## boost::beast::http::basic_fields::writer::field_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 73 · function

```
reference boost::beast::http::basic_fields::writer::field_iterator::operator *() const
```

Возвращает результат it_->buffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает it_->buffer()
```

<a id="sym-1623114"></a>

## boost::beast::http::basic_fields::writer::field_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 79 · function

```
field_iterator & boost::beast::http::basic_fields::writer::field_iterator::operator ++()
```

AST · строки 79–83

```
81 Операция — ++it_
82 Возвращает *this
```

<a id="sym-1623115"></a>

## boost::beast::http::basic_fields::writer::field_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 86 · function

```
field_iterator boost::beast::http::basic_fields::writer::field_iterator::operator ++(int)
```

AST · строки 86–91

```
88 Объявляет — auto temp = *this;
89 Операция — ++(*this)
90 Возвращает temp
```

<a id="sym-1623116"></a>

## boost::beast::http::basic_fields::writer::field_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 94 · function

```
field_iterator & boost::beast::http::basic_fields::writer::field_iterator::operator --()
```

AST · строки 94–98

```
96 Операция — --it_
97 Возвращает *this
```

<a id="sym-1623117"></a>

## boost::beast::http::basic_fields::writer::field_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 101 · function

```
field_iterator boost::beast::http::basic_fields::writer::field_iterator::operator --(int)
```

AST · строки 101–106

```
103 Объявляет — auto temp = *this;
104 Операция — --(*this)
105 Возвращает temp
```

<a id="sym-1623118"></a>

## boost::beast::http::basic_fields::writer::field_range::field_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 121 · function

```
boost::beast::http::basic_fields::writer::field_range::field_range(iter_type first,iter_type last)
```

AST · строки 121–125

```
122 Инициализирует — : first_(first) , last_(last)
124 Пустое тело функции.
```

<a id="sym-1623119"></a>

## boost::beast::http::basic_fields::writer::field_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 128 · function

```
const_iterator boost::beast::http::basic_fields::writer::field_range::begin() const
```

AST · строки 128–131

```
130 Возвращает first_
```

<a id="sym-1623120"></a>

## boost::beast::http::basic_fields::writer::field_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 134 · function

```
const_iterator boost::beast::http::basic_fields::writer::field_range::end() const
```

AST · строки 134–137

```
136 Возвращает last_
```

<a id="sym-1623121"></a>

## boost::beast::http::basic_fields::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 155 · prototype

```
boost::beast::http::basic_fields::writer::writer(basic_fields const & f,unsigned version,verb v)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623126)

<a id="sym-1623122"></a>

## boost::beast::http::basic_fields::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 158 · prototype

```
boost::beast::http::basic_fields::writer::writer(basic_fields const & f,unsigned version,unsigned code)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623127)

<a id="sym-1623123"></a>

## boost::beast::http::basic_fields::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 161 · prototype

```
boost::beast::http::basic_fields::writer::writer(basic_fields const & f)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623125)

<a id="sym-1623124"></a>

## boost::beast::http::basic_fields::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 164 · function

```
const_buffers_type boost::beast::http::basic_fields::writer::get() const
```

Возвращает результат const_buffers_type с аргументами *view_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает const_buffers_type(*view_)
```

<a id="sym-1623125"></a>

## boost::beast::http::basic_fields::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 172 · function

```
boost::beast::http::basic_fields::writer::writer(basic_fields const & f)
```

AST · строки 172–181

```
173 Инициализирует — : f_(f)
175 Вызывает view_.emplace( net::const_buffer{nullptr, 0}, net::const_buffer{nullptr, 0}, net::const_buffer{nullptr, 0}, field_range(f_.list_.begin(), f_.list_.end()), chunk_crlf())
```

<a id="sym-1623126"></a>

## boost::beast::http::basic_fields::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 185 · function

```
boost::beast::http::basic_fields::writer::writer(basic_fields const & f,unsigned version,verb v)
```

AST · строки 185–223

```
187 Инициализирует — : f_(f)
195 Объявляет — string_view sv;
196 Если (v == verb::unknown)
197   Записывает в sv значение f_.get_method_impl()
198 Иначе
199   Записывает в sv значение to_string(v)
203 Записывает в buf_[0] значение ' '
204 Записывает в buf_[1] значение 'H'
205 Записывает в buf_[2] значение 'T'
206 Записывает в buf_[3] значение 'T'
207 Записывает в buf_[4] значение 'P'
208 Записывает в buf_[5] значение '/'
209 Записывает в buf_[6] значение '0' + static_cast<char>(version / 10)
210 Записывает в buf_[7] значение '.'
211 Записывает в buf_[8] значение '0' + static_cast<char>(version % 10)
212 Записывает в buf_[9] значение '\r'
213 Записывает в buf_[10] значение '\n'
215 Вызывает view_.emplace( net::const_buffer{sv.data(), sv.size()}, net::const_buffer{ f_.target_or_reason_.data(), f_.target_or_reason_.size()}, net::const_buffer{buf_, 11}, field_range(f_.list_.begin(), f_.list_.end()), chunk_crlf())
```

<a id="sym-1623127"></a>

## boost::beast::http::basic_fields::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 227 · function

```
boost::beast::http::basic_fields::writer::writer(basic_fields const & f,unsigned version,unsigned code)
```

AST · строки 227–263

```
229 Инициализирует — : f_(f)
237 Записывает в buf_[0] значение 'H'
238 Записывает в buf_[1] значение 'T'
239 Записывает в buf_[2] значение 'T'
240 Записывает в buf_[3] значение 'P'
241 Записывает в buf_[4] значение '/'
242 Записывает в buf_[5] значение '0' + static_cast<char>(version / 10)
243 Записывает в buf_[6] значение '.'
244 Записывает в buf_[7] значение '0' + static_cast<char>(version % 10)
245 Записывает в buf_[8] значение ' '
246 Записывает в buf_[9] значение '0' + static_cast<char>(code / 100)
247 Записывает в buf_[10] значение '0' + static_cast<char>((code / 10) % 10)
248 Записывает в buf_[11] значение '0' + static_cast<char>(code % 10)
249 Записывает в buf_[12] значение ' '
251 Объявляет — string_view sv;
252 Если (! f_.target_or_reason_.empty())
253   Записывает в sv значение f_.target_or_reason_
254 Иначе
255   Записывает в sv значение obsolete_reason(static_cast<status>(code))
257 Вызывает view_.emplace( net::const_buffer{buf_, 13}, net::const_buffer{sv.data(), sv.size()}, net::const_buffer{"\r\n", 2}, field_range(f_.list_.begin(), f_.list_.end()), chunk_crlf{})
```

<a id="sym-1623128"></a>

## boost::beast::http::basic_fields::value_type::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 271 · function

```
char * boost::beast::http::basic_fields::value_type::data() const
```

AST · строки 271–276

```
273 Возвращает const_cast<char*>( reinterpret_cast<char const*>( static_cast<element const*>(this) + 1))
```

<a id="sym-1623129"></a>

## boost::beast::http::basic_fields::value_type::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 282 · function

```
net::const_buffer boost::beast::http::basic_fields::value_type::buffer() const
```

AST · строки 282–286

```
284 Возвращает net::const_buffer{data(), static_cast<std::size_t>(off_) + len_ + 2}
```

<a id="sym-1623130"></a>

## boost::beast::http::basic_fields::value_type::value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 291 · function

```
boost::beast::http::basic_fields::value_type::value_type(field name,string_view sname,string_view value)
```

AST · строки 291–306

```
293 Инициализирует — : off_(static_cast<off_t>(sname.size() + 2)) , len_(static_cast<off_t>(value.size())) , f_(name)
299 Объявляет — char* p = data();
300 Записывает в p[off_-2] значение ':'
301 Записывает в p[off_-1] значение ' '
302 Записывает в p[off_ + len_] значение '\r'
303 Записывает в p[off_ + len_ + 1] значение '\n'
304 Вызывает sname.copy(p, sname.size())
305 Вызывает value.copy(p + off_, value.size())
```

<a id="sym-1623131"></a>

## boost::beast::http::basic_fields::value_type::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 312 · function

```
field boost::beast::http::basic_fields::value_type::name() const
```

AST · строки 312–315

```
314 Возвращает f_
```

<a id="sym-1623132"></a>

## boost::beast::http::basic_fields::value_type::name_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 321 · function

```
string_view const boost::beast::http::basic_fields::value_type::name_string() const
```

AST · строки 321–325

```
323 Возвращает {data(), static_cast<std::size_t>(off_ - 2)}
```

<a id="sym-1623133"></a>

## boost::beast::http::basic_fields::value_type::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 331 · function

```
string_view const boost::beast::http::basic_fields::value_type::value() const
```

AST · строки 331–335

```
333 Возвращает {data() + off_, static_cast<std::size_t>(len_)}
```

<a id="sym-1623134"></a>

## boost::beast::http::basic_fields::element::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 340 · function

```
boost::beast::http::basic_fields::element::element(field name,string_view sname,string_view value)
```

AST · строки 340–344

```
342 Инициализирует — : value_type(name, sname, value)
343 Пустое тело функции.
```

<a id="sym-1623135"></a>

## boost::beast::http::basic_fields::~basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 350 · function

```
boost::beast::http::basic_fields::~basic_fields()
```

AST · строки 350–356

```
352 Вызывает delete_list()
353 Вызывает realloc_string(method_, {})
354 Вызывает realloc_string( target_or_reason_, {})
```

<a id="sym-1623136"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 360 · function

```
boost::beast::http::basic_fields::basic_fields(Allocator const & alloc)
```

AST · строки 360–363

```
361 Инициализирует — : boost::empty_value<Allocator>(boost::empty_init_t(), alloc)
362 Пустое тело функции.
```

<a id="sym-1623137"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 367 · function

```
boost::beast::http::basic_fields::basic_fields(basic_fields && other)
```

AST · строки 367–375

```
368 Инициализирует — : boost::empty_value<Allocator>(boost::empty_init_t(), std::move(other.get())) , set_(std::move(other.set_)) , list_(std::move(other.list_)) , method_(boost::exchange(other.method_, {})) , target_or_reason_(boost::exchange(other.target_or_reason_, {}))
374 Пустое тело функции.
```

<a id="sym-1623138"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 379 · function

```
boost::beast::http::basic_fields::basic_fields(basic_fields && other,Allocator const & alloc)
```

AST · строки 379–393

```
380 Инициализирует — : boost::empty_value<Allocator>(boost::empty_init_t(), alloc)
382 Если (this->get() != other.get())
384   Вызывает copy_all(other)
386 Иначе
388   Записывает в set_ значение std::move(other.set_)
389   Записывает в list_ значение std::move(other.list_)
390   Записывает в method_ значение other.method_
391   Записывает в target_or_reason_ значение other.target_or_reason_
```

<a id="sym-1623139"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 397 · function

```
boost::beast::http::basic_fields::basic_fields(basic_fields const & other)
```

AST · строки 397–402

```
398 Инициализирует — : boost::empty_value<Allocator>(boost::empty_init_t(), alloc_traits:: select_on_container_copy_construction(other.get()))
401 Вызывает copy_all(other)
```

<a id="sym-1623140"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 406 · function

```
boost::beast::http::basic_fields::basic_fields(basic_fields const & other,Allocator const & alloc)
```

AST · строки 406–411

```
408 Инициализирует — : boost::empty_value<Allocator>(boost::empty_init_t(), alloc)
410 Вызывает copy_all(other)
```

<a id="sym-1623141"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 416 · function

```
boost::beast::http::basic_fields::basic_fields(basic_fields<OtherAlloc> const & other)
```

Передаёт управление copy_all с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает copy_all(other)
```

<a id="sym-1623142"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 424 · function

```
boost::beast::http::basic_fields::basic_fields(basic_fields<OtherAlloc> const & other,Allocator const & alloc)
```

AST · строки 424–429

```
426 Инициализирует — : boost::empty_value<Allocator>(boost::empty_init_t(), alloc)
428 Вызывает copy_all(other)
```

<a id="sym-1623143"></a>

## boost::beast::http::basic_fields::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 434 · function

```
auto boost::beast::http::basic_fields::operator =(basic_fields && other)
```

AST · строки 434–442

```
438 Если (this == &other)
439   Возвращает *this
440 Вызывает move_assign(other, pocma{})
441 Возвращает *this
```

<a id="sym-1623144"></a>

## boost::beast::http::basic_fields::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 447 · function

```
basic_fields & boost::beast::http::basic_fields::operator =(basic_fields const & other)
```

AST · строки 447–452

```
450 Вызывает copy_assign(other, pocca{})
451 Возвращает *this
```

<a id="sym-1623145"></a>

## boost::beast::http::basic_fields::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 458 · function

```
basic_fields & boost::beast::http::basic_fields::operator =(basic_fields<OtherAlloc> const & other)
```

AST · строки 458–464

```
461 Вызывает clear_all()
462 Вызывает copy_all(other)
463 Возвращает *this
```

<a id="sym-1623146"></a>

## boost::beast::http::basic_fields::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 475 · function

```
string_view const boost::beast::http::basic_fields::at(field name) const
```

AST · строки 475–483

```
477 Вызывает BOOST_ASSERT(name != field::unknown)
478 Объявляет — auto const it = find(name);
479 Если (it == end())
480   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range{ "field not found"})
482 Возвращает it->value()
```

<a id="sym-1623147"></a>

## boost::beast::http::basic_fields::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 488 · function

```
string_view const boost::beast::http::basic_fields::at(string_view name) const
```

AST · строки 488–495

```
490 Объявляет — auto const it = find(name);
491 Если (it == end())
492   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range{ "field not found"})
494 Возвращает it->value()
```

<a id="sym-1623148"></a>

## boost::beast::http::basic_fields::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 500 · function

```
string_view const boost::beast::http::basic_fields::operator [](field name) const
```

AST · строки 500–507

```
502 Вызывает BOOST_ASSERT(name != field::unknown)
503 Объявляет — auto const it = find(name);
504 Если (it == end())
505   Возвращает {}
506 Возвращает it->value()
```

<a id="sym-1623149"></a>

## boost::beast::http::basic_fields::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 512 · function

```
string_view const boost::beast::http::basic_fields::operator [](string_view name) const
```

AST · строки 512–518

```
514 Объявляет — auto const it = find(name);
515 Если (it == end())
516   Возвращает {}
517 Возвращает it->value()
```

<a id="sym-1623150"></a>

## boost::beast::http::basic_fields::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 529 · function

```
void boost::beast::http::basic_fields::clear()
```

AST · строки 529–534

```
531 Вызывает delete_list()
532 Вызывает set_.clear()
533 Вызывает list_.clear()
```

<a id="sym-1623151"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 540 · function

```
void boost::beast::http::basic_fields::insert(field name,string_view value)
```

AST · строки 540–544

```
542 Вызывает BOOST_ASSERT(name != field::unknown)
543 Вызывает insert(name, to_string(name), value)
```

<a id="sym-1623152"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 549 · function

```
void boost::beast::http::basic_fields::insert(string_view sname,string_view value)
```

AST · строки 549–553

```
551 Вызывает insert( string_to_field(sname), sname, value)
```

<a id="sym-1623153"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 558 · function

```
void boost::beast::http::basic_fields::insert(field name,string_view sname,string_view value,error_code & ec)
```

AST · строки 558–569

```
564 Записывает в ec значение {}
565 Объявляет — auto* e = try_create_new_element(name, sname, value, ec);
566 Если (ec.failed())
567   Завершает вызов без значения
568 Вызывает insert_element(*e)
```

<a id="sym-1623154"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 574 · function

```
void boost::beast::http::basic_fields::insert(field name,string_view sname,string_view value)
```

AST · строки 574–579

```
577 Вызывает insert_element( new_element(name, sname, value))
```

<a id="sym-1623155"></a>

## boost::beast::http::basic_fields::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 584 · function

```
void boost::beast::http::basic_fields::set(field name,string_view value)
```

AST · строки 584–589

```
586 Вызывает BOOST_ASSERT(name != field::unknown)
587 Вызывает set_element( new_element(name, to_string(name), value))
```

<a id="sym-1623156"></a>

## boost::beast::http::basic_fields::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 594 · function

```
void boost::beast::http::basic_fields::set(string_view sname,string_view value)
```

AST · строки 594–598

```
596 Вызывает set_element(new_element( string_to_field(sname), sname, value))
```

<a id="sym-1623157"></a>

## boost::beast::http::basic_fields::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 603 · function

```
const_iterator boost::beast::http::basic_fields::erase(const_iterator pos)
```

AST · строки 603–612

```
606 Объявляет — auto next = pos;
607 Объявляет — auto& e = *next++;
608 Вызывает set_.erase(set_.iterator_to(e))
609 Вызывает list_.erase(pos)
610 Вызывает delete_element(const_cast<element&>(e))
611 Возвращает next
```

<a id="sym-1623158"></a>

## boost::beast::http::basic_fields::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 617 · function

```
std::size_t boost::beast::http::basic_fields::erase(field name)
```

AST · строки 617–621

```
619 Вызывает BOOST_ASSERT(name != field::unknown)
620 Возвращает erase(to_string(name))
```

<a id="sym-1623159"></a>

## boost::beast::http::basic_fields::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 626 · function

```
std::size_t boost::beast::http::basic_fields::erase(string_view name)
```

AST · строки 626–637

```
628 Объявляет — std::size_t n =0;
629 Вызывает set_.erase_and_dispose(name, key_compare{}, [&](element* e) { ++n; list_.erase(list_.iterator_to(*e)); delete_element(*e); })
636 Возвращает n
```

<a id="sym-1623160"></a>

## boost::beast::http::basic_fields::erase::__anon5c0cc9450102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 631 · function

```
boost::beast::http::basic_fields::erase::__anon5c0cc9450102(element* e)
```

Лямбда AST · строки 631–635

```
630 Захват лямбды — [&]
632 Операция — ++n
633 Вызывает list_.erase(list_.iterator_to(*e))
634 Вызывает delete_element(*e)
```

<a id="sym-1623161"></a>

## boost::beast::http::basic_fields::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 642 · function

```
void boost::beast::http::basic_fields::swap(basic_fields<Allocator> & other)
```

Передаёт управление swap с аргументами other, pocs{}. Сам вызов записан как отдельная инструкция.

AST · строки 642–645

```
644 Вызывает swap(other, pocs{})
```

<a id="sym-1623162"></a>

## boost::beast::http::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 649 · function

```
void boost::beast::http::swap(basic_fields<Allocator> & lhs,basic_fields<Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 649–654

```
653 Вызывает lhs.swap(rhs)
```

<a id="sym-1623163"></a>

## boost::beast::http::basic_fields::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 666 · function

```
std::size_t boost::beast::http::basic_fields::count(field name) const
```

AST · строки 666–670

```
668 Вызывает BOOST_ASSERT(name != field::unknown)
669 Возвращает count(to_string(name))
```

<a id="sym-1623164"></a>

## boost::beast::http::basic_fields::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 675 · function

```
std::size_t boost::beast::http::basic_fields::count(string_view name) const
```

Возвращает результат set_.count с аргументами name, key_compare{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает set_.count(name, key_compare{})
```

<a id="sym-1623165"></a>

## boost::beast::http::basic_fields::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 684 · function

```
const_iterator boost::beast::http::basic_fields::find(field name) const
```

AST · строки 684–689

```
687 Вызывает BOOST_ASSERT(name != field::unknown)
688 Возвращает find(to_string(name))
```

<a id="sym-1623166"></a>

## boost::beast::http::basic_fields::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 694 · function

```
const_iterator boost::beast::http::basic_fields::find(string_view name) const
```

AST · строки 694–702

```
697 Объявляет — auto const it = set_.find( name, key_compare{});
699 Если (it == set_.end())
700   Возвращает list_.end()
701 Возвращает list_.iterator_to(*it)
```

<a id="sym-1623167"></a>

## boost::beast::http::basic_fields::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 708 · function

```
std::pair<const_iterator,const_iterator> boost::beast::http::basic_fields::equal_range(field name) const
```

AST · строки 708–713

```
711 Вызывает BOOST_ASSERT(name != field::unknown)
712 Возвращает equal_range(to_string(name))
```

<a id="sym-1623168"></a>

## boost::beast::http::basic_fields::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 718 · function

```
std::pair<const_iterator,const_iterator> boost::beast::http::basic_fields::equal_range(string_view name) const
```

AST · строки 718–728

```
721 Объявляет — auto result = set_.equal_range(name, key_compare{});
723 Если (result.first == result.second)
724   Возвращает {list_.end(), list_.end()}
725 Возвращает { list_.iterator_to(*result.first), ++list_.iterator_to(*(--result.second))}
```

<a id="sym-1623169"></a>

## boost::beast::http::detail::iequals_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 737 · function

```
bool boost::beast::http::detail::iequals_predicate::operator ()(string_view s) const
```

AST · строки 737–740

```
739 Возвращает beast::iequals(s, sv1) || beast::iequals(s, sv2)
```

<a id="sym-1623170"></a>

## boost::beast::http::detail::filter_token_list_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 749 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::filter_token_list_last(beast::detail::temporary_buffer & s,string_view value,iequals_predicate const & pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623171"></a>

## boost::beast::http::detail::keep_alive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 756 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::keep_alive_impl(beast::detail::temporary_buffer & s,string_view value,unsigned version,bool keep_alive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623172"></a>

## boost::beast::http::basic_fields::get_method_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 770 · function

```
string_view boost::beast::http::basic_fields::get_method_impl() const
```

AST · строки 770–773

```
772 Возвращает method_
```

<a id="sym-1623173"></a>

## boost::beast::http::basic_fields::get_target_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 779 · function

```
string_view boost::beast::http::basic_fields::get_target_impl() const
```

AST · строки 779–786

```
781 Если (target_or_reason_.empty())
782   Возвращает target_or_reason_
783 Возвращает { target_or_reason_.data() + 1, target_or_reason_.size() - 1}
```

<a id="sym-1623174"></a>

## boost::beast::http::basic_fields::get_reason_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 792 · function

```
string_view boost::beast::http::basic_fields::get_reason_impl() const
```

AST · строки 792–795

```
794 Возвращает target_or_reason_
```

<a id="sym-1623175"></a>

## boost::beast::http::basic_fields::get_chunked_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 800 · function

```
bool boost::beast::http::basic_fields::get_chunked_impl() const
```

AST · строки 800–812

```
802 Объявляет — auto const te = token_list{ (*this)[field::transfer_encoding]};
804 Цикл — for(auto it = te.begin(); it != te.end();)
806   Объявляет — auto const next = std::next(it);
807   Если (next == te.end())
808     Возвращает beast::iequals(*it, "chunked")
809   Записывает в it значение next
811 Возвращает false
```

<a id="sym-1623176"></a>

## boost::beast::http::basic_fields::get_keep_alive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 817 · function

```
bool boost::beast::http::basic_fields::get_keep_alive_impl(unsigned version) const
```

AST · строки 817–831

```
819 Объявляет — auto const it = find(field::connection);
820 Если (version < 11)
822   Если (it == end())
823     Возвращает false
824   Возвращает token_list{ it->value()}.exists("keep-alive")
827 Если (it == end())
828   Возвращает true
829 Возвращает ! token_list{ it->value()}.exists("close")
```

<a id="sym-1623177"></a>

## boost::beast::http::basic_fields::has_content_length_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 836 · function

```
bool boost::beast::http::basic_fields::has_content_length_impl() const
```

AST · строки 836–839

```
838 Возвращает count(field::content_length) > 0
```

<a id="sym-1623178"></a>

## boost::beast::http::basic_fields::set_method_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 845 · function

```
void boost::beast::http::basic_fields::set_method_impl(string_view s)
```

Передаёт управление realloc_string с аргументами method_, s. Сам вызов записан как отдельная инструкция.

AST · строки 845–848

```
847 Вызывает realloc_string(method_, s)
```

<a id="sym-1623179"></a>

## boost::beast::http::basic_fields::set_target_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 854 · function

```
void boost::beast::http::basic_fields::set_target_impl(string_view s)
```

Передаёт управление realloc_target с аргументами  target_or_reason_, s. Сам вызов записан как отдельная инструкция.

AST · строки 854–858

```
856 Вызывает realloc_target( target_or_reason_, s)
```

<a id="sym-1623180"></a>

## boost::beast::http::basic_fields::set_reason_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 864 · function

```
void boost::beast::http::basic_fields::set_reason_impl(string_view s)
```

Передаёт управление realloc_string с аргументами  target_or_reason_, s. Сам вызов записан как отдельная инструкция.

AST · строки 864–868

```
866 Вызывает realloc_string( target_or_reason_, s)
```

<a id="sym-1623181"></a>

## boost::beast::http::basic_fields::set_chunked_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 873 · function

```
void boost::beast::http::basic_fields::set_chunked_impl(bool value)
```

AST · строки 873–911

```
875 Объявляет — beast::detail::temporary_buffer buf;
876 Объявляет — auto it = find(field::transfer_encoding);
877 Если (value)
880   Если (it == end())
882     Вызывает set(field::transfer_encoding, "chunked")
883     Завершает вызов без значения
885   Объявляет — auto const te = token_list{it->value()};
886   Цикл — for(auto itt = te.begin();;)
888     Объявляет — auto const next = std::next(itt);
889     Если (next == te.end())
891       Если (beast::iequals(*itt, "chunked"))
892         Завершает вызов без значения
893       Выходит из ближайшего цикла или switch — break;
895     Записывает в itt значение next
898   Вызывает buf.append(it->value(), ", chunked")
899   Вызывает set(field::transfer_encoding, buf.view())
900   Завершает вызов без значения
903 Если (it == end())
904   Завершает вызов без значения
906 Вызывает detail::filter_token_list_last(buf, it->value(), {"chunked", {}})
907 Если (! buf.empty())
908   Вызывает set(field::transfer_encoding, buf.view())
909 Иначе
910   Вызывает erase(field::transfer_encoding)
```

<a id="sym-1623182"></a>

## boost::beast::http::basic_fields::set_content_length_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 916 · function

```
void boost::beast::http::basic_fields::set_content_length_impl(boost::optional<std::uint64_t> const & value)
```

AST · строки 916–927

```
919 Если (! value)
920   Вызывает erase(field::content_length)
921 Иначе
923   Объявляет — auto s = to_static_string(*value);
924   Вызывает set(field::content_length, to_string_view(s))
```

<a id="sym-1623183"></a>

## boost::beast::http::basic_fields::set_keep_alive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 932 · function

```
void boost::beast::http::basic_fields::set_keep_alive_impl(unsigned version,bool keep_alive)
```

AST · строки 932–943

```
936 Объявляет — auto const value = (*this)[field::connection];
937 Объявляет — beast::detail::temporary_buffer buf;
938 Вызывает detail::keep_alive_impl(buf, value, version, keep_alive)
939 Если (buf.empty())
940   Вызывает erase(field::connection)
941 Иначе
942   Вызывает set(field::connection, buf.view())
```

<a id="sym-1623184"></a>

## boost::beast::http::basic_fields::try_create_new_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 950 · function

```
element * boost::beast::http::basic_fields::try_create_new_element(field name,string_view sname,string_view value,error_code & ec)
```

AST · строки 950–976

```
956 Если (sname.size() > max_name_size)
958   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::header_field_name_too_large)
959   Возвращает nullptr
961 Если (value.size() > max_value_size)
963   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::header_field_value_too_large)
964   Возвращает nullptr
966 Записывает в value значение detail::trim(value)
967 Объявляет — std::uint16_t const off = static_cast<off_t>(sname.size() + 2);
969 Объявляет — std::uint16_t const len = static_cast<off_t>(value.size());
971 Объявляет — auto a = rebind_type{this->get()};
972 Объявляет — auto const p = alloc_traits::allocate(a, (sizeof(element) + off + len + 2 + sizeof(align_type) - 1) / sizeof(align_type));
975 Возвращает ::new(p) element(name, sname, value)
```

<a id="sym-1623185"></a>

## boost::beast::http::basic_fields::new_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 981 · function

```
element & boost::beast::http::basic_fields::new_element(field name,string_view sname,string_view value)
```

AST · строки 981–991

```
986 Объявляет — error_code ec;
987 Объявляет — auto* e = try_create_new_element(name, sname, value, ec);
988 Если (ec.failed())
989   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
990 Возвращает *e
```

<a id="sym-1623186"></a>

## boost::beast::http::basic_fields::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 996 · function

```
void boost::beast::http::basic_fields::insert_element(element & e)
```

AST · строки 996–1019

```
998 Объявляет — auto const before = set_.upper_bound(e.name_string(), key_compare{});
1000 Если (before == set_.begin())
1002   Вызывает BOOST_ASSERT(count(e.name_string()) == 0)
1003   Вызывает set_.insert_before(before, e)
1004   Вызывает list_.push_back(e)
1005   Завершает вызов без значения
1007 Объявляет — auto const last = std::prev(before);
1009 Если (! beast::iequals(e.name_string(), last->name_string()))
1011   Вызывает BOOST_ASSERT(count(e.name_string()) == 0)
1012   Вызывает set_.insert_before(before, e)
1013   Вызывает list_.push_back(e)
1014   Завершает вызов без значения
1017 Вызывает set_.insert_before(before, e)
1018 Вызывает list_.insert(++list_.iterator_to(*last), e)
```

<a id="sym-1623187"></a>

## boost::beast::http::basic_fields::delete_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1024 · function

```
void boost::beast::http::basic_fields::delete_element(element & e)
```

AST · строки 1024–1033

```
1026 Объявляет — auto a = rebind_type{this->get()};
1027 Объявляет — auto const n = (sizeof(element) + e.off_ + e.len_ + 2 + sizeof(align_type) - 1) / sizeof(align_type);
1030 Вызывает e.~element()
1031 Вызывает alloc_traits::deallocate(a, reinterpret_cast<align_type*>(&e), n)
```

<a id="sym-1623188"></a>

## boost::beast::http::basic_fields::set_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1038 · function

```
void boost::beast::http::basic_fields::set_element(element & e)
```

AST · строки 1038–1063

```
1040 Объявляет — auto it = set_.lower_bound( e.name_string(), key_compare{});
1042 Если (it == set_.end() || ! beast::iequals( e.name_string(), it->name_string()))
1045   Вызывает set_.insert_before(it, e)
1046   Вызывает list_.push_back(e)
1047   Завершает вызов без значения
1049 Цикл — for(;;)
1051   Объявляет — auto next = it;
1052   Операция — ++next
1053   Вызывает set_.erase(it)
1054   Вызывает list_.erase(list_.iterator_to(*it))
1055   Вызывает delete_element(*it)
1056   Записывает в it значение next
1057   Если (it == set_.end() || ! beast::iequals(e.name_string(), it->name_string()))
1059     Выходит из ближайшего цикла или switch — break;
1061 Вызывает set_.insert_before(it, e)
1062 Вызывает list_.push_back(e)
```

<a id="sym-1623189"></a>

## boost::beast::http::basic_fields::realloc_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1068 · function

```
void boost::beast::http::basic_fields::realloc_string(string_view & dest,string_view s)
```

AST с фрагментами · строки 1068–1088

```
1070 Если (dest.empty() && s.empty())
1071   Завершает вызов без значения
1072 Объявляет — auto a = typename beast::detail::allocator_traits< Allocator>::template rebind_alloc< char>(this->get());
1075 Объявляет — char* p = nullptr;
1076 Если (! s.empty())
1078   Записывает в p значение a.allocate(s.size())
1079   Вызывает s.copy(p, s.size())
1081 Если (! dest.empty())
1082   Вызывает a.deallocate(const_cast<char*>( dest.data()), dest.size())
1084 Если (p)
1085   Записывает в dest значение {p, s.size()}
1086 Иначе
1087   Записывает в dest значение {}
```

<a id="sym-1623190"></a>

## boost::beast::http::basic_fields::realloc_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1093 · function

```
void boost::beast::http::basic_fields::realloc_target(string_view & dest,string_view s)
```

AST с фрагментами · строки 1093–1118

```
1099 Если (dest.empty() && s.empty())
1100   Завершает вызов без значения
1101 Объявляет — auto a = typename beast::detail::allocator_traits< Allocator>::template rebind_alloc< char>(this->get());
1104 Объявляет — char* p = nullptr;
1105 Если (! s.empty())
1107   Записывает в p значение a.allocate(1 + s.size())
1108   Записывает в p[0] значение ' '
1109   Вызывает s.copy(p + 1, s.size())
1111 Если (! dest.empty())
1112   Вызывает a.deallocate(const_cast<char*>( dest.data()), dest.size())
1114 Если (p)
1115   Записывает в dest значение {p, 1 + s.size()}
1116 Иначе
1117   Записывает в dest значение {}
```

<a id="sym-1623191"></a>

## boost::beast::http::basic_fields::copy_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1124 · function

```
void boost::beast::http::basic_fields::copy_all(basic_fields<OtherAlloc> const & other)
```

AST · строки 1124–1131

```
1126 Перебор — for(auto const& e : other.list_)
1127   Вызывает insert(e.name(), e.name_string(), e.value())
1128 Вызывает realloc_string(method_, other.method_)
1129 Вызывает realloc_string(target_or_reason_, other.target_or_reason_)
```

<a id="sym-1623192"></a>

## boost::beast::http::basic_fields::clear_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1136 · function

```
void boost::beast::http::basic_fields::clear_all()
```

AST · строки 1136–1141

```
1138 Вызывает clear()
1139 Вызывает realloc_string(method_, {})
1140 Вызывает realloc_string(target_or_reason_, {})
```

<a id="sym-1623193"></a>

## boost::beast::http::basic_fields::delete_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1146 · function

```
void boost::beast::http::basic_fields::delete_list()
```

AST · строки 1146–1150

```
1148 Цикл — for(auto it = list_.begin(); it != list_.end();)
1149   Вызывает delete_element(*it++)
```

<a id="sym-1623194"></a>

## boost::beast::http::basic_fields::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1158 · function

```
void boost::beast::http::basic_fields::move_assign(basic_fields & other,std::true_type)
```

AST · строки 1158–1168

```
1160 Вызывает clear_all()
1161 Записывает в this->get() значение std::move(other.get())
1162 Записывает в set_ значение std::move(other.set_)
1163 Записывает в list_ значение std::move(other.list_)
1164 Записывает в method_ значение other.method_
1165 Записывает в target_or_reason_ значение other.target_or_reason_
1166 Записывает в other.method_ значение {}
1167 Записывает в other.target_or_reason_ значение {}
```

<a id="sym-1623195"></a>

## boost::beast::http::basic_fields::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1174 · function

```
void boost::beast::http::basic_fields::move_assign(basic_fields & other,std::false_type)
```

AST · строки 1174–1190

```
1176 Вызывает clear_all()
1177 Если (this->get() != other.get())
1179   Вызывает copy_all(other)
1181 Иначе
1183   Записывает в set_ значение std::move(other.set_)
1184   Записывает в list_ значение std::move(other.list_)
1185   Записывает в method_ значение other.method_
1186   Записывает в target_or_reason_ значение other.target_or_reason_
1187   Записывает в other.method_ значение {}
1188   Записывает в other.target_or_reason_ значение {}
```

<a id="sym-1623196"></a>

## boost::beast::http::basic_fields::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1196 · function

```
void boost::beast::http::basic_fields::copy_assign(basic_fields const & other,std::true_type)
```

AST · строки 1196–1201

```
1198 Вызывает clear_all()
1199 Записывает в this->get() значение other.get()
1200 Вызывает copy_all(other)
```

<a id="sym-1623197"></a>

## boost::beast::http::basic_fields::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1207 · function

```
void boost::beast::http::basic_fields::copy_assign(basic_fields const & other,std::false_type)
```

AST · строки 1207–1211

```
1209 Вызывает clear_all()
1210 Вызывает copy_all(other)
```

<a id="sym-1623198"></a>

## boost::beast::http::basic_fields::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1217 · function

```
void boost::beast::http::basic_fields::swap(basic_fields & other,std::true_type)
```

AST · строки 1217–1225

```
1219 Объявляет — using std::swap;
1220 Вызывает swap(this->get(), other.get())
1221 Вызывает swap(set_, other.set_)
1222 Вызывает swap(list_, other.list_)
1223 Вызывает swap(method_, other.method_)
1224 Вызывает swap(target_or_reason_, other.target_or_reason_)
```

<a id="sym-1623199"></a>

## boost::beast::http::basic_fields::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.hpp, строка 1231 · function

```
void boost::beast::http::basic_fields::swap(basic_fields & other,std::false_type)
```

AST · строки 1231–1239

```
1233 Вызывает BOOST_ASSERT(this->get() == other.get())
1234 Объявляет — using std::swap;
1235 Вызывает swap(set_, other.set_)
1236 Вызывает swap(list_, other.list_)
1237 Вызывает swap(method_, other.method_)
1238 Вызывает swap(target_or_reason_, other.target_or_reason_)
```

<a id="sym-1623200"></a>

## boost::beast::http::detail::filter_token_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.ipp, строка 30 · function

```
void boost::beast::http::detail::filter_token_list(beast::detail::temporary_buffer & s,string_view value,iequals_predicate const & pred)
```

AST · строки 30–51

```
35 Объявляет — token_list te{value};
36 Объявляет — auto it = te.begin();
37 Объявляет — auto last = te.end();
38 Если (it == last)
39   Завершает вызов без значения
40 Цикл с условием — while(pred(*it))
41   Если (++it == last)
42     Завершает вызов без значения
43 Вызывает s.append(*it)
44 Цикл с условием — while(++it != last)
46   Если (! pred(*it))
48     Вызывает s.append(", ", *it)
```

<a id="sym-1623201"></a>

## boost::beast::http::detail::filter_token_list_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.ipp, строка 54 · function

```
void boost::beast::http::detail::filter_token_list_last(beast::detail::temporary_buffer & s,string_view value,iequals_predicate const & pred)
```

AST · строки 54–86

```
59 Объявляет — token_list te{value};
60 Если (te.begin() != te.end())
62   Объявляет — auto it = te.begin();
63   Объявляет — auto next = std::next(it);
64   Если (next == te.end())
66     Если (! pred(*it))
67       Вызывает s.append(*it)
68     Завершает вызов без значения
70   Вызывает s.append(*it)
71   Цикл — for(;;)
73     Записывает в it значение next
74     Записывает в next значение std::next(it)
75     Если (next == te.end())
77       Если (! pred(*it))
79         Вызывает s.append(", ", *it)
81       Завершает вызов без значения
83     Вызывает s.append(", ", *it)
```

<a id="sym-1623202"></a>

## boost::beast::http::detail::keep_alive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/fields.ipp, строка 89 · function

```
void boost::beast::http::detail::keep_alive_impl(beast::detail::temporary_buffer & s,string_view value,unsigned version,bool keep_alive)
```

AST · строки 89–131

```
93 Если (version < 11)
95   Если (keep_alive)
98     Вызывает filter_token_list(s, value, iequals_predicate{"close", {}})
100     Если (s.empty())
101       Вызывает s.append("keep-alive")
102     Иначе
102       Если (! token_list{value}.exists("keep-alive"))
103         Вызывает s.append(", keep-alive")
105   Иначе
108     Вызывает filter_token_list(s, value, iequals_predicate{"close", "keep-alive"})
112 Иначе
114   Если (keep_alive)
117     Вызывает filter_token_list(s, value, iequals_predicate{"close", "keep-alive"})
120   Иначе
123     Вызывает filter_token_list(s, value, iequals_predicate{"keep-alive", {}})
125     Если (s.empty())
126       Вызывает s.append("close")
127     Иначе
127       Если (! token_list{value}.exists("close"))
128         Вызывает s.append(", close")
```

<a id="sym-1623203"></a>

## boost::beast::http::basic_file_body::value_type::~value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 77 · prototype

```
boost::beast::http::basic_file_body::value_type::~value_type()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623204"></a>

## boost::beast::http::basic_file_body::value_type::value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 78 · prototype

```
boost::beast::http::basic_file_body::value_type::value_type()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623205"></a>

## boost::beast::http::basic_file_body::value_type::value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 79 · prototype

```
boost::beast::http::basic_file_body::value_type::value_type(value_type && other)
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623206"></a>

## boost::beast::http::basic_file_body::value_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 80 · prototype

```
value_type & boost::beast::http::basic_file_body::value_type::operator =(value_type && other)
```

Явное объявление · строки 80–80

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623207"></a>

## boost::beast::http::basic_file_body::value_type::file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 82 · function

```
file_win32 & boost::beast::http::basic_file_body::value_type::file()
```

Границы Ctags · строки 82–85

```
84 Возвращает file_
```

<a id="sym-1623208"></a>

## boost::beast::http::basic_file_body::value_type::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 88 · function

```
bool boost::beast::http::basic_file_body::value_type::is_open() const
```

Возвращает результат file_.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает file_.is_open()
```

<a id="sym-1623209"></a>

## boost::beast::http::basic_file_body::value_type::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 94 · function

```
std::uint64_t boost::beast::http::basic_file_body::value_type::size() const
```

AST · строки 94–97

```
96 Возвращает last_ - first_
```

<a id="sym-1623210"></a>

## boost::beast::http::basic_file_body::value_type::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 100 · prototype

```
void boost::beast::http::basic_file_body::value_type::close()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622666) · [вариант 2](symbols-1624.md#sym-1623222)

Употребления имени в той же области · [строка 205](symbols-1623.md#sym-1622667) · [строка 262](symbols-1624.md#sym-1623223) · [строка 286](symbols-1624.md#sym-1623224)

<a id="sym-1623211"></a>

## boost::beast::http::basic_file_body::value_type::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 103 · prototype

```
void boost::beast::http::basic_file_body::value_type::open(char const * path,file_mode mode,error_code & ec)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622667) · [вариант 2](symbols-1624.md#sym-1623223)

<a id="sym-1623212"></a>

## boost::beast::http::basic_file_body::value_type::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 106 · prototype

```
void boost::beast::http::basic_file_body::value_type::reset(file_win32 && file,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623224)

<a id="sym-1623213"></a>

## boost::beast::http::basic_file_body::value_type::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 109 · prototype

```
void boost::beast::http::basic_file_body::value_type::seek(std::uint64_t offset,error_code & ec)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622669) · [вариант 2](symbols-1624.md#sym-1623225)

<a id="sym-1623214"></a>

## boost::beast::http::basic_file_body::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 138 · function

```
boost::beast::http::basic_file_body::writer::writer(header<isRequest,Fields> &,value_type & b)
```

AST · строки 138–143

```
139 Инициализирует — : body_(b) , pos_(body_.first_)
142 Вызывает BOOST_ASSERT(body_.file_.is_open())
```

<a id="sym-1623215"></a>

## boost::beast::http::basic_file_body::writer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 146 · function

```
void boost::beast::http::basic_file_body::writer::init(error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

AST · строки 146–150

```
148 Вызывает BOOST_ASSERT(body_.file_.is_open())
149 Вызывает ec.clear()
```

<a id="sym-1623216"></a>

## boost::beast::http::basic_file_body::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 153 · function

```
boost::optional<std::pair<const_buffers_type,bool>> boost::beast::http::basic_file_body::writer::get(error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

AST · строки 153–176

```
155 Объявляет — std::size_t const n = (std::min)(sizeof(buf_), beast::detail::clamp(body_.last_ - pos_));
157 Если (n == 0)
159   Записывает в ec значение {}
160   Возвращает boost::none
162 Объявляет — auto const nread = body_.file_.read(buf_, n, ec);
163 Если (ec)
164   Возвращает boost::none
165 Если (nread == 0)
167   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::short_read)
168   Возвращает boost::none
170 Вызывает BOOST_ASSERT(nread != 0)
171 Обновляет pos_ операцией += с nread
172 Записывает в ec значение {}
173 Возвращает {{ {buf_, nread}, // buffer to return. pos_ < body_.last_}}
```

<a id="sym-1623217"></a>

## boost::beast::http::basic_file_body::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 188 · function

```
boost::beast::http::basic_file_body::reader::reader(header<isRequest,Fields> &,value_type & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

AST · строки 188–191

```
189 Инициализирует — : body_(b)
190 Пустое тело функции.
```

<a id="sym-1623218"></a>

## boost::beast::http::basic_file_body::reader::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 194 · function

```
void boost::beast::http::basic_file_body::reader::init(boost::optional<std::uint64_t> const & content_length,error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

AST · строки 194–202

```
199 Вызывает boost::ignore_unused(content_length)
200 Вызывает BOOST_ASSERT(body_.file_.is_open())
201 Записывает в ec значение {}
```

<a id="sym-1623219"></a>

## boost::beast::http::basic_file_body::reader::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 206 · function

```
std::size_t boost::beast::http::basic_file_body::reader::put(ConstBufferSequence const & buffers,error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

AST · строки 206–219

```
209 Объявляет — std::size_t nwritten = 0;
210 Перебор — for(auto buffer : beast::buffers_range_ref(buffers))
212   Обновляет nwritten операцией += с body_.file_.write( buffer.data(), buffer.size(), ec)
214   Если (ec)
215     Возвращает nwritten
217 Записывает в ec значение {}
218 Возвращает nwritten
```

<a id="sym-1623220"></a>

## boost::beast::http::basic_file_body::reader::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 222 · function

```
void boost::beast::http::basic_file_body::reader::finish(error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

AST · строки 222–225

```
224 Записывает в ec значение {}
```

<a id="sym-1623221"></a>

## boost::beast::http::basic_file_body::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 232 · function

```
std::uint64_t boost::beast::http::basic_file_body::size(value_type const & body)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

Возвращает результат body.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает body.size()
```

<a id="sym-1623222"></a>

## boost::beast::http::basic_file_body::value_type::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 244 · function

```
void boost::beast::http::basic_file_body::value_type::close()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

AST · строки 244–248

```
246 Объявляет — error_code ignored;
247 Вызывает file_.close(ignored)
```

<a id="sym-1623223"></a>

## boost::beast::http::basic_file_body::value_type::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 254 · function

```
void boost::beast::http::basic_file_body::value_type::open(char const * path,file_mode mode,error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

AST · строки 254–267

```
256 Вызывает file_.open(path, mode, ec)
257 Если (ec)
258   Завершает вызов без значения
259 Записывает в size_ значение file_.size(ec)
260 Если (ec)
262   Вызывает close()
263   Завершает вызов без значения
265 Записывает в first_ значение 0
266 Записывает в last_ значение size_
```

<a id="sym-1623224"></a>

## boost::beast::http::basic_file_body::value_type::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 273 · function

```
void boost::beast::http::basic_file_body::value_type::reset(file_win32 && file,error_code & ec)
```

AST · строки 273–299

```
275 Если (file_.is_open())
277   Объявляет — error_code ignored;
278   Вызывает file_.close(ignored)
280 Записывает в file_ значение std::move(file)
281 Если (file_.is_open())
283   Записывает в size_ значение file_.size(ec)
284   Если (ec)
286     Вызывает close()
287     Завершает вызов без значения
290   Записывает в first_ значение file_.pos(ec)
291   Если (ec)
293     Вызывает close()
294     Завершает вызов без значения
297   Записывает в last_ значение size_
```

<a id="sym-1623225"></a>

## boost::beast::http::basic_file_body::value_type::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 306 · function

```
void boost::beast::http::basic_file_body::value_type::seek(std::uint64_t offset,error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_FILE_BODY_WIN32_HPP
#if BOOST_BEAST_USE_WIN32_FILE
```

AST · строки 306–310

```
308 Записывает в first_ значение offset
309 Вызывает file_.seek(offset, ec)
```

<a id="sym-1623226"></a>

## boost::beast::http::detail::lowPart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 318 · function

```
boost::winapi::DWORD_ boost::beast::http::detail::lowPart(Unsigned n)
```

AST · строки 318–323

```
320 Возвращает static_cast< boost::winapi::DWORD_>( n & 0xffffffff)
```

<a id="sym-1623227"></a>

## boost::beast::http::detail::highPart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 327 · function

```
boost::winapi::DWORD_ boost::beast::http::detail::highPart(Unsigned n,std::true_type)
```

AST · строки 327–332

```
329 Возвращает static_cast< boost::winapi::DWORD_>( (n>>32)&0xffffffff)
```

<a id="sym-1623228"></a>

## boost::beast::http::detail::highPart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 336 · function

```
boost::winapi::DWORD_ boost::beast::http::detail::highPart(Unsigned,std::false_type)
```

AST · строки 336–339

```
338 Возвращает 0
```

<a id="sym-1623229"></a>

## boost::beast::http::detail::highPart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 343 · function

```
boost::winapi::DWORD_ boost::beast::http::detail::highPart(Unsigned n)
```

AST · строки 343–347

```
345 Возвращает highPart(n, std::integral_constant< bool, (sizeof(Unsigned)>4)>{})
```

<a id="sym-1623230"></a>

## boost::beast::http::detail::null_lambda::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 354 · function

```
void boost::beast::http::detail::null_lambda::operator ()(error_code &,ConstBufferSequence const &) const
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 354–358

```
357 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1623231"></a>

## boost::beast::http::detail::make_win32_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 369 · function

```
error_code boost::beast::http::detail::make_win32_error(boost::winapi::DWORD_ dwError)
```

AST · строки 369–387

```
374 Выбор ветви — switch(dwError)
376   Ветка boost::winapi::ERROR_NETNAME_DELETED_
377     Возвращает net::error::connection_reset
378   Ветка boost::winapi::ERROR_PORT_UNREACHABLE_
379     Возвращает net::error::connection_refused
380   Ветка boost::winapi::WSAEMSGSIZE_
381   Ветка boost::winapi::ERROR_MORE_DATA_
382     Возвращает {}
384 Возвращает error_code( static_cast<int>(dwError), system_category())
```

<a id="sym-1623232"></a>

## boost::beast::http::detail::make_win32_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 391 · function

```
error_code boost::beast::http::detail::make_win32_error(error_code ec)
```

AST · строки 391–400

```
394 Если (ec.category() != system_category())
396   Возвращает ec
397 Возвращает make_win32_error( static_cast<boost::winapi::DWORD_>( ec.value()))
```

<a id="sym-1623233"></a>

## boost::beast::http::detail::write_some_win32_op::write_some_win32_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 421 · function

```
boost::beast::http::detail::write_some_win32_op::write_some_win32_op(Handler_ && h,net::basic_stream_socket<Protocol,Executor> & s,serializer<isRequest,basic_file_body<file_win32>,Fields> & sr)
```

AST · строки 421–435

```
427 Инициализирует — : async_base< Handler, Executor>( std::forward<Handler_>(h), s.get_executor()) , sock_(s) , sr_(sr)
434 Вызывает (*this)()
```

<a id="sym-1623234"></a>

## boost::beast::http::detail::write_some_win32_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 438 · function

```
void boost::beast::http::detail::write_some_win32_op::operator ()()
```

AST · строки 438–485

```
440 Если (! sr_.is_header_done())
442   Записывает в header_ значение true
443   Вызывает sr_.split(true)
444   Возвращает detail::async_write_some_impl( sock_, sr_, std::move(*this))
447 Если (sr_.get().chunked())
449   Возвращает detail::async_write_some_impl( sock_, sr_, std::move(*this))
452 Объявляет — auto& w = sr_.writer_impl();
453 Объявляет — boost::winapi::DWORD_ const nNumberOfBytesToWrite = static_cast<boost::winapi::DWORD_>( (std::min<std::uint64_t>)( (std::min<std::uint64_t>)(w.body_.last_ - w.pos_, sr_.limit()), (std::numeric_limits<boost::winapi::INT_>::max)() - 1));
458 Объявляет — net::windows::overlapped_ptr overlapped{ sock_.get_executor(), std::move(*this)};
463 Объявляет — auto& ov = *overlapped.get();
464 Записывает в ov.Offset значение lowPart(w.pos_)
465 Записывает в ov.OffsetHigh значение highPart(w.pos_)
466 Объявляет — auto const bSuccess = ::TransmitFile( sock_.native_handle(), sr_.get().body().file_.native_handle(), nNumberOfBytesToWrite, 0, overlapped.get(), nullptr, 0);
474 Объявляет — auto const dwError = boost::winapi::GetLastError();
475 Если (! bSuccess && dwError != boost::winapi::ERROR_IO_PENDING_)
480   Вызывает overlapped.complete( make_win32_error(dwError), 0)
482   Завершает вызов без значения
484 Вызывает overlapped.release()
```

<a id="sym-1623235"></a>

## boost::beast::http::detail::write_some_win32_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 488 · function

```
void boost::beast::http::detail::write_some_win32_op::operator ()(error_code ec,std::size_t bytes_transferred=0)
```

AST · строки 488–509

```
492 Если (ec)
494   Вызывает BOOST_BEAST_ASSIGN_EC(ec, make_win32_error(ec))
496 Иначе
496   Если (! ec && ! header_)
498     Объявляет — auto& w = sr_.writer_impl();
499     Обновляет w.pos_ операцией += с bytes_transferred
500     Вызывает BOOST_ASSERT(w.pos_ <= w.body_.last_)
501     Если (w.pos_ >= w.body_.last_)
503       Вызывает sr_.next(ec, null_lambda{})
504       Вызывает BOOST_ASSERT(! ec)
505       Вызывает BOOST_ASSERT(sr_.is_done())
508 Вызывает this->complete_now(ec, bytes_transferred)
```

<a id="sym-1623236"></a>

## boost::beast::http::detail::run_write_some_win32_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 520 · function

```
executor_type boost::beast::http::detail::run_write_some_win32_op::get_executor() const
```

Возвращает результат stream->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает stream->get_executor()
```

<a id="sym-1623237"></a>

## boost::beast::http::detail::run_write_some_win32_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 527 · function

```
void boost::beast::http::detail::run_write_some_win32_op::operator ()(WriteHandler && h,serializer<isRequest,basic_file_body<file_win32>,Fields> * sr)
```

AST · строки 527–546

```
536 Операция — static_assert( beast::detail::is_invocable<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
541 Вызывает write_some_win32_op< Protocol, Executor, isRequest, Fields, typename std::decay<WriteHandler>::type>( std::forward<WriteHandler>(h), *stream, *sr)
```

<a id="sym-1623238"></a>

## boost::beast::http::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 559 · function

```
std::size_t boost::beast::http::write_some(net::basic_stream_socket<Protocol,Executor> & sock,serializer<isRequest,basic_file_body<file_win32>,Fields> & sr,error_code & ec)
```

AST · строки 559–619

```
566 Если (! sr.is_header_done())
568   Вызывает sr.split(true)
569   Объявляет — auto const bytes_transferred = detail::write_some_impl(sock, sr, ec);
571   Если (ec)
572     Возвращает bytes_transferred
573   Возвращает bytes_transferred
575 Если (sr.get().chunked())
577   Объявляет — auto const bytes_transferred = detail::write_some_impl(sock, sr, ec);
579   Если (ec)
580     Возвращает bytes_transferred
581   Возвращает bytes_transferred
583 Объявляет — auto& w = sr.writer_impl();
584 Вызывает w.body_.file_.seek(w.pos_, ec)
585 Если (ec)
586   Возвращает 0
587 Объявляет — boost::winapi::DWORD_ const nNumberOfBytesToWrite = static_cast<boost::winapi::DWORD_>( (std::min<std::uint64_t>)( (std::min<std::uint64_t>)(w.body_.last_ - w.pos_, sr.limit()), (std::numeric_limits<boost::winapi::INT_>::max)() - 1));
592 Объявляет — auto const bSuccess = ::TransmitFile( sock.native_handle(), w.body_.file_.native_handle(), nNumberOfBytesToWrite, 0, nullptr, nullptr, 0);
600 Если (! bSuccess)
602   Вызывает BOOST_BEAST_ASSIGN_EC(ec, detail::make_win32_error( boost::winapi::GetLastError()))
604   Возвращает 0
606 Обновляет w.pos_ операцией += с nNumberOfBytesToWrite
607 Вызывает BOOST_ASSERT(w.pos_ <= w.body_.last_)
608 Если (w.pos_ < w.body_.last_)
610   Записывает в ec значение {}
612 Иначе
614   Вызывает sr.next(ec, detail::null_lambda{})
615   Вызывает BOOST_ASSERT(! ec)
616   Вызывает BOOST_ASSERT(sr.is_done())
618 Возвращает nNumberOfBytesToWrite
```

<a id="sym-1623239"></a>

## boost::beast::http::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/file_body_win32.hpp, строка 628 · function

```
WriteHandler boost::beast::http::async_write_some(net::basic_stream_socket<Protocol,Executor> & sock,serializer<isRequest,basic_file_body<file_win32>,Fields> & sr,WriteHandler && handler)
```

AST · строки 628–641

```
635 Возвращает net::async_initiate< WriteHandler, void(error_code, std::size_t)>( detail::run_write_some_win32_op<Protocol, Executor>{&sock}, handler, &sr)
```

<a id="sym-1623240"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 25 · function

```
boost::beast::http::header::header(Arg1 && arg1,ArgN &&...argn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_MESSAGE_HPP
```

AST · строки 25–29

```
26 Инициализирует — : Fields(std::forward<Arg1>(arg1), std::forward<ArgN>(argn)...)
28 Пустое тело функции.
```

<a id="sym-1623241"></a>

## boost::beast::http::header::method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 34 · function

```
verb boost::beast::http::header::method() const
```

AST · строки 34–37

```
36 Возвращает method_
```

<a id="sym-1623242"></a>

## boost::beast::http::header::method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 42 · function

```
void boost::beast::http::header::method(verb v)
```

AST · строки 42–49

```
44 Если (v == verb::unknown)
45   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument{"unknown method"})
47 Записывает в method_ значение v
48 Вызывает this->set_method_impl({})
```

<a id="sym-1623243"></a>

## boost::beast::http::header::method_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 54 · function

```
string_view boost::beast::http::header::method_string() const
```

AST · строки 54–59

```
56 Если (method_ != verb::unknown)
57   Возвращает to_string(method_)
58 Возвращает this->get_method_impl()
```

<a id="sym-1623244"></a>

## boost::beast::http::header::method_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 64 · function

```
void boost::beast::http::header::method_string(string_view s)
```

AST · строки 64–71

```
66 Записывает в method_ значение string_to_verb(s)
67 Если (method_ != verb::unknown)
68   Вызывает this->set_method_impl({})
69 Иначе
70   Вызывает this->set_method_impl(s)
```

<a id="sym-1623245"></a>

## boost::beast::http::header::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 76 · function

```
string_view boost::beast::http::header::target() const
```

Возвращает результат this->get_target_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает this->get_target_impl()
```

<a id="sym-1623246"></a>

## boost::beast::http::header::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 84 · function

```
void boost::beast::http::header::target(string_view s)
```

Передаёт управление this->set_target_impl с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает this->set_target_impl(s)
```

<a id="sym-1623247"></a>

## boost::beast::http::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 91 · function

```
void boost::beast::http::swap(header<true,Fields> & h1,header<true,Fields> & h2)
```

AST · строки 91–101

```
95 Объявляет — using std::swap;
96 Вызывает swap( static_cast<Fields&>(h1), static_cast<Fields&>(h2))
99 Вызывает swap(h1.version_, h2.version_)
100 Вызывает swap(h1.method_, h2.method_)
```

<a id="sym-1623248"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 108 · function

```
boost::beast::http::header::header(Arg1 && arg1,ArgN &&...argn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_IMPL_MESSAGE_HPP
```

AST · строки 108–112

```
109 Инициализирует — : Fields(std::forward<Arg1>(arg1), std::forward<ArgN>(argn)...)
111 Пустое тело функции.
```

<a id="sym-1623249"></a>

## boost::beast::http::header::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 117 · function

```
status boost::beast::http::header::result() const
```

AST · строки 117–121

```
119 Возвращает int_to_status( static_cast<int>(result_))
```

<a id="sym-1623250"></a>

## boost::beast::http::header::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 126 · function

```
void boost::beast::http::header::result(status v)
```

Выполняет присваивание result_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в result_ значение v
```

<a id="sym-1623251"></a>

## boost::beast::http::header::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 134 · function

```
void boost::beast::http::header::result(unsigned v)
```

AST · строки 134–141

```
136 Если (v > 999)
137   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument{ "invalid status-code"})
140 Записывает в result_ значение static_cast<status>(v)
```

<a id="sym-1623252"></a>

## boost::beast::http::header::result_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 146 · function

```
unsigned boost::beast::http::header::result_int() const
```

AST · строки 146–149

```
148 Возвращает static_cast<unsigned>(result_)
```

<a id="sym-1623253"></a>

## boost::beast::http::header::reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 154 · function

```
string_view boost::beast::http::header::reason() const
```

AST · строки 154–160

```
156 Объявляет — auto const s = this->get_reason_impl();
157 Если (! s.empty())
158   Возвращает s
159 Возвращает obsolete_reason(result_)
```

<a id="sym-1623254"></a>

## boost::beast::http::header::reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 165 · function

```
void boost::beast::http::header::reason(string_view s)
```

Передаёт управление this->set_reason_impl с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает this->set_reason_impl(s)
```

<a id="sym-1623255"></a>

## boost::beast::http::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 172 · function

```
void boost::beast::http::swap(header<false,Fields> & h1,header<false,Fields> & h2)
```

AST · строки 172–182

```
176 Объявляет — using std::swap;
177 Вызывает swap( static_cast<Fields&>(h1), static_cast<Fields&>(h2))
180 Вызывает swap(h1.version_, h2.version_)
181 Вызывает swap(h1.result_, h2.result_)
```

<a id="sym-1623256"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 189 · function

```
boost::beast::http::message::message(header_type && h,BodyArgs &&...body_args)
```

AST · строки 189–195

```
190 Инициализирует — : header_type(std::move(h)) , boost::empty_value< typename Body::value_type>(boost::empty_init_t(), std::forward<BodyArgs>(body_args)...)
194 Пустое тело функции.
```

<a id="sym-1623257"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 200 · function

```
boost::beast::http::message::message(header_type const & h,BodyArgs &&...body_args)
```

AST · строки 200–206

```
201 Инициализирует — : header_type(h) , boost::empty_value< typename Body::value_type>(boost::empty_init_t(), std::forward<BodyArgs>(body_args)...)
205 Пустое тело функции.
```

<a id="sym-1623258"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 211 · function

```
boost::beast::http::message::message(verb method,string_view target,Version version)
```

AST · строки 211–214

```
212 Инициализирует — : header_type(method, target, version)
213 Пустое тело функции.
```

<a id="sym-1623259"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 219 · function

```
boost::beast::http::message::message(verb method,string_view target,Version version,BodyArg && body_arg)
```

AST · строки 219–226

```
221 Инициализирует — : header_type(method, target, version) , boost::empty_value< typename Body::value_type>(boost::empty_init_t(), std::forward<BodyArg>(body_arg))
225 Пустое тело функции.
```

<a id="sym-1623260"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 231 · function

```
boost::beast::http::message::message(verb method,string_view target,Version version,BodyArg && body_arg,FieldsArg && fields_arg)
```

AST · строки 231–241

```
235 Инициализирует — : header_type(method, target, version, std::forward<FieldsArg>(fields_arg)) , boost::empty_value< typename Body::value_type>(boost::empty_init_t(), std::forward<BodyArg>(body_arg))
240 Пустое тело функции.
```

<a id="sym-1623261"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 246 · function

```
boost::beast::http::message::message(status result,Version version)
```

AST · строки 246–249

```
247 Инициализирует — : header_type(result, version)
248 Пустое тело функции.
```

<a id="sym-1623262"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 254 · function

```
boost::beast::http::message::message(status result,Version version,BodyArg && body_arg)
```

AST · строки 254–261

```
256 Инициализирует — : header_type(result, version) , boost::empty_value< typename Body::value_type>(boost::empty_init_t(), std::forward<BodyArg>(body_arg))
260 Пустое тело функции.
```

<a id="sym-1623263"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 266 · function

```
boost::beast::http::message::message(status result,Version version,BodyArg && body_arg,FieldsArg && fields_arg)
```

AST · строки 266–274

```
268 Инициализирует — : header_type(result, version, std::forward<FieldsArg>(fields_arg)) , boost::empty_value< typename Body::value_type>(boost::empty_init_t(), std::forward<BodyArg>(body_arg))
273 Пустое тело функции.
```

<a id="sym-1623264"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 278 · function

```
boost::beast::http::message::message(std::piecewise_construct_t)
```

AST · строки 278–280

```
279 Пустое тело функции.
```

<a id="sym-1623265"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 285 · function

```
boost::beast::http::message::message(std::piecewise_construct_t,std::tuple<BodyArgs...> body_args)
```

AST · строки 285–292

```
287 Инициализирует — : message(std::piecewise_construct, body_args, mp11::make_index_sequence< sizeof...(BodyArgs)>{})
291 Пустое тело функции.
```

<a id="sym-1623266"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 297 · function

```
boost::beast::http::message::message(std::piecewise_construct_t,std::tuple<BodyArgs...> body_args,std::tuple<FieldsArgs...> fields_args)
```

AST · строки 297–308

```
300 Инициализирует — : message(std::piecewise_construct, body_args, fields_args, mp11::make_index_sequence< sizeof...(BodyArgs)>{}, mp11::make_index_sequence< sizeof...(FieldsArgs)>{})
307 Пустое тело функции.
```

<a id="sym-1623267"></a>

## boost::beast::http::message::chunked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 313 · function

```
void boost::beast::http::message::chunked(bool value)
```

AST · строки 313–317

```
315 Вызывает this->set_chunked_impl(value)
316 Вызывает this->set_content_length_impl(boost::none)
```

<a id="sym-1623268"></a>

## boost::beast::http::message::content_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 322 · function

```
void boost::beast::http::message::content_length(boost::optional<std::uint64_t> const & value)
```

AST · строки 322–327

```
325 Вызывает this->set_content_length_impl(value)
326 Вызывает this->set_chunked_impl(false)
```

<a id="sym-1623269"></a>

## boost::beast::http::message::payload_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 332 · function

```
boost::optional<std::uint64_t> boost::beast::http::message::payload_size() const
```

Возвращает результат payload_size с аргументами detail::is_body_sized<Body>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает payload_size(detail::is_body_sized<Body>{})
```

<a id="sym-1623270"></a>

## boost::beast::http::message::need_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 340 · function

```
bool boost::beast::http::message::need_eof(std::false_type) const
```

AST · строки 340–351

```
343 Если ( this->result() == status::no_content || this->result() == status::not_modified || to_status_class(this->result()) == status_class::informational || has_content_length() || chunked())
349   Возвращает ! keep_alive()
350 Возвращает true
```

<a id="sym-1623271"></a>

## boost::beast::http::message::prepare_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 356 · function

```
void boost::beast::http::message::prepare_payload(std::true_type)
```

AST · строки 356–384

```
358 Объявляет — auto const n = payload_size();
359 Если (this->method() == verb::trace && (! n || *n > 0))
360   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "invalid request body"})
362 Если (n)
364   Если (*n > 0 || this->method() == verb::options || this->method() == verb::put || this->method() == verb::post)
369     Вызывает this->content_length(n)
371   Иначе
373     Вызывает this->chunked(false)
376 Иначе
376   Если (this->version() == 11)
378     Вызывает this->chunked(true)
380   Иначе
382     Вызывает this->chunked(false)
```

<a id="sym-1623272"></a>

## boost::beast::http::message::prepare_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 389 · function

```
void boost::beast::http::message::prepare_payload(std::false_type)
```

AST · строки 389–407

```
391 Объявляет — auto const n = payload_size();
392 Если ( (! n || *n > 0) && ( (status_class(this->result()) == status_class::informational || this->result() == status::no_content || this->result() == status::not_modified)))
398   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "invalid response body"})
401 Если (n)
402   Вызывает this->content_length(n)
403 Иначе
403   Если (this->version() == 11)
404     Вызывает this->chunked(true)
405   Иначе
406     Вызывает this->chunked(false)
```

<a id="sym-1623273"></a>

## boost::beast::http::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message.hpp, строка 413 · function

```
void boost::beast::http::swap(message<isRequest,Body,Fields> & m1,message<isRequest,Body,Fields> & m2)
```

AST · строки 413–422

```
417 Объявляет — using std::swap;
418 Вызывает swap( static_cast<header<isRequest, Fields>&>(m1), static_cast<header<isRequest, Fields>&>(m2))
421 Вызывает swap(m1.body(), m2.body())
```

<a id="sym-1623274"></a>

## boost::beast::http::message_generator::message_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message_generator.hpp, строка 22 · function

```
boost::beast::http::message_generator::message_generator(http::message<isRequest,Body,Fields> && m)
```

AST · строки 22–28

```
24 Инициализирует — : impl_(boost::make_unique< generator_impl<isRequest, Body, Fields>>( std::move(m)))
27 Пустое тело функции.
```

<a id="sym-1623275"></a>

## boost::beast::http::message_generator::generator_impl::generator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message_generator.hpp, строка 34 · function

```
boost::beast::http::message_generator::generator_impl::generator_impl(http::message<isRequest,Body,Fields> && m)
```

AST · строки 34–39

```
36 Инициализирует — : m_(std::move(m)) , sr_(m_)
38 Пустое тело функции.
```

<a id="sym-1623276"></a>

## boost::beast::http::message_generator::generator_impl::is_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message_generator.hpp, строка 42 · function

```
bool boost::beast::http::message_generator::generator_impl::is_done()
```

Возвращает результат sr_.is_done без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает sr_.is_done()
```

<a id="sym-1623277"></a>

## boost::beast::http::message_generator::generator_impl::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message_generator.hpp, строка 48 · function

```
const_buffers_type boost::beast::http::message_generator::generator_impl::prepare(error_code & ec)
```

AST · строки 48–52

```
50 Вызывает sr_.next(ec, visit{*this})
51 Возвращает current_
```

<a id="sym-1623278"></a>

## boost::beast::http::message_generator::generator_impl::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message_generator.hpp, строка 55 · function

```
void boost::beast::http::message_generator::generator_impl::consume(std::size_t n)
```

AST · строки 55–58

```
57 Вызывает sr_.consume((std::min)(n, beast::buffer_bytes(current_)))
```

<a id="sym-1623279"></a>

## boost::beast::http::message_generator::generator_impl::keep_alive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message_generator.hpp, строка 61 · function

```
bool boost::beast::http::message_generator::generator_impl::keep_alive() const
```

Возвращает результат m_.keep_alive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает m_.keep_alive()
```

<a id="sym-1623280"></a>

## boost::beast::http::message_generator::generator_impl::visit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/message_generator.hpp, строка 81 · function

```
void boost::beast::http::message_generator::generator_impl::visit::operator ()(error_code &,ConstBufferSequence const & buffers)
```

AST · строки 81–95

```
83 Объявляет — auto& s = self_.bs_;
84 Объявляет — auto& cur = self_.current_;
86 Объявляет — auto it = net::buffer_sequence_begin(buffers);
88 Объявляет — std::size_t n = std::distance(it, net::buffer_sequence_end(buffers));
91 Записывает в n значение (std::min)(s.size(), n)
93 Записывает в cur значение { s.data(), n }
94 Вызывает std::copy_n(it, n, cur.begin())
```

<a id="sym-1623281"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/parser.hpp, строка 22 · function

```
boost::beast::http::parser::parser()
```

AST · строки 22–25

```
23 Инициализирует — : rd_(m_.base(), m_.body())
24 Пустое тело функции.
```

<a id="sym-1623282"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/parser.hpp, строка 30 · function

```
boost::beast::http::parser::parser(Arg1 && arg1,ArgN &&...argn)
```

AST · строки 30–37

```
31 Инициализирует — : m_( std::forward<Arg1>(arg1), std::forward<ArgN>(argn)...) , rd_(m_.base(), m_.body())
36 Вызывает m_.clear()
```

<a id="sym-1623283"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/parser.hpp, строка 42 · function

```
boost::beast::http::parser::parser(parser<isRequest,OtherBody,Allocator> && other,Args &&...args)
```

AST · строки 42–52

```
45 Инициализирует — : basic_parser<isRequest>(std::move(other)) , m_(other.release(), std::forward<Args>(args)...) , rd_(m_.base(), m_.body())
49 Если (other.rd_inited_)
50   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "moved-from parser has a body"})
```

<a id="sym-1623284"></a>

## boost::beast::http::detail::parser_is_done::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 37 · function

```
bool boost::beast::http::detail::parser_is_done::operator ()(basic_parser<isRequest> const & p) const
```

Возвращает результат p.is_done без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает p.is_done()
```

<a id="sym-1623285"></a>

## boost::beast::http::detail::parser_is_header_done::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 47 · function

```
bool boost::beast::http::detail::parser_is_header_done::operator ()(basic_parser<isRequest> const & p) const
```

Возвращает результат p.is_header_done без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает p.is_header_done()
```

<a id="sym-1623286"></a>

## boost::beast::http::detail::read_msg_op::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 76 · function

```
boost::beast::http::detail::read_msg_op::data::data(Stream & s_,message_type & m_)
```

AST · строки 76–83

```
79 Инициализирует — : s(s_) , m(m_) , p(std::move(m))
82 Пустое тело функции.
```

<a id="sym-1623287"></a>

## boost::beast::http::detail::read_msg_op::read_msg_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 90 · function

```
boost::beast::http::detail::read_msg_op::read_msg_op(Handler_ && h,Stream & s,DynamicBuffer & b,message_type & m)
```

AST · строки 90–106

```
95 Инициализирует — : stable_async_base< Handler, beast::executor_type<Stream>>( std::forward<Handler_>(h), s.get_executor()) , d_(beast::allocate_stable<data>( *this, s, m))
101 Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "http::async_read(msg)"))
105 Вызывает http::async_read(d_.s, b, d_.p, std::move(*this))
```

<a id="sym-1623288"></a>

## boost::beast::http::detail::read_msg_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 109 · function

```
void boost::beast::http::detail::read_msg_op::operator ()(error_code ec,std::size_t bytes_transferred)
```

AST · строки 109–116

```
113 Если (! ec)
114   Записывает в d_.m значение d_.p.release()
115 Вызывает this->complete_now(ec, bytes_transferred)
```

<a id="sym-1623289"></a>

## boost::beast::http::detail::run_read_msg_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 127 · function

```
executor_type boost::beast::http::detail::run_read_msg_op::get_executor() const
```

Возвращает результат stream->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает stream->get_executor()
```

<a id="sym-1623290"></a>

## boost::beast::http::detail::run_read_msg_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 137 · function

```
void boost::beast::http::detail::run_read_msg_op::operator ()(ReadHandler && h,DynamicBuffer * b,message<isRequest,Body,basic_fields<Allocator>> * m)
```

AST · строки 137–158

```
147 Операция — static_assert( beast::detail::is_invocable<ReadHandler, void(error_code, std::size_t)>::value, "ReadHandler type requirements not met");
152 Вызывает read_msg_op< AsyncReadStream, DynamicBuffer, isRequest, Body, Allocator, typename std::decay<ReadHandler>::type>( std::forward<ReadHandler>(h), *stream, *b, *m)
```

<a id="sym-1623291"></a>

## boost::beast::http::detail::read_some_op::read_some_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 171 · function

```
boost::beast::http::detail::read_some_op::read_some_op(AsyncReadStream & s,DynamicBuffer & b,basic_parser<isRequest> & p)
```

AST · строки 171–181

```
175 Инициализирует — : s_(s) , b_(b) , p_(p) , bytes_transferred_(0) , cont_(false)
180 Пустое тело функции.
```

<a id="sym-1623292"></a>

## boost::beast::http::detail::read_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 184 · function

```
void boost::beast::http::detail::read_some_op::operator ()(Self & self,error_code ec={},std::size_t bytes_transferred=0)
```

AST с фрагментами · строки 184–267

```
189 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
248 Операция — upcall: if(! cont_) { BOOST_ASIO_CORO_YIELD { BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "http::async_read_some")); const auto ex = asio::get_associated_immediate_executor( self, s_.get_executor()); net::dispatch(ex, net::append(std::move(self), ec)); }
```

<a id="sym-1623293"></a>

## boost::beast::http::detail::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 280 · function

```
boost::beast::http::detail::read_op::read_op(Stream & s,DynamicBuffer & b,basic_parser<isRequest> & p)
```

AST · строки 280–286

```
281 Инициализирует — : s_(s) , b_(b) , p_(p) , bytes_transferred_(0)
285 Пустое тело функции.
```

<a id="sym-1623294"></a>

## boost::beast::http::detail::read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 289 · function

```
void boost::beast::http::detail::read_op::operator ()(Self & self,error_code ec={},std::size_t bytes_transferred=0)
```

AST с фрагментами · строки 289–327

```
291 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
308 Операция — else { do { BOOST_ASIO_CORO_YIELD { BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "http::async_read")); async_read_some( s_, b_, p_, std::move(self)); } bytes_transferred_ += bytes_transferred; } while (!ec && !Condition{}(p_))
```

<a id="sym-1623295"></a>

## boost::beast::http::detail::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 336 · function

```
std::size_t boost::beast::http::detail::read_some(SyncReadStream & s,DynamicBuffer & b,basic_parser<isRequest> & p,error_code & ec)
```

AST · строки 336–391

```
338 Объявляет — std::size_t total = 0;
339 Вызывает ec.clear()
340 Если (b.size() == 0)
341   Переходит к метке — goto do_read;
342 Цикл — for(;;)
346   Объявляет — auto const used = p.put(b.data(), ec);
347   Обновляет total операцией += с used
348   Вызывает b.consume(used)
350   Если (ec != http::error::need_more)
351     Выходит из ближайшего цикла или switch — break;
353   Операция — do_read: // VFALCO This was read_size_or_throw auto const size = read_size(b, 65536);
356   Если (size == 0)
358     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::buffer_overflow)
359     Возвращает total
361   Объявляет — auto const mb = beast::detail::dynamic_buffer_prepare( b, size, ec, error::buffer_overflow);
364   Если (ec)
365     Возвращает total
366   Объявляет — std::size_t bytes_transferred = s.read_some(*mb, ec);
369   Вызывает b.commit(bytes_transferred)
370   Если (ec == net::error::eof)
372     Вызывает BOOST_ASSERT(bytes_transferred == 0)
373     Если (p.got_some())
376       Вызывает ec.assign(0, ec.category())
377       Вызывает p.put_eof(ec)
378       Если (ec)
379         Возвращает total
380       Вызывает BOOST_ASSERT(p.is_done())
381       Возвращает total
383     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::end_of_stream)
384     Выходит из ближайшего цикла или switch — break;
386   Если (ec)
387     Выходит из ближайшего цикла или switch — break;
390 Возвращает total
```

<a id="sym-1623296"></a>

## boost::beast::http::detail::sync_read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 394 · function

```
std::size_t boost::beast::http::detail::sync_read_op(Stream & s,DynamicBuffer & b,basic_parser<isRequest> & p,error_code & ec)
```

AST · строки 394–409

```
396 Объявляет — std::size_t total = 0;
397 Вызывает ec.clear()
399 Если (!Condition{}(p))
401   Тело цикла — do
403     Обновляет total операцией += с detail::read_some(s, b, p, ec)
401   Условие продолжения — (!ec && !Condition{}(p))
408 Возвращает total
```

<a id="sym-1623297"></a>

## boost::beast::http::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 420 · function

```
std::size_t boost::beast::http::read_some(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser)
```

AST · строки 420–437

```
425 Операция — static_assert( is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
428 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
431 Объявляет — error_code ec;
432 Объявляет — auto const bytes_transferred = http::read_some(stream, buffer, parser, ec);
434 Если (ec)
435   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
436 Возвращает bytes_transferred
```

<a id="sym-1623298"></a>

## boost::beast::http::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 444 · function

```
std::size_t boost::beast::http::read_some(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,error_code & ec)
```

AST · строки 444–457

```
450 Операция — static_assert( is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
453 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
456 Возвращает detail::read_some(stream, buffer, parser, ec)
```

<a id="sym-1623299"></a>

## boost::beast::http::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 465 · function

```
ReadHandler boost::beast::http::async_read_some(AsyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,ReadHandler && handler)
```

AST · строки 465–480

```
471 Возвращает net::async_compose<ReadHandler, void(beast::error_code, std::size_t)>( detail::read_some_op<AsyncReadStream, DynamicBuffer, isRequest> { stream, buffer, parser }, handler, stream)
```

<a id="sym-1623300"></a>

## boost::beast::http::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 489 · function

```
std::size_t boost::beast::http::read_header(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser)
```

AST · строки 489–506

```
494 Операция — static_assert( is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
497 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
500 Объявляет — error_code ec;
501 Объявляет — auto const bytes_transferred = http::read_header(stream, buffer, parser, ec);
503 Если (ec)
504   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
505 Возвращает bytes_transferred
```

<a id="sym-1623301"></a>

## boost::beast::http::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 513 · function

```
std::size_t boost::beast::http::read_header(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,error_code & ec)
```

AST · строки 513–529

```
519 Операция — static_assert( is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
522 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
525 Вызывает parser.eager(false)
526 Возвращает detail::sync_read_op< detail::parser_is_header_done>( stream, buffer, parser, ec)
```

<a id="sym-1623302"></a>

## boost::beast::http::async_read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 537 · function

```
ReadHandler boost::beast::http::async_read_header(AsyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,ReadHandler && handler)
```

AST · строки 537–554

```
543 Вызывает parser.eager(false)
544 Возвращает net::async_compose< ReadHandler, void(error_code, std::size_t)>( detail::read_op< AsyncReadStream, DynamicBuffer, isRequest, detail::parser_is_header_done>( stream, buffer, parser), handler, stream)
```

<a id="sym-1623303"></a>

## boost::beast::http::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 563 · function

```
std::size_t boost::beast::http::read(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser)
```

AST · строки 563–580

```
568 Операция — static_assert( is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
571 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
574 Объявляет — error_code ec;
575 Объявляет — auto const bytes_transferred = http::read(stream, buffer, parser, ec);
577 Если (ec)
578   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
579 Возвращает bytes_transferred
```

<a id="sym-1623304"></a>

## boost::beast::http::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 587 · function

```
std::size_t boost::beast::http::read(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,error_code & ec)
```

AST · строки 587–603

```
593 Операция — static_assert( is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
596 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
599 Вызывает parser.eager(true)
600 Возвращает detail::sync_read_op< detail::parser_is_done>( stream, buffer, parser, ec)
```

<a id="sym-1623305"></a>

## boost::beast::http::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 611 · function

```
ReadHandler boost::beast::http::async_read(AsyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,ReadHandler && handler)
```

AST · строки 611–634

```
617 Операция — static_assert( is_async_read_stream<AsyncReadStream>::value, "AsyncReadStream type requirements not met");
620 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
623 Вызывает parser.eager(true)
624 Возвращает net::async_compose< ReadHandler, void(error_code, std::size_t)>( detail::read_op< AsyncReadStream, DynamicBuffer, isRequest, detail::parser_is_done>( stream, buffer, parser), handler, stream)
```

<a id="sym-1623306"></a>

## boost::beast::http::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 643 · function

```
std::size_t boost::beast::http::read(SyncReadStream & stream,DynamicBuffer & buffer,message<isRequest,Body,basic_fields<Allocator>> & msg)
```

AST · строки 643–664

```
648 Операция — static_assert( is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
651 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
654 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
656 Операция — static_assert(is_body_reader<Body>::value, "BodyReader type requirements not met");
658 Объявляет — error_code ec;
659 Объявляет — auto const bytes_transferred = http::read(stream, buffer, msg, ec);
661 Если (ec)
662   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
663 Возвращает bytes_transferred
```

<a id="sym-1623307"></a>

## boost::beast::http::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 671 · function

```
std::size_t boost::beast::http::read(SyncReadStream & stream,DynamicBuffer & buffer,message<isRequest,Body,basic_fields<Allocator>> & msg,error_code & ec)
```

AST · строки 671–695

```
677 Операция — static_assert( is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
680 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
683 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
685 Операция — static_assert(is_body_reader<Body>::value, "BodyReader type requirements not met");
687 Объявляет — parser<isRequest, Body, Allocator> p(std::move(msg));
688 Вызывает p.eager(true)
689 Объявляет — auto const bytes_transferred = http::read(stream, buffer, p, ec);
691 Если (ec)
692   Возвращает bytes_transferred
693 Записывает в msg значение p.release()
694 Возвращает bytes_transferred
```

<a id="sym-1623308"></a>

## boost::beast::http::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/read.hpp, строка 703 · function

```
ReadHandler boost::beast::http::async_read(AsyncReadStream & stream,DynamicBuffer & buffer,message<isRequest,Body,basic_fields<Allocator>> & msg,ReadHandler && handler)
```

AST · строки 703–724

```
709 Операция — static_assert( is_async_read_stream<AsyncReadStream>::value, "AsyncReadStream type requirements not met");
712 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
715 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
717 Операция — static_assert(is_body_reader<Body>::value, "BodyReader type requirements not met");
719 Возвращает net::async_initiate< ReadHandler, void(error_code, std::size_t)>( detail::run_read_msg_op<AsyncReadStream>{&stream}, handler, &buffer, &msg)
```

<a id="sym-1623309"></a>

## boost::beast::http::param_list::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 34 · prototype

```
boost::beast::http::param_list::const_iterator::const_iterator()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623310"></a>

## boost::beast::http::param_list::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 37 · function

```
bool boost::beast::http::param_list::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 37–43

```
39 Возвращает other.pi_.it == pi_.it && other.pi_.last == pi_.last && other.pi_.first == pi_.first
```

<a id="sym-1623311"></a>

## boost::beast::http::param_list::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 46 · function

```
bool boost::beast::http::param_list::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 46–49

```
48 Возвращает !(*this == other)
```

<a id="sym-1623312"></a>

## boost::beast::http::param_list::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 52 · function

```
reference boost::beast::http::param_list::const_iterator::operator *() const
```

AST · строки 52–55

```
54 Возвращает pi_.v
```

<a id="sym-1623313"></a>

## boost::beast::http::param_list::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 58 · function

```
pointer boost::beast::http::param_list::const_iterator::operator ->() const
```

AST · строки 58–61

```
60 Возвращает &*(*this)
```

<a id="sym-1623314"></a>

## boost::beast::http::param_list::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 64 · function

```
const_iterator & boost::beast::http::param_list::const_iterator::operator ++()
```

AST · строки 64–68

```
66 Вызывает increment()
67 Возвращает *this
```

<a id="sym-1623315"></a>

## boost::beast::http::param_list::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 71 · function

```
const_iterator boost::beast::http::param_list::const_iterator::operator ++(int)
```

AST · строки 71–76

```
73 Объявляет — auto temp = *this;
74 Операция — ++(*this)
75 Возвращает temp
```

<a id="sym-1623316"></a>

## boost::beast::http::param_list::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 81 · function

```
boost::beast::http::param_list::const_iterator::const_iterator(iter_type first,iter_type last)
```

AST · строки 81–87

```
83 Записывает в pi_.it значение first
84 Записывает в pi_.first значение first
85 Записывает в pi_.last значение last
86 Вызывает increment()
```

<a id="sym-1623317"></a>

## boost::beast::http::param_list::const_iterator::unquote

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 92 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::param_list::const_iterator::unquote(string_view sr,std::string & s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-1624.md#sym-1623351)

<a id="sym-1623318"></a>

## boost::beast::http::param_list::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 96 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::param_list::const_iterator::increment()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-1624.md#sym-1623314) · [строка 86](symbols-1624.md#sym-1623316)

<a id="sym-1623319"></a>

## boost::beast::http::param_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 102 · function

```
const_iterator boost::beast::http::param_list::begin() const
```

AST · строки 102–106

```
105 Возвращает const_iterator{s_.begin(), s_.end()}
```

<a id="sym-1623320"></a>

## boost::beast::http::param_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 111 · function

```
const_iterator boost::beast::http::param_list::end() const
```

AST · строки 111–115

```
114 Возвращает const_iterator{s_.end(), s_.end()}
```

<a id="sym-1623321"></a>

## boost::beast::http::param_list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 120 · function

```
const_iterator boost::beast::http::param_list::cbegin() const
```

AST · строки 120–124

```
123 Возвращает const_iterator{s_.begin(), s_.end()}
```

<a id="sym-1623322"></a>

## boost::beast::http::param_list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 129 · function

```
const_iterator boost::beast::http::param_list::cend() const
```

AST · строки 129–133

```
132 Возвращает const_iterator{s_.end(), s_.end()}
```

<a id="sym-1623323"></a>

## boost::beast::http::ext_list::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 151 · prototype

```
boost::beast::http::ext_list::const_iterator::const_iterator()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623324"></a>

## boost::beast::http::ext_list::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 154 · function

```
bool boost::beast::http::ext_list::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 154–160

```
156 Возвращает other.it_ == it_ && other.first_ == first_ && other.last_ == last_
```

<a id="sym-1623325"></a>

## boost::beast::http::ext_list::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 163 · function

```
bool boost::beast::http::ext_list::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 163–166

```
165 Возвращает !(*this == other)
```

<a id="sym-1623326"></a>

## boost::beast::http::ext_list::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 169 · function

```
reference boost::beast::http::ext_list::const_iterator::operator *() const
```

AST · строки 169–172

```
171 Возвращает v_
```

<a id="sym-1623327"></a>

## boost::beast::http::ext_list::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 175 · function

```
pointer boost::beast::http::ext_list::const_iterator::operator ->() const
```

AST · строки 175–178

```
177 Возвращает &*(*this)
```

<a id="sym-1623328"></a>

## boost::beast::http::ext_list::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 181 · function

```
const_iterator & boost::beast::http::ext_list::const_iterator::operator ++()
```

AST · строки 181–185

```
183 Вызывает increment()
184 Возвращает *this
```

<a id="sym-1623329"></a>

## boost::beast::http::ext_list::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 188 · function

```
const_iterator boost::beast::http::ext_list::const_iterator::operator ++(int)
```

AST · строки 188–193

```
190 Объявляет — auto temp = *this;
191 Операция — ++(*this)
192 Возвращает temp
```

<a id="sym-1623330"></a>

## boost::beast::http::ext_list::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 198 · function

```
boost::beast::http::ext_list::const_iterator::const_iterator(iter_type begin,iter_type end)
```

AST · строки 198–204

```
200 Записывает в it_ значение begin
201 Записывает в first_ значение begin
202 Записывает в last_ значение end
203 Вызывает increment()
```

<a id="sym-1623331"></a>

## boost::beast::http::ext_list::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 208 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::ext_list::const_iterator::increment()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183](symbols-1624.md#sym-1623328) · [строка 203](symbols-1624.md#sym-1623330)

<a id="sym-1623332"></a>

## boost::beast::http::ext_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 214 · function

```
const_iterator boost::beast::http::ext_list::begin() const
```

AST · строки 214–218

```
217 Возвращает const_iterator{s_.begin(), s_.end()}
```

<a id="sym-1623333"></a>

## boost::beast::http::ext_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 223 · function

```
const_iterator boost::beast::http::ext_list::end() const
```

AST · строки 223–227

```
226 Возвращает const_iterator{s_.end(), s_.end()}
```

<a id="sym-1623334"></a>

## boost::beast::http::ext_list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 232 · function

```
const_iterator boost::beast::http::ext_list::cbegin() const
```

AST · строки 232–236

```
235 Возвращает const_iterator{s_.begin(), s_.end()}
```

<a id="sym-1623335"></a>

## boost::beast::http::ext_list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 241 · function

```
const_iterator boost::beast::http::ext_list::cend() const
```

AST · строки 241–245

```
244 Возвращает const_iterator{s_.end(), s_.end()}
```

<a id="sym-1623336"></a>

## boost::beast::http::token_list::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 264 · prototype

```
boost::beast::http::token_list::const_iterator::const_iterator()
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623337"></a>

## boost::beast::http::token_list::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 267 · function

```
bool boost::beast::http::token_list::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 267–273

```
269 Возвращает other.it_ == it_ && other.first_ == first_ && other.last_ == last_
```

<a id="sym-1623338"></a>

## boost::beast::http::token_list::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 276 · function

```
bool boost::beast::http::token_list::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 276–279

```
278 Возвращает !(*this == other)
```

<a id="sym-1623339"></a>

## boost::beast::http::token_list::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 282 · function

```
reference boost::beast::http::token_list::const_iterator::operator *() const
```

AST · строки 282–285

```
284 Возвращает v_
```

<a id="sym-1623340"></a>

## boost::beast::http::token_list::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 288 · function

```
pointer boost::beast::http::token_list::const_iterator::operator ->() const
```

AST · строки 288–291

```
290 Возвращает &*(*this)
```

<a id="sym-1623341"></a>

## boost::beast::http::token_list::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 294 · function

```
const_iterator & boost::beast::http::token_list::const_iterator::operator ++()
```

AST · строки 294–298

```
296 Вызывает increment()
297 Возвращает *this
```

<a id="sym-1623342"></a>

## boost::beast::http::token_list::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 301 · function

```
const_iterator boost::beast::http::token_list::const_iterator::operator ++(int)
```

AST · строки 301–306

```
303 Объявляет — auto temp = *this;
304 Операция — ++(*this)
305 Возвращает temp
```

<a id="sym-1623343"></a>

## boost::beast::http::token_list::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 311 · function

```
boost::beast::http::token_list::const_iterator::const_iterator(iter_type begin,iter_type end)
```

AST · строки 311–317

```
313 Записывает в it_ значение begin
314 Записывает в first_ значение begin
315 Записывает в last_ значение end
316 Вызывает increment()
```

<a id="sym-1623344"></a>

## boost::beast::http::token_list::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 321 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::token_list::const_iterator::increment()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 296](symbols-1624.md#sym-1623341) · [строка 316](symbols-1624.md#sym-1623343)

<a id="sym-1623345"></a>

## boost::beast::http::token_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 327 · function

```
const_iterator boost::beast::http::token_list::begin() const
```

AST · строки 327–331

```
330 Возвращает const_iterator{s_.begin(), s_.end()}
```

<a id="sym-1623346"></a>

## boost::beast::http::token_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 336 · function

```
const_iterator boost::beast::http::token_list::end() const
```

AST · строки 336–340

```
339 Возвращает const_iterator{s_.end(), s_.end()}
```

<a id="sym-1623347"></a>

## boost::beast::http::token_list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 345 · function

```
const_iterator boost::beast::http::token_list::cbegin() const
```

AST · строки 345–349

```
348 Возвращает const_iterator{s_.begin(), s_.end()}
```

<a id="sym-1623348"></a>

## boost::beast::http::token_list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 354 · function

```
const_iterator boost::beast::http::token_list::cend() const
```

AST · строки 354–358

```
357 Возвращает const_iterator{s_.end(), s_.end()}
```

<a id="sym-1623349"></a>

## boost::beast::http::validate_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.hpp, строка 362 · function

```
bool boost::beast::http::validate_list(detail::basic_parsed_list<Policy> const & list)
```

AST · строки 362–378

```
365 Объявляет — auto const last = list.end();
366 Объявляет — auto it = list.begin();
367 Если (it.error())
368   Возвращает false
369 Цикл с условием — while(it != last)
371   Операция — ++it
372   Если (it.error())
373     Возвращает false
374   Если (it == last)
375     Выходит из ближайшего цикла или switch — break;
377 Возвращает true
```

<a id="sym-1623350"></a>

## boost::beast::http::param_list::const_iterator::unquote

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 22 · function

```
void boost::beast::http::param_list::const_iterator::unquote(string_view sr,std::string & s)
```

AST · строки 22–35

```
24 Вызывает s.clear()
25 Вызывает s.reserve(sr.size())
26 Объявляет — auto it = sr.begin() + 1;
27 Объявляет — auto end = sr.end() - 1;
28 Цикл с условием — while(it != end)
30   Если (*it == '\\')
31     Операция — ++it
32   Вызывает s.push_back(*it)
33   Операция — ++it
```

<a id="sym-1623351"></a>

## boost::beast::http::param_list::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 39 · function

```
void boost::beast::http::param_list::const_iterator::increment()
```

AST · строки 39–55

```
41 Вызывает s_.clear()
42 Вызывает pi_.increment()
43 Если (pi_.empty())
45   Записывает в pi_.it значение pi_.last
46   Записывает в pi_.first значение pi_.last
48 Иначе
48   Если (! pi_.v.second.empty() && pi_.v.second.front() == '"')
51     Вызывает unquote(pi_.v.second, s_)
52     Записывает в pi_.v.second значение string_view{ s_.data(), s_.size()}
```

<a id="sym-1623352"></a>

## boost::beast::http::ext_list::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 59 · function

```
void boost::beast::http::ext_list::const_iterator::increment()
```

AST · строки 59–123

```
71 Объявляет — auto const err = [&] { it_ = last_; first_ = last_; };
77 Объявляет — auto need_comma = it_ != first_;
78 Записывает в v_.first значение {}
79 Записывает в first_ значение it_
80 Цикл — for(;;)
82   Вызывает detail::skip_ows(it_, last_)
83   Если (it_ == last_)
84     Возвращает err()
85   Объявляет — auto const c = *it_;
86   Если (detail::is_token_char(c))
88     Если (need_comma)
89       Возвращает err()
90     Объявляет — auto const p0 = it_;
91     Цикл — for(;;)
93       Операция — ++it_
94       Если (it_ == last_)
95         Выходит из ближайшего цикла или switch — break;
96       Если (! detail::is_token_char(*it_))
97         Выходит из ближайшего цикла или switch — break;
99     Записывает в v_.first значение string_view{&*p0, static_cast<std::size_t>(it_ - p0)}
101     Если (it_ == last_)
102       Завершает вызов без значения
103     Объявляет — detail::param_iter pi;
104     Записывает в pi.it значение it_
105     Записывает в pi.first значение it_
106     Записывает в pi.last значение last_
107     Цикл — for(;;)
109       Вызывает pi.increment()
110       Если (pi.empty())
111         Выходит из ближайшего цикла или switch — break;
113     Записывает в v_.second значение param_list{string_view{&*it_, static_cast<std::size_t>(pi.it - it_)}}
115     Записывает в it_ значение pi.it
116     Завершает вызов без значения
118   Если (c != ',')
119     Возвращает err()
120   Записывает в need_comma значение false
121   Операция — ++it_
```

<a id="sym-1623353"></a>

## boost::beast::http::ext_list::const_iterator::increment::__anona11f08b60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 73 · function

```
boost::beast::http::ext_list::const_iterator::increment::__anona11f08b60102
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [&]
74 Записывает в it_ значение last_
75 Записывает в first_ значение last_
```

<a id="sym-1623354"></a>

## boost::beast::http::ext_list::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 127 · function

```
const_iterator boost::beast::http::ext_list::find(string_view const & s)
```

AST · строки 127–134

```
129 Возвращает std::find_if(begin(), end(), [&s](value_type const& v) { return beast::iequals(s, v.first); })
```

<a id="sym-1623355"></a>

## boost::beast::http::ext_list::find::__anona11f08b60202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 131 · function

```
boost::beast::http::ext_list::find::__anona11f08b60202(value_type const& v)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [&s]
132 Возвращает beast::iequals(s, v.first)
```

<a id="sym-1623356"></a>

## boost::beast::http::ext_list::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 138 · function

```
bool boost::beast::http::ext_list::exists(string_view const & s)
```

AST · строки 138–141

```
140 Возвращает find(s) != end()
```

<a id="sym-1623357"></a>

## boost::beast::http::token_list::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 145 · function

```
void boost::beast::http::token_list::const_iterator::increment()
```

AST · строки 145–187

```
150 Объявляет — auto const err = [&] { it_ = last_; first_ = last_; };
156 Объявляет — auto need_comma = it_ != first_;
157 Записывает в v_ значение {}
158 Записывает в first_ значение it_
159 Цикл — for(;;)
161   Вызывает detail::skip_ows(it_, last_)
162   Если (it_ == last_)
163     Возвращает err()
164   Объявляет — auto const c = *it_;
165   Если (detail::is_token_char(c))
167     Если (need_comma)
168       Возвращает err()
169     Объявляет — auto const p0 = it_;
170     Цикл — for(;;)
172       Операция — ++it_
173       Если (it_ == last_)
174         Выходит из ближайшего цикла или switch — break;
175       Если (! detail::is_token_char(*it_))
176         Выходит из ближайшего цикла или switch — break;
178     Записывает в v_ значение string_view{&*p0, static_cast<std::size_t>(it_ - p0)}
180     Завершает вызов без значения
182   Если (c != ',')
183     Возвращает err()
184   Записывает в need_comma значение false
185   Операция — ++it_
```

<a id="sym-1623358"></a>

## boost::beast::http::token_list::const_iterator::increment::__anona11f08b60302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 152 · function

```
boost::beast::http::token_list::const_iterator::increment::__anona11f08b60302
```

Лямбда AST · строки 152–155

```
151 Захват лямбды — [&]
153 Записывает в it_ значение last_
154 Записывает в first_ значение last_
```

<a id="sym-1623359"></a>

## boost::beast::http::token_list::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 191 · function

```
bool boost::beast::http::token_list::exists(string_view const & s)
```

AST · строки 191–199

```
193 Возвращает std::find_if(begin(), end(), [&s](value_type const& v) { return beast::iequals(s, v); } ) != end()
```

<a id="sym-1623360"></a>

## boost::beast::http::token_list::exists::__anona11f08b60402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/rfc7230.ipp, строка 195 · function

```
boost::beast::http::token_list::exists::__anona11f08b60402(value_type const& v)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [&s]
196 Возвращает beast::iequals(s, v)
```

<a id="sym-1623361"></a>

## boost::beast::http::serializer::fwrinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/serializer.hpp, строка 29 · function

```
void boost::beast::http::serializer::fwrinit(std::true_type)
```

AST · строки 29–32

```
31 Вызывает fwr_.emplace(m_, m_.version(), m_.method())
```

<a id="sym-1623362"></a>

## boost::beast::http::serializer::fwrinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/serializer.hpp, строка 38 · function

```
void boost::beast::http::serializer::fwrinit(std::false_type)
```

AST · строки 38–41

```
40 Вызывает fwr_.emplace(m_, m_.version(), m_.result_int())
```

<a id="sym-1623363"></a>

## boost::beast::http::serializer::do_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/serializer.hpp, строка 49 · function

```
void boost::beast::http::serializer::do_visit(error_code & ec,Visit & visit)
```

AST · строки 49–54

```
51 Вызывает pv_.template emplace<I>(limit_, v_.template get<I>())
52 Вызывает visit(ec, beast::detail::make_buffers_ref( pv_.template get<I>()))
```

<a id="sym-1623364"></a>

## boost::beast::http::serializer::serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/serializer.hpp, строка 61 · function

```
boost::beast::http::serializer::serializer(value_type & m)
```

AST · строки 61–65

```
62 Инициализирует — : m_(m) , wr_(m_.base(), m_.body())
64 Пустое тело функции.
```

<a id="sym-1623365"></a>

## boost::beast::http::serializer::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/serializer.hpp, строка 72 · function

```
void boost::beast::http::serializer::next(error_code & ec,Visit && visit)
```

AST · строки 72–284

```
74 Выбор ветви — switch(s_)
76   Ветка do_construct
78     Вызывает fwrinit(std::integral_constant<bool, isRequest>{})
80     Если (m_.chunked())
81       Переходит к метке — goto go_init_c;
82     Записывает в s_ значение do_init
83     Операция — BOOST_FALLTHROUGH
86   Ветка do_init
88     Вызывает wr_.init(ec)
89     Если (ec)
90       Завершает вызов без значения
91     Если (split_)
92       Переходит к метке — goto go_header_only;
93     Объявляет — auto result = wr_.get(ec);
94     Если (ec == error::need_more)
95       Переходит к метке — goto go_header_only;
96     Если (ec)
97       Завершает вызов без значения
98     Если (! result)
99       Переходит к метке — goto go_header_only;
100     Записывает в more_ значение result->second
101     Вызывает v_.template emplace<2>( boost::in_place_init, fwr_->get(), result->first)
105     Записывает в s_ значение do_header
106     Операция — BOOST_FALLTHROUGH
109   Ветка do_header
110     Вызывает do_visit<2>(ec, visit)
111     Выходит из ближайшего цикла или switch — break;
113     Операция — go_header_only: v_.template emplace<1>(fwr_->get());
115     Записывает в s_ значение do_header_only
116     Операция — BOOST_FALLTHROUGH
117   Ветка do_header_only
118     Вызывает do_visit<1>(ec, visit)
119     Выходит из ближайшего цикла или switch — break;
121   Ветка do_body
122     Записывает в s_ значение do_body + 1
123     Операция — BOOST_FALLTHROUGH
125   Ветка do_body + 1
127     Объявляет — auto result = wr_.get(ec);
128     Если (ec)
129       Завершает вызов без значения
130     Если (! result)
131       Переходит к метке — goto go_complete;
132     Записывает в more_ значение result->second
133     Вызывает v_.template emplace<3>(result->first)
134     Записывает в s_ значение do_body + 2
135     Операция — BOOST_FALLTHROUGH
138   Ветка do_body + 2
139     Вызывает do_visit<3>(ec, visit)
140     Выходит из ближайшего цикла или switch — break;
144     Операция — go_init_c: s_ = do_init_c;
146     Операция — BOOST_FALLTHROUGH
147   Ветка do_init_c
149     Вызывает wr_.init(ec)
150     Если (ec)
151       Завершает вызов без значения
152     Если (split_)
153       Переходит к метке — goto go_header_only_c;
154     Объявляет — auto result = wr_.get(ec);
155     Если (ec == error::need_more)
156       Переходит к метке — goto go_header_only_c;
157     Если (ec)
158       Завершает вызов без значения
159     Если (! result)
160       Переходит к метке — goto go_header_only_c;
161     Записывает в more_ значение result->second
162     Если (! more_)
165       Вызывает v_.template emplace<7>( boost::in_place_init, fwr_->get(), buffer_bytes(result->first), net::const_buffer{nullptr, 0}, chunk_crlf{}, result->first, chunk_crlf{}, detail::chunk_last(), net::const_buffer{nullptr, 0}, chunk_crlf{})
176       Переходит к метке — goto go_all_c;
178     Вызывает v_.template emplace<4>( boost::in_place_init, fwr_->get(), buffer_bytes(result->first), net::const_buffer{nullptr, 0}, chunk_crlf{}, result->first, chunk_crlf{})
186     Записывает в s_ значение do_header_c
187     Операция — BOOST_FALLTHROUGH
190   Ветка do_header_c
191     Вызывает do_visit<4>(ec, visit)
192     Выходит из ближайшего цикла или switch — break;
194     Операция — go_header_only_c: v_.template emplace<1>(fwr_->get());
196     Записывает в s_ значение do_header_only_c
197     Операция — BOOST_FALLTHROUGH
199   Ветка do_header_only_c
200     Вызывает do_visit<1>(ec, visit)
201     Выходит из ближайшего цикла или switch — break;
203   Ветка do_body_c
204     Записывает в s_ значение do_body_c + 1
205     Операция — BOOST_FALLTHROUGH
207   Ветка do_body_c + 1
209     Объявляет — auto result = wr_.get(ec);
210     Если (ec)
211       Завершает вызов без значения
212     Если (! result)
213       Переходит к метке — goto go_final_c;
214     Записывает в more_ значение result->second
215     Если (! more_)
218       Вызывает v_.template emplace<6>( boost::in_place_init, buffer_bytes(result->first), net::const_buffer{nullptr, 0}, chunk_crlf{}, result->first, chunk_crlf{}, detail::chunk_last(), net::const_buffer{nullptr, 0}, chunk_crlf{})
228       Переходит к метке — goto go_body_final_c;
230     Вызывает v_.template emplace<5>( boost::in_place_init, buffer_bytes(result->first), net::const_buffer{nullptr, 0}, chunk_crlf{}, result->first, chunk_crlf{})
237     Записывает в s_ значение do_body_c + 2
238     Операция — BOOST_FALLTHROUGH
241   Ветка do_body_c + 2
242     Вызывает do_visit<5>(ec, visit)
243     Выходит из ближайшего цикла или switch — break;
245     Операция — go_body_final_c: s_ = do_body_final_c;
247     Операция — BOOST_FALLTHROUGH
248   Ветка do_body_final_c
249     Вызывает do_visit<6>(ec, visit)
250     Выходит из ближайшего цикла или switch — break;
252     Операция — go_all_c: s_ = do_all_c;
254     Операция — BOOST_FALLTHROUGH
255   Ветка do_all_c
256     Вызывает do_visit<7>(ec, visit)
257     Выходит из ближайшего цикла или switch — break;
259     Операция — go_final_c: case do_final_c: v_.template emplace<8>( boost::in_place_init, detail::chunk_last(), net::const_buffer{nullptr, 0}, chunk_crlf{}); s_ = do_final_c + 1; BOOST_FALLTHROUGH;
269   Ветка do_final_c + 1
270     Вызывает do_visit<8>(ec, visit)
271     Выходит из ближайшего цикла или switch — break;
275   Ветка default
276   Ветка do_complete
277     Вызывает BOOST_ASSERT(false)
278     Выходит из ближайшего цикла или switch — break;
280     Операция — go_complete: s_ = do_complete;
282     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1623366"></a>

## boost::beast::http::serializer::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/serializer.hpp, строка 290 · function

```
void boost::beast::http::serializer::consume(std::size_t n)
```

AST · строки 290–425

```
292 Выбор ветви — switch(s_)
294   Ветка do_header
295     Вызывает BOOST_ASSERT( n <= buffer_bytes(v_.template get<2>()))
297     Вызывает v_.template get<2>().consume(n)
298     Если (buffer_bytes(v_.template get<2>()) > 0)
299       Выходит из ближайшего цикла или switch — break;
300     Записывает в header_done_ значение true
301     Вызывает v_.reset()
302     Если (! more_)
303       Переходит к метке — goto go_complete;
304     Записывает в s_ значение do_body + 1
305     Выходит из ближайшего цикла или switch — break;
307   Ветка do_header_only
308     Вызывает BOOST_ASSERT( n <= buffer_bytes(v_.template get<1>()))
310     Вызывает v_.template get<1>().consume(n)
311     Если (buffer_bytes(v_.template get<1>()) > 0)
312       Выходит из ближайшего цикла или switch — break;
313     Записывает в fwr_ значение boost::none
314     Записывает в header_done_ значение true
315     Если (! split_)
316       Переходит к метке — goto go_complete;
317     Записывает в s_ значение do_body
318     Выходит из ближайшего цикла или switch — break;
320   Ветка do_body + 2
322     Вызывает BOOST_ASSERT( n <= buffer_bytes(v_.template get<3>()))
324     Вызывает v_.template get<3>().consume(n)
325     Если (buffer_bytes(v_.template get<3>()) > 0)
326       Выходит из ближайшего цикла или switch — break;
327     Вызывает v_.reset()
328     Если (! more_)
329       Переходит к метке — goto go_complete;
330     Записывает в s_ значение do_body + 1
331     Выходит из ближайшего цикла или switch — break;
336   Ветка do_header_c
337     Вызывает BOOST_ASSERT( n <= buffer_bytes(v_.template get<4>()))
339     Вызывает v_.template get<4>().consume(n)
340     Если (buffer_bytes(v_.template get<4>()) > 0)
341       Выходит из ближайшего цикла или switch — break;
342     Записывает в header_done_ значение true
343     Вызывает v_.reset()
344     Если (more_)
345       Записывает в s_ значение do_body_c + 1
346     Иначе
347       Записывает в s_ значение do_final_c
348     Выходит из ближайшего цикла или switch — break;
350   Ветка do_header_only_c
352     Вызывает BOOST_ASSERT( n <= buffer_bytes(v_.template get<1>()))
354     Вызывает v_.template get<1>().consume(n)
355     Если (buffer_bytes(v_.template get<1>()) > 0)
356       Выходит из ближайшего цикла или switch — break;
357     Записывает в fwr_ значение boost::none
358     Записывает в header_done_ значение true
359     Если (! split_)
361       Записывает в s_ значение do_final_c
362       Выходит из ближайшего цикла или switch — break;
364     Записывает в s_ значение do_body_c
365     Выходит из ближайшего цикла или switch — break;
368   Ветка do_body_c + 2
369     Вызывает BOOST_ASSERT( n <= buffer_bytes(v_.template get<5>()))
371     Вызывает v_.template get<5>().consume(n)
372     Если (buffer_bytes(v_.template get<5>()) > 0)
373       Выходит из ближайшего цикла или switch — break;
374     Вызывает v_.reset()
375     Если (more_)
376       Записывает в s_ значение do_body_c + 1
377     Иначе
378       Записывает в s_ значение do_final_c
379     Выходит из ближайшего цикла или switch — break;
381   Ветка do_body_final_c
383     Вызывает BOOST_ASSERT( n <= buffer_bytes(v_.template get<6>()))
385     Вызывает v_.template get<6>().consume(n)
386     Если (buffer_bytes(v_.template get<6>()) > 0)
387       Выходит из ближайшего цикла или switch — break;
388     Вызывает v_.reset()
389     Записывает в s_ значение do_complete
390     Выходит из ближайшего цикла или switch — break;
393   Ветка do_all_c
395     Вызывает BOOST_ASSERT( n <= buffer_bytes(v_.template get<7>()))
397     Вызывает v_.template get<7>().consume(n)
398     Если (buffer_bytes(v_.template get<7>()) > 0)
399       Выходит из ближайшего цикла или switch — break;
400     Записывает в header_done_ значение true
401     Вызывает v_.reset()
402     Записывает в s_ значение do_complete
403     Выходит из ближайшего цикла или switch — break;
406   Ветка do_final_c + 1
407     Вызывает BOOST_ASSERT(buffer_bytes(v_.template get<8>()))
408     Вызывает v_.template get<8>().consume(n)
409     Если (buffer_bytes(v_.template get<8>()) > 0)
410       Выходит из ближайшего цикла или switch — break;
411     Вызывает v_.reset()
412     Переходит к метке — goto go_complete;
416   Ветка default
417     Вызывает BOOST_ASSERT(false)
418   Ветка do_complete
419     Выходит из ближайшего цикла или switch — break;
421     Операция — go_complete: s_ = do_complete;
423     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1623367"></a>

## boost::beast::http::int_to_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/status.ipp, строка 21 · function

```
status boost::beast::http::int_to_status(unsigned v)
```

AST · строки 21–106

```
23 Выбор ветви — switch(static_cast<status>(v))
26   Ветка status::continue_
27   Ветка status::switching_protocols
28   Ветка status::processing
29   Ветка status::early_hints
30     Операция — BOOST_FALLTHROUGH
33   Ветка status::ok
34   Ветка status::created
35   Ветка status::accepted
36   Ветка status::non_authoritative_information
37   Ветка status::no_content
38   Ветка status::reset_content
39   Ветка status::partial_content
40   Ветка status::multi_status
41   Ветка status::already_reported
42   Ветка status::im_used
43     Операция — BOOST_FALLTHROUGH
46   Ветка status::multiple_choices
47   Ветка status::moved_permanently
48   Ветка status::found
49   Ветка status::see_other
50   Ветка status::not_modified
51   Ветка status::use_proxy
52   Ветка status::temporary_redirect
53   Ветка status::permanent_redirect
54     Операция — BOOST_FALLTHROUGH
57   Ветка status::bad_request
58   Ветка status::unauthorized
59   Ветка status::payment_required
60   Ветка status::forbidden
61   Ветка status::not_found
62   Ветка status::method_not_allowed
63   Ветка status::not_acceptable
64   Ветка status::proxy_authentication_required
65   Ветка status::request_timeout
66   Ветка status::conflict
67   Ветка status::gone
68   Ветка status::length_required
69   Ветка status::precondition_failed
70   Ветка status::payload_too_large
71   Ветка status::uri_too_long
72   Ветка status::unsupported_media_type
73   Ветка status::range_not_satisfiable
74   Ветка status::expectation_failed
75   Ветка status::i_am_a_teapot
76   Ветка status::misdirected_request
77   Ветка status::unprocessable_entity
78   Ветка status::locked
79   Ветка status::failed_dependency
80   Ветка status::too_early
81   Ветка status::upgrade_required
82   Ветка status::precondition_required
83   Ветка status::too_many_requests
84   Ветка status::request_header_fields_too_large
85   Ветка status::unavailable_for_legal_reasons
86     Операция — BOOST_FALLTHROUGH
89   Ветка status::internal_server_error
90   Ветка status::not_implemented
91   Ветка status::bad_gateway
92   Ветка status::service_unavailable
93   Ветка status::gateway_timeout
94   Ветка status::http_version_not_supported
95   Ветка status::variant_also_negotiates
96   Ветка status::insufficient_storage
97   Ветка status::loop_detected
98   Ветка status::not_extended
99   Ветка status::network_authentication_required
100     Возвращает static_cast<status>(v)
102   Ветка default
103     Выходит из ближайшего цикла или switch — break;
105 Возвращает status::unknown
```

<a id="sym-1623368"></a>

## boost::beast::http::to_status_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/status.ipp, строка 109 · function

```
status_class boost::beast::http::to_status_class(unsigned v)
```

AST · строки 109–122

```
111 Выбор ветви — switch(v / 100)
113   Ветка 1
113     Возвращает status_class::informational
114   Ветка 2
114     Возвращает status_class::successful
115   Ветка 3
115     Возвращает status_class::redirection
116   Ветка 4
116     Возвращает status_class::client_error
117   Ветка 5
117     Возвращает status_class::server_error
118   Ветка default
119     Выходит из ближайшего цикла или switch — break;
121 Возвращает status_class::unknown
```

<a id="sym-1623369"></a>

## boost::beast::http::to_status_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/status.ipp, строка 125 · function

```
status_class boost::beast::http::to_status_class(status v)
```

AST · строки 125–128

```
127 Возвращает to_status_class(static_cast<int>(v))
```

<a id="sym-1623370"></a>

## boost::beast::http::obsolete_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/status.ipp, строка 131 · function

```
string_view boost::beast::http::obsolete_reason(status v)
```

AST · строки 131–210

```
133 Выбор ветви — switch(static_cast<status>(v))
136   Ветка status::continue_
136     Возвращает "Continue"
137   Ветка status::switching_protocols
137     Возвращает "Switching Protocols"
138   Ветка status::processing
138     Возвращает "Processing"
139   Ветка status::early_hints
139     Возвращает "Early Hints"
142   Ветка status::ok
142     Возвращает "OK"
143   Ветка status::created
143     Возвращает "Created"
144   Ветка status::accepted
144     Возвращает "Accepted"
145   Ветка status::non_authoritative_information
145     Возвращает "Non-Authoritative Information"
146   Ветка status::no_content
146     Возвращает "No Content"
147   Ветка status::reset_content
147     Возвращает "Reset Content"
148   Ветка status::partial_content
148     Возвращает "Partial Content"
149   Ветка status::multi_status
149     Возвращает "Multi-Status"
150   Ветка status::already_reported
150     Возвращает "Already Reported"
151   Ветка status::im_used
151     Возвращает "IM Used"
154   Ветка status::multiple_choices
154     Возвращает "Multiple Choices"
155   Ветка status::moved_permanently
155     Возвращает "Moved Permanently"
156   Ветка status::found
156     Возвращает "Found"
157   Ветка status::see_other
157     Возвращает "See Other"
158   Ветка status::not_modified
158     Возвращает "Not Modified"
159   Ветка status::use_proxy
159     Возвращает "Use Proxy"
160   Ветка status::temporary_redirect
160     Возвращает "Temporary Redirect"
161   Ветка status::permanent_redirect
161     Возвращает "Permanent Redirect"
164   Ветка status::bad_request
164     Возвращает "Bad Request"
165   Ветка status::unauthorized
165     Возвращает "Unauthorized"
166   Ветка status::payment_required
166     Возвращает "Payment Required"
167   Ветка status::forbidden
167     Возвращает "Forbidden"
168   Ветка status::not_found
168     Возвращает "Not Found"
169   Ветка status::method_not_allowed
169     Возвращает "Method Not Allowed"
170   Ветка status::not_acceptable
170     Возвращает "Not Acceptable"
171   Ветка status::proxy_authentication_required
171     Возвращает "Proxy Authentication Required"
172   Ветка status::request_timeout
172     Возвращает "Request Timeout"
173   Ветка status::conflict
173     Возвращает "Conflict"
174   Ветка status::gone
174     Возвращает "Gone"
175   Ветка status::length_required
175     Возвращает "Length Required"
176   Ветка status::precondition_failed
176     Возвращает "Precondition Failed"
177   Ветка status::payload_too_large
177     Возвращает "Payload Too Large"
178   Ветка status::uri_too_long
178     Возвращает "URI Too Long"
179   Ветка status::unsupported_media_type
179     Возвращает "Unsupported Media Type"
180   Ветка status::range_not_satisfiable
180     Возвращает "Range Not Satisfiable"
181   Ветка status::expectation_failed
181     Возвращает "Expectation Failed"
182   Ветка status::i_am_a_teapot
182     Возвращает "I'm a teapot"
183   Ветка status::misdirected_request
183     Возвращает "Misdirected Request"
184   Ветка status::unprocessable_entity
184     Возвращает "Unprocessable Entity"
185   Ветка status::locked
185     Возвращает "Locked"
186   Ветка status::failed_dependency
186     Возвращает "Failed Dependency"
187   Ветка status::too_early
187     Возвращает "Too Early"
188   Ветка status::upgrade_required
188     Возвращает "Upgrade Required"
189   Ветка status::precondition_required
189     Возвращает "Precondition Required"
190   Ветка status::too_many_requests
190     Возвращает "Too Many Requests"
191   Ветка status::request_header_fields_too_large
191     Возвращает "Request Header Fields Too Large"
192   Ветка status::unavailable_for_legal_reasons
192     Возвращает "Unavailable For Legal Reasons"
194   Ветка status::internal_server_error
194     Возвращает "Internal Server Error"
195   Ветка status::not_implemented
195     Возвращает "Not Implemented"
196   Ветка status::bad_gateway
196     Возвращает "Bad Gateway"
197   Ветка status::service_unavailable
197     Возвращает "Service Unavailable"
198   Ветка status::gateway_timeout
198     Возвращает "Gateway Timeout"
199   Ветка status::http_version_not_supported
199     Возвращает "HTTP Version Not Supported"
200   Ветка status::variant_also_negotiates
200     Возвращает "Variant Also Negotiates"
201   Ветка status::insufficient_storage
201     Возвращает "Insufficient Storage"
202   Ветка status::loop_detected
202     Возвращает "Loop Detected"
203   Ветка status::not_extended
203     Возвращает "Not Extended"
204   Ветка status::network_authentication_required
204     Возвращает "Network Authentication Required"
206   Ветка default
207     Выходит из ближайшего цикла или switch — break;
209 Возвращает "<unknown-status>"
```

<a id="sym-1623371"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/status.ipp, строка 213 · function

```
std::ostream & boost::beast::http::operator <<(std::ostream & os,status v)
```

AST · строки 213–216

```
215 Возвращает os << obsolete_reason(v)
```

<a id="sym-1623372"></a>

## boost::beast::http::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/verb.ipp, строка 22 · function

```
string_view boost::beast::http::to_string(verb v)
```

AST · строки 22–72

```
24 Объявляет — using namespace beast::detail::string_literals;
25 Выбор ветви — switch(v)
27   Ветка verb::delete_
27     Возвращает "DELETE"_sv
28   Ветка verb::get
28     Возвращает "GET"_sv
29   Ветка verb::head
29     Возвращает "HEAD"_sv
30   Ветка verb::post
30     Возвращает "POST"_sv
31   Ветка verb::put
31     Возвращает "PUT"_sv
32   Ветка verb::connect
32     Возвращает "CONNECT"_sv
33   Ветка verb::options
33     Возвращает "OPTIONS"_sv
34   Ветка verb::trace
34     Возвращает "TRACE"_sv
36   Ветка verb::copy
36     Возвращает "COPY"_sv
37   Ветка verb::lock
37     Возвращает "LOCK"_sv
38   Ветка verb::mkcol
38     Возвращает "MKCOL"_sv
39   Ветка verb::move
39     Возвращает "MOVE"_sv
40   Ветка verb::propfind
40     Возвращает "PROPFIND"_sv
41   Ветка verb::proppatch
41     Возвращает "PROPPATCH"_sv
42   Ветка verb::search
42     Возвращает "SEARCH"_sv
43   Ветка verb::unlock
43     Возвращает "UNLOCK"_sv
44   Ветка verb::bind
44     Возвращает "BIND"_sv
45   Ветка verb::rebind
45     Возвращает "REBIND"_sv
46   Ветка verb::unbind
46     Возвращает "UNBIND"_sv
47   Ветка verb::acl
47     Возвращает "ACL"_sv
49   Ветка verb::report
49     Возвращает "REPORT"_sv
50   Ветка verb::mkactivity
50     Возвращает "MKACTIVITY"_sv
51   Ветка verb::checkout
51     Возвращает "CHECKOUT"_sv
52   Ветка verb::merge
52     Возвращает "MERGE"_sv
54   Ветка verb::msearch
54     Возвращает "M-SEARCH"_sv
55   Ветка verb::notify
55     Возвращает "NOTIFY"_sv
56   Ветка verb::subscribe
56     Возвращает "SUBSCRIBE"_sv
57   Ветка verb::unsubscribe
57     Возвращает "UNSUBSCRIBE"_sv
59   Ветка verb::patch
59     Возвращает "PATCH"_sv
60   Ветка verb::purge
60     Возвращает "PURGE"_sv
62   Ветка verb::mkcalendar
62     Возвращает "MKCALENDAR"_sv
64   Ветка verb::link
64     Возвращает "LINK"_sv
65   Ветка verb::unlink
65     Возвращает "UNLINK"_sv
67   Ветка verb::unknown
68     Возвращает "<unknown>"_sv
71 Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{"unknown verb"})
```

<a id="sym-1623373"></a>

## boost::beast::http::string_to_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/verb.ipp, строка 75 · function

```
verb boost::beast::http::string_to_verb(string_view v)
```

AST · строки 75–297

```
112 Объявляет — using namespace beast::detail::string_literals;
113 Если (v.size() < 3)
114   Возвращает verb::unknown
115 Объявляет — auto c = v[0];
116 Вызывает v.remove_prefix(1)
117 Выбор ветви — switch(c)
119   Ветка 'A'
120     Если (v == "CL"_sv)
121       Возвращает verb::acl
122     Выходит из ближайшего цикла или switch — break;
124   Ветка 'B'
125     Если (v == "IND"_sv)
126       Возвращает verb::bind
127     Выходит из ближайшего цикла или switch — break;
129   Ветка 'C'
130     Записывает в c значение v[0]
131     Вызывает v.remove_prefix(1)
132     Выбор ветви — switch(c)
134       Ветка 'H'
135         Если (v == "ECKOUT"_sv)
136           Возвращает verb::checkout
137         Выходит из ближайшего цикла или switch — break;
139       Ветка 'O'
140         Если (v == "NNECT"_sv)
141           Возвращает verb::connect
142         Если (v == "PY"_sv)
143           Возвращает verb::copy
144         Операция — BOOST_FALLTHROUGH
146       Ветка default
147         Выходит из ближайшего цикла или switch — break;
149     Выходит из ближайшего цикла или switch — break;
151   Ветка 'D'
152     Если (v == "ELETE"_sv)
153       Возвращает verb::delete_
154     Выходит из ближайшего цикла или switch — break;
156   Ветка 'G'
157     Если (v == "ET"_sv)
158       Возвращает verb::get
159     Выходит из ближайшего цикла или switch — break;
161   Ветка 'H'
162     Если (v == "EAD"_sv)
163       Возвращает verb::head
164     Выходит из ближайшего цикла или switch — break;
166   Ветка 'L'
167     Если (v == "INK"_sv)
168       Возвращает verb::link
169     Если (v == "OCK"_sv)
170       Возвращает verb::lock
171     Выходит из ближайшего цикла или switch — break;
173   Ветка 'M'
174     Записывает в c значение v[0]
175     Вызывает v.remove_prefix(1)
176     Выбор ветви — switch(c)
178       Ветка '-'
179         Если (v == "SEARCH"_sv)
180           Возвращает verb::msearch
181         Выходит из ближайшего цикла или switch — break;
183       Ветка 'E'
184         Если (v == "RGE"_sv)
185           Возвращает verb::merge
186         Выходит из ближайшего цикла или switch — break;
188       Ветка 'K'
189         Если (v == "ACTIVITY"_sv)
190           Возвращает verb::mkactivity
191         Если (v[0] == 'C')
193           Вызывает v.remove_prefix(1)
194           Если (v == "ALENDAR"_sv)
195             Возвращает verb::mkcalendar
196           Если (v == "OL"_sv)
197             Возвращает verb::mkcol
198           Выходит из ближайшего цикла или switch — break;
200         Выходит из ближайшего цикла или switch — break;
202       Ветка 'O'
203         Если (v == "VE"_sv)
204           Возвращает verb::move
205         Операция — BOOST_FALLTHROUGH
207       Ветка default
208         Выходит из ближайшего цикла или switch — break;
210     Выходит из ближайшего цикла или switch — break;
212   Ветка 'N'
213     Если (v == "OTIFY"_sv)
214       Возвращает verb::notify
215     Выходит из ближайшего цикла или switch — break;
217   Ветка 'O'
218     Если (v == "PTIONS"_sv)
219       Возвращает verb::options
220     Выходит из ближайшего цикла или switch — break;
222   Ветка 'P'
223     Записывает в c значение v[0]
224     Вызывает v.remove_prefix(1)
225     Выбор ветви — switch(c)
227       Ветка 'A'
228         Если (v == "TCH"_sv)
229           Возвращает verb::patch
230         Выходит из ближайшего цикла или switch — break;
232       Ветка 'O'
233         Если (v == "ST"_sv)
234           Возвращает verb::post
235         Выходит из ближайшего цикла или switch — break;
237       Ветка 'R'
238         Если (v == "OPFIND"_sv)
239           Возвращает verb::propfind
240         Если (v == "OPPATCH"_sv)
241           Возвращает verb::proppatch
242         Выходит из ближайшего цикла или switch — break;
244       Ветка 'U'
245         Если (v == "RGE"_sv)
246           Возвращает verb::purge
247         Если (v == "T"_sv)
248           Возвращает verb::put
249         Операция — BOOST_FALLTHROUGH
251       Ветка default
252         Выходит из ближайшего цикла или switch — break;
254     Выходит из ближайшего цикла или switch — break;
256   Ветка 'R'
257     Если (v[0] != 'E')
258       Выходит из ближайшего цикла или switch — break;
259     Вызывает v.remove_prefix(1)
260     Если (v == "BIND"_sv)
261       Возвращает verb::rebind
262     Если (v == "PORT"_sv)
263       Возвращает verb::report
264     Выходит из ближайшего цикла или switch — break;
266   Ветка 'S'
267     Если (v == "EARCH"_sv)
268       Возвращает verb::search
269     Если (v == "UBSCRIBE"_sv)
270       Возвращает verb::subscribe
271     Выходит из ближайшего цикла или switch — break;
273   Ветка 'T'
274     Если (v == "RACE"_sv)
275       Возвращает verb::trace
276     Выходит из ближайшего цикла или switch — break;
278   Ветка 'U'
279     Если (v[0] != 'N')
280       Выходит из ближайшего цикла или switch — break;
281     Вызывает v.remove_prefix(1)
282     Если (v == "BIND"_sv)
283       Возвращает verb::unbind
284     Если (v == "LINK"_sv)
285       Возвращает verb::unlink
286     Если (v == "LOCK"_sv)
287       Возвращает verb::unlock
288     Если (v == "SUBSCRIBE"_sv)
289       Возвращает verb::unsubscribe
290     Выходит из ближайшего цикла или switch — break;
292   Ветка default
293     Выходит из ближайшего цикла или switch — break;
296 Возвращает verb::unknown
```

<a id="sym-1623374"></a>

## boost::beast::http::detail::write_some_op::lambda::lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 52 · function

```
boost::beast::http::detail::write_some_op::lambda::lambda(write_some_op & op)
```

AST · строки 52–55

```
53 Инициализирует — : op_(op)
54 Пустое тело функции.
```

<a id="sym-1623375"></a>

## boost::beast::http::detail::write_some_op::lambda::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 59 · function

```
void boost::beast::http::detail::write_some_op::lambda::operator ()(error_code & ec,ConstBufferSequence const & buffers)
```

AST · строки 59–71

```
63 Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "http::async_write_some"))
67 Записывает в invoked значение true
68 Записывает в ec значение {}
69 Вызывает op_.s_.async_write_some( buffers, std::move(op_))
```

<a id="sym-1623376"></a>

## boost::beast::http::detail::write_some_op::write_some_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 76 · function

```
boost::beast::http::detail::write_some_op::write_some_op(Handler_ && h,Stream & s,serializer<isRequest,Body,Fields> & sr)
```

AST · строки 76–87

```
80 Инициализирует — : async_base< Handler, beast::executor_type<Stream>>( std::forward<Handler_>(h), s.get_executor()) , s_(s) , sr_(sr)
86 Вызывает (*this)()
```

<a id="sym-1623377"></a>

## boost::beast::http::detail::write_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 90 · function

```
void boost::beast::http::detail::write_some_op::operator ()()
```

AST · строки 90–123

```
92 Объявляет — error_code ec;
93 Если (! sr_.is_done())
95   Объявляет — lambda f{*this};
96   Вызывает sr_.next(ec, f)
97   Если (ec)
99     Вызывает BOOST_ASSERT(! f.invoked)
101     Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "http::async_write_some"))
105     Объявляет — const auto ex = asio::get_associated_immediate_executor(*this, s_.get_executor());
106     Возвращает net::dispatch(ex, net::append(std::move(*this), ec, 0))
108   Если (f.invoked)
111     Завершает вызов без значения
114   Вызывает BOOST_ASSERT(sr_.is_done())
117 Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "http::async_write_some"))
121 Объявляет — const auto ex = this->get_immediate_executor();
122 Возвращает net::dispatch(ex, net::append(std::move(*this), ec, 0))
```

<a id="sym-1623378"></a>

## boost::beast::http::detail::write_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 126 · function

```
void boost::beast::http::detail::write_some_op::operator ()(error_code ec,std::size_t bytes_transferred)
```

AST · строки 126–133

```
130 Если (! ec)
131   Вызывает sr_.consume(bytes_transferred)
132 Вызывает this->complete_now(ec, bytes_transferred)
```

<a id="sym-1623379"></a>

## boost::beast::http::detail::serializer_is_header_done::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 143 · function

```
bool boost::beast::http::detail::serializer_is_header_done::operator ()(serializer<isRequest,Body,Fields> & sr) const
```

Возвращает результат sr.is_header_done без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–147

```
146 Возвращает sr.is_header_done()
```

<a id="sym-1623380"></a>

## boost::beast::http::detail::serializer_is_done::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 155 · function

```
bool boost::beast::http::detail::serializer_is_done::operator ()(serializer<isRequest,Body,Fields> & sr) const
```

Возвращает результат sr.is_done без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–159

```
158 Возвращает sr.is_done()
```

<a id="sym-1623381"></a>

## boost::beast::http::detail::write_op::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 183 · function

```
cancellation_slot_type boost::beast::http::detail::write_op::get_cancellation_slot() const
```

Возвращает результат st_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает st_.slot()
```

<a id="sym-1623382"></a>

## boost::beast::http::detail::write_op::write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 190 · function

```
boost::beast::http::detail::write_op::write_op(Handler_ && h,Stream & s,serializer<isRequest,Body,Fields> & sr,bool split)
```

AST · строки 190–203

```
195 Инициализирует — : async_base< Handler, beast::executor_type<Stream>>( std::forward<Handler_>(h), s.get_executor()) , s_(s) , sr_(sr)
201 Вызывает sr.split(split)
202 Вызывает (*this)()
```

<a id="sym-1623383"></a>

## boost::beast::http::detail::write_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 206 · function

```
void boost::beast::http::detail::write_op::operator ()(error_code ec={},std::size_t bytes_transferred=0)
```

AST с фрагментами · строки 206–251

```
210 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
227 Цикл — for(;;)
229   Операция — BOOST_ASIO_CORO_YIELD { BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "http::async_write"))
235   Вызывает beast::http::async_write_some( s_, sr_, std::move(*this))
238 Обновляет bytes_transferred_ операцией += с bytes_transferred
239 Если (!ec && st_.cancelled() != net::cancellation_type::none)
241   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
243 Если (ec)
244   Переходит к метке — goto upcall;
245 Если (Predicate{}(sr_))
246   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1623384"></a>

## boost::beast::http::detail::write_msg_op::write_msg_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 271 · function

```
boost::beast::http::detail::write_msg_op::write_msg_op(Handler_ && h,Stream & s,Args &&...args)
```

AST · строки 271–284

```
275 Инициализирует — : stable_async_base< Handler, beast::executor_type<Stream>>( std::forward<Handler_>(h), s.get_executor()) , s_(s) , sr_(beast::allocate_stable< serializer<isRequest, Body, Fields>>( *this, std::forward<Args>(args)...))
283 Вызывает (*this)()
```

<a id="sym-1623385"></a>

## boost::beast::http::detail::write_msg_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 287 · function

```
void boost::beast::http::detail::write_msg_op::operator ()()
```

AST · строки 287–294

```
289 Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "http::async_write(msg)"))
293 Вызывает async_write(s_, sr_, std::move(*this))
```

<a id="sym-1623386"></a>

## boost::beast::http::detail::write_msg_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 297 · function

```
void boost::beast::http::detail::write_msg_op::operator ()(error_code ec,std::size_t bytes_transferred)
```

Передаёт управление this->complete_now с аргументами ec, bytes_transferred. Сам вызов записан как отдельная инструкция.

AST · строки 297–301

```
300 Вызывает this->complete_now(ec, bytes_transferred)
```

<a id="sym-1623387"></a>

## boost::beast::http::detail::run_write_some_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 312 · function

```
executor_type boost::beast::http::detail::run_write_some_op::get_executor() const
```

Возвращает результат stream->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает stream->get_executor()
```

<a id="sym-1623388"></a>

## boost::beast::http::detail::run_write_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 321 · function

```
void boost::beast::http::detail::run_write_some_op::operator ()(WriteHandler && h,serializer<isRequest,Body,Fields> * sr)
```

AST · строки 321–339

```
329 Операция — static_assert( beast::detail::is_invocable<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
334 Вызывает write_some_op< typename std::decay<WriteHandler>::type, AsyncWriteStream, isRequest, Body, Fields>( std::forward<WriteHandler>(h), *stream, *sr)
```

<a id="sym-1623389"></a>

## boost::beast::http::detail::run_write_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 350 · function

```
executor_type boost::beast::http::detail::run_write_op::get_executor() const
```

Возвращает результат stream->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает stream->get_executor()
```

<a id="sym-1623390"></a>

## boost::beast::http::detail::run_write_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 360 · function

```
void boost::beast::http::detail::run_write_op::operator ()(WriteHandler && h,Predicate const &,serializer<isRequest,Body,Fields> * sr,bool split)
```

AST · строки 360–381

```
370 Операция — static_assert( beast::detail::is_invocable<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
375 Вызывает write_op< typename std::decay<WriteHandler>::type, AsyncWriteStream, Predicate, isRequest, Body, Fields>( std::forward<WriteHandler>(h), *stream, *sr, split)
```

<a id="sym-1623391"></a>

## boost::beast::http::detail::run_write_msg_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 392 · function

```
executor_type boost::beast::http::detail::run_write_msg_op::get_executor() const
```

Возвращает результат stream->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает stream->get_executor()
```

<a id="sym-1623392"></a>

## boost::beast::http::detail::run_write_msg_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 402 · function

```
void boost::beast::http::detail::run_write_msg_op::operator ()(WriteHandler && h,message<isRequest,Body,Fields> * m,std::false_type,Args &&...args)
```

AST · строки 402–423

```
412 Операция — static_assert( beast::detail::is_invocable<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
417 Вызывает write_msg_op< typename std::decay<WriteHandler>::type, AsyncWriteStream, isRequest, Body, Fields>( std::forward<WriteHandler>(h), *stream, *m, std::forward<Args>(args)...)
```

<a id="sym-1623393"></a>

## boost::beast::http::detail::run_write_msg_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 430 · function

```
void boost::beast::http::detail::run_write_msg_op::operator ()(WriteHandler && h,message<isRequest,Body,Fields> const * m,std::true_type,Args &&...args)
```

AST · строки 430–451

```
440 Операция — static_assert( beast::detail::is_invocable<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
445 Вызывает write_msg_op< typename std::decay<WriteHandler>::type, AsyncWriteStream, isRequest, Body, Fields>( std::forward<WriteHandler>(h), *stream, *m, std::forward<Args>(args)...)
```

<a id="sym-1623394"></a>

## boost::beast::http::detail::write_some_lambda::write_some_lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 466 · function

```
boost::beast::http::detail::write_some_lambda::write_some_lambda(Stream & stream)
```

AST · строки 466–469

```
467 Инициализирует — : stream_(stream)
468 Пустое тело функции.
```

<a id="sym-1623395"></a>

## boost::beast::http::detail::write_some_lambda::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 473 · function

```
void boost::beast::http::detail::write_some_lambda::operator ()(error_code & ec,ConstBufferSequence const & buffers)
```

AST · строки 473–479

```
476 Записывает в invoked значение true
477 Записывает в bytes_transferred значение stream_.write_some(buffers, ec)
```

<a id="sym-1623396"></a>

## boost::beast::http::detail::write_lambda::write_lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 492 · function

```
boost::beast::http::detail::write_lambda::write_lambda(Stream & stream)
```

AST · строки 492–495

```
493 Инициализирует — : stream_(stream)
494 Пустое тело функции.
```

<a id="sym-1623397"></a>

## boost::beast::http::detail::write_lambda::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 499 · function

```
void boost::beast::http::detail::write_lambda::operator ()(error_code & ec,ConstBufferSequence const & buffers)
```

AST · строки 499–505

```
502 Записывает в invoked значение true
503 Записывает в bytes_transferred значение net::write( stream_, buffers, ec)
```

<a id="sym-1623398"></a>

## boost::beast::http::detail::write_some_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 512 · function

```
std::size_t boost::beast::http::detail::write_some_impl(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,error_code & ec)
```

AST · строки 512–529

```
517 Если (! sr.is_done())
519   Объявляет — write_some_lambda<SyncWriteStream> f{stream};
520   Вызывает sr.next(ec, f)
521   Если (ec)
522     Возвращает f.bytes_transferred
523   Если (f.invoked)
524     Вызывает sr.consume(f.bytes_transferred)
525   Возвращает f.bytes_transferred
527 Записывает в ec значение {}
528 Возвращает 0
```

<a id="sym-1623399"></a>

## boost::beast::http::detail::async_write_some_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 536 · function

```
WriteHandler boost::beast::http::detail::async_write_some_impl(AsyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,WriteHandler && handler)
```

AST · строки 536–547

```
541 Возвращает net::async_initiate< WriteHandler, void(error_code, std::size_t)>( run_write_some_op<AsyncWriteStream>{&stream}, handler, &sr)
```

<a id="sym-1623400"></a>

## boost::beast::http::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 557 · function

```
std::size_t boost::beast::http::write_some(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr)
```

AST · строки 557–573

```
561 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
563 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
565 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
567 Объявляет — error_code ec;
568 Объявляет — auto const bytes_transferred = write_some(stream, sr, ec);
570 Если (ec)
571   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
572 Возвращает bytes_transferred
```

<a id="sym-1623401"></a>

## boost::beast::http::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 579 · function

```
std::size_t boost::beast::http::write_some(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,error_code & ec)
```

AST · строки 579–591

```
584 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
586 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
588 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
590 Возвращает detail::write_some_impl(stream, sr, ec)
```

<a id="sym-1623402"></a>

## boost::beast::http::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 598 · function

```
WriteHandler boost::beast::http::async_write_some(AsyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,WriteHandler && handler)
```

AST · строки 598–612

```
603 Операция — static_assert(is_async_write_stream< AsyncWriteStream>::value, "AsyncWriteStream type requirements not met");
606 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
608 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
610 Возвращает detail::async_write_some_impl(stream, sr, std::forward<WriteHandler>(handler))
```

<a id="sym-1623403"></a>

## boost::beast::http::write_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 620 · function

```
std::size_t boost::beast::http::write_header(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr)
```

AST · строки 620–635

```
623 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
625 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
627 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
629 Объявляет — error_code ec;
630 Объявляет — auto const bytes_transferred = write_header(stream, sr, ec);
632 Если (ec)
633   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
634 Возвращает bytes_transferred
```

<a id="sym-1623404"></a>

## boost::beast::http::write_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 641 · function

```
std::size_t boost::beast::http::write_header(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,error_code & ec)
```

AST · строки 641–673

```
646 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
648 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
650 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
652 Вызывает sr.split(true)
653 Объявляет — std::size_t bytes_transferred = 0;
654 Если (! sr.is_header_done())
656   Объявляет — detail::write_lambda<SyncWriteStream> f{stream};
657   Тело цикла — do
659     Вызывает sr.next(ec, f)
660     Обновляет bytes_transferred операцией += с f.bytes_transferred
661     Если (ec)
662       Возвращает bytes_transferred
663     Вызывает BOOST_ASSERT(f.invoked)
664     Вызывает sr.consume(f.bytes_transferred)
657   Условие продолжения — (! sr.is_header_done())
668 Иначе
670   Записывает в ec значение {}
672 Возвращает bytes_transferred
```

<a id="sym-1623405"></a>

## boost::beast::http::async_write_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 680 · function

```
WriteHandler boost::beast::http::async_write_header(AsyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,WriteHandler && handler)
```

AST · строки 680–700

```
685 Операция — static_assert(is_async_write_stream< AsyncWriteStream>::value, "AsyncWriteStream type requirements not met");
688 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
690 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
692 Возвращает net::async_initiate< WriteHandler, void(error_code, std::size_t)>( detail::run_write_op<AsyncWriteStream>{&stream}, handler, detail::serializer_is_header_done{}, &sr, true)
```

<a id="sym-1623406"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 708 · function

```
std::size_t boost::beast::http::write(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr)
```

AST · строки 708–720

```
712 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
714 Объявляет — error_code ec;
715 Объявляет — auto const bytes_transferred = write(stream, sr, ec);
717 Если (ec)
718   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
719 Возвращает bytes_transferred
```

<a id="sym-1623407"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 726 · function

```
std::size_t boost::beast::http::write(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,error_code & ec)
```

AST · строки 726–745

```
731 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
733 Объявляет — std::size_t bytes_transferred = 0;
734 Вызывает sr.split(false)
735 Цикл — for(;;)
737   Обновляет bytes_transferred операцией += с write_some(stream, sr, ec)
739   Если (ec)
740     Возвращает bytes_transferred
741   Если (sr.is_done())
742     Выходит из ближайшего цикла или switch — break;
744 Возвращает bytes_transferred
```

<a id="sym-1623408"></a>

## boost::beast::http::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 752 · function

```
WriteHandler boost::beast::http::async_write(AsyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,WriteHandler && handler)
```

AST · строки 752–772

```
757 Операция — static_assert(is_async_write_stream< AsyncWriteStream>::value, "AsyncWriteStream type requirements not met");
760 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
762 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
764 Возвращает net::async_initiate< WriteHandler, void(error_code, std::size_t)>( detail::run_write_op<AsyncWriteStream>{&stream}, handler, detail::serializer_is_done{}, &sr, false)
```

<a id="sym-1623409"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 782 · function

```
std::enable_if<is_mutable_body_writer<Body>::value,std::size_t>::type boost::beast::http::write(SyncWriteStream & stream,message<isRequest,Body,Fields> & msg)
```

AST · строки 782–798

```
786 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
788 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
790 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
792 Объявляет — error_code ec;
793 Объявляет — auto const bytes_transferred = write(stream, msg, ec);
795 Если (ec)
796   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
797 Возвращает bytes_transferred
```

<a id="sym-1623410"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 806 · function

```
std::enable_if<!is_mutable_body_writer<Body>::value,std::size_t>::type boost::beast::http::write(SyncWriteStream & stream,message<isRequest,Body,Fields> const & msg)
```

AST · строки 806–822

```
810 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
812 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
814 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
816 Объявляет — error_code ec;
817 Объявляет — auto const bytes_transferred = write(stream, msg, ec);
819 Если (ec)
820   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
821 Возвращает bytes_transferred
```

<a id="sym-1623411"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 830 · function

```
std::enable_if<is_mutable_body_writer<Body>::value,std::size_t>::type boost::beast::http::write(SyncWriteStream & stream,message<isRequest,Body,Fields> & msg,error_code & ec)
```

AST · строки 830–843

```
835 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
837 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
839 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
841 Объявляет — serializer<isRequest, Body, Fields> sr{msg};
842 Возвращает write(stream, sr, ec)
```

<a id="sym-1623412"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 851 · function

```
std::enable_if<!is_mutable_body_writer<Body>::value,std::size_t>::type boost::beast::http::write(SyncWriteStream & stream,message<isRequest,Body,Fields> const & msg,error_code & ec)
```

AST · строки 851–864

```
856 Операция — static_assert(is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
858 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
860 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
862 Объявляет — serializer<isRequest, Body, Fields> sr{msg};
863 Возвращает write(stream, sr, ec)
```

<a id="sym-1623413"></a>

## boost::beast::http::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 871 · function

```
WriteHandler boost::beast::http::async_write(AsyncWriteStream & stream,message<isRequest,Body,Fields> & msg,WriteHandler && handler,typename std::enable_if<is_mutable_body_writer<Body>::value>::type *)
```

AST · строки 871–892

```
878 Операция — static_assert( is_async_write_stream<AsyncWriteStream>::value, "AsyncWriteStream type requirements not met");
881 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
883 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
885 Возвращает net::async_initiate< WriteHandler, void(error_code, std::size_t)>( detail::run_write_msg_op<AsyncWriteStream>{&stream}, handler, &msg, std::false_type{})
```

<a id="sym-1623414"></a>

## boost::beast::http::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 899 · function

```
WriteHandler boost::beast::http::async_write(AsyncWriteStream & stream,message<isRequest,Body,Fields> const & msg,WriteHandler && handler,typename std::enable_if<!is_mutable_body_writer<Body>::value>::type *)
```

AST · строки 899–920

```
906 Операция — static_assert( is_async_write_stream<AsyncWriteStream>::value, "AsyncWriteStream type requirements not met");
909 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
911 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
913 Возвращает net::async_initiate< WriteHandler, void(error_code, std::size_t)>( detail::run_write_msg_op<AsyncWriteStream>{&stream}, handler, &msg, std::true_type{})
```

<a id="sym-1623415"></a>

## boost::beast::http::detail::write_ostream_lambda::write_ostream_lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 933 · function

```
boost::beast::http::detail::write_ostream_lambda::write_ostream_lambda(std::ostream & os,Serializer & sr)
```

AST · строки 933–938

```
935 Инициализирует — : os_(os) , sr_(sr)
937 Пустое тело функции.
```

<a id="sym-1623416"></a>

## boost::beast::http::detail::write_ostream_lambda::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 942 · function

```
void boost::beast::http::detail::write_ostream_lambda::operator ()(error_code & ec,ConstBufferSequence const & buffers) const
```

AST · строки 942–958

```
945 Записывает в ec значение {}
946 Если (os_.fail())
947   Завершает вызов без значения
948 Объявляет — std::size_t bytes_transferred = 0;
949 Перебор — for(auto b : beast::buffers_range_ref(buffers))
951   Вызывает os_.write(static_cast<char const*>( b.data()), b.size())
953   Если (os_.fail())
954     Завершает вызов без значения
955   Обновляет bytes_transferred операцией += с b.size()
957 Вызывает sr_.consume(bytes_transferred)
```

<a id="sym-1623417"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 965 · function

```
std::ostream & boost::beast::http::operator <<(std::ostream & os,header<true,Fields> const & h)
```

AST · строки 965–971

```
968 Объявляет — typename Fields::writer fr{ h, h.version(), h.method()};
970 Возвращает os << beast::make_printable(fr.get())
```

<a id="sym-1623418"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 975 · function

```
std::ostream & boost::beast::http::operator <<(std::ostream & os,header<false,Fields> const & h)
```

AST · строки 975–981

```
978 Объявляет — typename Fields::writer fr{ h, h.version(), h.result_int()};
980 Возвращает os << beast::make_printable(fr.get())
```

<a id="sym-1623419"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/impl/write.hpp, строка 985 · function

```
std::ostream & boost::beast::http::operator <<(std::ostream & os,message<isRequest,Body,Fields> const & msg)
```

AST · строки 985–1008

```
988 Операция — static_assert(is_body<Body>::value, "Body type requirements not met");
990 Операция — static_assert(is_body_writer<Body>::value, "BodyWriter type requirements not met");
992 Объявляет — serializer<isRequest, Body, Fields> sr{msg};
993 Объявляет — error_code ec;
994 Объявляет — detail::write_ostream_lambda<decltype(sr)> f{os, sr};
995 Тело цикла — do
997   Вызывает sr.next(ec, f)
998   Если (os.fail())
999     Выходит из ближайшего цикла или switch — break;
1000   Если (ec)
1002     Вызывает os.setstate(std::ios::failbit)
1003     Выходит из ближайшего цикла или switch — break;
995 Условие продолжения — (! sr.is_done())
1007 Возвращает os
```

<a id="sym-1623420"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 70 · prototype

```
boost::beast::http::header::header()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623421"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 73 · prototype

```
boost::beast::http::header::header(header &&)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623422"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 76 · prototype

```
boost::beast::http::header::header(header const &)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623423"></a>

## boost::beast::http::header::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 79 · prototype

```
header & boost::beast::http::header::operator =(header &&)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623424"></a>

## boost::beast::http::header::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 82 · prototype

```
header & boost::beast::http::header::operator =(header const &)
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623425"></a>

## boost::beast::http::header::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 95 · function

```
unsigned boost::beast::http::header::version() const
```

AST · строки 95–98

```
97 Возвращает version_
```

<a id="sym-1623426"></a>

## boost::beast::http::header::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 113 · function

```
void boost::beast::http::header::version(unsigned value)
```

AST · строки 113–117

```
115 Вызывает BOOST_ASSERT(value > 0 && value < 100)
116 Записывает в version_ значение value
```

<a id="sym-1623427"></a>

## boost::beast::http::header::method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 130 · prototype

```
verb boost::beast::http::header::method() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623241)

<a id="sym-1623428"></a>

## boost::beast::http::header::method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 144 · prototype

```
void boost::beast::http::header::method(verb v)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623242)

<a id="sym-1623429"></a>

## boost::beast::http::header::method_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 153 · prototype

```
string_view boost::beast::http::header::method_string() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623243)

<a id="sym-1623430"></a>

## boost::beast::http::header::method_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 166 · prototype

```
void boost::beast::http::header::method_string(string_view s)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623244)

<a id="sym-1623431"></a>

## boost::beast::http::header::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 178 · prototype

```
string_view boost::beast::http::header::target() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623245)

<a id="sym-1623432"></a>

## boost::beast::http::header::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 193 · prototype

```
void boost::beast::http::header::target(string_view s)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623246)

<a id="sym-1623433"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 211 · prototype

```
boost::beast::http::header::header(Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623434"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 224 · prototype

```
boost::beast::http::header::header(Arg1 && arg1,ArgN &&...argn)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1624.md#sym-1623240) · [вариант 2](symbols-1624.md#sym-1623248)

<a id="sym-1623435"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 236 · function

```
boost::beast::http::header::header(verb method,string_view target_,unsigned version_value,FieldsArgs &&...fields_args)
```

AST · строки 236–246

```
241 Инициализирует — : Fields(std::forward<FieldsArgs>(fields_args)...) , method_(method)
244 Вызывает version(version_value)
245 Вызывает target(target_)
```

<a id="sym-1623436"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 270 · prototype

```
boost::beast::http::header::header()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623437"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 273 · prototype

```
boost::beast::http::header::header(header &&)
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623438"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 276 · prototype

```
boost::beast::http::header::header(header const &)
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623439"></a>

## boost::beast::http::header::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 279 · prototype

```
header & boost::beast::http::header::operator =(header &&)
```

Явное объявление · строки 279–279

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623440"></a>

## boost::beast::http::header::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 282 · prototype

```
header & boost::beast::http::header::operator =(header const &)
```

Явное объявление · строки 282–282

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623441"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 304 · prototype

```
boost::beast::http::header::header(Arg1 && arg1,ArgN &&...argn)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1624.md#sym-1623240) · [вариант 2](symbols-1624.md#sym-1623248)

<a id="sym-1623442"></a>

## boost::beast::http::header::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 317 · function

```
unsigned boost::beast::http::header::version() const
```

AST · строки 317–320

```
319 Возвращает version_
```

<a id="sym-1623443"></a>

## boost::beast::http::header::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 335 · function

```
void boost::beast::http::header::version(unsigned value)
```

AST · строки 335–339

```
337 Вызывает BOOST_ASSERT(value > 0 && value < 100)
338 Записывает в version_ значение value
```

<a id="sym-1623444"></a>

## boost::beast::http::header::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 351 · prototype

```
status boost::beast::http::header::result() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623249)

<a id="sym-1623445"></a>

## boost::beast::http::header::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 360 · prototype

```
void boost::beast::http::header::result(status v)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623250)

<a id="sym-1623446"></a>

## boost::beast::http::header::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 375 · prototype

```
void boost::beast::http::header::result(unsigned v)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623251)

<a id="sym-1623447"></a>

## boost::beast::http::header::result_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 385 · prototype

```
unsigned boost::beast::http::header::result_int() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623252)

<a id="sym-1623448"></a>

## boost::beast::http::header::reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 394 · prototype

```
string_view boost::beast::http::header::reason() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623253)

<a id="sym-1623449"></a>

## boost::beast::http::header::reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 415 · prototype

```
void boost::beast::http::header::reason(string_view s)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623254)

<a id="sym-1623450"></a>

## boost::beast::http::header::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 428 · function

```
boost::beast::http::header::header(status result,unsigned version_value,FieldsArgs &&...fields_args)
```

AST · строки 428–436

```
432 Инициализирует — : Fields(std::forward<FieldsArgs>(fields_args)...) , result_(result)
435 Вызывает version(version_value)
```

<a id="sym-1623451"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 513 · prototype

```
boost::beast::http::message::message()
```

Явное объявление · строки 513–513

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623452"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 516 · prototype

```
boost::beast::http::message::message(message &&)
```

Явное объявление · строки 516–516

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623453"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 519 · prototype

```
boost::beast::http::message::message(message const &)
```

Явное объявление · строки 519–519

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623454"></a>

## boost::beast::http::message::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 522 · prototype

```
message & boost::beast::http::message::operator =(message &&)
```

Явное объявление · строки 522–522

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623455"></a>

## boost::beast::http::message::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 525 · prototype

```
message & boost::beast::http::message::operator =(message const &)
```

Явное объявление · строки 525–525

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1623456"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 536 · prototype

```
boost::beast::http::message::message(header_type && h,BodyArgs &&...body_args)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623256)

<a id="sym-1623457"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 547 · prototype

```
boost::beast::http::message::message(header_type const & h,BodyArgs &&...body_args)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623257)

<a id="sym-1623458"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 560 · prototype

```
boost::beast::http::message::message(verb method,string_view target,unsigned version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623459"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 565 · prototype

```
boost::beast::http::message::message(verb method,string_view target,Version version)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623258)

<a id="sym-1623460"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 582 · prototype

```
boost::beast::http::message::message(verb method,string_view target,unsigned version,BodyArg && body_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623461"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 588 · prototype

```
boost::beast::http::message::message(verb method,string_view target,Version version,BodyArg && body_arg)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623259)

<a id="sym-1623462"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 608 · prototype

```
boost::beast::http::message::message(verb method,string_view target,unsigned version,BodyArg && body_arg,FieldsArg && fields_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623463"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 614 · prototype

```
boost::beast::http::message::message(verb method,string_view target,Version version,BodyArg && body_arg,FieldsArg && fields_arg)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623260)

<a id="sym-1623464"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 627 · prototype

```
boost::beast::http::message::message(status result,unsigned version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623465"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 632 · prototype

```
boost::beast::http::message::message(status result,Version version)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623261)

<a id="sym-1623466"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 647 · prototype

```
boost::beast::http::message::message(status result,unsigned version,BodyArg && body_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623467"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 652 · prototype

```
boost::beast::http::message::message(status result,Version version,BodyArg && body_arg)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623262)

<a id="sym-1623468"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 669 · prototype

```
boost::beast::http::message::message(status result,unsigned version,BodyArg && body_arg,FieldsArg && fields_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623469"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 675 · prototype

```
boost::beast::http::message::message(status result,Version version,BodyArg && body_arg,FieldsArg && fields_arg)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623263)

<a id="sym-1623470"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 684 · prototype

```
boost::beast::http::message::message(std::piecewise_construct_t)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623264)

<a id="sym-1623471"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 692 · prototype

```
boost::beast::http::message::message(std::piecewise_construct_t,std::tuple<BodyArgs...> body_args)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623265)

Комментарий исходника

```
Construct a message.

@param body_args A tuple forwarded as a parameter
pack to the body constructor.
```

<a id="sym-1623472"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 704 · prototype

```
boost::beast::http::message::message(std::piecewise_construct_t,std::tuple<BodyArgs...> body_args,std::tuple<FieldsArgs...> fields_args)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623266)

Комментарий исходника

```
Construct a message.

@param body_args A tuple forwarded as a parameter
pack to the body constructor.

@param fields_args A tuple forwarded as a parameter
pack to the `Fields` constructor.
```

<a id="sym-1623473"></a>

## boost::beast::http::message::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 710 · function

```
header_type const & boost::beast::http::message::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 710–713

```
712 Возвращает *this
```

<a id="sym-1623474"></a>

## boost::beast::http::message::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 717 · function

```
header_type & boost::beast::http::message::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 717–720

```
719 Возвращает *this
```

<a id="sym-1623475"></a>

## boost::beast::http::message::chunked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 724 · function

```
bool boost::beast::http::message::chunked() const
```

Возвращает результат this->get_chunked_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–727

```
726 Возвращает this->get_chunked_impl()
```

<a id="sym-1623476"></a>

## boost::beast::http::message::chunked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 741 · prototype

```
void boost::beast::http::message::chunked(bool value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623267)

<a id="sym-1623477"></a>

## boost::beast::http::message::has_content_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 750 · function

```
bool boost::beast::http::message::has_content_length() const
```

Возвращает результат this->has_content_length_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает this->has_content_length_impl()
```

<a id="sym-1623478"></a>

## boost::beast::http::message::content_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 770 · prototype

```
void boost::beast::http::message::content_length(boost::optional<std::uint64_t> const & value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623268)

<a id="sym-1623479"></a>

## boost::beast::http::message::keep_alive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 779 · function

```
bool boost::beast::http::message::keep_alive() const
```

AST · строки 779–782

```
781 Возвращает this->get_keep_alive_impl(this->version())
```

<a id="sym-1623480"></a>

## boost::beast::http::message::keep_alive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 795 · function

```
void boost::beast::http::message::keep_alive(bool value)
```

AST · строки 795–798

```
797 Вызывает this->set_keep_alive_impl(this->version(), value)
```

<a id="sym-1623481"></a>

## boost::beast::http::message::need_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 823 · function

```
bool boost::beast::http::message::need_eof() const
```

Возвращает результат need_eof с аргументами typename header_type::is_request{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 823–826

```
825 Возвращает need_eof(typename header_type::is_request{})
```

<a id="sym-1623482"></a>

## boost::beast::http::message::payload_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 841 · prototype

```
boost::optional<std::uint64_t> boost::beast::http::message::payload_size() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623269)

<a id="sym-1623483"></a>

## boost::beast::http::message::prepare_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 865 · function

```
void boost::beast::http::message::prepare_payload()
```

AST с фрагментами · строки 865–868

```
867 Вложенное определение — prepare_payload(typename header_type::is_request{}
867 Фрагмент с неоднозначным синтаксисом — )
867 Операция — ;
```

<a id="sym-1623484"></a>

## boost::beast::http::message::body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 876 · function

```
body_type::value_type & boost::beast::http::message::body()
```

AST · строки 876–880

```
878 Возвращает this->boost::empty_value< typename Body::value_type>::get()
```

<a id="sym-1623485"></a>

## boost::beast::http::message::body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 888 · function

```
body_type::value_type && boost::beast::http::message::body()
```

AST · строки 888–893

```
890 Возвращает std::move( this->boost::empty_value< typename Body::value_type>::get())
```

<a id="sym-1623486"></a>

## boost::beast::http::message::body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 901 · function

```
body_type::value_type const & boost::beast::http::message::body() const
```

AST · строки 901–905

```
903 Возвращает this->boost::empty_value< typename Body::value_type>::get()
```

<a id="sym-1623487"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 914 · function

```
boost::beast::http::message::message(std::piecewise_construct_t,std::tuple<BodyArgs...> & body_args,mp11::index_sequence<IBodyArgs...>)
```

AST · строки 914–924

```
918 Инициализирует — : boost::empty_value< typename Body::value_type>(boost::empty_init_t(), std::forward<BodyArgs>( std::get<IBodyArgs>(body_args))...)
923 Вызывает boost::ignore_unused(body_args)
```

<a id="sym-1623488"></a>

## boost::beast::http::message::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 931 · function

```
boost::beast::http::message::message(std::piecewise_construct_t,std::tuple<BodyArgs...> & body_args,std::tuple<FieldsArgs...> & fields_args,mp11::index_sequence<IBodyArgs...>,mp11::index_sequence<IFieldsArgs...>)
```

AST · строки 931–946

```
937 Инициализирует — : header_type(std::forward<FieldsArgs>( std::get<IFieldsArgs>(fields_args))...) , boost::empty_value< typename Body::value_type>(boost::empty_init_t(), std::forward<BodyArgs>( std::get<IBodyArgs>(body_args))...)
944 Вызывает boost::ignore_unused(body_args)
945 Вызывает boost::ignore_unused(fields_args)
```

<a id="sym-1623489"></a>

## boost::beast::http::message::need_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 949 · function

```
bool boost::beast::http::message::need_eof(std::true_type) const
```

AST · строки 949–952

```
951 Возвращает ! keep_alive()
```

<a id="sym-1623490"></a>

## boost::beast::http::message::need_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 955 · prototype

```
bool boost::beast::http::message::need_eof(std::false_type) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623270)

<a id="sym-1623491"></a>

## boost::beast::http::message::payload_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 958 · function

```
boost::optional<std::uint64_t> boost::beast::http::message::payload_size(std::true_type) const
```

AST · строки 958–961

```
960 Возвращает Body::size(this->body())
```

<a id="sym-1623492"></a>

## boost::beast::http::message::payload_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 964 · function

```
boost::optional<std::uint64_t> boost::beast::http::message::payload_size(std::false_type) const
```

AST · строки 964–967

```
966 Возвращает boost::none
```

<a id="sym-1623493"></a>

## boost::beast::http::message::prepare_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 970 · prototype

```
void boost::beast::http::message::prepare_payload(std::true_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623271)

<a id="sym-1623494"></a>

## boost::beast::http::message::prepare_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 973 · prototype

```
void boost::beast::http::message::prepare_payload(std::false_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623272)

<a id="sym-1623495"></a>

## boost::beast::http::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 996 · prototype

```
void boost::beast::http::swap(header<isRequest,Fields> & m1,header<isRequest,Fields> & m2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623496"></a>

## boost::beast::http::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message.hpp, строка 1008 · prototype

```
void boost::beast::http::swap(message<isRequest,Body,Fields> & m1,message<isRequest,Body,Fields> & m2)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623273)

<a id="sym-1623497"></a>

## boost::beast::http::message_generator::message_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 51 · prototype

```
boost::beast::http::message_generator::message_generator(http::message<isRequest,Body,Fields> &&)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623274)

<a id="sym-1623498"></a>

## boost::beast::http::message_generator::is_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 54 · function

```
bool boost::beast::http::message_generator::is_done() const
```

Возвращает результат impl_->is_done без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает impl_->is_done()
```

<a id="sym-1623499"></a>

## boost::beast::http::message_generator::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 60 · function

```
const_buffers_type boost::beast::http::message_generator::prepare(error_code & ec)
```

Возвращает результат impl_->prepare с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает impl_->prepare(ec)
```

<a id="sym-1623500"></a>

## boost::beast::http::message_generator::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 67 · function

```
void boost::beast::http::message_generator::consume(std::size_t n)
```

Передаёт управление impl_->consume с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает impl_->consume(n)
```

<a id="sym-1623501"></a>

## boost::beast::http::message_generator::keep_alive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 74 · function

```
bool boost::beast::http::message_generator::keep_alive() const
```

Возвращает результат impl_->keep_alive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает impl_->keep_alive()
```

<a id="sym-1623502"></a>

## boost::beast::http::message_generator::impl_base::~impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 82 · prototype

```
boost::beast::http::message_generator::impl_base::~impl_base()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623503"></a>

## boost::beast::http::message_generator::impl_base::is_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 83 · prototype

```
bool boost::beast::http::message_generator::impl_base::is_done()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1623504"></a>

## boost::beast::http::message_generator::impl_base::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 84 · prototype

```
const_buffers_type boost::beast::http::message_generator::impl_base::prepare(error_code & ec)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1623505"></a>

## boost::beast::http::message_generator::impl_base::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 85 · prototype

```
void boost::beast::http::message_generator::impl_base::consume(std::size_t n)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1623506"></a>

## boost::beast::http::message_generator::impl_base::keep_alive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/message_generator.hpp, строка 86 · prototype

```
bool boost::beast::http::message_generator::impl_base::keep_alive() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1623507"></a>

## boost::beast::http::parser::~parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 92 · prototype

```
boost::beast::http::parser::~parser()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623508"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 95 · prototype

```
boost::beast::http::parser::parser(parser const &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1623509"></a>

## boost::beast::http::parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 98 · prototype

```
parser & boost::beast::http::parser::operator =(parser const &)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1623510"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 101 · prototype

```
boost::beast::http::parser::parser(parser && other)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1623511"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 104 · prototype

```
boost::beast::http::parser::parser()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623281)

Комментарий исходника

```
Constructor
```

<a id="sym-1623512"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 118 · prototype

```
boost::beast::http::parser::parser(Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623513"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 125 · prototype

```
boost::beast::http::parser::parser(Arg1 && arg1,ArgN &&...argn)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623282)

<a id="sym-1623514"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 167 · prototype

```
boost::beast::http::parser::parser(parser<isRequest,OtherBody,Allocator> && parser,Args &&...args)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623283)

<a id="sym-1623515"></a>

## boost::beast::http::parser::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 176 · function

```
value_type const & boost::beast::http::parser::get() const
```

AST · строки 176–179

```
178 Возвращает m_
```

<a id="sym-1623516"></a>

## boost::beast::http::parser::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 187 · function

```
value_type & boost::beast::http::parser::get()
```

AST · строки 187–190

```
189 Возвращает m_
```

<a id="sym-1623517"></a>

## boost::beast::http::parser::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 203 · function

```
value_type boost::beast::http::parser::release()
```

AST · строки 203–208

```
205 Операция — static_assert(std::is_move_constructible<decltype(m_)>::value, "MoveConstructible requirements not met");
207 Возвращает std::move(m_)
```

<a id="sym-1623518"></a>

## boost::beast::http::parser::on_chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 246 · function

```
void boost::beast::http::parser::on_chunk_header(Callback & cb)
```

AST · строки 246–256

```
250 Вызывает BOOST_STATIC_ASSERT(! std::is_const<Callback>::value)
253 Вызывает BOOST_ASSERT(! rd_inited_)
255 Записывает в cb_h_ значение std::ref(cb)
```

<a id="sym-1623519"></a>

## boost::beast::http::parser::on_chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 294 · function

```
void boost::beast::http::parser::on_chunk_body(Callback & cb)
```

AST · строки 294–304

```
298 Вызывает BOOST_STATIC_ASSERT(! std::is_const<Callback>::value)
301 Вызывает BOOST_ASSERT(! rd_inited_)
303 Записывает в cb_b_ значение std::ref(cb)
```

<a id="sym-1623520"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 307 · prototype

```
boost::beast::http::parser::parser(std::true_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623521"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 308 · prototype

```
boost::beast::http::parser::parser(std::false_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623522"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 313 · prototype

```
boost::beast::http::parser::parser(std::true_type,parser<isRequest,OtherBody,Allocator> && parser,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623523"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 321 · prototype

```
boost::beast::http::parser::parser(std::false_type,parser<isRequest,OtherBody,Allocator> && parser,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623524"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 331 · prototype

```
boost::beast::http::parser::parser(Arg1 && arg1,std::true_type,ArgN &&...argn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623525"></a>

## boost::beast::http::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 338 · prototype

```
boost::beast::http::parser::parser(Arg1 && arg1,std::false_type,ArgN &&...argn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623526"></a>

## boost::beast::http::parser::on_request_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 341 · function

```
void boost::beast::http::parser::on_request_impl(verb method,string_view method_str,string_view target,int version,error_code & ec,std::true_type)
```

AST · строки 341–369

```
355 Вызывает BOOST_ASSERT(! used_)
356 Если (used_)
358   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::stale_parser)
359   Завершает вызов без значения
361 Записывает в used_ значение true
363 Вызывает m_.target(target)
364 Если (method != verb::unknown)
365   Вызывает m_.method(method)
366 Иначе
367   Вызывает m_.method_string(method_str)
368 Вызывает m_.version(version)
```

<a id="sym-1623527"></a>

## boost::beast::http::parser::on_request_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 372 · function

```
void boost::beast::http::parser::on_request_impl(verb,string_view,string_view,int,error_code &,std::false_type)
```

AST · строки 372–376

```
375 Пустое тело функции.
```

<a id="sym-1623528"></a>

## boost::beast::http::parser::on_request_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 379 · function

```
void boost::beast::http::parser::on_request_impl(verb method,string_view method_str,string_view target,int version,error_code & ec)
```

Передаёт управление this->on_request_impl с аргументами  method, method_str, target, version, ec, std::integral_constant<bool, isRequest>{}. Сам вызов записан как отдельная инструкция.

AST · строки 379–389

```
386 Вызывает this->on_request_impl( method, method_str, target, version, ec, std::integral_constant<bool, isRequest>{})
```

<a id="sym-1623529"></a>

## boost::beast::http::parser::on_response_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 392 · function

```
void boost::beast::http::parser::on_response_impl(int code,string_view reason,int version,error_code & ec,std::true_type)
```

AST · строки 392–416

```
405 Вызывает BOOST_ASSERT(! used_)
406 Если (used_)
408   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::stale_parser)
409   Завершает вызов без значения
411 Записывает в used_ значение true
413 Вызывает m_.result(code)
414 Вызывает m_.version(version)
415 Вызывает m_.reason(reason)
```

<a id="sym-1623530"></a>

## boost::beast::http::parser::on_response_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 419 · function

```
void boost::beast::http::parser::on_response_impl(int,string_view,int,error_code &,std::false_type)
```

AST · строки 419–423

```
422 Пустое тело функции.
```

<a id="sym-1623531"></a>

## boost::beast::http::parser::on_response_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 426 · function

```
void boost::beast::http::parser::on_response_impl(int code,string_view reason,int version,error_code & ec)
```

Передаёт управление this->on_response_impl с аргументами  code, reason, version, ec, std::integral_constant<bool, ! isRequest>{}. Сам вызов записан как отдельная инструкция.

AST · строки 426–435

```
432 Вызывает this->on_response_impl( code, reason, version, ec, std::integral_constant<bool, ! isRequest>{})
```

<a id="sym-1623532"></a>

## boost::beast::http::parser::on_field_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 438 · function

```
void boost::beast::http::parser::on_field_impl(field name,string_view name_string,string_view value,error_code & ec)
```

Передаёт управление m_.insert с аргументами name, name_string, value, ec. Сам вызов записан как отдельная инструкция.

AST · строки 438–445

```
444 Вызывает m_.insert(name, name_string, value, ec)
```

<a id="sym-1623533"></a>

## boost::beast::http::parser::on_header_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 448 · function

```
void boost::beast::http::parser::on_header_impl(error_code & ec)
```

AST · строки 448–451

```
450 Записывает в ec значение {}
```

<a id="sym-1623534"></a>

## boost::beast::http::parser::on_body_init_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 454 · function

```
void boost::beast::http::parser::on_body_init_impl(boost::optional<std::uint64_t> const & content_length,error_code & ec)
```

AST · строки 454–460

```
458 Вызывает rd_.init(content_length, ec)
459 Записывает в rd_inited_ значение true
```

<a id="sym-1623535"></a>

## boost::beast::http::parser::on_body_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 463 · function

```
std::size_t boost::beast::http::parser::on_body_impl(string_view body,error_code & ec)
```

AST · строки 463–469

```
467 Возвращает rd_.put(net::buffer( body.data(), body.size()), ec)
```

<a id="sym-1623536"></a>

## boost::beast::http::parser::on_chunk_header_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 472 · function

```
void boost::beast::http::parser::on_chunk_header_impl(std::uint64_t size,string_view extensions,error_code & ec)
```

AST · строки 472–479

```
477 Если (cb_h_)
478   Возвращает cb_h_(size, extensions, ec)
```

<a id="sym-1623537"></a>

## boost::beast::http::parser::on_chunk_body_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 482 · function

```
std::size_t boost::beast::http::parser::on_chunk_body_impl(std::uint64_t remain,string_view body,error_code & ec)
```

AST · строки 482–491

```
487 Если (cb_b_)
488   Возвращает cb_b_(remain, body, ec)
489 Возвращает rd_.put(net::buffer( body.data(), body.size()), ec)
```

<a id="sym-1623538"></a>

## boost::beast::http::parser::on_finish_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/parser.hpp, строка 494 · function

```
void boost::beast::http::parser::on_finish_impl(error_code & ec)
```

Передаёт управление rd_.finish с аргументами ec. Сам вызов записан как отдельная инструкция.

AST · строки 494–498

```
497 Вызывает rd_.finish(ec)
```

<a id="sym-1623539"></a>

## boost::beast::http::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 74 · prototype

```
std::size_t boost::beast::http::read_some(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623297)

<a id="sym-1623540"></a>

## boost::beast::http::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 127 · prototype

```
std::size_t boost::beast::http::read_some(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623298)

<a id="sym-1623541"></a>

## boost::beast::http::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 213 · prototype

```
ReadHandler boost::beast::http::async_read_some(AsyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,ReadHandler && handler=net::default_completion_token_t<executor_type<AsyncReadStream>>{})
```

[Разбор связанной реализации](symbols-1624.md#sym-1623299)

<a id="sym-1623542"></a>

## boost::beast::http::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 273 · prototype

```
std::size_t boost::beast::http::read_header(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623300)

<a id="sym-1623543"></a>

## boost::beast::http::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 328 · prototype

```
std::size_t boost::beast::http::read_header(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623301)

<a id="sym-1623544"></a>

## boost::beast::http::async_read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 416 · prototype

```
ReadHandler boost::beast::http::async_read_header(AsyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,ReadHandler && handler=net::default_completion_token_t<executor_type<AsyncReadStream>>{})
```

[Разбор связанной реализации](symbols-1624.md#sym-1623302)

<a id="sym-1623545"></a>

## boost::beast::http::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 476 · prototype

```
std::size_t boost::beast::http::read(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623303)

<a id="sym-1623546"></a>

## boost::beast::http::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 531 · prototype

```
std::size_t boost::beast::http::read(SyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623304)

<a id="sym-1623547"></a>

## boost::beast::http::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 619 · prototype

```
ReadHandler boost::beast::http::async_read(AsyncReadStream & stream,DynamicBuffer & buffer,basic_parser<isRequest> & parser,ReadHandler && handler=net::default_completion_token_t<executor_type<AsyncReadStream>>{})
```

[Разбор связанной реализации](symbols-1624.md#sym-1623305)

<a id="sym-1623548"></a>

## boost::beast::http::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 682 · prototype

```
std::size_t boost::beast::http::read(SyncReadStream & stream,DynamicBuffer & buffer,message<isRequest,Body,basic_fields<Allocator>> & msg)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623306)

<a id="sym-1623549"></a>

## boost::beast::http::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 740 · prototype

```
std::size_t boost::beast::http::read(SyncReadStream & stream,DynamicBuffer & buffer,message<isRequest,Body,basic_fields<Allocator>> & msg,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623307)

<a id="sym-1623550"></a>

## boost::beast::http::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/read.hpp, строка 831 · prototype

```
ReadHandler boost::beast::http::async_read(AsyncReadStream & stream,DynamicBuffer & buffer,message<isRequest,Body,basic_fields<Allocator>> & msg,ReadHandler && handler=net::default_completion_token_t<executor_type<AsyncReadStream>>{})
```

[Разбор связанной реализации](symbols-1624.md#sym-1623308)

<a id="sym-1623551"></a>

## boost::beast::http::param_list::param_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 75 · prototype

```
boost::beast::http::param_list::param_list()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623552"></a>

## boost::beast::http::param_list::param_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 83 · function

```
boost::beast::http::param_list::param_list(string_view s)
```

AST · строки 83–86

```
84 Инициализирует — : s_(s)
85 Пустое тело функции.
```

<a id="sym-1623553"></a>

## boost::beast::http::param_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 89 · prototype

```
const_iterator boost::beast::http::param_list::begin() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623319)

Комментарий исходника

```
Return a const iterator to the beginning of the list
```

<a id="sym-1623554"></a>

## boost::beast::http::param_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 92 · prototype

```
const_iterator boost::beast::http::param_list::end() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623320)

Комментарий исходника

```
Return a const iterator to the end of the list
```

<a id="sym-1623555"></a>

## boost::beast::http::param_list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 95 · prototype

```
const_iterator boost::beast::http::param_list::cbegin() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623321)

Комментарий исходника

```
Return a const iterator to the beginning of the list
```

<a id="sym-1623556"></a>

## boost::beast::http::param_list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 98 · prototype

```
const_iterator boost::beast::http::param_list::cend() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623322)

Комментарий исходника

```
Return a const iterator to the end of the list
```

<a id="sym-1623557"></a>

## boost::beast::http::ext_list::ext_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 169 · function

```
boost::beast::http::ext_list::ext_list(string_view s)
```

AST · строки 169–172

```
170 Инициализирует — : s_(s)
171 Пустое тело функции.
```

<a id="sym-1623558"></a>

## boost::beast::http::ext_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 175 · prototype

```
const_iterator boost::beast::http::ext_list::begin() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623332)

Комментарий исходника

```
Return a const iterator to the beginning of the list
```

<a id="sym-1623559"></a>

## boost::beast::http::ext_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 178 · prototype

```
const_iterator boost::beast::http::ext_list::end() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623333)

Комментарий исходника

```
Return a const iterator to the end of the list
```

<a id="sym-1623560"></a>

## boost::beast::http::ext_list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 181 · prototype

```
const_iterator boost::beast::http::ext_list::cbegin() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623334)

Комментарий исходника

```
Return a const iterator to the beginning of the list
```

<a id="sym-1623561"></a>

## boost::beast::http::ext_list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 184 · prototype

```
const_iterator boost::beast::http::ext_list::cend() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623335)

Комментарий исходника

```
Return a const iterator to the end of the list
```

<a id="sym-1623562"></a>

## boost::beast::http::ext_list::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 195 · prototype

```
BOOST_BEAST_DECL const_iterator boost::beast::http::ext_list::find(string_view const & s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-1624.md#sym-1623356)

<a id="sym-1623563"></a>

## boost::beast::http::ext_list::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 203 · prototype

```
BOOST_BEAST_DECL bool boost::beast::http::ext_list::exists(string_view const & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623564"></a>

## boost::beast::http::token_list::token_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 257 · function

```
boost::beast::http::token_list::token_list(string_view s)
```

AST · строки 257–260

```
258 Инициализирует — : s_(s)
259 Пустое тело функции.
```

<a id="sym-1623565"></a>

## boost::beast::http::token_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 263 · prototype

```
const_iterator boost::beast::http::token_list::begin() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623345)

Комментарий исходника

```
Return a const iterator to the beginning of the list
```

<a id="sym-1623566"></a>

## boost::beast::http::token_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 266 · prototype

```
const_iterator boost::beast::http::token_list::end() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623346)

Комментарий исходника

```
Return a const iterator to the end of the list
```

<a id="sym-1623567"></a>

## boost::beast::http::token_list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 269 · prototype

```
const_iterator boost::beast::http::token_list::cbegin() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623347)

Комментарий исходника

```
Return a const iterator to the beginning of the list
```

<a id="sym-1623568"></a>

## boost::beast::http::token_list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 272 · prototype

```
const_iterator boost::beast::http::token_list::cend() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623348)

Комментарий исходника

```
Return a const iterator to the end of the list
```

<a id="sym-1623569"></a>

## boost::beast::http::token_list::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 280 · prototype

```
BOOST_BEAST_DECL bool boost::beast::http::token_list::exists(string_view const & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623570"></a>

## boost::beast::http::validate_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/rfc7230.hpp, строка 320 · prototype

```
bool boost::beast::http::validate_list(detail::basic_parsed_list<Policy> const & list)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623349)

<a id="sym-1623571"></a>

## boost::beast::http::serializer::fwrinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 118 · prototype

```
void boost::beast::http::serializer::fwrinit(std::true_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623361)

<a id="sym-1623572"></a>

## boost::beast::http::serializer::fwrinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 119 · prototype

```
void boost::beast::http::serializer::fwrinit(std::false_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623362)

<a id="sym-1623573"></a>

## boost::beast::http::serializer::do_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 123 · prototype

```
void boost::beast::http::serializer::do_visit(error_code & ec,Visit & visit)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623363)

<a id="sym-1623574"></a>

## boost::beast::http::serializer::serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 212 · prototype

```
boost::beast::http::serializer::serializer(serializer &&)
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623575"></a>

## boost::beast::http::serializer::serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 223 · prototype

```
boost::beast::http::serializer::serializer(serializer const &)
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623576"></a>

## boost::beast::http::serializer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 226 · prototype

```
serializer & boost::beast::http::serializer::operator =(serializer const &)
```

Явное объявление · строки 226–226

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1623577"></a>

## boost::beast::http::serializer::serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 243 · prototype

```
boost::beast::http::serializer::serializer(value_type & msg)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623364)

<a id="sym-1623578"></a>

## boost::beast::http::serializer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 247 · function

```
value_type & boost::beast::http::serializer::get()
```

AST · строки 247–250

```
249 Возвращает m_
```

<a id="sym-1623579"></a>

## boost::beast::http::serializer::limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 254 · function

```
std::size_t boost::beast::http::serializer::limit()
```

AST · строки 254–257

```
256 Возвращает limit_
```

<a id="sym-1623580"></a>

## boost::beast::http::serializer::limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 271 · function

```
void boost::beast::http::serializer::limit(std::size_t limit)
```

AST · строки 271–275

```
273 Записывает в limit_ значение limit > 0 ? limit : (std::numeric_limits<std::size_t>::max)()
```

<a id="sym-1623581"></a>

## boost::beast::http::serializer::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 280 · function

```
bool boost::beast::http::serializer::split()
```

AST · строки 280–283

```
282 Возвращает split_
```

<a id="sym-1623582"></a>

## boost::beast::http::serializer::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 293 · function

```
void boost::beast::http::serializer::split(bool v)
```

Выполняет присваивание split_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 293–296

```
295 Записывает в split_ значение v
```

<a id="sym-1623583"></a>

## boost::beast::http::serializer::is_header_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 304 · function

```
bool boost::beast::http::serializer::is_header_done()
```

AST · строки 304–307

```
306 Возвращает header_done_
```

<a id="sym-1623584"></a>

## boost::beast::http::serializer::is_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 316 · function

```
bool boost::beast::http::serializer::is_done() const
```

Результат определяет оператор == для левого операнда s_ и правого операнда do_complete.

AST · строки 316–319

```
318 Возвращает s_ == do_complete
```

<a id="sym-1623585"></a>

## boost::beast::http::serializer::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 347 · prototype

```
void boost::beast::http::serializer::next(error_code & ec,Visit && visit)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623365)

<a id="sym-1623586"></a>

## boost::beast::http::serializer::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 364 · prototype

```
void boost::beast::http::serializer::consume(std::size_t n)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623366)

<a id="sym-1623587"></a>

## boost::beast::http::serializer::writer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/serializer.hpp, строка 377 · function

```
writer & boost::beast::http::serializer::writer_impl()
```

AST · строки 377–380

```
379 Возвращает wr_
```

<a id="sym-1623588"></a>

## boost::beast::http::span_body::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/span_body.hpp, строка 62 · function

```
std::uint64_t boost::beast::http::span_body::size(value_type const & body)
```

Возвращает результат body.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает body.size()
```

<a id="sym-1623589"></a>

## boost::beast::http::span_body::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/span_body.hpp, строка 81 · function

```
boost::beast::http::span_body::reader::reader(header<isRequest,Fields> &,value_type & b)
```

AST · строки 81–84

```
82 Инициализирует — : body_(b)
83 Пустое тело функции.
```

<a id="sym-1623590"></a>

## boost::beast::http::span_body::reader::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/span_body.hpp, строка 87 · function

```
void boost::beast::http::span_body::reader::init(boost::optional<std::uint64_t> const & length,error_code & ec)
```

AST · строки 87–96

```
90 Если (length && *length > body_.size())
92   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::buffer_overflow)
93   Завершает вызов без значения
95 Записывает в ec значение {}
```

<a id="sym-1623591"></a>

## boost::beast::http::span_body::reader::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/span_body.hpp, строка 100 · function

```
std::size_t boost::beast::http::span_body::reader::put(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 100–116

```
103 Объявляет — auto const n = buffer_bytes(buffers);
104 Объявляет — auto const len = body_.size();
105 Если (n > len)
107   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::buffer_overflow)
108   Возвращает 0
110 Записывает в ec значение {}
111 Вызывает net::buffer_copy(net::buffer( body_.data(), n), buffers)
113 Записывает в body_ значение value_type{ body_.data() + n, body_.size() - n}
115 Возвращает n
```

<a id="sym-1623592"></a>

## boost::beast::http::span_body::reader::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/span_body.hpp, строка 119 · function

```
void boost::beast::http::span_body::reader::finish(error_code & ec)
```

AST · строки 119–122

```
121 Записывает в ec значение {}
```

<a id="sym-1623593"></a>

## boost::beast::http::span_body::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/span_body.hpp, строка 143 · function

```
boost::beast::http::span_body::writer::writer(header<isRequest,Fields> const &,value_type const & b)
```

AST · строки 143–146

```
144 Инициализирует — : body_(b)
145 Пустое тело функции.
```

<a id="sym-1623594"></a>

## boost::beast::http::span_body::writer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/span_body.hpp, строка 149 · function

```
void boost::beast::http::span_body::writer::init(error_code & ec)
```

AST · строки 149–152

```
151 Записывает в ec значение {}
```

<a id="sym-1623595"></a>

## boost::beast::http::span_body::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/span_body.hpp, строка 155 · function

```
boost::optional<std::pair<const_buffers_type,bool>> boost::beast::http::span_body::writer::get(error_code & ec)
```

AST · строки 155–163

```
157 Записывает в ec значение {}
158 Возвращает {{ { body_.data(), body_.size() * sizeof(typename value_type::value_type)}, false}}
```

<a id="sym-1623596"></a>

## boost::beast::http::int_to_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/status.hpp, строка 138 · prototype

```
BOOST_BEAST_DECL status boost::beast::http::int_to_status(unsigned v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623597"></a>

## boost::beast::http::to_status_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/status.hpp, строка 149 · prototype

```
BOOST_BEAST_DECL status_class boost::beast::http::to_status_class(unsigned v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623598"></a>

## boost::beast::http::to_status_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/status.hpp, строка 159 · prototype

```
BOOST_BEAST_DECL status_class boost::beast::http::to_status_class(status v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623599"></a>

## boost::beast::http::obsolete_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/status.hpp, строка 167 · prototype

```
BOOST_BEAST_DECL string_view boost::beast::http::obsolete_reason(status v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623600"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/status.hpp, строка 172 · prototype

```
BOOST_BEAST_DECL std::ostream & boost::beast::http::operator <<(std::ostream &,status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623601"></a>

## boost::beast::http::basic_string_body::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/string_body.hpp, строка 73 · function

```
std::uint64_t boost::beast::http::basic_string_body::size(value_type const & body)
```

Возвращает результат body.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает body.size()
```

<a id="sym-1623602"></a>

## boost::beast::http::basic_string_body::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/string_body.hpp, строка 92 · function

```
boost::beast::http::basic_string_body::reader::reader(header<isRequest,Fields> &,value_type & b)
```

AST · строки 92–95

```
93 Инициализирует — : body_(b)
94 Пустое тело функции.
```

<a id="sym-1623603"></a>

## boost::beast::http::basic_string_body::reader::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/string_body.hpp, строка 98 · function

```
void boost::beast::http::basic_string_body::reader::init(boost::optional<std::uint64_t> const & length,error_code & ec)
```

AST · строки 98–111

```
101 Если (length)
103   Если (*length > body_.max_size())
105     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::buffer_overflow)
106     Завершает вызов без значения
108   Вызывает body_.reserve(beast::detail::clamp(*length))
110 Записывает в ec значение {}
```

<a id="sym-1623604"></a>

## boost::beast::http::basic_string_body::reader::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/string_body.hpp, строка 115 · function

```
std::size_t boost::beast::http::basic_string_body::reader::put(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 115–136

```
118 Объявляет — auto const extra = buffer_bytes(buffers);
119 Объявляет — auto const size = body_.size();
120 Если (extra > body_.max_size() - size)
122   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::buffer_overflow)
123   Возвращает 0
126 Вызывает body_.resize(size + extra)
127 Записывает в ec значение {}
128 Объявляет — CharT* dest = &body_[size];
129 Перебор — for(auto b : beast::buffers_range_ref(buffers))
131   Вызывает Traits::copy(dest, static_cast< CharT const*>(b.data()), b.size())
133   Обновляет dest операцией += с b.size()
135 Возвращает extra
```

<a id="sym-1623605"></a>

## boost::beast::http::basic_string_body::reader::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/string_body.hpp, строка 139 · function

```
void boost::beast::http::basic_string_body::reader::finish(error_code & ec)
```

AST · строки 139–142

```
141 Записывает в ec значение {}
```

<a id="sym-1623606"></a>

## boost::beast::http::basic_string_body::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/string_body.hpp, строка 163 · function

```
boost::beast::http::basic_string_body::writer::writer(header<isRequest,Fields> const &,value_type const & b)
```

AST · строки 163–166

```
164 Инициализирует — : body_(b)
165 Пустое тело функции.
```

<a id="sym-1623607"></a>

## boost::beast::http::basic_string_body::writer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/string_body.hpp, строка 169 · function

```
void boost::beast::http::basic_string_body::writer::init(error_code & ec)
```

AST · строки 169–172

```
171 Записывает в ec значение {}
```

<a id="sym-1623608"></a>

## boost::beast::http::basic_string_body::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/string_body.hpp, строка 175 · function

```
boost::optional<std::pair<const_buffers_type,bool>> boost::beast::http::basic_string_body::writer::get(error_code & ec)
```

AST · строки 175–180

```
177 Записывает в ec значение {}
178 Возвращает {{const_buffers_type{ body_.data(), body_.size()}, false}}
```

<a id="sym-1623609"></a>

## boost::beast::http::vector_body::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/vector_body.hpp, строка 63 · function

```
std::uint64_t boost::beast::http::vector_body::size(value_type const & body)
```

Возвращает результат body.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает body.size()
```

<a id="sym-1623610"></a>

## boost::beast::http::vector_body::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/vector_body.hpp, строка 82 · function

```
boost::beast::http::vector_body::reader::reader(header<isRequest,Fields> &,value_type & b)
```

AST · строки 82–85

```
83 Инициализирует — : body_(b)
84 Пустое тело функции.
```

<a id="sym-1623611"></a>

## boost::beast::http::vector_body::reader::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/vector_body.hpp, строка 88 · function

```
void boost::beast::http::vector_body::reader::init(boost::optional<std::uint64_t> const & length,error_code & ec)
```

AST · строки 88–101

```
91 Если (length)
93   Если (*length > body_.max_size())
95     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::buffer_overflow)
96     Завершает вызов без значения
98   Вызывает body_.reserve(beast::detail::clamp(*length))
100 Записывает в ec значение {}
```

<a id="sym-1623612"></a>

## boost::beast::http::vector_body::reader::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/vector_body.hpp, строка 105 · function

```
std::size_t boost::beast::http::vector_body::reader::put(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 105–120

```
108 Объявляет — auto const n = buffer_bytes(buffers);
109 Объявляет — auto const len = body_.size();
110 Если (n > body_.max_size() - len)
112   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::buffer_overflow)
113   Возвращает 0
116 Вызывает body_.resize(len + n)
117 Записывает в ec значение {}
118 Возвращает net::buffer_copy(net::buffer( &body_[0] + len, n), buffers)
```

<a id="sym-1623613"></a>

## boost::beast::http::vector_body::reader::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/vector_body.hpp, строка 123 · function

```
void boost::beast::http::vector_body::reader::finish(error_code & ec)
```

AST · строки 123–126

```
125 Записывает в ec значение {}
```

<a id="sym-1623614"></a>

## boost::beast::http::vector_body::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/vector_body.hpp, строка 147 · function

```
boost::beast::http::vector_body::writer::writer(header<isRequest,Fields> const &,value_type const & b)
```

AST · строки 147–150

```
148 Инициализирует — : body_(b)
149 Пустое тело функции.
```

<a id="sym-1623615"></a>

## boost::beast::http::vector_body::writer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/vector_body.hpp, строка 153 · function

```
void boost::beast::http::vector_body::writer::init(error_code & ec)
```

AST · строки 153–156

```
155 Записывает в ec значение {}
```

<a id="sym-1623616"></a>

## boost::beast::http::vector_body::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/vector_body.hpp, строка 159 · function

```
boost::optional<std::pair<const_buffers_type,bool>> boost::beast::http::vector_body::writer::get(error_code & ec)
```

AST · строки 159–164

```
161 Записывает в ec значение {}
162 Возвращает {{const_buffers_type{ body_.data(), body_.size()}, false}}
```

<a id="sym-1623617"></a>

## boost::beast::http::string_to_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/verb.hpp, строка 138 · prototype

```
BOOST_BEAST_DECL verb boost::beast::http::string_to_verb(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623618"></a>

## boost::beast::http::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/verb.hpp, строка 143 · prototype

```
BOOST_BEAST_DECL string_view boost::beast::http::to_string(verb v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623619"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/verb.hpp, строка 148 · function

```
std::ostream & boost::beast::http::operator <<(std::ostream & os,verb v)
```

AST · строки 148–151

```
150 Возвращает os << to_string(v)
```

<a id="sym-1623620"></a>

## boost::beast::http::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 69 · prototype

```
std::size_t boost::beast::http::write_some(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623400)

<a id="sym-1623621"></a>

## boost::beast::http::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 111 · prototype

```
std::size_t boost::beast::http::write_some(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623401)

<a id="sym-1623622"></a>

## boost::beast::http::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 185 · prototype

```
WriteHandler boost::beast::http::async_write_some(AsyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,WriteHandler && handler=net::default_completion_token_t<executor_type<AsyncWriteStream>>{})
```

[Разбор связанной реализации](symbols-1624.md#sym-1623402)

<a id="sym-1623623"></a>

## boost::beast::http::write_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 225 · prototype

```
std::size_t boost::beast::http::write_header(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623403)

<a id="sym-1623624"></a>

## boost::beast::http::write_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 260 · prototype

```
std::size_t boost::beast::http::write_header(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623404)

<a id="sym-1623625"></a>

## boost::beast::http::async_write_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 327 · prototype

```
WriteHandler boost::beast::http::async_write_header(AsyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,WriteHandler && handler=net::default_completion_token_t<executor_type<AsyncWriteStream>>{})
```

[Разбор связанной реализации](symbols-1624.md#sym-1623405)

<a id="sym-1623626"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 364 · prototype

```
std::size_t boost::beast::http::write(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623406)

<a id="sym-1623627"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 396 · prototype

```
std::size_t boost::beast::http::write(SyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623407)

<a id="sym-1623628"></a>

## boost::beast::http::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 460 · prototype

```
WriteHandler boost::beast::http::async_write(AsyncWriteStream & stream,serializer<isRequest,Body,Fields> & sr,WriteHandler && handler=net::default_completion_token_t<executor_type<AsyncWriteStream>>{})
```

[Разбор связанной реализации](symbols-1624.md#sym-1623408)

<a id="sym-1623629"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 506 · prototype

```
std::size_t boost::beast::http::write(SyncWriteStream & stream,message<isRequest,Body,Fields> & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623630"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 547 · prototype

```
std::size_t boost::beast::http::write(SyncWriteStream & stream,message<isRequest,Body,Fields> const & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623631"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 588 · prototype

```
std::size_t boost::beast::http::write(SyncWriteStream & stream,message<isRequest,Body,Fields> & msg,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623632"></a>

## boost::beast::http::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 630 · prototype

```
std::size_t boost::beast::http::write(SyncWriteStream & stream,message<isRequest,Body,Fields> const & msg,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623633"></a>

## boost::beast::http::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 697 · prototype

```
WriteHandler boost::beast::http::async_write(AsyncWriteStream & stream,message<isRequest,Body,Fields> & msg,WriteHandler && handler=net::default_completion_token_t<executor_type<AsyncWriteStream>>{} ,typename std::enable_if<is_mutable_body_writer<Body>::value>::type * =0)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623413)

<a id="sym-1623634"></a>

## boost::beast::http::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 771 · prototype

```
WriteHandler boost::beast::http::async_write(AsyncWriteStream & stream,message<isRequest,Body,Fields> const & msg,WriteHandler && handler=net::default_completion_token_t<executor_type<AsyncWriteStream>>{} ,typename std::enable_if<!is_mutable_body_writer<Body>::value>::type * =0)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623414)

<a id="sym-1623635"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 797 · prototype

```
std::ostream & boost::beast::http::operator <<(std::ostream & os,header<isRequest,Fields> const & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623636"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/write.hpp, строка 814 · prototype

```
std::ostream & boost::beast::http::operator <<(std::ostream & os,message<isRequest,Body,Fields> const & msg)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623419)

<a id="sym-1623637"></a>

## boost::beast::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/ssl/ssl_stream.hpp, строка 38 · function

```
void boost::beast::teardown(boost::beast::role_type role,ssl_stream<SyncStream> & stream,boost::system::error_code & ec)
```

AST · строки 38–46

```
44 Объявляет — using boost::beast::websocket::teardown;
45 Вызывает teardown(role, static_cast<net::ssl::stream<SyncStream>&>(stream), ec)
```

<a id="sym-1623638"></a>

## boost::beast::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/ssl/ssl_stream.hpp, строка 51 · function

```
void boost::beast::async_teardown(boost::beast::role_type role,ssl_stream<AsyncStream> & stream,TeardownHandler && handler=net::default_completion_token_t<beast::executor_type<AsyncStream>>{})
```

AST · строки 51–60

```
57 Объявляет — using boost::beast::websocket::async_teardown;
58 Вызывает async_teardown(role, static_cast<net::ssl::stream<AsyncStream>&>(stream), std::forward<TeardownHandler>(handler))
```

<a id="sym-1623639"></a>

## boost::beast::websocket::detail::decorator::vtable::move_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 81 · function

```
void boost::beast::websocket::detail::decorator::vtable::move_fn(storage &,storage &)
```

AST · строки 81–84

```
83 Пустое тело функции.
```

<a id="sym-1623640"></a>

## boost::beast::websocket::detail::decorator::vtable::destroy_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 86 · function

```
void boost::beast::websocket::detail::decorator::vtable::destroy_fn(storage &)
```

AST · строки 86–89

```
88 Пустое тело функции.
```

<a id="sym-1623641"></a>

## boost::beast::websocket::detail::decorator::vtable::invoke_req_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 91 · function

```
void boost::beast::websocket::detail::decorator::vtable::invoke_req_fn(storage &,request_type &)
```

AST · строки 91–94

```
93 Пустое тело функции.
```

<a id="sym-1623642"></a>

## boost::beast::websocket::detail::decorator::vtable::invoke_res_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 96 · function

```
void boost::beast::websocket::detail::decorator::vtable::invoke_res_fn(storage &,response_type &)
```

AST · строки 96–99

```
98 Пустое тело функции.
```

<a id="sym-1623643"></a>

## boost::beast::websocket::detail::decorator::vtable::get_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 101 · function

```
vtable const * boost::beast::websocket::detail::decorator::vtable::get_default()
```

AST · строки 101–110

```
103 Объявляет — static const vtable impl{ &move_fn, &destroy_fn, &invoke_req_fn, &invoke_res_fn };
109 Возвращает &impl
```

<a id="sym-1623644"></a>

## boost::beast::websocket::detail::decorator::maybe_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 130 · function

```
void boost::beast::websocket::detail::decorator::maybe_invoke::operator ()(T &,U &)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-1623645"></a>

## boost::beast::websocket::detail::decorator::maybe_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 140 · function

```
void boost::beast::websocket::detail::decorator::maybe_invoke::operator ()(T & t,U & u)
```

Передаёт управление t с аргументами u. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает t(u)
```

<a id="sym-1623646"></a>

## boost::beast::websocket::detail::decorator::decorator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 147 · prototype

```
boost::beast::websocket::detail::decorator::decorator()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623647"></a>

## boost::beast::websocket::detail::decorator::decorator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 148 · prototype

```
boost::beast::websocket::detail::decorator::decorator(decorator const &)
```

Явное объявление · строки 148–148

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1623648"></a>

## boost::beast::websocket::detail::decorator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 149 · prototype

```
decorator & boost::beast::websocket::detail::decorator::operator =(decorator const &)
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1623649"></a>

## boost::beast::websocket::detail::decorator::~decorator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 151 · function

```
boost::beast::websocket::detail::decorator::~decorator()
```

Передаёт управление vtable_->destroy с аргументами storage_. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает vtable_->destroy(storage_)
```

<a id="sym-1623650"></a>

## boost::beast::websocket::detail::decorator::decorator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 156 · function

```
boost::beast::websocket::detail::decorator::decorator(decorator && other)
```

AST · строки 156–162

```
157 Инициализирует — : vtable_(boost::exchange( other.vtable_, vtable::get_default()))
160 Вызывает vtable_->move( storage_, other.storage_)
```

<a id="sym-1623651"></a>

## boost::beast::websocket::detail::decorator::decorator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 169 · function

```
boost::beast::websocket::detail::decorator::decorator(F && f)
```

AST · строки 169–174

```
170 Инициализирует — : vtable_(vtable_impl< typename std::decay<F>::type>:: construct(storage_, std::forward<F>(f)))
173 Пустое тело функции.
```

<a id="sym-1623652"></a>

## boost::beast::websocket::detail::decorator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 177 · function

```
decorator & boost::beast::websocket::detail::decorator::operator =(decorator && other)
```

AST · строки 177–184

```
179 Вызывает vtable_->destroy(storage_)
180 Записывает в vtable_ значение boost::exchange( other.vtable_, vtable::get_default())
182 Вызывает vtable_->move(storage_, other.storage_)
183 Возвращает *this
```

<a id="sym-1623653"></a>

## boost::beast::websocket::detail::decorator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 187 · function

```
void boost::beast::websocket::detail::decorator::operator ()(request_type & req)
```

Передаёт управление vtable_->invoke_req с аргументами storage_, req. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает vtable_->invoke_req(storage_, req)
```

<a id="sym-1623654"></a>

## boost::beast::websocket::detail::decorator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 193 · function

```
void boost::beast::websocket::detail::decorator::operator ()(response_type & res)
```

Передаёт управление vtable_->invoke_res с аргументами storage_, res. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает vtable_->invoke_res(storage_, res)
```

<a id="sym-1623655"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 205 · function

```
vtable const * boost::beast::websocket::detail::decorator::vtable_impl::construct(storage & dst,Arg && arg)
```

AST · строки 205–210

```
207 Операция — ::new (static_cast<void*>(&dst.buf_)) F( std::forward<Arg>(arg))
209 Возвращает get()
```

<a id="sym-1623656"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 214 · function

```
void boost::beast::websocket::detail::decorator::vtable_impl::move(storage & dst,storage & src)
```

AST · строки 214–218

```
216 Объявляет — auto& f = *beast::detail::launder_cast<F*>(&src.buf_);
217 Операция — ::new (&dst.buf_) F(std::move(f))
```

<a id="sym-1623657"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 222 · function

```
void boost::beast::websocket::detail::decorator::vtable_impl::destroy(storage & dst)
```

AST · строки 222–225

```
224 Вызывает beast::detail::launder_cast<F*>(&dst.buf_)->~F()
```

<a id="sym-1623658"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::invoke_req

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 229 · function

```
void boost::beast::websocket::detail::decorator::vtable_impl::invoke_req(storage & dst,request_type & req)
```

AST · строки 229–233

```
231 Вызывает maybe_invoke<F, request_type>{}( *beast::detail::launder_cast<F*>(&dst.buf_), req)
```

<a id="sym-1623659"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::invoke_res

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 237 · function

```
void boost::beast::websocket::detail::decorator::vtable_impl::invoke_res(storage & dst,response_type & res)
```

AST · строки 237–241

```
239 Вызывает maybe_invoke<F, response_type>{}( *beast::detail::launder_cast<F*>(&dst.buf_), res)
```

<a id="sym-1623660"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 245 · function

```
vtable const * boost::beast::websocket::detail::decorator::vtable_impl::get()
```

Границы Ctags · строки 245–253

```
247 Объявляет — static constexpr vtable impl{ &move, &destroy, &invoke_req, &invoke_res};
252 Возвращает &impl
```

<a id="sym-1623661"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 262 · function

```
vtable const * boost::beast::websocket::detail::decorator::vtable_impl::construct(storage & dst,Arg && arg)
```

AST · строки 262–266

```
264 Записывает в dst.p_ значение new F(std::forward<Arg>(arg))
265 Возвращает get()
```

<a id="sym-1623662"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 270 · function

```
void boost::beast::websocket::detail::decorator::vtable_impl::move(storage & dst,storage & src)
```

Выполняет присваивание dst.p_ из src.p_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–273

```
272 Записывает в dst.p_ значение src.p_
```

<a id="sym-1623663"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 277 · function

```
void boost::beast::websocket::detail::decorator::vtable_impl::destroy(storage & dst)
```

AST · строки 277–280

```
279 Операция — delete static_cast<F*>(dst.p_)
```

<a id="sym-1623664"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::invoke_req

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 284 · function

```
void boost::beast::websocket::detail::decorator::vtable_impl::invoke_req(storage & dst,request_type & req)
```

AST · строки 284–289

```
287 Вызывает maybe_invoke<F, request_type>{}( *static_cast<F*>(dst.p_), req)
```

<a id="sym-1623665"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::invoke_res

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 293 · function

```
void boost::beast::websocket::detail::decorator::vtable_impl::invoke_res(storage & dst,response_type & res)
```

AST · строки 293–298

```
296 Вызывает maybe_invoke<F, response_type>{}( *static_cast<F*>(dst.p_), res)
```

<a id="sym-1623666"></a>

## boost::beast::websocket::detail::decorator::vtable_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/decorator.hpp, строка 302 · function

```
vtable const * boost::beast::websocket::detail::decorator::vtable_impl::get()
```

AST · строки 302–307

```
304 Объявляет — static constexpr vtable impl{&move, &destroy, &invoke_req, &invoke_res};
306 Возвращает &impl
```

<a id="sym-1623667"></a>

## boost::beast::websocket::detail::is_reserved

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/frame.hpp, строка 71 · function

```
bool  boost::beast::websocket::detail::is_reserved(opcode op)
```

AST · строки 71–76

```
73 Возвращает (op >= opcode::rsv3 && op <= opcode::rsv7) || (op >= opcode::crsvb && op <= opcode::crsvf)
```

<a id="sym-1623668"></a>

## boost::beast::websocket::detail::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/frame.hpp, строка 80 · function

```
bool  boost::beast::websocket::detail::is_valid(opcode op)
```

Результат определяет оператор <= для левого операнда op и правого операнда opcode::crsvf.

AST · строки 80–83

```
82 Возвращает op <= opcode::crsvf
```

<a id="sym-1623669"></a>

## boost::beast::websocket::detail::is_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/frame.hpp, строка 87 · function

```
bool  boost::beast::websocket::detail::is_control(opcode op)
```

Результат определяет оператор >= для левого операнда op и правого операнда opcode::close.

AST · строки 87–90

```
89 Возвращает op >= opcode::close
```

<a id="sym-1623670"></a>

## boost::beast::websocket::detail::is_valid_close_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/frame.hpp, строка 94 · function

```
bool boost::beast::websocket::detail::is_valid_close_code(std::uint16_t v)
```

AST · строки 94–126

```
96 Выбор ветви — switch(v)
98   Ветка close_code::normal
99   Ветка close_code::going_away
100   Ветка close_code::protocol_error
101   Ветка close_code::unknown_data
102   Ветка close_code::bad_payload
103   Ветка close_code::policy_error
104   Ветка close_code::too_big
105   Ветка close_code::needs_extension
106   Ветка close_code::internal_error
107   Ветка close_code::service_restart
108   Ветка close_code::try_again_later
109     Возвращает true
112   Ветка close_code::reserved1
113   Ветка close_code::no_status
114   Ветка close_code::abnormal
115   Ветка close_code::reserved2
116   Ветка close_code::reserved3
117     Возвращает false
120 Если (v >= 1016 && v <= 2999)
121   Возвращает false
123 Если (v <= 999)
124   Возвращает false
125 Возвращает true
```

<a id="sym-1623671"></a>

## boost::beast::websocket::detail::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/frame.hpp, строка 134 · function

```
void boost::beast::websocket::detail::write(DynamicBuffer & db,frame_header const & fh)
```

AST · строки 134–176

```
136 Объявляет — std::size_t n;
137 Объявляет — std::uint8_t b[14];
138 Записывает в b[0] значение (fh.fin ? 0x80 : 0x00) | static_cast<std::uint8_t>(fh.op)
139 Если (fh.rsv1)
140   Обновляет b[0] операцией |= с 0x40
141 Если (fh.rsv2)
142   Обновляет b[0] операцией |= с 0x20
143 Если (fh.rsv3)
144   Обновляет b[0] операцией |= с 0x10
145 Записывает в b[1] значение fh.mask ? 0x80 : 0x00
146 Если (fh.len <= 125)
148   Обновляет b[1] операцией |= с fh.len
149   Записывает в n значение 2
151 Иначе
151   Если (fh.len <= 65535)
153     Обновляет b[1] операцией |= с 126
154     Объявляет — auto len_be = endian::native_to_big( static_cast<std::uint16_t>(fh.len));
156     Вызывает std::memcpy(&b[2], &len_be, sizeof(len_be))
157     Записывает в n значение 4
159   Иначе
161     Обновляет b[1] операцией |= с 127
162     Объявляет — auto len_be = endian::native_to_big( static_cast<std::uint64_t>(fh.len));
164     Вызывает std::memcpy(&b[2], &len_be, sizeof(len_be))
165     Записывает в n значение 10
167 Если (fh.mask)
169   Объявляет — auto key_le = endian::native_to_little( static_cast<std::uint32_t>(fh.key));
171   Вызывает std::memcpy(&b[n], &key_le, sizeof(key_le))
172   Обновляет n операцией += с 4
174 Вызывает db.commit(net::buffer_copy( db.prepare(n), net::buffer(b)))
```

<a id="sym-1623672"></a>

## boost::beast::websocket::detail::read_ping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/frame.hpp, строка 183 · function

```
void boost::beast::websocket::detail::read_ping(ping_data & data,Buffers const & bs)
```

AST · строки 183–189

```
185 Вызывает BOOST_ASSERT(buffer_bytes(bs) <= data.max_size())
186 Вызывает data.resize(buffer_bytes(bs))
187 Вызывает net::buffer_copy(net::mutable_buffer{ data.data(), data.size()}, bs)
```

<a id="sym-1623673"></a>

## boost::beast::websocket::detail::read_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/frame.hpp, строка 196 · function

```
void boost::beast::websocket::detail::read_close(close_reason & cr,Buffers const & bs,error_code & ec)
```

AST · строки 196–240

```
201 Объявляет — auto const n = buffer_bytes(bs);
202 Вызывает BOOST_ASSERT(n <= 125)
203 Если (n == 0)
205   Записывает в cr значение close_reason{}
206   Записывает в ec значение {}
207   Завершает вызов без значения
209 Если (n == 1)
212   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_close_size)
213   Завершает вызов без значения
216 Объявляет — std::uint16_t code_be;
217 Вызывает cr.reason.resize(n - 2)
218 Объявляет — std::array<net::mutable_buffer, 2> out_bufs{{ net::mutable_buffer(&code_be, sizeof(code_be)), net::mutable_buffer(&cr.reason[0], n - 2)}};
222 Вызывает net::buffer_copy(out_bufs, bs)
224 Записывает в cr.code значение endian::big_to_native(code_be)
225 Если (! is_valid_close_code(cr.code))
228   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_close_code)
229   Завершает вызов без значения
232 Если (n > 2 && !check_utf8( cr.reason.data(), cr.reason.size()))
236   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_close_payload)
237   Завершает вызов без значения
239 Записывает в ec значение {}
```

<a id="sym-1623674"></a>

## boost::beast::websocket::detail::make_sec_ws_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/hybi13.hpp, строка 31 · prototype

```
BOOST_BEAST_DECL void boost::beast::websocket::detail::make_sec_ws_key(sec_ws_key_type & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623675"></a>

## boost::beast::websocket::detail::make_sec_ws_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/hybi13.hpp, строка 35 · prototype

```
BOOST_BEAST_DECL void boost::beast::websocket::detail::make_sec_ws_accept(sec_ws_accept_type & accept,string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623676"></a>

## boost::beast::websocket::detail::make_sec_ws_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/hybi13.ipp, строка 27 · function

```
void boost::beast::websocket::detail::make_sec_ws_key(sec_ws_key_type & key)
```

AST · строки 27–36

```
29 Объявляет — auto g = make_prng(true);
30 Объявляет — std::uint32_t a[4];
31 Перебор — for (auto& v : a)
32   Записывает в v значение g()
33 Вызывает key.resize(key.max_size())
34 Вызывает key.resize(beast::detail::base64::encode( key.data(), &a[0], sizeof(a)))
```

<a id="sym-1623677"></a>

## boost::beast::websocket::detail::make_sec_ws_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/hybi13.ipp, строка 39 · function

```
void boost::beast::websocket::detail::make_sec_ws_accept(sec_ws_accept_type & accept,string_view key)
```

AST · строки 39–55

```
43 Вызывает BOOST_ASSERT(key.size() <= sec_ws_key_type::static_capacity)
44 Объявляет — using namespace beast::detail::string_literals;
45 Объявляет — auto const guid = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11"_sv;
46 Объявляет — beast::detail::sha1_context ctx;
47 Вызывает beast::detail::init(ctx)
48 Вызывает beast::detail::update(ctx, key.data(), key.size())
49 Вызывает beast::detail::update(ctx, guid.data(), guid.size())
50 Объявляет — char digest[beast::detail::sha1_context::digest_size];
51 Вызывает beast::detail::finish(ctx, &digest[0])
52 Вызывает accept.resize(accept.max_size())
53 Вызывает accept.resize(beast::detail::base64::encode( accept.data(), &digest[0], sizeof(digest)))
```

<a id="sym-1623678"></a>

## boost::beast::websocket::detail::impl_base::rd_deflated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 60 · function

```
bool boost::beast::websocket::detail::impl_base::rd_deflated() const
```

AST · строки 60–63

```
62 Возвращает pmd_ && pmd_->rd_set
```

<a id="sym-1623679"></a>

## boost::beast::websocket::detail::impl_base::rd_deflated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 68 · function

```
bool boost::beast::websocket::detail::impl_base::rd_deflated(bool rsv1)
```

AST · строки 68–76

```
70 Если (pmd_)
72   Записывает в pmd_->rd_set значение rsv1
73   Возвращает true
75 Возвращает ! rsv1
```

<a id="sym-1623680"></a>

## boost::beast::websocket::detail::impl_base::deflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 83 · function

```
bool boost::beast::websocket::detail::impl_base::deflate(net::mutable_buffer & out,buffers_suffix<ConstBufferSequence> & cb,bool fin,std::size_t & total_in,error_code & ec)
```

AST · строки 83–152

```
90 Вызывает BOOST_ASSERT(out.size() >= 6)
91 Объявляет — auto& zo = this->pmd_->zo;
92 Объявляет — zlib::z_params zs;
93 Записывает в zs.avail_in значение 0
94 Записывает в zs.next_in значение nullptr
95 Записывает в zs.avail_out значение out.size()
96 Записывает в zs.next_out значение out.data()
97 Перебор — for(auto in : beast::buffers_range_ref(cb))
99   Записывает в zs.avail_in значение in.size()
100   Если (zs.avail_in == 0)
101     Переходит к следующей итерации — continue;
102   Записывает в zs.next_in значение in.data()
103   Вызывает zo.write(zs, zlib::Flush::none, ec)
104   Если (ec)
106     Если (ec != zlib::error::need_buffers)
107       Возвращает false
108     Вызывает BOOST_ASSERT(zs.avail_out == 0)
109     Вызывает BOOST_ASSERT(zs.total_out == out.size())
110     Записывает в ec значение {}
111     Выходит из ближайшего цикла или switch — break;
113   Если (zs.avail_out == 0)
115     Вызывает BOOST_ASSERT(zs.total_out == out.size())
116     Выходит из ближайшего цикла или switch — break;
118   Вызывает BOOST_ASSERT(zs.avail_in == 0)
120 Записывает в total_in значение zs.total_in
121 Вызывает cb.consume(zs.total_in)
122 Если (zs.avail_out > 0 && fin)
124   Объявляет — auto const remain = buffer_bytes(cb);
125   Если (remain == 0)
132     Вызывает zo.write(zs, zlib::Flush::block, ec)
133     Вызывает BOOST_ASSERT(! ec || ec == zlib::error::need_buffers)
134     Если (ec == zlib::error::need_buffers)
135       Записывает в ec значение {}
136     Если (ec)
137       Возвращает false
138     Если (zs.avail_out >= 6)
140       Вызывает zo.write(zs, zlib::Flush::sync, ec)
141       Вызывает BOOST_ASSERT(! ec)
143       Обновляет zs.total_out операцией -= с 4
144       Записывает в out значение net::buffer(out.data(), zs.total_out)
145       Возвращает false
149 Записывает в ec значение {}
150 Записывает в out значение net::buffer(out.data(), zs.total_out)
151 Возвращает true
```

<a id="sym-1623681"></a>

## boost::beast::websocket::detail::impl_base::do_context_takeover_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 155 · function

```
void boost::beast::websocket::detail::impl_base::do_context_takeover_write(role_type role)
```

AST · строки 155–164

```
157 Если ((role == role_type::client && this->pmd_config_.client_no_context_takeover) || (role == role_type::server && this->pmd_config_.server_no_context_takeover))
162   Вызывает this->pmd_->zo.reset()
```

<a id="sym-1623682"></a>

## boost::beast::websocket::detail::impl_base::inflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 167 · function

```
void boost::beast::websocket::detail::impl_base::inflate(zlib::z_params & zs,zlib::Flush flush,error_code & ec)
```

Передаёт управление pmd_->zi.write с аргументами zs, flush, ec. Сам вызов записан как отдельная инструкция.

AST · строки 167–173

```
172 Вызывает pmd_->zi.write(zs, flush, ec)
```

<a id="sym-1623683"></a>

## boost::beast::websocket::detail::impl_base::do_context_takeover_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 176 · function

```
void boost::beast::websocket::detail::impl_base::do_context_takeover_read(role_type role)
```

AST · строки 176–185

```
178 Если ((role == role_type::client && pmd_config_.server_no_context_takeover) || (role == role_type::server && pmd_config_.client_no_context_takeover))
183   Вызывает pmd_->zi.clear()
```

<a id="sym-1623684"></a>

## boost::beast::websocket::detail::impl_base::build_response_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 189 · prototype

```
void boost::beast::websocket::detail::impl_base::build_response_pmd(http::response<http::string_body> & res,http::request<Body,http::basic_fields<Allocator>> const & req)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623780)

<a id="sym-1623685"></a>

## boost::beast::websocket::detail::impl_base::on_response_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 195 · function

```
void boost::beast::websocket::detail::impl_base::on_response_pmd(http::response<http::string_body> const & res)
```

AST · строки 195–203

```
198 Объявляет — detail::pmd_offer offer;
199 Вызывает detail::pmd_read(offer, res)
202 Записывает в pmd_config_ значение offer
```

<a id="sym-1623686"></a>

## boost::beast::websocket::detail::impl_base::do_pmd_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 207 · function

```
void boost::beast::websocket::detail::impl_base::do_pmd_config(http::basic_fields<Allocator> const & h)
```

Передаёт управление detail::pmd_read с аргументами pmd_config_, h. Сам вызов записан как отдельная инструкция.

AST · строки 207–211

```
210 Вызывает detail::pmd_read(pmd_config_, h)
```

<a id="sym-1623687"></a>

## boost::beast::websocket::detail::impl_base::set_option_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 214 · function

```
void boost::beast::websocket::detail::impl_base::set_option_pmd(permessage_deflate const & o)
```

AST · строки 214–233

```
216 Если ( o.server_max_window_bits > 15 || o.server_max_window_bits < 9)
218   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "invalid server_max_window_bits"})
220 Если ( o.client_max_window_bits > 15 || o.client_max_window_bits < 9)
222   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "invalid client_max_window_bits"})
224 Если ( o.compLevel < 0 || o.compLevel > 9)
226   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "invalid compLevel"})
228 Если ( o.memLevel < 1 || o.memLevel > 9)
230   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "invalid memLevel"})
232 Записывает в pmd_opts_ значение o
```

<a id="sym-1623688"></a>

## boost::beast::websocket::detail::impl_base::get_option_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 236 · function

```
void boost::beast::websocket::detail::impl_base::get_option_pmd(permessage_deflate & o)
```

Выполняет присваивание o из pmd_opts_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–239

```
238 Записывает в o значение pmd_opts_
```

<a id="sym-1623689"></a>

## boost::beast::websocket::detail::impl_base::build_request_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 243 · function

```
void boost::beast::websocket::detail::impl_base::build_request_pmd(http::request<http::empty_body> & req)
```

AST · строки 243–259

```
245 Если (pmd_opts_.client_enable)
247   Объявляет — detail::pmd_offer config;
248   Записывает в config.accept значение true
249   Записывает в config.server_max_window_bits значение pmd_opts_.server_max_window_bits
251   Записывает в config.client_max_window_bits значение pmd_opts_.client_max_window_bits
253   Записывает в config.server_no_context_takeover значение pmd_opts_.server_no_context_takeover
255   Записывает в config.client_no_context_takeover значение pmd_opts_.client_no_context_takeover
257   Вызывает detail::pmd_write(req, config)
```

<a id="sym-1623690"></a>

## boost::beast::websocket::detail::impl_base::open_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 262 · function

```
void boost::beast::websocket::detail::impl_base::open_pmd(role_type role)
```

AST · строки 262–293

```
264 Если (((role == role_type::client && pmd_opts_.client_enable) || (role == role_type::server && pmd_opts_.server_enable)) && pmd_config_.accept)
270   Вызывает detail::pmd_normalize(pmd_config_)
271   Вызывает pmd_.reset(::new pmd_type)
272   Если (role == role_type::client)
274     Вызывает pmd_->zi.reset( pmd_config_.server_max_window_bits)
276     Вызывает pmd_->zo.reset( pmd_opts_.compLevel, pmd_config_.client_max_window_bits, pmd_opts_.memLevel, zlib::Strategy::normal)
282   Иначе
284     Вызывает pmd_->zi.reset( pmd_config_.client_max_window_bits)
286     Вызывает pmd_->zo.reset( pmd_opts_.compLevel, pmd_config_.server_max_window_bits, pmd_opts_.memLevel, zlib::Strategy::normal)
```

<a id="sym-1623691"></a>

## boost::beast::websocket::detail::impl_base::close_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 295 · function

```
void boost::beast::websocket::detail::impl_base::close_pmd()
```

Передаёт управление pmd_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает pmd_.reset()
```

<a id="sym-1623692"></a>

## boost::beast::websocket::detail::impl_base::pmd_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 300 · function

```
bool boost::beast::websocket::detail::impl_base::pmd_enabled() const
```

Результат определяет оператор != для левого операнда pmd_ и правого операнда nullptr.

AST · строки 300–303

```
302 Возвращает pmd_ != nullptr
```

<a id="sym-1623693"></a>

## boost::beast::websocket::detail::impl_base::should_compress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 305 · function

```
bool boost::beast::websocket::detail::impl_base::should_compress(std::size_t n_bytes) const
```

Результат определяет оператор >= для левого операнда n_bytes и правого операнда pmd_opts_.msg_size_threshold.

AST · строки 305–308

```
307 Возвращает n_bytes >= pmd_opts_.msg_size_threshold
```

<a id="sym-1623694"></a>

## boost::beast::websocket::detail::impl_base::read_size_hint_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 311 · function

```
std::size_t boost::beast::websocket::detail::impl_base::read_size_hint_pmd(std::size_t initial_size,bool rd_done,std::size_t rd_msg_max,std::uint64_t rd_remain,frame_header const & rd_fh) const
```

AST · строки 311–347

```
318 Объявляет — using beast::detail::clamp;
319 Объявляет — std::size_t result;
320 Вызывает BOOST_ASSERT(initial_size > 0)
321 Если (! pmd_ || (! rd_done && ! pmd_->rd_set))
325   Если (rd_done)
328     Записывает в result значение initial_size
329     Переходит к метке — goto done;
331   Иначе
331     Если (rd_fh.fin)
334       Вызывает BOOST_ASSERT(rd_remain > 0)
335       Записывает в result значение clamp(rd_remain)
336       Переходит к метке — goto done;
339 Записывает в result значение (std::max)( initial_size, clamp(rd_remain))
341 Операция — done: BOOST_ASSERT(result != 0);
344 Если (rd_msg_max)
345   Записывает в result значение clamp(result, rd_msg_max)
346 Возвращает result
```

<a id="sym-1623695"></a>

## boost::beast::websocket::detail::impl_base::get_config_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 350 · function

```
void boost::beast::websocket::detail::impl_base::get_config_pmd(detail::pmd_offer & pmd)
```

Выполняет присваивание pmd из pmd_config_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 350–353

```
352 Записывает в pmd значение pmd_config_
```

<a id="sym-1623696"></a>

## boost::beast::websocket::detail::impl_base::rd_deflated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 365 · function

```
bool boost::beast::websocket::detail::impl_base::rd_deflated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 365–368

```
367 Возвращает false
```

<a id="sym-1623697"></a>

## boost::beast::websocket::detail::impl_base::rd_deflated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 371 · function

```
bool boost::beast::websocket::detail::impl_base::rd_deflated(bool rsv1)
```

Возвращает результат применения оператора ! к rsv1.

AST · строки 371–374

```
373 Возвращает ! rsv1
```

<a id="sym-1623698"></a>

## boost::beast::websocket::detail::impl_base::deflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 378 · function

```
bool boost::beast::websocket::detail::impl_base::deflate(net::mutable_buffer &,buffers_suffix<ConstBufferSequence> &,bool,std::size_t &,error_code &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 378–386

```
385 Возвращает false
```

<a id="sym-1623699"></a>

## boost::beast::websocket::detail::impl_base::do_context_takeover_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 389 · function

```
void boost::beast::websocket::detail::impl_base::do_context_takeover_write(role_type)
```

AST · строки 389–391

```
390 Пустое тело функции.
```

<a id="sym-1623700"></a>

## boost::beast::websocket::detail::impl_base::inflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 394 · function

```
void boost::beast::websocket::detail::impl_base::inflate(zlib::z_params &,zlib::Flush,error_code &)
```

AST · строки 394–399

```
398 Пустое тело функции.
```

<a id="sym-1623701"></a>

## boost::beast::websocket::detail::impl_base::do_context_takeover_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 402 · function

```
void boost::beast::websocket::detail::impl_base::do_context_takeover_read(role_type)
```

AST · строки 402–404

```
403 Пустое тело функции.
```

<a id="sym-1623702"></a>

## boost::beast::websocket::detail::impl_base::build_response_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 408 · prototype

```
void boost::beast::websocket::detail::impl_base::build_response_pmd(http::response<http::string_body> &,http::request<Body,http::basic_fields<Allocator>> const &)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623781)

<a id="sym-1623703"></a>

## boost::beast::websocket::detail::impl_base::on_response_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 414 · function

```
void boost::beast::websocket::detail::impl_base::on_response_pmd(http::response<http::string_body> const &)
```

AST · строки 414–417

```
416 Пустое тело функции.
```

<a id="sym-1623704"></a>

## boost::beast::websocket::detail::impl_base::do_pmd_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 421 · function

```
void boost::beast::websocket::detail::impl_base::do_pmd_config(http::basic_fields<Allocator> const &)
```

AST · строки 421–423

```
422 Пустое тело функции.
```

<a id="sym-1623705"></a>

## boost::beast::websocket::detail::impl_base::set_option_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 426 · function

```
void boost::beast::websocket::detail::impl_base::set_option_pmd(permessage_deflate const & o)
```

AST · строки 426–436

```
428 Если (o.client_enable || o.server_enable)
433   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "deflateSupported == false"})
```

<a id="sym-1623706"></a>

## boost::beast::websocket::detail::impl_base::get_option_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 439 · function

```
void boost::beast::websocket::detail::impl_base::get_option_pmd(permessage_deflate & o)
```

AST · строки 439–444

```
441 Записывает в o значение {}
442 Записывает в o.client_enable значение false
443 Записывает в o.server_enable значение false
```

<a id="sym-1623707"></a>

## boost::beast::websocket::detail::impl_base::build_request_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 447 · function

```
void boost::beast::websocket::detail::impl_base::build_request_pmd(http::request<http::empty_body> &)
```

AST · строки 447–450

```
449 Пустое тело функции.
```

<a id="sym-1623708"></a>

## boost::beast::websocket::detail::impl_base::open_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 452 · function

```
void boost::beast::websocket::detail::impl_base::open_pmd(role_type)
```

AST · строки 452–454

```
453 Пустое тело функции.
```

<a id="sym-1623709"></a>

## boost::beast::websocket::detail::impl_base::close_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 456 · function

```
void boost::beast::websocket::detail::impl_base::close_pmd()
```

AST · строки 456–458

```
457 Пустое тело функции.
```

<a id="sym-1623710"></a>

## boost::beast::websocket::detail::impl_base::pmd_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 460 · function

```
bool boost::beast::websocket::detail::impl_base::pmd_enabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 460–463

```
462 Возвращает false
```

<a id="sym-1623711"></a>

## boost::beast::websocket::detail::impl_base::should_compress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 465 · function

```
bool boost::beast::websocket::detail::impl_base::should_compress(std::size_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 465–468

```
467 Возвращает false
```

<a id="sym-1623712"></a>

## boost::beast::websocket::detail::impl_base::read_size_hint_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 471 · function

```
std::size_t boost::beast::websocket::detail::impl_base::read_size_hint_pmd(std::size_t initial_size,bool rd_done,std::size_t rd_msg_max,std::uint64_t rd_remain,frame_header const & rd_fh) const
```

AST · строки 471–503

```
478 Объявляет — using beast::detail::clamp;
479 Объявляет — std::size_t result;
480 Вызывает BOOST_ASSERT(initial_size > 0)
482 Если (rd_done)
485   Записывает в result значение initial_size
487 Иначе
487   Если (rd_fh.fin)
490     Вызывает BOOST_ASSERT(rd_remain > 0)
491     Записывает в result значение clamp(rd_remain)
493   Иначе
495     Записывает в result значение (std::max)( initial_size, clamp(rd_remain))
498 Вызывает BOOST_ASSERT(result != 0)
500 Если (rd_msg_max)
501   Записывает в result значение clamp(result, rd_msg_max)
502 Возвращает result
```

<a id="sym-1623713"></a>

## boost::beast::websocket::detail::impl_base::get_config_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/impl_base.hpp, строка 506 · function

```
void boost::beast::websocket::detail::impl_base::get_config_pmd(detail::pmd_offer & pmd)
```

AST · строки 506–509

```
508 Записывает в pmd значение {}
```

<a id="sym-1623714"></a>

## boost::beast::websocket::detail::prepare_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/mask.hpp, строка 31 · prototype

```
BOOST_BEAST_DECL void boost::beast::websocket::detail::prepare_key(prepared_key & prepared,std::uint32_t key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623715"></a>

## boost::beast::websocket::detail::mask_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/mask.hpp, строка 37 · prototype

```
BOOST_BEAST_DECL void boost::beast::websocket::detail::mask_inplace(net::mutable_buffer const & b,prepared_key & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623716"></a>

## boost::beast::websocket::detail::mask_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/mask.hpp, строка 43 · function

```
void boost::beast::websocket::detail::mask_inplace(MutableBufferSequence const & buffers,prepared_key & key)
```

AST · строки 43–50

```
47 Перебор — for(net::mutable_buffer b : beast::buffers_range_ref(buffers))
49   Вызывает detail::mask_inplace(b, key)
```

<a id="sym-1623717"></a>

## boost::beast::websocket::detail::prepare_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/mask.ipp, строка 21 · function

```
void boost::beast::websocket::detail::prepare_key(prepared_key & prepared,std::uint32_t key)
```

AST · строки 21–27

```
23 Записывает в prepared[0] значение (key >> 0) & 0xff
24 Записывает в prepared[1] значение (key >> 8) & 0xff
25 Записывает в prepared[2] значение (key >> 16) & 0xff
26 Записывает в prepared[3] значение (key >> 24) & 0xff
```

<a id="sym-1623718"></a>

## boost::beast::websocket::detail::rol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/mask.ipp, строка 31 · function

```
void boost::beast::websocket::detail::rol(prepared_key & v,std::size_t n)
```

AST · строки 31–36

```
33 Объявляет — auto v0 = v;
34 Цикл — for(std::size_t i = 0; i < v.size(); ++i )
35   Записывает в v[i] значение v0[(i + n) % v.size()]
```

<a id="sym-1623719"></a>

## boost::beast::websocket::detail::mask_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/mask.ipp, строка 41 · function

```
void boost::beast::websocket::detail::mask_inplace(net::mutable_buffer const & b,prepared_key & key)
```

AST · строки 41–59

```
43 Объявляет — auto n = b.size();
44 Объявляет — auto const mask = key;
45 Объявляет — auto p = static_cast<unsigned char*>(b.data());
46 Цикл с условием — while(n >= 4)
48   Цикл — for(int i = 0; i < 4; ++i)
49     Обновляет p[i] операцией ^= с mask[i]
50   Обновляет p операцией += с 4
51   Обновляет n операцией -= с 4
53 Если (n > 0)
55   Цикл — for(std::size_t i = 0; i < n; ++i)
56     Обновляет p[i] операцией ^= с mask[i]
57   Вызывает rol(key, n)
```

<a id="sym-1623720"></a>

## boost::beast::websocket::detail::parse_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.hpp, строка 48 · prototype

```
BOOST_BEAST_DECL int boost::beast::websocket::detail::parse_bits(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623721"></a>

## boost::beast::websocket::detail::pmd_read_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.hpp, строка 52 · prototype

```
BOOST_BEAST_DECL void boost::beast::websocket::detail::pmd_read_impl(pmd_offer & offer,http::ext_list const & list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623722"></a>

## boost::beast::websocket::detail::pmd_write_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.hpp, строка 56 · prototype

```
BOOST_BEAST_DECL static_string<512> boost::beast::websocket::detail::pmd_write_impl(pmd_offer const & offer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623723"></a>

## boost::beast::websocket::detail::pmd_negotiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.hpp, строка 60 · prototype

```
BOOST_BEAST_DECL static_string<512> boost::beast::websocket::detail::pmd_negotiate_impl(pmd_offer & config,pmd_offer const & offer,permessage_deflate const & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623724"></a>

## boost::beast::websocket::detail::pmd_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.hpp, строка 69 · function

```
void boost::beast::websocket::detail::pmd_read(pmd_offer & offer,http::basic_fields<Allocator> const & fields)
```

AST · строки 69–75

```
72 Объявляет — http::ext_list list{ fields["Sec-WebSocket-Extensions"]};
74 Вызывает detail::pmd_read_impl(offer, list)
```

<a id="sym-1623725"></a>

## boost::beast::websocket::detail::pmd_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.hpp, строка 81 · function

```
void boost::beast::websocket::detail::pmd_write(http::basic_fields<Allocator> & fields,pmd_offer const & offer)
```

AST · строки 81–86

```
84 Объявляет — auto s = detail::pmd_write_impl(offer);
85 Вызывает fields.set(http::field::sec_websocket_extensions, to_string_view(s))
```

<a id="sym-1623726"></a>

## boost::beast::websocket::detail::pmd_negotiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.hpp, строка 92 · function

```
void boost::beast::websocket::detail::pmd_negotiate(http::basic_fields<Allocator> & fields,pmd_offer & config,pmd_offer const & offer,permessage_deflate const & o)
```

AST · строки 92–108

```
98 Если (! (offer.accept && o.server_enable))
100   Записывает в config.accept значение false
101   Завершает вызов без значения
103 Записывает в config.accept значение true
105 Объявляет — auto s = detail::pmd_negotiate_impl(config, offer, o);
106 Если (config.accept)
107   Вызывает fields.set(http::field::sec_websocket_extensions, to_string_view(s))
```

<a id="sym-1623727"></a>

## boost::beast::websocket::detail::pmd_normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.hpp, строка 114 · prototype

```
BOOST_BEAST_DECL void boost::beast::websocket::detail::pmd_normalize(pmd_offer & offer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623728"></a>

## boost::beast::websocket::detail::parse_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.ipp, строка 21 · function

```
int boost::beast::websocket::detail::parse_bits(string_view s)
```

AST · строки 21–40

```
23 Если (s.size() == 0)
24   Возвращает -1
25 Если (s.size() > 2)
26   Возвращает -1
27 Если (s[0] < '1' || s[0] > '9')
28   Возвращает -1
29 Объявляет — unsigned i = 0;
30 Перебор — for(auto c : s)
32   Если (c < '0' || c > '9')
33     Возвращает -1
34   Объявляет — auto const i0 = i;
35   Записывает в i значение 10 * i + (c - '0')
36   Если (i < i0)
37     Возвращает -1
39 Возвращает static_cast<int>(i)
```

<a id="sym-1623729"></a>

## boost::beast::websocket::detail::pmd_read_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.ipp, строка 45 · function

```
void boost::beast::websocket::detail::pmd_read_impl(pmd_offer & offer,http::ext_list const & list)
```

AST · строки 45–165

```
47 Записывает в offer.accept значение false
48 Записывает в offer.server_max_window_bits значение 0
49 Записывает в offer.client_max_window_bits значение 0
50 Записывает в offer.server_no_context_takeover значение false
51 Записывает в offer.client_no_context_takeover значение false
53 Перебор — for(auto const& ext : list)
55   Если (beast::iequals(ext.first, "permessage-deflate"))
57     Перебор — for(auto const& param : ext.second)
59       Если (beast::iequals(param.first, "server_max_window_bits"))
62         Если (offer.server_max_window_bits != 0)
67           Завершает вызов без значения
69         Если (param.second.empty())
74           Завершает вызов без значения
76         Записывает в offer.server_max_window_bits значение parse_bits(param.second)
78         Если ( offer.server_max_window_bits < 8 || offer.server_max_window_bits > 15)
84           Завершает вызов без значения
87       Иначе
87         Если (beast::iequals(param.first, "client_max_window_bits"))
90           Если (offer.client_max_window_bits != 0)
95             Завершает вызов без значения
97           Если (! param.second.empty())
99             Записывает в offer.client_max_window_bits значение parse_bits(param.second)
101             Если ( offer.client_max_window_bits < 8 || offer.client_max_window_bits > 15)
107               Завершает вызов без значения
110           Иначе
112             Записывает в offer.client_max_window_bits значение -1
115         Иначе
115           Если (beast::iequals(param.first, "server_no_context_takeover"))
118             Если (offer.server_no_context_takeover)
123               Завершает вызов без значения
125             Если (! param.second.empty())
130               Завершает вызов без значения
132             Записывает в offer.server_no_context_takeover значение true
134           Иначе
134             Если (beast::iequals(param.first, "client_no_context_takeover"))
137               Если (offer.client_no_context_takeover)
142                 Завершает вызов без значения
144               Если (! param.second.empty())
149                 Завершает вызов без значения
151               Записывает в offer.client_no_context_takeover значение true
153             Иначе
158               Завершает вызов без значения
161     Записывает в offer.accept значение true
162     Завершает вызов без значения
```

<a id="sym-1623730"></a>

## boost::beast::websocket::detail::pmd_write_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.ipp, строка 168 · function

```
static_string<512> boost::beast::websocket::detail::pmd_write_impl(pmd_offer const & offer)
```

AST · строки 168–207

```
170 Объявляет — static_string<512> s = "permessage-deflate";
171 Если (offer.server_max_window_bits != 0)
173   Если (offer.server_max_window_bits != -1)
175     Обновляет s операцией += с "; server_max_window_bits="
176     Обновляет s операцией += с to_static_string( offer.server_max_window_bits)
179   Иначе
181     Обновляет s операцией += с "; server_max_window_bits"
184 Если (offer.client_max_window_bits != 0)
186   Если (offer.client_max_window_bits != -1)
188     Обновляет s операцией += с "; client_max_window_bits="
189     Обновляет s операцией += с to_static_string( offer.client_max_window_bits)
192   Иначе
194     Обновляет s операцией += с "; client_max_window_bits"
197 Если (offer.server_no_context_takeover)
199   Обновляет s операцией += с "; server_no_context_takeover"
201 Если (offer.client_no_context_takeover)
203   Обновляет s операцией += с "; client_no_context_takeover"
206 Возвращает s
```

<a id="sym-1623731"></a>

## boost::beast::websocket::detail::pmd_negotiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.ipp, строка 210 · function

```
static_string<512> boost::beast::websocket::detail::pmd_negotiate_impl(pmd_offer & config,pmd_offer const & offer,permessage_deflate const & o)
```

AST · строки 210–289

```
215 Объявляет — static_string<512> s = "permessage-deflate";
217 Записывает в config.server_no_context_takeover значение offer.server_no_context_takeover || o.server_no_context_takeover
220 Если (config.server_no_context_takeover)
221   Обновляет s операцией += с "; server_no_context_takeover"
223 Записывает в config.client_no_context_takeover значение o.client_no_context_takeover || offer.client_no_context_takeover
226 Если (config.client_no_context_takeover)
227   Обновляет s операцией += с "; client_no_context_takeover"
229 Если (offer.server_max_window_bits != 0)
230   Записывает в config.server_max_window_bits значение (std::min)( offer.server_max_window_bits, o.server_max_window_bits)
233 Иначе
234   Записывает в config.server_max_window_bits значение o.server_max_window_bits
236 Если (config.server_max_window_bits < 15)
241   Если (config.server_max_window_bits < 9)
242     Записывает в config.server_max_window_bits значение 9
244   Обновляет s операцией += с "; server_max_window_bits="
245   Обновляет s операцией += с to_static_string( config.server_max_window_bits)
249 Выбор ветви — switch(offer.client_max_window_bits)
251   Ветка -1
253     Записывает в config.client_max_window_bits значение o.client_max_window_bits
255     Если (config.client_max_window_bits < 15)
257       Обновляет s операцией += с "; client_max_window_bits="
258       Обновляет s операцией += с to_static_string( config.client_max_window_bits)
261     Выходит из ближайшего цикла или switch — break;
263   Ветка 0
271     Если (o.client_max_window_bits == 15)
272       Записывает в config.client_max_window_bits значение 15
273     Иначе
274       Записывает в config.accept значение false
275     Выходит из ближайшего цикла или switch — break;
277   Ветка default
279     Записывает в config.client_max_window_bits значение (std::min)( o.client_max_window_bits, offer.client_max_window_bits)
282     Обновляет s операцией += с "; client_max_window_bits="
283     Обновляет s операцией += с to_static_string( config.client_max_window_bits)
285     Выходит из ближайшего цикла или switch — break;
288 Возвращает s
```

<a id="sym-1623732"></a>

## boost::beast::websocket::detail::pmd_normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/pmd_extension.ipp, строка 292 · function

```
void boost::beast::websocket::detail::pmd_normalize(pmd_offer & offer)
```

AST · строки 292–303

```
294 Если (offer.accept)
296   Если ( offer.server_max_window_bits == 0)
297     Записывает в offer.server_max_window_bits значение 15
299   Если ( offer.client_max_window_bits == 0 || offer.client_max_window_bits == -1)
301     Записывает в offer.client_max_window_bits значение 15
```

<a id="sym-1623733"></a>

## boost::beast::websocket::detail::prng_seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.hpp, строка 32 · prototype

```
BOOST_BEAST_DECL std::uint32_t const * boost::beast::websocket::detail::prng_seed(std::seed_seq * ss=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623734"></a>

## boost::beast::websocket::detail::make_prng

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.hpp, строка 39 · prototype

```
BOOST_BEAST_DECL generator boost::beast::websocket::detail::make_prng(bool secure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623735"></a>

## boost::beast::websocket::detail::prng_seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 29 · function

```
std::uint32_t const * boost::beast::websocket::detail::prng_seed(std::seed_seq * ss)
```

AST · строки 29–54

```
31 Операция — struct data { std::uint32_t v[8]; explicit data(std::seed_seq* pss) { if(! pss) { std::random_device g; std::seed_seq ss{ g(), g(), g(), g(), g(), g(), g(), g()}; ss.generate(v, v+8); } else { pss->generate(v, v+8); } } }
52 Объявляет — static data const d(ss);
53 Возвращает d.v
```

<a id="sym-1623736"></a>

## boost::beast::websocket::detail::prng_seed::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 36 · function

```
boost::beast::websocket::detail::prng_seed::data::data(std::seed_seq * pss)
```

AST · строки 36–50

```
38 Если (! pss)
40   Объявляет — std::random_device g;
41   Объявляет — std::seed_seq ss{ g(), g(), g(), g(), g(), g(), g(), g()};
44   Вызывает ss.generate(v, v+8)
46 Иначе
48   Вызывает pss->generate(v, v+8)
```

<a id="sym-1623737"></a>

## boost::beast::websocket::detail::make_nonce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 60 · function

```
std::uint32_t boost::beast::websocket::detail::make_nonce()
```

AST · строки 60–64

```
62 Объявляет — static std::atomic<std::uint32_t> nonce{0};
63 Возвращает ++nonce
```

<a id="sym-1623738"></a>

## boost::beast::websocket::detail::make_pcg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 67 · function

```
beast::detail::pcg boost::beast::websocket::detail::make_pcg()
```

AST · строки 67–75

```
69 Объявляет — auto const pv = prng_seed();
70 Возвращает beast::detail::pcg{ ((static_cast<std::uint64_t>(pv[0])<<32)+pv[1]) ^ ((static_cast<std::uint64_t>(pv[2])<<32)+pv[3]) ^ ((static_cast<std::uint64_t>(pv[4])<<32)+pv[5]) ^ ((static_cast<std::uint64_t>(pv[6])<<32)+pv[7]), make_nonce()}
```

<a id="sym-1623739"></a>

## boost::beast::websocket::detail::secure_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 81 · function

```
std::uint32_t boost::beast::websocket::detail::secure_generate()
```

AST · строки 81–96

```
83 Операция — struct generator { std::uint32_t operator()() { std::lock_guard<std::mutex> guard{mtx}; return gen(); } beast::detail::chacha<20> gen; std::mutex mtx; }
94 Объявляет — static generator gen{beast::detail::chacha<20>{prng_seed(), make_nonce()}};
95 Возвращает gen()
```

<a id="sym-1623740"></a>

## boost::beast::websocket::detail::secure_generate::generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 85 · function

```
std::uint32_t boost::beast::websocket::detail::secure_generate::generator::operator ()()
```

AST · строки 85–89

```
87 Объявляет — std::lock_guard<std::mutex> guard{mtx};
88 Возвращает gen()
```

<a id="sym-1623741"></a>

## boost::beast::websocket::detail::fast_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 100 · function

```
std::uint32_t boost::beast::websocket::detail::fast_generate()
```

AST · строки 100–115

```
102 Операция — struct generator { std::uint32_t operator()() { std::lock_guard<std::mutex> guard{mtx}; return gen(); } beast::detail::pcg gen; std::mutex mtx; }
113 Объявляет — static generator gen{make_pcg()};
114 Возвращает gen()
```

<a id="sym-1623742"></a>

## boost::beast::websocket::detail::fast_generate::generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 104 · function

```
std::uint32_t boost::beast::websocket::detail::fast_generate::generator::operator ()()
```

AST · строки 104–108

```
106 Объявляет — std::lock_guard<std::mutex> guard{mtx};
107 Возвращает gen()
```

<a id="sym-1623743"></a>

## boost::beast::websocket::detail::secure_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 121 · function

```
std::uint32_t boost::beast::websocket::detail::secure_generate()
```

AST · строки 121–125

```
123 Объявляет — thread_local static beast::detail::chacha<20> gen{prng_seed(), make_nonce()};
124 Возвращает gen()
```

<a id="sym-1623744"></a>

## boost::beast::websocket::detail::fast_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 129 · function

```
std::uint32_t boost::beast::websocket::detail::fast_generate()
```

AST · строки 129–133

```
131 Объявляет — thread_local static beast::detail::pcg gen{make_pcg()};
132 Возвращает gen()
```

<a id="sym-1623745"></a>

## boost::beast::websocket::detail::make_prng

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/prng.ipp, строка 138 · function

```
generator boost::beast::websocket::detail::make_prng(bool secure)
```

AST · строки 138–144

```
140 Если (secure)
141   Возвращает &secure_generate
142 Иначе
143   Возвращает &fast_generate
```

<a id="sym-1623746"></a>

## boost::beast::websocket::detail::service::impl_type::~impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/service.hpp, строка 37 · prototype

```
boost::beast::websocket::detail::service::impl_type::~impl_type()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623747"></a>

## boost::beast::websocket::detail::service::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/service.hpp, строка 41 · prototype

```
BOOST_BEAST_DECL boost::beast::websocket::detail::service::impl_type::impl_type(net::execution_context & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623748"></a>

## boost::beast::websocket::detail::service::impl_type::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/service.hpp, строка 45 · prototype

```
BOOST_BEAST_DECL void boost::beast::websocket::detail::service::impl_type::remove()
```

Реализация для этой записи пока не установлена.

<a id="sym-1623749"></a>

## boost::beast::websocket::detail::service::impl_type::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/service.hpp, строка 49 · prototype

```
void boost::beast::websocket::detail::service::impl_type::shutdown()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1623750"></a>

## boost::beast::websocket::detail::service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/service.hpp, строка 58 · prototype

```
BOOST_BEAST_DECL void boost::beast::websocket::detail::service::shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1623751"></a>

## boost::beast::websocket::detail::service::service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/service.hpp, строка 63 · function

```
BOOST_BEAST_DECL boost::beast::websocket::detail::service::service(net::execution_context & ctx)
```

AST · строки 63–66

```
64 Инициализирует — : beast::detail::service_base<service>(ctx)
65 Пустое тело функции.
```

<a id="sym-1623752"></a>

## boost::beast::websocket::detail::service::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/service.ipp, строка 22 · function

```
boost::beast::websocket::detail::service::impl_type::impl_type(net::execution_context & ctx)
```

AST · строки 22–28

```
23 Инициализирует — : svc_(net::use_service<service>(ctx))
25 Объявляет — std::lock_guard<std::mutex> g(svc_.m_);
26 Записывает в index_ значение svc_.v_.size()
27 Вызывает svc_.v_.push_back(this)
```

<a id="sym-1623753"></a>

## boost::beast::websocket::detail::service::impl_type::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/service.ipp, строка 33 · function

```
void boost::beast::websocket::detail::service::impl_type::remove()
```

AST · строки 33–40

```
35 Объявляет — std::lock_guard<std::mutex> g(svc_.m_);
36 Объявляет — auto& other = *svc_.v_.back();
37 Записывает в other.index_ значение index_
38 Записывает в svc_.v_[index_] значение &other
39 Вызывает svc_.v_.pop_back()
```

<a id="sym-1623754"></a>

## boost::beast::websocket::detail::service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/service.ipp, строка 46 · function

```
void boost::beast::websocket::detail::service::shutdown()
```

AST · строки 46–58

```
48 Объявляет — std::vector<boost::weak_ptr<impl_type>> v;
50 Объявляет — std::lock_guard<std::mutex> g(m_);
51 Вызывает v.reserve(v_.size())
52 Перебор — for(auto p : v_)
53   Вызывает v.emplace_back(p->weak_from_this())
55 Перебор — for(auto wp : v)
56   Если (auto sp = wp.lock())
57     Вызывает sp->shutdown()
```

<a id="sym-1623755"></a>

## boost::beast::websocket::detail::soft_mutex::soft_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 27 · prototype

```
boost::beast::websocket::detail::soft_mutex::soft_mutex()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623756"></a>

## boost::beast::websocket::detail::soft_mutex::soft_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 28 · prototype

```
boost::beast::websocket::detail::soft_mutex::soft_mutex(soft_mutex const &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1623757"></a>

## boost::beast::websocket::detail::soft_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 29 · prototype

```
soft_mutex & boost::beast::websocket::detail::soft_mutex::operator =(soft_mutex const &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1623758"></a>

## boost::beast::websocket::detail::soft_mutex::soft_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 31 · function

```
boost::beast::websocket::detail::soft_mutex::soft_mutex(soft_mutex && other)
```

AST · строки 31–34

```
32 Инициализирует — : id_(boost::exchange(other.id_, 0))
33 Пустое тело функции.
```

<a id="sym-1623759"></a>

## boost::beast::websocket::detail::soft_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 36 · function

```
soft_mutex & boost::beast::websocket::detail::soft_mutex::operator =(soft_mutex && other)
```

Границы Ctags · строки 36–41

```
38 Записывает в id_ значение other.id_
39 Записывает в other.id_ значение 0
40 Возвращает *this
```

<a id="sym-1623760"></a>

## boost::beast::websocket::detail::soft_mutex::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 45 · function

```
void boost::beast::websocket::detail::soft_mutex::reset()
```

Выполняет присваивание id_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в id_ значение 0
```

<a id="sym-1623761"></a>

## boost::beast::websocket::detail::soft_mutex::is_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 51 · function

```
bool boost::beast::websocket::detail::soft_mutex::is_locked() const
```

Результат определяет оператор != для левого операнда id_ и правого операнда 0.

AST · строки 51–54

```
53 Возвращает id_ != 0
```

<a id="sym-1623762"></a>

## boost::beast::websocket::detail::soft_mutex::is_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 58 · function

```
bool boost::beast::websocket::detail::soft_mutex::is_locked(T const *) const
```

Результат определяет оператор == для левого операнда id_ и правого операнда T::id.

AST · строки 58–61

```
60 Возвращает id_ == T::id
```

<a id="sym-1623763"></a>

## boost::beast::websocket::detail::soft_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 65 · function

```
void boost::beast::websocket::detail::soft_mutex::lock(T const *)
```

AST · строки 65–69

```
67 Вызывает BOOST_ASSERT(id_ == 0)
68 Записывает в id_ значение T::id
```

<a id="sym-1623764"></a>

## boost::beast::websocket::detail::soft_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 73 · function

```
void boost::beast::websocket::detail::soft_mutex::unlock(T const *)
```

AST · строки 73–77

```
75 Вызывает BOOST_ASSERT(id_ == T::id)
76 Записывает в id_ значение 0
```

<a id="sym-1623765"></a>

## boost::beast::websocket::detail::soft_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 81 · function

```
bool boost::beast::websocket::detail::soft_mutex::try_lock(T const *)
```

AST · строки 81–94

```
89 Вызывает BOOST_ASSERT(id_ != T::id)
90 Если (id_ != 0)
91   Возвращает false
92 Записывает в id_ значение T::id
93 Возвращает true
```

<a id="sym-1623766"></a>

## boost::beast::websocket::detail::soft_mutex::try_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/soft_mutex.hpp, строка 98 · function

```
bool boost::beast::websocket::detail::soft_mutex::try_unlock(T const *)
```

AST · строки 98–104

```
100 Если (id_ != T::id)
101   Возвращает false
102 Записывает в id_ значение 0
103 Возвращает true
```

<a id="sym-1623767"></a>

## boost::beast::websocket::detail::utf8_checker::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.hpp, строка 40 · prototype

```
BOOST_BEAST_DECL void boost::beast::websocket::detail::utf8_checker::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1624.md#sym-1623774)

<a id="sym-1623768"></a>

## boost::beast::websocket::detail::utf8_checker::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.hpp, строка 46 · prototype

```
BOOST_BEAST_DECL bool boost::beast::websocket::detail::utf8_checker::finish()
```

Реализация для этой записи пока не установлена.

<a id="sym-1623769"></a>

## boost::beast::websocket::detail::utf8_checker::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.hpp, строка 54 · prototype

```
BOOST_BEAST_DECL bool boost::beast::websocket::detail::utf8_checker::write(std::uint8_t const * in,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623770"></a>

## boost::beast::websocket::detail::utf8_checker::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.hpp, строка 62 · prototype

```
bool boost::beast::websocket::detail::utf8_checker::write(ConstBufferSequence const & bs)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623771)

<a id="sym-1623771"></a>

## boost::beast::websocket::detail::utf8_checker::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.hpp, строка 69 · function

```
bool boost::beast::websocket::detail::utf8_checker::write(ConstBufferSequence const & buffers)
```

AST · строки 69–80

```
71 Операция — static_assert( net::is_const_buffer_sequence<ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
74 Перебор — for(auto b : beast::buffers_range_ref(buffers))
75   Если (! write(static_cast< std::uint8_t const*>(b.data()), b.size()))
78     Возвращает false
79 Возвращает true
```

<a id="sym-1623772"></a>

## boost::beast::websocket::detail::check_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.hpp, строка 85 · prototype

```
BOOST_BEAST_DECL bool boost::beast::websocket::detail::check_utf8(char const * p,std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623773"></a>

## boost::beast::websocket::detail::utf8_checker::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.ipp, строка 24 · function

```
void boost::beast::websocket::detail::utf8_checker::reset()
```

AST · строки 24–28

```
26 Записывает в need_ значение 0
27 Записывает в p_ значение cp_
```

<a id="sym-1623774"></a>

## boost::beast::websocket::detail::utf8_checker::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.ipp, строка 32 · function

```
bool boost::beast::websocket::detail::utf8_checker::finish()
```

AST · строки 32–37

```
34 Объявляет — auto const success = need_ == 0;
35 Вызывает reset()
36 Возвращает success
```

<a id="sym-1623775"></a>

## boost::beast::websocket::detail::utf8_checker::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.ipp, строка 41 · function

```
bool boost::beast::websocket::detail::utf8_checker::write(std::uint8_t const * in,std::size_t size)
```

AST с фрагментами · строки 41–315

```
43 Объявляет — auto const valid = [](std::uint8_t const*& p) { if(p[0] < 128) { ++p; return true; } if((p[0] & 0xe0) == 0xc0) { if( (p[1] & 0xc0) != 0x80 || (p[0] & 0x1e) == 0) // overlong return false; p += 2; return true; } if((p[0] & 0xf0) == 0xe0) { if( (p[1] & 0xc0) != 0x80 || (p[2] & 0xc0) != 0x80 || (p[0] == 0xe0 && (p[1] & 0x20) == 0) // overlong || (p[0] == 0xed && (p[1] & 0x20) == 0x20) // surrogate //|| (p[0] == 0xef && p[1] == 0xbf && (p[2] & 0xfe) == 0xbe) // U+FFFE or U+FFFF ) return false; p += 3; return true; } if((p[0] & 0xf8) == 0xf0) { if( (p[0] & 0x07) >= 0x05 // invalid F5...FF characters || (p[1] & 0xc0) != 0x80 || (p[2] & 0xc0) != 0x80 || (p[3] & 0xc0) != 0x80 || (p[0] == 0xf0 && (p[1] & 0x30) == 0) // overlong || (p[0] == 0xf4 && p[1] > 0x8f) || p[0] > 0xf4 // > U+10FFFF ) return false; p += 4; return true; } return false; };
86 Объявляет — auto const fail_fast = [&]() { if(cp_[0] < 128) { return false; } const auto& p = cp_; // alias, only to keep this code similar to valid() above const auto known_only = p_ - cp_; if (known_only == 1) { if((p[0] & 0xe0) == 0xc0) { return ((p[0] & 0x1e) == 0); // overlong } if((p[0] & 0xf0) == 0xe0) { return false; } if((p[0] & 0xf8) == 0xf0) { return ((p[0] & 0x07) >= 0x05); // invalid F5...FF characters } } else if (known_only == 2) { if((p[0] & 0xe0) == 0xc0) { return ((p[1] & 0xc0) != 0x80 || (p[0] & 0x1e) == 0); // overlong } if((p[0] & 0xf0) == 0xe0) { return ( (p[1] & 0xc0) != 0x80 || (p[0] == 0xe0 && (p[1] & 0x20) == 0) // overlong || (p[0] == 0xed && (p[1] & 0x20) == 0x20)); // surrogate } if((p[0] & 0xf8) == 0xf0) { return ( (p[0] & 0x07) >= 0x05 // invalid F5...FF characters || (p[1] & 0xc0) != 0x80 || (p[0] == 0xf0 && (p[1] & 0x30) == 0) // overlong || (p[0] == 0xf4 && p[1] > 0x8f) || p[0] > 0xf4); // > U+10FFFF } } else if (known_only == 3) { if((p[0] & 0xe0) == 0xc0) { return ( (p[1] & 0xc0) != 0x80 || (p[0] & 0x1e) == 0); // overlong } if((p[0] & 0xf0) == 0xe0) { return ( (p[1] & 0xc0) != 0x80 || (p[2] & 0xc0) != 0x80 || (p[0] == 0xe0 && (p[1] & 0x20) == 0) // overlong || (p[0] == 0xed && (p[1] & 0x20) == 0x20)); // surrogate //|| (p[0] == 0xef && p[1] == 0xbf && (p[2] & 0xfe) == 0xbe) // U+FFFE or U+FFFF } if((p[0] & 0xf8) == 0xf0) { return ( (p[0] & 0x07) >= 0x05 // invalid F5...FF characters || (p[1] & 0xc0) != 0x80 || (p[2] & 0xc0) != 0x80 || (p[0] == 0xf0 && (p[1] & 0x30) == 0) // overlong || (p[0] == 0xf4 && p[1] > 0x8f) || p[0] > 0xf4); // > U+10FFFF } } return true; };
158 Объявляет — auto const needed = [](std::uint8_t const v) { if(v < 128) return 1; if(v < 192) return 0; if(v < 224) return 2; if(v < 240) return 3; if(v < 248) return 4; return 0; };
174 Объявляет — auto const end = in + size;
177 Если (need_ > 0)
180   Объявляет — auto n = (std::min)(size, need_);
181   Обновляет size операцией -= с n
182   Обновляет need_ операцией -= с n
185   Цикл с условием — while(n--)
186     Записывает в *p_++ значение *in++
187   Вызывает BOOST_ASSERT(p_ <= cp_ + 4)
190   Если (need_ > 0)
193     Вызывает BOOST_ASSERT(in == end)
198     Возвращает ! fail_fast()
202   Объявляет — std::uint8_t const* p = &cp_[0];
203   Если (! valid(p))
204     Возвращает false
205   Записывает в p_ значение cp_
208 Если (size <= sizeof(std::size_t))
209   Переходит к метке — goto slow;
213 Объявляет — auto const in0 = in;
214 Объявляет — auto last = reinterpret_cast<std::uint8_t const*>( ((reinterpret_cast<std::uintptr_t>(in) + sizeof(std::size_t) - 1) / sizeof(std::size_t)) * sizeof(std::size_t));
219 Цикл с условием — while(in < last)
221   Если (*in & 0x80)
224     Записывает в size значение size - (in - in0)
225     Переходит к метке — goto slow;
227   Операция — ++in
229 Записывает в size значение size - (in - in0)
234 Объявляет — auto const in0 = in;
235 Объявляет — auto last = in + size - 7;
236 Объявляет — auto constexpr mask = static_cast< std::size_t>(0x8080808080808080 & ~std::size_t{0});
238 Цикл с условием — while(in < last)
240   Ветка препроцессора — #if 0
241     Объявляет — std::size_t temp;
242     Вызывает std::memcpy(&temp, in, sizeof(temp))
243     Если ((temp & mask) != 0)
243       Операция — 
244     Ветка препроцессора — #else
246       Если ((*reinterpret_cast<std::size_t const*>(in) & mask) != 0)
246         Операция — 
249   Записывает в size значение size - (in - in0)
250   Переходит к метке — goto slow;
252   Обновляет in операцией += с sizeof(std::size_t)
255 Обновляет last операцией += с 4
256 Цикл с условием — while(in < last)
257   Если (! valid(in))
258     Возвращает false
259 Переходит к метке — goto tail;
262 Операция — slow: // Slow loop: Full validation on one code point at a time { auto last = in + size - 3; while(in < last) if(! valid(in)) return false; }
271 Операция — tail: // Handle the remaining bytes. The last // characters could split a code point so // we save the partial code point for later. // // On entry to the loop, `in` points to the // beginning of a code point. // for(;;) { // Number of chars left auto n = end - in; if(! n) break; // Chars we need to finish this code point auto const need = needed(*in); if(need == 0) return false; if(need <= n) { // Check a whole code point if(! valid(in)) return false; } else { // Calculate how many chars we need // to finish this partial code point need_ = need - n; // Save the partial code point while(n--) *p_++ = *in++; BOOST_ASSERT(in == end); BOOST_ASSERT(p_ <= cp_ + 4); // Do partial validation on the incomplete // code point, this is called "Fail fast" // in Autobahn|Testsuite parlance. return ! fail_fast(); } }
314 Возвращает true
```

<a id="sym-1623776"></a>

## boost::beast::websocket::detail::utf8_checker::write::__anon485c74520102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.ipp, строка 45 · function

```
boost::beast::websocket::detail::utf8_checker::write::__anon485c74520102(std::uint8_t const*& p)
```

Лямбда AST · строки 45–85

```
44 Захват лямбды — []
46 Если (p[0] < 128)
48   Операция — ++p
49   Возвращает true
51 Если ((p[0] & 0xe0) == 0xc0)
53   Если ( (p[1] & 0xc0) != 0x80 || (p[0] & 0x1e) == 0)
55     Возвращает false
56   Обновляет p операцией += с 2
57   Возвращает true
59 Если ((p[0] & 0xf0) == 0xe0)
61   Если ( (p[1] & 0xc0) != 0x80 || (p[2] & 0xc0) != 0x80 || (p[0] == 0xe0 && (p[1] & 0x20) == 0) // overlong || (p[0] == 0xed && (p[1] & 0x20) == 0x20) // surrogate //|| (p[0] == 0xef && p[1] == 0xbf && (p[2] & 0xfe) == 0xbe) // U+FFFE or U+FFFF )
67     Возвращает false
68   Обновляет p операцией += с 3
69   Возвращает true
71 Если ((p[0] & 0xf8) == 0xf0)
73   Если ( (p[0] & 0x07) >= 0x05 // invalid F5...FF characters || (p[1] & 0xc0) != 0x80 || (p[2] & 0xc0) != 0x80 || (p[3] & 0xc0) != 0x80 || (p[0] == 0xf0 && (p[1] & 0x30) == 0) // overlong || (p[0] == 0xf4 && p[1] > 0x8f) || p[0] > 0xf4 // > U+10FFFF )
80     Возвращает false
81   Обновляет p операцией += с 4
82   Возвращает true
84 Возвращает false
```

<a id="sym-1623777"></a>

## boost::beast::websocket::detail::utf8_checker::write::__anon485c74520202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.ipp, строка 88 · function

```
boost::beast::websocket::detail::utf8_checker::write::__anon485c74520202()
```

Лямбда AST · строки 88–157

```
87 Захват лямбды — [&]
89 Если (cp_[0] < 128)
91   Возвращает false
94 Объявляет — const auto& p = cp_;
95 Объявляет — const auto known_only = p_ - cp_;
96 Если (known_only == 1)
98   Если ((p[0] & 0xe0) == 0xc0)
100     Возвращает ((p[0] & 0x1e) == 0)
102   Если ((p[0] & 0xf0) == 0xe0)
104     Возвращает false
106   Если ((p[0] & 0xf8) == 0xf0)
108     Возвращает ((p[0] & 0x07) >= 0x05)
111 Иначе
111   Если (known_only == 2)
113     Если ((p[0] & 0xe0) == 0xc0)
115       Возвращает ((p[1] & 0xc0) != 0x80 || (p[0] & 0x1e) == 0)
118     Если ((p[0] & 0xf0) == 0xe0)
120       Возвращает ( (p[1] & 0xc0) != 0x80 || (p[0] == 0xe0 && (p[1] & 0x20) == 0) // overlong || (p[0] == 0xed && (p[1] & 0x20) == 0x20))
124     Если ((p[0] & 0xf8) == 0xf0)
126       Возвращает ( (p[0] & 0x07) >= 0x05 // invalid F5...FF characters || (p[1] & 0xc0) != 0x80 || (p[0] == 0xf0 && (p[1] & 0x30) == 0) // overlong || (p[0] == 0xf4 && p[1] > 0x8f) || p[0] > 0xf4)
132   Иначе
132     Если (known_only == 3)
134       Если ((p[0] & 0xe0) == 0xc0)
136         Возвращает ( (p[1] & 0xc0) != 0x80 || (p[0] & 0x1e) == 0)
139       Если ((p[0] & 0xf0) == 0xe0)
141         Возвращает ( (p[1] & 0xc0) != 0x80 || (p[2] & 0xc0) != 0x80 || (p[0] == 0xe0 && (p[1] & 0x20) == 0) // overlong || (p[0] == 0xed && (p[1] & 0x20) == 0x20))
147       Если ((p[0] & 0xf8) == 0xf0)
149         Возвращает ( (p[0] & 0x07) >= 0x05 // invalid F5...FF characters || (p[1] & 0xc0) != 0x80 || (p[2] & 0xc0) != 0x80 || (p[0] == 0xf0 && (p[1] & 0x30) == 0) // overlong || (p[0] == 0xf4 && p[1] > 0x8f) || p[0] > 0xf4)
156 Возвращает true
```

<a id="sym-1623778"></a>

## boost::beast::websocket::detail::utf8_checker::write::__anon485c74520302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.ipp, строка 160 · function

```
boost::beast::websocket::detail::utf8_checker::write::__anon485c74520302(std::uint8_t const v)
```

Лямбда AST · строки 160–172

```
159 Захват лямбды — []
161 Если (v < 128)
162   Возвращает 1
163 Если (v < 192)
164   Возвращает 0
165 Если (v < 224)
166   Возвращает 2
167 Если (v < 240)
168   Возвращает 3
169 Если (v < 248)
170   Возвращает 4
171 Возвращает 0
```

<a id="sym-1623779"></a>

## boost::beast::websocket::detail::check_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/detail/utf8_checker.ipp, строка 318 · function

```
bool boost::beast::websocket::detail::check_utf8(char const * p,std::size_t n)
```

AST · строки 318–324

```
320 Объявляет — utf8_checker c;
321 Если (! c.write(reinterpret_cast<const uint8_t*>(p), n))
322   Возвращает false
323 Возвращает c.finish()
```

<a id="sym-1623780"></a>

## boost::beast::websocket::detail::impl_base::build_response_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 42 · function

```
void boost::beast::websocket::detail::impl_base::build_response_pmd(http::response<http::string_body> & res,http::request<Body,http::basic_fields<Allocator>> const & req)
```

AST · строки 42–51

```
47 Объявляет — pmd_offer offer;
48 Объявляет — pmd_offer unused;
49 Вызывает pmd_read(offer, req)
50 Вызывает pmd_negotiate(res, unused, offer, pmd_opts_)
```

<a id="sym-1623781"></a>

## boost::beast::websocket::detail::impl_base::build_response_pmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 56 · function

```
void boost::beast::websocket::detail::impl_base::build_response_pmd(http::response<http::string_body> &,http::request<Body,http::basic_fields<Allocator>> const &)
```

AST · строки 56–61

```
60 Пустое тело функции.
```

<a id="sym-1623782"></a>

## boost::beast::websocket::stream::impl_type::build_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 69 · function

```
response_type boost::beast::websocket::stream::impl_type::build_response(http::request<Body,http::basic_fields<Allocator>> const & req,Decorator const & decorator,error_code & result)
```

AST · строки 69–157

```
75 Объявляет — auto const decorate = [this, &decorator](response_type& res) { decorator_opt(res); decorator(res); if(! res.count(http::field::server)) res.set(http::field::server, string_view(BOOST_BEAST_VERSION_STRING)); };
84 Объявляет — auto err = [&](error e) { result = e; response_type res; res.version(req.version()); res.result(http::status::bad_request); res.body() = result.message(); res.prepare_payload(); decorate(res); return res; };
96 Если (req.version() != 11)
97   Возвращает err(error::bad_http_version)
98 Если (req.method() != http::verb::get)
99   Возвращает err(error::bad_method)
100 Если (! req.count(http::field::host))
101   Возвращает err(error::no_host)
103 Объявляет — auto const it = req.find(http::field::connection);
104 Если (it == req.end())
105   Возвращает err(error::no_connection)
106 Если (! http::token_list{it->value()}.exists("upgrade"))
107   Возвращает err(error::no_connection_upgrade)
110 Объявляет — auto const it = req.find(http::field::upgrade);
111 Если (it == req.end())
112   Возвращает err(error::no_upgrade)
113 Если (! http::token_list{it->value()}.exists("websocket"))
114   Возвращает err(error::no_upgrade_websocket)
116 Объявляет — string_view key;
118 Объявляет — auto const it = req.find(http::field::sec_websocket_key);
119 Если (it == req.end())
120   Возвращает err(error::no_sec_key)
121 Записывает в key значение it->value()
122 Если (key.size() > detail::sec_ws_key_type::static_capacity)
123   Возвращает err(error::bad_sec_key)
126 Объявляет — auto const it = req.find(http::field::sec_websocket_version);
127 Если (it == req.end())
128   Возвращает err(error::no_sec_version)
129 Если (it->value() != "13")
131   Объявляет — response_type res;
132   Вызывает res.result(http::status::upgrade_required)
133   Вызывает res.version(req.version())
134   Вызывает res.set(http::field::sec_websocket_version, "13")
135   Записывает в result значение error::bad_sec_version
136   Записывает в res.body() значение result.message()
137   Вызывает res.prepare_payload()
138   Вызывает decorate(res)
139   Возвращает res
143 Объявляет — response_type res;
144 Вызывает res.result(http::status::switching_protocols)
145 Вызывает res.version(req.version())
146 Вызывает res.set(http::field::upgrade, "websocket")
147 Вызывает res.set(http::field::connection, "Upgrade")
149 Объявляет — detail::sec_ws_accept_type acc;
150 Вызывает detail::make_sec_ws_accept(acc, key)
151 Вызывает res.set(http::field::sec_websocket_accept, to_string_view(acc))
153 Вызывает this->build_response_pmd(res, req)
154 Вызывает decorate(res)
155 Записывает в result значение {}
156 Возвращает res
```

<a id="sym-1623783"></a>

## boost::beast::websocket::stream::impl_type::build_response::__anon84e3e9e50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 77 · function

```
boost::beast::websocket::stream::impl_type::build_response::__anon84e3e9e50102(response_type& res)
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — [this, &decorator]
78 Вызывает decorator_opt(res)
79 Вызывает decorator(res)
80 Если (! res.count(http::field::server))
81   Вызывает res.set(http::field::server, string_view(BOOST_BEAST_VERSION_STRING))
```

<a id="sym-1623784"></a>

## boost::beast::websocket::stream::impl_type::build_response::__anon84e3e9e50202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 86 · function

```
boost::beast::websocket::stream::impl_type::build_response::__anon84e3e9e50202(error e)
```

Лямбда AST · строки 86–95

```
85 Захват лямбды — [&]
87 Записывает в result значение e
88 Объявляет — response_type res;
89 Вызывает res.version(req.version())
90 Вызывает res.result(http::status::bad_request)
91 Записывает в res.body() значение result.message()
92 Вызывает res.prepare_payload()
93 Вызывает decorate(res)
94 Возвращает res
```

<a id="sym-1623785"></a>

## boost::beast::websocket::stream::response_op::response_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 181 · function

```
boost::beast::websocket::stream::response_op::response_op(Handler_ && h,boost::shared_ptr<impl_type> const & sp,http::request<Body,http::basic_fields<Allocator>> const & req,Decorator const & decorator,bool cont=false)
```

AST · строки 181–206

```
188 Инициализирует — : stable_async_base<Handler, beast::executor_type<stream>>( std::forward<Handler_>(h), sp->stream().get_executor()) , wp_(sp) , res_(beast::allocate_stable<response_type>(*this, sp->build_response(req, decorator, result_)))
196 Объявляет — auto itr = req.find(http::field::expect);
197 Если (itr != req.end() && iequals(itr->value(), "100-continue"))
199   Вызывает res_100_.version(res_.version())
200   Вызывает res_100_.set(http::field::server, res_[http::field::server])
201   Вызывает res_100_.result(http::status::continue_)
202   Вызывает res_100_.prepare_payload()
203   Записывает в needs_res_100_ значение true
205 Вызывает (*this)({}, 0, cont)
```

<a id="sym-1623786"></a>

## boost::beast::websocket::stream::response_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 208 · function

```
void boost::beast::websocket::stream::response_op::operator ()(error_code ec={},std::size_t bytes_transferred=0,bool cont=true)
```

AST с фрагментами · строки 208–261

```
213 Вызывает boost::ignore_unused(bytes_transferred)
214 Объявляет — auto sp = wp_.lock();
215 Если (! sp)
217   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
218   Возвращает this->complete(cont, ec)
220 Объявляет — auto& impl = *sp;
221 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
237 Операция — BOOST_ASIO_CORO_YIELD { BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "websocket::async_accept"))
243 Вызывает http::async_write( impl.stream(), res_, std::move(*this))
```

<a id="sym-1623787"></a>

## boost::beast::websocket::stream::accept_op::accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 284 · function

```
boost::beast::websocket::stream::accept_op::accept_op(Handler_ && h,boost::shared_ptr<impl_type> const & sp,Decorator const & decorator,Buffers const & buffers)
```

AST · строки 284–309

```
289 Инициализирует — : stable_async_base<Handler, beast::executor_type<stream>>( std::forward<Handler_>(h), sp->stream().get_executor()) , wp_(sp) , p_(beast::allocate_stable< http::request_parser<http::empty_body>>(*this)) , d_(decorator)
298 Объявляет — auto& impl = *sp;
299 Вызывает impl.reset()
300 Объявляет — error_code ec;
301 Объявляет — auto const mb = beast::detail::dynamic_buffer_prepare( impl.rd_buf, buffer_bytes(buffers), ec, error::buffer_overflow);
305 Если (! ec)
306   Вызывает impl.rd_buf.commit( net::buffer_copy(*mb, buffers))
308 Вызывает (*this)(ec)
```

<a id="sym-1623788"></a>

## boost::beast::websocket::stream::accept_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 311 · function

```
void boost::beast::websocket::stream::accept_op::operator ()(error_code ec={},std::size_t bytes_transferred=0,bool cont=true)
```

AST с фрагментами · строки 311–365

```
316 Вызывает boost::ignore_unused(bytes_transferred)
317 Объявляет — auto sp = wp_.lock();
318 Если (! sp)
320   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
321   Возвращает this->complete(cont, ec)
323 Объявляет — auto& impl = *sp;
324 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
342 Если (ec == http::error::end_of_stream)
344   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::closed)
346 Если (impl.check_stop_now(ec))
347   Переходит к метке — goto upcall;
353 Объявляет — auto const req = p_.release();
354 Объявляет — auto const decorator = d_;
356 Вызывает response_op<Handler>( this->release_handler(), sp, req, decorator, true)
359 Завершает вызов без значения
362 Операция — upcall: this->complete(cont, ec);
```

<a id="sym-1623789"></a>

## boost::beast::websocket::stream::run_response_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 377 · function

```
executor_type boost::beast::websocket::stream::run_response_op::get_executor() const
```

AST · строки 377–380

```
379 Возвращает self->stream().get_executor()
```

<a id="sym-1623790"></a>

## boost::beast::websocket::stream::run_response_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 387 · function

```
void boost::beast::websocket::stream::run_response_op::operator ()(AcceptHandler && h,http::request<Body,http::basic_fields<Allocator>> const * m,Decorator const & d)
```

AST · строки 387–405

```
397 Операция — static_assert( beast::detail::is_invocable<AcceptHandler, void(error_code)>::value, "AcceptHandler type requirements not met");
402 Вызывает response_op< typename std::decay<AcceptHandler>::type>( std::forward<AcceptHandler>(h), self, *m, d)
```

<a id="sym-1623791"></a>

## boost::beast::websocket::stream::run_accept_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 417 · function

```
executor_type boost::beast::websocket::stream::run_accept_op::get_executor() const
```

AST · строки 417–420

```
419 Возвращает self->stream().get_executor()
```

<a id="sym-1623792"></a>

## boost::beast::websocket::stream::run_accept_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 427 · function

```
void boost::beast::websocket::stream::run_accept_op::operator ()(AcceptHandler && h,Decorator const & d,Buffers const & b)
```

AST · строки 427–448

```
436 Операция — static_assert( beast::detail::is_invocable<AcceptHandler, void(error_code)>::value, "AcceptHandler type requirements not met");
441 Вызывает accept_op< typename std::decay<AcceptHandler>::type, Decorator>( std::forward<AcceptHandler>(h), self, d, b)
```

<a id="sym-1623793"></a>

## boost::beast::websocket::stream::do_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 458 · function

```
void boost::beast::websocket::stream::do_accept(http::request<Body,http::basic_fields<Allocator>> const & req,Decorator const & decorator,error_code & ec)
```

AST · строки 458–494

```
464 Вызывает impl_->change_status(status::handshake)
466 Объявляет — error_code result;
467 Объявляет — auto const res = impl_->build_response(req, decorator, result);
469 Объявляет — auto itr = req.find(http::field::expect);
470 Если (itr != req.end() && iequals(itr->value(), "100-continue"))
472   Объявляет — http::response<http::empty_body> res_100;
473   Вызывает res_100.version(res.version())
474   Вызывает res_100.set(http::field::server, res[http::field::server])
475   Вызывает res_100.result(http::status::continue_)
476   Вызывает res_100.prepare_payload()
477   Вызывает http::write(impl_->stream(), res_100, ec)
478   Если (ec)
479     Завершает вызов без значения
482 Вызывает http::write(impl_->stream(), res, ec)
483 Если (ec)
484   Завершает вызов без значения
485 Вызывает BOOST_BEAST_ASSIGN_EC(ec, result)
486 Если (ec)
490   Завершает вызов без значения
492 Вызывает impl_->do_pmd_config(res)
493 Вызывает impl_->open(role_type::server)
```

<a id="sym-1623794"></a>

## boost::beast::websocket::stream::do_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 500 · function

```
void boost::beast::websocket::stream::do_accept(Buffers const & buffers,Decorator const & decorator,error_code & ec)
```

AST · строки 500–523

```
505 Вызывает impl_->reset()
506 Объявляет — auto const mb = beast::detail::dynamic_buffer_prepare( impl_->rd_buf, buffer_bytes(buffers), ec, error::buffer_overflow);
510 Если (ec)
511   Завершает вызов без значения
512 Вызывает impl_->rd_buf.commit(net::buffer_copy(*mb, buffers))
514 Объявляет — http::request_parser<http::empty_body> p;
515 Вызывает http::read(next_layer(), impl_->rd_buf, p, ec)
516 Если (ec == http::error::end_of_stream)
518   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::closed)
520 Если (ec)
521   Завершает вызов без значения
522 Вызывает do_accept(p.get(), decorator, ec)
```

<a id="sym-1623795"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 530 · function

```
void boost::beast::websocket::stream::accept()
```

AST · строки 530–538

```
532 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
534 Объявляет — error_code ec;
535 Вызывает accept(ec)
536 Если (ec)
537   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
```

<a id="sym-1623796"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 543 · function

```
void boost::beast::websocket::stream::accept(error_code & ec)
```

AST · строки 543–550

```
545 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
547 Вызывает do_accept( net::const_buffer{}, &default_decorate_res, ec)
```

<a id="sym-1623797"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 557 · function

```
std::enable_if<!http::detail::is_header<ConstBufferSequence>::value>::type boost::beast::websocket::stream::accept(ConstBufferSequence const & buffers)
```

AST · строки 557–568

```
559 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
561 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
564 Объявляет — error_code ec;
565 Вызывает accept(buffers, ec)
566 Если (ec)
567   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
```

<a id="sym-1623798"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 574 · function

```
std::enable_if<!http::detail::is_header<ConstBufferSequence>::value>::type boost::beast::websocket::stream::accept(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 574–583

```
577 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
579 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
582 Вызывает do_accept(buffers, &default_decorate_res, ec)
```

<a id="sym-1623799"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 590 · function

```
void boost::beast::websocket::stream::accept(http::request<Body,http::basic_fields<Allocator>> const & req)
```

AST · строки 590–600

```
594 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
596 Объявляет — error_code ec;
597 Вызывает accept(req, ec)
598 Если (ec)
599   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
```

<a id="sym-1623800"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 606 · function

```
void boost::beast::websocket::stream::accept(http::request<Body,http::basic_fields<Allocator>> const & req,error_code & ec)
```

AST · строки 606–615

```
611 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
613 Вызывает impl_->reset()
614 Вызывает do_accept(req, &default_decorate_res, ec)
```

<a id="sym-1623801"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 622 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1(AcceptHandler)
```

Границы Ctags · строки 622–640

```
631 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
633 Возвращает net::async_initiate< AcceptHandler, void(error_code)>( run_accept_op{impl_}, handler, &default_decorate_res, net::const_buffer{})
```

<a id="sym-1623802"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 646 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1(AcceptHandler)
```

Границы Ctags · строки 646–671

```
659 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
661 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
664 Возвращает net::async_initiate< AcceptHandler, void(error_code)>( run_accept_op{impl_}, handler, &default_decorate_res, buffers)
```

<a id="sym-1623803"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/accept.hpp, строка 677 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1(AcceptHandler)
```

Границы Ctags · строки 677–692

```
683 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
685 Возвращает net::async_initiate< AcceptHandler, void(error_code)>( run_response_op{impl_}, handler, &req, &default_decorate_res)
```

<a id="sym-1623804"></a>

## boost::beast::websocket::stream::close_op::close_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/close.hpp, строка 51 · function

```
boost::beast::websocket::stream::close_op::close_op(Handler_ && h,boost::shared_ptr<impl_type> const & sp,close_reason const & cr)
```

AST · строки 51–67

```
55 Инициализирует — : stable_async_base<Handler, beast::executor_type<stream>>( std::forward<Handler_>(h), sp->stream().get_executor()) , wp_(sp) , fb_(beast::allocate_stable< detail::frame_buffer>(*this))
64 Вызывает sp->template write_close< flat_static_buffer_base>(fb_, cr)
66 Вызывает (*this)({}, 0, false)
```

<a id="sym-1623805"></a>

## boost::beast::websocket::stream::close_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/close.hpp, строка 70 · function

```
void boost::beast::websocket::stream::close_op::operator ()(error_code ec={},std::size_t bytes_transferred=0,bool cont=true)
```

AST с фрагментами · строки 70–297

```
75 Объявляет — using beast::detail::clamp;
76 Объявляет — auto sp = wp_.lock();
77 Если (! sp)
79   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
80   Возвращает this->complete(cont, ec)
82 Объявляет — auto& impl = *sp;
83 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
112 Вызывает BOOST_ASSERT(impl.wr_block.is_locked(this))
```

<a id="sym-1623806"></a>

## boost::beast::websocket::stream::run_close_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/close.hpp, строка 309 · function

```
executor_type boost::beast::websocket::stream::run_close_op::get_executor() const
```

AST · строки 309–312

```
311 Возвращает self->stream().get_executor()
```

<a id="sym-1623807"></a>

## boost::beast::websocket::stream::run_close_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/close.hpp, строка 316 · function

```
void boost::beast::websocket::stream::run_close_op::operator ()(CloseHandler && h,close_reason const & cr)
```

AST · строки 316–334

```
324 Операция — static_assert( beast::detail::is_invocable<CloseHandler, void(error_code)>::value, "CloseHandler type requirements not met");
329 Вызывает close_op< typename std::decay<CloseHandler>::type>( std::forward<CloseHandler>(h), self, cr)
```

<a id="sym-1623808"></a>

## boost::beast::websocket::stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/close.hpp, строка 342 · function

```
void boost::beast::websocket::stream::close(close_reason const & cr)
```

AST · строки 342–350

```
344 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
346 Объявляет — error_code ec;
347 Вызывает close(cr, ec)
348 Если (ec)
349   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
```

<a id="sym-1623809"></a>

## boost::beast::websocket::stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/close.hpp, строка 355 · function

```
void boost::beast::websocket::stream::close(close_reason const & cr,error_code & ec)
```

AST · строки 355–456

```
357 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
359 Объявляет — using beast::detail::clamp;
360 Объявляет — auto& impl = *impl_;
361 Записывает в ec значение {}
362 Если (impl.check_stop_now(ec))
363   Завершает вызов без значения
364 Вызывает BOOST_ASSERT(! impl.rd_close)
368 Вызывает BOOST_ASSERT(! impl.wr_close)
372 Записывает в impl.wr_close значение true
373 Вызывает impl.change_status(status::closing)
374 Объявляет — detail::frame_buffer fb;
375 Вызывает impl.template write_close<flat_static_buffer_base>(fb, cr)
376 Вызывает net::write(impl.stream(), fb.data(), ec)
377 Если (impl.check_stop_now(ec))
378   Завершает вызов без значения
382 Объявляет — error_code ev;
383 Если (impl.rd_remain > 0)
384   Переходит к метке — goto read_payload;
385 Цикл — for(;;)
388   Цикл с условием — while(! impl.parse_fh( impl.rd_fh, impl.rd_buf, ev))
391     Если (ev)
394       Возвращает do_fail(close_code::none, ev, ec)
396     Вызывает impl.rd_buf.commit(impl.stream().read_some( impl.rd_buf.prepare(read_size( impl.rd_buf, impl.rd_buf.max_size())), ec))
399     Если (impl.check_stop_now(ec))
400       Завершает вызов без значения
403   Если (detail::is_control(impl.rd_fh.op))
406     Если (impl.rd_fh.op != detail::opcode::close)
408       Вызывает impl.rd_buf.consume(clamp(impl.rd_fh.len))
409       Переходит к следующей итерации — continue;
414     Вызывает BOOST_ASSERT(! impl.rd_close)
415     Записывает в impl.rd_close значение true
416     Объявляет — auto const mb = buffers_prefix( clamp(impl.rd_fh.len), impl.rd_buf.data());
419     Если (impl.rd_fh.len > 0 && impl.rd_fh.mask)
420       Вызывает detail::mask_inplace(mb, impl.rd_key)
421     Вызывает detail::read_close(impl.cr, mb, ev)
422     Если (ev)
425       Возвращает do_fail(close_code::none, ev, ec)
427     Вызывает impl.rd_buf.consume(clamp(impl.rd_fh.len))
428     Выходит из ближайшего цикла или switch — break;
431   Операция — read_payload: // Discard message frame while(impl.rd_buf.size() < impl.rd_remain) { impl.rd_remain -= impl.rd_buf.size(); impl.rd_buf.consume(impl.rd_buf.size()); impl.rd_buf.commit( impl.stream().read_some( impl.rd_buf.prepare( read_size( impl.rd_buf, impl.rd_buf.max_size())), ec)); if(impl.check_stop_now(ec)) return; }
447   Вызывает BOOST_ASSERT( impl.rd_buf.size() >= impl.rd_remain)
449   Вызывает impl.rd_buf.consume(clamp(impl.rd_remain))
450   Записывает в impl.rd_remain значение 0
453 Вызывает do_fail(close_code::none, error::closed, ec)
454 Если (ec == error::closed)
455   Записывает в ec значение {}
```

<a id="sym-1623810"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/close.hpp, строка 460 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1(CloseHandler)
```

Границы Ctags · строки 460–472

```
464 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
466 Возвращает net::async_initiate< CloseHandler, void(error_code)>( run_close_op{impl_}, handler, cr)
```

<a id="sym-1623811"></a>

## boost::beast::websocket::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.hpp, строка 34 · prototype

```
BOOST_BEAST_DECL error_code boost::beast::websocket::make_error_code(error e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623812"></a>

## boost::beast::websocket::make_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.hpp, строка 38 · prototype

```
BOOST_BEAST_DECL error_condition boost::beast::websocket::make_error_condition(condition c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623813"></a>

## boost::beast::websocket::detail::error_codes::error_codes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 24 · function

```
boost::beast::websocket::detail::error_codes::error_codes()
```

AST · строки 24–24

```
24 Инициализирует — : error_category(0x065d7edd7687edafu )
24 Пустое тело функции.
```

<a id="sym-1623814"></a>

## boost::beast::websocket::detail::error_codes::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 27 · function

```
const char * boost::beast::websocket::detail::error_codes::name() const
```

AST · строки 27–30

```
29 Возвращает "boost.beast.websocket"
```

<a id="sym-1623815"></a>

## boost::beast::websocket::detail::error_codes::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 34 · function

```
BOOST_BEAST_DECL char const * boost::beast::websocket::detail::error_codes::message(int ev,char *,std::size_t) const
```

AST · строки 34–73

```
36 Выбор ветви — switch(static_cast<error>(ev))
38   Ветка default
39   Ветка error::closed
39     Возвращает "The WebSocket stream was gracefully closed at both endpoints"
40   Ветка error::buffer_overflow
40     Возвращает "The WebSocket operation caused a dynamic buffer overflow"
41   Ветка error::partial_deflate_block
41     Возвращает "The WebSocket stream produced an incomplete deflate block"
42   Ветка error::message_too_big
42     Возвращает "The WebSocket message exceeded the locally configured limit"
44   Ветка error::bad_http_version
44     Возвращает "The WebSocket handshake was not HTTP/1.1"
45   Ветка error::bad_method
45     Возвращает "The WebSocket handshake method was not GET"
46   Ветка error::no_host
46     Возвращает "The WebSocket handshake Host field is missing"
47   Ветка error::no_connection
47     Возвращает "The WebSocket handshake Connection field is missing"
48   Ветка error::no_connection_upgrade
48     Возвращает "The WebSocket handshake Connection field is missing the upgrade token"
49   Ветка error::no_upgrade
49     Возвращает "The WebSocket handshake Upgrade field is missing"
50   Ветка error::no_upgrade_websocket
50     Возвращает "The WebSocket handshake Upgrade field is missing the websocket token"
51   Ветка error::no_sec_key
51     Возвращает "The WebSocket handshake Sec-WebSocket-Key field is missing"
52   Ветка error::bad_sec_key
52     Возвращает "The WebSocket handshake Sec-WebSocket-Key field is invalid"
53   Ветка error::no_sec_version
53     Возвращает "The WebSocket handshake Sec-WebSocket-Version field is missing"
54   Ветка error::bad_sec_version
54     Возвращает "The WebSocket handshake Sec-WebSocket-Version field is invalid"
55   Ветка error::no_sec_accept
55     Возвращает "The WebSocket handshake Sec-WebSocket-Accept field is missing"
56   Ветка error::bad_sec_accept
56     Возвращает "The WebSocket handshake Sec-WebSocket-Accept field is invalid"
57   Ветка error::upgrade_declined
57     Возвращает "The WebSocket handshake was declined by the remote peer"
59   Ветка error::bad_opcode
59     Возвращает "The WebSocket frame contained an illegal opcode"
60   Ветка error::bad_data_frame
60     Возвращает "The WebSocket data frame was unexpected"
61   Ветка error::bad_continuation
61     Возвращает "The WebSocket continuation frame was unexpected"
62   Ветка error::bad_reserved_bits
62     Возвращает "The WebSocket frame contained illegal reserved bits"
63   Ветка error::bad_control_fragment
63     Возвращает "The WebSocket control frame was fragmented"
64   Ветка error::bad_control_size
64     Возвращает "The WebSocket control frame size was invalid"
65   Ветка error::bad_unmasked_frame
65     Возвращает "The WebSocket frame was unmasked"
66   Ветка error::bad_masked_frame
66     Возвращает "The WebSocket frame was masked"
67   Ветка error::bad_size
67     Возвращает "The WebSocket frame size was not canonical"
68   Ветка error::bad_frame_payload
68     Возвращает "The WebSocket frame payload was not valid utf8"
69   Ветка error::bad_close_code
69     Возвращает "The WebSocket close frame reason code was invalid"
70   Ветка error::bad_close_size
70     Возвращает "The WebSocket close frame payload size was invalid"
71   Ветка error::bad_close_payload
71     Возвращает "The WebSocket close frame payload was not valid utf8"
```

<a id="sym-1623816"></a>

## boost::beast::websocket::detail::error_codes::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 76 · function

```
std::string boost::beast::websocket::detail::error_codes::message(int ev) const
```

Возвращает результат message с аргументами ev, nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает message(ev, nullptr, 0)
```

<a id="sym-1623817"></a>

## boost::beast::websocket::detail::error_codes::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 82 · function

```
error_condition boost::beast::websocket::detail::error_codes::default_error_condition(int ev) const
```

AST · строки 82–124

```
84 Выбор ветви — switch(static_cast<error>(ev))
86   Ветка default
87   Ветка error::closed
88   Ветка error::buffer_overflow
89   Ветка error::partial_deflate_block
90   Ветка error::message_too_big
91     Возвращает {ev, *this}
93   Ветка error::bad_http_version
94   Ветка error::bad_method
95   Ветка error::no_host
96   Ветка error::no_connection
97   Ветка error::no_connection_upgrade
98   Ветка error::no_upgrade
99   Ветка error::no_upgrade_websocket
100   Ветка error::no_sec_key
101   Ветка error::bad_sec_key
102   Ветка error::no_sec_version
103   Ветка error::bad_sec_version
104   Ветка error::no_sec_accept
105   Ветка error::bad_sec_accept
106   Ветка error::upgrade_declined
107     Возвращает condition::handshake_failed
109   Ветка error::bad_opcode
110   Ветка error::bad_data_frame
111   Ветка error::bad_continuation
112   Ветка error::bad_reserved_bits
113   Ветка error::bad_control_fragment
114   Ветка error::bad_control_size
115   Ветка error::bad_unmasked_frame
116   Ветка error::bad_masked_frame
117   Ветка error::bad_size
118   Ветка error::bad_frame_payload
119   Ветка error::bad_close_code
120   Ветка error::bad_close_size
121   Ветка error::bad_close_payload
122     Возвращает condition::protocol_violation
```

<a id="sym-1623818"></a>

## boost::beast::websocket::detail::error_conditions::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 131 · function

```
const char * boost::beast::websocket::detail::error_conditions::name() const
```

AST · строки 131–134

```
133 Возвращает "boost.beast.websocket"
```

<a id="sym-1623819"></a>

## boost::beast::websocket::detail::error_conditions::error_conditions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 136 · function

```
boost::beast::websocket::detail::error_conditions::error_conditions()
```

AST · строки 136–136

```
136 Инициализирует — : error_category(0x7a8de5d61799ce9eu)
136 Пустое тело функции.
```

<a id="sym-1623820"></a>

## boost::beast::websocket::detail::error_conditions::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 140 · function

```
BOOST_BEAST_DECL char const * boost::beast::websocket::detail::error_conditions::message(int cv,char *,std::size_t) const
```

AST · строки 140–148

```
142 Выбор ветви — switch(static_cast<condition>(cv))
144   Ветка default
145   Ветка condition::handshake_failed
145     Возвращает "The WebSocket handshake failed"
146   Ветка condition::protocol_violation
146     Возвращает "A WebSocket protocol violation occurred"
```

<a id="sym-1623821"></a>

## boost::beast::websocket::detail::error_conditions::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 151 · function

```
std::string boost::beast::websocket::detail::error_conditions::message(int cv) const
```

Возвращает результат message с аргументами cv, nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает message(cv, nullptr, 0)
```

<a id="sym-1623822"></a>

## boost::beast::websocket::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 160 · function

```
error_code boost::beast::websocket::make_error_code(error e)
```

AST · строки 160–165

```
162 Объявляет — static detail::error_codes const cat{};
163 Возвращает error_code{static_cast< std::underlying_type<error>::type>(e), cat}
```

<a id="sym-1623823"></a>

## boost::beast::websocket::make_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/error.ipp, строка 168 · function

```
error_condition boost::beast::websocket::make_error_condition(condition c)
```

AST · строки 168–173

```
170 Объявляет — static detail::error_conditions const cat{};
171 Возвращает error_condition{static_cast< std::underlying_type<condition>::type>(c), cat}
```

<a id="sym-1623824"></a>

## boost::beast::websocket::stream::handshake_op::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 53 · function

```
boost::beast::websocket::stream::handshake_op::data::data(request_type && req_)
```

AST · строки 53–56

```
54 Инициализирует — : req(std::move(req_))
55 Пустое тело функции.
```

<a id="sym-1623825"></a>

## boost::beast::websocket::stream::handshake_op::handshake_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 66 · function

```
boost::beast::websocket::stream::handshake_op::handshake_op(Handler_ && h,boost::shared_ptr<impl_type> const & sp,request_type && req,detail::sec_ws_key_type key,response_type * res_p)
```

AST · строки 66–86

```
72 Инициализирует — : stable_async_base<Handler, beast::executor_type<stream>>( std::forward<Handler_>(h), sp->stream().get_executor()) , wp_(sp) , key_(key) , res_p_(res_p) , d_(beast::allocate_stable<data>( *this, std::move(req)))
82 Вызывает sp->reset()
83 Если (res_p)
84   Вызывает res_p->result(http::status::internal_server_error)
85 Вызывает (*this)({}, 0, false)
```

<a id="sym-1623826"></a>

## boost::beast::websocket::stream::handshake_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 89 · function

```
void boost::beast::websocket::stream::handshake_op::operator ()(error_code ec={},std::size_t bytes_used=0,bool cont=true)
```

AST с фрагментами · строки 89–186

```
94 Вызывает boost::ignore_unused(bytes_used)
95 Объявляет — auto sp = wp_.lock();
96 Если (! sp)
98   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
99   Возвращает this->complete(cont, ec)
101 Объявляет — auto& impl = *sp;
102 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
118 Если (impl.check_stop_now(ec))
119   Переходит к метке — goto upcall;
122 Операция — BOOST_ASIO_CORO_YIELD { BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "websocket::async_handshake"))
128 Вызывает http::async_read(impl.stream(), impl.rd_buf, d_.p, std::move(*this))
```

<a id="sym-1623827"></a>

## boost::beast::websocket::stream::run_handshake_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 198 · function

```
executor_type boost::beast::websocket::stream::run_handshake_op::get_executor() const
```

AST · строки 198–201

```
200 Возвращает self->stream().get_executor()
```

<a id="sym-1623828"></a>

## boost::beast::websocket::stream::run_handshake_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 204 · function

```
void boost::beast::websocket::stream::run_handshake_op::operator ()(HandshakeHandler && h,request_type && req,detail::sec_ws_key_type key,response_type * res_p)
```

AST · строки 204–223

```
214 Операция — static_assert( beast::detail::is_invocable<HandshakeHandler, void(error_code)>::value, "HandshakeHandler type requirements not met");
219 Вызывает handshake_op< typename std::decay<HandshakeHandler>::type>( std::forward<HandshakeHandler>(h), self, std::move(req), key, res_p)
```

<a id="sym-1623829"></a>

## boost::beast::websocket::stream::do_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 232 · function

```
void boost::beast::websocket::stream::do_handshake(response_type * res_p,string_view host,string_view target,RequestDecorator const & decorator,error_code & ec)
```

AST · строки 232–304

```
239 Если (res_p)
240   Вызывает res_p->result(http::status::internal_server_error)
242 Объявляет — auto& impl = *impl_;
243 Вызывает impl.change_status(status::handshake)
244 Вызывает impl.reset()
245 Объявляет — detail::sec_ws_key_type key;
247 Объявляет — auto const req = impl.build_request( key, host, target, decorator);
249 Вызывает impl.do_pmd_config(req)
250 Вызывает http::write(impl.stream(), req, ec)
252 Если (impl.check_stop_now(ec))
253   Завершает вызов без значения
254 Объявляет — http::response_parser< typename response_type::body_type> p;
256 Вызывает http::read(next_layer(), impl.rd_buf, p, ec)
257 Если (ec == http::error::buffer_overflow)
263   Объявляет — flat_buffer fb;
264   Вызывает fb.commit(net::buffer_copy( fb.prepare(impl.rd_buf.size()), impl.rd_buf.data()))
267   Вызывает impl.rd_buf.clear()
269   Вызывает http::read(next_layer(), fb, p, ec)
269   Операция — ;
271   Если (! ec)
277     Если (fb.size() <= impl.rd_buf.capacity())
279       Вызывает impl.rd_buf.commit(net::buffer_copy( impl.rd_buf.prepare(fb.size()), fb.data()))
283     Иначе
285       Вызывает BOOST_BEAST_ASSIGN_EC(ec, http::error::buffer_overflow)
289 Если (impl.check_stop_now(ec))
290   Завершает вызов без значения
292 Если (res_p)
295   Записывает в *res_p значение p.release()
297 Иначе
300   Записывает в res_p значение &p.get()
303 Вызывает impl.on_response(*res_p, key, ec)
```

<a id="sym-1623830"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 310 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1(HandshakeHandler)
```

Границы Ctags · строки 310–330

```
317 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
319 Объявляет — detail::sec_ws_key_type key;
320 Объявляет — auto req = impl_->build_request( key, host, target, &default_decorate_req);
322 Возвращает net::async_initiate< HandshakeHandler, void(error_code)>( run_handshake_op{impl_}, handler, std::move(req), key, nullptr)
```

<a id="sym-1623831"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 334 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1(HandshakeHandler)
```

Границы Ctags · строки 334–355

```
342 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
344 Объявляет — detail::sec_ws_key_type key;
345 Объявляет — auto req = impl_->build_request( key, host, target, &default_decorate_req);
347 Возвращает net::async_initiate< HandshakeHandler, void(error_code)>( run_handshake_op{impl_}, handler, std::move(req), key, &res)
```

<a id="sym-1623832"></a>

## boost::beast::websocket::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 360 · function

```
void boost::beast::websocket::stream::handshake(string_view host,string_view target)
```

AST · строки 360–370

```
363 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
365 Объявляет — error_code ec;
366 Вызывает handshake( host, target, ec)
368 Если (ec)
369   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
```

<a id="sym-1623833"></a>

## boost::beast::websocket::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 375 · function

```
void boost::beast::websocket::stream::handshake(response_type & res,string_view host,string_view target)
```

AST · строки 375–385

```
379 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
381 Объявляет — error_code ec;
382 Вызывает handshake(res, host, target, ec)
383 Если (ec)
384   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
```

<a id="sym-1623834"></a>

## boost::beast::websocket::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 390 · function

```
void boost::beast::websocket::stream::handshake(string_view host,string_view target,error_code & ec)
```

AST · строки 390–397

```
393 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
395 Вызывает do_handshake(nullptr, host, target, &default_decorate_req, ec)
```

<a id="sym-1623835"></a>

## boost::beast::websocket::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/handshake.hpp, строка 402 · function

```
void boost::beast::websocket::stream::handshake(response_type & res,string_view host,string_view target,error_code & ec)
```

AST · строки 402–411

```
407 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
409 Вызывает do_handshake(&res, host, target, &default_decorate_req, ec)
```

<a id="sym-1623836"></a>

## boost::beast::websocket::stream::ping_op::ping_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 47 · function

```
boost::beast::websocket::stream::ping_op::ping_op(Handler_ && h,boost::shared_ptr<impl_type> const & sp,detail::opcode op,ping_data const & payload)
```

AST · строки 47–64

```
52 Инициализирует — : stable_async_base<Handler, beast::executor_type<stream>>( std::forward<Handler_>(h), sp->stream().get_executor()) , wp_(sp) , fb_(beast::allocate_stable< detail::frame_buffer>(*this))
61 Вызывает sp->template write_ping< flat_static_buffer_base>(fb_, op, payload)
63 Вызывает (*this)({}, 0, false)
```

<a id="sym-1623837"></a>

## boost::beast::websocket::stream::ping_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 66 · function

```
void boost::beast::websocket::stream::ping_op::operator ()(error_code ec={},std::size_t bytes_transferred=0,bool cont=true)
```

AST с фрагментами · строки 66–131

```
71 Вызывает boost::ignore_unused(bytes_transferred)
72 Объявляет — auto sp = wp_.lock();
73 Если (! sp)
75   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
76   Возвращает this->complete(cont, ec)
78 Объявляет — auto& impl = *sp;
79 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
105 Вызывает BOOST_ASSERT(impl.wr_block.is_locked(this))
```

<a id="sym-1623838"></a>

## boost::beast::websocket::stream::idle_ping_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 152 · function

```
executor_type boost::beast::websocket::stream::idle_ping_op::get_executor() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает this->get()
```

<a id="sym-1623839"></a>

## boost::beast::websocket::stream::idle_ping_op::idle_ping_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 157 · function

```
boost::beast::websocket::stream::idle_ping_op::idle_ping_op(boost::shared_ptr<impl_type> const & sp,Executor const & ex)
```

AST · строки 157–181

```
160 Инициализирует — : boost::empty_value<Executor>( boost::empty_init_t{}, ex) , wp_(sp) , fb_(new detail::frame_buffer)
165 Если (! sp->idle_pinging)
168   Объявляет — ping_data payload;
169   Вызывает sp->template write_ping< flat_static_buffer_base>(*fb_, detail::opcode::ping, payload)
173   Записывает в sp->idle_pinging значение true
174   Вызывает (*this)({}, 0)
176 Иначе
```

<a id="sym-1623840"></a>

## boost::beast::websocket::stream::idle_ping_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 183 · function

```
void boost::beast::websocket::stream::idle_ping_op::operator ()(error_code ec={},std::size_t bytes_transferred=0)
```

AST с фрагментами · строки 183–241

```
187 Вызывает boost::ignore_unused(bytes_transferred)
188 Объявляет — auto sp = wp_.lock();
189 Если (! sp)
190   Завершает вызов без значения
191 Объявляет — auto& impl = *sp;
192 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
214 Вызывает BOOST_ASSERT(impl.wr_block.is_locked(this))
```

<a id="sym-1623841"></a>

## boost::beast::websocket::stream::run_ping_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 253 · function

```
executor_type boost::beast::websocket::stream::run_ping_op::get_executor() const
```

AST · строки 253–256

```
255 Возвращает self->stream().get_executor()
```

<a id="sym-1623842"></a>

## boost::beast::websocket::stream::run_ping_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 260 · function

```
void boost::beast::websocket::stream::run_ping_op::operator ()(WriteHandler && h,detail::opcode op,ping_data const & p)
```

AST · строки 260–280

```
269 Операция — static_assert( beast::detail::is_invocable<WriteHandler, void(error_code)>::value, "WriteHandler type requirements not met");
274 Вызывает ping_op< typename std::decay<WriteHandler>::type>( std::forward<WriteHandler>(h), self, op, p)
```

<a id="sym-1623843"></a>

## boost::beast::websocket::stream::ping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 288 · function

```
void boost::beast::websocket::stream::ping(ping_data const & payload)
```

AST · строки 288–294

```
290 Объявляет — error_code ec;
291 Вызывает ping(payload, ec)
292 Если (ec)
293   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
```

<a id="sym-1623844"></a>

## boost::beast::websocket::stream::ping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 299 · function

```
void boost::beast::websocket::stream::ping(ping_data const & payload,error_code & ec)
```

AST · строки 299–309

```
301 Если (impl_->check_stop_now(ec))
302   Завершает вызов без значения
303 Объявляет — detail::frame_buffer fb;
304 Вызывает impl_->template write_ping<flat_static_buffer_base>( fb, detail::opcode::ping, payload)
306 Вызывает net::write(impl_->stream(), fb.data(), ec)
307 Если (impl_->check_stop_now(ec))
308   Завершает вызов без значения
```

<a id="sym-1623845"></a>

## boost::beast::websocket::stream::pong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 314 · function

```
void boost::beast::websocket::stream::pong(ping_data const & payload)
```

AST · строки 314–320

```
316 Объявляет — error_code ec;
317 Вызывает pong(payload, ec)
318 Если (ec)
319   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
```

<a id="sym-1623846"></a>

## boost::beast::websocket::stream::pong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 325 · function

```
void boost::beast::websocket::stream::pong(ping_data const & payload,error_code & ec)
```

AST · строки 325–335

```
327 Если (impl_->check_stop_now(ec))
328   Завершает вызов без значения
329 Объявляет — detail::frame_buffer fb;
330 Вызывает impl_->template write_ping<flat_static_buffer_base>( fb, detail::opcode::pong, payload)
332 Вызывает net::write(impl_->stream(), fb.data(), ec)
333 Если (impl_->check_stop_now(ec))
334   Завершает вызов без значения
```

<a id="sym-1623847"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 339 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1(PingHandler)
```

Границы Ctags · строки 339–352

```
343 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
345 Возвращает net::async_initiate< PingHandler, void(error_code)>( run_ping_op{impl_}, handler, detail::opcode::ping, payload)
```

<a id="sym-1623848"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ping.hpp, строка 356 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT1(PongHandler)
```

Границы Ctags · строки 356–369

```
360 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
362 Возвращает net::async_initiate< PongHandler, void(error_code)>( run_ping_op{impl_}, handler, detail::opcode::pong, payload)
```

<a id="sym-1623849"></a>

## boost::beast::websocket::stream::read_some_op::read_some_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 63 · function

```
boost::beast::websocket::stream::read_some_op::read_some_op(Handler_ && h,boost::shared_ptr<impl_type> const & sp,MutableBufferSequence const & bs)
```

AST · строки 63–77

```
67 Инициализирует — : async_base< Handler, beast::executor_type<stream>>( std::forward<Handler_>(h), sp->stream().get_executor()) , wp_(sp) , bs_(bs) , cb_(bs) , code_(close_code::none)
76 Вызывает (*this)({}, 0, false)
```

<a id="sym-1623850"></a>

## boost::beast::websocket::stream::read_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 79 · function

```
void boost::beast::websocket::stream::read_some_op::operator ()(error_code ec={},std::size_t bytes_transferred=0,bool cont=true)
```

AST с фрагментами · строки 79–731

```
84 Объявляет — using beast::detail::clamp;
85 Объявляет — auto sp = wp_.lock();
86 Если (! sp)
88   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
89   Записывает в bytes_written_ значение 0
90   Возвращает this->complete(cont, ec, bytes_written_)
92 Объявляет — auto& impl = *sp;
93 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
126 Вызывает BOOST_ASSERT(impl.rd_block.is_locked(this))
128 Вызывает BOOST_ASSERT(!ec)
129 Если (impl.check_stop_now(ec))
136   Переходит к метке — goto upcall;
142 Вызывает BOOST_ASSERT(impl.wr_close)
143 Вызывает BOOST_ASSERT(impl.status_ != status::open)
144 Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
145 Переходит к метке — goto upcall;
```

<a id="sym-1623851"></a>

## boost::beast::websocket::stream::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 751 · function

```
boost::beast::websocket::stream::read_op::read_op(Handler_ && h,boost::shared_ptr<impl_type> const & sp,DynamicBuffer & b,std::size_t limit,bool some)
```

AST · строки 751–768

```
757 Инициализирует — : async_base<Handler, beast::executor_type<stream>>( std::forward<Handler_>(h), sp->stream().get_executor()) , wp_(sp) , b_(b) , limit_(limit ? limit : ( std::numeric_limits<std::size_t>::max)()) , some_(some)
767 Вызывает (*this)({}, 0, false)
```

<a id="sym-1623852"></a>

## boost::beast::websocket::stream::read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 770 · function

```
void boost::beast::websocket::stream::read_op::operator ()(error_code ec={},std::size_t bytes_transferred=0,bool cont=true)
```

AST с фрагментами · строки 770–817

```
775 Объявляет — using beast::detail::clamp;
776 Объявляет — auto sp = wp_.lock();
777 Если (! sp)
779   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
780   Записывает в bytes_written_ значение 0
781   Возвращает this->complete(cont, ec, bytes_written_)
783 Объявляет — auto& impl = *sp;
784 Операция — using mutable_buffers_type = typename DynamicBuffer::mutable_buffers_type;
786 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
```

<a id="sym-1623853"></a>

## boost::beast::websocket::stream::run_read_some_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 829 · function

```
executor_type boost::beast::websocket::stream::run_read_some_op::get_executor() const
```

AST · строки 829–832

```
831 Возвращает self->stream().get_executor()
```

<a id="sym-1623854"></a>

## boost::beast::websocket::stream::run_read_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 838 · function

```
void boost::beast::websocket::stream::run_read_some_op::operator ()(ReadHandler && h,MutableBufferSequence const & b)
```

AST · строки 838–857

```
846 Операция — static_assert( beast::detail::is_invocable<ReadHandler, void(error_code, std::size_t)>::value, "ReadHandler type requirements not met");
851 Вызывает read_some_op< typename std::decay<ReadHandler>::type, MutableBufferSequence>( std::forward<ReadHandler>(h), self, b)
```

<a id="sym-1623855"></a>

## boost::beast::websocket::stream::run_read_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 869 · function

```
executor_type boost::beast::websocket::stream::run_read_op::get_executor() const
```

AST · строки 869–872

```
871 Возвращает self->stream().get_executor()
```

<a id="sym-1623856"></a>

## boost::beast::websocket::stream::run_read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 878 · function

```
void boost::beast::websocket::stream::run_read_op::operator ()(ReadHandler && h,DynamicBuffer * b,std::size_t limit,bool some)
```

AST · строки 878–901

```
888 Операция — static_assert( beast::detail::is_invocable<ReadHandler, void(error_code, std::size_t)>::value, "ReadHandler type requirements not met");
893 Вызывает read_op< typename std::decay<ReadHandler>::type, DynamicBuffer>( std::forward<ReadHandler>(h), self, *b, limit, some)
```

<a id="sym-1623857"></a>

## boost::beast::websocket::stream::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 910 · function

```
std::size_t boost::beast::websocket::stream::read(DynamicBuffer & buffer)
```

AST · строки 910–922

```
912 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
914 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
917 Объявляет — error_code ec;
918 Объявляет — auto const bytes_written = read(buffer, ec);
919 Если (ec)
920   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
921 Возвращает bytes_written
```

<a id="sym-1623858"></a>

## boost::beast::websocket::stream::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 928 · function

```
std::size_t boost::beast::websocket::stream::read(DynamicBuffer & buffer,error_code & ec)
```

AST · строки 928–944

```
930 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
932 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
935 Объявляет — std::size_t bytes_written = 0;
936 Тело цикла — do
938   Обновляет bytes_written операцией += с read_some(buffer, 0, ec)
939   Если (ec)
940     Возвращает bytes_written
936 Условие продолжения — (! is_message_done())
943 Возвращает bytes_written
```

<a id="sym-1623859"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 948 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2(ReadHandler)
```

Границы Ctags · строки 948–965

```
952 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
954 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
957 Возвращает net::async_initiate< ReadHandler, void(error_code, std::size_t)>( run_read_op{impl_}, handler, &buffer, 0, false)
```

<a id="sym-1623860"></a>

## boost::beast::websocket::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 973 · function

```
std::size_t boost::beast::websocket::stream::read_some(DynamicBuffer & buffer,std::size_t limit)
```

AST · строки 973–988

```
977 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
979 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
982 Объявляет — error_code ec;
983 Объявляет — auto const bytes_written = read_some(buffer, limit, ec);
985 Если (ec)
986   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
987 Возвращает bytes_written
```

<a id="sym-1623861"></a>

## boost::beast::websocket::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 994 · function

```
std::size_t boost::beast::websocket::stream::read_some(DynamicBuffer & buffer,std::size_t limit,error_code & ec)
```

AST · строки 994–1017

```
999 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
1001 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
1004 Объявляет — using beast::detail::clamp;
1005 Если (! limit)
1006   Записывает в limit значение (std::numeric_limits<std::size_t>::max)()
1007 Объявляет — auto const size = clamp(impl_->read_size_hint_db(buffer), limit);
1009 Вызывает BOOST_ASSERT(size > 0)
1010 Объявляет — auto mb = beast::detail::dynamic_buffer_prepare( buffer, size, ec, error::buffer_overflow);
1012 Если (impl_->check_stop_now(ec))
1013   Возвращает 0
1014 Объявляет — auto const bytes_written = read_some(*mb, ec);
1015 Вызывает buffer.commit(bytes_written)
1016 Возвращает bytes_written
```

<a id="sym-1623862"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 1021 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2(ReadHandler)
```

Границы Ctags · строки 1021–1041

```
1028 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
1030 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
1033 Возвращает net::async_initiate< ReadHandler, void(error_code, std::size_t)>( run_read_op{impl_}, handler, &buffer, limit, true)
```

<a id="sym-1623863"></a>

## boost::beast::websocket::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 1049 · function

```
std::size_t boost::beast::websocket::stream::read_some(MutableBufferSequence const & buffers)
```

AST · строки 1049–1062

```
1052 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
1054 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
1057 Объявляет — error_code ec;
1058 Объявляет — auto const bytes_written = read_some(buffers, ec);
1059 Если (ec)
1060   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
1061 Возвращает bytes_written
```

<a id="sym-1623864"></a>

## boost::beast::websocket::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 1068 · function

```
std::size_t boost::beast::websocket::stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

AST · строки 1068–1398

```
1072 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
1074 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
1077 Объявляет — using beast::detail::clamp;
1078 Объявляет — auto& impl = *impl_;
1079 Объявляет — close_code code{};
1080 Объявляет — std::size_t bytes_written = 0;
1081 Записывает в ec значение {}
1083 Если (impl.check_stop_now(ec))
1084   Возвращает bytes_written
1085 Операция — loop: // See if we need to read a frame header. This // condition is structured to give the decompressor // a chance to emit the final empty deflate block // if(impl.rd_remain == 0 && ( ! impl.rd_fh.fin || impl.rd_done)) { // Read frame header error_code result; while(! impl.parse_fh(impl.rd_fh, impl.rd_buf, result)) { if(result) { // _Fail the WebSocket Connection_ if(result == error::message_too_big) code = close_code::too_big; else code = close_code::protocol_error; do_fail(code, result, ec); return bytes_written; } auto const bytes_transferred = impl.stream().read_some( impl.rd_buf.prepare(read_size( impl.rd_buf, impl.rd_buf.max_size())), ec); impl.rd_buf.commit(bytes_transferred); if(impl.check_stop_now(ec)) return bytes_written; } // Immediately apply the mask to the portion // of the buffer holding payload data. if(impl.rd_fh.len > 0 && impl.rd_fh.mask) detail::mask_inplace(buffers_prefix( clamp(impl.rd_fh.len), impl.rd_buf.data()), impl.rd_key); if(detail::is_control(impl.rd_fh.op)) { // Get control frame payload auto const b = buffers_prefix( clamp(impl.rd_fh.len), impl.rd_buf.data()); auto const len = buffer_bytes(b); BOOST_ASSERT(len == impl.rd_fh.len); // Clear this otherwise the next // frame will be considered final. impl.rd_fh.fin = false; // Handle ping frame if(impl.rd_fh.op == detail::opcode::ping) { ping_data payload; detail::read_ping(payload, b); impl.rd_buf.consume(len); if(impl.wr_close) { // Ignore ping when closing goto loop; } if(impl.ctrl_cb) impl.ctrl_cb(frame_type::ping, to_string_view(payload)); detail::frame_buffer fb; impl.template write_ping<flat_static_buffer_base>(fb, detail::opcode::pong, payload); net::write(impl.stream(), fb.data(), ec); if(impl.check_stop_now(ec)) return bytes_written; goto loop; } // Handle pong frame if(impl.rd_fh.op == detail::opcode::pong) { ping_data payload; detail::read_ping(payload, b); impl.rd_buf.consume(len); if(impl.ctrl_cb) impl.ctrl_cb(frame_type::pong, to_string_view(payload)); goto loop; } // Handle close frame BOOST_ASSERT(impl.rd_fh.op == detail::opcode::close); { BOOST_ASSERT(! impl.rd_close); impl.rd_close = true; close_reason cr; detail::read_close(cr, b, result); if(result) { // _Fail the WebSocket Connection_ do_fail(close_code::protocol_error, result, ec); return bytes_written; } impl.cr = cr; impl.rd_buf.consume(len); if(impl.ctrl_cb) impl.ctrl_cb(frame_type::close, to_string_view(impl.cr.reason)); BOOST_ASSERT(! impl.wr_close); // _Start the WebSocket Closing Handshake_ do_fail( cr.code == close_code::none ? close_code::normal : static_cast<close_code>(cr.code), error::closed, ec); return bytes_written; } } if(impl.rd_fh.len == 0 && ! impl.rd_fh.fin) { // Empty non-final frame goto loop; } impl.rd_done = false; } else { ec = {}; }
1204 Если (! impl.rd_deflated())
1206   Если (impl.rd_remain > 0)
1208     Если (impl.rd_buf.size() == 0 && impl.rd_buf.max_size() > (std::min)(clamp(impl.rd_remain), buffer_bytes(buffers)))
1214       Вызывает impl.rd_buf.commit(impl.stream().read_some( impl.rd_buf.prepare(read_size(impl.rd_buf, impl.rd_buf.max_size())), ec))
1217       Если (impl.check_stop_now(ec))
1218         Возвращает bytes_written
1219       Если (impl.rd_fh.mask)
1220         Вызывает detail::mask_inplace( buffers_prefix(clamp(impl.rd_remain), impl.rd_buf.data()), impl.rd_key)
1224     Если (impl.rd_buf.size() > 0)
1228       Объявляет — auto const bytes_transferred = net::buffer_copy( buffers, impl.rd_buf.data(), clamp(impl.rd_remain));
1231       Объявляет — auto const mb = buffers_prefix( bytes_transferred, buffers);
1233       Обновляет impl.rd_remain операцией -= с bytes_transferred
1234       Если (impl.rd_op == detail::opcode::text)
1236         Если (! impl.rd_utf8.write(mb) || (impl.rd_remain == 0 && impl.rd_fh.fin && ! impl.rd_utf8.finish()))
1241           Вызывает do_fail(close_code::bad_payload, error::bad_frame_payload, ec)
1243           Возвращает bytes_written
1246       Обновляет bytes_written операцией += с bytes_transferred
1247       Обновляет impl.rd_size операцией += с bytes_transferred
1248       Вызывает impl.rd_buf.consume(bytes_transferred)
1250     Иначе
1253       Вызывает BOOST_ASSERT(impl.rd_remain > 0)
1254       Вызывает BOOST_ASSERT(buffer_bytes(buffers) > 0)
1255       Вызывает BOOST_ASSERT(buffer_bytes(buffers_prefix( clamp(impl.rd_remain), buffers)) > 0)
1257       Объявляет — auto const bytes_transferred = impl.stream().read_some(buffers_prefix( clamp(impl.rd_remain), buffers), ec);
1261       Если (impl.check_stop_now(ec))
1262         Возвращает bytes_written
1263       Вызывает BOOST_ASSERT(bytes_transferred > 0)
1264       Объявляет — auto const mb = buffers_prefix( bytes_transferred, buffers);
1266       Обновляет impl.rd_remain операцией -= с bytes_transferred
1267       Если (impl.rd_fh.mask)
1268         Вызывает detail::mask_inplace(mb, impl.rd_key)
1269       Если (impl.rd_op == detail::opcode::text)
1271         Если (! impl.rd_utf8.write(mb) || (impl.rd_remain == 0 && impl.rd_fh.fin && ! impl.rd_utf8.finish()))
1276           Вызывает do_fail(close_code::bad_payload, error::bad_frame_payload, ec)
1278           Возвращает bytes_written
1281       Обновляет bytes_written операцией += с bytes_transferred
1282       Обновляет impl.rd_size операцией += с bytes_transferred
1285   Вызывает BOOST_ASSERT( ! impl.rd_done )
1286   Если ( impl.rd_remain == 0 && impl.rd_fh.fin )
1287     Записывает в impl.rd_done значение true
1289 Иначе
1295   Объявляет — bool did_read = false;
1296   Объявляет — buffers_suffix<MutableBufferSequence> cb(buffers);
1297   Цикл с условием — while(buffer_bytes(cb) > 0)
1299     Объявляет — zlib::z_params zs;
1301     Объявляет — auto const out = beast::buffers_front(cb);
1302     Записывает в zs.next_out значение out.data()
1303     Записывает в zs.avail_out значение out.size()
1304     Вызывает BOOST_ASSERT(zs.avail_out > 0)
1307     Объявляет — bool fin = false;
1308     Если (impl.rd_remain > 0)
1310       Если (impl.rd_buf.size() > 0)
1313         Объявляет — auto const in = buffers_prefix( clamp(impl.rd_remain), beast::buffers_front( impl.rd_buf.data()));
1316         Записывает в zs.avail_in значение in.size()
1317         Записывает в zs.next_in значение in.data()
1319       Иначе
1319         Если (! did_read)
1322           Объявляет — auto const bytes_transferred = impl.stream().read_some( impl.rd_buf.prepare(read_size( impl.rd_buf, impl.rd_buf.max_size())), ec);
1327           Если (impl.check_stop_now(ec))
1328             Возвращает bytes_written
1329           Вызывает BOOST_ASSERT(bytes_transferred > 0)
1330           Вызывает impl.rd_buf.commit(bytes_transferred)
1331           Если (impl.rd_fh.mask)
1332             Вызывает detail::mask_inplace( buffers_prefix(clamp(impl.rd_remain), impl.rd_buf.data()), impl.rd_key)
1335           Объявляет — auto const in = buffers_prefix( clamp(impl.rd_remain), buffers_front( impl.rd_buf.data()));
1338           Записывает в zs.avail_in значение in.size()
1339           Записывает в zs.next_in значение in.data()
1340           Записывает в did_read значение true
1342         Иначе
1344           Выходит из ближайшего цикла или switch — break;
1347     Иначе
1347       Если (impl.rd_fh.fin)
1350         Объявляет — static std::uint8_t constexpr empty_block[4] = { 0x00, 0x00, 0xff, 0xff };
1352         Записывает в zs.next_in значение empty_block
1353         Записывает в zs.avail_in значение sizeof(empty_block)
1354         Записывает в fin значение true
1356       Иначе
1358         Выходит из ближайшего цикла или switch — break;
1360     Вызывает impl.inflate(zs, zlib::Flush::sync, ec)
1361     Если (impl.check_stop_now(ec))
1362       Возвращает bytes_written
1363     Если (fin && zs.total_out == 0)
1364       Вызывает impl.do_context_takeover_read(impl.role)
1365       Записывает в impl.rd_done значение true
1366       Выходит из ближайшего цикла или switch — break;
1368     Если (impl.rd_msg_max && beast::detail::sum_exceeds( impl.rd_size, zs.total_out, impl.rd_msg_max))
1371       Вызывает do_fail(close_code::too_big, error::message_too_big, ec)
1373       Возвращает bytes_written
1375     Вызывает cb.consume(zs.total_out)
1376     Обновляет impl.rd_size операцией += с zs.total_out
1377     Если (! fin)
1378       Обновляет impl.rd_remain операцией -= с zs.total_in
1379       Вызывает impl.rd_buf.consume(zs.total_in)
1381     Обновляет bytes_written операцией += с zs.total_out
1383   Если (impl.rd_op == detail::opcode::text)
1386     Если (! impl.rd_utf8.write(beast::buffers_prefix( bytes_written, buffers)) || ( impl.rd_done && ! impl.rd_utf8.finish()))
1391       Вызывает do_fail(close_code::bad_payload, error::bad_frame_payload, ec)
1393       Возвращает bytes_written
1397 Возвращает bytes_written
```

<a id="sym-1623865"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/read.hpp, строка 1402 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2(ReadHandler)
```

Границы Ctags · строки 1402–1419

```
1408 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
1410 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
1413 Возвращает net::async_initiate< ReadHandler, void(error_code, std::size_t)>( run_read_some_op{impl_}, handler, buffers)
```

<a id="sym-1623866"></a>

## boost::beast::websocket::is_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/rfc6455.hpp, строка 22 · function

```
bool boost::beast::websocket::is_upgrade(http::header<true,http::basic_fields<Allocator>> const & req)
```

AST · строки 22–34

```
25 Если (req.version() < 11)
26   Возвращает false
27 Если (req.method() != http::verb::get)
28   Возвращает false
29 Если (! http::token_list{req[http::field::connection]}.exists("upgrade"))
30   Возвращает false
31 Если (! http::token_list{req[http::field::upgrade]}.exists("websocket"))
32   Возвращает false
33 Возвращает true
```

<a id="sym-1623867"></a>

## boost::beast::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ssl.hpp, строка 38 · function

```
void boost::beast::teardown(role_type role,boost::asio::ssl::stream<AsyncStream> & stream,error_code & ec)
```

AST · строки 38–47

```
43 Вызывает stream.shutdown(ec)
44 Объявляет — using boost::beast::websocket::teardown;
45 Объявляет — error_code ec2;
46 Вызывает teardown(role, stream.next_layer(), ec ? ec2 : ec)
```

<a id="sym-1623868"></a>

## boost::beast::detail::ssl_shutdown_op::ssl_shutdown_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ssl.hpp, строка 55 · function

```
boost::beast::detail::ssl_shutdown_op::ssl_shutdown_op(boost::asio::ssl::stream<AsyncStream> & s,role_type role)
```

AST · строки 55–61

```
58 Инициализирует — : s_(s) , role_(role)
60 Пустое тело функции.
```

<a id="sym-1623869"></a>

## boost::beast::detail::ssl_shutdown_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ssl.hpp, строка 65 · function

```
void boost::beast::detail::ssl_shutdown_op::operator ()(Self & self,error_code ec={},std::size_t=0)
```

AST с фрагментами · строки 65–83

```
67 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
```

<a id="sym-1623870"></a>

## boost::beast::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/ssl.hpp, строка 97 · function

```
void boost::beast::async_teardown(role_type role,boost::asio::ssl::stream<AsyncStream> & stream,TeardownHandler && handler)
```

AST · строки 97–106

```
102 Возвращает boost::asio::async_compose<TeardownHandler, void(error_code)>( detail::ssl_shutdown_op<AsyncStream>(stream, role), handler, stream)
```

<a id="sym-1623871"></a>

## boost::beast::websocket::stream::~stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 44 · function

```
boost::beast::websocket::stream::~stream()
```

AST · строки 44–48

```
46 Если (impl_)
47   Вызывает impl_->remove()
```

<a id="sym-1623872"></a>

## boost::beast::websocket::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 53 · function

```
boost::beast::websocket::stream::stream(Args &&...args)
```

AST · строки 53–59

```
54 Инициализирует — : impl_(boost::make_shared<impl_type>( std::forward<Args>(args)...))
57 Вызывает BOOST_ASSERT(impl_->rd_buf.max_size() >= max_control_frame_size)
```

<a id="sym-1623873"></a>

## boost::beast::websocket::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 64 · function

```
boost::beast::websocket::stream::stream(stream<Other> && other)
```

AST · строки 64–67

```
65 Инициализирует — : impl_(boost::make_shared<impl_type>(std::move(other.next_layer())))
66 Пустое тело функции.
```

<a id="sym-1623874"></a>

## boost::beast::websocket::stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 73 · function

```
auto boost::beast::websocket::stream::get_executor()
```

AST · строки 73–77

```
76 Возвращает impl_->stream().get_executor()
```

<a id="sym-1623875"></a>

## boost::beast::websocket::stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 82 · function

```
auto boost::beast::websocket::stream::next_layer()
```

Возвращает результат impl_->stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–86

```
85 Возвращает impl_->stream()
```

<a id="sym-1623876"></a>

## boost::beast::websocket::stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 91 · function

```
auto boost::beast::websocket::stream::next_layer() const
```

Возвращает результат impl_->stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–95

```
94 Возвращает impl_->stream()
```

<a id="sym-1623877"></a>

## boost::beast::websocket::stream::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 100 · function

```
bool boost::beast::websocket::stream::is_open() const
```

Результат определяет оператор == для левого операнда impl_->status_ и правого операнда status::open.

AST · строки 100–103

```
102 Возвращает impl_->status_ == status::open
```

<a id="sym-1623878"></a>

## boost::beast::websocket::stream::got_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 108 · function

```
bool boost::beast::websocket::stream::got_binary() const
```

Результат определяет оператор == для левого операнда impl_->rd_op и правого операнда detail::opcode::binary.

AST · строки 108–111

```
110 Возвращает impl_->rd_op == detail::opcode::binary
```

<a id="sym-1623879"></a>

## boost::beast::websocket::stream::is_message_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 116 · function

```
bool boost::beast::websocket::stream::is_message_done() const
```

AST · строки 116–119

```
118 Возвращает impl_->rd_done
```

<a id="sym-1623880"></a>

## boost::beast::websocket::stream::reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 124 · function

```
close_reason const & boost::beast::websocket::stream::reason() const
```

AST · строки 124–127

```
126 Возвращает impl_->cr
```

<a id="sym-1623881"></a>

## boost::beast::websocket::stream::read_size_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 132 · function

```
std::size_t boost::beast::websocket::stream::read_size_hint(std::size_t initial_size) const
```

Возвращает результат impl_->read_size_hint_pmd с аргументами  initial_size, impl_->rd_done, impl_->rd_msg_max, impl_->rd_remain, impl_->rd_fh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–138

```
135 Возвращает impl_->read_size_hint_pmd( initial_size, impl_->rd_done, impl_->rd_msg_max, impl_->rd_remain, impl_->rd_fh)
```

<a id="sym-1623882"></a>

## boost::beast::websocket::stream::read_size_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 144 · function

```
std::size_t boost::beast::websocket::stream::read_size_hint(DynamicBuffer & buffer) const
```

AST · строки 144–150

```
146 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
149 Возвращает impl_->read_size_hint_db(buffer)
```

<a id="sym-1623883"></a>

## boost::beast::websocket::stream::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 163 · function

```
void boost::beast::websocket::stream::set_option(decorator opt)
```

AST · строки 163–166

```
165 Записывает в impl_->decorator_opt значение std::move(opt.d_)
```

<a id="sym-1623884"></a>

## boost::beast::websocket::stream::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 173 · function

```
void boost::beast::websocket::stream::get_option(timeout & opt)
```

Выполняет присваивание opt из impl_->timeout_opt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в opt значение impl_->timeout_opt
```

<a id="sym-1623885"></a>

## boost::beast::websocket::stream::get_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 181 · function

```
void boost::beast::websocket::stream::get_status(permessage_deflate_status & status) const
```

AST · строки 181–188

```
183 Объявляет — detail::pmd_offer pmd;
184 Вызывает impl_->get_config_pmd(pmd)
185 Записывает в status.active значение pmd.accept
186 Записывает в status.client_window_bits значение pmd.client_max_window_bits
187 Записывает в status.server_window_bits значение pmd.server_max_window_bits
```

<a id="sym-1623886"></a>

## boost::beast::websocket::stream::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 193 · function

```
void boost::beast::websocket::stream::set_option(timeout const & opt)
```

Передаёт управление impl_->set_option с аргументами opt. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает impl_->set_option(opt)
```

<a id="sym-1623887"></a>

## boost::beast::websocket::stream::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 203 · function

```
void boost::beast::websocket::stream::set_option(permessage_deflate const & o)
```

Передаёт управление impl_->set_option_pmd с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает impl_->set_option_pmd(o)
```

<a id="sym-1623888"></a>

## boost::beast::websocket::stream::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 211 · function

```
void boost::beast::websocket::stream::get_option(permessage_deflate & o)
```

Передаёт управление impl_->get_option_pmd с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает impl_->get_option_pmd(o)
```

<a id="sym-1623889"></a>

## boost::beast::websocket::stream::auto_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 219 · function

```
void boost::beast::websocket::stream::auto_fragment(bool value)
```

Выполняет присваивание impl_->wr_frag_opt из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в impl_->wr_frag_opt значение value
```

<a id="sym-1623890"></a>

## boost::beast::websocket::stream::auto_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 227 · function

```
bool boost::beast::websocket::stream::auto_fragment() const
```

AST · строки 227–230

```
229 Возвращает impl_->wr_frag_opt
```

<a id="sym-1623891"></a>

## boost::beast::websocket::stream::binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 235 · function

```
void boost::beast::websocket::stream::binary(bool value)
```

AST · строки 235–240

```
237 Записывает в impl_->wr_opcode значение value ? detail::opcode::binary : detail::opcode::text
```

<a id="sym-1623892"></a>

## boost::beast::websocket::stream::binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 245 · function

```
bool boost::beast::websocket::stream::binary() const
```

Результат определяет оператор == для левого операнда impl_->wr_opcode и правого операнда detail::opcode::binary.

AST · строки 245–248

```
247 Возвращает impl_->wr_opcode == detail::opcode::binary
```

<a id="sym-1623893"></a>

## boost::beast::websocket::stream::control_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 253 · function

```
void boost::beast::websocket::stream::control_callback(std::function<void (frame_type,string_view)> cb)
```

AST · строки 253–257

```
256 Записывает в impl_->ctrl_cb значение std::move(cb)
```

<a id="sym-1623894"></a>

## boost::beast::websocket::stream::control_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 262 · function

```
void boost::beast::websocket::stream::control_callback()
```

AST · строки 262–265

```
264 Записывает в impl_->ctrl_cb значение {}
```

<a id="sym-1623895"></a>

## boost::beast::websocket::stream::read_message_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 270 · function

```
void boost::beast::websocket::stream::read_message_max(std::size_t amount)
```

Выполняет присваивание impl_->rd_msg_max из amount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–273

```
272 Записывает в impl_->rd_msg_max значение amount
```

<a id="sym-1623896"></a>

## boost::beast::websocket::stream::read_message_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 278 · function

```
std::size_t boost::beast::websocket::stream::read_message_max() const
```

AST · строки 278–281

```
280 Возвращает impl_->rd_msg_max
```

<a id="sym-1623897"></a>

## boost::beast::websocket::stream::secure_prng

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 286 · function

```
void boost::beast::websocket::stream::secure_prng(bool value)
```

Выполняет присваивание this->impl_->secure_prng_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в this->impl_->secure_prng_ значение value
```

<a id="sym-1623898"></a>

## boost::beast::websocket::stream::write_buffer_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 294 · function

```
void boost::beast::websocket::stream::write_buffer_bytes(std::size_t amount)
```

AST · строки 294–300

```
296 Если (amount < 8)
297   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "write buffer size underflow"})
299 Записывает в impl_->wr_buf_opt значение amount
```

<a id="sym-1623899"></a>

## boost::beast::websocket::stream::write_buffer_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 305 · function

```
std::size_t boost::beast::websocket::stream::write_buffer_bytes() const
```

AST · строки 305–308

```
307 Возвращает impl_->wr_buf_opt
```

<a id="sym-1623900"></a>

## boost::beast::websocket::stream::text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 313 · function

```
void boost::beast::websocket::stream::text(bool value)
```

AST · строки 313–318

```
315 Записывает в impl_->wr_opcode значение value ? detail::opcode::text : detail::opcode::binary
```

<a id="sym-1623901"></a>

## boost::beast::websocket::stream::text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 323 · function

```
bool boost::beast::websocket::stream::text() const
```

Результат определяет оператор == для левого операнда impl_->wr_opcode и правого операнда detail::opcode::text.

AST · строки 323–326

```
325 Возвращает impl_->wr_opcode == detail::opcode::text
```

<a id="sym-1623902"></a>

## boost::beast::websocket::stream::compress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 331 · function

```
void boost::beast::websocket::stream::compress(bool value)
```

Выполняет присваивание impl_->wr_compress_opt из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в impl_->wr_compress_opt значение value
```

<a id="sym-1623903"></a>

## boost::beast::websocket::stream::compress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 339 · function

```
bool boost::beast::websocket::stream::compress() const
```

AST · строки 339–342

```
341 Возвращает impl_->wr_compress_opt
```

<a id="sym-1623904"></a>

## boost::beast::websocket::stream::do_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream.hpp, строка 350 · function

```
void boost::beast::websocket::stream::do_fail(std::uint16_t code,error_code ev,error_code & ec)
```

AST · строки 350–384

```
355 Вызывает BOOST_ASSERT(ev)
356 Вызывает impl_->change_status(status::closing)
357 Если (code != close_code::none && ! impl_->wr_close)
359   Записывает в impl_->wr_close значение true
360   Объявляет — detail::frame_buffer fb;
361   Вызывает impl_->template write_close< flat_static_buffer_base>(fb, code)
363   Вызывает net::write(impl_->stream(), fb.data(), ec)
364   Если (impl_->check_stop_now(ec))
365     Завершает вызов без значения
367 Объявляет — using beast::websocket::teardown;
368 Вызывает teardown(impl_->role, impl_->stream(), ec)
369 Если (ec == net::error::eof)
373   Записывает в ec значение {}
375 Если (! ec)
377   Вызывает BOOST_BEAST_ASSIGN_EC(ec, ev)
379 Если (ec && ec != error::closed)
380   Вызывает impl_->change_status(status::failed)
381 Иначе
382   Вызывает impl_->change_status(status::closed)
383 Вызывает impl_->close()
```

<a id="sym-1623905"></a>

## boost::beast::websocket::stream::impl_type::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 50 · function

```
NextLayer & boost::beast::websocket::stream::impl_type::stream()
```

Границы Ctags · строки 50–54

```
52 Возвращает this->boost::empty_value< NextLayer>::get()
```

<a id="sym-1623906"></a>

## boost::beast::websocket::stream::impl_type::weak_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 57 · function

```
boost::weak_ptr<impl_type> boost::beast::websocket::stream::impl_type::weak_from_this()
```

AST · строки 57–62

```
59 Возвращает boost::static_pointer_cast< impl_type>(this->detail::service:: impl_type::shared_from_this())
```

<a id="sym-1623907"></a>

## boost::beast::websocket::stream::impl_type::shared_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 65 · function

```
boost::shared_ptr<impl_type> boost::beast::websocket::stream::impl_type::shared_this()
```

AST · строки 65–70

```
67 Возвращает boost::static_pointer_cast< impl_type>(this->detail::service:: impl_type::shared_from_this())
```

<a id="sym-1623908"></a>

## boost::beast::websocket::stream::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 127 · function

```
boost::beast::websocket::stream::impl_type::impl_type(Args &&...args)
```

AST · строки 127–139

```
128 Инициализирует — : boost::empty_value<NextLayer>( boost::empty_init_t{}, std::forward<Args>(args)...) , detail::service::impl_type( this->get_context( this->boost::empty_value<NextLayer>::get().get_executor())) , timer(this->boost::empty_value<NextLayer>::get().get_executor())
136 Записывает в timeout_opt.handshake_timeout значение none()
137 Записывает в timeout_opt.idle_timeout значение none()
138 Записывает в timeout_opt.keep_alive_pings значение false
```

<a id="sym-1623909"></a>

## boost::beast::websocket::stream::impl_type::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 142 · function

```
void boost::beast::websocket::stream::impl_type::shutdown()
```

AST · строки 142–151

```
144 Вызывает op_rd.reset()
145 Вызывает op_wr.reset()
146 Вызывает op_ping.reset()
147 Вызывает op_idle_ping.reset()
148 Вызывает op_close.reset()
149 Вызывает op_r_rd.reset()
150 Вызывает op_r_close.reset()
```

<a id="sym-1623910"></a>

## boost::beast::websocket::stream::impl_type::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 154 · function

```
void boost::beast::websocket::stream::impl_type::open(role_type role_)
```

AST · строки 154–180

```
157 Вызывает timer.expires_at(never())
158 Записывает в timed_out значение false
159 Записывает в cr.code значение close_code::none
160 Записывает в role значение role_
161 Записывает в status_ значение status::open
162 Записывает в rd_remain значение 0
163 Записывает в rd_cont значение false
164 Записывает в rd_done значение true
167 Записывает в rd_fh.fin значение false
168 Записывает в rd_close значение false
169 Записывает в wr_close значение false
173 Вызывает wr_block.reset()
174 Вызывает rd_block.reset()
176 Записывает в wr_cont значение false
177 Записывает в wr_buf_size значение 0
179 Вызывает this->open_pmd(role)
```

<a id="sym-1623911"></a>

## boost::beast::websocket::stream::impl_type::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 183 · function

```
void boost::beast::websocket::stream::impl_type::close()
```

AST · строки 183–188

```
185 Вызывает timer.cancel()
186 Вызывает wr_buf.reset()
187 Вызывает this->close_pmd()
```

<a id="sym-1623912"></a>

## boost::beast::websocket::stream::impl_type::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 191 · function

```
void boost::beast::websocket::stream::impl_type::reset()
```

AST · строки 191–212

```
193 Вызывает BOOST_ASSERT(status_ != status::open)
194 Вызывает timer.expires_at(never())
195 Записывает в cr.code значение close_code::none
196 Записывает в rd_remain значение 0
197 Записывает в rd_cont значение false
198 Записывает в rd_done значение true
199 Вызывает rd_buf.consume(rd_buf.size())
200 Записывает в rd_fh.fin значение false
201 Записывает в rd_close значение false
202 Записывает в wr_close значение false
203 Записывает в wr_cont значение false
207 Вызывает wr_block.reset()
208 Вызывает rd_block.reset()
211 Вызывает timer.cancel()
```

<a id="sym-1623913"></a>

## boost::beast::websocket::stream::impl_type::time_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 215 · function

```
void boost::beast::websocket::stream::impl_type::time_out()
```

AST · строки 215–220

```
217 Записывает в timed_out значение true
218 Вызывает change_status(status::closed)
219 Вызывает close_socket(get_lowest_layer(stream()))
```

<a id="sym-1623914"></a>

## boost::beast::websocket::stream::impl_type::begin_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 225 · function

```
void boost::beast::websocket::stream::impl_type::begin_msg(std::size_t n_bytes)
```

AST · строки 225–252

```
227 Записывает в wr_frag значение wr_frag_opt
228 Записывает в wr_compress значение this->pmd_enabled() && wr_compress_opt && this->should_compress(n_bytes)
234 Если ( this->pmd_enabled() || role == role_type::client)
237   Если (! wr_buf || wr_buf_size != wr_buf_opt)
240     Записывает в wr_buf_size значение wr_buf_opt
241     Записывает в wr_buf значение boost::make_unique_noinit< std::uint8_t[]>(wr_buf_size)
245 Иначе
247   Записывает в wr_buf_size значение wr_buf_opt
248   Вызывает wr_buf.reset()
```

<a id="sym-1623915"></a>

## boost::beast::websocket::stream::impl_type::build_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 258 · prototype

```
request_type boost::beast::websocket::stream::impl_type::build_request(detail::sec_ws_key_type & key,string_view host,string_view target,Decorator const & decorator)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623934)

<a id="sym-1623916"></a>

## boost::beast::websocket::stream::impl_type::on_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 264 · prototype

```
void boost::beast::websocket::stream::impl_type::on_response(response_type const & res,detail::sec_ws_key_type const & key,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623935)

<a id="sym-1623917"></a>

## boost::beast::websocket::stream::impl_type::build_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 271 · prototype

```
response_type boost::beast::websocket::stream::impl_type::build_response(http::request<Body,http::basic_fields<Allocator>> const & req,Decorator const & decorator,error_code & result)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623782)

<a id="sym-1623918"></a>

## boost::beast::websocket::stream::impl_type::parse_fh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 281 · prototype

```
bool boost::beast::websocket::stream::impl_type::parse_fh(detail::frame_header & fh,DynamicBuffer & b,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623937)

<a id="sym-1623919"></a>

## boost::beast::websocket::stream::impl_type::create_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 285 · function

```
std::uint32_t boost::beast::websocket::stream::impl_type::create_mask()
```

AST · строки 285–291

```
287 Объявляет — auto g = detail::make_prng(secure_prng_);
288 Цикл — for(;;)
289   Если (auto key = g())
290     Возвращает key
```

<a id="sym-1623920"></a>

## boost::beast::websocket::stream::impl_type::read_size_hint_db

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 295 · function

```
std::size_t boost::beast::websocket::stream::impl_type::read_size_hint_db(DynamicBuffer & buffer) const
```

AST · строки 295–304

```
297 Объявляет — auto const initial_size = (std::min)( +tcp_frame_size, buffer.max_size() - buffer.size());
300 Если (initial_size == 0)
301   Возвращает 1
302 Возвращает this->read_size_hint_pmd( initial_size, rd_done, rd_msg_max, rd_remain, rd_fh)
```

<a id="sym-1623921"></a>

## boost::beast::websocket::stream::impl_type::write_ping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 308 · prototype

```
void boost::beast::websocket::stream::impl_type::write_ping(DynamicBuffer & db,detail::opcode code,ping_data const & data)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623938)

<a id="sym-1623922"></a>

## boost::beast::websocket::stream::impl_type::write_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 313 · prototype

```
void boost::beast::websocket::stream::impl_type::write_close(DynamicBuffer & db,close_reason const & cr)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623939)

<a id="sym-1623923"></a>

## boost::beast::websocket::stream::impl_type::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 318 · function

```
void boost::beast::websocket::stream::impl_type::set_option(timeout const & opt)
```

AST · строки 318–329

```
320 Если ( opt.handshake_timeout == none() && opt.idle_timeout == none())
324   Вызывает timer.cancel()
325   Вызывает timer.expires_at(never())
328 Записывает в timeout_opt значение opt
```

<a id="sym-1623924"></a>

## boost::beast::websocket::stream::impl_type::check_stop_now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 340 · function

```
bool boost::beast::websocket::stream::impl_type::check_stop_now(error_code & ec)
```

AST · строки 340–376

```
343 Если (timed_out)
345   Записывает в timed_out значение false
346   Вызывает BOOST_BEAST_ASSIGN_EC(ec, beast::error::timeout)
347   Возвращает true
351 Если ( status_ == status::closed || status_ == status::failed)
355   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
356   Возвращает true
360 Если (! ec)
361   Возвращает false
364 Если (ec_delivered)
367   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
368   Возвращает true
372 Записывает в ec_delivered значение true
373 Если (status_ != status::closed)
374   Записывает в status_ значение status::failed
375 Возвращает true
```

<a id="sym-1623925"></a>

## boost::beast::websocket::stream::impl_type::change_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 380 · function

```
void boost::beast::websocket::stream::impl_type::change_status(status new_status)
```

AST · строки 380–403

```
382 Выбор ветви — switch(new_status)
384   Ветка status::handshake
385     Выходит из ближайшего цикла или switch — break;
387   Ветка status::open
388     Выходит из ближайшего цикла или switch — break;
390   Ветка status::closing
392     Выходит из ближайшего цикла или switch — break;
394   Ветка status::failed
395   Ветка status::closed
397     Выходит из ближайшего цикла или switch — break;
399   Ветка default
400     Выходит из ближайшего цикла или switch — break;
402 Записывает в status_ значение new_status
```

<a id="sym-1623926"></a>

## boost::beast::websocket::stream::impl_type::reset_idle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 407 · function

```
void boost::beast::websocket::stream::impl_type::reset_idle()
```

Выполняет присваивание idle_counter из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 407–410

```
409 Записывает в idle_counter значение 0
```

<a id="sym-1623927"></a>

## boost::beast::websocket::stream::impl_type::update_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 415 · function

```
void boost::beast::websocket::stream::impl_type::update_timer(Executor const & ex)
```

AST · строки 415–498

```
417 Выбор ветви — switch(status_)
419   Ветка status::handshake
420     Вызывает BOOST_ASSERT(idle_counter == 0)
421     Если (! is_timer_set() && timeout_opt.handshake_timeout != none())
424       Вызывает timer.expires_after( timeout_opt.handshake_timeout)
427       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "websocket::check_stop_now" ))
432       Вызывает timer.async_wait( timeout_handler<Executor>( ex, this->weak_from_this()))
436     Выходит из ближайшего цикла или switch — break;
438   Ветка status::open
439     Если (timeout_opt.idle_timeout != none())
441       Записывает в idle_counter значение 0
442       Если (timeout_opt.keep_alive_pings)
443         Вызывает timer.expires_after( timeout_opt.idle_timeout / 2)
445       Иначе
446         Вызывает timer.expires_after( timeout_opt.idle_timeout)
449       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "websocket::check_stop_now" ))
454       Вызывает timer.async_wait( timeout_handler<Executor>( ex, this->weak_from_this()))
458     Иначе
460       Вызывает timer.cancel()
461       Вызывает timer.expires_at(never())
463     Выходит из ближайшего цикла или switch — break;
465   Ветка status::closing
466     Если (timeout_opt.handshake_timeout != none())
468       Записывает в idle_counter значение 0
469       Вызывает timer.expires_after( timeout_opt.handshake_timeout)
472       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "websocket::check_stop_now" ))
477       Вызывает timer.async_wait( timeout_handler<Executor>( ex, this->weak_from_this()))
481     Иначе
489     Выходит из ближайшего цикла или switch — break;
491   Ветка status::failed
492   Ветка status::closed
494     Вызывает timer.cancel()
495     Вызывает timer.expires_at(never())
496     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1623928"></a>

## boost::beast::websocket::stream::impl_type::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 503 · function

```
net::execution_context & boost::beast::websocket::stream::impl_type::get_context(Executor const & ex,typename std::enable_if<net::execution::is_executor<Executor>::value>::type * =0)
```

Возвращает результат net::query с аргументами ex, net::execution::context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–507

```
506 Возвращает net::query(ex, net::execution::context)
```

<a id="sym-1623929"></a>

## boost::beast::websocket::stream::impl_type::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 511 · function

```
net::execution_context & boost::beast::websocket::stream::impl_type::get_context(Executor const & ex,typename std::enable_if<!net::execution::is_executor<Executor>::value>::type * =0)
```

Возвращает результат ex.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–515

```
514 Возвращает ex.context()
```

<a id="sym-1623930"></a>

## boost::beast::websocket::stream::impl_type::is_timer_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 518 · function

```
bool boost::beast::websocket::stream::impl_type::is_timer_set() const
```

AST · строки 518–521

```
520 Возвращает timer.expiry() != never()
```

<a id="sym-1623931"></a>

## boost::beast::websocket::stream::impl_type::timeout_handler::timeout_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 530 · function

```
boost::beast::websocket::stream::impl_type::timeout_handler::timeout_handler(Executor const & ex,boost::weak_ptr<impl_type> && wp)
```

AST · строки 530–537

```
533 Инициализирует — : boost::empty_value<Executor>( boost::empty_init_t{}, ex) , wp_(std::move(wp))
536 Пустое тело функции.
```

<a id="sym-1623932"></a>

## boost::beast::websocket::stream::impl_type::timeout_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 542 · function

```
executor_type boost::beast::websocket::stream::impl_type::timeout_handler::get_executor() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает this->get()
```

<a id="sym-1623933"></a>

## boost::beast::websocket::stream::impl_type::timeout_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 548 · function

```
void boost::beast::websocket::stream::impl_type::timeout_handler::operator ()(error_code ec)
```

AST · строки 548–610

```
551 Если (ec == net::error::operation_aborted)
552   Завершает вызов без значения
553 Вызывает BOOST_ASSERT(! ec)
556 Объявляет — auto sp = wp_.lock();
557 Если (! sp)
558   Завершает вызов без значения
559 Объявляет — auto& impl = *sp;
561 Выбор ветви — switch(impl.status_)
563   Ветка status::handshake
564     Вызывает impl.time_out()
565     Завершает вызов без значения
567   Ветка status::open
569     Если (impl.timeout_opt.idle_timeout == none())
570       Завершает вызов без значения
572     Если ( impl.timeout_opt.keep_alive_pings && impl.idle_counter < 1)
576       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "websocket::timeout_handler" ))
581       Вызывает idle_ping_op<Executor>(sp, get_executor())
583       Операция — ++impl.idle_counter
584       Вызывает impl.timer.expires_after( impl.timeout_opt.idle_timeout / 2)
588       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "websocket::timeout_handler" ))
593       Вызывает impl.timer.async_wait(std::move(*this))
595       Завершает вызов без значения
598     Вызывает impl.time_out()
599     Завершает вызов без значения
601   Ветка status::closing
602     Вызывает impl.time_out()
603     Завершает вызов без значения
605   Ветка status::closed
606   Ветка status::failed
608     Завершает вызов без значения
```

<a id="sym-1623934"></a>

## boost::beast::websocket::stream::impl_type::build_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 624 · function

```
request_type boost::beast::websocket::stream::impl_type::build_request(detail::sec_ws_key_type & key,string_view host,string_view target,Decorator const & decorator)
```

AST · строки 624–643

```
629 Объявляет — request_type req;
630 Вызывает req.target(target)
631 Вызывает req.version(11)
632 Вызывает req.method(http::verb::get)
633 Вызывает req.set(http::field::host, host)
634 Вызывает req.set(http::field::upgrade, "websocket")
635 Вызывает req.set(http::field::connection, "Upgrade")
636 Вызывает detail::make_sec_ws_key(key)
637 Вызывает req.set(http::field::sec_websocket_key, to_string_view(key))
638 Вызывает req.set(http::field::sec_websocket_version, "13")
639 Вызывает this->build_request_pmd(req)
640 Вызывает decorator_opt(req)
641 Вызывает decorator(req)
642 Возвращает req
```

<a id="sym-1623935"></a>

## boost::beast::websocket::stream::impl_type::on_response

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 649 · function

```
void boost::beast::websocket::stream::impl_type::on_response(response_type const & res,detail::sec_ws_key_type const & key,error_code & ec)
```

AST · строки 649–691

```
654 Объявляет — auto const err = [&](error e) { BOOST_BEAST_ASSIGN_EC(ec, e); };
659 Если (res.result() != http::status::switching_protocols)
660   Возвращает err(error::upgrade_declined)
661 Если (res.version() != 11)
662   Возвращает err(error::bad_http_version)
664 Объявляет — auto const it = res.find(http::field::connection);
665 Если (it == res.end())
666   Возвращает err(error::no_connection)
667 Если (! http::token_list{it->value()}.exists("upgrade"))
668   Возвращает err(error::no_connection_upgrade)
671 Объявляет — auto const it = res.find(http::field::upgrade);
672 Если (it == res.end())
673   Возвращает err(error::no_upgrade)
674 Если (! http::token_list{it->value()}.exists("websocket"))
675   Возвращает err(error::no_upgrade_websocket)
678 Объявляет — auto const it = res.find( http::field::sec_websocket_accept);
680 Если (it == res.end())
681   Возвращает err(error::no_sec_accept)
682 Объявляет — detail::sec_ws_accept_type acc;
683 Вызывает detail::make_sec_ws_accept(acc, to_string_view(key))
684 Если (to_string_view(acc).compare(it->value()) != 0)
685   Возвращает err(error::bad_sec_accept)
688 Записывает в ec значение {}
689 Вызывает this->on_response_pmd(res)
690 Вызывает this->open(role_type::client)
```

<a id="sym-1623936"></a>

## boost::beast::websocket::stream::impl_type::on_response::__anon1fef7d120102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 656 · function

```
boost::beast::websocket::stream::impl_type::on_response::__anon1fef7d120102(error e)
```

Лямбда AST · строки 656–658

```
655 Захват лямбды — [&]
657 Вызывает BOOST_BEAST_ASSIGN_EC(ec, e)
```

<a id="sym-1623937"></a>

## boost::beast::websocket::stream::impl_type::parse_fh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 701 · function

```
bool boost::beast::websocket::stream::impl_type::parse_fh(detail::frame_header & fh,DynamicBuffer & b,error_code & ec)
```

AST · строки 701–908

```
706 Если (buffer_bytes(b.data()) < 2)
709   Записывает в ec значение {}
710   Возвращает false
712 Объявляет — buffers_suffix<typename DynamicBuffer::const_buffers_type> cb{ b.data()};
715 Объявляет — std::size_t need;
717 Объявляет — std::uint8_t tmp[2];
718 Вызывает cb.consume(net::buffer_copy( net::buffer(tmp), cb))
720 Записывает в fh.len значение tmp[1] & 0x7f
721 Выбор ветви — switch(fh.len)
723   Ветка 126
723     Записывает в need значение 2
723     Выходит из ближайшего цикла или switch — break;
724   Ветка 127
724     Записывает в need значение 8
724     Выходит из ближайшего цикла или switch — break;
725   Ветка default
726     Записывает в need значение 0
728 Записывает в fh.mask значение (tmp[1] & 0x80) != 0
729 Если (fh.mask)
730   Обновляет need операцией += с 4
731 Если (buffer_bytes(cb) < need)
734   Записывает в ec значение {}
735   Возвращает false
737 Записывает в fh.op значение static_cast< detail::opcode>(tmp[0] & 0x0f)
739 Записывает в fh.fin значение (tmp[0] & 0x80) != 0
740 Записывает в fh.rsv1 значение (tmp[0] & 0x40) != 0
741 Записывает в fh.rsv2 значение (tmp[0] & 0x20) != 0
742 Записывает в fh.rsv3 значение (tmp[0] & 0x10) != 0
744 Выбор ветви — switch(fh.op)
746   Ветка detail::opcode::binary
747   Ветка detail::opcode::text
748     Если (rd_cont)
751       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_data_frame)
752       Возвращает false
754     Если (fh.rsv2 || fh.rsv3 || ! this->rd_deflated(fh.rsv1))
758       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_reserved_bits)
759       Возвращает false
761     Выходит из ближайшего цикла или switch — break;
763   Ветка detail::opcode::cont
764     Если (! rd_cont)
767       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_continuation)
768       Возвращает false
770     Если (fh.rsv1 || fh.rsv2 || fh.rsv3)
773       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_reserved_bits)
774       Возвращает false
776     Выходит из ближайшего цикла или switch — break;
778   Ветка default
779     Если (detail::is_reserved(fh.op))
782       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_opcode)
783       Возвращает false
785     Если (! fh.fin)
788       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_control_fragment)
789       Возвращает false
791     Если (fh.len > 125)
794       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_control_size)
795       Возвращает false
797     Если (fh.rsv1 || fh.rsv2 || fh.rsv3)
800       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_reserved_bits)
801       Возвращает false
803     Выходит из ближайшего цикла или switch — break;
805 Если (role == role_type::server && ! fh.mask)
808   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_unmasked_frame)
809   Возвращает false
811 Если (role == role_type::client && fh.mask)
814   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_masked_frame)
815   Возвращает false
817 Если (detail::is_control(fh.op) && buffer_bytes(cb) < need + fh.len)
822   Возвращает false
824 Выбор ветви — switch(fh.len)
826   Ветка 126
829     Объявляет — std::uint16_t len_be;
830     Вызывает BOOST_ASSERT(buffer_bytes(cb) >= sizeof(len_be))
831     Вызывает cb.consume(net::buffer_copy( net::mutable_buffer(&len_be, sizeof(len_be)), cb))
833     Записывает в fh.len значение endian::big_to_native(len_be)
834     Если (fh.len < 126)
837       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_size)
838       Возвращает false
840     Выходит из ближайшего цикла или switch — break;
842   Ветка 127
844     Объявляет — std::uint64_t len_be;
845     Вызывает BOOST_ASSERT(buffer_bytes(cb) >= sizeof(len_be))
846     Вызывает cb.consume(net::buffer_copy( net::mutable_buffer(&len_be, sizeof(len_be)), cb))
848     Записывает в fh.len значение endian::big_to_native(len_be)
849     Если (fh.len < 65536)
852       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_size)
853       Возвращает false
855     Выходит из ближайшего цикла или switch — break;
858 Если (fh.mask)
860   Объявляет — std::uint32_t key_le;
861   Вызывает BOOST_ASSERT(buffer_bytes(cb) >= sizeof(key_le))
862   Вызывает cb.consume(net::buffer_copy( net::mutable_buffer(&key_le, sizeof(key_le)), cb))
864   Записывает в fh.key значение endian::little_to_native(key_le)
865   Вызывает detail::prepare_key(rd_key, fh.key)
867 Иначе
870   Записывает в fh.key значение 0
872 Если (! detail::is_control(fh.op))
874   Если (fh.op != detail::opcode::cont)
876     Записывает в rd_size значение 0
877     Записывает в rd_op значение fh.op
879   Иначе
881     Если (rd_size > (std::numeric_limits< std::uint64_t>::max)() - fh.len)
885       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::message_too_big)
886       Возвращает false
892   Если (! this->rd_deflated())
894     Если (rd_msg_max && beast::detail::sum_exceeds( rd_size, fh.len, rd_msg_max))
898       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::message_too_big)
899       Возвращает false
902   Записывает в rd_cont значение ! fh.fin
903   Записывает в rd_remain значение fh.len
905 Вызывает b.consume(b.size() - buffer_bytes(cb))
906 Записывает в ec значение {}
907 Возвращает true
```

<a id="sym-1623938"></a>

## boost::beast::websocket::stream::impl_type::write_ping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 914 · function

```
void boost::beast::websocket::stream::impl_type::write_ping(DynamicBuffer & db,detail::opcode code,ping_data const & data)
```

AST · строки 914–940

```
917 Объявляет — detail::frame_header fh;
918 Записывает в fh.op значение code
919 Записывает в fh.fin значение true
920 Записывает в fh.rsv1 значение false
921 Записывает в fh.rsv2 значение false
922 Записывает в fh.rsv3 значение false
923 Записывает в fh.len значение data.size()
924 Записывает в fh.mask значение role == role_type::client
925 Если (fh.mask)
926   Записывает в fh.key значение create_mask()
927 Вызывает detail::write(db, fh)
928 Если (data.empty())
929   Завершает вызов без значения
930 Объявляет — detail::prepared_key key;
931 Если (fh.mask)
932   Вызывает detail::prepare_key(key, fh.key)
933 Объявляет — auto mb = db.prepare(data.size());
934 Вызывает net::buffer_copy(mb, net::const_buffer( data.data(), data.size()))
937 Если (fh.mask)
938   Вызывает detail::mask_inplace(mb, key)
939 Вызывает db.commit(data.size())
```

<a id="sym-1623939"></a>

## boost::beast::websocket::stream::impl_type::write_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/stream_impl.hpp, строка 946 · function

```
void boost::beast::websocket::stream::impl_type::write_close(DynamicBuffer & db,close_reason const & cr)
```

AST · строки 946–992

```
948 Объявляет — using namespace boost::endian;
949 Объявляет — detail::frame_header fh;
950 Записывает в fh.op значение detail::opcode::close
951 Записывает в fh.fin значение true
952 Записывает в fh.rsv1 значение false
953 Записывает в fh.rsv2 значение false
954 Записывает в fh.rsv3 значение false
955 Записывает в fh.len значение cr.code == close_code::none ? 0 : 2 + cr.reason.size()
957 Если (role == role_type::client)
959   Записывает в fh.mask значение true
960   Записывает в fh.key значение create_mask()
962 Иначе
964   Записывает в fh.mask значение false
966 Вызывает detail::write(db, fh)
967 Если (cr.code != close_code::none)
969   Объявляет — detail::prepared_key key;
970   Если (fh.mask)
971     Вызывает detail::prepare_key(key, fh.key)
973   Объявляет — auto code_be = endian::native_to_big<std::uint16_t>(cr.code);
974   Объявляет — auto mb = db.prepare(2);
975   Вызывает net::buffer_copy(mb, net::const_buffer(&code_be, sizeof(code_be)))
977   Если (fh.mask)
978     Вызывает detail::mask_inplace(mb, key)
979   Вызывает db.commit(2)
981   Если (! cr.reason.empty())
983     Объявляет — auto mb = db.prepare(cr.reason.size());
984     Вызывает net::buffer_copy(mb, net::const_buffer( cr.reason.data(), cr.reason.size()))
987     Если (fh.mask)
988       Вызывает detail::mask_inplace(mb, key)
989     Вызывает db.commit(cr.reason.size())
```

<a id="sym-1623940"></a>

## boost::beast::websocket::detail::teardown_tcp_op::teardown_tcp_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/teardown.hpp, строка 47 · function

```
boost::beast::websocket::detail::teardown_tcp_op::teardown_tcp_op(Handler_ && h,socket_type & s,role_type role)
```

AST · строки 47–63

```
51 Инициализирует — : async_base<Handler, beast::executor_type< net::basic_stream_socket< Protocol, Executor>>>( std::forward<Handler_>(h), s.get_executor()) , s_(s) , role_(role) , nb_(false)
61 Вызывает this->set_allowed_cancellation(net::cancellation_type::all)
62 Вызывает (*this)({}, 0, false)
```

<a id="sym-1623941"></a>

## boost::beast::websocket::detail::teardown_tcp_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/teardown.hpp, строка 66 · function

```
void boost::beast::websocket::detail::teardown_tcp_op::operator ()(error_code ec={},std::size_t bytes_transferred=0,bool cont=true)
```

AST с фрагментами · строки 66–141

```
71 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
116 Если (role_ == role_type::client)
117   Вызывает s_.shutdown(net::socket_base::shutdown_send, ec)
118 Если (ec)
119   Переходит к метке — goto upcall;
120 Вызывает s_.close(ec)
121 Операция — upcall: if(! cont) { BOOST_ASIO_CORO_YIELD { BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "websocket::tcp::async_teardown" )); const auto ex = this->get_immediate_executor(); net::dispatch(ex, net::append(std::move(*this), ec)); }
```

<a id="sym-1623942"></a>

## boost::beast::websocket::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/teardown.hpp, строка 150 · function

```
void boost::beast::websocket::teardown(role_type role,net::basic_stream_socket<Protocol,Executor> & socket,error_code & ec)
```

AST · строки 150–186

```
156 Если (role == role_type::server)
157   Вызывает socket.shutdown( net::socket_base::shutdown_send, ec)
159 Если (ec)
160   Завершает вызов без значения
161 Цикл — for(;;)
163   Объявляет — char buf[2048];
164   Объявляет — auto const bytes_transferred = socket.read_some(net::buffer(buf), ec);
166   Если (ec)
168     Если (ec != net::error::eof)
169       Завершает вызов без значения
170     Записывает в ec значение {}
171     Выходит из ближайшего цикла или switch — break;
173   Если (bytes_transferred == 0)
177     Выходит из ближайшего цикла или switch — break;
180 Если (role == role_type::client)
181   Вызывает socket.shutdown( net::socket_base::shutdown_send, ec)
183 Если (ec)
184   Завершает вызов без значения
185 Вызывает socket.close(ec)
```

<a id="sym-1623943"></a>

## boost::beast::websocket::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/teardown.hpp, строка 192 · function

```
void boost::beast::websocket::async_teardown(role_type role,net::basic_stream_socket<Protocol,Executor> & socket,TeardownHandler && handler)
```

AST · строки 192–208

```
198 Операция — static_assert(beast::detail::is_invocable< TeardownHandler, void(error_code)>::value, "TeardownHandler type requirements not met");
201 Вызывает detail::teardown_tcp_op< Protocol, Executor, typename std::decay<TeardownHandler>::type>( std::forward<TeardownHandler>(handler), socket, role)
```

<a id="sym-1623944"></a>

## boost::beast::websocket::stream::write_some_op::write_some_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 70 · function

```
boost::beast::websocket::stream::write_some_op::write_some_op(Handler_ && h,boost::shared_ptr<impl_type> const & sp,bool fin,Buffers const & bs)
```

AST · строки 70–140

```
75 Инициализирует — : beast::async_base<Handler, beast::executor_type<stream>>( std::forward<Handler_>(h), sp->stream().get_executor()) , wp_(sp) , cb_(bs) , fin_(fin)
83 Объявляет — auto& impl = *sp;
86 Если (! impl.wr_cont)
88   Вызывает impl.begin_msg(beast::buffer_bytes(bs))
89   Записывает в fh_.rsv1 значение impl.wr_compress
91 Иначе
93   Записывает в fh_.rsv1 значение false
95 Записывает в fh_.rsv2 значение false
96 Записывает в fh_.rsv3 значение false
97 Записывает в fh_.op значение impl.wr_cont ? detail::opcode::cont : impl.wr_opcode
99 Записывает в fh_.mask значение impl.role == role_type::client
103 Если (impl.wr_compress)
105   Записывает в how_ значение do_deflate
107 Иначе
107   Если (! fh_.mask)
109     Если (! impl.wr_frag)
111       Записывает в how_ значение do_nomask_nofrag
113     Иначе
115       Вызывает BOOST_ASSERT(impl.wr_buf_size != 0)
116       Записывает в remain_ значение beast::buffer_bytes(cb_)
117       Если (remain_ > impl.wr_buf_size)
118         Записывает в how_ значение do_nomask_frag
119       Иначе
120         Записывает в how_ значение do_nomask_nofrag
123   Иначе
125     Если (! impl.wr_frag)
127       Записывает в how_ значение do_mask_nofrag
129     Иначе
131       Вызывает BOOST_ASSERT(impl.wr_buf_size != 0)
132       Записывает в remain_ значение beast::buffer_bytes(cb_)
133       Если (remain_ > impl.wr_buf_size)
134         Записывает в how_ значение do_mask_frag
135       Иначе
136         Записывает в how_ значение do_mask_nofrag
139 Вызывает (*this)({}, 0, false)
```

<a id="sym-1623945"></a>

## boost::beast::websocket::stream::write_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 142 · prototype

```
void boost::beast::websocket::stream::write_some_op::operator ()(error_code ec={},std::size_t bytes_transferred=0,bool cont=true)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623946)

<a id="sym-1623946"></a>

## boost::beast::websocket::stream::write_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 153 · function

```
void boost::beast::websocket::stream::write_some_op::operator ()(error_code ec,std::size_t bytes_transferred,bool cont)
```

AST с фрагментами · строки 153–556

```
158 Объявляет — using beast::detail::clamp;
159 Объявляет — std::size_t n;
160 Объявляет — net::mutable_buffer b;
161 Объявляет — auto sp = wp_.lock();
162 Если (! sp)
164   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
165   Записывает в bytes_transferred_ значение 0
166   Возвращает this->complete(cont, ec, bytes_transferred_)
168 Объявляет — auto& impl = *sp;
169 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
204 Вызывает BOOST_ASSERT(impl.wr_block.is_locked(this))
```

<a id="sym-1623947"></a>

## boost::beast::websocket::stream::run_write_some_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 567 · function

```
executor_type boost::beast::websocket::stream::run_write_some_op::get_executor() const
```

AST · строки 567–570

```
569 Возвращает self->stream().get_executor()
```

<a id="sym-1623948"></a>

## boost::beast::websocket::stream::run_write_some_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 576 · function

```
void boost::beast::websocket::stream::run_write_some_op::operator ()(WriteHandler && h,bool fin,ConstBufferSequence const & b)
```

AST · строки 576–597

```
585 Операция — static_assert( beast::detail::is_invocable<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
590 Вызывает write_some_op< typename std::decay<WriteHandler>::type, ConstBufferSequence>( std::forward<WriteHandler>(h), self, fin, b)
```

<a id="sym-1623949"></a>

## boost::beast::websocket::stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 606 · function

```
std::size_t boost::beast::websocket::stream::write_some(bool fin,ConstBufferSequence const & buffers)
```

AST · строки 606–619

```
608 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
610 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
613 Объявляет — error_code ec;
614 Объявляет — auto const bytes_transferred = write_some(fin, buffers, ec);
616 Если (ec)
617   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
618 Возвращает bytes_transferred
```

<a id="sym-1623950"></a>

## boost::beast::websocket::stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 625 · function

```
std::size_t boost::beast::websocket::stream::write_some(bool fin,ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 625–831

```
628 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
630 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
633 Объявляет — using beast::detail::clamp;
634 Объявляет — auto& impl = *impl_;
635 Объявляет — std::size_t bytes_transferred = 0;
636 Записывает в ec значение {}
637 Если (impl.check_stop_now(ec))
638   Возвращает bytes_transferred
639 Объявляет — detail::frame_header fh;
640 Если (! impl.wr_cont)
642   Вызывает impl.begin_msg(beast::buffer_bytes(buffers))
643   Записывает в fh.rsv1 значение impl.wr_compress
645 Иначе
647   Записывает в fh.rsv1 значение false
649 Записывает в fh.rsv2 значение false
650 Записывает в fh.rsv3 значение false
651 Записывает в fh.op значение impl.wr_cont ? detail::opcode::cont : impl.wr_opcode
653 Записывает в fh.mask значение impl.role == role_type::client
654 Объявляет — auto remain = beast::buffer_bytes(buffers);
655 Если (impl.wr_compress)
658   Объявляет — buffers_suffix< ConstBufferSequence> cb(buffers);
660   Цикл — for(;;)
662     Объявляет — auto b = net::buffer( impl.wr_buf.get(), impl.wr_buf_size);
664     Объявляет — auto const more = impl.deflate( b, cb, fin, bytes_transferred, ec);
666     Если (impl.check_stop_now(ec))
667       Возвращает bytes_transferred
668     Объявляет — auto const n = beast::buffer_bytes(b);
669     Если (n == 0)
674       Вызывает BOOST_ASSERT(! fin)
675       Вызывает BOOST_ASSERT(beast::buffer_bytes(cb) == 0)
676       Записывает в fh.fin значение false
677       Выходит из ближайшего цикла или switch — break;
679     Если (fh.mask)
681       Записывает в fh.key значение this->impl_->create_mask()
682       Объявляет — detail::prepared_key key;
683       Вызывает detail::prepare_key(key, fh.key)
684       Вызывает detail::mask_inplace(b, key)
686     Записывает в fh.fin значение ! more
687     Записывает в fh.len значение n
688     Объявляет — detail::fh_buffer fh_buf;
689     Вызывает detail::write< flat_static_buffer_base>(fh_buf, fh)
691     Записывает в impl.wr_cont значение ! fin
692     Вызывает net::write(impl.stream(), buffers_cat(fh_buf.data(), b), ec)
694     Если (impl.check_stop_now(ec))
695       Возвращает bytes_transferred
696     Если (! more)
697       Выходит из ближайшего цикла или switch — break;
698     Записывает в fh.op значение detail::opcode::cont
699     Записывает в fh.rsv1 значение false
701   Если (fh.fin)
702     Вызывает impl.do_context_takeover_write(impl.role)
704 Иначе
704   Если (! fh.mask)
706     Если (! impl.wr_frag)
709       Записывает в fh.fin значение fin
710       Записывает в fh.len значение remain
711       Объявляет — detail::fh_buffer fh_buf;
712       Вызывает detail::write< flat_static_buffer_base>(fh_buf, fh)
714       Записывает в impl.wr_cont значение ! fin
715       Вызывает net::write(impl.stream(), buffers_cat(fh_buf.data(), buffers), ec)
717       Если (impl.check_stop_now(ec))
718         Возвращает bytes_transferred
719       Обновляет bytes_transferred операцией += с remain
721     Иначе
724       Вызывает BOOST_ASSERT(impl.wr_buf_size != 0)
725       Объявляет — buffers_suffix< ConstBufferSequence> cb{buffers};
727       Цикл — for(;;)
729         Объявляет — auto const n = clamp(remain, impl.wr_buf_size);
730         Обновляет remain операцией -= с n
731         Записывает в fh.len значение n
732         Записывает в fh.fin значение fin ? remain == 0 : false
733         Объявляет — detail::fh_buffer fh_buf;
734         Вызывает detail::write< flat_static_buffer_base>(fh_buf, fh)
736         Записывает в impl.wr_cont значение ! fin
737         Вызывает net::write(impl.stream(), beast::buffers_cat(fh_buf.data(), beast::buffers_prefix(n, cb)), ec)
740         Обновляет bytes_transferred операцией += с n
741         Если (impl.check_stop_now(ec))
742           Возвращает bytes_transferred
743         Если (remain == 0)
744           Выходит из ближайшего цикла или switch — break;
745         Записывает в fh.op значение detail::opcode::cont
746         Вызывает cb.consume(n)
750   Иначе
750     Если (! impl.wr_frag)
753       Записывает в fh.fin значение fin
754       Записывает в fh.len значение remain
755       Записывает в fh.key значение this->impl_->create_mask()
756       Объявляет — detail::prepared_key key;
757       Вызывает detail::prepare_key(key, fh.key)
758       Объявляет — detail::fh_buffer fh_buf;
759       Вызывает detail::write< flat_static_buffer_base>(fh_buf, fh)
761       Объявляет — buffers_suffix< ConstBufferSequence> cb{buffers};
764       Объявляет — auto const n = clamp(remain, impl.wr_buf_size);
766       Объявляет — auto const b = net::buffer(impl.wr_buf.get(), n);
768       Вызывает net::buffer_copy(b, cb)
769       Вызывает cb.consume(n)
770       Обновляет remain операцией -= с n
771       Вызывает detail::mask_inplace(b, key)
772       Записывает в impl.wr_cont значение ! fin
773       Вызывает net::write(impl.stream(), buffers_cat(fh_buf.data(), b), ec)
775       Обновляет bytes_transferred операцией += с n
776       Если (impl.check_stop_now(ec))
777         Возвращает bytes_transferred
779       Цикл с условием — while(remain > 0)
781         Объявляет — auto const n = clamp(remain, impl.wr_buf_size);
783         Объявляет — auto const b = net::buffer(impl.wr_buf.get(), n);
785         Вызывает net::buffer_copy(b, cb)
786         Вызывает cb.consume(n)
787         Обновляет remain операцией -= с n
788         Вызывает detail::mask_inplace(b, key)
789         Вызывает net::write(impl.stream(), b, ec)
790         Обновляет bytes_transferred операцией += с n
791         Если (impl.check_stop_now(ec))
792           Возвращает bytes_transferred
795     Иначе
798       Вызывает BOOST_ASSERT(impl.wr_buf_size != 0)
799       Объявляет — buffers_suffix< ConstBufferSequence> cb(buffers);
801       Цикл — for(;;)
803         Записывает в fh.key значение this->impl_->create_mask()
804         Объявляет — detail::prepared_key key;
805         Вызывает detail::prepare_key(key, fh.key)
806         Объявляет — auto const n = clamp(remain, impl.wr_buf_size);
808         Объявляет — auto const b = net::buffer(impl.wr_buf.get(), n);
810         Вызывает net::buffer_copy(b, cb)
811         Вызывает detail::mask_inplace(b, key)
812         Записывает в fh.len значение n
813         Обновляет remain операцией -= с n
814         Записывает в fh.fin значение fin ? remain == 0 : false
815         Записывает в impl.wr_cont значение ! fh.fin
816         Объявляет — detail::fh_buffer fh_buf;
817         Вызывает detail::write< flat_static_buffer_base>(fh_buf, fh)
819         Вызывает net::write(impl.stream(), buffers_cat(fh_buf.data(), b), ec)
821         Обновляет bytes_transferred операцией += с n
822         Если (impl.check_stop_now(ec))
823           Возвращает bytes_transferred
824         Если (remain == 0)
825           Выходит из ближайшего цикла или switch — break;
826         Записывает в fh.op значение detail::opcode::cont
827         Вызывает cb.consume(n)
830 Возвращает bytes_transferred
```

<a id="sym-1623951"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 835 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2(WriteHandler)
```

Границы Ctags · строки 835–852

```
840 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
842 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
845 Возвращает net::async_initiate< WriteHandler, void(error_code, std::size_t)>( run_write_some_op{impl_}, handler, fin, bs)
```

<a id="sym-1623952"></a>

## boost::beast::websocket::stream::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 860 · function

```
std::size_t boost::beast::websocket::stream::write(ConstBufferSequence const & buffers)
```

AST · строки 860–872

```
862 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
864 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
867 Объявляет — error_code ec;
868 Объявляет — auto const bytes_transferred = write(buffers, ec);
869 Если (ec)
870   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
871 Возвращает bytes_transferred
```

<a id="sym-1623953"></a>

## boost::beast::websocket::stream::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 878 · function

```
std::size_t boost::beast::websocket::stream::write(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 878–886

```
880 Операция — static_assert(is_sync_stream<next_layer_type>::value, "SyncStream type requirements not met");
882 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
885 Возвращает write_some(true, buffers, ec)
```

<a id="sym-1623954"></a>

## boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/impl/write.hpp, строка 890 · function

```
boost::beast::websocket::BOOST_BEAST_ASYNC_RESULT2(WriteHandler)
```

Границы Ctags · строки 890–907

```
895 Операция — static_assert(is_async_stream<next_layer_type>::value, "AsyncStream type requirements not met");
897 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
900 Возвращает net::async_initiate< WriteHandler, void(error_code, std::size_t)>( run_write_some_op{impl_}, handler, true, bs)
```

<a id="sym-1623955"></a>

## boost::beast::websocket::is_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/rfc6455.hpp, строка 66 · prototype

```
bool boost::beast::websocket::is_upgrade(beast::http::header<true,http::basic_fields<Allocator>> const & req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623956"></a>

## boost::beast::websocket::close_reason::close_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/rfc6455.hpp, строка 181 · prototype

```
boost::beast::websocket::close_reason::close_reason()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623957"></a>

## boost::beast::websocket::close_reason::close_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/rfc6455.hpp, строка 184 · function

```
boost::beast::websocket::close_reason::close_reason(std::uint16_t code_)
```

AST · строки 184–187

```
185 Инициализирует — : code(code_)
186 Пустое тело функции.
```

<a id="sym-1623958"></a>

## boost::beast::websocket::close_reason::close_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/rfc6455.hpp, строка 190 · function

```
boost::beast::websocket::close_reason::close_reason(string_view s)
```

AST · строки 190–194

```
191 Инициализирует — : code(close_code::normal) , reason(s.data(), s.size())
193 Пустое тело функции.
```

<a id="sym-1623959"></a>

## boost::beast::websocket::close_reason::close_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/rfc6455.hpp, строка 197 · function

```
boost::beast::websocket::close_reason::close_reason(char const * s)
```

AST · строки 197–201

```
198 Инициализирует — : code(close_code::normal) , reason(s)
200 Пустое тело функции.
```

<a id="sym-1623960"></a>

## boost::beast::websocket::close_reason::close_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/rfc6455.hpp, строка 204 · function

```
boost::beast::websocket::close_reason::close_reason(close_code code_,string_view s)
```

AST · строки 204–208

```
205 Инициализирует — : code(code_) , reason(s.data(), s.size())
207 Пустое тело функции.
```

<a id="sym-1623961"></a>

## boost::beast::websocket::close_reason::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/rfc6455.hpp, строка 211 · function

```
boost::beast::websocket::close_reason::operator bool() const
```

Результат определяет оператор != для левого операнда code и правого операнда close_code::none.

Границы Ctags · строки 211–214

```
213 Возвращает code != close_code::none
```

<a id="sym-1623962"></a>

## boost::beast::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/ssl.hpp, строка 43 · prototype

```
void boost::beast::teardown(role_type role,net::ssl::stream<SyncStream> & stream,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623963"></a>

## boost::beast::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/ssl.hpp, строка 97 · prototype

```
void boost::beast::async_teardown(role_type role,net::ssl::stream<AsyncStream> & stream,TeardownHandler && handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623964"></a>

## boost::beast::websocket::stream::never

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 178 · function

```
time_point boost::beast::websocket::stream::never()
```

AST · строки 178–181

```
180 Возвращает (time_point::max)()
```

<a id="sym-1623965"></a>

## boost::beast::websocket::stream::~stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 214 · prototype

```
boost::beast::websocket::stream::~stream()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623871)

Комментарий исходника

```
Destructor

Destroys the stream and all associated resources.

@note A stream object must not be destroyed while there
are pending asynchronous operations associated with it.
```

<a id="sym-1623966"></a>

## boost::beast::websocket::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 224 · prototype

```
boost::beast::websocket::stream::stream(stream &&)
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1623967"></a>

## boost::beast::websocket::stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 227 · prototype

```
stream & boost::beast::websocket::stream::operator =(stream &&)
```

Явное объявление · строки 227–227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1623968"></a>

## boost::beast::websocket::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 242 · prototype

```
boost::beast::websocket::stream::stream(Args &&...args)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623872)

<a id="sym-1623969"></a>

## boost::beast::websocket::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 255 · prototype

```
boost::beast::websocket::stream::stream(stream<Other> && other)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623873)

<a id="sym-1623970"></a>

## boost::beast::websocket::stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 268 · prototype

```
executor_type boost::beast::websocket::stream::get_executor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1623971"></a>

## boost::beast::websocket::stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 279 · prototype

```
next_layer_type & boost::beast::websocket::stream::next_layer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1623972"></a>

## boost::beast::websocket::stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 290 · prototype

```
next_layer_type const & boost::beast::websocket::stream::next_layer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1623973"></a>

## boost::beast::websocket::stream::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 304 · prototype

```
bool boost::beast::websocket::stream::is_open() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623877)

<a id="sym-1623974"></a>

## boost::beast::websocket::stream::got_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 316 · prototype

```
bool boost::beast::websocket::stream::got_binary() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623878)

<a id="sym-1623975"></a>

## boost::beast::websocket::stream::got_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 328 · function

```
bool boost::beast::websocket::stream::got_text() const
```

AST · строки 328–331

```
330 Возвращает ! got_binary()
```

<a id="sym-1623976"></a>

## boost::beast::websocket::stream::is_message_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 335 · prototype

```
bool boost::beast::websocket::stream::is_message_done() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623879)

<a id="sym-1623977"></a>

## boost::beast::websocket::stream::reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 342 · prototype

```
close_reason const & boost::beast::websocket::stream::reason() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623880)

<a id="sym-1623978"></a>

## boost::beast::websocket::stream::read_size_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 358 · prototype

```
std::size_t boost::beast::websocket::stream::read_size_hint(std::size_t initial_size=+tcp_frame_size) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623881)

<a id="sym-1623979"></a>

## boost::beast::websocket::stream::read_size_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 381 · prototype

```
std::size_t boost::beast::websocket::stream::read_size_hint(DynamicBuffer & buffer) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623882)

<a id="sym-1623980"></a>

## boost::beast::websocket::stream::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 394 · prototype

```
void boost::beast::websocket::stream::get_option(Option & opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623981"></a>

## boost::beast::websocket::stream::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 399 · prototype

```
void boost::beast::websocket::stream::set_option(Option opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1623982"></a>

## boost::beast::websocket::stream::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 401 · prototype

```
void boost::beast::websocket::stream::set_option(decorator opt)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623883)

<a id="sym-1623983"></a>

## boost::beast::websocket::stream::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 410 · prototype

```
void boost::beast::websocket::stream::set_option(timeout const & opt)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623886)

<a id="sym-1623984"></a>

## boost::beast::websocket::stream::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 414 · prototype

```
void boost::beast::websocket::stream::get_option(timeout & opt)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623884)

<a id="sym-1623985"></a>

## boost::beast::websocket::stream::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 427 · prototype

```
void boost::beast::websocket::stream::set_option(permessage_deflate const & o)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623887)

<a id="sym-1623986"></a>

## boost::beast::websocket::stream::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 431 · prototype

```
void boost::beast::websocket::stream::get_option(permessage_deflate & o)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623888)

<a id="sym-1623987"></a>

## boost::beast::websocket::stream::get_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 449 · prototype

```
void boost::beast::websocket::stream::get_status(permessage_deflate_status & status) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623885)

<a id="sym-1623988"></a>

## boost::beast::websocket::stream::auto_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 471 · prototype

```
void boost::beast::websocket::stream::auto_fragment(bool value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623889)

<a id="sym-1623989"></a>

## boost::beast::websocket::stream::auto_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 475 · prototype

```
bool boost::beast::websocket::stream::auto_fragment() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623890)

<a id="sym-1623990"></a>

## boost::beast::websocket::stream::binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 497 · prototype

```
void boost::beast::websocket::stream::binary(bool value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623891)

<a id="sym-1623991"></a>

## boost::beast::websocket::stream::binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 501 · prototype

```
bool boost::beast::websocket::stream::binary() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623892)

<a id="sym-1623992"></a>

## boost::beast::websocket::stream::control_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 548 · prototype

```
void boost::beast::websocket::stream::control_callback(std::function<void (frame_type,string_view)> cb)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623893)

<a id="sym-1623993"></a>

## boost::beast::websocket::stream::control_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 555 · prototype

```
void boost::beast::websocket::stream::control_callback()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623894)

<a id="sym-1623994"></a>

## boost::beast::websocket::stream::read_message_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 575 · prototype

```
void boost::beast::websocket::stream::read_message_max(std::size_t amount)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623895)

<a id="sym-1623995"></a>

## boost::beast::websocket::stream::read_message_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 579 · prototype

```
std::size_t boost::beast::websocket::stream::read_message_max() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623896)

<a id="sym-1623996"></a>

## boost::beast::websocket::stream::secure_prng

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 607 · prototype

```
void boost::beast::websocket::stream::secure_prng(bool value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623897)

<a id="sym-1623997"></a>

## boost::beast::websocket::stream::write_buffer_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 635 · prototype

```
void boost::beast::websocket::stream::write_buffer_bytes(std::size_t amount)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623898)

<a id="sym-1623998"></a>

## boost::beast::websocket::stream::write_buffer_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 639 · prototype

```
std::size_t boost::beast::websocket::stream::write_buffer_bytes() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623899)

<a id="sym-1623999"></a>

## boost::beast::websocket::stream::text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 661 · prototype

```
void boost::beast::websocket::stream::text(bool value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623900)

<a id="sym-1624000"></a>

## boost::beast::websocket::stream::text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 665 · prototype

```
bool boost::beast::websocket::stream::text() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623901)

