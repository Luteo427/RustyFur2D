# Записи 1680001–1681000

[По модулям](README.md) · [Предыдущий том](symbols-1680.md) · [Следующий том](symbols-1682.md)

<a id="sym-1680001"></a>

## boost::json::detail::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 61 · function

```
boost::json::detail::writer::writer(storage_ptr sp,unsigned char * buf,std::size_t buf_size,serialize_options const & opts)
```

AST · строки 61–74

```
66 Инициализирует — : st_( std::move(sp), buf, buf_size) , opts_(opts)
73 Вызывает BOOST_STATIC_ASSERT(sizeof(buf_) >= 7)
```

<a id="sym-1680002"></a>

## boost::json::detail::write_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 78 · function

```
bool BOOST_FORCEINLINE boost::json::detail::write_buffer(writer & w,stream & ss0)
```

AST · строки 78–90

```
80 Объявляет — local_stream ss(ss0);
81 Объявляет — auto const n = ss.remain();
82 Если ( n < w.cs0_.remain() )
84   Вызывает ss.append(w.cs0_.data(), n)
85   Вызывает w.cs0_.skip(n)
86   Возвращает w.suspend(writer::state::lit)
88 Вызывает ss.append( w.cs0_.data(), w.cs0_.remain() )
89 Возвращает true
```

<a id="sym-1680003"></a>

## boost::json::detail::write_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 94 · function

```
bool boost::json::detail::write_buffer(writer & w,stream & ss0,F f)
```

AST · строки 94–107

```
96 Вызывает BOOST_ASSERT( w.st_.empty() )
98 Объявляет — local_stream ss(ss0);
99 Если (BOOST_JSON_LIKELY( ss.remain() >= detail::max_number_chars ))
101   Вызывает ss.advance( f(ss.data()) )
102   Возвращает true
105 Записывает в w.cs0_ значение { w.buf_, f(w.buf_) }
106 Возвращает write_buffer(w, ss)
```

<a id="sym-1680004"></a>

## boost::json::detail::write_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 111 · function

```
bool boost::json::detail::write_literal(writer & w,stream & ss)
```

AST · строки 111–128

```
113 Объявляет — constexpr std::size_t index = literal_index(Lit);
114 Объявляет — constexpr char const* literal = literal_strings[index];
115 Объявляет — constexpr std::size_t sz = literal_sizes[index];
117 Объявляет — std::size_t const n = ss.remain();
118 Если (BOOST_JSON_LIKELY( n >= sz ))
120   Вызывает ss.append( literal, sz )
121   Возвращает true
124 Вызывает ss.append(literal, n)
126 Записывает в w.cs0_ значение {literal + n, sz - n}
127 Возвращает w.suspend(writer::state::lit)
```

<a id="sym-1680005"></a>

## boost::json::detail::write_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 131 · function

```
bool boost::json::detail::write_true(writer & w,stream & ss)
```

AST · строки 131–134

```
133 Возвращает write_literal<literals::true_>(w, ss)
```

<a id="sym-1680006"></a>

## boost::json::detail::write_false

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 137 · function

```
bool boost::json::detail::write_false(writer & w,stream & ss)
```

AST · строки 137–140

```
139 Возвращает write_literal<literals::false_>(w, ss)
```

<a id="sym-1680007"></a>

## boost::json::detail::write_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 143 · function

```
bool boost::json::detail::write_null(writer & w,stream & ss)
```

AST · строки 143–146

```
145 Возвращает write_literal<literals::null>(w, ss)
```

<a id="sym-1680008"></a>

## boost::json::detail::write_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 149 · function

```
bool boost::json::detail::write_int64(writer & w,stream & ss0,std::int64_t i)
```

Возвращает результат write_buffer с аргументами  w, ss0, int64_formatter{i} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает write_buffer( w, ss0, int64_formatter{i} )
```

<a id="sym-1680009"></a>

## boost::json::detail::write_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 155 · function

```
bool boost::json::detail::write_uint64(writer & w,stream & ss0,std::uint64_t u)
```

Возвращает результат write_buffer с аргументами  w, ss0, uint64_formatter{u} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает write_buffer( w, ss0, uint64_formatter{u} )
```

<a id="sym-1680010"></a>

## boost::json::detail::write_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 161 · function

```
bool boost::json::detail::write_double(writer & w,stream & ss0,double d)
```

Возвращает результат write_buffer с аргументами  w, ss0, double_formatter{d, w.opts_.allow_infinity_and_nan} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–165

```
163 Возвращает write_buffer( w, ss0, double_formatter{d, w.opts_.allow_infinity_and_nan} )
```

<a id="sym-1680011"></a>

## boost::json::detail::resume_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 168 · function

```
bool boost::json::detail::resume_buffer(writer & w,stream & ss0)
```

AST · строки 168–176

```
170 Вызывает BOOST_ASSERT( !w.st_.empty() )
171 Объявляет — writer::state st;
172 Вызывает w.st_.pop(st)
173 Вызывает BOOST_ASSERT(st == writer::state::lit)
175 Возвращает write_buffer(w, ss0)
```

<a id="sym-1680012"></a>

## boost::json::detail::do_write_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 180 · function

```
bool boost::json::detail::do_write_string(writer & w,stream & ss0)
```

AST · строки 180–343

```
182 Объявляет — local_stream ss(ss0);
183 Объявляет — local_const_stream cs(w.cs0_);
184 Если (! StackEmpty && ! w.st_.empty())
186   Объявляет — writer::state st;
187   Вызывает w.st_.pop(st)
188   Выбор ветви — switch(st)
190     Ветка default
191     Ветка writer::state::str1
191       Переходит к метке — goto do_str1;
192     Ветка writer::state::str2
192       Переходит к метке — goto do_str2;
193     Ветка writer::state::str3
193       Переходит к метке — goto do_str3;
194     Ветка writer::state::esc1
194       Переходит к метке — goto do_esc1;
195     Ветка writer::state::utf1
195       Переходит к метке — goto do_utf1;
196     Ветка writer::state::utf2
196       Переходит к метке — goto do_utf2;
197     Ветка writer::state::utf3
197       Переходит к метке — goto do_utf3;
198     Ветка writer::state::utf4
198       Переходит к метке — goto do_utf4;
199     Ветка writer::state::utf5
199       Переходит к метке — goto do_utf5;
202 Объявляет — static constexpr char hex[] = "0123456789abcdef";
203 Объявляет — static constexpr char esc[] = "uuuuuuuubtnufruuuuuuuuuuuuuuuuuu" "\0\0\"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\\\0\0\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
214 Операция — do_str1: if(BOOST_JSON_LIKELY(ss)) ss.append('\x22'); // '"' else return w.suspend(writer::state::str1);
222 Операция — do_str2: if(BOOST_JSON_LIKELY(ss)) { std::size_t n = cs.remain(); if(BOOST_JSON_LIKELY(n > 0)) { if(ss.remain() > n) n = detail::count_unescaped( cs.data(), n); else n = detail::count_unescaped( cs.data(), ss.remain()); if(n > 0) { ss.append(cs.data(), n); cs.skip(n); if(! ss) return w.suspend(writer::state::str2); } } else { ss.append('\x22'); // '"' return true; } } else { return w.suspend(writer::state::str2); }
255 Операция — do_str3: while(BOOST_JSON_LIKELY(ss)) { if(BOOST_JSON_LIKELY(cs)) { auto const ch = *cs; auto const c = esc[static_cast< unsigned char>(ch)]; ++cs; if(! c) { ss.append(ch); } else if(c != 'u') { ss.append('\\'); if(BOOST_JSON_LIKELY(ss)) { ss.append(c); } else { w.buf_[0] = c; return w.suspend( writer::state::esc1); } } else { if(BOOST_JSON_LIKELY( ss.remain() >= 6)) { ss.append("\\u00", 4); ss.append(hex[static_cast< unsigned char>(ch) >> 4]); ss.append(hex[static_cast< unsigned char>(ch) & 15]); } else { ss.append('\\'); w.buf_[0] = hex[static_cast< unsigned char>(ch) >> 4]; w.buf_[1] = hex[static_cast< unsigned char>(ch) & 15]; goto do_utf1; } } } else { ss.append('\x22'); // '"' return true; } }
310 Возвращает w.suspend(writer::state::str3)
312 Операция — do_esc1: BOOST_ASSERT(ss);
314 Вызывает ss.append(w.buf_[0])
315 Переходит к метке — goto do_str3;
317 Операция — do_utf1: if(BOOST_JSON_LIKELY(ss)) ss.append('u'); else return w.suspend(writer::state::utf1);
322 Операция — do_utf2: if(BOOST_JSON_LIKELY(ss)) ss.append('0'); else return w.suspend(writer::state::utf2);
327 Операция — do_utf3: if(BOOST_JSON_LIKELY(ss)) ss.append('0'); else return w.suspend(writer::state::utf3);
332 Операция — do_utf4: if(BOOST_JSON_LIKELY(ss)) ss.append(w.buf_[0]); else return w.suspend(writer::state::utf4);
337 Операция — do_utf5: if(BOOST_JSON_LIKELY(ss)) ss.append(w.buf_[1]); else return w.suspend(writer::state::utf5);
342 Переходит к метке — goto do_str3;
```

<a id="sym-1680013"></a>

## boost::json::detail::write_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 346 · function

```
bool boost::json::detail::write_string(writer & w,stream & ss0)
```

AST · строки 346–349

```
348 Возвращает do_write_string<true>(w, ss0)
```

<a id="sym-1680014"></a>

## boost::json::detail::resume_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 352 · function

```
bool boost::json::detail::resume_string(writer & w,stream & ss0)
```

AST · строки 352–355

```
354 Возвращает do_write_string<false>(w, ss0)
```

<a id="sym-1680015"></a>

## boost::json::detail::write_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 359 · prototype

```
bool boost::json::detail::write_value(writer & w,stream & ss)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680019)

<a id="sym-1680016"></a>

## boost::json::detail::write_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 364 · function

```
BOOST_FORCEINLINE bool boost::json::detail::write_impl(no_conversion_tag,writer & w,stream & ss)
```

AST · строки 364–367

```
366 Возвращает write_value<StackEmpty>(w, ss)
```

<a id="sym-1680017"></a>

## boost::json::detail::write_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 371 · function

```
bool boost::json::detail::write_array(writer & w,stream & ss)
```

AST · строки 371–374

```
373 Возвращает write_impl<array, StackEmpty>(sequence_conversion_tag(), w, ss)
```

<a id="sym-1680018"></a>

## boost::json::detail::write_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 378 · function

```
bool boost::json::detail::write_object(writer & w,stream & ss)
```

AST · строки 378–381

```
380 Возвращает write_impl<object, StackEmpty>(map_like_conversion_tag(), w, ss)
```

<a id="sym-1680019"></a>

## boost::json::detail::write_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 385 · function

```
bool boost::json::detail::write_value(writer & w,stream & ss)
```

AST · строки 385–453

```
387 Если (StackEmpty || w.st_.empty())
389   Вызывает BOOST_ASSERT( w.p_ )
390   Объявляет — auto const pv = reinterpret_cast<value const*>(w.p_);
391   Выбор ветви — switch(pv->kind())
393     Ветка default
394     Ветка kind::object
395       Записывает в w.p_ значение &pv->get_object()
396       Возвращает write_object<true>(w, ss)
398     Ветка kind::array
399       Записывает в w.p_ значение &pv->get_array()
400       Возвращает write_array<true>(w, ss)
402     Ветка kind::string
404       Объявляет — auto const& js = pv->get_string();
405       Записывает в w.cs0_ значение { js.data(), js.size() }
406       Возвращает do_write_string<true>(w, ss)
409     Ветка kind::int64
410       Возвращает write_int64( w, ss, pv->get_int64() )
411     Ветка kind::uint64
412       Возвращает write_uint64( w, ss, pv->get_uint64() )
413     Ветка kind::double_
414       Возвращает write_double( w, ss, pv->get_double() )
416     Ветка kind::bool_
417       Если ( pv->get_bool() )
418         Возвращает write_true(w, ss)
419       Иначе
420         Возвращает write_false(w, ss)
422     Ветка kind::null
423       Возвращает write_null(w, ss)
426 Иначе
428   Объявляет — writer::state st;
429   Вызывает w.st_.peek(st)
430   Выбор ветви — switch(st)
432     Ветка default
433     Ветка writer::state::lit
434       Возвращает resume_buffer(w, ss)
436     Ветка writer::state::str1
436     Ветка writer::state::str2
437     Ветка writer::state::str3
437     Ветка writer::state::esc1
438     Ветка writer::state::utf1
438     Ветка writer::state::utf2
439     Ветка writer::state::utf3
439     Ветка writer::state::utf4
440     Ветка writer::state::utf5
441       Возвращает do_write_string<false>(w, ss)
443     Ветка writer::state::arr1
443     Ветка writer::state::arr2
444     Ветка writer::state::arr3
444     Ветка writer::state::arr4
445       Возвращает write_array<StackEmpty>(w, ss)
447     Ветка writer::state::obj1
447     Ветка writer::state::obj2
448     Ветка writer::state::obj3
448     Ветка writer::state::obj4
449     Ветка writer::state::obj5
449     Ветка writer::state::obj6
450       Возвращает write_object<StackEmpty>(w, ss)
```

<a id="sym-1680020"></a>

## boost::json::serializer::serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 458 · function

```
boost::json::serializer::serializer(serialize_options const & opts)
```

AST · строки 458–460

```
459 Инициализирует — : serializer({}, nullptr, 0, opts)
460 Пустое тело функции.
```

<a id="sym-1680021"></a>

## boost::json::serializer::serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 463 · function

```
boost::json::serializer::serializer(storage_ptr sp,unsigned char * buf,std::size_t buf_size,serialize_options const & opts)
```

AST · строки 463–469

```
468 Инициализирует — : detail::writer(std::move(sp), buf, buf_size, opts)
469 Пустое тело функции.
```

<a id="sym-1680022"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 473 · function

```
void boost::json::serializer::reset(value const * p)
```

AST · строки 473–480

```
475 Записывает в p_ значение p
476 Записывает в fn0_ значение &detail::write_value<true>
477 Записывает в fn1_ значение &detail::write_value<false>
478 Вызывает st_.clear()
479 Записывает в done_ значение false
```

<a id="sym-1680023"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 484 · function

```
void boost::json::serializer::reset(array const * p)
```

AST · строки 484–491

```
486 Записывает в p_ значение p
487 Записывает в fn0_ значение &detail::write_array<true>
488 Записывает в fn1_ значение &detail::write_array<false>
489 Вызывает st_.clear()
490 Записывает в done_ значение false
```

<a id="sym-1680024"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 495 · function

```
void boost::json::serializer::reset(object const * p)
```

AST · строки 495–502

```
497 Записывает в p_ значение p
498 Записывает в fn0_ значение &detail::write_object<true>
499 Записывает в fn1_ значение &detail::write_object<false>
500 Вызывает st_.clear()
501 Записывает в done_ значение false
```

<a id="sym-1680025"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 506 · function

```
void boost::json::serializer::reset(string const * p)
```

AST · строки 506–513

```
508 Записывает в cs0_ значение { p->data(), p->size() }
509 Записывает в fn0_ значение &detail::do_write_string<true>
510 Записывает в fn1_ значение &detail::do_write_string<false>
511 Вызывает st_.clear()
512 Записывает в done_ значение false
```

<a id="sym-1680026"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 517 · function

```
void boost::json::serializer::reset(string_view sv)
```

AST · строки 517–524

```
519 Записывает в cs0_ значение { sv.data(), sv.size() }
520 Записывает в fn0_ значение &detail::do_write_string<true>
521 Записывает в fn1_ значение &detail::do_write_string<false>
522 Вызывает st_.clear()
523 Записывает в done_ значение false
```

<a id="sym-1680027"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 527 · function

```
void boost::json::serializer::reset(std::nullptr_t)
```

AST · строки 527–534

```
529 Записывает в p_ значение nullptr
530 Записывает в fn0_ значение &detail::write_impl<std::nullptr_t, true>
531 Записывает в fn1_ значение &detail::write_impl<std::nullptr_t, false>
532 Вызывает st_.clear()
533 Записывает в done_ значение false
```

<a id="sym-1680028"></a>

## boost::json::serializer::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/serializer.ipp, строка 538 · function

```
string_view boost::json::serializer::read(char * dest,std::size_t size)
```

AST · строки 538–559

```
540 Если ( !fn0_ )
541   Вызывает reset(nullptr)
543 Если (BOOST_JSON_UNLIKELY(size == 0))
544   Возвращает {dest, 0}
546 Объявляет — detail::stream ss(dest, size);
547 Если (st_.empty())
548   Вызывает fn0_(*this, ss)
549 Иначе
550   Вызывает fn1_(*this, ss)
551 Если (st_.empty())
553   Записывает в done_ значение true
554   Записывает в fn0_ значение nullptr
555   Записывает в p_ значение nullptr
557 Возвращает string_view( dest, ss.used(dest))
```

<a id="sym-1680029"></a>

## boost::json::static_resource::static_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/static_resource.ipp, строка 22 · function

```
boost::json::static_resource::static_resource(unsigned char * buffer,std::size_t size)
```

AST · строки 22–29

```
25 Инициализирует — : p_(buffer) , n_(size) , size_(size)
28 Пустое тело функции.
```

<a id="sym-1680030"></a>

## boost::json::static_resource::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/static_resource.ipp, строка 33 · function

```
void boost::json::static_resource::release()
```

AST · строки 33–38

```
35 Записывает в p_ значение reinterpret_cast< char*>(p_) - (size_ - n_)
37 Записывает в n_ значение size_
```

<a id="sym-1680031"></a>

## boost::json::static_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/static_resource.ipp, строка 42 · function

```
void * boost::json::static_resource::do_allocate(std::size_t n,std::size_t align)
```

AST · строки 42–53

```
46 Объявляет — auto p = alignment::align( align, n, p_, n_);
48 Если (! p)
49   Вызывает throw_exception( std::bad_alloc(), BOOST_CURRENT_LOCATION )
50 Записывает в p_ значение reinterpret_cast<char*>(p) + n
51 Обновляет n_ операцией -= с n
52 Возвращает p
```

<a id="sym-1680032"></a>

## boost::json::static_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/static_resource.ipp, строка 57 · function

```
void boost::json::static_resource::do_deallocate(void *,std::size_t,std::size_t)
```

AST · строки 57–63

```
61 Пустое тело функции.
```

<a id="sym-1680033"></a>

## boost::json::static_resource::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/static_resource.ipp, строка 67 · function

```
bool boost::json::static_resource::do_is_equal(memory_resource const & mr) const
```

AST · строки 67–71

```
70 Возвращает this == &mr
```

<a id="sym-1680034"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 24 · function

```
boost::json::stream_parser::stream_parser(storage_ptr sp,parse_options const & opt,unsigned char * buffer,std::size_t size)
```

AST · строки 24–36

```
29 Инициализирует — : p_( opt, std::move(sp), buffer, size)
35 Вызывает reset()
```

<a id="sym-1680035"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 39 · function

```
boost::json::stream_parser::stream_parser(storage_ptr sp,parse_options const & opt)
```

AST · строки 39–49

```
42 Инициализирует — : p_( opt, std::move(sp), nullptr, 0)
48 Вызывает reset()
```

<a id="sym-1680036"></a>

## boost::json::stream_parser::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 53 · function

```
void boost::json::stream_parser::reset(storage_ptr sp)
```

AST · строки 53–57

```
55 Вызывает p_.reset()
56 Вызывает p_.handler().st.reset(sp)
```

<a id="sym-1680037"></a>

## boost::json::stream_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 61 · function

```
std::size_t boost::json::stream_parser::write_some(char const * data,std::size_t size,system::error_code & ec)
```

Возвращает результат p_.write_some с аргументами  true, data, size, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–68

```
66 Возвращает p_.write_some( true, data, size, ec)
```

<a id="sym-1680038"></a>

## boost::json::stream_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 72 · function

```
std::size_t boost::json::stream_parser::write_some(char const * data,std::size_t size,std::error_code & ec)
```

AST · строки 72–81

```
77 Объявляет — system::error_code jec;
78 Объявляет — std::size_t const result = write_some(data, size, jec);
79 Записывает в ec значение jec
80 Возвращает result
```

<a id="sym-1680039"></a>

## boost::json::stream_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 85 · function

```
std::size_t boost::json::stream_parser::write_some(char const * data,std::size_t size)
```

AST · строки 85–95

```
89 Объявляет — system::error_code ec;
90 Объявляет — auto const n = write_some( data, size, ec);
92 Если (ec)
93   Вызывает detail::throw_system_error( ec )
94 Возвращает n
```

<a id="sym-1680040"></a>

## boost::json::stream_parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 99 · function

```
std::size_t boost::json::stream_parser::write(char const * data,std::size_t size,system::error_code & ec)
```

AST · строки 99–112

```
104 Объявляет — auto const n = write_some( data, size, ec);
106 Если (! ec && n < size)
108   Вызывает BOOST_JSON_FAIL(ec, error::extra_data)
109   Вызывает p_.fail(ec)
111 Возвращает n
```

<a id="sym-1680041"></a>

## boost::json::stream_parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 116 · function

```
std::size_t boost::json::stream_parser::write(char const * data,std::size_t size,std::error_code & ec)
```

AST · строки 116–125

```
121 Объявляет — system::error_code jec;
122 Объявляет — std::size_t const result = write(data, size, jec);
123 Записывает в ec значение jec
124 Возвращает result
```

<a id="sym-1680042"></a>

## boost::json::stream_parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 129 · function

```
std::size_t boost::json::stream_parser::write(char const * data,std::size_t size)
```

AST · строки 129–139

```
133 Объявляет — system::error_code ec;
134 Объявляет — auto const n = write( data, size, ec);
136 Если (ec)
137   Вызывает detail::throw_system_error( ec )
138 Возвращает n
```

<a id="sym-1680043"></a>

## boost::json::stream_parser::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 143 · function

```
void boost::json::stream_parser::finish(system::error_code & ec)
```

Передаёт управление p_.write_some с аргументами false, nullptr, 0, ec. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает p_.write_some(false, nullptr, 0, ec)
```

<a id="sym-1680044"></a>

## boost::json::stream_parser::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 150 · function

```
void boost::json::stream_parser::finish()
```

AST · строки 150–156

```
152 Объявляет — system::error_code ec;
153 Вызывает finish(ec)
154 Если (ec)
155   Вызывает detail::throw_system_error( ec )
```

<a id="sym-1680045"></a>

## boost::json::stream_parser::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 160 · function

```
void boost::json::stream_parser::finish(std::error_code & ec)
```

AST · строки 160–165

```
162 Объявляет — system::error_code jec;
163 Вызывает finish(jec)
164 Записывает в ec значение jec
```

<a id="sym-1680046"></a>

## boost::json::stream_parser::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/stream_parser.ipp, строка 169 · function

```
value boost::json::stream_parser::release()
```

AST · строки 169–177

```
171 Если (! p_.done())
174   Вызывает finish()
176 Возвращает p_.handler().st.release()
```

<a id="sym-1680047"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 19 · function

```
boost::json::string::string(detail::key_t const &,string_view s,storage_ptr sp)
```

AST · строки 19–27

```
23 Инициализирует — : sp_(std::move(sp)) , impl_(detail::key_t{}, s, sp_)
26 Пустое тело функции.
```

<a id="sym-1680048"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 30 · function

```
boost::json::string::string(detail::key_t const &,string_view s1,string_view s2,storage_ptr sp)
```

AST · строки 30–39

```
35 Инициализирует — : sp_(std::move(sp)) , impl_(detail::key_t{}, s1, s2, sp_)
38 Пустое тело функции.
```

<a id="sym-1680049"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 43 · function

```
boost::json::string::string(InputIt first,InputIt last,storage_ptr sp)
```

AST · строки 43–51

```
47 Инициализирует — : sp_(std::move(sp)) , impl_(first, last, sp_, iter_cat<InputIt>{})
50 Пустое тело функции.
```

<a id="sym-1680050"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 56 · function

```
string & boost::json::string::assign(InputIt first,InputIt last)
```

AST · строки 56–63

```
60 Вызывает assign(first, last, iter_cat<InputIt>{})
62 Возвращает *this
```

<a id="sym-1680051"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 68 · function

```
string & boost::json::string::append(InputIt first,InputIt last)
```

AST · строки 68–73

```
70 Вызывает append(first, last, iter_cat<InputIt>{})
72 Возвращает *this
```

<a id="sym-1680052"></a>

## boost::json::string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 81 · function

```
string & boost::json::string::insert(size_type pos,InputIt first,InputIt last)
```

AST · строки 81–110

```
87 Операция — struct cleanup { detail::string_impl& s; storage_ptr const& sp; ~cleanup() { s.destroy(sp); } }
100 Объявляет — storage_ptr dsp;
101 Объявляет — detail::string_impl tmp( first, last, dsp, iter_cat<InputIt>{});
104 Объявляет — cleanup c{tmp, dsp};
105 Вызывает std::memcpy( impl_.insert_unchecked(pos, tmp.size(), sp_), tmp.data(), tmp.size())
109 Возвращает *this
```

<a id="sym-1680053"></a>

## boost::json::string::insert::cleanup::~cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 92 · function

```
boost::json::string::insert::cleanup::~cleanup()
```

Передаёт управление s.destroy с аргументами sp. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает s.destroy(sp)
```

<a id="sym-1680054"></a>

## boost::json::string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 118 · function

```
string & boost::json::string::replace(const_iterator first,const_iterator last,InputIt first2,InputIt last2)
```

AST · строки 118–152

```
125 Операция — struct cleanup { detail::string_impl& s; storage_ptr const& sp; ~cleanup() { s.destroy(sp); } }
138 Объявляет — storage_ptr dsp;
139 Объявляет — detail::string_impl tmp( first2, last2, dsp, iter_cat<InputIt>{});
142 Объявляет — cleanup c{tmp, dsp};
143 Вызывает std::memcpy( impl_.replace_unchecked( first - begin(), last - first, tmp.size(), sp_), tmp.data(), tmp.size())
151 Возвращает *this
```

<a id="sym-1680055"></a>

## boost::json::string::replace::cleanup::~cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 130 · function

```
boost::json::string::replace::cleanup::~cleanup()
```

Передаёт управление s.destroy с аргументами sp. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает s.destroy(sp)
```

<a id="sym-1680056"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 159 · function

```
void boost::json::string::assign(InputIt first,InputIt last,std::random_access_iterator_tag)
```

AST · строки 159–168

```
164 Объявляет — auto dest = impl_.assign(static_cast< size_type>(last - first), sp_);
166 Цикл с условием — while(first != last)
167   Записывает в *dest++ значение *first++
```

<a id="sym-1680057"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 173 · function

```
void boost::json::string::assign(InputIt first,InputIt last,std::input_iterator_tag)
```

AST · строки 173–188

```
178 Если (first == last)
180   Вызывает impl_.term(0)
181   Завершает вызов без значения
183 Объявляет — detail::string_impl tmp( first, last, sp_, std::input_iterator_tag{});
186 Вызывает impl_.destroy(sp_)
187 Записывает в impl_ значение tmp
```

<a id="sym-1680058"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 193 · function

```
void boost::json::string::append(InputIt first,InputIt last,std::random_access_iterator_tag)
```

AST · строки 193–208

```
199 Объявляет — auto const n = static_cast< size_type>(last - first);
201 Объявляет — char* out = impl_.append(n, sp_);
202 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER <= 1900
203   Цикл с условием — while( first != last )
204     Записывает в *out++ значение *first++
205   Ветка препроцессора — #else
206     Вызывает std::copy(first, last, out)
```

<a id="sym-1680059"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 213 · function

```
void boost::json::string::append(InputIt first,InputIt last,std::input_iterator_tag)
```

AST · строки 213–239

```
218 Операция — struct cleanup { detail::string_impl& s; storage_ptr const& sp; ~cleanup() { s.destroy(sp); } }
231 Объявляет — storage_ptr dsp;
232 Объявляет — detail::string_impl tmp( first, last, dsp, std::input_iterator_tag{});
235 Объявляет — cleanup c{tmp, dsp};
236 Вызывает std::memcpy( impl_.append(tmp.size(), sp_), tmp.data(), tmp.size())
```

<a id="sym-1680060"></a>

## boost::json::string::append::cleanup::~cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 223 · function

```
boost::json::string::append::cleanup::~cleanup()
```

Передаёт управление s.destroy с аргументами sp. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает s.destroy(sp)
```

<a id="sym-1680061"></a>

## boost::json::string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.hpp, строка 242 · function

```
char & boost::json::string::at(std::size_t pos,source_location const & loc)
```

AST · строки 242–247

```
245 Объявляет — auto const& self = *this;
246 Возвращает const_cast< char& >( self.at(pos, loc) )
```

<a id="sym-1680062"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 31 · function

```
boost::json::string::string(std::size_t count,char ch,storage_ptr sp)
```

AST · строки 31–38

```
35 Инициализирует — : sp_(std::move(sp))
37 Вызывает assign(count, ch)
```

<a id="sym-1680063"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 41 · function

```
boost::json::string::string(char const * s,storage_ptr sp)
```

AST · строки 41–47

```
44 Инициализирует — : sp_(std::move(sp))
46 Вызывает assign(s)
```

<a id="sym-1680064"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 50 · function

```
boost::json::string::string(char const * s,std::size_t count,storage_ptr sp)
```

AST · строки 50–57

```
54 Инициализирует — : sp_(std::move(sp))
56 Вызывает assign(s, count)
```

<a id="sym-1680065"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 60 · function

```
boost::json::string::string(string const & other)
```

AST · строки 60–64

```
61 Инициализирует — : sp_(other.sp_)
63 Вызывает assign(other)
```

<a id="sym-1680066"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 67 · function

```
boost::json::string::string(string const & other,storage_ptr sp)
```

AST · строки 67–73

```
70 Инициализирует — : sp_(std::move(sp))
72 Вызывает assign(other)
```

<a id="sym-1680067"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 76 · function

```
boost::json::string::string(string && other,storage_ptr sp)
```

AST · строки 76–82

```
79 Инициализирует — : sp_(std::move(sp))
81 Вызывает assign(std::move(other))
```

<a id="sym-1680068"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 85 · function

```
boost::json::string::string(string_view s,storage_ptr sp)
```

AST · строки 85–91

```
88 Инициализирует — : sp_(std::move(sp))
90 Вызывает assign(s)
```

<a id="sym-1680069"></a>

## boost::json::string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 101 · function

```
string & boost::json::string::operator =(string const & other)
```

Возвращает результат assign с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает assign(other)
```

<a id="sym-1680070"></a>

## boost::json::string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 108 · function

```
string & boost::json::string::operator =(string && other)
```

AST · строки 108–111

```
110 Возвращает assign(std::move(other))
```

<a id="sym-1680071"></a>

## boost::json::string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 115 · function

```
string & boost::json::string::operator =(char const * s)
```

Возвращает результат assign с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает assign(s)
```

<a id="sym-1680072"></a>

## boost::json::string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 122 · function

```
string & boost::json::string::operator =(string_view s)
```

Возвращает результат assign с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает assign(s)
```

<a id="sym-1680073"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 131 · function

```
string & boost::json::string::assign(size_type count,char ch)
```

AST · строки 131–140

```
135 Вызывает std::char_traits<char>::assign( impl_.assign(count, sp_), count, ch)
139 Возвращает *this
```

<a id="sym-1680074"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 144 · function

```
string & boost::json::string::assign(string const & other)
```

AST · строки 144–152

```
147 Если (this == &other)
148   Возвращает *this
149 Возвращает assign( other.data(), other.size())
```

<a id="sym-1680075"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 156 · function

```
string & boost::json::string::assign(string && other)
```

AST · строки 156–171

```
158 Если ( &other == this )
159   Возвращает *this
161 Если (*sp_ == *other.sp_)
163   Вызывает impl_.destroy(sp_)
164   Записывает в impl_ значение other.impl_
165   Операция — ::new(&other.impl_) detail::string_impl()
166   Возвращает *this
170 Возвращает assign(other)
```

<a id="sym-1680076"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 175 · function

```
string & boost::json::string::assign(char const * s,size_type count)
```

AST · строки 175–183

```
179 Вызывает std::char_traits<char>::copy( impl_.assign(count, sp_), s, count)
182 Возвращает *this
```

<a id="sym-1680077"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 187 · function

```
string & boost::json::string::assign(char const * s)
```

AST · строки 187–192

```
190 Возвращает assign(s, std::char_traits< char>::length(s))
```

<a id="sym-1680078"></a>

## boost::json::string::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 202 · function

```
void boost::json::string::shrink_to_fit()
```

Передаёт управление impl_.shrink_to_fit с аргументами sp_. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает impl_.shrink_to_fit(sp_)
```

<a id="sym-1680079"></a>

## boost::json::string::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 214 · function

```
system::result<char &> boost::json::string::try_at(std::size_t pos)
```

AST · строки 214–222

```
216 Если ( pos < size() )
217   Возвращает impl_.data()[pos]
219 Объявляет — system::error_code ec;
220 Вызывает BOOST_JSON_FAIL(ec, error::out_of_range)
221 Возвращает ec
```

<a id="sym-1680080"></a>

## boost::json::string::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 225 · function

```
system::result<char const &> boost::json::string::try_at(std::size_t pos) const
```

AST · строки 225–233

```
227 Если ( pos < size() )
228   Возвращает impl_.data()[pos]
230 Объявляет — system::error_code ec;
231 Вызывает BOOST_JSON_FAIL(ec, error::out_of_range)
232 Возвращает ec
```

<a id="sym-1680081"></a>

## boost::json::string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 236 · function

```
char const & boost::json::string::at(std::size_t pos,source_location const & loc) const
```

AST · строки 236–239

```
238 Возвращает try_at(pos).value(loc)
```

<a id="sym-1680082"></a>

## boost::json::string::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 249 · function

```
void boost::json::string::clear()
```

Передаёт управление impl_.term с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает impl_.term(0)
```

<a id="sym-1680083"></a>

## boost::json::string::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 258 · function

```
void boost::json::string::push_back(char ch)
```

AST · строки 258–261

```
260 Записывает в *impl_.append(1, sp_) значение ch
```

<a id="sym-1680084"></a>

## boost::json::string::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 265 · function

```
void boost::json::string::pop_back()
```

AST · строки 265–269

```
267 Вложенное определение — back() = 0;
268 Вызывает impl_.size(impl_.size() - 1)
```

<a id="sym-1680085"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 275 · function

```
string & boost::json::string::append(size_type count,char ch)
```

AST · строки 275–281

```
277 Вызывает std::char_traits<char>::assign( impl_.append(count, sp_), count, ch)
280 Возвращает *this
```

<a id="sym-1680086"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 285 · function

```
string & boost::json::string::append(string_view sv)
```

AST · строки 285–291

```
287 Вызывает std::char_traits<char>::copy( impl_.append(sv.size(), sp_), sv.data(), sv.size())
290 Возвращает *this
```

<a id="sym-1680087"></a>

## boost::json::string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 297 · function

```
string & boost::json::string::insert(size_type pos,string_view sv)
```

AST · строки 297–303

```
301 Вызывает impl_.insert(pos, sv.data(), sv.size(), sp_)
302 Возвращает *this
```

<a id="sym-1680088"></a>

## boost::json::string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 307 · function

```
string & boost::json::string::insert(std::size_t pos,std::size_t count,char ch)
```

AST · строки 307–316

```
312 Вызывает std::char_traits<char>::assign( impl_.insert_unchecked(pos, count, sp_), count, ch)
315 Возвращает *this
```

<a id="sym-1680089"></a>

## boost::json::string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 322 · function

```
string & boost::json::string::replace(std::size_t pos,std::size_t count,string_view sv)
```

AST · строки 322–329

```
327 Вызывает impl_.replace(pos, count, sv.data(), sv.size(), sp_)
328 Возвращает *this
```

<a id="sym-1680090"></a>

## boost::json::string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 333 · function

```
string & boost::json::string::replace(std::size_t pos,std::size_t count,std::size_t count2,char ch)
```

AST · строки 333–343

```
339 Вызывает std::char_traits<char>::assign( impl_.replace_unchecked(pos, count, count2, sp_), count2, ch)
342 Возвращает *this
```

<a id="sym-1680091"></a>

## boost::json::string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 349 · function

```
string & boost::json::string::erase(size_type pos,size_type count)
```

AST с фрагментами · строки 349–366

```
353 Если (pos > impl_.size())
355   Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
356   Вызывает detail::throw_system_error( error::out_of_range, &loc )
358 Если ( count > impl_.size() - pos)
359   Записывает в count значение impl_.size() - pos
360 Вызывает std::char_traits<char>::move( impl_.data() + pos, impl_.data() + pos + count, impl_.size() - pos - count + 1)
364 Вызывает impl_.term(impl_.size() - count)
365 Возвращает *this
```

<a id="sym-1680092"></a>

## boost::json::string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 370 · function

```
iterator boost::json::string::erase(const_iterator pos)
```

Возвращает результат erase с аргументами pos, pos+1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–374

```
373 Возвращает erase(pos, pos+1)
```

<a id="sym-1680093"></a>

## boost::json::string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 378 · function

```
iterator boost::json::string::erase(const_iterator first,const_iterator last)
```

AST · строки 378–387

```
383 Объявляет — auto const pos = first - begin();
384 Объявляет — auto const count = last - first;
385 Вызывает erase(pos, count)
386 Возвращает data() + pos
```

<a id="sym-1680094"></a>

## boost::json::string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 393 · function

```
void boost::json::string::resize(size_type count,char ch)
```

AST · строки 393–407

```
395 Если (count <= impl_.size())
397   Вызывает impl_.term(count)
398   Завершает вызов без значения
401 Вызывает reserve(count)
402 Вызывает std::char_traits<char>::assign( impl_.end(), count - impl_.size(), ch)
406 Вызывает grow(count - size())
```

<a id="sym-1680095"></a>

## boost::json::string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 413 · function

```
void boost::json::string::swap(string & other)
```

AST · строки 413–428

```
415 Если (*sp_ == *other.sp_)
417   Вызывает std::swap(impl_, other.impl_)
418   Завершает вызов без значения
420 Объявляет — string temp1( std::move(*this), other.sp_);
422 Объявляет — string temp2( std::move(other), sp_);
424 Вызывает this->~string()
425 Операция — ::new(this) string(pilfer(temp2))
426 Вызывает other.~string()
427 Операция — ::new(&other) string(pilfer(temp1))
```

<a id="sym-1680096"></a>

## boost::json::string::reserve_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 434 · function

```
void boost::json::string::reserve_impl(size_type new_cap)
```

AST · строки 434–451

```
436 Вызывает BOOST_ASSERT( new_cap >= impl_.capacity())
438 Если (new_cap > impl_.capacity())
441   Записывает в new_cap значение detail::string_impl::growth( new_cap, impl_.capacity())
443   Объявляет — detail::string_impl tmp(new_cap, sp_);
444   Вызывает std::char_traits<char>::copy(tmp.data(), impl_.data(), impl_.size() + 1)
446   Вызывает tmp.size(impl_.size())
447   Вызывает impl_.destroy(sp_)
448   Записывает в impl_ значение tmp
449   Завершает вызов без значения
```

<a id="sym-1680097"></a>

## std::hash::boost::json::string::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/string.ipp, строка 459 · function

```
std::size_t std::hash::boost::json::string::operator ()(::boost::json::string const & js) const
```

Границы Ctags · строки 459–463

```
462 Возвращает ::boost::hash< ::boost::json::string >()( js )
```

<a id="sym-1680098"></a>

## boost::json::value::at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.hpp, строка 17 · function

```
value & boost::json::value::at_pointer(string_view ptr,source_location const & loc)
```

AST · строки 17–21

```
19 Объявляет — auto const& self = *this;
20 Возвращает const_cast<value&>( self.at_pointer(ptr, loc) )
```

<a id="sym-1680099"></a>

## boost::json::value::at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.hpp, строка 24 · function

```
value && boost::json::value::at_pointer(string_view ptr,source_location const & loc)
```

AST · строки 24–27

```
26 Возвращает std::move( at_pointer(ptr, loc) )
```

<a id="sym-1680100"></a>

## boost::json::__anone75d34c80111::value_hasher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 36 · function

```
void boost::json::__anone75d34c80111::value_hasher::operator ()(T && t) const
```

Передаёт управление boost::hash_combine с аргументами  seed, t . Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает boost::hash_combine( seed, t )
```

<a id="sym-1680101"></a>

## boost::json::__anone75d34c80111::to_bitmask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 50 · function

```
long boost::json::__anone75d34c80111::to_bitmask(parse_options const & opts)
```

AST · строки 50–60

```
52 Операция — using E = stream_parse_flags;
53 Возвращает (opts.allow_comments ? static_cast<long>(E::allow_comments) : 0) | (opts.allow_trailing_commas ? static_cast<long>(E::allow_trailing_commas) : 0) | (opts.allow_invalid_utf8 ? static_cast<long>(E::allow_invalid_utf8) : 0)
```

<a id="sym-1680102"></a>

## boost::json::__anone75d34c80111::get_parse_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 63 · function

```
parse_options boost::json::__anone75d34c80111::get_parse_options(std::istream & is)
```

AST · строки 63–76

```
65 Объявляет — long const flags = is.iword(parse_flags_xalloc);
67 Операция — using E = stream_parse_flags;
68 Объявляет — parse_options opts;
69 Записывает в opts.allow_comments значение flags & static_cast<long>(E::allow_comments) ? true : false
71 Записывает в opts.allow_trailing_commas значение flags & static_cast<long>(E::allow_trailing_commas) ? true : false
73 Записывает в opts.allow_invalid_utf8 значение flags & static_cast<long>(E::allow_invalid_utf8) ? true : false
75 Возвращает opts
```

<a id="sym-1680103"></a>

## boost::json::value::~value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 81 · function

```
boost::json::value::~value()
```

AST · строки 81–105

```
83 Выбор ветви — switch(kind())
85   Ветка json::kind::null
86   Ветка json::kind::bool_
87   Ветка json::kind::int64
88   Ветка json::kind::uint64
89   Ветка json::kind::double_
90     Вызывает sca_.~scalar()
91     Выходит из ближайшего цикла или switch — break;
93   Ветка json::kind::string
94     Вызывает str_.~string()
95     Выходит из ближайшего цикла или switch — break;
97   Ветка json::kind::array
98     Вызывает arr_.~array()
99     Выходит из ближайшего цикла или switch — break;
101   Ветка json::kind::object
102     Вызывает obj_.~object()
103     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1680104"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 108 · function

```
boost::json::value::value(value const & other,storage_ptr sp)
```

AST · строки 108–161

```
112 Выбор ветви — switch(other.kind())
114   Ветка json::kind::null
115     Операция — ::new(&sca_) scalar( std::move(sp))
117     Выходит из ближайшего цикла или switch — break;
119   Ветка json::kind::bool_
120     Операция — ::new(&sca_) scalar( other.sca_.b, std::move(sp))
123     Выходит из ближайшего цикла или switch — break;
125   Ветка json::kind::int64
126     Операция — ::new(&sca_) scalar( other.sca_.i, std::move(sp))
129     Выходит из ближайшего цикла или switch — break;
131   Ветка json::kind::uint64
132     Операция — ::new(&sca_) scalar( other.sca_.u, std::move(sp))
135     Выходит из ближайшего цикла или switch — break;
137   Ветка json::kind::double_
138     Операция — ::new(&sca_) scalar( other.sca_.d, std::move(sp))
141     Выходит из ближайшего цикла или switch — break;
143   Ветка json::kind::string
144     Операция — ::new(&str_) string( other.str_, std::move(sp))
147     Выходит из ближайшего цикла или switch — break;
149   Ветка json::kind::array
150     Операция — ::new(&arr_) array( other.arr_, std::move(sp))
153     Выходит из ближайшего цикла или switch — break;
155   Ветка json::kind::object
156     Операция — ::new(&obj_) object( other.obj_, std::move(sp))
159     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1680105"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 164 · function

```
boost::json::value::value(value && other)
```

AST · строки 164–168

```
166 Вызывает relocate(this, other)
167 Операция — ::new(&other.sca_) scalar(sp_)
```

<a id="sym-1680106"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 171 · function

```
boost::json::value::value(value && other,storage_ptr sp)
```

AST · строки 171–220

```
175 Выбор ветви — switch(other.kind())
177   Ветка json::kind::null
178     Операция — ::new(&sca_) scalar( std::move(sp))
180     Выходит из ближайшего цикла или switch — break;
182   Ветка json::kind::bool_
183     Операция — ::new(&sca_) scalar( other.sca_.b, std::move(sp))
185     Выходит из ближайшего цикла или switch — break;
187   Ветка json::kind::int64
188     Операция — ::new(&sca_) scalar( other.sca_.i, std::move(sp))
190     Выходит из ближайшего цикла или switch — break;
192   Ветка json::kind::uint64
193     Операция — ::new(&sca_) scalar( other.sca_.u, std::move(sp))
195     Выходит из ближайшего цикла или switch — break;
197   Ветка json::kind::double_
198     Операция — ::new(&sca_) scalar( other.sca_.d, std::move(sp))
200     Выходит из ближайшего цикла или switch — break;
202   Ветка json::kind::string
203     Операция — ::new(&str_) string( std::move(other.str_), std::move(sp))
206     Выходит из ближайшего цикла или switch — break;
208   Ветка json::kind::array
209     Операция — ::new(&arr_) array( std::move(other.arr_), std::move(sp))
212     Выходит из ближайшего цикла или switch — break;
214   Ветка json::kind::object
215     Операция — ::new(&obj_) object( std::move(other.obj_), std::move(sp))
218     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1680107"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 229 · function

```
boost::json::value::value(std::initializer_list<value_ref> init,storage_ptr sp)
```

AST · строки 229–254

```
233 Если (value_ref::maybe_object(init))
235   Операция — ::new(&obj_) object( value_ref::make_object( init, std::move(sp)))
239 Иначе
241   Если ( init.size() == 1 )
243     Операция — ::new(&sca_) scalar()
244     Объявляет — value temp = init.begin()->make_value( std::move(sp) );
245     Вызывает swap(temp)
247   Иначе
249     Операция — ::new(&arr_) array( value_ref::make_array( init, std::move(sp)))
```

<a id="sym-1680108"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 264 · function

```
value & boost::json::value::operator =(value const & other)
```

AST · строки 264–269

```
266 Вызывает value(other, storage()).swap(*this)
268 Возвращает *this
```

<a id="sym-1680109"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 273 · function

```
value & boost::json::value::operator =(value && other)
```

AST · строки 273–278

```
275 Вызывает value(std::move(other), storage()).swap(*this)
277 Возвращает *this
```

<a id="sym-1680110"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 282 · function

```
value & boost::json::value::operator =(std::initializer_list<value_ref> init)
```

AST · строки 282–288

```
285 Вызывает value(init, storage()).swap(*this)
287 Возвращает *this
```

<a id="sym-1680111"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 292 · function

```
value & boost::json::value::operator =(string_view s)
```

AST · строки 292–296

```
294 Вызывает value(s, storage()).swap(*this)
295 Возвращает *this
```

<a id="sym-1680112"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 300 · function

```
value & boost::json::value::operator =(char const * s)
```

AST · строки 300–304

```
302 Вызывает value(s, storage()).swap(*this)
303 Возвращает *this
```

<a id="sym-1680113"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 308 · function

```
value & boost::json::value::operator =(string const & str)
```

AST · строки 308–312

```
310 Вызывает value(str, storage()).swap(*this)
311 Возвращает *this
```

<a id="sym-1680114"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 316 · function

```
value & boost::json::value::operator =(string && str)
```

AST · строки 316–321

```
318 Вызывает value(std::move(str), storage()).swap(*this)
320 Возвращает *this
```

<a id="sym-1680115"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 325 · function

```
value & boost::json::value::operator =(array const & arr)
```

AST · строки 325–329

```
327 Вызывает value(arr, storage()).swap(*this)
328 Возвращает *this
```

<a id="sym-1680116"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 333 · function

```
value & boost::json::value::operator =(array && arr)
```

AST · строки 333–338

```
335 Вызывает value(std::move(arr), storage()).swap(*this)
337 Возвращает *this
```

<a id="sym-1680117"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 342 · function

```
value & boost::json::value::operator =(object const & obj)
```

AST · строки 342–346

```
344 Вызывает value(obj, storage()).swap(*this)
345 Возвращает *this
```

<a id="sym-1680118"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 350 · function

```
value & boost::json::value::operator =(object && obj)
```

AST · строки 350–355

```
352 Вызывает value(std::move(obj), storage()).swap(*this)
354 Возвращает *this
```

<a id="sym-1680119"></a>

## boost::json::value::try_as_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 364 · function

```
system::result<array &> boost::json::value::try_as_array()
```

AST · строки 364–372

```
366 Если ( is_array() )
367   Возвращает arr_
369 Объявляет — system::error_code ec;
370 Вызывает BOOST_JSON_FAIL(ec, error::not_array)
371 Возвращает ec
```

<a id="sym-1680120"></a>

## boost::json::value::try_as_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 375 · function

```
system::result<array const &> boost::json::value::try_as_array() const
```

AST · строки 375–383

```
377 Если ( is_array() )
378   Возвращает arr_
380 Объявляет — system::error_code ec;
381 Вызывает BOOST_JSON_FAIL(ec, error::not_array)
382 Возвращает ec
```

<a id="sym-1680121"></a>

## boost::json::value::try_as_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 386 · function

```
system::result<object &> boost::json::value::try_as_object()
```

AST · строки 386–394

```
388 Если ( is_object() )
389   Возвращает obj_
391 Объявляет — system::error_code ec;
392 Вызывает BOOST_JSON_FAIL(ec, error::not_object)
393 Возвращает ec
```

<a id="sym-1680122"></a>

## boost::json::value::try_as_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 397 · function

```
system::result<object const &> boost::json::value::try_as_object() const
```

AST · строки 397–405

```
399 Если ( is_object() )
400   Возвращает obj_
402 Объявляет — system::error_code ec;
403 Вызывает BOOST_JSON_FAIL(ec, error::not_object)
404 Возвращает ec
```

<a id="sym-1680123"></a>

## boost::json::value::try_as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 408 · function

```
system::result<string &> boost::json::value::try_as_string()
```

AST · строки 408–416

```
410 Если ( is_string() )
411   Возвращает str_
413 Объявляет — system::error_code ec;
414 Вызывает BOOST_JSON_FAIL(ec, error::not_string)
415 Возвращает ec
```

<a id="sym-1680124"></a>

## boost::json::value::try_as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 419 · function

```
system::result<string const &> boost::json::value::try_as_string() const
```

AST · строки 419–427

```
421 Если ( is_string() )
422   Возвращает str_
424 Объявляет — system::error_code ec;
425 Вызывает BOOST_JSON_FAIL(ec, error::not_string)
426 Возвращает ec
```

<a id="sym-1680125"></a>

## boost::json::value::try_as_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 430 · function

```
system::result<std::int64_t &> boost::json::value::try_as_int64()
```

AST · строки 430–438

```
432 Если ( is_int64() )
433   Возвращает sca_.i
435 Объявляет — system::error_code ec;
436 Вызывает BOOST_JSON_FAIL(ec, error::not_int64)
437 Возвращает ec
```

<a id="sym-1680126"></a>

## boost::json::value::try_as_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 441 · function

```
system::result<std::int64_t> boost::json::value::try_as_int64() const
```

AST · строки 441–449

```
443 Если ( is_int64() )
444   Возвращает sca_.i
446 Объявляет — system::error_code ec;
447 Вызывает BOOST_JSON_FAIL(ec, error::not_int64)
448 Возвращает ec
```

<a id="sym-1680127"></a>

## boost::json::value::try_as_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 452 · function

```
system::result<std::uint64_t &> boost::json::value::try_as_uint64()
```

AST · строки 452–460

```
454 Если ( is_uint64() )
455   Возвращает sca_.u
457 Объявляет — system::error_code ec;
458 Вызывает BOOST_JSON_FAIL(ec, error::not_uint64)
459 Возвращает ec
```

<a id="sym-1680128"></a>

## boost::json::value::try_as_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 463 · function

```
system::result<std::uint64_t> boost::json::value::try_as_uint64() const
```

AST · строки 463–471

```
465 Если ( is_uint64() )
466   Возвращает sca_.u
468 Объявляет — system::error_code ec;
469 Вызывает BOOST_JSON_FAIL(ec, error::not_uint64)
470 Возвращает ec
```

<a id="sym-1680129"></a>

## boost::json::value::try_as_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 474 · function

```
system::result<double &> boost::json::value::try_as_double()
```

AST · строки 474–482

```
476 Если ( is_double() )
477   Возвращает sca_.d
479 Объявляет — system::error_code ec;
480 Вызывает BOOST_JSON_FAIL(ec, error::not_double)
481 Возвращает ec
```

<a id="sym-1680130"></a>

## boost::json::value::try_as_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 485 · function

```
system::result<double> boost::json::value::try_as_double() const
```

AST · строки 485–493

```
487 Если ( is_double() )
488   Возвращает sca_.d
490 Объявляет — system::error_code ec;
491 Вызывает BOOST_JSON_FAIL(ec, error::not_double)
492 Возвращает ec
```

<a id="sym-1680131"></a>

## boost::json::value::try_as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 496 · function

```
system::result<bool &> boost::json::value::try_as_bool()
```

AST · строки 496–504

```
498 Если ( is_bool() )
499   Возвращает sca_.b
501 Объявляет — system::error_code ec;
502 Вызывает BOOST_JSON_FAIL(ec, error::not_bool)
503 Возвращает ec
```

<a id="sym-1680132"></a>

## boost::json::value::try_as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 507 · function

```
system::result<bool> boost::json::value::try_as_bool() const
```

AST · строки 507–515

```
509 Если ( is_bool() )
510   Возвращает sca_.b
512 Объявляет — system::error_code ec;
513 Вызывает BOOST_JSON_FAIL(ec, error::not_bool)
514 Возвращает ec
```

<a id="sym-1680133"></a>

## boost::json::value::try_as_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 518 · function

```
system::result<std::nullptr_t> boost::json::value::try_as_null() const
```

AST · строки 518–526

```
520 Если ( is_null() )
521   Возвращает nullptr
523 Объявляет — system::error_code ec;
524 Вызывает BOOST_JSON_FAIL(ec, error::not_null)
525 Возвращает ec
```

<a id="sym-1680134"></a>

## boost::json::value::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 529 · function

```
boost::system::result<value &> boost::json::value::try_at(string_view key)
```

AST · строки 529–535

```
531 Объявляет — auto r = try_as_object();
532 Если ( !r )
533   Возвращает r.error()
534 Возвращает r->try_at(key)
```

<a id="sym-1680135"></a>

## boost::json::value::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 538 · function

```
boost::system::result<value const &> boost::json::value::try_at(string_view key) const
```

AST · строки 538–544

```
540 Объявляет — auto r = try_as_object();
541 Если ( !r )
542   Возвращает r.error()
543 Возвращает r->try_at(key)
```

<a id="sym-1680136"></a>

## boost::json::value::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 547 · function

```
boost::system::result<value &> boost::json::value::try_at(std::size_t pos)
```

AST · строки 547–553

```
549 Объявляет — auto r = try_as_array();
550 Если ( !r )
551   Возвращает r.error()
552 Возвращает r->try_at(pos)
```

<a id="sym-1680137"></a>

## boost::json::value::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 556 · function

```
boost::system::result<value const &> boost::json::value::try_at(std::size_t pos) const
```

AST · строки 556–562

```
558 Объявляет — auto r = try_as_array();
559 Если ( !r )
560   Возвращает r.error()
561 Возвращает r->try_at(pos)
```

<a id="sym-1680138"></a>

## boost::json::value::as_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 565 · function

```
object const & boost::json::value::as_object(source_location const & loc) const
```

AST · строки 565–568

```
567 Возвращает try_as_object().value(loc)
```

<a id="sym-1680139"></a>

## boost::json::value::as_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 571 · function

```
array const & boost::json::value::as_array(source_location const & loc) const
```

AST · строки 571–574

```
573 Возвращает try_as_array().value(loc)
```

<a id="sym-1680140"></a>

## boost::json::value::as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 577 · function

```
string const & boost::json::value::as_string(source_location const & loc) const
```

AST · строки 577–580

```
579 Возвращает try_as_string().value(loc)
```

<a id="sym-1680141"></a>

## boost::json::value::as_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 583 · function

```
std::int64_t & boost::json::value::as_int64(source_location const & loc)
```

AST · строки 583–586

```
585 Возвращает try_as_int64().value(loc)
```

<a id="sym-1680142"></a>

## boost::json::value::as_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 589 · function

```
std::int64_t boost::json::value::as_int64(source_location const & loc) const
```

AST · строки 589–592

```
591 Возвращает try_as_int64().value(loc)
```

<a id="sym-1680143"></a>

## boost::json::value::as_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 595 · function

```
std::uint64_t & boost::json::value::as_uint64(source_location const & loc)
```

AST · строки 595–598

```
597 Возвращает try_as_uint64().value(loc)
```

<a id="sym-1680144"></a>

## boost::json::value::as_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 601 · function

```
std::uint64_t boost::json::value::as_uint64(source_location const & loc) const
```

AST · строки 601–604

```
603 Возвращает try_as_uint64().value(loc)
```

<a id="sym-1680145"></a>

## boost::json::value::as_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 607 · function

```
double & boost::json::value::as_double(source_location const & loc)
```

AST · строки 607–610

```
609 Возвращает try_as_double().value(loc)
```

<a id="sym-1680146"></a>

## boost::json::value::as_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 613 · function

```
double boost::json::value::as_double(source_location const & loc) const
```

AST · строки 613–616

```
615 Возвращает try_as_double().value(loc)
```

<a id="sym-1680147"></a>

## boost::json::value::as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 619 · function

```
bool & boost::json::value::as_bool(source_location const & loc)
```

AST · строки 619–622

```
621 Возвращает try_as_bool().value(loc)
```

<a id="sym-1680148"></a>

## boost::json::value::as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 625 · function

```
bool boost::json::value::as_bool(source_location const & loc) const
```

AST · строки 625–628

```
627 Возвращает try_as_bool().value(loc)
```

<a id="sym-1680149"></a>

## boost::json::value::emplace_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 638 · function

```
string & boost::json::value::emplace_string()
```

AST · строки 638–641

```
640 Возвращает *::new(&str_) string(destroy())
```

<a id="sym-1680150"></a>

## boost::json::value::emplace_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 645 · function

```
array & boost::json::value::emplace_array()
```

AST · строки 645–648

```
647 Возвращает *::new(&arr_) array(destroy())
```

<a id="sym-1680151"></a>

## boost::json::value::emplace_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 652 · function

```
object & boost::json::value::emplace_object()
```

AST · строки 652–655

```
654 Возвращает *::new(&obj_) object(destroy())
```

<a id="sym-1680152"></a>

## boost::json::value::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 659 · function

```
void boost::json::value::swap(value & other)
```

AST · строки 659–688

```
661 Если (*storage() == *other.storage())
664   Операция — union U { value tmp; U(){} ~U(){} }
670   Объявляет — U u;
671   Вызывает relocate(&u.tmp, *this)
672   Вызывает relocate(this, other)
673   Вызывает relocate(&other, u.tmp)
674   Завершает вызов без значения
678 Объявляет — value temp1( std::move(*this), other.storage());
681 Объявляет — value temp2( std::move(other), this->storage());
684 Вызывает other.~value()
685 Операция — ::new(&other) value(pilfer(temp1))
686 Вызывает this->~value()
687 Операция — ::new(this) value(pilfer(temp2))
```

<a id="sym-1680153"></a>

## boost::json::value::swap::U::U

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 667 · function

```
boost::json::value::swap::U::U()
```

AST · строки 667–667

```
667 Пустое тело функции.
```

<a id="sym-1680154"></a>

## boost::json::value::swap::U::~U

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 668 · function

```
boost::json::value::swap::U::~U()
```

AST · строки 668–668

```
668 Пустое тело функции.
```

<a id="sym-1680155"></a>

## boost::json::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 691 · function

```
std::istream & boost::json::operator >>(std::istream & is,value & jv)
```

AST с фрагментами · строки 691–789

```
695 Операция — using Traits = std::istream::traits_type;
698 Объявляет — std::istream::sentry sentry(is);
699 Если ( !sentry )
700   Возвращает is
702 Объявляет — parse_options opts = get_parse_options( is );
703 Если ( auto depth = static_cast<std::size_t>( is.iword(parse_depth_xalloc) ) )
704   Записывает в opts.max_depth значение depth
706 Объявляет — unsigned char parser_buf[BOOST_JSON_STACK_BUFFER_SIZE / 2];
707 Объявляет — stream_parser p( {}, opts, parser_buf );
708 Вызывает p.reset( jv.storage() )
710 Объявляет — char read_buf[BOOST_JSON_STACK_BUFFER_SIZE / 2];
711 Объявляет — std::streambuf& buf = *is.rdbuf();
712 Объявляет — std::ios::iostate err = std::ios::goodbit;
713 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
714   Фрагмент с неоднозначным синтаксисом — try
717 Цикл с условием — while( true )
719   Объявляет — system::error_code ec;
724   Объявляет — std::istream::int_type c = is.rdbuf()->sgetc();
727   Если ( Traits::eq_int_type(c, Traits::eof()) )
729     Обновляет err операцией |= с std::ios::eofbit
730     Вызывает p.finish(ec)
731     Если ( ec.failed() )
732       Выходит из ближайшего цикла или switch — break;
737   Если ( p.done() )
739     Записывает в jv значение p.release()
740     Возвращает is
746   Объявляет — std::streamsize available = buf.in_avail();
748   Вызывает BOOST_ASSERT( available > 0 )
750   Записывает в available значение ( std::min )( static_cast<std::size_t>(available), sizeof(read_buf) )
753   Записывает в available значение buf.sgetn( read_buf, available )
755   Объявляет — std::size_t consumed = p.write_some( read_buf, static_cast<std::size_t>(available), ec );
760   Цикл с условием — while( consumed++ < static_cast<std::size_t>(available) )
762     Объявляет — std::istream::int_type const status = buf.sungetc();
763     Вызывает BOOST_ASSERT( status != Traits::eof() )
764     Операция — (void)status
767   Если ( ec.failed() )
768     Выходит из ближайшего цикла или switch — break;
771 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
772   Вложенное определение — catch(...)
787 Вызывает is.setstate(err | std::ios::failbit)
788 Возвращает is
```

<a id="sym-1680156"></a>

## boost::json::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 792 · function

```
std::istream & boost::json::operator >>(std::istream & is,parse_options const & opts)
```

AST · строки 792–799

```
796 Записывает в is.iword(parse_flags_xalloc) значение to_bitmask(opts)
797 Записывает в is.iword(parse_depth_xalloc) значение static_cast<long>(opts.max_depth)
798 Возвращает is
```

<a id="sym-1680157"></a>

## boost::json::value::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 809 · function

```
storage_ptr boost::json::value::destroy()
```

AST · строки 809–843

```
811 Выбор ветви — switch(kind())
813   Ветка json::kind::null
814   Ветка json::kind::bool_
815   Ветка json::kind::int64
816   Ветка json::kind::uint64
817   Ветка json::kind::double_
818     Выходит из ближайшего цикла или switch — break;
820   Ветка json::kind::string
822     Объявляет — auto sp = str_.storage();
823     Вызывает str_.~string()
824     Возвращает sp
827   Ветка json::kind::array
829     Объявляет — auto sp = arr_.storage();
830     Вызывает arr_.~array()
831     Возвращает sp
834   Ветка json::kind::object
836     Объявляет — auto sp = obj_.storage();
837     Вызывает obj_.~object()
838     Возвращает sp
842 Возвращает std::move(sp_)
```

<a id="sym-1680158"></a>

## boost::json::value::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 847 · function

```
bool boost::json::value::equal(value const & other) const
```

AST · строки 847–908

```
849 Выбор ветви — switch(kind())
851   Ветка default
852   Ветка json::kind::null
853     Возвращает other.kind() == json::kind::null
855   Ветка json::kind::bool_
856     Возвращает other.kind() == json::kind::bool_ && get_bool() == other.get_bool()
860   Ветка json::kind::int64
861     Выбор ветви — switch(other.kind())
863       Ветка json::kind::int64
864         Возвращает get_int64() == other.get_int64()
865       Ветка json::kind::uint64
866         Если (get_int64() < 0)
867           Возвращает false
868         Возвращает static_cast<std::uint64_t>( get_int64()) == other.get_uint64()
870       Ветка default
871         Возвращает false
874   Ветка json::kind::uint64
875     Выбор ветви — switch(other.kind())
877       Ветка json::kind::uint64
878         Возвращает get_uint64() == other.get_uint64()
879       Ветка json::kind::int64
880         Если (other.get_int64() < 0)
881           Возвращает false
882         Возвращает static_cast<std::uint64_t>( other.get_int64()) == get_uint64()
884       Ветка default
885         Возвращает false
888   Ветка json::kind::double_
889     Возвращает other.kind() == json::kind::double_ && get_double() == other.get_double()
893   Ветка json::kind::string
894     Возвращает other.kind() == json::kind::string && get_string() == other.get_string()
898   Ветка json::kind::array
899     Возвращает other.kind() == json::kind::array && get_array() == other.get_array()
903   Ветка json::kind::object
904     Возвращает other.kind() == json::kind::object && get_object() == other.get_object()
```

<a id="sym-1680159"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 922 · function

```
boost::json::key_value_pair::key_value_pair(pilfered<json::value> key,pilfered<json::value> value)
```

AST · строки 922–930

```
925 Инициализирует — : value_(value)
927 Объявляет — std::size_t len;
928 Записывает в key_ значение access::release_key(key.get(), len)
929 Записывает в len_ значение static_cast<std::uint32_t>(len)
```

<a id="sym-1680160"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 933 · function

```
boost::json::key_value_pair::key_value_pair(key_value_pair const & other,storage_ptr sp)
```

AST · строки 933–947

```
936 Инициализирует — : value_(other.value_, std::move(sp))
938 Объявляет — auto p = reinterpret_cast< char*>(value_.storage()-> allocate(other.len_ + 1, alignof(char)));
942 Вызывает std::memcpy( p, other.key_, other.len_)
944 Записывает в len_ значение other.len_
945 Записывает в p[len_] значение 0
946 Записывает в key_ значение p
```

<a id="sym-1680161"></a>

## boost::json::detail::hash_value_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 955 · function

```
std::size_t boost::json::detail::hash_value_impl(value const & jv)
```

AST · строки 955–964

```
957 Объявляет — std::size_t seed = 0;
959 Объявляет — kind const k = jv.kind();
960 Вызывает boost::hash_combine( seed, k != kind::int64 ? k : kind::uint64 )
962 Вызывает visit( value_hasher{seed}, jv )
963 Возвращает seed
```

<a id="sym-1680162"></a>

## std::hash::boost::json::value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value.ipp, строка 977 · function

```
std::size_t std::hash::boost::json::value::operator ()(::boost::json::value const & jv) const
```

Границы Ctags · строки 977–981

```
980 Возвращает ::boost::hash< ::boost::json::value >()( jv )
```

<a id="sym-1680163"></a>

## boost::json::value_ref::from_builtin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.hpp, строка 19 · function

```
value boost::json::value_ref::from_builtin(void const * p,storage_ptr sp)
```

AST · строки 19–27

```
23 Возвращает value( *reinterpret_cast< T const*>(p), std::move(sp))
```

<a id="sym-1680164"></a>

## boost::json::value_ref::from_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.hpp, строка 32 · function

```
value boost::json::value_ref::from_const(void const * p,storage_ptr sp)
```

AST · строки 32–40

```
36 Возвращает value( *reinterpret_cast< T const*>(p), std::move(sp))
```

<a id="sym-1680165"></a>

## boost::json::value_ref::from_rvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.hpp, строка 45 · function

```
value boost::json::value_ref::from_rvalue(void * p,storage_ptr sp)
```

AST · строки 45–53

```
49 Возвращает value( std::move( *reinterpret_cast<T*>(p)), std::move(sp))
```

<a id="sym-1680166"></a>

## boost::json::value_ref::operator value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 21 · function

```
boost::json::value_ref::operator value() const
```

Возвращает результат make_value с аргументами {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–25

```
24 Возвращает make_value({})
```

<a id="sym-1680167"></a>

## boost::json::value_ref::from_init_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 29 · function

```
value boost::json::value_ref::from_init_list(void const * p,storage_ptr sp)
```

AST · строки 29–37

```
33 Возвращает make_value( *reinterpret_cast< init_list const*>(p), std::move(sp))
```

<a id="sym-1680168"></a>

## boost::json::value_ref::is_key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 41 · function

```
bool boost::json::value_ref::is_key_value_pair() const
```

AST · строки 41–53

```
43 Если (what_ != what::ini)
44   Возвращает false
45 Если (arg_.init_list_.size() != 2)
46   Возвращает false
47 Объявляет — auto const& e = *arg_.init_list_.begin();
49 Если ( e.what_ != what::str && e.what_ != what::strfunc)
51   Возвращает false
52 Возвращает true
```

<a id="sym-1680169"></a>

## boost::json::value_ref::maybe_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 57 · function

```
bool boost::json::value_ref::maybe_object(std::initializer_list<value_ref> init)
```

AST · строки 57–65

```
61 Перебор — for(auto const& e : init)
62   Если (! e.is_key_value_pair())
63     Возвращает false
64 Возвращает true
```

<a id="sym-1680170"></a>

## boost::json::value_ref::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 69 · function

```
string_view boost::json::value_ref::get_string() const
```

AST · строки 69–77

```
71 Вызывает BOOST_ASSERT( what_ == what::str || what_ == what::strfunc)
74 Если (what_ == what::strfunc)
75   Возвращает *static_cast<const string*>(f_.p)
76 Возвращает arg_.str_
```

<a id="sym-1680171"></a>

## boost::json::value_ref::make_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 81 · function

```
value boost::json::value_ref::make_value(storage_ptr sp) const
```

AST · строки 81–109

```
84 Выбор ветви — switch(what_)
86   Ветка default
87   Ветка what::str
88     Возвращает string( arg_.str_, std::move(sp))
92   Ветка what::ini
93     Возвращает make_value( arg_.init_list_, std::move(sp))
97   Ветка what::func
98     Возвращает f_.f(f_.p, std::move(sp))
101   Ветка what::strfunc
102     Возвращает f_.f(f_.p, std::move(sp))
105   Ветка what::cfunc
106     Возвращает cf_.f(cf_.p, std::move(sp))
```

<a id="sym-1680172"></a>

## boost::json::value_ref::make_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 113 · function

```
value boost::json::value_ref::make_value(std::initializer_list<value_ref> init,storage_ptr sp)
```

AST · строки 113–123

```
118 Если (maybe_object(init))
119   Возвращает make_object( init, std::move(sp))
121 Возвращает make_array( init, std::move(sp))
```

<a id="sym-1680173"></a>

## boost::json::value_ref::make_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 127 · function

```
object boost::json::value_ref::make_object(std::initializer_list<value_ref> init,storage_ptr sp)
```

AST · строки 127–139

```
131 Объявляет — object obj(std::move(sp));
132 Вызывает obj.reserve(init.size())
133 Перебор — for(auto const& e : init)
134   Вызывает obj.emplace( e.arg_.init_list_.begin()[0].get_string(), e.arg_.init_list_.begin()[1].make_value( obj.storage()))
138 Возвращает obj
```

<a id="sym-1680174"></a>

## boost::json::value_ref::make_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 143 · function

```
array boost::json::value_ref::make_array(std::initializer_list<value_ref> init,storage_ptr sp)
```

AST · строки 143–155

```
148 Объявляет — array arr(std::move(sp));
149 Вызывает arr.reserve(init.size())
150 Перебор — for(auto const& e : init)
151   Вызывает arr.emplace_back( e.make_value( arr.storage()))
154 Возвращает arr
```

<a id="sym-1680175"></a>

## boost::json::value_ref::write_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 159 · function

```
void boost::json::value_ref::write_array(value * dest,std::initializer_list<value_ref> init,storage_ptr const & sp)
```

AST · строки 159–184

```
165 Операция — struct undo { value* const base; value* pos; ~undo() { if(pos) while(pos > base) (--pos)->~value(); } }
176 Объявляет — undo u{dest, dest};
177 Перебор — for(auto const& e : init)
179   Операция — ::new(u.pos) value( e.make_value(sp))
181   Операция — ++u.pos
183 Записывает в u.pos значение nullptr
```

<a id="sym-1680176"></a>

## boost::json::value_ref::write_array::undo::~undo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_ref.ipp, строка 169 · function

```
boost::json::value_ref::write_array::undo::~undo()
```

AST · строки 169–174

```
171 Если (pos)
172   Цикл с условием — while(pos > base)
173     Вызывает (--pos)->~value()
```

<a id="sym-1680177"></a>

## boost::json::value_stack::stack::~stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 25 · function

```
boost::json::value_stack::stack::~stack()
```

AST · строки 25–34

```
27 Вызывает clear()
28 Если ( begin_ != temp_ && begin_ != nullptr)
30   Вызывает sp_->deallocate( begin_, (end_ - begin_) * sizeof(value))
```

<a id="sym-1680178"></a>

## boost::json::value_stack::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 38 · function

```
boost::json::value_stack::stack::stack(storage_ptr sp,void * temp,std::size_t size)
```

AST · строки 38–60

```
42 Инициализирует — : sp_(std::move(sp)) , temp_(temp)
45 Если (size >= min_size_ * sizeof(value))
48   Записывает в begin_ значение reinterpret_cast< value*>(temp)
50   Записывает в top_ значение begin_
51   Записывает в end_ значение begin_ + size / sizeof(value)
54 Иначе
56   Записывает в begin_ значение nullptr
57   Записывает в top_ значение nullptr
58   Записывает в end_ значение nullptr
```

<a id="sym-1680179"></a>

## boost::json::value_stack::stack::run_dtors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 65 · function

```
void boost::json::value_stack::stack::run_dtors(bool b)
```

Выполняет присваивание run_dtors_ из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в run_dtors_ значение b
```

<a id="sym-1680180"></a>

## boost::json::value_stack::stack::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 73 · function

```
std::size_t boost::json::value_stack::stack::size() const
```

AST · строки 73–76

```
75 Возвращает top_ - begin_
```

<a id="sym-1680181"></a>

## boost::json::value_stack::stack::has_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 81 · function

```
bool boost::json::value_stack::stack::has_chars()
```

Результат определяет оператор != для левого операнда chars_ и правого операнда 0.

AST · строки 81–84

```
83 Возвращает chars_ != 0
```

<a id="sym-1680182"></a>

## boost::json::value_stack::stack::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 93 · function

```
void boost::json::value_stack::stack::clear()
```

AST · строки 93–104

```
95 Если (top_ != begin_)
97   Если (run_dtors_)
98     Цикл — for(auto it = top_; it-- != begin_;)
100       Вызывает it->~value()
101   Записывает в top_ значение begin_
103 Записывает в chars_ значение 0
```

<a id="sym-1680183"></a>

## boost::json::value_stack::stack::maybe_grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 109 · function

```
void boost::json::value_stack::stack::maybe_grow()
```

AST · строки 109–113

```
111 Если (top_ >= end_)
112   Вызывает grow_one()
```

<a id="sym-1680184"></a>

## boost::json::value_stack::stack::grow_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 119 · function

```
void boost::json::value_stack::stack::grow_one()
```

AST · строки 119–147

```
121 Вызывает BOOST_ASSERT(chars_ == 0)
122 Объявляет — std::size_t const capacity = end_ - begin_;
124 Объявляет — std::size_t new_cap = min_size_;
126 Цикл с условием — while(new_cap < capacity + 1)
127   Обновляет new_cap операцией <<= с 1
128 Объявляет — auto const begin = reinterpret_cast<value*>( sp_->allocate( new_cap * sizeof(value)));
132 Объявляет — std::size_t const cur_size = top_ - begin_;
133 Если (begin_)
135   Вызывает std::memcpy( reinterpret_cast<char*>(begin), reinterpret_cast<char*>(begin_), size() * sizeof(value))
139   Если (begin_ != temp_)
140     Вызывает sp_->deallocate(begin_, capacity * sizeof(value))
144 Записывает в top_ значение begin + cur_size
145 Записывает в end_ значение begin + new_cap
146 Записывает в begin_ значение begin
```

<a id="sym-1680185"></a>

## boost::json::value_stack::stack::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 153 · function

```
void boost::json::value_stack::stack::grow(std::size_t nchars)
```

AST · строки 153–193

```
156 Объявляет — std::size_t const needed = size() + 1 + ((chars_ + nchars + sizeof(value) - 1) / sizeof(value));
162 Объявляет — std::size_t const capacity = end_ - begin_;
164 Вызывает BOOST_ASSERT( needed > capacity)
166 Объявляет — std::size_t new_cap = min_size_;
168 Цикл с условием — while(new_cap < needed)
169   Обновляет new_cap операцией <<= с 1
170 Объявляет — auto const begin = reinterpret_cast<value*>( sp_->allocate( new_cap * sizeof(value)));
174 Объявляет — std::size_t const cur_size = top_ - begin_;
175 Если (begin_)
177   Объявляет — std::size_t amount = size() * sizeof(value);
179   Если (chars_ > 0)
180     Обновляет amount операцией += с sizeof(value) + chars_
181   Вызывает std::memcpy( reinterpret_cast<char*>(begin), reinterpret_cast<char*>(begin_), amount)
185   Если (begin_ != temp_)
186     Вызывает sp_->deallocate(begin_, capacity * sizeof(value))
190 Записывает в top_ значение begin + cur_size
191 Записывает в end_ значение begin + new_cap
192 Записывает в begin_ значение begin
```

<a id="sym-1680186"></a>

## boost::json::value_stack::stack::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 200 · function

```
void boost::json::value_stack::stack::append(string_view s)
```

AST · строки 200–228

```
202 Объявляет — std::size_t const bytes_avail = reinterpret_cast< char const*>(end_) - reinterpret_cast< char const*>(top_);
210 Если (sizeof(value) + chars_ + s.size() > bytes_avail)
212   Вызывает grow(s.size())
215 Вызывает std::memcpy( reinterpret_cast<char*>( top_ + 1) + chars_, s.data(), s.size())
219 Обновляет chars_ операцией += с s.size()
223 Вызывает BOOST_ASSERT( reinterpret_cast<char*>( top_ + 1) + chars_ <= reinterpret_cast<char*>( end_))
```

<a id="sym-1680187"></a>

## boost::json::value_stack::stack::release_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 233 · function

```
string_view boost::json::value_stack::stack::release_string()
```

AST · строки 233–246

```
237 Вызывает BOOST_ASSERT( reinterpret_cast<char*>( top_ + 1) + chars_ <= reinterpret_cast<char*>( end_))
242 Объявляет — auto const n = chars_;
243 Записывает в chars_ значение 0
244 Возвращает { reinterpret_cast< char const*>(top_ + 1), n }
```

<a id="sym-1680188"></a>

## boost::json::value_stack::stack::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 253 · function

```
value * boost::json::value_stack::stack::release(std::size_t n)
```

AST · строки 253–259

```
255 Вызывает BOOST_ASSERT(n <= size())
256 Вызывает BOOST_ASSERT(chars_ == 0)
257 Обновляет top_ операцией -= с n
258 Возвращает top_
```

<a id="sym-1680189"></a>

## boost::json::value_stack::stack::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 265 · function

```
value & boost::json::value_stack::stack::push(Args &&...args)
```

AST · строки 265–275

```
267 Вызывает BOOST_ASSERT(chars_ == 0)
268 Если (top_ >= end_)
269   Вызывает grow_one()
270 Объявляет — value& jv = detail::access:: construct_value(top_, std::forward<Args>(args)...);
273 Операция — ++top_
274 Возвращает jv
```

<a id="sym-1680190"></a>

## boost::json::value_stack::stack::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 281 · function

```
void boost::json::value_stack::stack::exchange(Unchecked && u)
```

AST · строки 281–301

```
283 Вызывает BOOST_ASSERT(chars_ == 0)
284 Объявляет — union U { value v; U() {} ~U() {} } jv;
293 Вызывает detail::access:: construct_value( &jv.v, std::move(u))
296 Вызывает std::memcpy( reinterpret_cast< char*>(top_), &jv.v, sizeof(value))
300 Операция — ++top_
```

<a id="sym-1680191"></a>

## boost::json::value_stack::stack::exchange::U::U

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 287 · function

```
boost::json::value_stack::stack::exchange::U::U()
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1680192"></a>

## boost::json::value_stack::stack::exchange::U::~U

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 288 · function

```
boost::json::value_stack::stack::exchange::U::~U()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1680193"></a>

## boost::json::value_stack::~value_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 306 · function

```
boost::json::value_stack::~value_stack()
```

AST · строки 306–311

```
307 Пустое тело функции.
```

<a id="sym-1680194"></a>

## boost::json::value_stack::value_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 314 · function

```
boost::json::value_stack::value_stack(storage_ptr sp,unsigned char * temp_buffer,std::size_t temp_size)
```

AST · строки 314–323

```
318 Инициализирует — : st_( std::move(sp), temp_buffer, temp_size)
322 Пустое тело функции.
```

<a id="sym-1680195"></a>

## boost::json::value_stack::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 327 · function

```
void boost::json::value_stack::reset(storage_ptr sp)
```

AST · строки 327–339

```
329 Вызывает st_.clear()
331 Вызывает sp_.~storage_ptr()
332 Операция — ::new(&sp_) storage_ptr( pilfer(sp))
337 Вызывает st_.run_dtors( ! sp_.is_not_shared_and_deallocate_is_trivial())
```

<a id="sym-1680196"></a>

## boost::json::value_stack::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 343 · function

```
value boost::json::value_stack::release()
```

AST · строки 343–354

```
348 Вызывает BOOST_ASSERT(st_.size() == 1)
351 Записывает в sp_ значение {}
353 Возвращает pilfer(*st_.release(1))
```

<a id="sym-1680197"></a>

## boost::json::value_stack::push_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 360 · function

```
void boost::json::value_stack::push_array(std::size_t n)
```

AST · строки 360–368

```
363 Если (BOOST_JSON_UNLIKELY(n == 0))
364   Вызывает st_.maybe_grow()
365 Объявляет — detail::unchecked_array ua( st_.release(n), n, sp_);
367 Вызывает st_.exchange(std::move(ua))
```

<a id="sym-1680198"></a>

## boost::json::value_stack::push_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 372 · function

```
void boost::json::value_stack::push_object(std::size_t n)
```

AST · строки 372–380

```
375 Если (BOOST_JSON_UNLIKELY(n == 0))
376   Вызывает st_.maybe_grow()
377 Объявляет — detail::unchecked_object uo( st_.release(n * 2), n, sp_);
379 Вызывает st_.exchange(std::move(uo))
```

<a id="sym-1680199"></a>

## boost::json::value_stack::push_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 384 · function

```
void boost::json::value_stack::push_chars(string_view s)
```

Передаёт управление st_.append с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 384–388

```
387 Вызывает st_.append(s)
```

<a id="sym-1680200"></a>

## boost::json::value_stack::push_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 392 · function

```
void boost::json::value_stack::push_key(string_view s)
```

AST · строки 392–402

```
395 Если (! st_.has_chars())
397   Вызывает st_.push(detail::key_t{}, s, sp_)
398   Завершает вызов без значения
400 Объявляет — auto part = st_.release_string();
401 Вызывает st_.push(detail::key_t{}, part, s, sp_)
```

<a id="sym-1680201"></a>

## boost::json::value_stack::push_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 406 · function

```
void boost::json::value_stack::push_string(string_view s)
```

AST · строки 406–432

```
409 Если (! st_.has_chars())
412   Вызывает st_.push(s, sp_)
413   Завершает вызов без значения
420 Объявляет — auto part = st_.release_string();
421 Объявляет — auto& str = st_.push( string_kind, sp_).get_string();
423 Вызывает str.reserve( part.size() + s.size())
425 Вызывает std::memcpy( str.data(), part.data(), part.size())
428 Вызывает std::memcpy( str.data() + part.size(), s.data(), s.size())
431 Вызывает str.grow(part.size() + s.size())
```

<a id="sym-1680202"></a>

## boost::json::value_stack::push_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 436 · function

```
void boost::json::value_stack::push_int64(int64_t i)
```

Передаёт управление st_.push с аргументами i, sp_. Сам вызов записан как отдельная инструкция.

AST · строки 436–440

```
439 Вызывает st_.push(i, sp_)
```

<a id="sym-1680203"></a>

## boost::json::value_stack::push_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 444 · function

```
void boost::json::value_stack::push_uint64(uint64_t u)
```

Передаёт управление st_.push с аргументами u, sp_. Сам вызов записан как отдельная инструкция.

AST · строки 444–448

```
447 Вызывает st_.push(u, sp_)
```

<a id="sym-1680204"></a>

## boost::json::value_stack::push_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 452 · function

```
void boost::json::value_stack::push_double(double d)
```

Передаёт управление st_.push с аргументами d, sp_. Сам вызов записан как отдельная инструкция.

AST · строки 452–456

```
455 Вызывает st_.push(d, sp_)
```

<a id="sym-1680205"></a>

## boost::json::value_stack::push_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 460 · function

```
void boost::json::value_stack::push_bool(bool b)
```

Передаёт управление st_.push с аргументами b, sp_. Сам вызов записан как отдельная инструкция.

AST · строки 460–464

```
463 Вызывает st_.push(b, sp_)
```

<a id="sym-1680206"></a>

## boost::json::value_stack::push_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/value_stack.ipp, строка 468 · function

```
void boost::json::value_stack::push_null()
```

Передаёт управление st_.push с аргументами nullptr, sp_. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает st_.push(nullptr, sp_)
```

<a id="sym-1680207"></a>

## boost::json::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/visit.hpp, строка 19 · function

```
decltype(static_cast<Visitor &&> (v)(std::declval<std::nullptr_t &> ())) boost::json::visit(Visitor && v,value & jv)
```

AST · строки 19–39

```
24 Выбор ветви — switch(jv.kind())
26   Ветка default
27   Ветка kind::string
27     Возвращает static_cast<Visitor&&>(v)( jv.get_string() )
28   Ветка kind::array
28     Возвращает static_cast<Visitor&&>(v)( jv.get_array() )
29   Ветка kind::object
29     Возвращает static_cast<Visitor&&>(v)( jv.get_object() )
30   Ветка kind::bool_
30     Возвращает static_cast<Visitor&&>(v)( jv.get_bool() )
31   Ветка kind::int64
31     Возвращает static_cast<Visitor&&>(v)( jv.get_int64() )
32   Ветка kind::uint64
32     Возвращает static_cast<Visitor&&>(v)( jv.get_uint64() )
33   Ветка kind::double_
33     Возвращает static_cast<Visitor&&>(v)( jv.get_double() )
34   Ветка kind::null
35     Объявляет — auto np = nullptr;
36     Возвращает static_cast<Visitor&&>(v)(np)
```

<a id="sym-1680208"></a>

## boost::json::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/visit.hpp, строка 43 · function

```
decltype(static_cast<Visitor &&> (v)(std::declval<std::nullptr_t const &> ())) boost::json::visit(Visitor && v,value const & jv)
```

AST · строки 43–63

```
48 Выбор ветви — switch(jv.kind())
50   Ветка default
51   Ветка kind::string
51     Возвращает static_cast<Visitor&&>(v)( jv.get_string() )
52   Ветка kind::array
52     Возвращает static_cast<Visitor&&>(v)( jv.get_array() )
53   Ветка kind::object
53     Возвращает static_cast<Visitor&&>(v)( jv.get_object() )
54   Ветка kind::bool_
54     Возвращает static_cast<Visitor&&>(v)( jv.get_bool() )
55   Ветка kind::int64
55     Возвращает static_cast<Visitor&&>(v)( jv.get_int64() )
56   Ветка kind::uint64
56     Возвращает static_cast<Visitor&&>(v)( jv.get_uint64() )
57   Ветка kind::double_
57     Возвращает static_cast<Visitor&&>(v)( jv.get_double() )
58   Ветка kind::null
59     Объявляет — auto const np = nullptr;
60     Возвращает static_cast<Visitor&&>(v)(np)
```

<a id="sym-1680209"></a>

## boost::json::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/impl/visit.hpp, строка 68 · function

```
decltype(static_cast<Visitor &&> (v)(std::declval<std::nullptr_t &&> ())) boost::json::visit(Visitor && v,value && jv)
```

AST · строки 68–85

```
73 Выбор ветви — switch(jv.kind())
75   Ветка default
76   Ветка kind::string
76     Возвращает static_cast<Visitor&&>(v)( std::move( jv.get_string() ) )
77   Ветка kind::array
77     Возвращает static_cast<Visitor&&>(v)( std::move( jv.get_array() ) )
78   Ветка kind::object
78     Возвращает static_cast<Visitor&&>(v)( std::move( jv.get_object() ) )
79   Ветка kind::bool_
79     Возвращает static_cast<Visitor&&>(v)( std::move( jv.get_bool() ) )
80   Ветка kind::int64
80     Возвращает static_cast<Visitor&&>(v)( std::move( jv.get_int64() ) )
81   Ветка kind::uint64
81     Возвращает static_cast<Visitor&&>(v)( std::move( jv.get_uint64() ) )
82   Ветка kind::double_
82     Возвращает static_cast<Visitor&&>(v)( std::move( jv.get_double() ) )
83   Ветка kind::null
83     Возвращает static_cast<Visitor&&>(v)( std::nullptr_t() )
```

<a id="sym-1680210"></a>

## boost::json::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/kind.hpp, строка 64 · prototype

```
BOOST_JSON_DECL string_view boost::json::to_string(kind k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680211"></a>

## boost::json::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/kind.hpp, строка 79 · prototype

```
BOOST_JSON_DECL std::ostream & boost::json::operator <<(std::ostream & os,kind k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680212"></a>

## boost::json::BOOST_JSON_INLINE_VARIABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/kind.hpp, строка 130 · prototype

```
boost::json::BOOST_JSON_INLINE_VARIABLE(array_kind,array_kind_t)
```

[Одноимённые определения макроса](macros.md#macro-100)

Комментарий исходника

```
A constant used to select a @ref value constructor overload.

The library provides this constant to allow efficient
construction of a @ref value containing an empty @ref array.

@par Example
@code
storage_ptr sp;
value jv( array_kind, sp ); // sp is an optional parameter
@endcode

@see @ref array_kind_t
```

<a id="sym-1680213"></a>

## boost::json::BOOST_JSON_INLINE_VARIABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/kind.hpp, строка 145 · prototype

```
boost::json::BOOST_JSON_INLINE_VARIABLE(object_kind,object_kind_t)
```

[Одноимённые определения макроса](macros.md#macro-100)

Комментарий исходника

```
A constant used to select a @ref value constructor overload.

The library provides this constant to allow efficient
construction of a @ref value containing an empty @ref object.

@par Example
@code
storage_ptr sp;
value jv( object_kind, sp ); // sp is an optional parameter
@endcode

@see @ref object_kind_t
```

<a id="sym-1680214"></a>

## boost::json::BOOST_JSON_INLINE_VARIABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/kind.hpp, строка 160 · prototype

```
boost::json::BOOST_JSON_INLINE_VARIABLE(string_kind,string_kind_t)
```

[Одноимённые определения макроса](macros.md#macro-100)

Комментарий исходника

```
A constant used to select a @ref value constructor overload.

The library provides this constant to allow efficient
construction of a @ref value containing an empty @ref string.

@par Example
@code
storage_ptr sp;
value jv( string_kind, sp ); // sp is an optional parameter
@endcode

@see @ref string_kind_t
```

<a id="sym-1680215"></a>

## boost::json::monotonic_resource::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 107 · prototype

```
std::size_t boost::json::monotonic_resource::max_size()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679789)

<a id="sym-1680216"></a>

## boost::json::monotonic_resource::round_pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 108 · prototype

```
std::size_t boost::json::monotonic_resource::round_pow2(std::size_t n)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679790)

<a id="sym-1680217"></a>

## boost::json::monotonic_resource::next_pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 110 · prototype

```
std::size_t boost::json::monotonic_resource::next_pow2(std::size_t n)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679791)

<a id="sym-1680218"></a>

## boost::json::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 115 · prototype

```
boost::json::monotonic_resource::monotonic_resource(monotonic_resource const &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1680219"></a>

## boost::json::monotonic_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 119 · prototype

```
monotonic_resource & boost::json::monotonic_resource::operator =(monotonic_resource const &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1680220"></a>

## boost::json::monotonic_resource::~monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 137 · prototype

```
boost::json::monotonic_resource::~monotonic_resource()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679792)

Комментарий исходника

```
Destructor

Deallocates all the memory owned by this resource.

@par Effects
@code
this->release();
@endcode

@par Complexity
Linear in the number of deallocations performed.

@par Exception Safety
No-throw guarantee.
```

<a id="sym-1680221"></a>

## boost::json::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 165 · prototype

```
boost::json::monotonic_resource::monotonic_resource(std::size_t initial_size=1024,storage_ptr upstream={})
```

[Разбор связанной реализации](symbols-1680.md#sym-1679793)

<a id="sym-1680222"></a>

## boost::json::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 200 · prototype

```
boost::json::monotonic_resource::monotonic_resource(unsigned char * buffer,std::size_t size,storage_ptr upstream={})
```

[Разбор связанной реализации](symbols-1680.md#sym-1679794)

Комментарий исходника

```
@{
```

<a id="sym-1680223"></a>

## boost::json::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 206 · function

```
boost::json::monotonic_resource::monotonic_resource(std::byte * buffer,std::size_t size,storage_ptr upstream)
```

AST · строки 206–214

```
210 Инициализирует — : monotonic_resource(reinterpret_cast< unsigned char*>(buffer), size, std::move(upstream))
213 Пустое тело функции.
```

<a id="sym-1680224"></a>

## boost::json::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 248 · function

```
boost::json::monotonic_resource::monotonic_resource(unsigned char (& buffer)[N],storage_ptr upstream={})
```

AST · строки 248–254

```
251 Инициализирует — : monotonic_resource(&buffer[0], N, std::move(upstream))
253 Пустое тело функции.
```

<a id="sym-1680225"></a>

## boost::json::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 259 · function

```
boost::json::monotonic_resource::monotonic_resource(std::byte (& buffer)[N],storage_ptr upstream={})
```

AST · строки 259–265

```
262 Инициализирует — : monotonic_resource(&buffer[0], N, std::move(upstream))
264 Пустое тело функции.
```

<a id="sym-1680226"></a>

## boost::json::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 272 · function

```
boost::json::monotonic_resource::monotonic_resource(unsigned char (& buffer)[N],std::size_t n,storage_ptr upstream={})
```

AST · строки 272–283

```
276 Инициализирует — : monotonic_resource(&buffer[0], n, std::move(upstream))
282 Вызывает BOOST_ASSERT(n <= N)
```

<a id="sym-1680227"></a>

## boost::json::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 288 · function

```
boost::json::monotonic_resource::monotonic_resource(std::byte (& buffer)[N],std::size_t n,storage_ptr upstream={})
```

AST · строки 288–299

```
292 Инициализирует — : monotonic_resource(&buffer[0], n, std::move(upstream))
298 Вызывает BOOST_ASSERT(n <= N)
```

<a id="sym-1680228"></a>

## boost::json::monotonic_resource::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 319 · prototype

```
void boost::json::monotonic_resource::release()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679795)

<a id="sym-1680229"></a>

## boost::json::monotonic_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 324 · prototype

```
void * boost::json::monotonic_resource::do_allocate(std::size_t n,std::size_t align)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679796)

<a id="sym-1680230"></a>

## boost::json::monotonic_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 329 · prototype

```
void boost::json::monotonic_resource::do_deallocate(void * p,std::size_t n,std::size_t align)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679797)

<a id="sym-1680231"></a>

## boost::json::monotonic_resource::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/monotonic_resource.hpp, строка 335 · prototype

```
bool boost::json::monotonic_resource::do_is_equal(memory_resource const & mr) const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679798)

<a id="sym-1680232"></a>

## boost::json::get_null_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/null_resource.hpp, строка 32 · prototype

```
BOOST_JSON_DECL boost::container::pmr::memory_resource * boost::json::get_null_resource()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679805)

<a id="sym-1680233"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 95 · prototype

```
BOOST_JSON_DECL boost::json::object::object(detail::unchecked_object && uo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680234"></a>

## boost::json::object::~object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 161 · prototype

```
BOOST_JSON_DECL boost::json::object::~object()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680235"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 178 · function

```
boost::json::object::object()
```

AST · строки 178–181

```
179 Инициализирует — : t_(&empty_)
180 Пустое тело функции.
```

<a id="sym-1680236"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 199 · function

```
boost::json::object::object(storage_ptr sp)
```

AST · строки 199–203

```
200 Инициализирует — : sp_(std::move(sp)) , t_(&empty_)
202 Пустое тело функции.
```

<a id="sym-1680237"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 227 · prototype

```
BOOST_JSON_DECL boost::json::object::object(std::size_t min_capacity,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680238"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 281 · function

```
boost::json::object::object(InputIt first,InputIt last,std::size_t min_capacity=0,storage_ptr sp={})
```

AST с фрагментами · строки 281–294

```
286 Инициализирует — : sp_(std::move(sp)) , t_(&empty_)
289 Вложенное определение — construct(
293 Фрагмент с неоднозначным синтаксисом — )
293 Операция — ;
```

<a id="sym-1680239"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 316 · prototype

```
BOOST_JSON_DECL boost::json::object::object(object && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680240"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 350 · prototype

```
BOOST_JSON_DECL boost::json::object::object(object && other,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680241"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 376 · function

```
boost::json::object::object(pilfered<object> other)
```

AST · строки 376–381

```
377 Инициализирует — : sp_(std::move(other.get().sp_)) , t_(detail::exchange( other.get().t_, &empty_))
380 Пустое тело функции.
```

<a id="sym-1680242"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 397 · function

```
boost::json::object::object(object const & other)
```

AST · строки 397–401

```
399 Инициализирует — : object(other, other.sp_)
400 Пустое тело функции.
```

<a id="sym-1680243"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 422 · prototype

```
BOOST_JSON_DECL boost::json::object::object(object const & other,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680244"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 449 · function

```
boost::json::object::object(std::initializer_list<std::pair<string_view,value_ref>> init,storage_ptr sp={})
```

AST · строки 449–455

```
453 Инициализирует — : object(init, 0, std::move(sp))
454 Пустое тело функции.
```

<a id="sym-1680245"></a>

## boost::json::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 489 · prototype

```
BOOST_JSON_DECL boost::json::object::object(std::initializer_list<std::pair<string_view,value_ref>> init,std::size_t min_capacity,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680246"></a>

## boost::json::object::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 517 · prototype

```
BOOST_JSON_DECL object & boost::json::object::operator =(object const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680247"></a>

## boost::json::object::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 547 · prototype

```
BOOST_JSON_DECL object & boost::json::object::operator =(object && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680248"></a>

## boost::json::object::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 567 · prototype

```
BOOST_JSON_DECL object & boost::json::object::operator =(std::initializer_list<std::pair<string_view,value_ref>> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680249"></a>

## boost::json::object::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 584 · function

```
storage_ptr const & boost::json::object::storage() const
```

AST · строки 584–587

```
586 Возвращает sp_
```

<a id="sym-1680250"></a>

## boost::json::object::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 601 · function

```
allocator_type boost::json::object::get_allocator() const
```

Возвращает результат sp_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает sp_.get()
```

<a id="sym-1680251"></a>

## boost::json::object::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 624 · prototype

```
iterator boost::json::object::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680252"></a>

## boost::json::object::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 638 · prototype

```
const_iterator boost::json::object::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680253"></a>

## boost::json::object::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 652 · prototype

```
const_iterator boost::json::object::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680254"></a>

## boost::json::object::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 667 · prototype

```
iterator boost::json::object::end()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 663](symbols-1680.md#sym-1679887) · [строка 677](symbols-1680.md#sym-1679888)

<a id="sym-1680255"></a>

## boost::json::object::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 682 · prototype

```
const_iterator boost::json::object::end() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 663](symbols-1680.md#sym-1679887) · [строка 677](symbols-1680.md#sym-1679888)

<a id="sym-1680256"></a>

## boost::json::object::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 697 · prototype

```
const_iterator boost::json::object::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680257"></a>

## boost::json::object::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 713 · prototype

```
reverse_iterator boost::json::object::rbegin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680258"></a>

## boost::json::object::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 729 · prototype

```
const_reverse_iterator boost::json::object::rbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680259"></a>

## boost::json::object::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 745 · prototype

```
const_reverse_iterator boost::json::object::crbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680260"></a>

## boost::json::object::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 762 · prototype

```
reverse_iterator boost::json::object::rend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680261"></a>

## boost::json::object::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 779 · prototype

```
const_reverse_iterator boost::json::object::rend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680262"></a>

## boost::json::object::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 796 · prototype

```
const_reverse_iterator boost::json::object::crend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680263"></a>

## boost::json::object::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 817 · prototype

```
bool boost::json::object::empty() const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679835)

<a id="sym-1680264"></a>

## boost::json::object::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 831 · prototype

```
std::size_t boost::json::object::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680265"></a>

## boost::json::object::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 849 · prototype

```
std::size_t boost::json::object::max_size()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679837)

<a id="sym-1680266"></a>

## boost::json::object::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 864 · prototype

```
std::size_t boost::json::object::capacity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680267"></a>

## boost::json::object::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 895 · prototype

```
void boost::json::object::reserve(std::size_t new_capacity)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679839)

<a id="sym-1680268"></a>

## boost::json::object::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 919 · prototype

```
BOOST_JSON_DECL void boost::json::object::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680269"></a>

## boost::json::object::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 962 · prototype

```
std::pair<iterator,bool> boost::json::object::insert(P && p)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679842)

<a id="sym-1680270"></a>

## boost::json::object::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1011 · function

```
void boost::json::object::insert(InputIt first,InputIt last)
```

AST с фрагментами · строки 1011–1016

```
1013 Вложенное определение — insert(first, last, typename
1015 Фрагмент с неоднозначным синтаксисом — )
1015 Операция — ;
```

<a id="sym-1680271"></a>

## boost::json::object::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1041 · prototype

```
BOOST_JSON_DECL void boost::json::object::insert(std::initializer_list<std::pair<string_view,value_ref>> init)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 438](symbols-1680.md#sym-1679845) · [строка 462](symbols-1680.md#sym-1679846) · [строка 382](symbols-1680.md#sym-1679867)

<a id="sym-1680272"></a>

## boost::json::object::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1077 · prototype

```
std::pair<iterator,bool> boost::json::object::insert_or_assign(string_view key,M && m)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679843)

<a id="sym-1680273"></a>

## boost::json::object::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1112 · prototype

```
std::pair<iterator,bool> boost::json::object::emplace(string_view key,Arg && arg)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679844)

<a id="sym-1680274"></a>

## boost::json::object::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1140 · prototype

```
BOOST_JSON_DECL iterator boost::json::object::erase(const_iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680275"></a>

## boost::json::object::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1162 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::object::erase(string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680276"></a>

## boost::json::object::stable_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1188 · prototype

```
BOOST_JSON_DECL iterator boost::json::object::stable_erase(const_iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680277"></a>

## boost::json::object::stable_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1209 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::object::stable_erase(string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680278"></a>

## boost::json::object::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1239 · prototype

```
BOOST_JSON_DECL void boost::json::object::swap(object & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680279"></a>

## boost::json::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1278 · function

```
void boost::json::swap(object & lhs,object & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1278–1281

```
1280 Вызывает lhs.swap(rhs)
```

<a id="sym-1680280"></a>

## boost::json::object::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1306 · prototype

```
BOOST_JSON_DECL system::result<value &> boost::json::object::try_at(string_view key)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 460](symbols-1680.md#sym-1679873)

<a id="sym-1680281"></a>

## boost::json::object::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1310 · prototype

```
BOOST_JSON_DECL system::result<value const &> boost::json::object::try_at(string_view key) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 460](symbols-1680.md#sym-1679873)

<a id="sym-1680282"></a>

## boost::json::object::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1336 · prototype

```
value & boost::json::object::at(string_view key,source_location const & loc=BOOST_CURRENT_LOCATION)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679840)

<a id="sym-1680283"></a>

## boost::json::object::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1342 · prototype

```
value && boost::json::object::at(string_view key,source_location const & loc=BOOST_CURRENT_LOCATION)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679841)

<a id="sym-1680284"></a>

## boost::json::object::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1348 · prototype

```
BOOST_JSON_DECL value const & boost::json::object::at(string_view key,source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680285"></a>

## boost::json::object::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1377 · prototype

```
BOOST_JSON_DECL value & boost::json::object::operator [](string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680286"></a>

## boost::json::object::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1395 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::object::count(string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680287"></a>

## boost::json::object::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1413 · prototype

```
BOOST_JSON_DECL iterator boost::json::object::find(string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680288"></a>

## boost::json::object::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1431 · prototype

```
BOOST_JSON_DECL const_iterator boost::json::object::find(string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680289"></a>

## boost::json::object::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1455 · prototype

```
BOOST_JSON_DECL bool boost::json::object::contains(string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680290"></a>

## boost::json::object::if_contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1481 · prototype

```
BOOST_JSON_DECL value const * boost::json::object::if_contains(string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680291"></a>

## boost::json::object::if_contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1507 · prototype

```
BOOST_JSON_DECL value * boost::json::object::if_contains(string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680292"></a>

## boost::json::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1524 · function

```
bool boost::json::operator ==(object const & lhs,object const & rhs)
```

Возвращает результат lhs.equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1524–1529

```
1528 Возвращает lhs.equal(rhs)
```

<a id="sym-1680293"></a>

## boost::json::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1546 · function

```
bool boost::json::operator !=(object const & lhs,object const & rhs)
```

AST · строки 1546–1551

```
1550 Возвращает ! (lhs == rhs)
```

<a id="sym-1680294"></a>

## boost::json::object::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1589 · prototype

```
void boost::json::object::construct(InputIt first,InputIt last,std::size_t min_capacity,std::input_iterator_tag)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679845)

<a id="sym-1680295"></a>

## boost::json::object::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1597 · prototype

```
void boost::json::object::construct(InputIt first,InputIt last,std::size_t min_capacity,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679846)

<a id="sym-1680296"></a>

## boost::json::object::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1605 · prototype

```
void boost::json::object::insert(InputIt first,InputIt last,std::input_iterator_tag)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679847)

<a id="sym-1680297"></a>

## boost::json::object::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1612 · prototype

```
void boost::json::object::insert(InputIt first,InputIt last,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679848)

<a id="sym-1680298"></a>

## boost::json::object::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1619 · prototype

```
std::pair<iterator,bool> boost::json::object::emplace_impl(string_view key,Args &&...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 388](symbols-1680.md#sym-1679842) · [строка 416](symbols-1680.md#sym-1679844)

<a id="sym-1680299"></a>

## boost::json::object::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1623 · prototype

```
BOOST_JSON_DECL key_value_pair * boost::json::object::insert_impl(pilfered<key_value_pair> p,std::size_t hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680300"></a>

## boost::json::object::reserve_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1629 · prototype

```
BOOST_JSON_DECL table * boost::json::object::reserve_impl(std::size_t new_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680301"></a>

## boost::json::object::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1633 · prototype

```
BOOST_JSON_DECL bool boost::json::object::equal(object const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680302"></a>

## boost::json::object::growth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1637 · prototype

```
std::size_t boost::json::object::growth(std::size_t new_size) const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679895)

<a id="sym-1680303"></a>

## boost::json::object::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1642 · prototype

```
void boost::json::object::remove(index_t & head,key_value_pair & p)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679896)

<a id="sym-1680304"></a>

## boost::json::object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1648 · prototype

```
void boost::json::object::destroy()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679897)

<a id="sym-1680305"></a>

## boost::json::object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1652 · prototype

```
void boost::json::object::destroy(key_value_pair * first,key_value_pair * last)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679898)

<a id="sym-1680306"></a>

## boost::json::object::do_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1658 · prototype

```
auto boost::json::object::do_erase(const_iterator pos,FS small_reloc,FB big_reloc)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679899)

<a id="sym-1680307"></a>

## boost::json::object::reindex_relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1666 · prototype

```
void boost::json::object::reindex_relocate(key_value_pair * src,key_value_pair * dst)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679900)

<a id="sym-1680308"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/object.hpp, строка 1697 · prototype

```
BOOST_JSON_DECL std::size_t std::hash::operator ()(::boost::json::object const & jo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680309"></a>

## boost::json::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse.hpp, строка 63 · prototype

```
BOOST_JSON_DECL value boost::json::parse(string_view s,system::error_code & ec,storage_ptr sp={},parse_options const & opt={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680310"></a>

## boost::json::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse.hpp, строка 71 · prototype

```
BOOST_JSON_DECL value boost::json::parse(string_view s,std::error_code & ec,storage_ptr sp={},parse_options const & opt={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680311"></a>

## boost::json::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse.hpp, строка 114 · prototype

```
BOOST_JSON_DECL value boost::json::parse(string_view s,storage_ptr sp={},parse_options const & opt={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680312"></a>

## boost::json::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse.hpp, строка 157 · prototype

```
BOOST_JSON_DECL value boost::json::parse(std::istream & is,system::error_code & ec,storage_ptr sp={},parse_options const & opt={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680313"></a>

## boost::json::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse.hpp, строка 165 · prototype

```
BOOST_JSON_DECL value boost::json::parse(std::istream & is,std::error_code & ec,storage_ptr sp={},parse_options const & opt={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680314"></a>

## boost::json::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse.hpp, строка 206 · prototype

```
BOOST_JSON_DECL value boost::json::parse(std::istream & is,storage_ptr sp={},parse_options const & opt={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680315"></a>

## boost::json::parse_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse_into.hpp, строка 75 · prototype

```
void boost::json::parse_into(V & v,string_view sv,system::error_code & ec,parse_options const & opt={} )
```

[Разбор связанной реализации](symbols-1680.md#sym-1679908)

<a id="sym-1680316"></a>

## boost::json::parse_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse_into.hpp, строка 83 · prototype

```
void boost::json::parse_into(V & v,string_view sv,std::error_code & ec,parse_options const & opt={} )
```

[Разбор связанной реализации](symbols-1680.md#sym-1679909)

<a id="sym-1680317"></a>

## boost::json::parse_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse_into.hpp, строка 121 · prototype

```
void boost::json::parse_into(V & v,string_view sv,parse_options const & opt={} )
```

[Разбор связанной реализации](symbols-1680.md#sym-1679910)

<a id="sym-1680318"></a>

## boost::json::parse_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse_into.hpp, строка 160 · prototype

```
void boost::json::parse_into(V & v,std::istream & is,system::error_code & ec,parse_options const & opt={} )
```

[Разбор связанной реализации](symbols-1680.md#sym-1679911)

<a id="sym-1680319"></a>

## boost::json::parse_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse_into.hpp, строка 168 · prototype

```
void boost::json::parse_into(V & v,std::istream & is,std::error_code & ec,parse_options const & opt={} )
```

[Разбор связанной реализации](symbols-1680.md#sym-1679912)

<a id="sym-1680320"></a>

## boost::json::parse_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parse_into.hpp, строка 208 · prototype

```
void boost::json::parse_into(V & v,std::istream & is,parse_options const & opt={} )
```

[Разбор связанной реализации](symbols-1680.md#sym-1679913)

<a id="sym-1680321"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 119 · prototype

```
boost::json::parser::parser(parser const &)
```

Явное объявление · строки 119–119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1680322"></a>

## boost::json::parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 123 · prototype

```
parser & boost::json::parser::operator =(parser const &)
```

Явное объявление · строки 123–123

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1680323"></a>

## boost::json::parser::~parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 137 · prototype

```
boost::json::parser::~parser()
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1680324"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 171 · prototype

```
BOOST_JSON_DECL boost::json::parser::parser(storage_ptr sp,parse_options const & opt,unsigned char * buffer,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680325"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 193 · function

```
boost::json::parser::parser()
```

AST · строки 193–196

```
194 Инициализирует — : parser({}, {})
195 Пустое тело функции.
```

<a id="sym-1680326"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 220 · prototype

```
BOOST_JSON_DECL boost::json::parser::parser(storage_ptr sp,parse_options const & opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680327"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 243 · function

```
boost::json::parser::parser(storage_ptr sp)
```

AST · строки 243–246

```
244 Инициализирует — : parser(std::move(sp), {})
245 Пустое тело функции.
```

<a id="sym-1680328"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 276 · function

```
boost::json::parser::parser(storage_ptr sp,parse_options const & opt,unsigned char (& buffer)[N])
```

AST · строки 276–283

```
280 Инициализирует — : parser(std::move(sp), opt, &buffer[0], N)
282 Пустое тело функции.
```

<a id="sym-1680329"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 317 · function

```
boost::json::parser::parser(storage_ptr sp,parse_options const & opt,std::byte * buffer,std::size_t size)
```

AST · строки 317–325

```
322 Инициализирует — : parser(sp, opt, reinterpret_cast< unsigned char*>(buffer), size)
324 Пустое тело функции.
```

<a id="sym-1680330"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 355 · function

```
boost::json::parser::parser(storage_ptr sp,parse_options const & opt,std::byte (& buffer)[N])
```

AST · строки 355–362

```
359 Инициализирует — : parser(std::move(sp), opt, &buffer[0], N)
361 Пустое тело функции.
```

<a id="sym-1680331"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 368 · function

```
boost::json::parser::parser(storage_ptr sp,parse_options const & opt,unsigned char (& buffer)[N],std::size_t n)
```

AST · строки 368–380

```
373 Инициализирует — : parser(std::move(sp), opt, &buffer[0], n)
379 Вызывает BOOST_ASSERT(n <= N)
```

<a id="sym-1680332"></a>

## boost::json::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 385 · function

```
boost::json::parser::parser(storage_ptr sp,parse_options const & opt,std::byte (& buffer)[N],std::size_t n)
```

AST · строки 385–396

```
389 Инициализирует — : parser(std::move(sp), opt, &buffer[0], n)
395 Вызывает BOOST_ASSERT(n <= N)
```

<a id="sym-1680333"></a>

## boost::json::parser::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 419 · prototype

```
BOOST_JSON_DECL void boost::json::parser::reset(storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1680.md#sym-1679914) · [строка 48](symbols-1680.md#sym-1679915)

<a id="sym-1680334"></a>

## boost::json::parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 463 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::parser::write_some(char const * data,std::size_t size,system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680335"></a>

## boost::json::parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 470 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::parser::write_some(char const * data,std::size_t size,std::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680336"></a>

## boost::json::parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 517 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::parser::write_some(char const * data,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680337"></a>

## boost::json::parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 558 · function

```
std::size_t boost::json::parser::write_some(string_view s,system::error_code & ec)
```

AST · строки 558–564

```
562 Возвращает write_some( s.data(), s.size(), ec)
```

<a id="sym-1680338"></a>

## boost::json::parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 567 · function

```
std::size_t boost::json::parser::write_some(string_view s,std::error_code & ec)
```

AST · строки 567–573

```
571 Возвращает write_some( s.data(), s.size(), ec)
```

<a id="sym-1680339"></a>

## boost::json::parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 612 · function

```
std::size_t boost::json::parser::write_some(string_view s)
```

AST · строки 612–617

```
615 Возвращает write_some( s.data(), s.size())
```

<a id="sym-1680340"></a>

## boost::json::parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 658 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::parser::write(char const * data,std::size_t size,system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680341"></a>

## boost::json::parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 665 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::parser::write(char const * data,std::size_t size,std::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680342"></a>

## boost::json::parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 709 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::parser::write(char const * data,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680343"></a>

## boost::json::parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 747 · function

```
std::size_t boost::json::parser::write(string_view s,system::error_code & ec)
```

AST · строки 747–753

```
751 Возвращает write( s.data(), s.size(), ec)
```

<a id="sym-1680344"></a>

## boost::json::parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 756 · function

```
std::size_t boost::json::parser::write(string_view s,std::error_code & ec)
```

AST · строки 756–762

```
760 Возвращает write( s.data(), s.size(), ec)
```

<a id="sym-1680345"></a>

## boost::json::parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 798 · function

```
std::size_t boost::json::parser::write(string_view s)
```

AST · строки 798–803

```
801 Возвращает write( s.data(), s.size())
```

<a id="sym-1680346"></a>

## boost::json::parser::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/parser.hpp, строка 823 · prototype

```
BOOST_JSON_DECL value boost::json::parser::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680347"></a>

## boost::json::pilfered::pilfered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/pilfer.hpp, строка 67 · function

```
boost::json::pilfered::pilfered(T && t)
```

AST · строки 67–70

```
68 Инициализирует — : t_(t)
69 Пустое тело функции.
```

<a id="sym-1680348"></a>

## boost::json::pilfered::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/pilfer.hpp, строка 77 · function

```
T & boost::json::pilfered::get() const
```

AST · строки 77–80

```
79 Возвращает t_
```

<a id="sym-1680349"></a>

## boost::json::pilfered::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/pilfer.hpp, строка 87 · function

```
T * boost::json::pilfered::operator ->() const
```

AST · строки 87–94

```
90 Возвращает reinterpret_cast<T*>( const_cast<char *>( &reinterpret_cast< const volatile char &>(t_)))
```

<a id="sym-1680350"></a>

## boost::json::pilfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/pilfer.hpp, строка 174 · function

```
auto boost::json::pilfer(T && t)
```

AST с фрагментами · строки 174–199

```
188 Операция — using U = typename std::remove_reference<T>::type;
190 Операция — static_assert( is_pilfer_constructible<U>::value, "");
192 Возвращает typename std::conditional< std::is_nothrow_constructible< U, pilfered<U> >::value && ! std::is_nothrow_constructible< U, detail_pilfer::not_pilfered<U> >::value, pilfered<U>, U&& >::type(std::move(t))
```

<a id="sym-1680351"></a>

## boost::json::result_from_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/result_for.hpp, строка 137 · function

```
result_for<T,value>::type boost::json::result_from_errno(int e,boost::source_location const * loc)
```

AST · строки 137–141

```
139 Объявляет — system::error_code ec(e, system::generic_category(), loc);
140 Возвращает {system::in_place_error, ec}
```

<a id="sym-1680352"></a>

## boost::json::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serialize.hpp, строка 44 · prototype

```
BOOST_JSON_DECL std::string boost::json::serialize(value const & t,serialize_options const & opts={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680353"></a>

## boost::json::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serialize.hpp, строка 48 · prototype

```
BOOST_JSON_DECL std::string boost::json::serialize(array const & t,serialize_options const & opts={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680354"></a>

## boost::json::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serialize.hpp, строка 52 · prototype

```
BOOST_JSON_DECL std::string boost::json::serialize(object const & t,serialize_options const & opts={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680355"></a>

## boost::json::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serialize.hpp, строка 56 · prototype

```
BOOST_JSON_DECL std::string boost::json::serialize(string const & t,serialize_options const & opts={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680356"></a>

## boost::json::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serialize.hpp, строка 60 · prototype

```
std::string boost::json::serialize(T const & t,serialize_options const & opts={})
```

[Разбор связанной реализации](symbols-1680.md#sym-1679961)

<a id="sym-1680357"></a>

## boost::json::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serialize.hpp, строка 64 · prototype

```
BOOST_JSON_DECL std::string boost::json::serialize(string_view t,serialize_options const & opts={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680358"></a>

## boost::json::serializer::serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 69 · prototype

```
boost::json::serializer::serializer(serializer &&)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1680359"></a>

## boost::json::serializer::~serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 83 · prototype

```
BOOST_JSON_DECL boost::json::serializer::~serializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680360"></a>

## boost::json::serializer::serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 103 · prototype

```
BOOST_JSON_DECL boost::json::serializer::serializer(serialize_options const & opts={} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1680361"></a>

## boost::json::serializer::serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 133 · prototype

```
BOOST_JSON_DECL boost::json::serializer::serializer(storage_ptr sp,unsigned char * buf=nullptr,std::size_t buf_size=0,serialize_options const & opts={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680362"></a>

## boost::json::serializer::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 152 · function

```
bool boost::json::serializer::done() const
```

AST · строки 152–155

```
154 Возвращает done_
```

<a id="sym-1680363"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 172 · prototype

```
BOOST_JSON_DECL void boost::json::serializer::reset(value const * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 541](symbols-1681.md#sym-1680028)

<a id="sym-1680364"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 176 · prototype

```
BOOST_JSON_DECL void boost::json::serializer::reset(array const * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 541](symbols-1681.md#sym-1680028)

<a id="sym-1680365"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 180 · prototype

```
BOOST_JSON_DECL void boost::json::serializer::reset(object const * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 541](symbols-1681.md#sym-1680028)

<a id="sym-1680366"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 184 · prototype

```
BOOST_JSON_DECL void boost::json::serializer::reset(string const * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 541](symbols-1681.md#sym-1680028)

<a id="sym-1680367"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 188 · prototype

```
void boost::json::serializer::reset(T const * p)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679997)

<a id="sym-1680368"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 206 · prototype

```
BOOST_JSON_DECL void boost::json::serializer::reset(string_view sv)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 541](symbols-1681.md#sym-1680028)

<a id="sym-1680369"></a>

## boost::json::serializer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 217 · prototype

```
BOOST_JSON_DECL void boost::json::serializer::reset(std::nullptr_t)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 541](symbols-1681.md#sym-1680028)

<a id="sym-1680370"></a>

## boost::json::serializer::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 258 · prototype

```
BOOST_JSON_DECL string_view boost::json::serializer::read(char * dest,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680371"></a>

## boost::json::serializer::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 290 · function

```
string_view boost::json::serializer::read(char (& dest)[N])
```

Возвращает результат read с аргументами dest, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает read(dest, N)
```

<a id="sym-1680372"></a>

## boost::json::serializer::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/serializer.hpp, строка 299 · function

```
string_view boost::json::serializer::read(char (& dest)[N],std::size_t n)
```

AST · строки 299–306

```
304 Вызывает BOOST_ASSERT(n <= N)
305 Возвращает read(dest, n)
```

<a id="sym-1680373"></a>

## boost::json::static_resource::static_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 79 · prototype

```
boost::json::static_resource::static_resource(static_resource const &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1680374"></a>

## boost::json::static_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 83 · prototype

```
static_resource & boost::json::static_resource::operator =(static_resource const &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1680375"></a>

## boost::json::static_resource::static_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 108 · prototype

```
boost::json::static_resource::static_resource(unsigned char * buffer,std::size_t size)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680029)

Комментарий исходника

```
@{
```

<a id="sym-1680376"></a>

## boost::json::static_resource::static_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 113 · function

```
boost::json::static_resource::static_resource(std::byte * buffer,std::size_t size)
```

AST · строки 113–119

```
116 Инициализирует — : static_resource(reinterpret_cast< unsigned char*>(buffer), size)
118 Пустое тело функции.
```

<a id="sym-1680377"></a>

## boost::json::static_resource::static_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 144 · function

```
boost::json::static_resource::static_resource(unsigned char (& buffer)[N])
```

AST · строки 144–148

```
146 Инициализирует — : static_resource(&buffer[0], N)
147 Пустое тело функции.
```

<a id="sym-1680378"></a>

## boost::json::static_resource::static_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 153 · function

```
boost::json::static_resource::static_resource(std::byte (& buffer)[N])
```

AST · строки 153–157

```
155 Инициализирует — : static_resource(&buffer[0], N)
156 Пустое тело функции.
```

<a id="sym-1680379"></a>

## boost::json::static_resource::static_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 164 · function

```
boost::json::static_resource::static_resource(unsigned char (& buffer)[N],std::size_t n)
```

AST · строки 164–172

```
166 Инициализирует — : static_resource(&buffer[0], n)
171 Вызывает BOOST_ASSERT(n <= N)
```

<a id="sym-1680380"></a>

## boost::json::static_resource::static_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 177 · function

```
boost::json::static_resource::static_resource(std::byte (& buffer)[N],std::size_t n)
```

AST · строки 177–185

```
179 Инициализирует — : static_resource(&buffer[0], n)
184 Вызывает BOOST_ASSERT(n <= N)
```

<a id="sym-1680381"></a>

## boost::json::static_resource::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 202 · prototype

```
void boost::json::static_resource::release()
```

[Разбор связанной реализации](symbols-1681.md#sym-1680030)

<a id="sym-1680382"></a>

## boost::json::static_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 207 · prototype

```
void * boost::json::static_resource::do_allocate(std::size_t n,std::size_t align)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680031)

<a id="sym-1680383"></a>

## boost::json::static_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 212 · prototype

```
void boost::json::static_resource::do_deallocate(void * p,std::size_t n,std::size_t align)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680032)

<a id="sym-1680384"></a>

## boost::json::static_resource::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/static_resource.hpp, строка 218 · prototype

```
bool boost::json::static_resource::do_is_equal(memory_resource const & mr) const
```

[Разбор связанной реализации](symbols-1681.md#sym-1680033)

<a id="sym-1680385"></a>

## boost::json::storage_ptr::get_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 94 · function

```
shared_resource * boost::json::storage_ptr::get_shared() const
```

AST · строки 94–99

```
96 Возвращает static_cast<shared_resource*>( reinterpret_cast<container::pmr::memory_resource*>( i_ & ~3))
```

<a id="sym-1680386"></a>

## boost::json::storage_ptr::addref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 102 · function

```
void boost::json::storage_ptr::addref() const
```

AST · строки 102–107

```
104 Если (is_shared())
105   Вызывает get_shared()->refs.fetch_add( 1, std::memory_order_relaxed)
```

<a id="sym-1680387"></a>

## boost::json::storage_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 110 · function

```
void boost::json::storage_ptr::release() const
```

AST · строки 110–119

```
112 Если (is_shared())
114   Объявляет — auto const p = get_shared();
115   Если (p->refs.fetch_sub(1, std::memory_order_acq_rel) == 1)
117     Операция — delete p
```

<a id="sym-1680388"></a>

## boost::json::storage_ptr::storage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 122 · function

```
boost::json::storage_ptr::storage_ptr(detail::shared_resource_impl<T> * p)
```

AST · строки 122–129

```
124 Инициализирует — : i_(reinterpret_cast<std::uintptr_t>( static_cast<container::pmr::memory_resource*>(p)) + 1 + (json::is_deallocate_trivial<T>::value ? 2 : 0))
128 Вызывает BOOST_ASSERT(p)
```

<a id="sym-1680389"></a>

## boost::json::storage_ptr::~storage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 145 · function

```
boost::json::storage_ptr::~storage_ptr()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает release()
```

<a id="sym-1680390"></a>

## boost::json::storage_ptr::storage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 163 · function

```
boost::json::storage_ptr::storage_ptr()
```

AST · строки 163–166

```
164 Инициализирует — : i_(0)
165 Пустое тело функции.
```

<a id="sym-1680391"></a>

## boost::json::storage_ptr::storage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 197 · function

```
boost::json::storage_ptr::storage_ptr(T * r)
```

AST · строки 197–203

```
198 Инициализирует — : i_(reinterpret_cast<std::uintptr_t>( static_cast<container::pmr::memory_resource *>(r)) + (json::is_deallocate_trivial<T>::value ? 2 : 0))
202 Вызывает BOOST_ASSERT(r)
```

<a id="sym-1680392"></a>

## boost::json::storage_ptr::storage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 224 · function

```
boost::json::storage_ptr::storage_ptr(container::pmr::polymorphic_allocator<T> const & alloc)
```

AST · строки 224–229

```
226 Инициализирует — : i_(reinterpret_cast<std::uintptr_t>( alloc.resource()))
228 Пустое тело функции.
```

<a id="sym-1680393"></a>

## boost::json::storage_ptr::storage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 256 · function

```
boost::json::storage_ptr::storage_ptr(storage_ptr && other)
```

AST · строки 256–260

```
258 Инициализирует — : i_(detail::exchange(other.i_, 0))
259 Пустое тело функции.
```

<a id="sym-1680394"></a>

## boost::json::storage_ptr::storage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 282 · function

```
boost::json::storage_ptr::storage_ptr(storage_ptr const & other)
```

AST · строки 282–287

```
284 Инициализирует — : i_(other.i_)
286 Вызывает addref()
```

<a id="sym-1680395"></a>

## boost::json::storage_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 317 · function

```
storage_ptr & boost::json::storage_ptr::operator =(storage_ptr && other)
```

AST · строки 317–323

```
320 Вызывает release()
321 Записывает в i_ значение detail::exchange(other.i_, 0)
322 Возвращает *this
```

<a id="sym-1680396"></a>

## boost::json::storage_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 349 · function

```
storage_ptr & boost::json::storage_ptr::operator =(storage_ptr const & other)
```

AST · строки 349–356

```
352 Вызывает other.addref()
353 Вызывает release()
354 Записывает в i_ значение other.i_
355 Возвращает *this
```

<a id="sym-1680397"></a>

## boost::json::storage_ptr::is_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 364 · function

```
bool boost::json::storage_ptr::is_shared() const
```

AST · строки 364–367

```
366 Возвращает (i_ & 1) != 0
```

<a id="sym-1680398"></a>

## boost::json::storage_ptr::is_deallocate_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 378 · function

```
bool boost::json::storage_ptr::is_deallocate_trivial() const
```

AST · строки 378–381

```
380 Возвращает (i_ & 2) != 0
```

<a id="sym-1680399"></a>

## boost::json::storage_ptr::is_not_shared_and_deallocate_is_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 392 · function

```
bool boost::json::storage_ptr::is_not_shared_and_deallocate_is_trivial() const
```

AST · строки 392–395

```
394 Возвращает (i_ & 3) == 2
```

<a id="sym-1680400"></a>

## boost::json::storage_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 409 · function

```
container::pmr::memory_resource * boost::json::storage_ptr::get() const
```

AST · строки 409–415

```
411 Если (i_ != 0)
412   Возвращает reinterpret_cast< container::pmr::memory_resource*>(i_ & ~3)
414 Возвращает default_resource::get()
```

<a id="sym-1680401"></a>

## boost::json::storage_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 429 · function

```
container::pmr::memory_resource * boost::json::storage_ptr::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает get()
```

<a id="sym-1680402"></a>

## boost::json::storage_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 448 · function

```
container::pmr::memory_resource & boost::json::storage_ptr::operator *() const
```

AST · строки 448–451

```
450 Возвращает *get()
```

<a id="sym-1680403"></a>

## boost::json::make_shared_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 489 · function

```
storage_ptr boost::json::make_shared_resource(Args &&...args)
```

AST · строки 489–499

```
493 Вызывает BOOST_STATIC_ASSERT( std::is_base_of< container::pmr::memory_resource, U>::value)
496 Возвращает storage_ptr(new detail::shared_resource_impl<U>( std::forward<Args>(args)...))
```

<a id="sym-1680404"></a>

## boost::json::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 512 · function

```
bool boost::json::operator ==(storage_ptr const & lhs,storage_ptr const & rhs)
```

AST · строки 512–517

```
516 Возвращает lhs.get() == rhs.get()
```

<a id="sym-1680405"></a>

## boost::json::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/storage_ptr.hpp, строка 527 · function

```
bool boost::json::operator !=(storage_ptr const & lhs,storage_ptr const & rhs)
```

AST · строки 527–532

```
531 Возвращает lhs.get() != rhs.get()
```

<a id="sym-1680406"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 138 · prototype

```
boost::json::stream_parser::stream_parser(stream_parser const &)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1680407"></a>

## boost::json::stream_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 142 · prototype

```
stream_parser & boost::json::stream_parser::operator =(stream_parser const &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1680408"></a>

## boost::json::stream_parser::~stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 156 · prototype

```
boost::json::stream_parser::~stream_parser()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1680409"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 190 · prototype

```
BOOST_JSON_DECL boost::json::stream_parser::stream_parser(storage_ptr sp,parse_options const & opt,unsigned char * buffer,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680410"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 212 · function

```
boost::json::stream_parser::stream_parser()
```

AST · строки 212–215

```
213 Инициализирует — : stream_parser({}, {})
214 Пустое тело функции.
```

<a id="sym-1680411"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 239 · prototype

```
BOOST_JSON_DECL boost::json::stream_parser::stream_parser(storage_ptr sp,parse_options const & opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680412"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 262 · function

```
boost::json::stream_parser::stream_parser(storage_ptr sp)
```

AST · строки 262–265

```
263 Инициализирует — : stream_parser(std::move(sp), {})
264 Пустое тело функции.
```

<a id="sym-1680413"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 295 · function

```
boost::json::stream_parser::stream_parser(storage_ptr sp,parse_options const & opt,unsigned char (& buffer)[N])
```

AST · строки 295–302

```
299 Инициализирует — : stream_parser(std::move(sp), opt, &buffer[0], N)
301 Пустое тело функции.
```

<a id="sym-1680414"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 336 · function

```
boost::json::stream_parser::stream_parser(storage_ptr sp,parse_options const & opt,std::byte * buffer,std::size_t size)
```

AST · строки 336–344

```
341 Инициализирует — : stream_parser(sp, opt, reinterpret_cast< unsigned char*>(buffer), size)
343 Пустое тело функции.
```

<a id="sym-1680415"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 374 · function

```
boost::json::stream_parser::stream_parser(storage_ptr sp,parse_options const & opt,std::byte (& buffer)[N])
```

AST · строки 374–381

```
378 Инициализирует — : stream_parser(std::move(sp), opt, &buffer[0], N)
380 Пустое тело функции.
```

<a id="sym-1680416"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 387 · function

```
boost::json::stream_parser::stream_parser(storage_ptr sp,parse_options const & opt,unsigned char (& buffer)[N],std::size_t n)
```

AST · строки 387–399

```
392 Инициализирует — : stream_parser(std::move(sp), opt, &buffer[0], n)
398 Вызывает BOOST_ASSERT(n <= N)
```

<a id="sym-1680417"></a>

## boost::json::stream_parser::stream_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 404 · function

```
boost::json::stream_parser::stream_parser(storage_ptr sp,parse_options const & opt,std::byte (& buffer)[N],std::size_t n)
```

AST · строки 404–415

```
408 Инициализирует — : stream_parser(std::move(sp), opt, &buffer[0], n)
414 Вызывает BOOST_ASSERT(n <= N)
```

<a id="sym-1680418"></a>

## boost::json::stream_parser::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 438 · prototype

```
BOOST_JSON_DECL void boost::json::stream_parser::reset(storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1681.md#sym-1680034) · [строка 48](symbols-1681.md#sym-1680035)

<a id="sym-1680419"></a>

## boost::json::stream_parser::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 459 · function

```
bool boost::json::stream_parser::done() const
```

Возвращает результат p_.done без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает p_.done()
```

<a id="sym-1680420"></a>

## boost::json::stream_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 515 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::stream_parser::write_some(char const * data,std::size_t size,system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680421"></a>

## boost::json::stream_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 522 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::stream_parser::write_some(char const * data,std::size_t size,std::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680422"></a>

## boost::json::stream_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 578 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::stream_parser::write_some(char const * data,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680423"></a>

## boost::json::stream_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 628 · function

```
std::size_t boost::json::stream_parser::write_some(string_view s,system::error_code & ec)
```

AST · строки 628–634

```
632 Возвращает write_some( s.data(), s.size(), ec)
```

<a id="sym-1680424"></a>

## boost::json::stream_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 637 · function

```
std::size_t boost::json::stream_parser::write_some(string_view s,std::error_code & ec)
```

AST · строки 637–643

```
641 Возвращает write_some( s.data(), s.size(), ec)
```

<a id="sym-1680425"></a>

## boost::json::stream_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 691 · function

```
std::size_t boost::json::stream_parser::write_some(string_view s)
```

AST · строки 691–696

```
694 Возвращает write_some( s.data(), s.size())
```

<a id="sym-1680426"></a>

## boost::json::stream_parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 746 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::stream_parser::write(char const * data,std::size_t size,system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680427"></a>

## boost::json::stream_parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 753 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::stream_parser::write(char const * data,std::size_t size,std::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680428"></a>

## boost::json::stream_parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 806 · prototype

```
BOOST_JSON_DECL std::size_t boost::json::stream_parser::write(char const * data,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680429"></a>

## boost::json::stream_parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 853 · function

```
std::size_t boost::json::stream_parser::write(string_view s,system::error_code & ec)
```

AST · строки 853–859

```
857 Возвращает write( s.data(), s.size(), ec)
```

<a id="sym-1680430"></a>

## boost::json::stream_parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 862 · function

```
std::size_t boost::json::stream_parser::write(string_view s,std::error_code & ec)
```

AST · строки 862–868

```
866 Возвращает write( s.data(), s.size(), ec)
```

<a id="sym-1680431"></a>

## boost::json::stream_parser::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 913 · function

```
std::size_t boost::json::stream_parser::write(string_view s)
```

AST · строки 913–918

```
916 Возвращает write( s.data(), s.size())
```

<a id="sym-1680432"></a>

## boost::json::stream_parser::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 956 · prototype

```
BOOST_JSON_DECL void boost::json::stream_parser::finish(system::error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 174](symbols-1681.md#sym-1680046)

<a id="sym-1680433"></a>

## boost::json::stream_parser::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 960 · prototype

```
BOOST_JSON_DECL void boost::json::stream_parser::finish(std::error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 174](symbols-1681.md#sym-1680046)

<a id="sym-1680434"></a>

## boost::json::stream_parser::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 998 · prototype

```
BOOST_JSON_DECL void boost::json::stream_parser::finish()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 174](symbols-1681.md#sym-1680046)

<a id="sym-1680435"></a>

## boost::json::stream_parser::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/stream_parser.hpp, строка 1025 · prototype

```
BOOST_JSON_DECL value boost::json::stream_parser::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680436"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 72 · prototype

```
boost::json::string::string(detail::key_t const &,string_view s,storage_ptr sp)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680047)

<a id="sym-1680437"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 78 · prototype

```
boost::json::string::string(detail::key_t const &,string_view s1,string_view s2,storage_ptr sp)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680048)

<a id="sym-1680438"></a>

## boost::json::string::~string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 149 · function

```
boost::json::string::~string()
```

Передаёт управление impl_.destroy с аргументами sp_. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает impl_.destroy(sp_)
```

<a id="sym-1680439"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 171 · prototype

```
boost::json::string::string()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1680440"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 195 · function

```
boost::json::string::string(pilfered<string> other)
```

AST · строки 195–200

```
196 Инициализирует — : sp_(std::move(other.get().sp_)) , impl_(other.get().impl_)
199 Операция — ::new(&other.get().impl_) string_impl()
```

<a id="sym-1680441"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 217 · function

```
boost::json::string::string(storage_ptr sp)
```

AST · строки 217–220

```
218 Инициализирует — : sp_(std::move(sp))
219 Пустое тело функции.
```

<a id="sym-1680442"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 250 · prototype

```
BOOST_JSON_DECL boost::json::string::string(std::size_t count,char ch,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680443"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 282 · prototype

```
BOOST_JSON_DECL boost::json::string::string(char const * s,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680444"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 315 · prototype

```
BOOST_JSON_DECL boost::json::string::string(char const * s,std::size_t count,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680445"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 360 · prototype

```
boost::json::string::string(InputIt first,InputIt last,storage_ptr sp={})
```

[Разбор связанной реализации](symbols-1681.md#sym-1680049)

<a id="sym-1680446"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 382 · prototype

```
BOOST_JSON_DECL boost::json::string::string(string const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680447"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 407 · prototype

```
BOOST_JSON_DECL boost::json::string::string(string const & other,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680448"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 426 · function

```
boost::json::string::string(string && other)
```

AST · строки 426–431

```
427 Инициализирует — : sp_(other.sp_) , impl_(other.impl_)
430 Операция — ::new(&other.impl_) string_impl()
```

<a id="sym-1680449"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 465 · prototype

```
BOOST_JSON_DECL boost::json::string::string(string && other,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680450"></a>

## boost::json::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 494 · prototype

```
BOOST_JSON_DECL boost::json::string::string(string_view s,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680451"></a>

## boost::json::string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 524 · prototype

```
BOOST_JSON_DECL string & boost::json::string::operator =(string const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680452"></a>

## boost::json::string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 558 · prototype

```
BOOST_JSON_DECL string & boost::json::string::operator =(string && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680453"></a>

## boost::json::string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 584 · prototype

```
BOOST_JSON_DECL string & boost::json::string::operator =(char const * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680454"></a>

## boost::json::string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 609 · prototype

```
BOOST_JSON_DECL string & boost::json::string::operator =(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680455"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 638 · prototype

```
BOOST_JSON_DECL string & boost::json::string::assign(std::size_t count,char ch)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1681.md#sym-1680062) · [строка 46](symbols-1681.md#sym-1680063) · [строка 56](symbols-1681.md#sym-1680064) · [строка 63](symbols-1681.md#sym-1680065)

<a id="sym-1680456"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 662 · prototype

```
BOOST_JSON_DECL string & boost::json::string::assign(string const & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1681.md#sym-1680062) · [строка 46](symbols-1681.md#sym-1680063) · [строка 56](symbols-1681.md#sym-1680064) · [строка 63](symbols-1681.md#sym-1680065)

<a id="sym-1680457"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 698 · prototype

```
BOOST_JSON_DECL string & boost::json::string::assign(string && other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1681.md#sym-1680062) · [строка 46](symbols-1681.md#sym-1680063) · [строка 56](symbols-1681.md#sym-1680064) · [строка 63](symbols-1681.md#sym-1680065)

<a id="sym-1680458"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 726 · prototype

```
BOOST_JSON_DECL string & boost::json::string::assign(char const * s,std::size_t count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1681.md#sym-1680062) · [строка 46](symbols-1681.md#sym-1680063) · [строка 56](symbols-1681.md#sym-1680064) · [строка 63](symbols-1681.md#sym-1680065)

<a id="sym-1680459"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 758 · prototype

```
BOOST_JSON_DECL string & boost::json::string::assign(char const * s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1681.md#sym-1680062) · [строка 46](symbols-1681.md#sym-1680063) · [строка 56](symbols-1681.md#sym-1680064) · [строка 63](symbols-1681.md#sym-1680065)

<a id="sym-1680460"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 798 · prototype

```
string & boost::json::string::assign(InputIt first,InputIt last)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680050)

<a id="sym-1680461"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 824 · function

```
string & boost::json::string::assign(string_view s)
```

AST · строки 824–827

```
826 Возвращает assign(s.data(), s.size())
```

<a id="sym-1680462"></a>

## boost::json::string::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 845 · function

```
storage_ptr const & boost::json::string::storage() const
```

AST · строки 845–848

```
847 Возвращает sp_
```

<a id="sym-1680463"></a>

## boost::json::string::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 864 · function

```
allocator_type boost::json::string::get_allocator() const
```

Возвращает результат sp_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–867

```
866 Возвращает sp_.get()
```

<a id="sym-1680464"></a>

## boost::json::string::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 892 · prototype

```
BOOST_JSON_DECL system::result<char &> boost::json::string::try_at(std::size_t pos)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 238](symbols-1681.md#sym-1680081)

<a id="sym-1680465"></a>

## boost::json::string::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 896 · prototype

```
BOOST_JSON_DECL system::result<char const &> boost::json::string::try_at(std::size_t pos) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 238](symbols-1681.md#sym-1680081)

<a id="sym-1680466"></a>

## boost::json::string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 922 · prototype

```
char & boost::json::string::at(std::size_t pos,source_location const & loc=BOOST_CURRENT_LOCATION)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680061)

<a id="sym-1680467"></a>

## boost::json::string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 928 · prototype

```
BOOST_JSON_DECL char const & boost::json::string::at(std::size_t pos,source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680468"></a>

## boost::json::string::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 951 · function

```
char & boost::json::string::operator [](std::size_t pos)
```

AST · строки 951–954

```
953 Возвращает impl_.data()[pos]
```

<a id="sym-1680469"></a>

## boost::json::string::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 974 · function

```
const char & boost::json::string::operator [](std::size_t pos) const
```

AST · строки 974–977

```
976 Возвращает impl_.data()[pos]
```

<a id="sym-1680470"></a>

## boost::json::string::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 994 · function

```
char & boost::json::string::front()
```

AST · строки 994–997

```
996 Возвращает impl_.data()[0]
```

<a id="sym-1680471"></a>

## boost::json::string::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1014 · function

```
char const & boost::json::string::front() const
```

AST · строки 1014–1017

```
1016 Возвращает impl_.data()[0]
```

<a id="sym-1680472"></a>

## boost::json::string::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1034 · function

```
char & boost::json::string::back()
```

AST · строки 1034–1037

```
1036 Возвращает impl_.data()[impl_.size() - 1]
```

<a id="sym-1680473"></a>

## boost::json::string::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1054 · function

```
char const & boost::json::string::back() const
```

AST · строки 1054–1057

```
1056 Возвращает impl_.data()[impl_.size() - 1]
```

<a id="sym-1680474"></a>

## boost::json::string::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1074 · function

```
char * boost::json::string::data()
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1077

```
1076 Возвращает impl_.data()
```

<a id="sym-1680475"></a>

## boost::json::string::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1095 · function

```
char const * boost::json::string::data() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1095–1098

```
1097 Возвращает impl_.data()
```

<a id="sym-1680476"></a>

## boost::json::string::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1115 · function

```
char const * boost::json::string::c_str() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1115–1118

```
1117 Возвращает impl_.data()
```

<a id="sym-1680477"></a>

## boost::json::string::operator string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1130 · function

```
boost::json::string::operator string_view() const
```

Границы Ctags · строки 1130–1133

```
1132 Возвращает {data(), size()}
```

<a id="sym-1680478"></a>

## boost::json::string::operator std::string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1148 · function

```
boost::json::string::operator std::string_view() const
```

Границы Ctags · строки 1148–1151

```
1150 Возвращает {data(), size()}
```

<a id="sym-1680479"></a>

## boost::json::string::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1171 · function

```
iterator boost::json::string::begin()
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1171–1174

```
1173 Возвращает impl_.data()
```

<a id="sym-1680480"></a>

## boost::json::string::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1187 · function

```
const_iterator boost::json::string::begin() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1187–1190

```
1189 Возвращает impl_.data()
```

<a id="sym-1680481"></a>

## boost::json::string::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1203 · function

```
const_iterator boost::json::string::cbegin() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1206

```
1205 Возвращает impl_.data()
```

<a id="sym-1680482"></a>

## boost::json::string::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1222 · function

```
iterator boost::json::string::end()
```

Возвращает результат impl_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1222–1225

```
1224 Возвращает impl_.end()
```

<a id="sym-1680483"></a>

## boost::json::string::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1241 · function

```
const_iterator boost::json::string::end() const
```

Возвращает результат impl_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1241–1244

```
1243 Возвращает impl_.end()
```

<a id="sym-1680484"></a>

## boost::json::string::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1260 · function

```
const_iterator boost::json::string::cend() const
```

Возвращает результат impl_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1260–1263

```
1262 Возвращает impl_.end()
```

<a id="sym-1680485"></a>

## boost::json::string::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1279 · function

```
reverse_iterator boost::json::string::rbegin()
```

AST · строки 1279–1282

```
1281 Возвращает reverse_iterator(impl_.end())
```

<a id="sym-1680486"></a>

## boost::json::string::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1298 · function

```
const_reverse_iterator boost::json::string::rbegin() const
```

AST · строки 1298–1301

```
1300 Возвращает const_reverse_iterator(impl_.end())
```

<a id="sym-1680487"></a>

## boost::json::string::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1317 · function

```
const_reverse_iterator boost::json::string::crbegin() const
```

AST · строки 1317–1320

```
1319 Возвращает const_reverse_iterator(impl_.end())
```

<a id="sym-1680488"></a>

## boost::json::string::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1337 · function

```
reverse_iterator boost::json::string::rend()
```

AST · строки 1337–1340

```
1339 Возвращает reverse_iterator(begin())
```

<a id="sym-1680489"></a>

## boost::json::string::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1357 · function

```
const_reverse_iterator boost::json::string::rend() const
```

AST · строки 1357–1360

```
1359 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1680490"></a>

## boost::json::string::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1377 · function

```
const_reverse_iterator boost::json::string::crend() const
```

AST · строки 1377–1380

```
1379 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1680491"></a>

## boost::json::string::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1398 · function

```
bool boost::json::string::empty() const
```

AST · строки 1398–1401

```
1400 Возвращает impl_.size() == 0
```

<a id="sym-1680492"></a>

## boost::json::string::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1413 · function

```
std::size_t boost::json::string::size() const
```

Возвращает результат impl_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1413–1416

```
1415 Возвращает impl_.size()
```

<a id="sym-1680493"></a>

## boost::json::string::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1432 · function

```
std::size_t boost::json::string::max_size()
```

Возвращает результат string_impl::max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1432–1435

```
1434 Возвращает string_impl::max_size()
```

<a id="sym-1680494"></a>

## boost::json::string::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1449 · function

```
std::size_t boost::json::string::capacity() const
```

Возвращает результат impl_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1449–1452

```
1451 Возвращает impl_.capacity()
```

<a id="sym-1680495"></a>

## boost::json::string::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1484 · function

```
void boost::json::string::reserve(std::size_t new_capacity)
```

AST · строки 1484–1489

```
1486 Если (new_capacity <= capacity())
1487   Завершает вызов без значения
1488 Вызывает reserve_impl(new_capacity)
```

<a id="sym-1680496"></a>

## boost::json::string::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1509 · prototype

```
BOOST_JSON_DECL void boost::json::string::shrink_to_fit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680497"></a>

## boost::json::string::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1533 · prototype

```
BOOST_JSON_DECL void boost::json::string::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680498"></a>

## boost::json::string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1560 · prototype

```
BOOST_JSON_DECL string & boost::json::string::insert(std::size_t pos,string_view sv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680499"></a>

## boost::json::string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1589 · prototype

```
BOOST_JSON_DECL string & boost::json::string::insert(std::size_t pos,std::size_t count,char ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680500"></a>

## boost::json::string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1617 · function

```
string & boost::json::string::insert(size_type pos,char ch)
```

Возвращает результат insert с аргументами pos, 1, ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1617–1622

```
1621 Возвращает insert(pos, 1, ch)
```

<a id="sym-1680501"></a>

## boost::json::string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1664 · prototype

```
string & boost::json::string::insert(size_type pos,InputIt first,InputIt last)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680052)

<a id="sym-1680502"></a>

## boost::json::string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1698 · prototype

```
BOOST_JSON_DECL string & boost::json::string::erase(std::size_t pos=0,std::size_t count=npos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680503"></a>

## boost::json::string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1729 · prototype

```
BOOST_JSON_DECL iterator boost::json::string::erase(const_iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680504"></a>

## boost::json::string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1762 · prototype

```
BOOST_JSON_DECL iterator boost::json::string::erase(const_iterator first,const_iterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680505"></a>

## boost::json::string::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1782 · prototype

```
BOOST_JSON_DECL void boost::json::string::push_back(char ch)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1916](symbols-1681.md#sym-1680511)

<a id="sym-1680506"></a>

## boost::json::string::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1796 · prototype

```
BOOST_JSON_DECL void boost::json::string::pop_back()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680507"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1819 · prototype

```
BOOST_JSON_DECL string & boost::json::string::append(std::size_t count,char ch)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1898](symbols-1681.md#sym-1680510)

<a id="sym-1680508"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1839 · prototype

```
BOOST_JSON_DECL string & boost::json::string::append(string_view sv)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1898](symbols-1681.md#sym-1680510)

<a id="sym-1680509"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1876 · prototype

```
string & boost::json::string::append(InputIt first,InputIt last)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680051)

<a id="sym-1680510"></a>

## boost::json::string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1896 · function

```
string & boost::json::string::operator +=(string_view sv)
```

Возвращает результат append с аргументами sv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1896–1899

```
1898 Возвращает append(sv)
```

<a id="sym-1680511"></a>

## boost::json::string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1914 · function

```
string & boost::json::string::operator +=(char ch)
```

AST · строки 1914–1918

```
1916 Вызывает push_back(ch)
1917 Возвращает *this
```

<a id="sym-1680512"></a>

## boost::json::string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1940 · function

```
int boost::json::string::compare(string_view sv) const
```

AST · строки 1940–1943

```
1942 Возвращает subview().compare(sv)
```

<a id="sym-1680513"></a>

## boost::json::string::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1959 · function

```
bool boost::json::string::starts_with(string_view s) const
```

AST · строки 1959–1962

```
1961 Возвращает subview(0, s.size()) == s
```

<a id="sym-1680514"></a>

## boost::json::string::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1976 · function

```
bool boost::json::string::starts_with(char ch) const
```

AST · строки 1976–1979

```
1978 Возвращает ! empty() && front() == ch
```

<a id="sym-1680515"></a>

## boost::json::string::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 1993 · function

```
bool boost::json::string::ends_with(string_view s) const
```

AST · строки 1993–1997

```
1995 Возвращает size() >= s.size() && subview(size() - s.size()) == s
```

<a id="sym-1680516"></a>

## boost::json::string::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2011 · function

```
bool boost::json::string::ends_with(char ch) const
```

AST · строки 2011–2014

```
2013 Возвращает ! empty() && back() == ch
```

<a id="sym-1680517"></a>

## boost::json::string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2045 · prototype

```
BOOST_JSON_DECL string & boost::json::string::replace(std::size_t pos,std::size_t count,string_view sv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680518"></a>

## boost::json::string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2080 · function

```
string & boost::json::string::replace(const_iterator first,const_iterator last,string_view sv)
```

AST · строки 2080–2086

```
2085 Возвращает replace(first - begin(), last - first, sv)
```

<a id="sym-1680519"></a>

## boost::json::string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2135 · prototype

```
string & boost::json::string::replace(const_iterator first,const_iterator last,InputIt first2,InputIt last2)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680054)

<a id="sym-1680520"></a>

## boost::json::string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2171 · prototype

```
BOOST_JSON_DECL string & boost::json::string::replace(std::size_t pos,std::size_t count,std::size_t count2,char ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680521"></a>

## boost::json::string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2210 · function

```
string & boost::json::string::replace(const_iterator first,const_iterator last,std::size_t count,char ch)
```

AST · строки 2210–2217

```
2216 Возвращает replace(first - begin(), last - first, count, ch)
```

<a id="sym-1680522"></a>

## boost::json::string::subview

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2241 · function

```
string_view boost::json::string::subview(std::size_t pos,std::size_t count=npos) const
```

AST · строки 2241–2246

```
2245 Возвращает subview().substr(pos, count)
```

<a id="sym-1680523"></a>

## boost::json::string::subview

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2258 · function

```
string_view boost::json::string::subview() const
```

AST · строки 2258–2261

```
2260 Возвращает string_view( data(), size() )
```

<a id="sym-1680524"></a>

## boost::json::string::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2285 · function

```
std::size_t boost::json::string::copy(char * dest,std::size_t count,std::size_t pos=0) const
```

AST · строки 2285–2291

```
2290 Возвращает subview().copy(dest, count, pos)
```

<a id="sym-1680525"></a>

## boost::json::string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2307 · function

```
void boost::json::string::resize(std::size_t count)
```

Передаёт управление resize с аргументами count, 0. Сам вызов записан как отдельная инструкция.

AST · строки 2307–2310

```
2309 Вызывает resize(count, 0)
```

<a id="sym-1680526"></a>

## boost::json::string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2328 · prototype

```
BOOST_JSON_DECL void boost::json::string::resize(std::size_t count,char ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680527"></a>

## boost::json::string::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2349 · function

```
void boost::json::string::grow(std::size_t n)
```

AST · строки 2349–2354

```
2351 Вызывает BOOST_ASSERT( n <= impl_.capacity() - impl_.size())
2353 Вызывает impl_.term(impl_.size() + n)
```

<a id="sym-1680528"></a>

## boost::json::string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2387 · prototype

```
BOOST_JSON_DECL void boost::json::string::swap(string & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680529"></a>

## boost::json::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2426 · function

```
void boost::json::swap(string & lhs,string & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 2426–2429

```
2428 Вызывает lhs.swap(rhs)
```

<a id="sym-1680530"></a>

## boost::json::string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2457 · function

```
std::size_t boost::json::string::find(string_view sv,std::size_t pos=0) const
```

AST · строки 2457–2462

```
2461 Возвращает subview().find(sv, pos)
```

<a id="sym-1680531"></a>

## boost::json::string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2484 · function

```
std::size_t boost::json::string::find(char ch,std::size_t pos=0) const
```

AST · строки 2484–2489

```
2488 Возвращает subview().find(ch, pos)
```

<a id="sym-1680532"></a>

## boost::json::string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2515 · function

```
std::size_t boost::json::string::rfind(string_view sv,std::size_t pos=npos) const
```

AST · строки 2515–2520

```
2519 Возвращает subview().rfind(sv, pos)
```

<a id="sym-1680533"></a>

## boost::json::string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2543 · function

```
std::size_t boost::json::string::rfind(char ch,std::size_t pos=npos) const
```

AST · строки 2543–2548

```
2547 Возвращает subview().rfind(ch, pos)
```

<a id="sym-1680534"></a>

## boost::json::string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2574 · function

```
std::size_t boost::json::string::find_first_of(string_view sv,std::size_t pos=0) const
```

AST · строки 2574–2579

```
2578 Возвращает subview().find_first_of(sv, pos)
```

<a id="sym-1680535"></a>

## boost::json::string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2604 · function

```
std::size_t boost::json::string::find_first_not_of(string_view sv,std::size_t pos=0) const
```

AST · строки 2604–2609

```
2608 Возвращает subview().find_first_not_of(sv, pos)
```

<a id="sym-1680536"></a>

## boost::json::string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2631 · function

```
std::size_t boost::json::string::find_first_not_of(char ch,std::size_t pos=0) const
```

AST · строки 2631–2636

```
2635 Возвращает subview().find_first_not_of(ch, pos)
```

<a id="sym-1680537"></a>

## boost::json::string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2663 · function

```
std::size_t boost::json::string::find_last_of(string_view sv,std::size_t pos=npos) const
```

AST · строки 2663–2668

```
2667 Возвращает subview().find_last_of(sv, pos)
```

<a id="sym-1680538"></a>

## boost::json::string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2693 · function

```
std::size_t boost::json::string::find_last_not_of(string_view sv,std::size_t pos=npos) const
```

AST · строки 2693–2698

```
2697 Возвращает subview().find_last_not_of(sv, pos)
```

<a id="sym-1680539"></a>

## boost::json::string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2722 · function

```
std::size_t boost::json::string::find_last_not_of(char ch,std::size_t pos=npos) const
```

AST · строки 2722–2727

```
2726 Возвращает subview().find_last_not_of(ch, pos)
```

<a id="sym-1680540"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2762 · prototype

```
void boost::json::string::assign(InputIt first,InputIt last,std::random_access_iterator_tag)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680056)

<a id="sym-1680541"></a>

## boost::json::string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2767 · prototype

```
void boost::json::string::assign(InputIt first,InputIt last,std::input_iterator_tag)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680057)

<a id="sym-1680542"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2772 · prototype

```
void boost::json::string::append(InputIt first,InputIt last,std::random_access_iterator_tag)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680058)

<a id="sym-1680543"></a>

## boost::json::string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2777 · prototype

```
void boost::json::string::append(InputIt first,InputIt last,std::input_iterator_tag)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680059)

<a id="sym-1680544"></a>

## boost::json::string::reserve_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2782 · prototype

```
BOOST_JSON_DECL void boost::json::string::reserve_impl(std::size_t new_capacity)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1488](symbols-1681.md#sym-1680495)

<a id="sym-1680545"></a>

## boost::json::detail::to_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2793 · function

```
string_view boost::json::detail::to_string_view(string const & s)
```

Возвращает результат s.subview без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2793–2796

```
2795 Возвращает s.subview()
```

<a id="sym-1680546"></a>

## boost::json::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2807 · function

```
bool boost::json::operator ==(string const & lhs,string const & rhs)
```

AST · строки 2807–2815

```
2814 Возвращает detail::to_string_view(lhs) == detail::to_string_view(rhs)
```

<a id="sym-1680547"></a>

## boost::json::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2823 · function

```
bool boost::json::operator !=(string const & lhs,string const & rhs)
```

AST · строки 2823–2831

```
2830 Возвращает detail::to_string_view(lhs) != detail::to_string_view(rhs)
```

<a id="sym-1680548"></a>

## boost::json::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2839 · function

```
bool boost::json::operator <(string const & lhs,string const & rhs)
```

AST · строки 2839–2847

```
2846 Возвращает detail::to_string_view(lhs) < detail::to_string_view(rhs)
```

<a id="sym-1680549"></a>

## boost::json::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2855 · function

```
bool boost::json::operator <=(string const & lhs,string const & rhs)
```

AST · строки 2855–2863

```
2862 Возвращает detail::to_string_view(lhs) <= detail::to_string_view(rhs)
```

<a id="sym-1680550"></a>

## boost::json::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2867 · function

```
bool boost::json::operator >=(string const & lhs,string const & rhs)
```

AST · строки 2867–2875

```
2874 Возвращает detail::to_string_view(lhs) >= detail::to_string_view(rhs)
```

<a id="sym-1680551"></a>

## boost::json::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2883 · function

```
bool boost::json::operator >(string const & lhs,string const & rhs)
```

AST · строки 2883–2891

```
2890 Возвращает detail::to_string_view(lhs) > detail::to_string_view(rhs)
```

<a id="sym-1680552"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/string.hpp, строка 2904 · prototype

```
BOOST_JSON_DECL std::size_t std::hash::operator ()(::boost::json::string const & js) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680553"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 78 · function

```
boost::json::value::value(detail::unchecked_array && ua)
```

AST · строки 78–82

```
80 Инициализирует — : arr_(std::move(ua))
81 Пустое тело функции.
```

<a id="sym-1680554"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 85 · function

```
boost::json::value::value(detail::unchecked_object && uo)
```

AST · строки 85–89

```
87 Инициализирует — : obj_(std::move(uo))
88 Пустое тело функции.
```

<a id="sym-1680555"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 91 · function

```
boost::json::value::value(detail::key_t const &,string_view s,storage_ptr sp)
```

AST · строки 91–97

```
95 Инициализирует — : str_(detail::key_t{}, s, std::move(sp))
96 Пустое тело функции.
```

<a id="sym-1680556"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 99 · function

```
boost::json::value::value(detail::key_t const &,string_view s1,string_view s2,storage_ptr sp)
```

AST · строки 99–106

```
104 Инициализирует — : str_(detail::key_t{}, s1, s2, std::move(sp))
105 Пустое тело функции.
```

<a id="sym-1680557"></a>

## boost::json::value::is_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 108 · function

```
bool boost::json::value::is_scalar() const
```

Результат определяет оператор < для левого операнда sca_.k и правого операнда json::kind::string.

AST · строки 108–111

```
110 Возвращает sca_.k < json::kind::string
```

<a id="sym-1680558"></a>

## boost::json::value::~value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 130 · prototype

```
BOOST_JSON_DECL boost::json::value::~value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680559"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 145 · function

```
boost::json::value::value()
```

AST · строки 145–148

```
146 Инициализирует — : sca_()
147 Пустое тело функции.
```

<a id="sym-1680560"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 166 · function

```
boost::json::value::value(storage_ptr sp)
```

AST · строки 166–169

```
167 Инициализирует — : sca_(std::move(sp))
168 Пустое тело функции.
```

<a id="sym-1680561"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 193 · function

```
boost::json::value::value(pilfered<value> other)
```

AST · строки 193–197

```
195 Вызывает relocate(this, other.get())
196 Операция — ::new(&other.get().sca_) scalar()
```

<a id="sym-1680562"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 214 · function

```
boost::json::value::value(value const & other)
```

AST · строки 214–217

```
215 Инициализирует — : value(other, other.storage())
216 Пустое тело функции.
```

<a id="sym-1680563"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 239 · prototype

```
BOOST_JSON_DECL boost::json::value::value(value const & other,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 266](symbols-1681.md#sym-1680108) · [строка 275](symbols-1681.md#sym-1680109) · [строка 285](symbols-1681.md#sym-1680110) · [строка 294](symbols-1681.md#sym-1680111)

<a id="sym-1680564"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 263 · prototype

```
BOOST_JSON_DECL boost::json::value::value(value && other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 266](symbols-1681.md#sym-1680108) · [строка 275](symbols-1681.md#sym-1680109) · [строка 285](symbols-1681.md#sym-1680110) · [строка 294](symbols-1681.md#sym-1680111)

<a id="sym-1680565"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 297 · prototype

```
BOOST_JSON_DECL boost::json::value::value(value && other,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 266](symbols-1681.md#sym-1680108) · [строка 275](symbols-1681.md#sym-1680109) · [строка 285](symbols-1681.md#sym-1680110) · [строка 294](symbols-1681.md#sym-1680111)

<a id="sym-1680566"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 321 · function

```
boost::json::value::value(std::nullptr_t,storage_ptr sp={})
```

AST · строки 321–326

```
324 Инициализирует — : sca_(std::move(sp))
325 Пустое тело функции.
```

<a id="sym-1680567"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 346 · prototype

```
boost::json::value::value(bool b,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 266](symbols-1681.md#sym-1680108) · [строка 275](symbols-1681.md#sym-1680109) · [строка 285](symbols-1681.md#sym-1680110) · [строка 294](symbols-1681.md#sym-1680111)

<a id="sym-1680568"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 354 · function

```
boost::json::value::value(T b,storage_ptr sp={})
```

AST · строки 354–359

```
357 Инициализирует — : sca_(b, std::move(sp))
358 Пустое тело функции.
```

<a id="sym-1680569"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 376 · function

```
boost::json::value::value(signed char i,storage_ptr sp={})
```

AST · строки 376–382

```
379 Инициализирует — : sca_(static_cast<std::int64_t>( i), std::move(sp))
381 Пустое тело функции.
```

<a id="sym-1680570"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 398 · function

```
boost::json::value::value(short i,storage_ptr sp={})
```

AST · строки 398–404

```
401 Инициализирует — : sca_(static_cast<std::int64_t>( i), std::move(sp))
403 Пустое тело функции.
```

<a id="sym-1680571"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 420 · function

```
boost::json::value::value(int i,storage_ptr sp={})
```

AST · строки 420–426

```
423 Инициализирует — : sca_(static_cast<std::int64_t>(i), std::move(sp))
425 Пустое тело функции.
```

<a id="sym-1680572"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 442 · function

```
boost::json::value::value(long i,storage_ptr sp={})
```

AST · строки 442–448

```
445 Инициализирует — : sca_(static_cast<std::int64_t>(i), std::move(sp))
447 Пустое тело функции.
```

<a id="sym-1680573"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 464 · function

```
boost::json::value::value(long long i,storage_ptr sp={})
```

AST · строки 464–470

```
467 Инициализирует — : sca_(static_cast<std::int64_t>(i), std::move(sp))
469 Пустое тело функции.
```

<a id="sym-1680574"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 486 · function

```
boost::json::value::value(unsigned char u,storage_ptr sp={})
```

AST · строки 486–492

```
489 Инициализирует — : sca_(static_cast<std::uint64_t>( u), std::move(sp))
491 Пустое тело функции.
```

<a id="sym-1680575"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 508 · function

```
boost::json::value::value(unsigned short u,storage_ptr sp={})
```

AST · строки 508–514

```
511 Инициализирует — : sca_(static_cast<std::uint64_t>(u), std::move(sp))
513 Пустое тело функции.
```

<a id="sym-1680576"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 530 · function

```
boost::json::value::value(unsigned int u,storage_ptr sp={})
```

AST · строки 530–536

```
533 Инициализирует — : sca_(static_cast<std::uint64_t>(u), std::move(sp))
535 Пустое тело функции.
```

<a id="sym-1680577"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 552 · function

```
boost::json::value::value(unsigned long u,storage_ptr sp={})
```

AST · строки 552–558

```
555 Инициализирует — : sca_(static_cast<std::uint64_t>(u), std::move(sp))
557 Пустое тело функции.
```

<a id="sym-1680578"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 574 · function

```
boost::json::value::value(unsigned long long u,storage_ptr sp={})
```

AST · строки 574–580

```
577 Инициализирует — : sca_(static_cast<std::uint64_t>(u), std::move(sp))
579 Пустое тело функции.
```

<a id="sym-1680579"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 596 · function

```
boost::json::value::value(double d,storage_ptr sp={})
```

AST · строки 596–601

```
599 Инициализирует — : sca_(d, std::move(sp))
600 Пустое тело функции.
```

<a id="sym-1680580"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 621 · function

```
boost::json::value::value(string_view s,storage_ptr sp={})
```

AST · строки 621–626

```
624 Инициализирует — : str_(s, std::move(sp))
625 Пустое тело функции.
```

<a id="sym-1680581"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 648 · function

```
boost::json::value::value(char const * s,storage_ptr sp={})
```

AST · строки 648–653

```
651 Инициализирует — : str_(s, std::move(sp))
652 Пустое тело функции.
```

<a id="sym-1680582"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 679 · function

```
boost::json::value::value(string other)
```

AST · строки 679–683

```
681 Инициализирует — : str_(std::move(other))
682 Пустое тело функции.
```

<a id="sym-1680583"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 703 · function

```
boost::json::value::value(string const & other,storage_ptr sp)
```

AST · строки 703–710

```
706 Инициализирует — : str_( other, std::move(sp))
709 Пустое тело функции.
```

<a id="sym-1680584"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 730 · function

```
boost::json::value::value(string && other,storage_ptr sp)
```

AST · строки 730–737

```
733 Инициализирует — : str_( std::move(other), std::move(sp))
736 Пустое тело функции.
```

<a id="sym-1680585"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 766 · function

```
boost::json::value::value(string_kind_t,storage_ptr sp={})
```

AST · строки 766–771

```
769 Инициализирует — : str_(std::move(sp))
770 Пустое тело функции.
```

<a id="sym-1680586"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 797 · function

```
boost::json::value::value(array other)
```

AST · строки 797–800

```
798 Инициализирует — : arr_(std::move(other))
799 Пустое тело функции.
```

<a id="sym-1680587"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 820 · function

```
boost::json::value::value(array const & other,storage_ptr sp)
```

AST · строки 820–827

```
823 Инициализирует — : arr_( other, std::move(sp))
826 Пустое тело функции.
```

<a id="sym-1680588"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 847 · function

```
boost::json::value::value(array && other,storage_ptr sp)
```

AST · строки 847–854

```
850 Инициализирует — : arr_( std::move(other), std::move(sp))
853 Пустое тело функции.
```

<a id="sym-1680589"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 883 · function

```
boost::json::value::value(array_kind_t,storage_ptr sp={})
```

AST · строки 883–888

```
886 Инициализирует — : arr_(std::move(sp))
887 Пустое тело функции.
```

<a id="sym-1680590"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 914 · function

```
boost::json::value::value(object other)
```

AST · строки 914–917

```
915 Инициализирует — : obj_(std::move(other))
916 Пустое тело функции.
```

<a id="sym-1680591"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 937 · function

```
boost::json::value::value(object const & other,storage_ptr sp)
```

AST · строки 937–944

```
940 Инициализирует — : obj_( other, std::move(sp))
943 Пустое тело функции.
```

<a id="sym-1680592"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 964 · function

```
boost::json::value::value(object && other,storage_ptr sp)
```

AST · строки 964–971

```
967 Инициализирует — : obj_( std::move(other), std::move(sp))
970 Пустое тело функции.
```

<a id="sym-1680593"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1000 · function

```
boost::json::value::value(object_kind_t,storage_ptr sp={})
```

AST · строки 1000–1005

```
1003 Инициализирует — : obj_(std::move(sp))
1004 Пустое тело функции.
```

<a id="sym-1680594"></a>

## boost::json::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1034 · prototype

```
BOOST_JSON_DECL boost::json::value::value(std::initializer_list<value_ref> init,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 266](symbols-1681.md#sym-1680108) · [строка 275](symbols-1681.md#sym-1680109) · [строка 285](symbols-1681.md#sym-1680110) · [строка 294](symbols-1681.md#sym-1680111)

<a id="sym-1680595"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1060 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(value const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680596"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1091 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(value && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680597"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1114 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(std::initializer_list<value_ref> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680598"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1128 · function

```
value & boost::json::value::operator =(std::nullptr_t)
```

AST · строки 1128–1140

```
1130 Если (is_scalar())
1132   Записывает в sca_.k значение json::kind::null
1134 Иначе
1136   Операция — ::new(&sca_) scalar( destroy())
1139 Возвращает *this
```

<a id="sym-1680599"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1155 · prototype

```
value & boost::json::value::operator =(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680600"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1161 · function

```
value & boost::json::value::operator =(T b)
```

Границы Ctags · строки 1161–1174

```
1163 Если (is_scalar())
1165   Записывает в sca_.b значение b
1166   Записывает в sca_.k значение json::kind::bool_
1168 Иначе
1170   Операция — ::new(&sca_) scalar( b, destroy())
1173 Возвращает *this
```

<a id="sym-1680601"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1190 · function

```
value & boost::json::value::operator =(signed char i)
```

Границы Ctags · строки 1190–1194

```
1192 Возвращает operator=( static_cast<long long>(i))
```

<a id="sym-1680602"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1196 · function

```
value & boost::json::value::operator =(short i)
```

Границы Ctags · строки 1196–1200

```
1198 Возвращает operator=( static_cast<long long>(i))
```

<a id="sym-1680603"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1202 · function

```
value & boost::json::value::operator =(int i)
```

Границы Ctags · строки 1202–1206

```
1204 Возвращает operator=( static_cast<long long>(i))
```

<a id="sym-1680604"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1208 · function

```
value & boost::json::value::operator =(long i)
```

Границы Ctags · строки 1208–1212

```
1210 Возвращает operator=( static_cast<long long>(i))
```

<a id="sym-1680605"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1214 · function

```
value & boost::json::value::operator =(long long i)
```

Границы Ctags · строки 1214–1227

```
1216 Если (is_scalar())
1218   Записывает в sca_.i значение i
1219   Записывает в sca_.k значение json::kind::int64
1221 Иначе
1223   Операция — ::new(&sca_) scalar(static_cast< std::int64_t>(i), destroy())
1226 Возвращает *this
```

<a id="sym-1680606"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1243 · function

```
value & boost::json::value::operator =(unsigned char u)
```

Границы Ctags · строки 1243–1247

```
1245 Возвращает operator=(static_cast< unsigned long long>(u))
```

<a id="sym-1680607"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1249 · function

```
value & boost::json::value::operator =(unsigned short u)
```

Границы Ctags · строки 1249–1253

```
1251 Возвращает operator=(static_cast< unsigned long long>(u))
```

<a id="sym-1680608"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1255 · function

```
value & boost::json::value::operator =(unsigned int u)
```

Границы Ctags · строки 1255–1259

```
1257 Возвращает operator=(static_cast< unsigned long long>(u))
```

<a id="sym-1680609"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1261 · function

```
value & boost::json::value::operator =(unsigned long u)
```

Границы Ctags · строки 1261–1265

```
1263 Возвращает operator=(static_cast< unsigned long long>(u))
```

<a id="sym-1680610"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1267 · function

```
value & boost::json::value::operator =(unsigned long long u)
```

Границы Ctags · строки 1267–1280

```
1269 Если (is_scalar())
1271   Записывает в sca_.u значение u
1272   Записывает в sca_.k значение json::kind::uint64
1274 Иначе
1276   Операция — ::new(&sca_) scalar(static_cast< std::uint64_t>(u), destroy())
1279 Возвращает *this
```

<a id="sym-1680611"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1295 · function

```
value & boost::json::value::operator =(double d)
```

Границы Ctags · строки 1295–1308

```
1297 Если (is_scalar())
1299   Записывает в sca_.d значение d
1300   Записывает в sca_.k значение json::kind::double_
1302 Иначе
1304   Операция — ::new(&sca_) scalar( d, destroy())
1307 Возвращает *this
```

<a id="sym-1680612"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1324 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(string_view s)
```

Комментарий исходника

```
@{
```

<a id="sym-1680613"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1325 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(char const * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680614"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1326 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(string const & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680615"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1354 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(string && s)
```

Комментарий исходника

```
Assignment.

The contents of the value are replaced with the
contents of `s` using move semantics:

@li If `*other.storage() == *this->storage()`,
ownership of the underlying memory is transferred
in constant time, with no possibility of exceptions.
After assignment, the moved-from string becomes
empty with its current storage pointer.

@li If `*other.storage() != *this->storage()`, an
element-wise copy is performed, which may throw.
In this case, the moved-from string is not
changed.

@par Complexity
Constant, or linear in the size of `*this` plus `s.size()`.

@par Exception Safety
Strong guarantee.
Calls to `memory_resource::allocate` may throw.

@param s The string to move-assign from.
```

<a id="sym-1680616"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1369 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(array const & arr)
```

Комментарий исходника

```
Assignment.

Replace `*this` with a copy of the array `arr`.

@par Exception Safety
Strong guarantee.
Calls to `memory_resource::allocate` may throw.

@par Complexity
Linear in the sum of sizes of `*this` and `arr`

@param arr The new array.
```

<a id="sym-1680617"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1396 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(array && arr)
```

Комментарий исходника

```
Assignment.

The contents of the value are replaced with the
contents of `arr` using move semantics:

@li If `*arr.storage() == *this->storage()`,
ownership of the underlying memory is transferred
in constant time, with no possibility of exceptions.
After assignment, the moved-from array becomes
empty with its current storage pointer.

@li If `*arr.storage() != *this->storage()`, an
element-wise copy is performed, which may throw.
In this case, the moved-from array is not
changed.

@par Complexity
Constant, or linear in the size of `*this` plus `arr.size()`.

@par Exception Safety
Strong guarantee.
Calls to `memory_resource::allocate` may throw.

@param arr The array to move-assign from.
```

<a id="sym-1680618"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1411 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(object const & obj)
```

Комментарий исходника

```
Assignment.

Replace `*this` with a copy of the obect `obj`.

@par Exception Safety
Strong guarantee.
Calls to `memory_resource::allocate` may throw.

@par Complexity
Linear in the sum of sizes of `*this` and `obj`

@param obj The new object.
```

<a id="sym-1680619"></a>

## boost::json::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1438 · prototype

```
BOOST_JSON_DECL value & boost::json::value::operator =(object && obj)
```

Комментарий исходника

```
Assignment.

The contents of the value are replaced with the
contents of `obj` using move semantics:

@li If `*obj.storage() == *this->storage()`,
ownership of the underlying memory is transferred
in constant time, with no possibility of exceptions.
After assignment, the moved-from object becomes
empty with its current storage pointer.

@li If `*obj.storage() != *this->storage()`, an
element-wise copy is performed, which may throw.
In this case, the moved-from object is not
changed.

@par Complexity
Constant, or linear in the size of `*this` plus `obj.size()`.

@par Exception Safety
Strong guarantee.
Calls to `memory_resource::allocate` may throw.

@param obj The object to move-assign from.
```

<a id="sym-1680620"></a>

## boost::json::value::emplace_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1458 · function

```
void boost::json::value::emplace_null()
```

AST · строки 1458–1461

```
1460 Записывает в *this значение nullptr
```

<a id="sym-1680621"></a>

## boost::json::value::emplace_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1476 · function

```
bool & boost::json::value::emplace_bool()
```

AST · строки 1476–1480

```
1478 Записывает в *this значение false
1479 Возвращает sca_.b
```

<a id="sym-1680622"></a>

## boost::json::value::emplace_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1495 · function

```
std::int64_t & boost::json::value::emplace_int64()
```

AST · строки 1495–1499

```
1497 Записывает в *this значение std::int64_t{}
1498 Возвращает sca_.i
```

<a id="sym-1680623"></a>

## boost::json::value::emplace_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1514 · function

```
std::uint64_t & boost::json::value::emplace_uint64()
```

AST · строки 1514–1518

```
1516 Записывает в *this значение std::uint64_t{}
1517 Возвращает sca_.u
```

<a id="sym-1680624"></a>

## boost::json::value::emplace_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1533 · function

```
double & boost::json::value::emplace_double()
```

AST · строки 1533–1537

```
1535 Записывает в *this значение double{}
1536 Возвращает sca_.d
```

<a id="sym-1680625"></a>

## boost::json::value::emplace_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1553 · prototype

```
BOOST_JSON_DECL string & boost::json::value::emplace_string()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680626"></a>

## boost::json::value::emplace_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1569 · prototype

```
BOOST_JSON_DECL array & boost::json::value::emplace_array()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680627"></a>

## boost::json::value::emplace_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1585 · prototype

```
BOOST_JSON_DECL object & boost::json::value::emplace_object()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680628"></a>

## boost::json::value::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1616 · prototype

```
BOOST_JSON_DECL void boost::json::value::swap(value & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 245](symbols-1681.md#sym-1680107)

<a id="sym-1680629"></a>

## boost::json::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1656 · function

```
void boost::json::swap(value & lhs,value & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1656–1659

```
1658 Вызывает lhs.swap(rhs)
```

<a id="sym-1680630"></a>

## boost::json::value::kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1681 · function

```
json::kind boost::json::value::kind() const
```

AST · строки 1681–1686

```
1683 Возвращает static_cast<json::kind>( static_cast<unsigned char>( sca_.k) & 0x3f)
```

<a id="sym-1680631"></a>

## boost::json::value::is_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1705 · function

```
bool boost::json::value::is_array() const
```

AST · строки 1705–1708

```
1707 Возвращает kind() == json::kind::array
```

<a id="sym-1680632"></a>

## boost::json::value::is_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1727 · function

```
bool boost::json::value::is_object() const
```

AST · строки 1727–1730

```
1729 Возвращает kind() == json::kind::object
```

<a id="sym-1680633"></a>

## boost::json::value::is_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1749 · function

```
bool boost::json::value::is_string() const
```

AST · строки 1749–1752

```
1751 Возвращает kind() == json::kind::string
```

<a id="sym-1680634"></a>

## boost::json::value::is_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1771 · function

```
bool boost::json::value::is_int64() const
```

AST · строки 1771–1774

```
1773 Возвращает kind() == json::kind::int64
```

<a id="sym-1680635"></a>

## boost::json::value::is_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1793 · function

```
bool boost::json::value::is_uint64() const
```

AST · строки 1793–1796

```
1795 Возвращает kind() == json::kind::uint64
```

<a id="sym-1680636"></a>

## boost::json::value::is_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1815 · function

```
bool boost::json::value::is_double() const
```

AST · строки 1815–1818

```
1817 Возвращает kind() == json::kind::double_
```

<a id="sym-1680637"></a>

## boost::json::value::is_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1837 · function

```
bool boost::json::value::is_bool() const
```

AST · строки 1837–1840

```
1839 Возвращает kind() == json::kind::bool_
```

<a id="sym-1680638"></a>

## boost::json::value::is_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1859 · function

```
bool boost::json::value::is_null() const
```

AST · строки 1859–1862

```
1861 Возвращает kind() == json::kind::null
```

<a id="sym-1680639"></a>

## boost::json::value::is_structured

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1877 · function

```
bool boost::json::value::is_structured() const
```

AST · строки 1877–1883

```
1880 Возвращает kind() == json::kind::object || kind() == json::kind::array
```

<a id="sym-1680640"></a>

## boost::json::value::is_primitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1898 · function

```
bool boost::json::value::is_primitive() const
```

AST · строки 1898–1904

```
1901 Возвращает sca_.k != json::kind::object && sca_.k != json::kind::array
```

<a id="sym-1680641"></a>

## boost::json::value::is_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1920 · function

```
bool boost::json::value::is_number() const
```

AST · строки 1920–1927

```
1923 Возвращает kind() == json::kind::int64 || kind() == json::kind::uint64 || kind() == json::kind::double_
```

<a id="sym-1680642"></a>

## boost::json::value::if_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1951 · function

```
array const * boost::json::value::if_array() const
```

AST · строки 1951–1956

```
1953 Если (kind() == json::kind::array)
1954   Возвращает &arr_
1955 Возвращает nullptr
```

<a id="sym-1680643"></a>

## boost::json::value::if_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 1978 · function

```
array * boost::json::value::if_array()
```

AST · строки 1978–1983

```
1980 Если (kind() == json::kind::array)
1981   Возвращает &arr_
1982 Возвращает nullptr
```

<a id="sym-1680644"></a>

## boost::json::value::if_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2005 · function

```
object const * boost::json::value::if_object() const
```

AST · строки 2005–2010

```
2007 Если (kind() == json::kind::object)
2008   Возвращает &obj_
2009 Возвращает nullptr
```

<a id="sym-1680645"></a>

## boost::json::value::if_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2032 · function

```
object * boost::json::value::if_object()
```

AST · строки 2032–2037

```
2034 Если (kind() == json::kind::object)
2035   Возвращает &obj_
2036 Возвращает nullptr
```

<a id="sym-1680646"></a>

## boost::json::value::if_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2059 · function

```
string const * boost::json::value::if_string() const
```

AST · строки 2059–2064

```
2061 Если (kind() == json::kind::string)
2062   Возвращает &str_
2063 Возвращает nullptr
```

<a id="sym-1680647"></a>

## boost::json::value::if_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2086 · function

```
string * boost::json::value::if_string()
```

AST · строки 2086–2091

```
2088 Если (kind() == json::kind::string)
2089   Возвращает &str_
2090 Возвращает nullptr
```

<a id="sym-1680648"></a>

## boost::json::value::if_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2113 · function

```
std::int64_t const * boost::json::value::if_int64() const
```

AST · строки 2113–2118

```
2115 Если (kind() == json::kind::int64)
2116   Возвращает &sca_.i
2117 Возвращает nullptr
```

<a id="sym-1680649"></a>

## boost::json::value::if_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2140 · function

```
std::int64_t * boost::json::value::if_int64()
```

AST · строки 2140–2145

```
2142 Если (kind() == json::kind::int64)
2143   Возвращает &sca_.i
2144 Возвращает nullptr
```

<a id="sym-1680650"></a>

## boost::json::value::if_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2168 · function

```
std::uint64_t const * boost::json::value::if_uint64() const
```

AST · строки 2168–2173

```
2170 Если (kind() == json::kind::uint64)
2171   Возвращает &sca_.u
2172 Возвращает nullptr
```

<a id="sym-1680651"></a>

## boost::json::value::if_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2196 · function

```
std::uint64_t * boost::json::value::if_uint64()
```

AST · строки 2196–2201

```
2198 Если (kind() == json::kind::uint64)
2199   Возвращает &sca_.u
2200 Возвращает nullptr
```

<a id="sym-1680652"></a>

## boost::json::value::if_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2224 · function

```
double const * boost::json::value::if_double() const
```

AST · строки 2224–2229

```
2226 Если (kind() == json::kind::double_)
2227   Возвращает &sca_.d
2228 Возвращает nullptr
```

<a id="sym-1680653"></a>

## boost::json::value::if_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2252 · function

```
double * boost::json::value::if_double()
```

AST · строки 2252–2257

```
2254 Если (kind() == json::kind::double_)
2255   Возвращает &sca_.d
2256 Возвращает nullptr
```

<a id="sym-1680654"></a>

## boost::json::value::if_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2280 · function

```
bool const * boost::json::value::if_bool() const
```

AST · строки 2280–2285

```
2282 Если (kind() == json::kind::bool_)
2283   Возвращает &sca_.b
2284 Возвращает nullptr
```

<a id="sym-1680655"></a>

## boost::json::value::if_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2308 · function

```
bool * boost::json::value::if_bool()
```

AST · строки 2308–2313

```
2310 Если (kind() == json::kind::bool_)
2311   Возвращает &sca_.b
2312 Возвращает nullptr
```

<a id="sym-1680656"></a>

## boost::json::value::to_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2366 · function

```
T boost::json::value::to_number(system::error_code & ec) const
```

AST · строки 2366–2372

```
2368 Объявляет — error e;
2369 Объявляет — auto result = to_number<T>(e);
2370 Вызывает BOOST_JSON_FAIL(ec, e)
2371 Возвращает result
```

<a id="sym-1680657"></a>

## boost::json::value::to_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2383 · function

```
T boost::json::value::to_number(std::error_code & ec) const
```

AST · строки 2383–2389

```
2385 Объявляет — system::error_code jec;
2386 Объявляет — auto result = to_number<T>(jec);
2387 Записывает в ec значение jec
2388 Возвращает result
```

<a id="sym-1680658"></a>

## boost::json::value::try_to_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2437 · function

```
system::result<T> boost::json::value::try_to_number() const
```

AST · строки 2437–2445

```
2439 Объявляет — system::error_code ec;
2440 Объявляет — T result = to_number<T>(ec);
2441 Если ( ec )
2442   Возвращает {system::in_place_error, ec}
2444 Возвращает {system::in_place_value, result}
```

<a id="sym-1680659"></a>

## boost::json::value::to_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2492 · function

```
T boost::json::value::to_number() const
```

AST · строки 2492–2495

```
2494 Возвращает try_to_number<T>().value()
```

<a id="sym-1680660"></a>

## boost::json::value::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2515 · function

```
storage_ptr const & boost::json::value::storage() const
```

AST · строки 2515–2518

```
2517 Возвращает sp_
```

<a id="sym-1680661"></a>

## boost::json::value::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2532 · function

```
allocator_type boost::json::value::get_allocator() const
```

Возвращает результат sp_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2532–2535

```
2534 Возвращает sp_.get()
```

<a id="sym-1680662"></a>

## boost::json::value::try_as_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2566 · prototype

```
BOOST_JSON_DECL system::result<array &> boost::json::value::try_as_array()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 573](symbols-1681.md#sym-1680139)

<a id="sym-1680663"></a>

## boost::json::value::try_as_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2570 · prototype

```
BOOST_JSON_DECL system::result<array const &> boost::json::value::try_as_array() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 573](symbols-1681.md#sym-1680139)

<a id="sym-1680664"></a>

## boost::json::value::try_as_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2600 · prototype

```
BOOST_JSON_DECL system::result<object &> boost::json::value::try_as_object()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 567](symbols-1681.md#sym-1680138)

<a id="sym-1680665"></a>

## boost::json::value::try_as_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2604 · prototype

```
BOOST_JSON_DECL system::result<object const &> boost::json::value::try_as_object() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 567](symbols-1681.md#sym-1680138)

<a id="sym-1680666"></a>

## boost::json::value::try_as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2634 · prototype

```
BOOST_JSON_DECL system::result<string &> boost::json::value::try_as_string()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 579](symbols-1681.md#sym-1680140)

<a id="sym-1680667"></a>

## boost::json::value::try_as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2638 · prototype

```
BOOST_JSON_DECL system::result<string const &> boost::json::value::try_as_string() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 579](symbols-1681.md#sym-1680140)

<a id="sym-1680668"></a>

## boost::json::value::try_as_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2667 · prototype

```
BOOST_JSON_DECL system::result<std::int64_t &> boost::json::value::try_as_int64()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 585](symbols-1681.md#sym-1680141) · [строка 591](symbols-1681.md#sym-1680142)

<a id="sym-1680669"></a>

## boost::json::value::try_as_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2695 · prototype

```
BOOST_JSON_DECL system::result<std::int64_t> boost::json::value::try_as_int64() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 585](symbols-1681.md#sym-1680141) · [строка 591](symbols-1681.md#sym-1680142)

<a id="sym-1680670"></a>

## boost::json::value::try_as_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2723 · prototype

```
BOOST_JSON_DECL system::result<std::uint64_t &> boost::json::value::try_as_uint64()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 597](symbols-1681.md#sym-1680143) · [строка 603](symbols-1681.md#sym-1680144)

<a id="sym-1680671"></a>

## boost::json::value::try_as_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2751 · prototype

```
BOOST_JSON_DECL system::result<std::uint64_t> boost::json::value::try_as_uint64() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 597](symbols-1681.md#sym-1680143) · [строка 603](symbols-1681.md#sym-1680144)

<a id="sym-1680672"></a>

## boost::json::value::try_as_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2779 · prototype

```
BOOST_JSON_DECL system::result<double &> boost::json::value::try_as_double()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 609](symbols-1681.md#sym-1680145) · [строка 615](symbols-1681.md#sym-1680146)

<a id="sym-1680673"></a>

## boost::json::value::try_as_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2807 · prototype

```
BOOST_JSON_DECL system::result<double> boost::json::value::try_as_double() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 609](symbols-1681.md#sym-1680145) · [строка 615](symbols-1681.md#sym-1680146)

<a id="sym-1680674"></a>

## boost::json::value::try_as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2835 · prototype

```
BOOST_JSON_DECL system::result<bool &> boost::json::value::try_as_bool()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 621](symbols-1681.md#sym-1680147) · [строка 627](symbols-1681.md#sym-1680148)

<a id="sym-1680675"></a>

## boost::json::value::try_as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2863 · prototype

```
BOOST_JSON_DECL system::result<bool> boost::json::value::try_as_bool() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 621](symbols-1681.md#sym-1680147) · [строка 627](symbols-1681.md#sym-1680148)

<a id="sym-1680676"></a>

## boost::json::value::try_as_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2891 · prototype

```
BOOST_JSON_DECL system::result<std::nullptr_t> boost::json::value::try_as_null() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680677"></a>

## boost::json::value::as_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2914 · function

```
object & boost::json::value::as_object(source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 2914–2918

```
2916 Объявляет — auto& self = const_cast<value const&>(*this);
2917 Возвращает const_cast<object&>( self.as_object(loc) )
```

<a id="sym-1680678"></a>

## boost::json::value::as_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2921 · function

```
object && boost::json::value::as_object(source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 2921–2924

```
2923 Возвращает std::move( as_object(loc) )
```

<a id="sym-1680679"></a>

## boost::json::value::as_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2928 · prototype

```
BOOST_JSON_DECL object const & boost::json::value::as_object(source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3575](symbols-1681.md#sym-1680713) · [строка 3589](symbols-1681.md#sym-1680715)

<a id="sym-1680680"></a>

## boost::json::value::as_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2950 · function

```
array & boost::json::value::as_array(source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 2950–2954

```
2952 Объявляет — auto& self = const_cast<value const&>(*this);
2953 Возвращает const_cast<array&>( self.as_array(loc) )
```

<a id="sym-1680681"></a>

## boost::json::value::as_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2957 · function

```
array && boost::json::value::as_array(source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 2957–2960

```
2959 Возвращает std::move( as_array(loc) )
```

<a id="sym-1680682"></a>

## boost::json::value::as_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2964 · prototype

```
BOOST_JSON_DECL array const & boost::json::value::as_array(source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3641](symbols-1681.md#sym-1680718) · [строка 3655](symbols-1681.md#sym-1680720)

<a id="sym-1680683"></a>

## boost::json::value::as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 2985 · function

```
string & boost::json::value::as_string(source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 2985–2989

```
2987 Объявляет — auto& self = const_cast<value const&>(*this);
2988 Возвращает const_cast<string&>( self.as_string(loc) )
```

<a id="sym-1680684"></a>

## boost::json::value::as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3010 · function

```
string && boost::json::value::as_string(source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 3010–3013

```
3012 Возвращает std::move( as_string(loc) )
```

<a id="sym-1680685"></a>

## boost::json::value::as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3017 · prototype

```
BOOST_JSON_DECL string const & boost::json::value::as_string(source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680686"></a>

## boost::json::value::as_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3021 · prototype

```
BOOST_JSON_DECL std::int64_t & boost::json::value::as_int64(source_location const & loc=BOOST_CURRENT_LOCATION)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680687"></a>

## boost::json::value::as_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3051 · prototype

```
BOOST_JSON_DECL std::int64_t boost::json::value::as_int64(source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680688"></a>

## boost::json::value::as_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3080 · prototype

```
BOOST_JSON_DECL std::uint64_t & boost::json::value::as_uint64(source_location const & loc=BOOST_CURRENT_LOCATION)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680689"></a>

## boost::json::value::as_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3110 · prototype

```
BOOST_JSON_DECL std::uint64_t boost::json::value::as_uint64(source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680690"></a>

## boost::json::value::as_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3138 · prototype

```
BOOST_JSON_DECL double & boost::json::value::as_double(source_location const & loc=BOOST_CURRENT_LOCATION)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680691"></a>

## boost::json::value::as_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3167 · prototype

```
BOOST_JSON_DECL double boost::json::value::as_double(source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680692"></a>

## boost::json::value::as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3188 · prototype

```
BOOST_JSON_DECL bool & boost::json::value::as_bool(source_location const & loc=BOOST_CURRENT_LOCATION)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680693"></a>

## boost::json::value::as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3209 · prototype

```
BOOST_JSON_DECL bool boost::json::value::as_bool(source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680694"></a>

## boost::json::value::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3232 · function

```
object & boost::json::value::get_object()
```

AST · строки 3232–3236

```
3234 Вызывает BOOST_ASSERT(is_object())
3235 Возвращает obj_
```

<a id="sym-1680695"></a>

## boost::json::value::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3239 · function

```
object && boost::json::value::get_object()
```

AST · строки 3239–3243

```
3241 Вызывает BOOST_ASSERT(is_object())
3242 Возвращает std::move(obj_)
```

<a id="sym-1680696"></a>

## boost::json::value::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3246 · function

```
object const & boost::json::value::get_object() const
```

AST · строки 3246–3250

```
3248 Вызывает BOOST_ASSERT(is_object())
3249 Возвращает obj_
```

<a id="sym-1680697"></a>

## boost::json::value::get_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3272 · function

```
array & boost::json::value::get_array()
```

AST · строки 3272–3276

```
3274 Вызывает BOOST_ASSERT(is_array())
3275 Возвращает arr_
```

<a id="sym-1680698"></a>

## boost::json::value::get_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3279 · function

```
array && boost::json::value::get_array()
```

AST · строки 3279–3283

```
3281 Вызывает BOOST_ASSERT(is_array())
3282 Возвращает std::move(arr_)
```

<a id="sym-1680699"></a>

## boost::json::value::get_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3286 · function

```
array const & boost::json::value::get_array() const
```

AST · строки 3286–3290

```
3288 Вызывает BOOST_ASSERT(is_array())
3289 Возвращает arr_
```

<a id="sym-1680700"></a>

## boost::json::value::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3312 · function

```
string & boost::json::value::get_string()
```

AST · строки 3312–3316

```
3314 Вызывает BOOST_ASSERT(is_string())
3315 Возвращает str_
```

<a id="sym-1680701"></a>

## boost::json::value::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3319 · function

```
string && boost::json::value::get_string()
```

AST · строки 3319–3323

```
3321 Вызывает BOOST_ASSERT(is_string())
3322 Возвращает std::move(str_)
```

<a id="sym-1680702"></a>

## boost::json::value::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3326 · function

```
string const & boost::json::value::get_string() const
```

AST · строки 3326–3330

```
3328 Вызывает BOOST_ASSERT(is_string())
3329 Возвращает str_
```

<a id="sym-1680703"></a>

## boost::json::value::get_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3351 · function

```
std::int64_t & boost::json::value::get_int64()
```

AST · строки 3351–3355

```
3353 Вызывает BOOST_ASSERT(is_int64())
3354 Возвращает sca_.i
```

<a id="sym-1680704"></a>

## boost::json::value::get_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3375 · function

```
std::int64_t boost::json::value::get_int64() const
```

AST · строки 3375–3379

```
3377 Вызывает BOOST_ASSERT(is_int64())
3378 Возвращает sca_.i
```

<a id="sym-1680705"></a>

## boost::json::value::get_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3399 · function

```
std::uint64_t & boost::json::value::get_uint64()
```

AST · строки 3399–3403

```
3401 Вызывает BOOST_ASSERT(is_uint64())
3402 Возвращает sca_.u
```

<a id="sym-1680706"></a>

## boost::json::value::get_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3423 · function

```
std::uint64_t boost::json::value::get_uint64() const
```

AST · строки 3423–3427

```
3425 Вызывает BOOST_ASSERT(is_uint64())
3426 Возвращает sca_.u
```

<a id="sym-1680707"></a>

## boost::json::value::get_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3447 · function

```
double & boost::json::value::get_double()
```

AST · строки 3447–3451

```
3449 Вызывает BOOST_ASSERT(is_double())
3450 Возвращает sca_.d
```

<a id="sym-1680708"></a>

## boost::json::value::get_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3471 · function

```
double boost::json::value::get_double() const
```

AST · строки 3471–3475

```
3473 Вызывает BOOST_ASSERT(is_double())
3474 Возвращает sca_.d
```

<a id="sym-1680709"></a>

## boost::json::value::get_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3495 · function

```
bool & boost::json::value::get_bool()
```

AST · строки 3495–3499

```
3497 Вызывает BOOST_ASSERT(is_bool())
3498 Возвращает sca_.b
```

<a id="sym-1680710"></a>

## boost::json::value::get_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3519 · function

```
bool boost::json::value::get_bool() const
```

AST · строки 3519–3523

```
3521 Вызывает BOOST_ASSERT(is_bool())
3522 Возвращает sca_.b
```

<a id="sym-1680711"></a>

## boost::json::value::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3545 · prototype

```
BOOST_JSON_DECL boost::system::result<value &> boost::json::value::try_at(string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680712"></a>

## boost::json::value::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3549 · prototype

```
BOOST_JSON_DECL boost::system::result<value const &> boost::json::value::try_at(string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680713"></a>

## boost::json::value::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3573 · function

```
value & boost::json::value::at(string_view key,source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 3573–3576

```
3575 Возвращает as_object(loc).at(key, loc)
```

<a id="sym-1680714"></a>

## boost::json::value::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3579 · function

```
value && boost::json::value::at(string_view key,source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 3579–3582

```
3581 Возвращает std::move( as_object(loc) ).at(key, loc)
```

<a id="sym-1680715"></a>

## boost::json::value::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3585 · function

```
value const & boost::json::value::at(string_view key,source_location const & loc=BOOST_CURRENT_LOCATION) const
```

AST · строки 3585–3590

```
3589 Возвращает as_object(loc).at(key, loc)
```

<a id="sym-1680716"></a>

## boost::json::value::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3611 · prototype

```
BOOST_JSON_DECL boost::system::result<value &> boost::json::value::try_at(std::size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680717"></a>

## boost::json::value::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3615 · prototype

```
BOOST_JSON_DECL boost::system::result<value const &> boost::json::value::try_at(std::size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680718"></a>

## boost::json::value::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3639 · function

```
value & boost::json::value::at(std::size_t pos,source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 3639–3642

```
3641 Возвращает as_array(loc).at(pos, loc)
```

<a id="sym-1680719"></a>

## boost::json::value::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3645 · function

```
value && boost::json::value::at(std::size_t pos,source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 3645–3648

```
3647 Возвращает std::move( as_array(loc) ).at(pos, loc)
```

<a id="sym-1680720"></a>

## boost::json::value::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3651 · function

```
value const & boost::json::value::at(std::size_t pos,source_location const & loc=BOOST_CURRENT_LOCATION) const
```

AST · строки 3651–3656

```
3655 Возвращает as_array(loc).at(pos, loc)
```

<a id="sym-1680721"></a>

## boost::json::value::try_at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3680 · prototype

```
BOOST_JSON_DECL system::result<value const &> boost::json::value::try_at_pointer(string_view ptr) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1680.md#sym-1679943)

<a id="sym-1680722"></a>

## boost::json::value::try_at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3704 · prototype

```
BOOST_JSON_DECL system::result<value &> boost::json::value::try_at_pointer(string_view ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1680.md#sym-1679943)

<a id="sym-1680723"></a>

## boost::json::value::at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3733 · prototype

```
BOOST_JSON_DECL value const & boost::json::value::at_pointer(string_view ptr,source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680724"></a>

## boost::json::value::at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3739 · prototype

```
value && boost::json::value::at_pointer(string_view ptr,source_location const & loc=BOOST_CURRENT_LOCATION)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680099)

<a id="sym-1680725"></a>

## boost::json::value::at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3745 · prototype

```
value & boost::json::value::at_pointer(string_view ptr,source_location const & loc=BOOST_CURRENT_LOCATION)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680098)

<a id="sym-1680726"></a>

## boost::json::value::find_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3774 · prototype

```
BOOST_JSON_DECL value const * boost::json::value::find_pointer(string_view ptr,system::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680727"></a>

## boost::json::value::find_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3778 · prototype

```
BOOST_JSON_DECL value * boost::json::value::find_pointer(string_view ptr,system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680728"></a>

## boost::json::value::find_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3782 · prototype

```
BOOST_JSON_DECL value const * boost::json::value::find_pointer(string_view ptr,std::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680729"></a>

## boost::json::value::find_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3786 · prototype

```
BOOST_JSON_DECL value * boost::json::value::find_pointer(string_view ptr,std::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680730"></a>

## boost::json::value::try_set_at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3852 · prototype

```
BOOST_JSON_DECL system::result<value &> boost::json::value::try_set_at_pointer(string_view sv,value_ref ref,set_pointer_options const & opts={} )
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 520](symbols-1680.md#sym-1679959)

<a id="sym-1680731"></a>

## boost::json::value::set_at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3916 · prototype

```
BOOST_JSON_DECL value & boost::json::value::set_at_pointer(string_view sv,value_ref ref,set_pointer_options const & opts={} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1680732"></a>

## boost::json::value::set_at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3984 · prototype

```
BOOST_JSON_DECL value * boost::json::value::set_at_pointer(string_view sv,value_ref ref,system::error_code & ec,set_pointer_options const & opts={} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1680733"></a>

## boost::json::value::set_at_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 3992 · prototype

```
BOOST_JSON_DECL value * boost::json::value::set_at_pointer(string_view sv,value_ref ref,std::error_code & ec,set_pointer_options const & opts={} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1680734"></a>

## boost::json::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4019 · function

```
bool boost::json::operator ==(value const & lhs,value const & rhs)
```

Возвращает результат lhs.equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4019–4024

```
4023 Возвращает lhs.equal(rhs)
```

<a id="sym-1680735"></a>

## boost::json::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4043 · function

```
bool boost::json::operator !=(value const & lhs,value const & rhs)
```

AST · строки 4043–4048

```
4047 Возвращает ! (lhs == rhs)
```

<a id="sym-1680736"></a>

## boost::json::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4134 · function

```
std::size_t boost::json::hash_value(T const & jv)
```

Возвращает результат detail::hash_value_impl с аргументами jv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4134–4143

```
4142 Возвращает detail::hash_value_impl(jv)
```

<a id="sym-1680737"></a>

## boost::json::value::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4148 · function

```
void boost::json::value::relocate(value * dest,value const & src)
```

AST · строки 4148–4156

```
4152 Вызывает std::memcpy( static_cast<void*>(dest), &src, sizeof(src))
```

<a id="sym-1680738"></a>

## boost::json::value::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4160 · prototype

```
BOOST_JSON_DECL storage_ptr boost::json::value::destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680739"></a>

## boost::json::value::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4164 · prototype

```
BOOST_JSON_DECL bool boost::json::value::equal(value const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680740"></a>

## boost::json::value::to_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4168 · function

```
auto boost::json::value::to_number(error & e) const
```

AST · строки 4168–4215

```
4174 Если (sca_.k == json::kind::int64)
4176   Объявляет — auto const i = sca_.i;
4177   Если ( i >= (std::numeric_limits<T>::min)() && i <= (std::numeric_limits<T>::max)())
4180     Записывает в e значение {}
4181     Возвращает static_cast<T>(i)
4183   Записывает в e значение error::not_exact
4185 Иначе
4185   Если (sca_.k == json::kind::uint64)
4187     Объявляет — auto const u = sca_.u;
4188     Если (u <= static_cast<std::uint64_t>(( std::numeric_limits<T>::max)()))
4191       Записывает в e значение {}
4192       Возвращает static_cast<T>(u)
4194     Записывает в e значение error::not_exact
4196   Иначе
4196     Если (sca_.k == json::kind::double_)
4198       Объявляет — auto const d = sca_.d;
4199       Если ( d >= static_cast<double>( (detail::to_number_limit<T>::min)()) && d <= static_cast<double>( (detail::to_number_limit<T>::max)()) && static_cast<T>(d) == d)
4205         Записывает в e значение {}
4206         Возвращает static_cast<T>(d)
4208       Записывает в e значение error::not_exact
4210     Иначе
4212       Записывает в e значение error::not_number
4214 Возвращает T{}
```

<a id="sym-1680741"></a>

## boost::json::value::to_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4219 · function

```
auto boost::json::value::to_number(error & e) const
```

AST · строки 4219–4263

```
4225 Если (sca_.k == json::kind::int64)
4227   Объявляет — auto const i = sca_.i;
4228   Если ( i >= 0 && static_cast<std::uint64_t>(i) <= (std::numeric_limits<T>::max)())
4231     Записывает в e значение {}
4232     Возвращает static_cast<T>(i)
4234   Записывает в e значение error::not_exact
4236 Иначе
4236   Если (sca_.k == json::kind::uint64)
4238     Объявляет — auto const u = sca_.u;
4239     Если (u <= (std::numeric_limits<T>::max)())
4241       Записывает в e значение {}
4242       Возвращает static_cast<T>(u)
4244     Записывает в e значение error::not_exact
4246   Иначе
4246     Если (sca_.k == json::kind::double_)
4248       Объявляет — auto const d = sca_.d;
4249       Если ( d >= 0 && d <= (detail::to_number_limit<T>::max)() && static_cast<T>(d) == d)
4253         Записывает в e значение {}
4254         Возвращает static_cast<T>(d)
4256       Записывает в e значение error::not_exact
4258     Иначе
4260       Записывает в e значение error::not_number
4262 Возвращает T{}
```

<a id="sym-1680742"></a>

## boost::json::value::to_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4267 · function

```
auto boost::json::value::to_number(error & e) const
```

AST · строки 4267–4289

```
4272 Если (sca_.k == json::kind::int64)
4274   Записывает в e значение {}
4275   Возвращает static_cast<T>(sca_.i)
4277 Если (sca_.k == json::kind::uint64)
4279   Записывает в e значение {}
4280   Возвращает static_cast<T>(sca_.u)
4282 Если (sca_.k == json::kind::double_)
4284   Записывает в e значение {}
4285   Возвращает static_cast<T>(sca_.d)
4287 Записывает в e значение error::not_number
4288 Возвращает {}
```

<a id="sym-1680743"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4319 · prototype

```
boost::json::key_value_pair::key_value_pair(pilfered<json::value> k,pilfered<json::value> v)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680159)

<a id="sym-1680744"></a>

## boost::json::key_value_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4326 · prototype

```
key_value_pair & boost::json::key_value_pair::operator =(key_value_pair const &)
```

Явное объявление · строки 4326–4326

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1680745"></a>

## boost::json::key_value_pair::~key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4333 · function

```
boost::json::key_value_pair::~key_value_pair()
```

AST · строки 4333–4342

```
4335 Объявляет — auto const& sp = value_.storage();
4336 Если (sp.is_not_shared_and_deallocate_is_trivial())
4337   Завершает вызов без значения
4338 Если (key_ == empty_)
4339   Завершает вызов без значения
4340 Вызывает sp->deallocate(const_cast<char*>(key_), len_ + 1, alignof(char))
```

<a id="sym-1680746"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4356 · function

```
boost::json::key_value_pair::key_value_pair(key_value_pair const & other)
```

AST · строки 4356–4361

```
4358 Инициализирует — : key_value_pair(other, other.storage())
4360 Пустое тело функции.
```

<a id="sym-1680747"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4379 · prototype

```
BOOST_JSON_DECL boost::json::key_value_pair::key_value_pair(key_value_pair const & other,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680748"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4403 · function

```
boost::json::key_value_pair::key_value_pair(key_value_pair && other)
```

AST · строки 4403–4411

```
4405 Инициализирует — : value_(std::move(other.value_)) , key_(detail::exchange( other.key_, empty_)) , len_(detail::exchange( other.len_, 0))
4410 Пустое тело функции.
```

<a id="sym-1680749"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4435 · function

```
boost::json::key_value_pair::key_value_pair(pilfered<key_value_pair> other)
```

AST · строки 4435–4443

```
4437 Инициализирует — : value_(pilfer(other.get().value_)) , key_(detail::exchange( other.get().key_, empty_)) , len_(detail::exchange( other.get().len_, 0))
4442 Пустое тело функции.
```

<a id="sym-1680750"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4460 · function

```
boost::json::key_value_pair::key_value_pair(string_view key,Args &&...args)
```

AST с фрагментами · строки 4460–4478

```
4463 Инициализирует — : value_(std::forward<Args>(args)...)
4465 Если (key.size() > string::max_size())
4467   Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
4468   Вызывает detail::throw_system_error( error::key_too_large, &loc )
4470 Объявляет — auto s = reinterpret_cast< char*>(value_.storage()-> allocate(key.size() + 1, alignof(char)));
4473 Вызывает std::memcpy(s, key.data(), key.size())
4474 Записывает в s[key.size()] значение 0
4475 Записывает в key_ значение s
4476 Записывает в len_ значение static_cast< std::uint32_t>(key.size())
```

<a id="sym-1680751"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4497 · function

```
boost::json::key_value_pair::key_value_pair(std::pair<string_view,json::value> const & p,storage_ptr sp={})
```

AST · строки 4497–4507

```
4502 Инициализирует — : key_value_pair( p.first, p.second, std::move(sp))
4506 Пустое тело функции.
```

<a id="sym-1680752"></a>

## boost::json::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4526 · function

```
boost::json::key_value_pair::key_value_pair(std::pair<string_view,json::value> && p,storage_ptr sp={})
```

AST · строки 4526–4536

```
4531 Инициализирует — : key_value_pair( p.first, std::move(p).second, std::move(sp))
4535 Пустое тело функции.
```

<a id="sym-1680753"></a>

## boost::json::key_value_pair::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4550 · function

```
storage_ptr const & boost::json::key_value_pair::storage() const
```

Возвращает результат value_.storage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4550–4553

```
4552 Возвращает value_.storage()
```

<a id="sym-1680754"></a>

## boost::json::key_value_pair::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4567 · function

```
string_view const boost::json::key_value_pair::key() const
```

AST · строки 4567–4570

```
4569 Возвращает { key_, len_ }
```

<a id="sym-1680755"></a>

## boost::json::key_value_pair::key_c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4581 · function

```
char const * boost::json::key_value_pair::key_c_str() const
```

AST · строки 4581–4584

```
4583 Возвращает key_
```

<a id="sym-1680756"></a>

## boost::json::key_value_pair::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4596 · function

```
json::value const & boost::json::key_value_pair::value() const
```

AST · строки 4596–4599

```
4598 Возвращает value_
```

<a id="sym-1680757"></a>

## boost::json::key_value_pair::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4602 · function

```
json::value && boost::json::key_value_pair::value()
```

AST · строки 4602–4605

```
4604 Возвращает std::move( value() )
```

<a id="sym-1680758"></a>

## boost::json::key_value_pair::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4608 · function

```
json::value & boost::json::key_value_pair::value()
```

AST · строки 4608–4611

```
4610 Возвращает value_
```

<a id="sym-1680759"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4678 · prototype

```
__see_below__ boost::json::get(T && kvp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680760"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4684 · function

```
auto boost::json::get(key_value_pair const &)
```

AST · строки 4684–4691

```
4689 Операция — static_assert(I == 0, "key_value_pair index out of range");
```

<a id="sym-1680761"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4695 · function

```
auto boost::json::get(key_value_pair &)
```

AST · строки 4695–4702

```
4700 Операция — static_assert(I == 0, "key_value_pair index out of range");
```

<a id="sym-1680762"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4706 · function

```
auto boost::json::get(key_value_pair &&)
```

AST · строки 4706–4713

```
4711 Операция — static_assert(I == 0, "key_value_pair index out of range");
```

<a id="sym-1680763"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4720 · function

```
string_view const boost::json::get(key_value_pair const & kvp)
```

Возвращает результат kvp.key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4720–4723

```
4722 Возвращает kvp.key()
```

<a id="sym-1680764"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4730 · function

```
string_view const boost::json::get(key_value_pair & kvp)
```

Возвращает результат kvp.key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4730–4733

```
4732 Возвращает kvp.key()
```

<a id="sym-1680765"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4740 · function

```
string_view const boost::json::get(key_value_pair && kvp)
```

Возвращает результат kvp.key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4740–4743

```
4742 Возвращает kvp.key()
```

<a id="sym-1680766"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4750 · function

```
value const & boost::json::get(key_value_pair const & kvp)
```

Возвращает результат kvp.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4750–4753

```
4752 Возвращает kvp.value()
```

<a id="sym-1680767"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4760 · function

```
value & boost::json::get(key_value_pair & kvp)
```

Возвращает результат kvp.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4760–4763

```
4762 Возвращает kvp.value()
```

<a id="sym-1680768"></a>

## boost::json::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4770 · function

```
value && boost::json::get(key_value_pair && kvp)
```

AST · строки 4770–4773

```
4772 Возвращает std::move(kvp.value())
```

<a id="sym-1680769"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value.hpp, строка 4832 · prototype

```
BOOST_JSON_DECL std::size_t std::hash::operator ()(::boost::json::value const & jv) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680770"></a>

## boost::json::value_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_from.hpp, строка 81 · function

```
void boost::json::value_from(T && t,Context const & ctx,value & jv)
```

AST · строки 81–91

```
86 Операция — using bare_T = detail::remove_cvref<T>;
87 Вызывает BOOST_STATIC_ASSERT(detail::conversion_round_trips< Context, bare_T, detail::value_from_conversion>::value)
89 Операция — using cat = detail::value_from_category<Context, bare_T>;
90 Вызывает detail::value_from_impl( cat(), jv, std::forward<T>(t), ctx )
```

<a id="sym-1680771"></a>

## boost::json::value_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_from.hpp, строка 166 · function

```
boost::json::value_from(T && t,Context const & ctx,storage_ptr sp={})
```

AST · строки 166–174

```
171 Объявляет — value jv(std::move(sp));
172 Вызывает value_from( static_cast<T&&>(t), ctx, jv )
173 Возвращает jv
```

<a id="sym-1680772"></a>

## boost::json::value_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_from.hpp, строка 214 · function

```
void boost::json::value_from(T && t,value & jv)
```

AST · строки 214–219

```
218 Вызывает value_from( static_cast<T&&>(t), detail::no_context(), jv )
```

<a id="sym-1680773"></a>

## boost::json::value_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_from.hpp, строка 268 · function

```
value boost::json::value_from(T && t,storage_ptr sp={})
```

AST · строки 268–274

```
272 Возвращает value_from( static_cast<T&&>(t), detail::no_context(), std::move(sp) )
```

<a id="sym-1680774"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 136 · function

```
boost::json::value_ref::arg_type::arg_type()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1680775"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 137 · function

```
boost::json::value_ref::arg_type::arg_type(string_view t)
```

AST · строки 137–137

```
137 Инициализирует — : str_(t)
137 Пустое тело функции.
```

<a id="sym-1680776"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 138 · function

```
boost::json::value_ref::arg_type::arg_type(init_list t)
```

AST · строки 138–138

```
138 Инициализирует — : init_list_(t)
138 Пустое тело функции.
```

<a id="sym-1680777"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 139 · function

```
boost::json::value_ref::arg_type::arg_type(signed char t)
```

AST · строки 139–139

```
139 Инициализирует — : schar_(t)
139 Пустое тело функции.
```

<a id="sym-1680778"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 140 · function

```
boost::json::value_ref::arg_type::arg_type(short t)
```

AST · строки 140–140

```
140 Инициализирует — : short_(t)
140 Пустое тело функции.
```

<a id="sym-1680779"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 141 · function

```
boost::json::value_ref::arg_type::arg_type(int t)
```

AST · строки 141–141

```
141 Инициализирует — : int_(t)
141 Пустое тело функции.
```

<a id="sym-1680780"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 142 · function

```
boost::json::value_ref::arg_type::arg_type(long t)
```

AST · строки 142–142

```
142 Инициализирует — : long_(t)
142 Пустое тело функции.
```

<a id="sym-1680781"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 143 · function

```
boost::json::value_ref::arg_type::arg_type(long long t)
```

AST · строки 143–143

```
143 Инициализирует — : long_long_(t)
143 Пустое тело функции.
```

<a id="sym-1680782"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 144 · function

```
boost::json::value_ref::arg_type::arg_type(unsigned char t)
```

AST · строки 144–144

```
144 Инициализирует — : uchar_(t)
144 Пустое тело функции.
```

<a id="sym-1680783"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 145 · function

```
boost::json::value_ref::arg_type::arg_type(unsigned short t)
```

AST · строки 145–145

```
145 Инициализирует — : ushort_(t)
145 Пустое тело функции.
```

<a id="sym-1680784"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 146 · function

```
boost::json::value_ref::arg_type::arg_type(unsigned int t)
```

AST · строки 146–146

```
146 Инициализирует — : uint_(t)
146 Пустое тело функции.
```

<a id="sym-1680785"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 147 · function

```
boost::json::value_ref::arg_type::arg_type(unsigned long t)
```

AST · строки 147–147

```
147 Инициализирует — : ulong_(t)
147 Пустое тело функции.
```

<a id="sym-1680786"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 148 · function

```
boost::json::value_ref::arg_type::arg_type(unsigned long long t)
```

AST · строки 148–148

```
148 Инициализирует — : ulong_long_(t)
148 Пустое тело функции.
```

<a id="sym-1680787"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 149 · function

```
boost::json::value_ref::arg_type::arg_type(float t)
```

AST · строки 149–149

```
149 Инициализирует — : float_(t)
149 Пустое тело функции.
```

<a id="sym-1680788"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 150 · function

```
boost::json::value_ref::arg_type::arg_type(double t)
```

AST · строки 150–150

```
150 Инициализирует — : double_(t)
150 Пустое тело функции.
```

<a id="sym-1680789"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 151 · function

```
boost::json::value_ref::arg_type::arg_type(bool t)
```

AST · строки 151–151

```
151 Инициализирует — : bool_(t)
151 Пустое тело функции.
```

<a id="sym-1680790"></a>

## boost::json::value_ref::arg_type::arg_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 152 · function

```
boost::json::value_ref::arg_type::arg_type(std::nullptr_t)
```

AST · строки 152–152

```
152 Инициализирует — : nullptr_()
152 Пустое тело функции.
```

<a id="sym-1680791"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 169 · prototype

```
boost::json::value_ref::value_ref(value_ref const &)
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1680792"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 173 · prototype

```
boost::json::value_ref::value_ref(value_ref &&)
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1680793"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 178 · prototype

```
boost::json::value_ref::value_ref(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680794"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 187 · function

```
boost::json::value_ref::value_ref(T const & t)
```

AST · строки 187–193

```
189 Инициализирует — : arg_(string_view(t)) , what_(what::str)
191 Пустое тело функции.
```

<a id="sym-1680795"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 198 · function

```
boost::json::value_ref::value_ref(T const & t,typename std::enable_if<!std::is_constructible<string_view,T>::value &&!std::is_same<bool,T>::value>::type * =0)
```

AST · строки 198–211

```
208 Инициализирует — : cf_{&from_const<T>, &t} , what_(what::cfunc)
210 Пустое тело функции.
```

<a id="sym-1680796"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 215 · function

```
boost::json::value_ref::value_ref(T && t,typename std::enable_if<(!std::is_constructible<string_view,T>::value||std::is_same<string,T>::value)&&!std::is_same<bool,detail::remove_cvref<T>>::value && std::is_same<T,detail::remove_cvref<T>>::value>::type * =0)
```

Границы Ctags · строки 215–233

```
232 Пустое тело функции.
```

<a id="sym-1680797"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 237 · prototype

```
boost::json::value_ref::value_ref(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680798"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 244 · function

```
boost::json::value_ref::value_ref(T b)
```

AST · строки 244–250

```
246 Инициализирует — : arg_(b) , cf_{&from_builtin<bool>, &arg_.bool_} , what_(what::cfunc)
249 Пустое тело функции.
```

<a id="sym-1680799"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 254 · function

```
boost::json::value_ref::value_ref(std::initializer_list<value_ref> t)
```

AST · строки 254–260

```
257 Инициализирует — : arg_(t) , what_(what::ini)
259 Пустое тело функции.
```

<a id="sym-1680800"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 263 · function

```
boost::json::value_ref::value_ref(signed char t)
```

AST · строки 263–268

```
264 Инициализирует — : arg_(t) , cf_{&from_builtin<signed char>, &arg_.schar_} , what_(what::cfunc)
267 Пустое тело функции.
```

<a id="sym-1680801"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 271 · function

```
boost::json::value_ref::value_ref(short t)
```

AST · строки 271–276

```
272 Инициализирует — : arg_(t) , cf_{&from_builtin<short>, &arg_.short_} , what_(what::cfunc)
275 Пустое тело функции.
```

<a id="sym-1680802"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 279 · function

```
boost::json::value_ref::value_ref(int t)
```

AST · строки 279–284

```
280 Инициализирует — : arg_(t) , cf_{&from_builtin<int>, &arg_.int_} , what_(what::cfunc)
283 Пустое тело функции.
```

<a id="sym-1680803"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 287 · function

```
boost::json::value_ref::value_ref(long t)
```

AST · строки 287–293

```
288 Инициализирует — : arg_(t) , cf_{&from_builtin< long>, &arg_.long_} , what_(what::cfunc)
292 Пустое тело функции.
```

<a id="sym-1680804"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 296 · function

```
boost::json::value_ref::value_ref(long long t)
```

AST · строки 296–302

```
297 Инициализирует — : arg_(t) , cf_{&from_builtin< long long>, &arg_.long_long_} , what_(what::cfunc)
301 Пустое тело функции.
```

<a id="sym-1680805"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 305 · function

```
boost::json::value_ref::value_ref(unsigned char t)
```

AST · строки 305–311

```
306 Инициализирует — : arg_(t) , cf_{&from_builtin< unsigned char>, &arg_.uchar_} , what_(what::cfunc)
310 Пустое тело функции.
```

<a id="sym-1680806"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 314 · function

```
boost::json::value_ref::value_ref(unsigned short t)
```

AST · строки 314–320

```
315 Инициализирует — : arg_(t) , cf_{&from_builtin< unsigned short>, &arg_.ushort_} , what_(what::cfunc)
319 Пустое тело функции.
```

<a id="sym-1680807"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 323 · function

```
boost::json::value_ref::value_ref(unsigned int t)
```

AST · строки 323–329

```
324 Инициализирует — : arg_(t) , cf_{&from_builtin< unsigned int>, &arg_.uint_} , what_(what::cfunc)
328 Пустое тело функции.
```

<a id="sym-1680808"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 332 · function

```
boost::json::value_ref::value_ref(unsigned long t)
```

AST · строки 332–338

```
333 Инициализирует — : arg_(t) , cf_{&from_builtin< unsigned long>, &arg_.ulong_} , what_(what::cfunc)
337 Пустое тело функции.
```

<a id="sym-1680809"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 341 · function

```
boost::json::value_ref::value_ref(unsigned long long t)
```

AST · строки 341–347

```
342 Инициализирует — : arg_(t) , cf_{&from_builtin< unsigned long long>, &arg_.ulong_long_} , what_(what::cfunc)
346 Пустое тело функции.
```

<a id="sym-1680810"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 350 · function

```
boost::json::value_ref::value_ref(float t)
```

AST · строки 350–356

```
351 Инициализирует — : arg_(t) , cf_{&from_builtin< float>, &arg_.float_} , what_(what::cfunc)
355 Пустое тело функции.
```

<a id="sym-1680811"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 359 · function

```
boost::json::value_ref::value_ref(double t)
```

AST · строки 359–365

```
360 Инициализирует — : arg_(t) , cf_{&from_builtin< double>, &arg_.double_} , what_(what::cfunc)
364 Пустое тело функции.
```

<a id="sym-1680812"></a>

## boost::json::value_ref::value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 368 · function

```
boost::json::value_ref::value_ref(std::nullptr_t)
```

AST · строки 368–374

```
369 Инициализирует — : arg_(nullptr) , cf_{&from_builtin< std::nullptr_t>, &arg_.nullptr_} , what_(what::cfunc)
373 Пустое тело функции.
```

<a id="sym-1680813"></a>

## boost::json::value_ref::operator value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 386 · prototype

```
BOOST_JSON_DECL boost::json::value_ref::operator value() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1680814"></a>

## boost::json::value_ref::from_builtin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 393 · prototype

```
value boost::json::value_ref::from_builtin(void const * p,storage_ptr sp)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680163)

<a id="sym-1680815"></a>

## boost::json::value_ref::from_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 400 · prototype

```
value boost::json::value_ref::from_const(void const * p,storage_ptr sp)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680164)

<a id="sym-1680816"></a>

## boost::json::value_ref::from_rvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 407 · prototype

```
value boost::json::value_ref::from_rvalue(void * p,storage_ptr sp)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680165)

<a id="sym-1680817"></a>

## boost::json::value_ref::from_init_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 414 · prototype

```
BOOST_JSON_DECL value boost::json::value_ref::from_init_list(void const * p,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680818"></a>

## boost::json::value_ref::is_key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 420 · prototype

```
bool boost::json::value_ref::is_key_value_pair() const
```

[Разбор связанной реализации](symbols-1681.md#sym-1680168)

<a id="sym-1680819"></a>

## boost::json::value_ref::maybe_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 425 · prototype

```
bool boost::json::value_ref::maybe_object(std::initializer_list<value_ref> init)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680169)

<a id="sym-1680820"></a>

## boost::json::value_ref::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 431 · prototype

```
string_view boost::json::value_ref::get_string() const
```

[Разбор связанной реализации](symbols-1681.md#sym-1680170)

<a id="sym-1680821"></a>

## boost::json::value_ref::make_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 435 · prototype

```
BOOST_JSON_DECL value boost::json::value_ref::make_value(storage_ptr sp) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 24](symbols-1681.md#sym-1680166) · [строка 33](symbols-1681.md#sym-1680167)

<a id="sym-1680822"></a>

## boost::json::value_ref::make_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 441 · prototype

```
BOOST_JSON_DECL value boost::json::value_ref::make_value(std::initializer_list<value_ref> init,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 24](symbols-1681.md#sym-1680166) · [строка 33](symbols-1681.md#sym-1680167)

<a id="sym-1680823"></a>

## boost::json::value_ref::make_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 449 · prototype

```
BOOST_JSON_DECL object boost::json::value_ref::make_object(std::initializer_list<value_ref> init,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-1681.md#sym-1680172)

<a id="sym-1680824"></a>

## boost::json::value_ref::make_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 456 · prototype

```
BOOST_JSON_DECL array boost::json::value_ref::make_array(std::initializer_list<value_ref> init,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 121](symbols-1681.md#sym-1680172)

<a id="sym-1680825"></a>

## boost::json::value_ref::write_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_ref.hpp, строка 464 · prototype

```
BOOST_JSON_DECL void boost::json::value_ref::write_array(value * dest,std::initializer_list<value_ref> init,storage_ptr const & sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680826"></a>

## boost::json::value_stack::stack::~stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 131 · prototype

```
boost::json::value_stack::stack::~stack()
```

[Разбор связанной реализации](symbols-1681.md#sym-1680177)

<a id="sym-1680827"></a>

## boost::json::value_stack::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 132 · prototype

```
boost::json::value_stack::stack::stack(storage_ptr sp,void * temp,std::size_t size)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680178)

<a id="sym-1680828"></a>

## boost::json::value_stack::stack::run_dtors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 135 · prototype

```
void boost::json::value_stack::stack::run_dtors(bool b)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680179)

<a id="sym-1680829"></a>

## boost::json::value_stack::stack::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 136 · prototype

```
std::size_t boost::json::value_stack::stack::size() const
```

[Разбор связанной реализации](symbols-1681.md#sym-1680180)

<a id="sym-1680830"></a>

## boost::json::value_stack::stack::has_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 137 · prototype

```
bool boost::json::value_stack::stack::has_chars()
```

[Разбор связанной реализации](symbols-1681.md#sym-1680181)

<a id="sym-1680831"></a>

## boost::json::value_stack::stack::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 139 · prototype

```
void boost::json::value_stack::stack::clear()
```

[Разбор связанной реализации](symbols-1681.md#sym-1680182)

<a id="sym-1680832"></a>

## boost::json::value_stack::stack::maybe_grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 140 · prototype

```
void boost::json::value_stack::stack::maybe_grow()
```

[Разбор связанной реализации](symbols-1681.md#sym-1680183)

<a id="sym-1680833"></a>

## boost::json::value_stack::stack::grow_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 141 · prototype

```
void boost::json::value_stack::stack::grow_one()
```

[Разбор связанной реализации](symbols-1681.md#sym-1680184)

<a id="sym-1680834"></a>

## boost::json::value_stack::stack::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 142 · prototype

```
void boost::json::value_stack::stack::grow(std::size_t nchars)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680185)

<a id="sym-1680835"></a>

## boost::json::value_stack::stack::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 144 · prototype

```
void boost::json::value_stack::stack::append(string_view s)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680186)

<a id="sym-1680836"></a>

## boost::json::value_stack::stack::release_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 145 · prototype

```
string_view boost::json::value_stack::stack::release_string()
```

[Разбор связанной реализации](symbols-1681.md#sym-1680187)

<a id="sym-1680837"></a>

## boost::json::value_stack::stack::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 146 · prototype

```
value * boost::json::value_stack::stack::release(std::size_t n)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680188)

<a id="sym-1680838"></a>

## boost::json::value_stack::stack::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 147 · prototype

```
value & boost::json::value_stack::stack::push(Args &&...args)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680189)

<a id="sym-1680839"></a>

## boost::json::value_stack::stack::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 148 · prototype

```
void boost::json::value_stack::stack::exchange(Unchecked && u)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680190)

<a id="sym-1680840"></a>

## boost::json::value_stack::value_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 156 · prototype

```
boost::json::value_stack::value_stack(value_stack const &)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1680841"></a>

## boost::json::value_stack::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 160 · prototype

```
value_stack & boost::json::value_stack::operator =(value_stack const &)
```

Явное объявление · строки 160–160

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1680842"></a>

## boost::json::value_stack::~value_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 175 · prototype

```
BOOST_JSON_DECL boost::json::value_stack::~value_stack()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680843"></a>

## boost::json::value_stack::value_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 201 · prototype

```
BOOST_JSON_DECL boost::json::value_stack::value_stack(storage_ptr sp={},unsigned char * temp_buffer=nullptr,std::size_t temp_size=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680844"></a>

## boost::json::value_stack::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 225 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::reset(storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1680845"></a>

## boost::json::value_stack::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 246 · prototype

```
BOOST_JSON_DECL value boost::json::value_stack::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680846"></a>

## boost::json::value_stack::push_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 293 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_array(std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680847"></a>

## boost::json::value_stack::push_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 351 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_object(std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680848"></a>

## boost::json::value_stack::push_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 377 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_chars(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680849"></a>

## boost::json::value_stack::push_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 397 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_key(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680850"></a>

## boost::json::value_stack::push_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 417 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_string(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680851"></a>

## boost::json::value_stack::push_int64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 433 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_int64(int64_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680852"></a>

## boost::json::value_stack::push_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 449 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_uint64(uint64_t u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680853"></a>

## boost::json::value_stack::push_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 465 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_double(double d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680854"></a>

## boost::json::value_stack::push_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 481 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_bool(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680855"></a>

## boost::json::value_stack::push_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_stack.hpp, строка 495 · prototype

```
BOOST_JSON_DECL void boost::json::value_stack::push_null()
```

Реализация для этой записи пока не установлена.

<a id="sym-1680856"></a>

## boost::json::value_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_to.hpp, строка 89 · function

```
T boost::json::value_to(value const & jv,Context const & ctx)
```

AST · строки 89–97

```
91 Вызывает BOOST_STATIC_ASSERT(! std::is_reference<T>::value)
92 Операция — using bare_T = detail::remove_cvref<T>;
93 Вызывает BOOST_STATIC_ASSERT(detail::conversion_round_trips< Context, bare_T, detail::value_to_conversion>::value)
95 Операция — using cat = detail::value_to_category<Context, bare_T>;
96 Возвращает detail::value_to_impl( cat(), value_to_tag<bare_T>(), jv, ctx )
```

<a id="sym-1680857"></a>

## boost::json::value_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_to.hpp, строка 146 · function

```
T boost::json::value_to(const value & jv)
```

AST · строки 146–149

```
148 Возвращает value_to<T>( jv, detail::no_context() )
```

<a id="sym-1680858"></a>

## boost::json::try_value_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_to.hpp, строка 223 · function

```
result_for<T,value>::type boost::json::try_value_to(value const & jv,Context const & ctx)
```

AST · строки 223–232

```
225 Вызывает BOOST_STATIC_ASSERT(! std::is_reference<T>::value)
226 Операция — using bare_T = detail::remove_cvref<T>;
227 Вызывает BOOST_STATIC_ASSERT(detail::conversion_round_trips< Context, bare_T, detail::value_to_conversion>::value)
229 Операция — using cat = detail::value_to_category<Context, bare_T>;
230 Возвращает detail::value_to_impl( cat(), try_value_to_tag<bare_T>(), jv, ctx )
```

<a id="sym-1680859"></a>

## boost::json::try_value_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_to.hpp, строка 283 · function

```
result_for<T,value>::type boost::json::try_value_to(const value & jv)
```

AST · строки 283–286

```
285 Возвращает try_value_to<T>( jv, detail::no_context() )
```

<a id="sym-1680860"></a>

## boost::json::value_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/value_to.hpp, строка 304 · prototype

```
T boost::json::value_to(U const & jv)
```

Явное объявление · строки 304–304

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1680861"></a>

## boost::json::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/visit.hpp, строка 49 · prototype

```
decltype(static_cast<Visitor &&> (v)(std::declval<std::nullptr_t &> ())) boost::json::visit(Visitor && v,value & jv)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680207)

<a id="sym-1680862"></a>

## boost::json::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/visit.hpp, строка 82 · prototype

```
decltype(static_cast<Visitor &&> (v)(std::declval<std::nullptr_t const &> ())) boost::json::visit(Visitor && v,value const & jv)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680208)

<a id="sym-1680863"></a>

## boost::json::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/visit.hpp, строка 115 · prototype

```
decltype(static_cast<Visitor &&> (v)(std::declval<std::nullptr_t &&> ())) boost::json::visit(Visitor && v,value && jv)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680209)

<a id="sym-1680864"></a>

## boost::lambda::ll::for_each::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 38 · function

```
C boost::lambda::ll::for_each::operator ()(A a,A b,C c) const
```

AST · строки 38–39

```
39 Возвращает ::std::for_each(a, b, c)
```

<a id="sym-1680865"></a>

## boost::lambda::ll::find::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 55 · function

```
A boost::lambda::ll::find::operator ()(A a,A b,const C & c) const
```

AST · строки 55–56

```
56 Возвращает ::std::find(a, b, c)
```

<a id="sym-1680866"></a>

## boost::lambda::ll::find_if::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 73 · function

```
A boost::lambda::ll::find_if::operator ()(A a,A b,C c) const
```

AST · строки 73–74

```
74 Возвращает ::std::find_if(a, b, c)
```

<a id="sym-1680867"></a>

## boost::lambda::ll::find_end::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 90 · function

```
A boost::lambda::ll::find_end::operator ()(A a,A b,C c,C d) const
```

AST · строки 90–91

```
91 Возвращает ::std::find_end(a, b, c, d)
```

<a id="sym-1680868"></a>

## boost::lambda::ll::find_end::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 95 · function

```
A boost::lambda::ll::find_end::operator ()(A a,A b,C c,C d,E e) const
```

AST · строки 95–96

```
96 Возвращает ::std::find_end(a, b, c, d, e)
```

<a id="sym-1680869"></a>

## boost::lambda::ll::find_first_of::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 113 · function

```
A boost::lambda::ll::find_first_of::operator ()(A a,A b,C c,C d) const
```

AST · строки 113–114

```
114 Возвращает ::std::find_first_of(a, b, c, d)
```

<a id="sym-1680870"></a>

## boost::lambda::ll::find_first_of::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 118 · function

```
A boost::lambda::ll::find_first_of::operator ()(A a,A b,C c,C d,E e) const
```

AST · строки 118–119

```
119 Возвращает ::std::find_first_of(a, b, c, d, e)
```

<a id="sym-1680871"></a>

## boost::lambda::ll::adjacent_find::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 136 · function

```
A boost::lambda::ll::adjacent_find::operator ()(A a,A b) const
```

AST · строки 136–137

```
137 Возвращает ::std::adjacent_find(a, b)
```

<a id="sym-1680872"></a>

## boost::lambda::ll::adjacent_find::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 141 · function

```
A boost::lambda::ll::adjacent_find::operator ()(A a,A b,C c) const
```

AST · строки 141–142

```
142 Возвращает ::std::adjacent_find(a, b, c)
```

<a id="sym-1680873"></a>

## boost::lambda::ll::count::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 161 · function

```
::std::iterator_traits<A>::difference_type boost::lambda::ll::count::operator ()(A a,A b,const C & c) const
```

AST · строки 161–162

```
162 Возвращает ::std::count(a, b, c)
```

<a id="sym-1680874"></a>

## boost::lambda::ll::count_if::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 180 · function

```
::std::iterator_traits<A>::difference_type boost::lambda::ll::count_if::operator ()(A a,A b,C c) const
```

AST · строки 180–181

```
181 Возвращает ::std::count_if(a, b, c)
```

<a id="sym-1680875"></a>

## boost::lambda::ll::mismatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 204 · function

```
::std::pair<A,C> boost::lambda::ll::mismatch::operator ()(A a,A b,C c) const
```

AST · строки 204–205

```
205 Возвращает ::std::mismatch(a, b, c)
```

<a id="sym-1680876"></a>

## boost::lambda::ll::mismatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 209 · function

```
::std::pair<A,C> boost::lambda::ll::mismatch::operator ()(A a,A b,C c,D d) const
```

AST · строки 209–210

```
210 Возвращает ::std::mismatch(a, b, c, d)
```

<a id="sym-1680877"></a>

## boost::lambda::ll::equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 225 · function

```
bool boost::lambda::ll::equal::operator ()(A a,A b,C c) const
```

AST · строки 225–226

```
226 Возвращает ::std::equal(a, b, c)
```

<a id="sym-1680878"></a>

## boost::lambda::ll::equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 230 · function

```
bool boost::lambda::ll::equal::operator ()(A a,A b,C c,D d) const
```

AST · строки 230–231

```
231 Возвращает ::std::equal(a, b, c, d)
```

<a id="sym-1680879"></a>

## boost::lambda::ll::search::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 248 · function

```
A boost::lambda::ll::search::operator ()(A a,A b,C c,C d) const
```

Возвращает результат std::search с аргументами a, b, c, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–249

```
249 Возвращает std::search(a, b, c, d)
```

<a id="sym-1680880"></a>

## boost::lambda::ll::search::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 253 · function

```
A boost::lambda::ll::search::operator ()(A a,A b,C c,C d,E e) const
```

Возвращает результат std::search с аргументами a, b, c, d, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–254

```
254 Возвращает std::search(a, b, c, d, e)
```

<a id="sym-1680881"></a>

## boost::lambda::ll::copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 271 · function

```
C boost::lambda::ll::copy::operator ()(A a,A b,C c) const
```

AST · строки 271–272

```
272 Возвращает ::std::copy(a, b, c)
```

<a id="sym-1680882"></a>

## boost::lambda::ll::copy_backward::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 289 · function

```
C boost::lambda::ll::copy_backward::operator ()(A a,A b,C c) const
```

AST · строки 289–290

```
290 Возвращает ::std::copy_backward(a, b, c)
```

<a id="sym-1680883"></a>

## boost::lambda::ll::swap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 305 · function

```
void boost::lambda::ll::swap::operator ()(A a,A b) const
```

AST · строки 305–306

```
306 Вызывает ::std::swap(a, b)
```

<a id="sym-1680884"></a>

## boost::lambda::ll::swap_ranges::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 323 · function

```
C boost::lambda::ll::swap_ranges::operator ()(A a,A b,C c) const
```

AST · строки 323–324

```
324 Возвращает ::std::swap_ranges(a, b, c)
```

<a id="sym-1680885"></a>

## boost::lambda::ll::iter_swap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 339 · function

```
void boost::lambda::ll::iter_swap::operator ()(A a,A b) const
```

AST · строки 339–340

```
340 Вызывает ::std::iter_swap(a, b)
```

<a id="sym-1680886"></a>

## boost::lambda::ll::transform::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 361 · function

```
C boost::lambda::ll::transform::operator ()(A a,A b,C c,D d) const
```

Возвращает результат std::transform с аргументами a, b, c, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–362

```
362 Возвращает std::transform(a, b, c, d)
```

<a id="sym-1680887"></a>

## boost::lambda::ll::transform::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 366 · function

```
D boost::lambda::ll::transform::operator ()(A a,A b,C c,D d,E e) const
```

Возвращает результат std::transform с аргументами a, b, c, d, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–367

```
367 Возвращает std::transform(a, b, c, d, e)
```

<a id="sym-1680888"></a>

## boost::lambda::ll::replace::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 382 · function

```
void boost::lambda::ll::replace::operator ()(A a,A b,const C & c,const C & d) const
```

AST · строки 382–383

```
383 Вызывает ::std::replace(a, b, c, d)
```

<a id="sym-1680889"></a>

## boost::lambda::ll::replace_if::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 398 · function

```
void boost::lambda::ll::replace_if::operator ()(A a,A b,C c,const D & d) const
```

AST · строки 398–399

```
399 Вызывает ::std::replace_if(a, b, c, d)
```

<a id="sym-1680890"></a>

## boost::lambda::ll::replace_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 416 · function

```
C boost::lambda::ll::replace_copy::operator ()(A a,A b,C c,const D & d,const D & e) const
```

AST · строки 416–417

```
417 Возвращает ::std::replace_copy(a, b, c, d, e)
```

<a id="sym-1680891"></a>

## boost::lambda::ll::replace_copy_if::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 434 · function

```
C boost::lambda::ll::replace_copy_if::operator ()(A a,A b,C c,D d,const E & e) const
```

AST · строки 434–435

```
435 Возвращает ::std::replace_copy_if(a, b, c, d, e)
```

<a id="sym-1680892"></a>

## boost::lambda::ll::fill::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 450 · function

```
void boost::lambda::ll::fill::operator ()(A a,A b,const C & c) const
```

AST · строки 450–451

```
451 Вызывает ::std::fill(a, b, c)
```

<a id="sym-1680893"></a>

## boost::lambda::ll::fill_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 466 · function

```
void boost::lambda::ll::fill_n::operator ()(A a,B b,const C & c) const
```

AST · строки 466–467

```
467 Вызывает ::std::fill_n(a, b, c)
```

<a id="sym-1680894"></a>

## boost::lambda::ll::generate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 482 · function

```
void boost::lambda::ll::generate::operator ()(A a,A b,C c) const
```

AST · строки 482–483

```
483 Вызывает ::std::generate(a, b, c)
```

<a id="sym-1680895"></a>

## boost::lambda::ll::generate_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 498 · function

```
void boost::lambda::ll::generate_n::operator ()(A a,B b,C c) const
```

AST · строки 498–499

```
499 Вызывает ::std::generate_n(a, b, c)
```

<a id="sym-1680896"></a>

## boost::lambda::ll::remove::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 516 · function

```
A boost::lambda::ll::remove::operator ()(A a,A b,const C & c) const
```

AST · строки 516–517

```
517 Возвращает ::std::remove(a, b, c)
```

<a id="sym-1680897"></a>

## boost::lambda::ll::remove_if::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 533 · function

```
A boost::lambda::ll::remove_if::operator ()(A a,A b,C c) const
```

AST · строки 533–534

```
534 Возвращает ::std::remove_if(a, b, c)
```

<a id="sym-1680898"></a>

## boost::lambda::ll::remove_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 550 · function

```
C boost::lambda::ll::remove_copy::operator ()(A a,A b,C c,const D & d) const
```

AST · строки 550–551

```
551 Возвращает ::std::remove_copy(a, b, c, d)
```

<a id="sym-1680899"></a>

## boost::lambda::ll::remove_copy_if::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 567 · function

```
C boost::lambda::ll::remove_copy_if::operator ()(A a,A b,C c,D d) const
```

AST · строки 567–568

```
568 Возвращает ::std::remove_copy_if(a, b, c, d)
```

<a id="sym-1680900"></a>

## boost::lambda::ll::unique::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 584 · function

```
A boost::lambda::ll::unique::operator ()(A a,A b) const
```

AST · строки 584–585

```
585 Возвращает ::std::unique(a, b)
```

<a id="sym-1680901"></a>

## boost::lambda::ll::unique::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 589 · function

```
A boost::lambda::ll::unique::operator ()(A a,A b,C c) const
```

AST · строки 589–590

```
590 Возвращает ::std::unique(a, b, c)
```

<a id="sym-1680902"></a>

## boost::lambda::ll::unique_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 607 · function

```
C boost::lambda::ll::unique_copy::operator ()(A a,A b,C c) const
```

AST · строки 607–608

```
608 Возвращает ::std::unique_copy(a, b, c)
```

<a id="sym-1680903"></a>

## boost::lambda::ll::unique_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 612 · function

```
C boost::lambda::ll::unique_copy::operator ()(A a,A b,C c,D d) const
```

AST · строки 612–613

```
613 Возвращает ::std::unique_copy(a, b, c, d)
```

<a id="sym-1680904"></a>

## boost::lambda::ll::reverse::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 628 · function

```
void boost::lambda::ll::reverse::operator ()(A a,A b) const
```

AST · строки 628–629

```
629 Вызывает ::std::reverse(a, b)
```

<a id="sym-1680905"></a>

## boost::lambda::ll::reverse_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 646 · function

```
C boost::lambda::ll::reverse_copy::operator ()(A a,A b,C c) const
```

AST · строки 646–647

```
647 Возвращает ::std::reverse_copy(a, b, c)
```

<a id="sym-1680906"></a>

## boost::lambda::ll::rotate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 662 · function

```
void boost::lambda::ll::rotate::operator ()(A a,A b,A c) const
```

AST · строки 662–663

```
663 Вызывает ::std::rotate(a, b, c)
```

<a id="sym-1680907"></a>

## boost::lambda::ll::rotate_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 680 · function

```
D boost::lambda::ll::rotate_copy::operator ()(A a,A b,A c,D d) const
```

AST · строки 680–681

```
681 Возвращает ::std::rotate_copy(a, b, c, d)
```

<a id="sym-1680908"></a>

## boost::lambda::ll::random_shuffle::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 698 · function

```
void boost::lambda::ll::random_shuffle::operator ()(A a,A b) const
```

AST · строки 698–699

```
699 Вызывает ::std::random_shuffle(a, b)
```

<a id="sym-1680909"></a>

## boost::lambda::ll::random_shuffle::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 703 · function

```
void boost::lambda::ll::random_shuffle::operator ()(A a,A b,const C & c) const
```

AST · строки 703–704

```
704 Вызывает ::std::random_shuffle(a, b, c)
```

<a id="sym-1680910"></a>

## boost::lambda::ll::partition::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 723 · function

```
A boost::lambda::ll::partition::operator ()(A a,A b,C c) const
```

AST · строки 723–724

```
724 Возвращает ::std::partition(a, b, c)
```

<a id="sym-1680911"></a>

## boost::lambda::ll::stable_partition::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 741 · function

```
A boost::lambda::ll::stable_partition::operator ()(A a,A b,C c) const
```

AST · строки 741–742

```
742 Возвращает ::std::stable_partition(a, b, c)
```

<a id="sym-1680912"></a>

## boost::lambda::ll::sort::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 757 · function

```
void boost::lambda::ll::sort::operator ()(A a,A b) const
```

AST · строки 757–758

```
758 Вызывает ::std::sort(a, b)
```

<a id="sym-1680913"></a>

## boost::lambda::ll::sort::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 762 · function

```
void boost::lambda::ll::sort::operator ()(A a,A b,C c) const
```

AST · строки 762–763

```
763 Вызывает ::std::sort(a, b, c)
```

<a id="sym-1680914"></a>

## boost::lambda::ll::stable_sort::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 778 · function

```
void boost::lambda::ll::stable_sort::operator ()(A a,A b) const
```

AST · строки 778–779

```
779 Вызывает ::std::stable_sort(a, b)
```

<a id="sym-1680915"></a>

## boost::lambda::ll::stable_sort::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 783 · function

```
void boost::lambda::ll::stable_sort::operator ()(A a,A b,C c) const
```

AST · строки 783–784

```
784 Вызывает ::std::stable_sort(a, b, c)
```

<a id="sym-1680916"></a>

## boost::lambda::ll::partial_sort::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 799 · function

```
void boost::lambda::ll::partial_sort::operator ()(A a,A b,A c) const
```

AST · строки 799–800

```
800 Вызывает ::std::partial_sort(a, b, c)
```

<a id="sym-1680917"></a>

## boost::lambda::ll::partial_sort::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 804 · function

```
void boost::lambda::ll::partial_sort::operator ()(A a,A b,A c,D d) const
```

AST · строки 804–805

```
805 Вызывает ::std::partial_sort(a, b, c, d)
```

<a id="sym-1680918"></a>

## boost::lambda::ll::partial_sort_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 822 · function

```
C boost::lambda::ll::partial_sort_copy::operator ()(A a,A b,C c,C d) const
```

AST · строки 822–823

```
823 Возвращает ::std::partial_sort_copy(a, b, c, d)
```

<a id="sym-1680919"></a>

## boost::lambda::ll::partial_sort_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 827 · function

```
C boost::lambda::ll::partial_sort_copy::operator ()(A a,A b,C c,C d,E e) const
```

AST · строки 827–828

```
828 Возвращает ::std::partial_sort_copy(a, b, c, d, e)
```

<a id="sym-1680920"></a>

## boost::lambda::ll::nth_element::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 842 · function

```
void boost::lambda::ll::nth_element::operator ()(A a,A b,A c) const
```

AST · строки 842–843

```
843 Вызывает ::std::nth_element(a, b, c)
```

<a id="sym-1680921"></a>

## boost::lambda::ll::nth_element::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 847 · function

```
void boost::lambda::ll::nth_element::operator ()(A a,A b,A c,D d) const
```

AST · строки 847–848

```
848 Вызывает ::std::nth_element(a, b, c, d)
```

<a id="sym-1680922"></a>

## boost::lambda::ll::lower_bound::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 865 · function

```
A boost::lambda::ll::lower_bound::operator ()(A a,A b,const C & c) const
```

AST · строки 865–866

```
866 Возвращает ::std::lower_bound(a, b, c)
```

<a id="sym-1680923"></a>

## boost::lambda::ll::lower_bound::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 870 · function

```
A boost::lambda::ll::lower_bound::operator ()(A a,A b,const C & c,D d) const
```

AST · строки 870–871

```
871 Возвращает ::std::lower_bound(a, b, c, d)
```

<a id="sym-1680924"></a>

## boost::lambda::ll::upper_bound::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 888 · function

```
A boost::lambda::ll::upper_bound::operator ()(A a,A b,const C & c) const
```

AST · строки 888–889

```
889 Возвращает ::std::upper_bound(a, b, c)
```

<a id="sym-1680925"></a>

## boost::lambda::ll::upper_bound::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 893 · function

```
A boost::lambda::ll::upper_bound::operator ()(A a,A b,const C & c,D d) const
```

AST · строки 893–894

```
894 Возвращает ::std::upper_bound(a, b, c, d)
```

<a id="sym-1680926"></a>

## boost::lambda::ll::equal_range::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 913 · function

```
::std::pair<A,A> boost::lambda::ll::equal_range::operator ()(A a,A b,const C & c) const
```

AST · строки 913–914

```
914 Возвращает ::std::equal_range(a, b, c)
```

<a id="sym-1680927"></a>

## boost::lambda::ll::equal_range::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 918 · function

```
::std::pair<A,A> boost::lambda::ll::equal_range::operator ()(A a,A b,const C & c,D d) const
```

AST · строки 918–919

```
919 Возвращает ::std::equal_range(a, b, c, d)
```

<a id="sym-1680928"></a>

## boost::lambda::ll::binary_search::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 934 · function

```
bool boost::lambda::ll::binary_search::operator ()(A a,A b,const C & c) const
```

AST · строки 934–935

```
935 Возвращает ::std::binary_search(a, b, c)
```

<a id="sym-1680929"></a>

## boost::lambda::ll::binary_search::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 939 · function

```
bool boost::lambda::ll::binary_search::operator ()(A a,A b,const C & c,D d) const
```

AST · строки 939–940

```
940 Возвращает ::std::binary_search(a, b, c, d)
```

<a id="sym-1680930"></a>

## boost::lambda::ll::merge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 957 · function

```
E boost::lambda::ll::merge::operator ()(A a,A b,C c,C d,E e) const
```

Возвращает результат std::merge с аргументами a, b, c, d, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–958

```
958 Возвращает std::merge(a, b, c, d, e)
```

<a id="sym-1680931"></a>

## boost::lambda::ll::merge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 962 · function

```
E boost::lambda::ll::merge::operator ()(A a,A b,C c,C d,E e,F f) const
```

Возвращает результат std::merge с аргументами a, b, c, d, e, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–963

```
963 Возвращает std::merge(a, b, c, d, e, f)
```

<a id="sym-1680932"></a>

## boost::lambda::ll::inplace_merge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 978 · function

```
void boost::lambda::ll::inplace_merge::operator ()(A a,A b,A c) const
```

AST · строки 978–979

```
979 Вызывает ::std::inplace_merge(a, b, c)
```

<a id="sym-1680933"></a>

## boost::lambda::ll::inplace_merge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 983 · function

```
void boost::lambda::ll::inplace_merge::operator ()(A a,A b,A c,D d) const
```

AST · строки 983–984

```
984 Вызывает ::std::inplace_merge(a, b, c, d)
```

<a id="sym-1680934"></a>

## boost::lambda::ll::includes::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 999 · function

```
bool boost::lambda::ll::includes::operator ()(A a,A b,C c,C d) const
```

AST · строки 999–1000

```
1000 Возвращает ::std::includes(a, b, c, d)
```

<a id="sym-1680935"></a>

## boost::lambda::ll::includes::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1004 · function

```
bool boost::lambda::ll::includes::operator ()(A a,A b,C c,C d,E e) const
```

AST · строки 1004–1005

```
1005 Возвращает ::std::includes(a, b, c, d, e)
```

<a id="sym-1680936"></a>

## boost::lambda::ll::set_union::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1022 · function

```
E boost::lambda::ll::set_union::operator ()(A a,A b,C c,C d,E e) const
```

Возвращает результат std::set_union с аргументами a, b, c, d, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1022–1023

```
1023 Возвращает std::set_union(a, b, c, d, e)
```

<a id="sym-1680937"></a>

## boost::lambda::ll::set_union::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1027 · function

```
E boost::lambda::ll::set_union::operator ()(A a,A b,C c,C d,E e,F f) const
```

Возвращает результат std::set_union с аргументами a, b, c, d, e, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1027–1028

```
1028 Возвращает std::set_union(a, b, c, d, e, f)
```

<a id="sym-1680938"></a>

## boost::lambda::ll::set_intersection::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1045 · function

```
E boost::lambda::ll::set_intersection::operator ()(A a,A b,C c,C d,E e) const
```

Возвращает результат std::set_intersection с аргументами a, b, c, d, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1045–1046

```
1046 Возвращает std::set_intersection(a, b, c, d, e)
```

<a id="sym-1680939"></a>

## boost::lambda::ll::set_intersection::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1050 · function

```
E boost::lambda::ll::set_intersection::operator ()(A a,A b,C c,C d,E e,F f) const
```

Возвращает результат std::set_intersection с аргументами a, b, c, d, e, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1050–1051

```
1051 Возвращает std::set_intersection(a, b, c, d, e, f)
```

<a id="sym-1680940"></a>

## boost::lambda::ll::set_difference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1068 · function

```
E boost::lambda::ll::set_difference::operator ()(A a,A b,C c,C d,E e) const
```

Возвращает результат std::set_difference с аргументами a, b, c, d, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1068–1069

```
1069 Возвращает std::set_difference(a, b, c, d, e)
```

<a id="sym-1680941"></a>

## boost::lambda::ll::set_difference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1073 · function

```
E boost::lambda::ll::set_difference::operator ()(A a,A b,C c,C d,E e,F f) const
```

Возвращает результат std::set_difference с аргументами a, b, c, d, e, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1073–1074

```
1074 Возвращает std::set_difference(a, b, c, d, e, f)
```

<a id="sym-1680942"></a>

## boost::lambda::ll::set_symmetric_difference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1092 · function

```
E boost::lambda::ll::set_symmetric_difference::operator ()(A a,A b,C c,C d,E e) const
```

Возвращает результат std::set_symmetric_difference с аргументами a, b, c, d, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1092–1093

```
1093 Возвращает std::set_symmetric_difference(a, b, c, d, e)
```

<a id="sym-1680943"></a>

## boost::lambda::ll::set_symmetric_difference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1097 · function

```
E boost::lambda::ll::set_symmetric_difference::operator ()(A a,A b,C c,C d,E e,F f) const
```

Возвращает результат std::set_symmetric_difference с аргументами a, b, c, d, e, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1098

```
1098 Возвращает std::set_symmetric_difference(a, b, c, d, e, f)
```

<a id="sym-1680944"></a>

## boost::lambda::ll::push_heap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1113 · function

```
void boost::lambda::ll::push_heap::operator ()(A a,A b) const
```

AST · строки 1113–1114

```
1114 Вызывает ::std::push_heap(a, b)
```

<a id="sym-1680945"></a>

## boost::lambda::ll::push_heap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1118 · function

```
void boost::lambda::ll::push_heap::operator ()(A a,A b,C c) const
```

AST · строки 1118–1119

```
1119 Вызывает ::std::push_heap(a, b, c)
```

<a id="sym-1680946"></a>

## boost::lambda::ll::pop_heap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1134 · function

```
void boost::lambda::ll::pop_heap::operator ()(A a,A b) const
```

AST · строки 1134–1135

```
1135 Вызывает ::std::pop_heap(a, b)
```

<a id="sym-1680947"></a>

## boost::lambda::ll::pop_heap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1139 · function

```
void boost::lambda::ll::pop_heap::operator ()(A a,A b,C c) const
```

AST · строки 1139–1140

```
1140 Вызывает ::std::pop_heap(a, b, c)
```

<a id="sym-1680948"></a>

## boost::lambda::ll::make_heap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1156 · function

```
void boost::lambda::ll::make_heap::operator ()(A a,A b) const
```

AST · строки 1156–1157

```
1157 Вызывает ::std::make_heap(a, b)
```

<a id="sym-1680949"></a>

## boost::lambda::ll::make_heap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1161 · function

```
void boost::lambda::ll::make_heap::operator ()(A a,A b,C c) const
```

AST · строки 1161–1162

```
1162 Вызывает ::std::make_heap(a, b, c)
```

<a id="sym-1680950"></a>

## boost::lambda::ll::sort_heap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1177 · function

```
void boost::lambda::ll::sort_heap::operator ()(A a,A b) const
```

AST · строки 1177–1178

```
1178 Вызывает ::std::sort_heap(a, b)
```

<a id="sym-1680951"></a>

## boost::lambda::ll::sort_heap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1182 · function

```
void boost::lambda::ll::sort_heap::operator ()(A a,A b,C c) const
```

AST · строки 1182–1183

```
1183 Вызывает ::std::sort_heap(a, b, c)
```

<a id="sym-1680952"></a>

## boost::lambda::ll::min::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1200 · function

```
A boost::lambda::ll::min::operator ()(const A & a,const A & b) const
```

AST · строки 1200–1201

```
1201 Возвращает (::std::min)(a, b)
```

<a id="sym-1680953"></a>

## boost::lambda::ll::min::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1205 · function

```
A boost::lambda::ll::min::operator ()(const A & a,const A & b,C c) const
```

AST · строки 1205–1206

```
1206 Возвращает (::std::min)(a, b, c)
```

<a id="sym-1680954"></a>

## boost::lambda::ll::max::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1223 · function

```
A boost::lambda::ll::max::operator ()(const A & a,const A & b) const
```

AST · строки 1223–1224

```
1224 Возвращает (::std::max)(a, b)
```

<a id="sym-1680955"></a>

## boost::lambda::ll::max::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1228 · function

```
A boost::lambda::ll::max::operator ()(const A & a,const A & b,C c) const
```

AST · строки 1228–1229

```
1229 Возвращает (::std::max)(a, b, c)
```

<a id="sym-1680956"></a>

## boost::lambda::ll::min_element::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1244 · function

```
A boost::lambda::ll::min_element::operator ()(A a,A b) const
```

AST · строки 1244–1245

```
1245 Возвращает ::std::min_element(a, b)
```

<a id="sym-1680957"></a>

## boost::lambda::ll::min_element::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1249 · function

```
A boost::lambda::ll::min_element::operator ()(A a,A b,C c) const
```

AST · строки 1249–1250

```
1250 Возвращает ::std::min_element(a, b, c)
```

<a id="sym-1680958"></a>

## boost::lambda::ll::max_element::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1267 · function

```
A boost::lambda::ll::max_element::operator ()(A a,A b) const
```

AST · строки 1267–1268

```
1268 Возвращает ::std::max_element(a, b)
```

<a id="sym-1680959"></a>

## boost::lambda::ll::max_element::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1272 · function

```
A boost::lambda::ll::max_element::operator ()(A a,A b,C c) const
```

AST · строки 1272–1273

```
1273 Возвращает ::std::max_element(a, b, c)
```

<a id="sym-1680960"></a>

## boost::lambda::ll::lexicographical_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1289 · function

```
bool boost::lambda::ll::lexicographical_compare::operator ()(A a,A b,C c,C d) const
```

AST · строки 1289–1290

```
1290 Возвращает ::std::lexicographical_compare(a, b, c, d)
```

<a id="sym-1680961"></a>

## boost::lambda::ll::lexicographical_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1294 · function

```
bool boost::lambda::ll::lexicographical_compare::operator ()(A a,A b,C c,C d,E e) const
```

AST · строки 1294–1295

```
1295 Возвращает ::std::lexicographical_compare(a, b, c, d, e)
```

<a id="sym-1680962"></a>

## boost::lambda::ll::next_permutation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1310 · function

```
bool boost::lambda::ll::next_permutation::operator ()(A a,A b) const
```

AST · строки 1310–1311

```
1311 Возвращает ::std::next_permutation(a, b)
```

<a id="sym-1680963"></a>

## boost::lambda::ll::next_permutation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1315 · function

```
bool boost::lambda::ll::next_permutation::operator ()(A a,A b,C c) const
```

AST · строки 1315–1316

```
1316 Возвращает ::std::next_permutation(a, b, c)
```

<a id="sym-1680964"></a>

## boost::lambda::ll::prev_permutation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1331 · function

```
bool boost::lambda::ll::prev_permutation::operator ()(A a,A b) const
```

AST · строки 1331–1332

```
1332 Возвращает ::std::prev_permutation(a, b)
```

<a id="sym-1680965"></a>

## boost::lambda::ll::prev_permutation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/algorithm.hpp, строка 1336 · function

```
bool boost::lambda::ll::prev_permutation::operator ()(A a,A b,C c) const
```

AST · строки 1336–1337

```
1337 Возвращает ::std::prev_permutation(a, b, c)
```

<a id="sym-1680966"></a>

## boost::lambda::cast_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 44 · function

```
RET boost::lambda::cast_action::apply(Arg1 & a1)
```

AST · строки 44–46

```
45 Возвращает static_cast<RET>(a1)
```

<a id="sym-1680967"></a>

## boost::lambda::cast_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 52 · function

```
RET boost::lambda::cast_action::apply(Arg1 & a1)
```

AST · строки 52–54

```
53 Возвращает dynamic_cast<RET>(a1)
```

<a id="sym-1680968"></a>

## boost::lambda::cast_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 60 · function

```
RET boost::lambda::cast_action::apply(Arg1 & a1)
```

AST · строки 60–62

```
61 Возвращает const_cast<RET>(a1)
```

<a id="sym-1680969"></a>

## boost::lambda::cast_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 68 · function

```
RET boost::lambda::cast_action::apply(Arg1 & a1)
```

AST · строки 68–70

```
69 Возвращает reinterpret_cast<RET>(a1)
```

<a id="sym-1680970"></a>

## boost::lambda::typeid_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 77 · function

```
RET boost::lambda::typeid_action::apply(Arg1 & a1)
```

AST · строки 77–80

```
78 Вызывает detail::suppress_unused_variable_warnings(a1)
79 Возвращает typeid(a1)
```

<a id="sym-1680971"></a>

## boost::lambda::sizeof_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 88 · function

```
RET boost::lambda::sizeof_action::apply(Arg1 & a1)
```

Возвращает результат sizeof с аргументами a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
89 Возвращает sizeof(a1)
```

<a id="sym-1680972"></a>

## boost::lambda::ll_static_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 126 · function

```
boost::lambda::ll_static_cast(const Arg1 & a1)
```

AST · строки 126–133

```
127 Возвращает lambda_functor_base< action<1, cast_action<static_cast_action<T> > >, tuple<typename const_copy_argument <const Arg1>::type> > ( tuple<typename const_copy_argument <const Arg1>::type>(a1))
```

<a id="sym-1680973"></a>

## boost::lambda::ll_dynamic_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 143 · function

```
boost::lambda::ll_dynamic_cast(const Arg1 & a1)
```

AST · строки 143–150

```
144 Возвращает lambda_functor_base< action<1, cast_action<dynamic_cast_action<T> > >, tuple<typename const_copy_argument <const Arg1>::type> > ( tuple<typename const_copy_argument <const Arg1>::type>(a1))
```

<a id="sym-1680974"></a>

## boost::lambda::ll_const_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 160 · function

```
boost::lambda::ll_const_cast(const Arg1 & a1)
```

AST · строки 160–167

```
161 Возвращает lambda_functor_base< action<1, cast_action<const_cast_action<T> > >, tuple<typename const_copy_argument <const Arg1>::type> > ( tuple<typename const_copy_argument <const Arg1>::type>(a1))
```

<a id="sym-1680975"></a>

## boost::lambda::ll_reinterpret_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 177 · function

```
boost::lambda::ll_reinterpret_cast(const Arg1 & a1)
```

AST · строки 177–184

```
178 Возвращает lambda_functor_base< action<1, cast_action<reinterpret_cast_action<T> > >, tuple<typename const_copy_argument <const Arg1>::type> > ( tuple<typename const_copy_argument <const Arg1>::type>(a1))
```

<a id="sym-1680976"></a>

## boost::lambda::ll_typeid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 196 · function

```
const lambda_functor<lambda_functor_base<action<1,typeid_action>,tuple<typename const_copy_argument<const Arg1>::type>>> boost::lambda::ll_typeid(const Arg1 & a1)
```

AST · строки 196–203

```
197 Возвращает lambda_functor_base< action<1, typeid_action>, tuple<typename const_copy_argument <const Arg1>::type> > ( tuple<typename const_copy_argument <const Arg1>::type>(a1))
```

<a id="sym-1680977"></a>

## boost::lambda::ll_sizeof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/casts.hpp, строка 214 · function

```
const lambda_functor<lambda_functor_base<action<1,sizeof_action>,tuple<lambda_functor<Arg1>>>> boost::lambda::ll_sizeof(const lambda_functor<Arg1> & a1)
```

AST · строки 214–221

```
215 Возвращает lambda_functor_base< action<1, sizeof_action>, tuple<lambda_functor<Arg1> > > ( tuple<lambda_functor<Arg1> >(a1))
```

<a id="sym-1680978"></a>

## boost::lambda::closure_frame::closure_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 157 · function

```
boost::lambda::closure_frame::closure_frame(ClosureT & clos)
```

AST · строки 157–159

```
158 Инициализирует — : ClosureT::tuple_t(), save(clos.frame), frame(clos.frame)
159 Записывает в clos.frame значение this
```

<a id="sym-1680979"></a>

## boost::lambda::closure_frame::closure_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 162 · function

```
boost::lambda::closure_frame::closure_frame(ClosureT & clos,TupleT const & init)
```

AST · строки 162–164

```
163 Инициализирует — : ClosureT::tuple_t(init), save(clos.frame), frame(clos.frame)
164 Записывает в clos.frame значение this
```

<a id="sym-1680980"></a>

## boost::lambda::closure_frame::~closure_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 166 · function

```
boost::lambda::closure_frame::~closure_frame()
```

Выполняет присваивание frame из save. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–167

```
167 Записывает в frame значение save
```

<a id="sym-1680981"></a>

## boost::lambda::closure_frame::closure_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 171 · prototype

```
boost::lambda::closure_frame::closure_frame(closure_frame const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680982"></a>

## boost::lambda::closure_frame::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 172 · prototype

```
closure_frame & boost::lambda::closure_frame::operator =(closure_frame const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680983"></a>

## boost::lambda::closure_member::closure_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 190 · function

```
boost::lambda::closure_member::closure_member()
```

AST · строки 190–191

```
191 Инициализирует — : frame(ClosureT::closure_frame_ref())
191 Пустое тело функции.
```

<a id="sym-1680984"></a>

## boost::lambda::closure_member::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 205 · function

```
Ret boost::lambda::closure_member::call(A &,B &,C &) const
```

AST · строки 205–209

```
207 Вызывает assert(frame)
208 Возвращает boost::tuples::get<N>(*frame)
```

<a id="sym-1680985"></a>

## boost::lambda::closure::closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 237 · function

```
boost::lambda::closure::closure()
```

AST · строки 237–238

```
238 Инициализирует — : frame(0)
238 Вызывает closure_frame_ref(&frame)
```

<a id="sym-1680986"></a>

## boost::lambda::closure::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 239 · function

```
closure_frame_t & boost::lambda::closure::context()
```

Границы Ctags · строки 239–239

```
239 Вызывает assert(frame)
239 Возвращает frame
```

<a id="sym-1680987"></a>

## boost::lambda::closure::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 240 · function

```
closure_frame_t const & boost::lambda::closure::context() const
```

Границы Ctags · строки 240–240

```
240 Вызывает assert(frame)
240 Возвращает frame
```

<a id="sym-1680988"></a>

## boost::lambda::closure::closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 250 · prototype

```
boost::lambda::closure::closure(closure const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680989"></a>

## boost::lambda::closure::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 251 · prototype

```
closure & boost::lambda::closure::operator =(closure const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1680990"></a>

## boost::lambda::closure::closure_frame_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/closures.hpp, строка 260 · function

```
closure_frame_t * & boost::lambda::closure::closure_frame_ref(closure_frame_t ** frame_=0)
```

AST · строки 260–266

```
262 Объявляет — static closure_frame_t** frame = 0;
263 Если (frame_ != 0)
264   Записывает в frame значение frame_
265 Возвращает *frame
```

<a id="sym-1680991"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 38 · function

```
T boost::lambda::constructor::operator ()(Args &&...args) const
```

AST · строки 38–40

```
39 Возвращает T(std::forward<Args>(args)...)
```

<a id="sym-1680992"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 42 · function

```
T boost::lambda::constructor::operator ()() const
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–44

```
43 Возвращает T()
```

<a id="sym-1680993"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 47 · function

```
T boost::lambda::constructor::operator ()(A1 & a1) const
```

Возвращает результат T с аргументами a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает T(a1)
```

<a id="sym-1680994"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 52 · function

```
T boost::lambda::constructor::operator ()(A1 & a1,A2 & a2) const
```

Возвращает результат T с аргументами a1, a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает T(a1, a2)
```

<a id="sym-1680995"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 57 · function

```
T boost::lambda::constructor::operator ()(A1 & a1,A2 & a2,A3 & a3) const
```

Возвращает результат T с аргументами a1, a2, a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает T(a1, a2, a3)
```

<a id="sym-1680996"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 62 · function

```
T boost::lambda::constructor::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4) const
```

Возвращает результат T с аргументами a1, a2, a3, a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает T(a1, a2, a3, a4)
```

<a id="sym-1680997"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 67 · function

```
T boost::lambda::constructor::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5) const
```

Возвращает результат T с аргументами a1, a2, a3, a4, a5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–69

```
68 Возвращает T(a1, a2, a3, a4, a5)
```

<a id="sym-1680998"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 72 · function

```
T boost::lambda::constructor::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6) const
```

Возвращает результат T с аргументами a1, a2, a3, a4, a5, a6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает T(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1680999"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 77 · function

```
T boost::lambda::constructor::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7) const
```

Возвращает результат T с аргументами a1, a2, a3, a4, a5, a6, a7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает T(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681000"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 82 · function

```
T boost::lambda::constructor::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8) const
```

Возвращает результат T с аргументами a1, a2, a3, a4, a5, a6, a7, a8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает T(a1, a2, a3, a4, a5, a6, a7, a8)
```

