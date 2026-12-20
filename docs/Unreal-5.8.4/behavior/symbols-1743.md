# Записи 1742001–1743000

[По модулям](README.md) · [Предыдущий том](symbols-1742.md) · [Следующий том](symbols-1744.md)

<a id="sym-1742001"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 256 · function

```
bool boost::operator >(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 256–258

```
258 Возвращает m.str().compare(s) > 0
```

<a id="sym-1742002"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 260 · function

```
bool boost::operator <(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 260–262

```
262 Возвращает m.str().compare(s) < 0
```

<a id="sym-1742003"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 264 · function

```
bool boost::operator >=(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 264–266

```
266 Возвращает m.str().compare(s) >= 0
```

<a id="sym-1742004"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 268 · function

```
bool boost::operator <=(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 268–270

```
270 Возвращает m.str().compare(s) <= 0
```

<a id="sym-1742005"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 273 · function

```
bool boost::operator ==(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 273–275

```
275 Возвращает m.str().compare(s) == 0
```

<a id="sym-1742006"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 277 · function

```
bool boost::operator !=(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 277–279

```
279 Возвращает m.str().compare(s) != 0
```

<a id="sym-1742007"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 281 · function

```
bool boost::operator <(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 281–283

```
283 Возвращает m.str().compare(s) > 0
```

<a id="sym-1742008"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 285 · function

```
bool boost::operator >(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 285–287

```
287 Возвращает m.str().compare(s) < 0
```

<a id="sym-1742009"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 289 · function

```
bool boost::operator <=(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 289–291

```
291 Возвращает m.str().compare(s) >= 0
```

<a id="sym-1742010"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 293 · function

```
bool boost::operator >=(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 293–295

```
295 Возвращает m.str().compare(s) <= 0
```

<a id="sym-1742011"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 299 · function

```
bool boost::operator ==(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 299–301

```
301 Возвращает m.str().compare(0, m.length(), &s, 1) == 0
```

<a id="sym-1742012"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 303 · function

```
bool boost::operator !=(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 303–305

```
305 Возвращает m.str().compare(0, m.length(), &s, 1) != 0
```

<a id="sym-1742013"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 307 · function

```
bool boost::operator >(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 307–309

```
309 Возвращает m.str().compare(0, m.length(), &s, 1) > 0
```

<a id="sym-1742014"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 311 · function

```
bool boost::operator <(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 311–313

```
313 Возвращает m.str().compare(0, m.length(), &s, 1) < 0
```

<a id="sym-1742015"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 315 · function

```
bool boost::operator >=(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 315–317

```
317 Возвращает m.str().compare(0, m.length(), &s, 1) >= 0
```

<a id="sym-1742016"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 319 · function

```
bool boost::operator <=(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 319–321

```
321 Возвращает m.str().compare(0, m.length(), &s, 1) <= 0
```

<a id="sym-1742017"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 324 · function

```
bool boost::operator ==(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 324–326

```
326 Возвращает m.str().compare(0, m.length(), &s, 1) == 0
```

<a id="sym-1742018"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 328 · function

```
bool boost::operator !=(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 328–330

```
330 Возвращает m.str().compare(0, m.length(), &s, 1) != 0
```

<a id="sym-1742019"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 332 · function

```
bool boost::operator <(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 332–334

```
334 Возвращает m.str().compare(0, m.length(), &s, 1) > 0
```

<a id="sym-1742020"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 336 · function

```
bool boost::operator >(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 336–338

```
338 Возвращает m.str().compare(0, m.length(), &s, 1) < 0
```

<a id="sym-1742021"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 340 · function

```
bool boost::operator <=(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 340–342

```
342 Возвращает m.str().compare(0, m.length(), &s, 1) >= 0
```

<a id="sym-1742022"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 344 · function

```
bool boost::operator >=(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 344–346

```
346 Возвращает m.str().compare(0, m.length(), &s, 1) <= 0
```

<a id="sym-1742023"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 351 · function

```
std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> boost::operator +(const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 351–357

```
354 Объявляет — std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type, traits, Allocator> result;
355 Вызывает result.reserve(s.size() + m.length() + 1)
356 Возвращает result.append(s).append(m.first, m.second)
```

<a id="sym-1742024"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 360 · function

```
std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> boost::operator +(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 360–366

```
363 Объявляет — std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type, traits, Allocator> result;
364 Вызывает result.reserve(s.size() + m.length() + 1)
365 Возвращает result.append(m.first, m.second).append(s)
```

<a id="sym-1742025"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 370 · function

```
std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> boost::operator +(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 370–376

```
373 Объявляет — std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> result;
374 Вызывает result.reserve(std::char_traits<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type>::length(s) + m.length() + 1)
375 Возвращает result.append(s).append(m.first, m.second)
```

<a id="sym-1742026"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 379 · function

```
std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> boost::operator +(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 379–385

```
382 Объявляет — std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> result;
383 Вызывает result.reserve(std::char_traits<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type>::length(s) + m.length() + 1)
384 Возвращает result.append(m.first, m.second).append(s)
```

<a id="sym-1742027"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 390 · function

```
std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> boost::operator +(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 390–394

```
393 Возвращает s + m.str()
```

<a id="sym-1742028"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 397 · function

```
std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> boost::operator +(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 397–401

```
400 Возвращает m.str() + s
```

<a id="sym-1742029"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 405 · function

```
std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> boost::operator +(typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 405–411

```
408 Объявляет — std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> result;
409 Вызывает result.reserve(m.length() + 2)
410 Возвращает result.append(1, s).append(m.first, m.second)
```

<a id="sym-1742030"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 414 · function

```
std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> boost::operator +(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 414–420

```
417 Объявляет — std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> result;
418 Вызывает result.reserve(m.length() + 2)
419 Возвращает result.append(m.first, m.second).append(1, s)
```

<a id="sym-1742031"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 423 · function

```
std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> boost::operator +(const sub_match<RandomAccessIterator> & m1,const sub_match<RandomAccessIterator> & m2)
```

AST · строки 423–429

```
426 Объявляет — std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type> result;
427 Вызывает result.reserve(m1.length() + m2.length() + 1)
428 Возвращает result.append(m1.first, m1.second).append(m2.first, m2.second)
```

<a id="sym-1742032"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 433 · function

```
std::basic_ostream<charT,traits> & boost::operator <<(std::basic_ostream<charT,traits> & os,const sub_match<RandomAccessIterator> & s)
```

AST · строки 433–437

```
436 Возвращает (os << s.str())
```

<a id="sym-1742033"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 440 · function

```
std::ostream & boost::operator <<(std::ostream & os,const sub_match<RandomAccessIterator> & s)
```

Границы Ctags · строки 440–444

```
443 Возвращает (os << s.str())
```

<a id="sym-1742034"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 450 · function

```
int boost::BOOST_REGEX_DETAIL_NS::do_toi(BidiIterator i,BidiIterator j,char c,int radix)
```

AST · строки 450–457

```
452 Объявляет — std::string s(i, j);
453 Объявляет — char* p;
454 Объявляет — int result = std::strtol(s.c_str(), &p, radix);
455 Если (*p)
455   Вызывает raise_regex_exception("Bad sub-expression")
456 Возвращает result
```

<a id="sym-1742035"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 462 · function

```
int boost::BOOST_REGEX_DETAIL_NS::do_toi(I & i,I j,charT c)
```

AST · строки 462–471

```
464 Объявляет — int result = 0;
465 Цикл с условием — while((i != j) && (isdigit(*i)))
467   Записывает в result значение result*10 + (*i - '0')
468   Операция — ++i
470 Возвращает result
```

<a id="sym-1742036"></a>

## boost::sub_match::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 476 · function

```
boost::sub_match::operator int() const
```

Границы Ctags · строки 476–490

```
478 Объявляет — BidiIterator i = first;
479 Объявляет — BidiIterator j = second;
480 Если (i == j)
480   Вызывает raise_regex_exception("Bad sub-expression")
481 Объявляет — int neg = 1;
482 Если ((i != j) && (*i == '-'))
484   Записывает в neg значение -1
485   Операция — ++i
487 Обновляет neg операцией *= с BOOST_REGEX_DETAIL_NS::do_toi(i, j, *i)
488 Если (i != j)
488   Вызывает raise_regex_exception("Bad sub-expression")
489 Возвращает neg
```

<a id="sym-1742037"></a>

## boost::sub_match::operator unsigned int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 492 · function

```
boost::sub_match::operator unsigned int() const
```

Границы Ctags · строки 492–499

```
494 Объявляет — BidiIterator i = first;
495 Объявляет — BidiIterator j = second;
496 Если (i == j)
497   Вызывает raise_regex_exception("Bad sub-expression")
498 Возвращает BOOST_REGEX_DETAIL_NS::do_toi(i, j, *first)
```

<a id="sym-1742038"></a>

## boost::u32regex_iterator_implementation::u32regex_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 40 · function

```
boost::u32regex_iterator_implementation::u32regex_iterator_implementation(const regex_type * p,BidirectionalIterator last,match_flag_type f)
```

AST · строки 40–41

```
41 Инициализирует — : base(), end(last), re(*p), flags(f)
41 Пустое тело функции.
```

<a id="sym-1742039"></a>

## boost::u32regex_iterator_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 42 · function

```
bool boost::u32regex_iterator_implementation::init(BidirectionalIterator first)
```

AST · строки 42–46

```
44 Записывает в base значение first
45 Возвращает u32regex_search(first, end, what, re, flags, base)
```

<a id="sym-1742040"></a>

## boost::u32regex_iterator_implementation::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 47 · function

```
bool boost::u32regex_iterator_implementation::compare(const u32regex_iterator_implementation & that)
```

AST · строки 47–51

```
49 Если (this == &that)
49   Возвращает true
50 Возвращает (&re.get_data() == &that.re.get_data()) && (end == that.end) && (flags == that.flags) && (what[0].first == that.what[0].first) && (what[0].second == that.what[0].second)
```

<a id="sym-1742041"></a>

## boost::u32regex_iterator_implementation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 52 · function

```
const match_results<BidirectionalIterator> & boost::u32regex_iterator_implementation::get()
```

Границы Ctags · строки 52–53

```
53 Возвращает what
```

<a id="sym-1742042"></a>

## boost::u32regex_iterator_implementation::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 54 · function

```
bool boost::u32regex_iterator_implementation::next()
```

AST · строки 54–68

```
58 Объявляет — BidirectionalIterator next_start = what[0].second;
59 Объявляет — match_flag_type f(flags);
60 Если (!what.length())
61   Обновляет f операцией |= с regex_constants::match_not_initial_null
64 Объявляет — bool result = u32regex_search(next_start, end, what, re, f, base);
65 Если (result)
66   Вызывает what.set_base(base)
67 Возвращает result
```

<a id="sym-1742043"></a>

## boost::u32regex_iterator_implementation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 70 · prototype

```
u32regex_iterator_implementation & boost::u32regex_iterator_implementation::operator =(const u32regex_iterator_implementation &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742044"></a>

## boost::u32regex_iterator::u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 88 · function

```
boost::u32regex_iterator::u32regex_iterator()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1742045"></a>

## boost::u32regex_iterator::u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 89 · function

```
boost::u32regex_iterator::u32regex_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,match_flag_type m=match_default)
```

AST · строки 89–98

```
92 Инициализирует — : pdata(new impl(&re, b, m))
94 Если (!pdata->init(a))
96   Вызывает pdata.reset()
```

<a id="sym-1742046"></a>

## boost::u32regex_iterator::u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 99 · function

```
boost::u32regex_iterator::u32regex_iterator(const u32regex_iterator & that)
```

AST · строки 99–100

```
100 Инициализирует — : pdata(that.pdata)
100 Пустое тело функции.
```

<a id="sym-1742047"></a>

## boost::u32regex_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 101 · function

```
u32regex_iterator & boost::u32regex_iterator::operator =(const u32regex_iterator & that)
```

Границы Ctags · строки 101–105

```
103 Записывает в pdata значение that.pdata
104 Возвращает *this
```

<a id="sym-1742048"></a>

## boost::u32regex_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 106 · function

```
bool boost::u32regex_iterator::operator ==(const u32regex_iterator & that) const
```

AST · строки 106–111

```
108 Если ((pdata.get() == 0) || (that.pdata.get() == 0))
109   Возвращает pdata.get() == that.pdata.get()
110 Возвращает pdata->compare(*(that.pdata.get()))
```

<a id="sym-1742049"></a>

## boost::u32regex_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 112 · function

```
bool boost::u32regex_iterator::operator !=(const u32regex_iterator & that) const
```

AST · строки 112–113

```
113 Возвращает !(*this == that)
```

<a id="sym-1742050"></a>

## boost::u32regex_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 114 · function

```
const value_type & boost::u32regex_iterator::operator *() const
```

Возвращает результат pdata->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–115

```
115 Возвращает pdata->get()
```

<a id="sym-1742051"></a>

## boost::u32regex_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 116 · function

```
const value_type * boost::u32regex_iterator::operator ->() const
```

AST · строки 116–117

```
117 Возвращает &(pdata->get())
```

<a id="sym-1742052"></a>

## boost::u32regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 118 · function

```
u32regex_iterator & boost::u32regex_iterator::operator ++()
```

Границы Ctags · строки 118–126

```
120 Вызывает cow()
121 Если (0 == pdata->next())
123   Вызывает pdata.reset()
125 Возвращает *this
```

<a id="sym-1742053"></a>

## boost::u32regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 127 · function

```
u32regex_iterator boost::u32regex_iterator::operator ++(int)
```

AST · строки 127–132

```
129 Объявляет — u32regex_iterator result(*this);
130 Операция — ++(*this)
131 Возвращает result
```

<a id="sym-1742054"></a>

## boost::u32regex_iterator::cow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 137 · function

```
void boost::u32regex_iterator::cow()
```

AST · строки 137–144

```
140 Если (pdata.get() && !pdata.unique())
142   Вызывает pdata.reset(new impl(*(pdata.get())))
```

<a id="sym-1742055"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 151 · function

```
u32regex_iterator<const char * > boost::make_u32regex_iterator(const char * p,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 151–154

```
153 Возвращает u32regex_iterator<const char*>(p, p+std::strlen(p), e, m)
```

<a id="sym-1742056"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 156 · function

```
u32regex_iterator<const wchar_t * > boost::make_u32regex_iterator(const wchar_t * p,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 156–159

```
158 Возвращает u32regex_iterator<const wchar_t*>(p, p+std::wcslen(p), e, m)
```

<a id="sym-1742057"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 162 · function

```
u32regex_iterator<const UChar * > boost::make_u32regex_iterator(const UChar * p,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 162–165

```
164 Возвращает u32regex_iterator<const UChar*>(p, p+u_strlen(p), e, m)
```

<a id="sym-1742058"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 168 · function

```
u32regex_iterator<typename std::basic_string<charT,Traits,Alloc>::const_iterator> boost::make_u32regex_iterator(const std::basic_string<charT,Traits,Alloc> & p,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 168–172

```
170 Операция — typedef typename std::basic_string<charT, Traits, Alloc>::const_iterator iter_type;
171 Возвращает u32regex_iterator<iter_type>(p.begin(), p.end(), e, m)
```

<a id="sym-1742059"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_iterator.hpp, строка 173 · function

```
u32regex_iterator<const UChar * > boost::make_u32regex_iterator(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 173–176

```
175 Возвращает u32regex_iterator<const UChar*>(s.getBuffer(), s.getBuffer() + s.length(), e, m)
```

<a id="sym-1742060"></a>

## boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 60 · function

```
boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,int sub,match_flag_type f)
```

AST · строки 60–61

```
61 Инициализирует — : end(last), re(*p), flags(f)
61 Вызывает subs.push_back(sub)
```

<a id="sym-1742061"></a>

## boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 62 · function

```
boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const std::vector<int> & v,match_flag_type f)
```

AST · строки 62–63

```
63 Инициализирует — : end(last), re(*p), flags(f), subs(v)
63 Пустое тело функции.
```

<a id="sym-1742062"></a>

## boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 68 · function

```
boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const T & submatches,match_flag_type f)
```

AST · строки 68–78

```
69 Инициализирует — : end(last), re(*p), flags(f)
72 Вызывает BOOST_STATIC_ASSERT(::boost::is_array<T>::value)
73 Объявляет — const std::size_t array_size = sizeof(T) / sizeof(submatches[0]);
74 Цикл — for(std::size_t i = 0; i < array_size; ++i)
76   Вызывает subs.push_back(submatches[i])
```

<a id="sym-1742063"></a>

## boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 81 · function

```
boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const int (& submatches)[CN],match_flag_type f)
```

AST · строки 81–88

```
82 Инициализирует — : end(last), re(*p), flags(f)
84 Цикл — for(std::size_t i = 0; i < CN; ++i)
86   Вызывает subs.push_back(submatches[i])
```

<a id="sym-1742064"></a>

## boost::u32regex_token_iterator_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 91 · function

```
bool boost::u32regex_token_iterator_implementation::init(BidirectionalIterator first)
```

AST · строки 91–110

```
93 Записывает в base значение first
94 Записывает в N значение 0
95 Если (u32regex_search(first, end, what, re, flags, base) == true)
97   Записывает в N значение 0
98   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[(int)subs[N]])
99   Возвращает true
101 Иначе
101   Если ((subs[N] == -1) && (first != end))
103     Записывает в result.first значение first
104     Записывает в result.second значение end
105     Записывает в result.matched значение (first != end)
106     Записывает в N значение -1
107     Возвращает true
109 Возвращает false
```

<a id="sym-1742065"></a>

## boost::u32regex_token_iterator_implementation::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 111 · function

```
bool boost::u32regex_token_iterator_implementation::compare(const u32regex_token_iterator_implementation & that)
```

AST · строки 111–120

```
113 Если (this == &that)
113   Возвращает true
114 Возвращает (&re.get_data() == &that.re.get_data()) && (end == that.end) && (flags == that.flags) && (N == that.N) && (what[0].first == that.what[0].first) && (what[0].second == that.what[0].second)
```

<a id="sym-1742066"></a>

## boost::u32regex_token_iterator_implementation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 121 · function

```
const value_type & boost::u32regex_token_iterator_implementation::get()
```

Границы Ctags · строки 121–122

```
122 Возвращает result
```

<a id="sym-1742067"></a>

## boost::u32regex_token_iterator_implementation::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 123 · function

```
bool boost::u32regex_token_iterator_implementation::next()
```

AST · строки 123–151

```
125 Если (N == -1)
126   Возвращает false
127 Если (N+1 < (int)subs.size())
129   Операция — ++N
130   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[subs[N]])
131   Возвращает true
135 Объявляет — BidirectionalIterator last_end(what[0].second);
136 Если (u32regex_search(last_end, end, what, re, ((what[0].first == what[0].second) ? flags | regex_constants::match_not_initial_null : flags), base))
138   Записывает в N значение 0
139   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[subs[N]])
140   Возвращает true
142 Иначе
142   Если ((last_end != end) && (subs[0] == -1))
144     Записывает в N значение -1
145     Записывает в result.first значение last_end
146     Записывает в result.second значение end
147     Записывает в result.matched значение (last_end != end)
148     Возвращает true
150 Возвращает false
```

<a id="sym-1742068"></a>

## boost::u32regex_token_iterator_implementation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 153 · prototype

```
u32regex_token_iterator_implementation & boost::u32regex_token_iterator_implementation::operator =(const u32regex_token_iterator_implementation &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742069"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 171 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1742070"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 172 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,int submatch=0,match_flag_type m=match_default)
```

AST · строки 172–178

```
174 Инициализирует — : pdata(new impl(&re, b, submatch, m))
176 Если (!pdata->init(a))
177   Вызывает pdata.reset()
```

<a id="sym-1742071"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 179 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const std::vector<int> & submatches,match_flag_type m=match_default)
```

AST · строки 179–185

```
181 Инициализирует — : pdata(new impl(&re, b, submatches, m))
183 Если (!pdata->init(a))
184   Вызывает pdata.reset()
```

<a id="sym-1742072"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 190 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const T & submatches,match_flag_type m=match_default)
```

AST · строки 190–196

```
192 Инициализирует — : pdata(new impl(&re, b, submatches, m))
194 Если (!pdata->init(a))
195   Вызывает pdata.reset()
```

<a id="sym-1742073"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 199 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const int (& submatches)[N],match_flag_type m=match_default)
```

AST · строки 199–205

```
201 Инициализирует — : pdata(new impl(&re, b, submatches, m))
203 Если (!pdata->init(a))
204   Вызывает pdata.reset()
```

<a id="sym-1742074"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 207 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator(const u32regex_token_iterator & that)
```

AST · строки 207–208

```
208 Инициализирует — : pdata(that.pdata)
208 Пустое тело функции.
```

<a id="sym-1742075"></a>

## boost::u32regex_token_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 209 · function

```
u32regex_token_iterator & boost::u32regex_token_iterator::operator =(const u32regex_token_iterator & that)
```

Границы Ctags · строки 209–213

```
211 Записывает в pdata значение that.pdata
212 Возвращает *this
```

<a id="sym-1742076"></a>

## boost::u32regex_token_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 214 · function

```
bool boost::u32regex_token_iterator::operator ==(const u32regex_token_iterator & that) const
```

AST · строки 214–219

```
216 Если ((pdata.get() == 0) || (that.pdata.get() == 0))
217   Возвращает pdata.get() == that.pdata.get()
218 Возвращает pdata->compare(*(that.pdata.get()))
```

<a id="sym-1742077"></a>

## boost::u32regex_token_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 220 · function

```
bool boost::u32regex_token_iterator::operator !=(const u32regex_token_iterator & that) const
```

AST · строки 220–221

```
221 Возвращает !(*this == that)
```

<a id="sym-1742078"></a>

## boost::u32regex_token_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 222 · function

```
const value_type & boost::u32regex_token_iterator::operator *() const
```

Возвращает результат pdata->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 222–223

```
223 Возвращает pdata->get()
```

<a id="sym-1742079"></a>

## boost::u32regex_token_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 224 · function

```
const value_type * boost::u32regex_token_iterator::operator ->() const
```

AST · строки 224–225

```
225 Возвращает &(pdata->get())
```

<a id="sym-1742080"></a>

## boost::u32regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 226 · function

```
u32regex_token_iterator & boost::u32regex_token_iterator::operator ++()
```

Границы Ctags · строки 226–234

```
228 Вызывает cow()
229 Если (0 == pdata->next())
231   Вызывает pdata.reset()
233 Возвращает *this
```

<a id="sym-1742081"></a>

## boost::u32regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 235 · function

```
u32regex_token_iterator boost::u32regex_token_iterator::operator ++(int)
```

AST · строки 235–240

```
237 Объявляет — u32regex_token_iterator result(*this);
238 Операция — ++(*this)
239 Возвращает result
```

<a id="sym-1742082"></a>

## boost::u32regex_token_iterator::cow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 245 · function

```
void boost::u32regex_token_iterator::cow()
```

AST · строки 245–252

```
248 Если (pdata.get() && !pdata.unique())
250   Вызывает pdata.reset(new impl(*(pdata.get())))
```

<a id="sym-1742083"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 260 · function

```
u32regex_token_iterator<const char * > boost::make_u32regex_token_iterator(const char * p,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 260–263

```
262 Возвращает u32regex_token_iterator<const char*>(p, p+std::strlen(p), e, submatch, m)
```

<a id="sym-1742084"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 265 · function

```
u32regex_token_iterator<const wchar_t * > boost::make_u32regex_token_iterator(const wchar_t * p,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 265–268

```
267 Возвращает u32regex_token_iterator<const wchar_t*>(p, p+std::wcslen(p), e, submatch, m)
```

<a id="sym-1742085"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 271 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const UChar * p,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 271–274

```
273 Возвращает u32regex_token_iterator<const UChar*>(p, p+u_strlen(p), e, submatch, m)
```

<a id="sym-1742086"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 277 · function

```
u32regex_token_iterator<typename std::basic_string<charT,Traits,Alloc>::const_iterator> boost::make_u32regex_token_iterator(const std::basic_string<charT,Traits,Alloc> & p,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 277–281

```
279 Операция — typedef typename std::basic_string<charT, Traits, Alloc>::const_iterator iter_type;
280 Возвращает u32regex_token_iterator<iter_type>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1742087"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 282 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 282–285

```
284 Возвращает u32regex_token_iterator<const UChar*>(s.getBuffer(), s.getBuffer() + s.length(), e, submatch, m)
```

<a id="sym-1742088"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 289 · function

```
u32regex_token_iterator<const char * > boost::make_u32regex_token_iterator(const char * p,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 289–292

```
291 Возвращает u32regex_token_iterator<const char*>(p, p+std::strlen(p), e, submatch, m)
```

<a id="sym-1742089"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 295 · function

```
u32regex_token_iterator<const wchar_t * > boost::make_u32regex_token_iterator(const wchar_t * p,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 295–298

```
297 Возвращает u32regex_token_iterator<const wchar_t*>(p, p+std::wcslen(p), e, submatch, m)
```

<a id="sym-1742090"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 302 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const UChar * p,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 302–305

```
304 Возвращает u32regex_token_iterator<const UChar*>(p, p+u_strlen(p), e, submatch, m)
```

<a id="sym-1742091"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 308 · function

```
u32regex_token_iterator<typename std::basic_string<charT,Traits,Alloc>::const_iterator> boost::make_u32regex_token_iterator(const std::basic_string<charT,Traits,Alloc> & p,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 308–312

```
310 Операция — typedef typename std::basic_string<charT, Traits, Alloc>::const_iterator iter_type;
311 Возвращает u32regex_token_iterator<iter_type>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1742092"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 314 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 314–317

```
316 Возвращает u32regex_token_iterator<const UChar*>(s.getBuffer(), s.getBuffer() + s.length(), e, submatch, m)
```

<a id="sym-1742093"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 320 · function

```
u32regex_token_iterator<const char * > boost::make_u32regex_token_iterator(const char * p,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 320–323

```
322 Возвращает u32regex_token_iterator<const char*>(p, p+std::strlen(p), e, submatch, m)
```

<a id="sym-1742094"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 325 · function

```
u32regex_token_iterator<const wchar_t * > boost::make_u32regex_token_iterator(const wchar_t * p,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 325–328

```
327 Возвращает u32regex_token_iterator<const wchar_t*>(p, p+std::wcslen(p), e, submatch, m)
```

<a id="sym-1742095"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 331 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const UChar * p,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 331–334

```
333 Возвращает u32regex_token_iterator<const UChar*>(p, p+u_strlen(p), e, submatch, m)
```

<a id="sym-1742096"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 337 · function

```
u32regex_token_iterator<typename std::basic_string<charT,Traits,Alloc>::const_iterator> boost::make_u32regex_token_iterator(const std::basic_string<charT,Traits,Alloc> & p,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 337–341

```
339 Операция — typedef typename std::basic_string<charT, Traits, Alloc>::const_iterator iter_type;
340 Возвращает u32regex_token_iterator<iter_type>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1742097"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/u32regex_token_iterator.hpp, строка 342 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 342–345

```
344 Возвращает u32regex_token_iterator<const UChar*>(s.getBuffer(), s.getBuffer() + s.length(), e, submatch, m)
```

<a id="sym-1742098"></a>

## boost::detail::is_high_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 87 · function

```
bool boost::detail::is_high_surrogate(::boost::uint16_t v)
```

AST · строки 87–90

```
89 Возвращает (v & 0xFFFFFC00u) == 0xd800u
```

<a id="sym-1742099"></a>

## boost::detail::is_low_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 91 · function

```
bool boost::detail::is_low_surrogate(::boost::uint16_t v)
```

AST · строки 91–94

```
93 Возвращает (v & 0xFFFFFC00u) == 0xdc00u
```

<a id="sym-1742100"></a>

## boost::detail::is_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 96 · function

```
bool boost::detail::is_surrogate(T v)
```

AST · строки 96–99

```
98 Возвращает (v & 0xFFFFF800u) == 0xd800
```

<a id="sym-1742101"></a>

## boost::detail::utf8_byte_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 101 · function

```
unsigned boost::detail::utf8_byte_count(boost::uint8_t c)
```

AST · строки 101–113

```
105 Объявляет — boost::uint8_t mask = 0x80u;
106 Объявляет — unsigned result = 0;
107 Цикл с условием — while(c & mask)
109   Операция — ++result
110   Обновляет mask операцией >>= с 1
112 Возвращает (result == 0) ? 1 : ((result > 4) ? 4 : result)
```

<a id="sym-1742102"></a>

## boost::detail::utf8_trailing_byte_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 115 · function

```
unsigned boost::detail::utf8_trailing_byte_count(boost::uint8_t c)
```

AST · строки 115–118

```
117 Возвращает utf8_byte_count(c) - 1
```

<a id="sym-1742103"></a>

## boost::detail::invalid_utf32_code_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 127 · function

```
BOOST_NORETURN void boost::detail::invalid_utf32_code_point(::boost::uint32_t val)
```

AST · строки 127–137

```
129 Ветка препроцессора — #ifndef BOOST_NO_STD_LOCALE
130   Объявляет — std::stringstream ss;
131   Операция — ss << "Invalid UTF-32 code point U+" << std::showbase << std::hex << val << " encountered while trying to encode UTF-16 sequence"
132   Объявляет — std::out_of_range e(ss.str());
133   Ветка препроцессора — #else
134     Объявляет — std::out_of_range e("Invalid UTF-32 code point encountered while trying to encode UTF-16 sequence");
136 Вызывает boost::throw_exception(e)
```

<a id="sym-1742104"></a>

## boost::u32_to_u16_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 162 · function

```
reference boost::u32_to_u16_iterator::operator *() const
```

AST · строки 162–167

```
164 Если (m_current == 2)
165   Вызывает extract_current()
166 Возвращает m_values[m_current]
```

<a id="sym-1742105"></a>

## boost::u32_to_u16_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 168 · function

```
bool boost::u32_to_u16_iterator::operator ==(const u32_to_u16_iterator & that) const
```

AST · строки 168–177

```
170 Если (m_position == that.m_position)
174   Возвращает (m_current + that.m_current) & 1u ? false : true
176 Возвращает false
```

<a id="sym-1742106"></a>

## boost::u32_to_u16_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 178 · function

```
bool boost::u32_to_u16_iterator::operator !=(const u32_to_u16_iterator & that) const
```

AST · строки 178–181

```
180 Возвращает !(*this == that)
```

<a id="sym-1742107"></a>

## boost::u32_to_u16_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 182 · function

```
u32_to_u16_iterator & boost::u32_to_u16_iterator::operator ++()
```

Границы Ctags · строки 182–200

```
186 Если (m_current == 2)
189   Вызывает extract_current()
192 Операция — ++m_current
194 Если (m_values[m_current] == 0)
196   Записывает в m_current значение 2
197   Операция — ++m_position
199 Возвращает *this
```

<a id="sym-1742108"></a>

## boost::u32_to_u16_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 201 · function

```
u32_to_u16_iterator boost::u32_to_u16_iterator::operator ++(int)
```

AST · строки 201–206

```
203 Объявляет — u32_to_u16_iterator r(*this);
204 Операция — ++(*this)
205 Возвращает r
```

<a id="sym-1742109"></a>

## boost::u32_to_u16_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 207 · function

```
u32_to_u16_iterator & boost::u32_to_u16_iterator::operator --()
```

Границы Ctags · строки 207–221

```
209 Если (m_current != 1)
212   Операция — --m_position
213   Вызывает extract_current()
214   Записывает в m_current значение m_values[1] ? 1 : 0
216 Иначе
218   Записывает в m_current значение 0
220 Возвращает *this
```

<a id="sym-1742110"></a>

## boost::u32_to_u16_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 222 · function

```
u32_to_u16_iterator boost::u32_to_u16_iterator::operator --(int)
```

AST · строки 222–227

```
224 Объявляет — u32_to_u16_iterator r(*this);
225 Операция — --(*this)
226 Возвращает r
```

<a id="sym-1742111"></a>

## boost::u32_to_u16_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 228 · function

```
BaseIterator boost::u32_to_u16_iterator::base() const
```

AST · строки 228–231

```
230 Возвращает m_position
```

<a id="sym-1742112"></a>

## boost::u32_to_u16_iterator::u32_to_u16_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 233 · function

```
boost::u32_to_u16_iterator::u32_to_u16_iterator()
```

AST · строки 233–238

```
233 Инициализирует — : m_position(), m_current(0)
235 Записывает в m_values[0] значение 0
236 Записывает в m_values[1] значение 0
237 Записывает в m_values[2] значение 0
```

<a id="sym-1742113"></a>

## boost::u32_to_u16_iterator::u32_to_u16_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 239 · function

```
boost::u32_to_u16_iterator::u32_to_u16_iterator(BaseIterator b)
```

AST · строки 239–244

```
239 Инициализирует — : m_position(b), m_current(2)
241 Записывает в m_values[0] значение 0
242 Записывает в m_values[1] значение 0
243 Записывает в m_values[2] значение 0
```

<a id="sym-1742114"></a>

## boost::u32_to_u16_iterator::extract_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 247 · function

```
void boost::u32_to_u16_iterator::extract_current() const
```

AST · строки 247–272

```
250 Объявляет — ::boost::uint32_t v = *m_position;
251 Если (v >= 0x10000u)
253   Если (v > 0x10FFFFu)
254     Вызывает detail::invalid_utf32_code_point(*m_position)
256   Записывает в m_values[0] значение static_cast<U16Type>(v >> 10) + detail::high_surrogate_base
257   Записывает в m_values[1] значение static_cast<U16Type>(v & detail::ten_bit_mask) + detail::low_surrogate_base
258   Записывает в m_current значение 0
259   Вызывает BOOST_REGEX_ASSERT(detail::is_high_surrogate(m_values[0]))
260   Вызывает BOOST_REGEX_ASSERT(detail::is_low_surrogate(m_values[1]))
262 Иначе
265   Записывает в m_values[0] значение static_cast<U16Type>(*m_position)
266   Записывает в m_values[1] значение 0
267   Записывает в m_current значение 0
269   Если (detail::is_surrogate(m_values[0]))
270     Вызывает detail::invalid_utf32_code_point(*m_position)
```

<a id="sym-1742115"></a>

## boost::u16_to_u32_iterator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 282 · prototype

```
boost::u16_to_u32_iterator::BOOST_STATIC_CONSTANT(U32Type,pending_read=0xffffffffu)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
special values for pending iterator reads:
```

<a id="sym-1742116"></a>

## boost::u16_to_u32_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 298 · function

```
reference boost::u16_to_u32_iterator::operator *() const
```

AST · строки 298–303

```
300 Если (m_value == pending_read)
301   Вызывает extract_current()
302 Возвращает m_value
```

<a id="sym-1742117"></a>

## boost::u16_to_u32_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 304 · function

```
bool boost::u16_to_u32_iterator::operator ==(const u16_to_u32_iterator & that) const
```

Результат определяет оператор == для левого операнда m_position и правого операнда that.m_position.

AST · строки 304–307

```
306 Возвращает m_position == that.m_position
```

<a id="sym-1742118"></a>

## boost::u16_to_u32_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 308 · function

```
bool boost::u16_to_u32_iterator::operator !=(const u16_to_u32_iterator & that) const
```

AST · строки 308–311

```
310 Возвращает !(*this == that)
```

<a id="sym-1742119"></a>

## boost::u16_to_u32_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 312 · function

```
u16_to_u32_iterator & boost::u16_to_u32_iterator::operator ++()
```

Границы Ctags · строки 312–319

```
315 Если (detail::is_high_surrogate(*m_position))
315   Операция — ++m_position
316 Операция — ++m_position
317 Записывает в m_value значение pending_read
318 Возвращает *this
```

<a id="sym-1742120"></a>

## boost::u16_to_u32_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 320 · function

```
u16_to_u32_iterator boost::u16_to_u32_iterator::operator ++(int)
```

AST · строки 320–325

```
322 Объявляет — u16_to_u32_iterator r(*this);
323 Операция — ++(*this)
324 Возвращает r
```

<a id="sym-1742121"></a>

## boost::u16_to_u32_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 326 · function

```
u16_to_u32_iterator & boost::u16_to_u32_iterator::operator --()
```

Границы Ctags · строки 326–334

```
328 Операция — --m_position
330 Если (detail::is_low_surrogate(*m_position))
331   Операция — --m_position
332 Записывает в m_value значение pending_read
333 Возвращает *this
```

<a id="sym-1742122"></a>

## boost::u16_to_u32_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 335 · function

```
u16_to_u32_iterator boost::u16_to_u32_iterator::operator --(int)
```

AST · строки 335–340

```
337 Объявляет — u16_to_u32_iterator r(*this);
338 Операция — --(*this)
339 Возвращает r
```

<a id="sym-1742123"></a>

## boost::u16_to_u32_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 341 · function

```
BaseIterator boost::u16_to_u32_iterator::base() const
```

AST · строки 341–344

```
343 Возвращает m_position
```

<a id="sym-1742124"></a>

## boost::u16_to_u32_iterator::u16_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 346 · function

```
boost::u16_to_u32_iterator::u16_to_u32_iterator()
```

AST · строки 346–349

```
346 Инициализирует — : m_position()
348 Записывает в m_value значение pending_read
```

<a id="sym-1742125"></a>

## boost::u16_to_u32_iterator::u16_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 350 · function

```
boost::u16_to_u32_iterator::u16_to_u32_iterator(BaseIterator b)
```

AST · строки 350–353

```
350 Инициализирует — : m_position(b)
352 Записывает в m_value значение pending_read
```

<a id="sym-1742126"></a>

## boost::u16_to_u32_iterator::u16_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 357 · function

```
boost::u16_to_u32_iterator::u16_to_u32_iterator(BaseIterator b,BaseIterator start,BaseIterator end)
```

AST · строки 357–381

```
357 Инициализирует — : m_position(b)
359 Записывает в m_value значение pending_read
365 Объявляет — boost::uint16_t val;
366 Если (start != end)
368   Если ((b != start) && (b != end))
370     Записывает в val значение *b
371     Если (detail::is_surrogate(val) && ((val & 0xFC00u) == 0xDC00u))
372       Вызывает invalid_code_point(val)
374   Записывает в val значение *start
375   Если (detail::is_surrogate(val) && ((val & 0xFC00u) == 0xDC00u))
376     Вызывает invalid_code_point(val)
377   Записывает в val значение *--end
378   Если (detail::is_high_surrogate(val))
379     Вызывает invalid_code_point(val)
```

<a id="sym-1742127"></a>

## boost::u16_to_u32_iterator::invalid_code_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 383 · function

```
void boost::u16_to_u32_iterator::invalid_code_point(::boost::uint16_t val)
```

AST · строки 383–393

```
385 Ветка препроцессора — #ifndef BOOST_NO_STD_LOCALE
386   Объявляет — std::stringstream ss;
387   Операция — ss << "Misplaced UTF-16 surrogate U+" << std::showbase << std::hex << val << " encountered while trying to encode UTF-32 sequence"
388   Объявляет — std::out_of_range e(ss.str());
389   Ветка препроцессора — #else
390     Объявляет — std::out_of_range e("Misplaced UTF-16 surrogate encountered while trying to encode UTF-32 sequence");
392 Вызывает boost::throw_exception(e)
```

<a id="sym-1742128"></a>

## boost::u16_to_u32_iterator::extract_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 394 · function

```
void boost::u16_to_u32_iterator::extract_current() const
```

AST · строки 394–411

```
396 Записывает в m_value значение static_cast<U32Type>(static_cast< ::boost::uint16_t>(*m_position))
398 Если (detail::is_high_surrogate(*m_position))
401   Объявляет — BaseIterator next(m_position);
402   Объявляет — ::boost::uint16_t t = *++next;
403   Если ((t & 0xFC00u) != 0xDC00u)
404     Вызывает invalid_code_point(t)
405   Записывает в m_value значение (m_value - detail::high_surrogate_base) << 10
406   Обновляет m_value операцией |= с (static_cast<U32Type>(static_cast< ::boost::uint16_t>(t)) & detail::ten_bit_mask)
409 Если (detail::is_surrogate(m_value))
410   Вызывает invalid_code_point(static_cast< ::boost::uint16_t>(m_value))
```

<a id="sym-1742129"></a>

## boost::u32_to_u8_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 433 · function

```
reference boost::u32_to_u8_iterator::operator *() const
```

AST · строки 433–438

```
435 Если (m_current == 4)
436   Вызывает extract_current()
437 Возвращает m_values[m_current]
```

<a id="sym-1742130"></a>

## boost::u32_to_u8_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 439 · function

```
bool boost::u32_to_u8_iterator::operator ==(const u32_to_u8_iterator & that) const
```

AST · строки 439–449

```
441 Если (m_position == that.m_position)
445   Возвращает (m_current == that.m_current) || (((m_current | that.m_current) & 3) == 0)
448 Возвращает false
```

<a id="sym-1742131"></a>

## boost::u32_to_u8_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 450 · function

```
bool boost::u32_to_u8_iterator::operator !=(const u32_to_u8_iterator & that) const
```

AST · строки 450–453

```
452 Возвращает !(*this == that)
```

<a id="sym-1742132"></a>

## boost::u32_to_u8_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 454 · function

```
u32_to_u8_iterator & boost::u32_to_u8_iterator::operator ++()
```

Границы Ctags · строки 454–472

```
458 Если (m_current == 4)
461   Вызывает extract_current()
464 Операция — ++m_current
466 Если (m_values[m_current] == 0)
468   Записывает в m_current значение 4
469   Операция — ++m_position
471 Возвращает *this
```

<a id="sym-1742133"></a>

## boost::u32_to_u8_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 473 · function

```
u32_to_u8_iterator boost::u32_to_u8_iterator::operator ++(int)
```

AST · строки 473–478

```
475 Объявляет — u32_to_u8_iterator r(*this);
476 Операция — ++(*this)
477 Возвращает r
```

<a id="sym-1742134"></a>

## boost::u32_to_u8_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 479 · function

```
u32_to_u8_iterator & boost::u32_to_u8_iterator::operator --()
```

Границы Ctags · строки 479–492

```
481 Если ((m_current & 3) == 0)
483   Операция — --m_position
484   Вызывает extract_current()
485   Записывает в m_current значение 3
486   Цикл с условием — while(m_current && (m_values[m_current] == 0))
487     Операция — --m_current
489 Иначе
490   Операция — --m_current
491 Возвращает *this
```

<a id="sym-1742135"></a>

## boost::u32_to_u8_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 493 · function

```
u32_to_u8_iterator boost::u32_to_u8_iterator::operator --(int)
```

AST · строки 493–498

```
495 Объявляет — u32_to_u8_iterator r(*this);
496 Операция — --(*this)
497 Возвращает r
```

<a id="sym-1742136"></a>

## boost::u32_to_u8_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 499 · function

```
BaseIterator boost::u32_to_u8_iterator::base() const
```

AST · строки 499–502

```
501 Возвращает m_position
```

<a id="sym-1742137"></a>

## boost::u32_to_u8_iterator::u32_to_u8_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 504 · function

```
boost::u32_to_u8_iterator::u32_to_u8_iterator()
```

AST · строки 504–511

```
504 Инициализирует — : m_position(), m_current(0)
506 Записывает в m_values[0] значение 0
507 Записывает в m_values[1] значение 0
508 Записывает в m_values[2] значение 0
509 Записывает в m_values[3] значение 0
510 Записывает в m_values[4] значение 0
```

<a id="sym-1742138"></a>

## boost::u32_to_u8_iterator::u32_to_u8_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 512 · function

```
boost::u32_to_u8_iterator::u32_to_u8_iterator(BaseIterator b)
```

AST · строки 512–519

```
512 Инициализирует — : m_position(b), m_current(4)
514 Записывает в m_values[0] значение 0
515 Записывает в m_values[1] значение 0
516 Записывает в m_values[2] значение 0
517 Записывает в m_values[3] значение 0
518 Записывает в m_values[4] значение 0
```

<a id="sym-1742139"></a>

## boost::u32_to_u8_iterator::extract_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 522 · function

```
void boost::u32_to_u8_iterator::extract_current() const
```

AST · строки 522–556

```
524 Объявляет — boost::uint32_t c = *m_position;
525 Если (c > 0x10FFFFu)
526   Вызывает detail::invalid_utf32_code_point(c)
527 Если (c < 0x80u)
529   Записывает в m_values[0] значение static_cast<unsigned char>(c)
530   Записывает в m_values[1] значение static_cast<unsigned char>(0u)
531   Записывает в m_values[2] значение static_cast<unsigned char>(0u)
532   Записывает в m_values[3] значение static_cast<unsigned char>(0u)
534 Иначе
534   Если (c < 0x800u)
536     Записывает в m_values[0] значение static_cast<unsigned char>(0xC0u + (c >> 6))
537     Записывает в m_values[1] значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
538     Записывает в m_values[2] значение static_cast<unsigned char>(0u)
539     Записывает в m_values[3] значение static_cast<unsigned char>(0u)
541   Иначе
541     Если (c < 0x10000u)
543       Записывает в m_values[0] значение static_cast<unsigned char>(0xE0u + (c >> 12))
544       Записывает в m_values[1] значение static_cast<unsigned char>(0x80u + ((c >> 6) & 0x3Fu))
545       Записывает в m_values[2] значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
546       Записывает в m_values[3] значение static_cast<unsigned char>(0u)
548     Иначе
550       Записывает в m_values[0] значение static_cast<unsigned char>(0xF0u + (c >> 18))
551       Записывает в m_values[1] значение static_cast<unsigned char>(0x80u + ((c >> 12) & 0x3Fu))
552       Записывает в m_values[2] значение static_cast<unsigned char>(0x80u + ((c >> 6) & 0x3Fu))
553       Записывает в m_values[3] значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
555 Записывает в m_current значение 0
```

<a id="sym-1742140"></a>

## boost::u8_to_u32_iterator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 566 · prototype

```
boost::u8_to_u32_iterator::BOOST_STATIC_CONSTANT(U32Type,pending_read=0xffffffffu)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
special values for pending iterator reads:
```

<a id="sym-1742141"></a>

## boost::u8_to_u32_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 582 · function

```
reference boost::u8_to_u32_iterator::operator *() const
```

AST · строки 582–587

```
584 Если (m_value == pending_read)
585   Вызывает extract_current()
586 Возвращает m_value
```

<a id="sym-1742142"></a>

## boost::u8_to_u32_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 588 · function

```
bool boost::u8_to_u32_iterator::operator ==(const u8_to_u32_iterator & that) const
```

Результат определяет оператор == для левого операнда m_position и правого операнда that.m_position.

AST · строки 588–591

```
590 Возвращает m_position == that.m_position
```

<a id="sym-1742143"></a>

## boost::u8_to_u32_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 592 · function

```
bool boost::u8_to_u32_iterator::operator !=(const u8_to_u32_iterator & that) const
```

AST · строки 592–595

```
594 Возвращает !(*this == that)
```

<a id="sym-1742144"></a>

## boost::u8_to_u32_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 596 · function

```
u8_to_u32_iterator & boost::u8_to_u32_iterator::operator ++()
```

Границы Ctags · строки 596–620

```
599 Если ((static_cast<boost::uint8_t>(*m_position) & 0xC0) == 0x80)
600   Вызывает invalid_sequence()
602 Объявляет — unsigned c = detail::utf8_byte_count(*m_position);
603 Если (m_value == pending_read)
606   Цикл — for(unsigned i = 0; i < c; ++i)
608     Операция — ++m_position
610     Если ((i != c - 1) && ((static_cast<boost::uint8_t>(*m_position) & 0xC0) != 0x80))
611       Вызывает invalid_sequence()
614 Иначе
616   Вызывает std::advance(m_position, c)
618 Записывает в m_value значение pending_read
619 Возвращает *this
```

<a id="sym-1742145"></a>

## boost::u8_to_u32_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 621 · function

```
u8_to_u32_iterator boost::u8_to_u32_iterator::operator ++(int)
```

AST · строки 621–626

```
623 Объявляет — u8_to_u32_iterator r(*this);
624 Операция — ++(*this)
625 Возвращает r
```

<a id="sym-1742146"></a>

## boost::u8_to_u32_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 627 · function

```
u8_to_u32_iterator & boost::u8_to_u32_iterator::operator --()
```

Границы Ctags · строки 627–637

```
630 Объявляет — unsigned count = 0;
631 Цикл с условием — while((*--m_position & 0xC0u) == 0x80u)
631   Операция — ++count
633 Если (count != detail::utf8_trailing_byte_count(*m_position))
634   Вызывает invalid_sequence()
635 Записывает в m_value значение pending_read
636 Возвращает *this
```

<a id="sym-1742147"></a>

## boost::u8_to_u32_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 638 · function

```
u8_to_u32_iterator boost::u8_to_u32_iterator::operator --(int)
```

AST · строки 638–643

```
640 Объявляет — u8_to_u32_iterator r(*this);
641 Операция — --(*this)
642 Возвращает r
```

<a id="sym-1742148"></a>

## boost::u8_to_u32_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 644 · function

```
BaseIterator boost::u8_to_u32_iterator::base() const
```

AST · строки 644–647

```
646 Возвращает m_position
```

<a id="sym-1742149"></a>

## boost::u8_to_u32_iterator::u8_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 649 · function

```
boost::u8_to_u32_iterator::u8_to_u32_iterator()
```

AST · строки 649–652

```
649 Инициализирует — : m_position()
651 Записывает в m_value значение pending_read
```

<a id="sym-1742150"></a>

## boost::u8_to_u32_iterator::u8_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 653 · function

```
boost::u8_to_u32_iterator::u8_to_u32_iterator(BaseIterator b)
```

AST · строки 653–656

```
653 Инициализирует — : m_position(b)
655 Записывает в m_value значение pending_read
```

<a id="sym-1742151"></a>

## boost::u8_to_u32_iterator::u8_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 660 · function

```
boost::u8_to_u32_iterator::u8_to_u32_iterator(BaseIterator b,BaseIterator start,BaseIterator end)
```

AST · строки 660–685

```
660 Инициализирует — : m_position(b)
662 Записывает в m_value значение pending_read
668 Если (start != end)
670   Объявляет — unsigned char v = *start;
671   Если ((v & 0xC0u) == 0x80u)
672     Вызывает invalid_sequence()
673   Если ((b != start) && (b != end) && ((*b & 0xC0u) == 0x80u))
674     Вызывает invalid_sequence()
675   Объявляет — BaseIterator pos = end;
676   Тело цикла — do
678     Записывает в v значение *--pos
676   Условие продолжения — ((start != pos) && ((v & 0xC0u) == 0x80u))
681   Объявляет — std::ptrdiff_t extra = detail::utf8_byte_count(v);
682   Если (std::distance(pos, end) < extra)
683     Вызывает invalid_sequence()
```

<a id="sym-1742152"></a>

## boost::u8_to_u32_iterator::invalid_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 687 · function

```
void boost::u8_to_u32_iterator::invalid_sequence()
```

AST · строки 687–691

```
689 Объявляет — std::out_of_range e("Invalid UTF-8 sequence encountered while trying to encode UTF-32 character");
690 Вызывает boost::throw_exception(e)
```

<a id="sym-1742153"></a>

## boost::u8_to_u32_iterator::extract_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 692 · function

```
void boost::u8_to_u32_iterator::extract_current() const
```

AST · строки 692–730

```
694 Записывает в m_value значение static_cast<U32Type>(static_cast< ::boost::uint8_t>(*m_position))
696 Если ((m_value & 0xC0u) == 0x80u)
697   Вызывает invalid_sequence()
699 Объявляет — unsigned extra = detail::utf8_trailing_byte_count(*m_position);
701 Объявляет — BaseIterator next(m_position);
702 Цикл — for(unsigned c = 0; c < extra; ++c)
704   Операция — ++next
705   Обновляет m_value операцией <<= с 6
707   Если ((static_cast<boost::uint8_t>(*next) & 0xC0) != 0x80)
708     Вызывает invalid_sequence()
709   Обновляет m_value операцией += с static_cast<boost::uint8_t>(*next) & 0x3Fu
713 Объявляет — static const boost::uint32_t masks[4] = { 0x7Fu, 0x7FFu, 0xFFFFu, 0x1FFFFFu, };
720 Обновляет m_value операцией &= с masks[extra]
722 Если (m_value > static_cast<U32Type>(0x10FFFFu))
723   Вызывает invalid_sequence()
725 Если ((m_value >= static_cast<U32Type>(0xD800)) && (m_value <= static_cast<U32Type>(0xDFFF)))
726   Вызывает invalid_sequence()
728 Если ((extra > 0) && (m_value <= static_cast<U32Type>(masks[extra - 1])))
729   Вызывает invalid_sequence()
```

<a id="sym-1742154"></a>

## boost::utf16_output_iterator::utf16_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 745 · function

```
boost::utf16_output_iterator::utf16_output_iterator(const BaseIterator & b)
```

AST · строки 745–746

```
746 Инициализирует — : m_position(b)
746 Пустое тело функции.
```

<a id="sym-1742155"></a>

## boost::utf16_output_iterator::utf16_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 747 · function

```
boost::utf16_output_iterator::utf16_output_iterator(const utf16_output_iterator & that)
```

AST · строки 747–748

```
748 Инициализирует — : m_position(that.m_position)
748 Пустое тело функции.
```

<a id="sym-1742156"></a>

## boost::utf16_output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 749 · function

```
utf16_output_iterator & boost::utf16_output_iterator::operator =(const utf16_output_iterator & that)
```

Границы Ctags · строки 749–753

```
751 Записывает в m_position значение that.m_position
752 Возвращает *this
```

<a id="sym-1742157"></a>

## boost::utf16_output_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 754 · function

```
const utf16_output_iterator & boost::utf16_output_iterator::operator *() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 754–757

```
756 Возвращает *this
```

<a id="sym-1742158"></a>

## boost::utf16_output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 758 · function

```
void boost::utf16_output_iterator::operator =(boost::uint32_t val) const
```

Передаёт управление push с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 758–761

```
760 Вызывает push(val)
```

<a id="sym-1742159"></a>

## boost::utf16_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 762 · function

```
utf16_output_iterator & boost::utf16_output_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 762–765

```
764 Возвращает *this
```

<a id="sym-1742160"></a>

## boost::utf16_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 766 · function

```
utf16_output_iterator & boost::utf16_output_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 766–769

```
768 Возвращает *this
```

<a id="sym-1742161"></a>

## boost::utf16_output_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 770 · function

```
BaseIterator boost::utf16_output_iterator::base() const
```

AST · строки 770–773

```
772 Возвращает m_position
```

<a id="sym-1742162"></a>

## boost::utf16_output_iterator::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 775 · function

```
void boost::utf16_output_iterator::push(boost::uint32_t v) const
```

AST · строки 775–794

```
777 Если (v >= 0x10000u)
780   Если (v > 0x10FFFFu)
781     Вызывает detail::invalid_utf32_code_point(v)
783   Записывает в *m_position++ значение static_cast<boost::uint16_t>(v >> 10) + detail::high_surrogate_base
784   Записывает в *m_position++ значение static_cast<boost::uint16_t>(v & detail::ten_bit_mask) + detail::low_surrogate_base
786 Иначе
790   Если (detail::is_surrogate(v))
791     Вызывает detail::invalid_utf32_code_point(v)
792   Записывает в *m_position++ значение static_cast<boost::uint16_t>(v)
```

<a id="sym-1742163"></a>

## boost::utf8_output_iterator::utf8_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 808 · function

```
boost::utf8_output_iterator::utf8_output_iterator(const BaseIterator & b)
```

AST · строки 808–809

```
809 Инициализирует — : m_position(b)
809 Пустое тело функции.
```

<a id="sym-1742164"></a>

## boost::utf8_output_iterator::utf8_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 810 · function

```
boost::utf8_output_iterator::utf8_output_iterator(const utf8_output_iterator & that)
```

AST · строки 810–811

```
811 Инициализирует — : m_position(that.m_position)
811 Пустое тело функции.
```

<a id="sym-1742165"></a>

## boost::utf8_output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 812 · function

```
utf8_output_iterator & boost::utf8_output_iterator::operator =(const utf8_output_iterator & that)
```

Границы Ctags · строки 812–816

```
814 Записывает в m_position значение that.m_position
815 Возвращает *this
```

<a id="sym-1742166"></a>

## boost::utf8_output_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 817 · function

```
const utf8_output_iterator & boost::utf8_output_iterator::operator *() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 817–820

```
819 Возвращает *this
```

<a id="sym-1742167"></a>

## boost::utf8_output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 821 · function

```
void boost::utf8_output_iterator::operator =(boost::uint32_t val) const
```

Передаёт управление push с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 821–824

```
823 Вызывает push(val)
```

<a id="sym-1742168"></a>

## boost::utf8_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 825 · function

```
utf8_output_iterator & boost::utf8_output_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 825–828

```
827 Возвращает *this
```

<a id="sym-1742169"></a>

## boost::utf8_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 829 · function

```
utf8_output_iterator & boost::utf8_output_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 829–832

```
831 Возвращает *this
```

<a id="sym-1742170"></a>

## boost::utf8_output_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 833 · function

```
BaseIterator boost::utf8_output_iterator::base() const
```

AST · строки 833–836

```
835 Возвращает m_position
```

<a id="sym-1742171"></a>

## boost::utf8_output_iterator::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/unicode_iterator.hpp, строка 838 · function

```
void boost::utf8_output_iterator::push(boost::uint32_t c) const
```

AST · строки 838–864

```
840 Если (c > 0x10FFFFu)
841   Вызывает detail::invalid_utf32_code_point(c)
842 Если (c < 0x80u)
844   Записывает в *m_position++ значение static_cast<unsigned char>(c)
846 Иначе
846   Если (c < 0x800u)
848     Записывает в *m_position++ значение static_cast<unsigned char>(0xC0u + (c >> 6))
849     Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
851   Иначе
851     Если (c < 0x10000u)
853       Записывает в *m_position++ значение static_cast<unsigned char>(0xE0u + (c >> 12))
854       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + ((c >> 6) & 0x3Fu))
855       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
857     Иначе
859       Записывает в *m_position++ значение static_cast<unsigned char>(0xF0u + (c >> 18))
860       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + ((c >> 12) & 0x3Fu))
861       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + ((c >> 6) & 0x3Fu))
862       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
```

<a id="sym-1742172"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 87 · prototype

```
lcid_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale()
```

[Разбор связанной реализации](symbols-1743.md#sym-1742251)

Комментарий исходника

```

then add wrappers around the actual Win32 API's (ie implementation hiding):
```

<a id="sym-1742173"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 88 · prototype

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(char,lcid_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742252)

<a id="sym-1742174"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 90 · prototype

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(wchar_t,lcid_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742253)

<a id="sym-1742175"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 92 · prototype

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(char,lcid_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742254)

<a id="sym-1742176"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 94 · prototype

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(wchar_t,lcid_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742255)

<a id="sym-1742177"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 96 · prototype

```
cat_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(const std::string & name)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742257)

<a id="sym-1742178"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 97 · prototype

```
std::string BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(const cat_type & cat,lcid_type state_id,int i,const std::string & def)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742258)

<a id="sym-1742179"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 99 · prototype

```
std::wstring BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(const cat_type & cat,lcid_type state_id,int i,const std::wstring & def)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742259)

<a id="sym-1742180"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 101 · prototype

```
std::string BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_transform(lcid_type state_id,const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742260)

<a id="sym-1742181"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 103 · prototype

```
std::wstring BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_transform(lcid_type state_id,const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742261)

<a id="sym-1742182"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 105 · prototype

```
char BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_tolower(char c,lcid_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742262)

<a id="sym-1742183"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 107 · prototype

```
wchar_t BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_tolower(wchar_t c,lcid_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742263)

<a id="sym-1742184"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 109 · prototype

```
char BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_toupper(char c,lcid_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742264)

<a id="sym-1742185"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 111 · prototype

```
wchar_t BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_toupper(wchar_t c,lcid_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742265)

<a id="sym-1742186"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 113 · prototype

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is(lcid_type,boost::uint32_t mask,char c)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742266)

<a id="sym-1742187"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 115 · prototype

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is(lcid_type,boost::uint32_t mask,wchar_t c)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742267)

<a id="sym-1742188"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::w32_regex_traits_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 124 · function

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::w32_regex_traits_base(lcid_type l)
```

Передаёт управление imbue с аргументами l. Сам вызов записан как отдельная инструкция.

AST · строки 124–125

```
125 Вызывает imbue(l)
```

<a id="sym-1742189"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 126 · prototype

```
lcid_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::imbue(lcid_type l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742190) · [вариант 2](symbols-1744.md#sym-1743495)

Употребления имени в той же области · [строка 125](symbols-1743.md#sym-1742188) · [строка 245](symbols-1744.md#sym-1743493)

<a id="sym-1742190"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 132 · function

```
lcid_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::imbue(lcid_type l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 132–137

```
134 Объявляет — lcid_type result(m_locale);
135 Записывает в m_locale значение l
136 Возвращает result
```

<a id="sym-1742191"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 150 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer(const lcid_type l)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742192"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 152 · function

```
regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::syntax_type(charT c) const
```

AST · строки 152–156

```
154 Объявляет — map_iterator_type i = m_char_map.find(c);
155 Возвращает ((i == m_char_map.end()) ? 0 : i->second)
```

<a id="sym-1742193"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 157 · function

```
regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::escape_syntax_type(charT c) const
```

AST · строки 157–167

```
159 Объявляет — map_iterator_type i = m_char_map.find(c);
160 Если (i == m_char_map.end())
162   Если (::boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(c, this->m_locale))
162     Возвращает regex_constants::escape_type_class
163   Если (::boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(c, this->m_locale))
163     Возвращает regex_constants::escape_type_not_class
164   Возвращает 0
166 Возвращает i->second
```

<a id="sym-1742194"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 168 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::tolower(charT c) const
```

AST · строки 168–171

```
170 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_tolower(c, this->m_locale)
```

<a id="sym-1742195"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 172 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::isctype(boost::uint32_t mask,charT c) const
```

AST · строки 172–175

```
174 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_is(this->m_locale, mask, c)
```

<a id="sym-1742196"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::get_default_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 178 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::get_default_message(regex_constants::syntax_type)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742198) · [вариант 2](symbols-1744.md#sym-1743503)

<a id="sym-1742197"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 184 · function

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

AST · строки 184–227

```
185 Инициализирует — : w32_regex_traits_base<charT>(l)
189 Объявляет — cat_type cat;
190 Объявляет — std::string cat_name(w32_regex_traits<charT>::get_catalog_name());
191 Если (cat_name.size())
193   Записывает в cat значение ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(cat_name)
194   Если (!cat)
196     Объявляет — std::string m("Unable to open message catalog: ");
197     Объявляет — std::runtime_error err(m + cat_name);
198     Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
204 Если (cat)
206   Цикл — for(regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
208     Объявляет — string_type mss = ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(cat, this->m_locale, i, get_default_message(i));
209     Цикл — for(typename string_type::size_type j = 0; j < mss.size(); ++j)
211       Записывает в this->m_char_map[mss[j]] значение i
215 Иначе
217   Цикл — for(regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
219     Объявляет — const char* ptr = get_default_syntax(i);
220     Цикл с условием — while(ptr && *ptr)
222       Записывает в this->m_char_map[static_cast<charT>(*ptr)] значение i
223       Операция — ++ptr
```

<a id="sym-1742198"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::get_default_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 231 · function

```
w32_regex_traits_char_layer<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::get_default_message(regex_constants::syntax_type i)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 231–241

```
233 Объявляет — const char* ptr = get_default_syntax(i);
234 Объявляет — string_type result;
235 Цикл с условием — while(ptr && *ptr)
237   Вызывает result.append(1, static_cast<charT>(*ptr))
238   Операция — ++ptr
240 Возвращает result
```

<a id="sym-1742199"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 251 · function

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

AST · строки 251–255

```
252 Инициализирует — : w32_regex_traits_base<char>(l)
254 Вызывает init<char>()
```

<a id="sym-1742200"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 257 · function

```
regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::syntax_type(char c) const
```

AST · строки 257–260

```
259 Возвращает m_char_map[static_cast<unsigned char>(c)]
```

<a id="sym-1742201"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 261 · function

```
regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::escape_syntax_type(char c) const
```

AST · строки 261–264

```
263 Возвращает m_char_map[static_cast<unsigned char>(c)]
```

<a id="sym-1742202"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 265 · function

```
char boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::tolower(char c) const
```

AST · строки 265–268

```
267 Возвращает m_lower_map[static_cast<unsigned char>(c)]
```

<a id="sym-1742203"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 269 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::isctype(boost::uint32_t mask,char c) const
```

AST · строки 269–272

```
271 Возвращает m_type_map[static_cast<unsigned char>(c)] & mask
```

<a id="sym-1742204"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 279 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742250) · [вариант 2](symbols-1744.md#sym-1743550)

<a id="sym-1742205"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 291 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_word=0x0400)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1742206"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 292 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_unicode=0x0800)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1742207"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 293 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_horizontal=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1742208"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 294 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_vertical=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1742209"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 295 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_base=0x3ff)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1742210"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::w32_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 299 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::w32_regex_traits_implementation(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742219) · [вариант 2](symbols-1744.md#sym-1743519)

<a id="sym-1742211"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 300 · function

```
std::string boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::error_string(regex_constants::error_type n) const
```

AST · строки 300–308

```
302 Если (!m_error_strings.empty())
304   Объявляет — std::map<int, std::string>::const_iterator p = m_error_strings.find(n);
305   Возвращает (p == m_error_strings.end()) ? std::string(get_default_error_string(n)) : p->second
307 Возвращает get_default_error_string(n)
```

<a id="sym-1742212"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 309 · function

```
char_class_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname(const charT * p1,const charT * p2) const
```

AST · строки 309–321

```
311 Объявляет — char_class_type result = lookup_classname_imp(p1, p2);
312 Если (result == 0)
314   Операция — typedef typename string_type::size_type size_type;
315   Объявляет — string_type temp(p1, p2);
316   Цикл — for(size_type i = 0; i < temp.size(); ++i)
317     Записывает в temp[i] значение this->tolower(temp[i])
318   Записывает в result значение lookup_classname_imp(&*temp.begin(), &*temp.begin() + temp.size())
320 Возвращает result
```

<a id="sym-1742213"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 322 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_collatename(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742218) · [вариант 2](symbols-1744.md#sym-1743518)

<a id="sym-1742214"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 323 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform_primary(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742217) · [вариант 2](symbols-1744.md#sym-1743517)

<a id="sym-1742215"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 324 · function

```
string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform(const charT * p1,const charT * p2) const
```

AST · строки 324–327

```
326 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_transform(this->m_locale, p1, p2)
```

<a id="sym-1742216"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 337 · prototype

```
char_class_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname_imp(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742220) · [вариант 2](symbols-1744.md#sym-1743520)

Комментарий исходника

```

helpers:
```

<a id="sym-1742217"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 342 · function

```
w32_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform_primary(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 342–384

```
344 Объявляет — string_type result;
349 Выбор ветви — switch(m_collate_type)
351   Ветка sort_C
352   Ветка sort_unknown
355     Вызывает result.assign(p1, p2)
356     Операция — typedef typename string_type::size_type size_type;
357     Цикл — for(size_type i = 0; i < result.size(); ++i)
358       Записывает в result[i] значение this->tolower(result[i])
359     Записывает в result значение this->transform(&*result.begin(), &*result.begin() + result.size())
360     Выходит из ближайшего цикла или switch — break;
362   Ветка sort_fixed
365     Вызывает result.assign(this->transform(p1, p2))
366     Вызывает result.erase(this->m_collate_delim)
367     Выходит из ближайшего цикла или switch — break;
369   Ветка sort_delim
371     Вызывает result.assign(this->transform(p1, p2))
372     Объявляет — std::size_t i;
373     Цикл — for(i = 0; i < result.size(); ++i)
375       Если (result[i] == m_collate_delim)
376         Выходит из ближайшего цикла или switch — break;
378     Вызывает result.erase(i)
379     Выходит из ближайшего цикла или switch — break;
381 Если (result.empty())
382   Записывает в result значение string_type(1, charT(0))
383 Возвращает result
```

<a id="sym-1742218"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 388 · function

```
w32_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_collatename(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST с фрагментами · строки 388–426

```
390 Операция — typedef typename std::map<string_type, string_type>::const_iterator iter_type;
391 Если (m_custom_collate_names.size())
393   Объявляет — iter_type pos = m_custom_collate_names.find(string_type(p1, p2));
394   Если (pos != m_custom_collate_names.end())
395     Возвращает pos->second
397 Ветка препроцессора — #if !defined(BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS)\
399   Объявляет — std::string name(p1, p2);
400   Ветка препроцессора — #else
401     Объявляет — std::string name;
402     Объявляет — const charT* p0 = p1;
403     Цикл с условием — while(p0 != p2)
404       Вызывает name.append(1, char(*p0++))
406 Записывает в name значение lookup_default_collate_name(name)
407 Ветка препроцессора — #if !defined(BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS)\
409   Если (name.size())
410     Возвращает string_type(name.begin(), name.end())
411   Ветка препроцессора — #else
412     Если (name.size())
414       Объявляет — string_type result;
415       Операция — typedef std::string::const_iterator iter;
416       Объявляет — iter b = name.begin();
417       Объявляет — iter e = name.end();
418       Цикл с условием — while(b != e)
419         Вызывает result.append(1, charT(*b++))
420       Возвращает result
423 Если (p2 - p1 == 1)
424   Возвращает string_type(1, *p1)
425 Возвращает string_type()
```

<a id="sym-1742219"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::w32_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 429 · function

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::w32_regex_traits_implementation(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 429–503

```
430 Инициализирует — : w32_regex_traits_char_layer<charT>(l)
432 Объявляет — cat_type cat;
433 Объявляет — std::string cat_name(w32_regex_traits<charT>::get_catalog_name());
434 Если (cat_name.size())
436   Записывает в cat значение ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(cat_name)
437   Если (!cat)
439     Объявляет — std::string m("Unable to open message catalog: ");
440     Объявляет — std::runtime_error err(m + cat_name);
441     Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
447 Если (cat)
452   Цикл — for(boost::regex_constants::error_type i = static_cast<boost::regex_constants::error_type>(0); i <= boost::regex_constants::error_unknown; i = static_cast<boost::regex_constants::error_type>(i + 1))
456     Объявляет — const char* p = get_default_error_string(i);
457     Объявляет — string_type default_message;
458     Цикл с условием — while(*p)
460       Вызывает default_message.append(1, static_cast<charT>(*p))
461       Операция — ++p
463     Объявляет — string_type s = ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(cat, this->m_locale, i+200, default_message);
464     Объявляет — std::string result;
465     Цикл — for(std::string::size_type j = 0; j < s.size(); ++j)
467       Вызывает result.append(1, static_cast<char>(s[j]))
469     Записывает в m_error_strings[i] значение result
474   Объявляет — static const char_class_type masks[14] = { 0x0104u, // C1_ALPHA | C1_DIGIT 0x0100u, // C1_ALPHA 0x0020u, // C1_CNTRL 0x0004u, // C1_DIGIT (~(0x0020u|0x0008u) & 0x01ffu) | 0x0400u, // not C1_CNTRL or C1_SPACE 0x0002u, // C1_LOWER (~0x0020u & 0x01ffu) | 0x0400, // not C1_CNTRL 0x0010u, // C1_PUNCT 0x0008u, // C1_SPACE 0x0001u, // C1_UPPER 0x0080u, // C1_XDIGIT 0x0040u, // C1_BLANK w32_regex_traits_implementation<charT>::mask_word, w32_regex_traits_implementation<charT>::mask_unicode, };
491   Объявляет — static const string_type null_string;
492   Цикл — for(unsigned int j = 0; j <= 13; ++j)
494     Объявляет — string_type s(::boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(cat, this->m_locale, j+300, null_string));
495     Если (s.size())
496       Записывает в this->m_custom_class_names[s] значение masks[j]
502 Записывает в m_collate_type значение BOOST_REGEX_DETAIL_NS::find_sort_syntax(this, &m_collate_delim)
```

<a id="sym-1742220"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 507 · function

```
w32_regex_traits_implementation<charT>::char_class_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname_imp(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 507–545

```
509 Объявляет — static const char_class_type masks[22] = { 0, 0x0104u, // C1_ALPHA | C1_DIGIT 0x0100u, // C1_ALPHA 0x0040u, // C1_BLANK 0x0020u, // C1_CNTRL 0x0004u, // C1_DIGIT 0x0004u, // C1_DIGIT (~(0x0020u|0x0008u|0x0040) & 0x01ffu) | 0x0400u, // not C1_CNTRL or C1_SPACE or C1_BLANK w32_regex_traits_implementation<charT>::mask_horizontal, 0x0002u, // C1_LOWER 0x0002u, // C1_LOWER (~0x0020u & 0x01ffu) | 0x0400, // not C1_CNTRL 0x0010u, // C1_PUNCT 0x0008u, // C1_SPACE 0x0008u, // C1_SPACE 0x0001u, // C1_UPPER w32_regex_traits_implementation<charT>::mask_unicode, 0x0001u, // C1_UPPER w32_regex_traits_implementation<charT>::mask_vertical, 0x0104u | w32_regex_traits_implementation<charT>::mask_word, 0x0104u | w32_regex_traits_implementation<charT>::mask_word, 0x0080u, // C1_XDIGIT };
534 Если (m_custom_class_names.size())
536   Операция — typedef typename std::map<std::basic_string<charT>, char_class_type>::const_iterator map_iter;
537   Объявляет — map_iter pos = m_custom_class_names.find(string_type(p1, p2));
538   Если (pos != m_custom_class_names.end())
539     Возвращает pos->second
541 Объявляет — std::size_t state_id = 1u + (std::size_t)BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
542 Если (state_id < sizeof(masks) / sizeof(masks[0]))
543   Возвращает masks[state_id]
544 Возвращает masks[0]
```

<a id="sym-1742221"></a>

## boost::BOOST_REGEX_DETAIL_NS::create_w32_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 549 · function

```
boost::shared_ptr<const w32_regex_traits_implementation<charT>> boost::BOOST_REGEX_DETAIL_NS::create_w32_regex_traits(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

AST · строки 549–553

```
552 Возвращает boost::object_cache< ::boost::BOOST_REGEX_DETAIL_NS::lcid_type, w32_regex_traits_implementation<charT> >::get(l, 5)
```

<a id="sym-1742222"></a>

## boost::w32_regex_traits::w32_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 569 · function

```
boost::w32_regex_traits::w32_regex_traits()
```

AST · строки 569–571

```
570 Инициализирует — : m_pimpl(BOOST_REGEX_DETAIL_NS::create_w32_regex_traits<charT>(::boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale()))
571 Пустое тело функции.
```

<a id="sym-1742223"></a>

## boost::w32_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 572 · function

```
size_type boost::w32_regex_traits::length(const char_type * p)
```

AST · строки 572–575

```
574 Возвращает std::char_traits<charT>::length(p)
```

<a id="sym-1742224"></a>

## boost::w32_regex_traits::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 576 · function

```
regex_constants::syntax_type boost::w32_regex_traits::syntax_type(charT c) const
```

Возвращает результат m_pimpl->syntax_type с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–579

```
578 Возвращает m_pimpl->syntax_type(c)
```

<a id="sym-1742225"></a>

## boost::w32_regex_traits::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 580 · function

```
regex_constants::escape_syntax_type boost::w32_regex_traits::escape_syntax_type(charT c) const
```

Возвращает результат m_pimpl->escape_syntax_type с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает m_pimpl->escape_syntax_type(c)
```

<a id="sym-1742226"></a>

## boost::w32_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 584 · function

```
charT boost::w32_regex_traits::translate(charT c) const
```

AST · строки 584–587

```
586 Возвращает c
```

<a id="sym-1742227"></a>

## boost::w32_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 588 · function

```
charT boost::w32_regex_traits::translate_nocase(charT c) const
```

Возвращает результат this->m_pimpl->tolower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает this->m_pimpl->tolower(c)
```

<a id="sym-1742228"></a>

## boost::w32_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 592 · function

```
charT boost::w32_regex_traits::translate(charT c,bool icase) const
```

AST · строки 592–595

```
594 Возвращает icase ? this->m_pimpl->tolower(c) : c
```

<a id="sym-1742229"></a>

## boost::w32_regex_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 596 · function

```
charT boost::w32_regex_traits::tolower(charT c) const
```

Возвращает результат this->m_pimpl->tolower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–599

```
598 Возвращает this->m_pimpl->tolower(c)
```

<a id="sym-1742230"></a>

## boost::w32_regex_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 600 · function

```
charT boost::w32_regex_traits::toupper(charT c) const
```

AST · строки 600–603

```
602 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_toupper(c, this->m_pimpl->m_locale)
```

<a id="sym-1742231"></a>

## boost::w32_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 604 · function

```
string_type boost::w32_regex_traits::transform(const charT * p1,const charT * p2) const
```

AST · строки 604–607

```
606 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_transform(this->m_pimpl->m_locale, p1, p2)
```

<a id="sym-1742232"></a>

## boost::w32_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 608 · function

```
string_type boost::w32_regex_traits::transform_primary(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->transform_primary с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает m_pimpl->transform_primary(p1, p2)
```

<a id="sym-1742233"></a>

## boost::w32_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 612 · function

```
char_class_type boost::w32_regex_traits::lookup_classname(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->lookup_classname с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает m_pimpl->lookup_classname(p1, p2)
```

<a id="sym-1742234"></a>

## boost::w32_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 616 · function

```
string_type boost::w32_regex_traits::lookup_collatename(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->lookup_collatename с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–619

```
618 Возвращает m_pimpl->lookup_collatename(p1, p2)
```

<a id="sym-1742235"></a>

## boost::w32_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 620 · function

```
bool boost::w32_regex_traits::isctype(charT c,char_class_type f) const
```

AST · строки 620–636

```
622 Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_base) && (this->m_pimpl->isctype(f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_base, c)))
624   Возвращает true
625 Иначе
625   Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_unicode) && BOOST_REGEX_DETAIL_NS::is_extended(c))
626     Возвращает true
627   Иначе
627     Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_word) && (c == '_'))
628       Возвращает true
629     Иначе
629       Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_vertical) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == '\v')))
631         Возвращает true
632       Иначе
632         Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_horizontal) && this->isctype(c, 0x0008u) && !this->isctype(c, BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_vertical))
634           Возвращает true
635 Возвращает false
```

<a id="sym-1742236"></a>

## boost::w32_regex_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 637 · function

```
boost::intmax_t boost::w32_regex_traits::toi(const charT * & p1,const charT * p2,int radix) const
```

AST · строки 637–640

```
639 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_toi(p1, p2, radix, *this)
```

<a id="sym-1742237"></a>

## boost::w32_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 641 · function

```
int boost::w32_regex_traits::value(charT c,int radix) const
```

AST · строки 641–645

```
643 Объявляет — int result = (int)::boost::BOOST_REGEX_DETAIL_NS::global_value(c);
644 Возвращает result < radix ? result : -1
```

<a id="sym-1742238"></a>

## boost::w32_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 646 · function

```
locale_type boost::w32_regex_traits::imbue(locale_type l)
```

AST · строки 646–651

```
648 Объявляет — ::boost::BOOST_REGEX_DETAIL_NS::lcid_type result(getloc());
649 Записывает в m_pimpl значение BOOST_REGEX_DETAIL_NS::create_w32_regex_traits<charT>(l)
650 Возвращает result
```

<a id="sym-1742239"></a>

## boost::w32_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 652 · function

```
locale_type boost::w32_regex_traits::getloc() const
```

AST · строки 652–655

```
654 Возвращает m_pimpl->m_locale
```

<a id="sym-1742240"></a>

## boost::w32_regex_traits::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 656 · function

```
std::string boost::w32_regex_traits::error_string(regex_constants::error_type n) const
```

Возвращает результат m_pimpl->error_string с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает m_pimpl->error_string(n)
```

<a id="sym-1742241"></a>

## boost::w32_regex_traits::catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 665 · prototype

```
std::string boost::w32_regex_traits::catalog_name(const std::string & name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742245) · [вариант 2](symbols-1744.md#sym-1743545)

Комментарий исходника

```

extension:
set the name of the message catalog in use (defaults to "boost_regex").
```

<a id="sym-1742242"></a>

## boost::w32_regex_traits::get_catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 666 · prototype

```
std::string boost::w32_regex_traits::get_catalog_name()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742247) · [вариант 2](symbols-1744.md#sym-1743547)

<a id="sym-1742243"></a>

## boost::w32_regex_traits::get_catalog_name_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 673 · prototype

```
std::string & boost::w32_regex_traits::get_catalog_name_inst()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742246) · [вариант 2](symbols-1744.md#sym-1743546)

Комментарий исходника

```

catalog name handler:
```

<a id="sym-1742244"></a>

## boost::w32_regex_traits::get_mutex_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 676 · prototype

```
static_mutex & boost::w32_regex_traits::get_mutex_inst()
```

[Разбор связанной реализации](symbols-1743.md#sym-1742248)

<a id="sym-1742245"></a>

## boost::w32_regex_traits::catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 681 · function

```
std::string boost::w32_regex_traits::catalog_name(const std::string & name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 681–689

```
683 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
684   Объявляет — static_mutex::scoped_lock lk(get_mutex_inst());
686 Объявляет — std::string result(get_catalog_name_inst());
687 Записывает в get_catalog_name_inst() значение name
688 Возвращает result
```

<a id="sym-1742246"></a>

## boost::w32_regex_traits::get_catalog_name_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 692 · function

```
std::string & boost::w32_regex_traits::get_catalog_name_inst()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

Границы Ctags · строки 692–696

```
694 Объявляет — static std::string s_name;
695 Возвращает s_name
```

<a id="sym-1742247"></a>

## boost::w32_regex_traits::get_catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 699 · function

```
std::string boost::w32_regex_traits::get_catalog_name()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 699–706

```
701 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
702   Объявляет — static_mutex::scoped_lock lk(get_mutex_inst());
704 Объявляет — std::string result(get_catalog_name_inst());
705 Возвращает result
```

<a id="sym-1742248"></a>

## boost::w32_regex_traits::get_mutex_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 710 · function

```
static_mutex & boost::w32_regex_traits::get_mutex_inst()
```

Границы Ctags · строки 710–714

```
712 Объявляет — static static_mutex s_mutex = BOOST_STATIC_MUTEX_INIT;
713 Возвращает s_mutex
```

<a id="sym-1742249"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_code_page_for_locale_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 720 · function

```
UINT boost::BOOST_REGEX_DETAIL_NS::get_code_page_for_locale_id(lcid_type idx)
```

AST · строки 720–727

```
722 Объявляет — WCHAR code_page_string[7];
723 Если (::GetLocaleInfoW(idx, LOCALE_IDEFAULTANSICODEPAGE, code_page_string, 7) == 0)
724   Возвращает 0
726 Возвращает static_cast<UINT>(_wtol(code_page_string))
```

<a id="sym-1742250"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 731 · function

```
void boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::init()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 731–827

```
735 Вызывает std::memset(m_char_map, 0, sizeof(m_char_map))
736 Объявляет — cat_type cat;
737 Объявляет — std::string cat_name(w32_regex_traits<char>::get_catalog_name());
738 Если (cat_name.size())
740   Записывает в cat значение ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(cat_name)
741   Если (!cat)
743     Объявляет — std::string m("Unable to open message catalog: ");
744     Объявляет — std::runtime_error err(m + cat_name);
745     Вызывает ::boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
751 Если (cat)
753   Цикл — for (regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
755     Объявляет — string_type mss = ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(cat, this->m_locale, i, get_default_syntax(i));
756     Цикл — for (string_type::size_type j = 0; j < mss.size(); ++j)
758       Записывает в m_char_map[static_cast<unsigned char>(mss[j])] значение i
762 Иначе
764   Цикл — for (regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
766     Объявляет — const char* ptr = get_default_syntax(i);
767     Цикл с условием — while (ptr && *ptr)
769       Записывает в m_char_map[static_cast<unsigned char>(*ptr)] значение i
770       Операция — ++ptr
777 Объявляет — unsigned char i = 'A';
778 Тело цикла — do
780   Если (m_char_map[i] == 0)
782     Если (::boost::BOOST_REGEX_DETAIL_NS::w32_is(this->m_locale, 0x0002u, (char)i))
783       Записывает в m_char_map[i] значение regex_constants::escape_type_class
784     Иначе
784       Если (::boost::BOOST_REGEX_DETAIL_NS::w32_is(this->m_locale, 0x0001u, (char)i))
785         Записывает в m_char_map[i] значение regex_constants::escape_type_not_class
778 Условие продолжения — (0xFF != i++)
792 Объявляет — char char_map[1 << CHAR_BIT];
793 Цикл — for (int ii = 0; ii < (1 << CHAR_BIT); ++ii)
794   Записывает в char_map[ii] значение static_cast<char>(ii)
795 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
796   Объявляет — int r = ::LCMapStringA(this->m_locale, LCMAP_LOWERCASE, char_map, 1 << CHAR_BIT, this->m_lower_map, 1 << CHAR_BIT);
797   Вызывает BOOST_REGEX_ASSERT(r != 0)
798   Ветка препроцессора — #else
799     Объявляет — UINT code_page = get_code_page_for_locale_id(this->m_locale);
800     Вызывает BOOST_REGEX_ASSERT(code_page != 0)
802     Объявляет — WCHAR wide_char_map[1 << CHAR_BIT];
803     Объявляет — int conv_r = ::MultiByteToWideChar(code_page, 0, char_map, 1 << CHAR_BIT, wide_char_map, 1 << CHAR_BIT);
804     Вызывает BOOST_REGEX_ASSERT(conv_r != 0)
806     Объявляет — WCHAR wide_lower_map[1 << CHAR_BIT];
807     Объявляет — int r = ::LCMapStringW(this->m_locale, LCMAP_LOWERCASE, wide_char_map, 1 << CHAR_BIT, wide_lower_map, 1 << CHAR_BIT);
808     Вызывает BOOST_REGEX_ASSERT(r != 0)
810     Записывает в conv_r значение ::WideCharToMultiByte(code_page, 0, wide_lower_map, r, this->m_lower_map, 1 << CHAR_BIT, NULL, NULL)
811     Вызывает BOOST_REGEX_ASSERT(conv_r != 0)
813 Если (r < (1 << CHAR_BIT))
817   Цикл — for (int jj = r; jj < (1 << CHAR_BIT); ++jj)
818     Записывает в this->m_lower_map[jj] значение static_cast<char>(jj)
821 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
822   Записывает в r значение ::GetStringTypeExA(this->m_locale, CT_CTYPE1, char_map, 1 << CHAR_BIT, this->m_type_map)
823   Ветка препроцессора — #else
824     Записывает в r значение ::GetStringTypeExW(this->m_locale, CT_CTYPE1, wide_char_map, 1 << CHAR_BIT, this->m_type_map)
826 Вызывает BOOST_REGEX_ASSERT(0 != r)
```

<a id="sym-1742251"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 829 · function

```
lcid_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale()
```

AST · строки 829–832

```
831 Возвращает ::GetUserDefaultLCID()
```

<a id="sym-1742252"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 834 · function

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(char c,lcid_type idx)
```

AST · строки 834–855

```
836 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
837   Объявляет — WORD mask;
838   Если (::GetStringTypeExA(idx, CT_CTYPE1, &c, 1, &mask) && (mask & C1_LOWER))
839     Возвращает true
840   Возвращает false
841   Ветка препроцессора — #else
842     Объявляет — UINT code_page = get_code_page_for_locale_id(idx);
843     Если (code_page == 0)
844       Возвращает false
846     Объявляет — WCHAR wide_c;
847     Если (::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
848       Возвращает false
850     Объявляет — WORD mask;
851     Если (::GetStringTypeExW(idx, CT_CTYPE1, &wide_c, 1, &mask) && (mask & C1_LOWER))
852       Возвращает true
853     Возвращает false
```

<a id="sym-1742253"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 857 · function

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(wchar_t c,lcid_type idx)
```

AST · строки 857–863

```
859 Объявляет — WORD mask;
860 Если (::GetStringTypeExW(idx, CT_CTYPE1, &c, 1, &mask) && (mask & C1_LOWER))
861   Возвращает true
862 Возвращает false
```

<a id="sym-1742254"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 865 · function

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(char c,lcid_type idx)
```

AST · строки 865–886

```
867 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
868   Объявляет — WORD mask;
869   Если (::GetStringTypeExA(idx, CT_CTYPE1, &c, 1, &mask) && (mask & C1_UPPER))
870     Возвращает true
871   Возвращает false
872   Ветка препроцессора — #else
873     Объявляет — UINT code_page = get_code_page_for_locale_id(idx);
874     Если (code_page == 0)
875       Возвращает false
877     Объявляет — WCHAR wide_c;
878     Если (::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
879       Возвращает false
881     Объявляет — WORD mask;
882     Если (::GetStringTypeExW(idx, CT_CTYPE1, &wide_c, 1, &mask) && (mask & C1_UPPER))
883       Возвращает true
884     Возвращает false
```

<a id="sym-1742255"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 888 · function

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(wchar_t c,lcid_type idx)
```

AST · строки 888–894

```
890 Объявляет — WORD mask;
891 Если (::GetStringTypeExW(idx, CT_CTYPE1, &c, 1, &mask) && (mask & C1_UPPER))
892   Возвращает true
893 Возвращает false
```

<a id="sym-1742256"></a>

## boost::BOOST_REGEX_DETAIL_NS::free_module

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 896 · function

```
void boost::BOOST_REGEX_DETAIL_NS::free_module(void * mod)
```

AST · строки 896–899

```
898 Вызывает ::FreeLibrary(static_cast<HMODULE>(mod))
```

<a id="sym-1742257"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 901 · function

```
cat_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(const std::string & name)
```

AST · строки 901–914

```
903 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
904   Объявляет — cat_type result(::LoadLibraryA(name.c_str()), &free_module);
905   Возвращает result
906   Ветка препроцессора — #else
907     Объявляет — LPWSTR wide_name = (LPWSTR)_alloca((name.size() + 1) * sizeof(WCHAR));
908     Если (::MultiByteToWideChar(CP_ACP, 0, name.c_str(), name.size(), wide_name, name.size() + 1) == 0)
909       Возвращает cat_type()
911     Объявляет — cat_type result(::LoadLibraryW(wide_name), &free_module);
912     Возвращает result
```

<a id="sym-1742258"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 916 · function

```
std::string BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(const cat_type & cat,lcid_type,int i,const std::string & def)
```

AST · строки 916–947

```
918 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
919   Объявляет — char buf[256];
920   Если (0 == ::LoadStringA( static_cast<HMODULE>(cat.get()), i, buf, 256 ))
927     Возвращает def
929   Ветка препроцессора — #else
930     Объявляет — WCHAR wbuf[256];
931     Объявляет — int r = ::LoadStringW( static_cast<HMODULE>(cat.get()), i, wbuf, 256 );
937     Если (r == 0)
938       Возвращает def
941     Объявляет — int buf_size = 1 + ::WideCharToMultiByte(CP_ACP, 0, wbuf, r, NULL, 0, NULL, NULL);
942     Объявляет — LPSTR buf = (LPSTR)_alloca(buf_size);
943     Если (::WideCharToMultiByte(CP_ACP, 0, wbuf, r, buf, buf_size, NULL, NULL) == 0)
944       Возвращает def
946 Возвращает std::string(buf)
```

<a id="sym-1742259"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 950 · function

```
std::wstring BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(const cat_type & cat,lcid_type,int i,const std::wstring & def)
```

AST · строки 950–963

```
952 Объявляет — wchar_t buf[256];
953 Если (0 == ::LoadStringW( static_cast<HMODULE>(cat.get()), i, buf, 256 ))
960   Возвращает def
962 Возвращает std::wstring(buf)
```

<a id="sym-1742260"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 965 · function

```
std::string BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_transform(lcid_type idx,const char * p1,const char * p2)
```

AST · строки 965–1024

```
967 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
968   Объявляет — int bytes = ::LCMapStringA( idx, // locale identifier LCMAP_SORTKEY, // mapping transformation type p1, // source string static_cast<int>(p2 - p1), // number of characters in source string 0, // destination buffer 0 // size of destination buffer );
976   Если (!bytes)
977     Возвращает std::string(p1, p2)
978   Объявляет — std::string result(++bytes, '\0');
979   Записывает в bytes значение ::LCMapStringA( idx, // locale identifier LCMAP_SORTKEY, // mapping transformation type p1, // source string static_cast<int>(p2 - p1), // number of characters in source string &*result.begin(), // destination buffer bytes // size of destination buffer )
987   Ветка препроцессора — #else
988     Объявляет — UINT code_page = get_code_page_for_locale_id(idx);
989     Если (code_page == 0)
990       Возвращает std::string(p1, p2)
992     Объявляет — int src_len = static_cast<int>(p2 - p1);
993     Объявляет — LPWSTR wide_p1 = (LPWSTR)_alloca((src_len + 1) * 2);
994     Если (::MultiByteToWideChar(code_page, 0, p1, src_len, wide_p1, src_len + 1) == 0)
995       Возвращает std::string(p1, p2)
997     Объявляет — int bytes = ::LCMapStringW( idx, // locale identifier LCMAP_SORTKEY, // mapping transformation type wide_p1, // source string src_len, // number of characters in source string 0, // destination buffer 0 // size of destination buffer );
1005     Если (!bytes)
1006       Возвращает std::string(p1, p2)
1007     Объявляет — std::string result(++bytes, '\0');
1008     Записывает в bytes значение ::LCMapStringW( idx, // locale identifier LCMAP_SORTKEY, // mapping transformation type wide_p1, // source string src_len, // number of characters in source string (LPWSTR) & *result.begin(), // destination buffer bytes // size of destination buffer )
1017 Если (bytes > static_cast<int>(result.size()))
1018   Возвращает std::string(p1, p2)
1019 Цикл с условием — while (result.size() && result[result.size() - 1] == '\0')
1021   Вызывает result.erase(result.size() - 1)
1023 Возвращает result
```

<a id="sym-1742261"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 1027 · function

```
std::wstring BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_transform(lcid_type idx,const wchar_t * p1,const wchar_t * p2)
```

AST · строки 1027–1058

```
1029 Объявляет — int bytes = ::LCMapStringW( idx, // locale identifier LCMAP_SORTKEY, // mapping transformation type p1, // source string static_cast<int>(p2 - p1), // number of characters in source string 0, // destination buffer 0 // size of destination buffer );
1037 Если (!bytes)
1038   Возвращает std::wstring(p1, p2)
1039 Объявляет — std::string result(++bytes, '\0');
1040 Записывает в bytes значение ::LCMapStringW( idx, // locale identifier LCMAP_SORTKEY, // mapping transformation type p1, // source string static_cast<int>(p2 - p1), // number of characters in source string reinterpret_cast<wchar_t*>(&*result.begin()), // destination buffer *of bytes* bytes // size of destination buffer )
1048 Если (bytes > static_cast<int>(result.size()))
1049   Возвращает std::wstring(p1, p2)
1050 Цикл с условием — while (result.size() && result[result.size() - 1] == L'\0')
1052   Вызывает result.erase(result.size() - 1)
1054 Объявляет — std::wstring r2;
1055 Цикл — for (std::string::size_type i = 0; i < result.size(); ++i)
1056   Вызывает r2.append(1, static_cast<wchar_t>(static_cast<unsigned char>(result[i])))
1057 Возвращает r2
```

<a id="sym-1742262"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 1060 · function

```
char BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_tolower(char c,lcid_type idx)
```

AST · строки 1060–1097

```
1062 Объявляет — char result[2];
1063 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
1064   Объявляет — int b = ::LCMapStringA( idx, // locale identifier LCMAP_LOWERCASE, // mapping transformation type &c, // source string 1, // number of characters in source string result, // destination buffer 1);
1071   Если (b == 0)
1072     Возвращает c
1073   Ветка препроцессора — #else
1074     Объявляет — UINT code_page = get_code_page_for_locale_id(idx);
1075     Если (code_page == 0)
1076       Возвращает c
1078     Объявляет — WCHAR wide_c;
1079     Если (::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
1080       Возвращает c
1082     Объявляет — WCHAR wide_result;
1083     Объявляет — int b = ::LCMapStringW( idx, // locale identifier LCMAP_LOWERCASE, // mapping transformation type &wide_c, // source string 1, // number of characters in source string &wide_result, // destination buffer 1);
1090     Если (b == 0)
1091       Возвращает c
1093     Если (::WideCharToMultiByte(code_page, 0, &wide_result, 1, result, 2, NULL, NULL) == 0)
1094       Возвращает c
1096 Возвращает result[0]
```

<a id="sym-1742263"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 1100 · function

```
wchar_t BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_tolower(wchar_t c,lcid_type idx)
```

AST · строки 1100–1113

```
1102 Объявляет — wchar_t result[2];
1103 Объявляет — int b = ::LCMapStringW( idx, // locale identifier LCMAP_LOWERCASE, // mapping transformation type &c, // source string 1, // number of characters in source string result, // destination buffer 1);
1110 Если (b == 0)
1111   Возвращает c
1112 Возвращает result[0]
```

<a id="sym-1742264"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 1115 · function

```
char BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_toupper(char c,lcid_type idx)
```

AST · строки 1115–1152

```
1117 Объявляет — char result[2];
1118 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
1119   Объявляет — int b = ::LCMapStringA( idx, // locale identifier LCMAP_UPPERCASE, // mapping transformation type &c, // source string 1, // number of characters in source string result, // destination buffer 1);
1126   Если (b == 0)
1127     Возвращает c
1128   Ветка препроцессора — #else
1129     Объявляет — UINT code_page = get_code_page_for_locale_id(idx);
1130     Если (code_page == 0)
1131       Возвращает c
1133     Объявляет — WCHAR wide_c;
1134     Если (::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
1135       Возвращает c
1137     Объявляет — WCHAR wide_result;
1138     Объявляет — int b = ::LCMapStringW( idx, // locale identifier LCMAP_UPPERCASE, // mapping transformation type &wide_c, // source string 1, // number of characters in source string &wide_result, // destination buffer 1);
1145     Если (b == 0)
1146       Возвращает c
1148     Если (::WideCharToMultiByte(code_page, 0, &wide_result, 1, result, 2, NULL, NULL) == 0)
1149       Возвращает c
1151 Возвращает result[0]
```

<a id="sym-1742265"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 1155 · function

```
wchar_t BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_toupper(wchar_t c,lcid_type idx)
```

AST · строки 1155–1168

```
1157 Объявляет — wchar_t result[2];
1158 Объявляет — int b = ::LCMapStringW( idx, // locale identifier LCMAP_UPPERCASE, // mapping transformation type &c, // source string 1, // number of characters in source string result, // destination buffer 1);
1165 Если (b == 0)
1166   Возвращает c
1167 Возвращает result[0]
```

<a id="sym-1742266"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 1170 · function

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is(lcid_type idx,boost::uint32_t m,char c)
```

AST · строки 1170–1191

```
1172 Объявляет — WORD mask;
1173 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
1174   Если (::GetStringTypeExA(idx, CT_CTYPE1, &c, 1, &mask) && (mask & m & w32_regex_traits_implementation<char>::mask_base))
1175     Возвращает true
1176   Ветка препроцессора — #else
1177     Объявляет — UINT code_page = get_code_page_for_locale_id(idx);
1178     Если (code_page == 0)
1179       Возвращает false
1181     Объявляет — WCHAR wide_c;
1182     Если (::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
1183       Возвращает false
1185     Если (::GetStringTypeExW(idx, CT_CTYPE1, &wide_c, 1, &mask) && (mask & m & w32_regex_traits_implementation<char>::mask_base))
1186       Возвращает true
1188 Если ((m & w32_regex_traits_implementation<char>::mask_word) && (c == '_'))
1189   Возвращает true
1190 Возвращает false
```

<a id="sym-1742267"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/w32_regex_traits.hpp, строка 1194 · function

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::w32_is(lcid_type idx,boost::uint32_t m,wchar_t c)
```

AST · строки 1194–1204

```
1196 Объявляет — WORD mask;
1197 Если (::GetStringTypeExW(idx, CT_CTYPE1, &c, 1, &mask) && (mask & m & w32_regex_traits_implementation<wchar_t>::mask_base))
1198   Возвращает true
1199 Если ((m & w32_regex_traits_implementation<wchar_t>::mask_word) && (c == '_'))
1200   Возвращает true
1201 Если ((m & w32_regex_traits_implementation<wchar_t>::mask_unicode) && (c > 0xff))
1202   Возвращает true
1203 Возвращает false
```

<a id="sym-1742268"></a>

## boost::BOOST_REGEX_DETAIL_NS::bubble_down_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 48 · function

```
void boost::BOOST_REGEX_DETAIL_NS::bubble_down_one(I first,I last)
```

AST · строки 48–59

```
50 Если (first != last)
52   Объявляет — I next = last - 1;
53   Цикл с условием — while((next != first) && (*next < *(next-1)))
55     Вызывает (next-1)->swap(*next)
56     Операция — --next
```

<a id="sym-1742269"></a>

## boost::BOOST_REGEX_DETAIL_NS::hash_value_from_capture_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 64 · function

```
int boost::BOOST_REGEX_DETAIL_NS::hash_value_from_capture_name(Iterator i,Iterator j)
```

AST · строки 64–74

```
66 Объявляет — std::size_t r = 0;
67 Цикл с условием — while (i != j)
69   Обновляет r операцией ^= с *i + 0x9e3779b9 + (r << 6) + (r >> 2)
70   Операция — ++i
72 Обновляет r операцией %= с ((std::numeric_limits<int>::max)())
73 Возвращает static_cast<int>(r) | hash_value_mask
```

<a id="sym-1742270"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 82 · function

```
boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::name(const charT * i,const charT * j,int idx)
```

AST · строки 82–86

```
83 Инициализирует — : index(idx)
85 Записывает в hash значение hash_value_from_capture_name(i, j)
```

<a id="sym-1742271"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 87 · function

```
boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::name(int h,int idx)
```

AST · строки 87–90

```
88 Инициализирует — : index(idx), hash(h)
89 Пустое тело функции.
```

<a id="sym-1742272"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 93 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::operator <(const name & other) const
```

Результат определяет оператор < для левого операнда hash и правого операнда other.hash.

AST · строки 93–96

```
95 Возвращает hash < other.hash
```

<a id="sym-1742273"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 97 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::operator ==(const name & other) const
```

Результат определяет оператор == для левого операнда hash и правого операнда other.hash.

AST · строки 97–100

```
99 Возвращает hash == other.hash
```

<a id="sym-1742274"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 101 · function

```
void boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::name::swap(name & other)
```

AST · строки 101–105

```
103 Вызывает std::swap(index, other.index)
104 Вызывает std::swap(hash, other.hash)
```

<a id="sym-1742275"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::named_subexpressions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 111 · function

```
boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::named_subexpressions()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1742276"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::set_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 114 · function

```
void boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::set_name(const charT * i,const charT * j,int index)
```

AST · строки 114–118

```
116 Вызывает m_sub_names.push_back(name(i, j, index))
117 Вызывает bubble_down_one(m_sub_names.begin(), m_sub_names.end())
```

<a id="sym-1742277"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 120 · function

```
int boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::get_id(const charT * i,const charT * j) const
```

AST · строки 120–129

```
122 Объявляет — name t(i, j, 0);
123 Объявляет — typename std::vector<name>::const_iterator pos = std::lower_bound(m_sub_names.begin(), m_sub_names.end(), t);
124 Если ((pos != m_sub_names.end()) && (*pos == t))
126   Возвращает pos->index
128 Возвращает -1
```

<a id="sym-1742278"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 131 · function

```
range_type boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::equal_range(const charT * i,const charT * j) const
```

AST · строки 131–135

```
133 Объявляет — name t(i, j, 0);
134 Возвращает std::equal_range(m_sub_names.begin(), m_sub_names.end(), t)
```

<a id="sym-1742279"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 136 · function

```
int boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::get_id(int h) const
```

AST · строки 136–145

```
138 Объявляет — name t(h, 0);
139 Объявляет — std::vector<name>::const_iterator pos = std::lower_bound(m_sub_names.begin(), m_sub_names.end(), t);
140 Если ((pos != m_sub_names.end()) && (*pos == t))
142   Возвращает pos->index
144 Возвращает -1
```

<a id="sym-1742280"></a>

## boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 146 · function

```
range_type boost::BOOST_REGEX_DETAIL_NS::named_subexpressions::equal_range(int h) const
```

AST · строки 146–150

```
148 Объявляет — name t(h, 0);
149 Возвращает std::equal_range(m_sub_names.begin(), m_sub_names.end(), t)
```

<a id="sym-1742281"></a>

## boost::BOOST_REGEX_DETAIL_NS::regex_data::regex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 165 · function

```
boost::BOOST_REGEX_DETAIL_NS::regex_data::regex_data(const::std::shared_ptr<::boost::regex_traits_wrapper<traits>> & t)
```

AST · строки 165–170

```
167 Инициализирует — : m_ptraits(t), m_flags(0), m_status(0), m_expression(0), m_expression_len(0), m_mark_count(0), m_first_state(0), m_restart_type(0), m_startmap{ 0 }, m_can_be_null(0), m_word_mask(0), m_has_recursions(false), m_disable_match_any(false)
170 Пустое тело функции.
```

<a id="sym-1742282"></a>

## boost::BOOST_REGEX_DETAIL_NS::regex_data::regex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 171 · function

```
boost::BOOST_REGEX_DETAIL_NS::regex_data::regex_data()
```

AST · строки 171–175

```
172 Инициализирует — : m_ptraits(new ::boost::regex_traits_wrapper<traits>()), m_flags(0), m_status(0), m_expression(0), m_expression_len(0), m_mark_count(0), m_first_state(0), m_restart_type(0), m_startmap{ 0 }, m_can_be_null(0), m_word_mask(0), m_has_recursions(false), m_disable_match_any(false)
175 Пустое тело функции.
```

<a id="sym-1742283"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::basic_regex_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 212 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::basic_regex_implementation()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1742284"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::basic_regex_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 213 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::basic_regex_implementation(const::std::shared_ptr<::boost::regex_traits_wrapper<traits>> & t)
```

AST · строки 213–215

```
215 Инициализирует — : regex_data<charT, traits>(t)
215 Пустое тело функции.
```

<a id="sym-1742285"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 216 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::assign(const charT * arg_first,const charT * arg_last,flag_type f)
```

AST · строки 216–223

```
220 Объявляет — regex_data<charT, traits>* pdat = this;
221 Объявляет — basic_regex_parser<charT, traits> parser(pdat);
222 Вызывает parser.parse(arg_first, arg_last, f)
```

<a id="sym-1742286"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 225 · function

```
locale_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::imbue(locale_type l)
```

Возвращает результат this->m_ptraits->imbue с аргументами l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает this->m_ptraits->imbue(l)
```

<a id="sym-1742287"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 229 · function

```
locale_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::getloc() const
```

Возвращает результат this->m_ptraits->getloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает this->m_ptraits->getloc()
```

<a id="sym-1742288"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 233 · function

```
std::basic_string<charT> boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::str() const
```

AST · строки 233–239

```
235 Объявляет — std::basic_string<charT> result;
236 Если (this->m_status == 0)
237   Записывает в result значение std::basic_string<charT>(this->m_expression, this->m_expression_len)
238 Возвращает result
```

<a id="sym-1742289"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 240 · function

```
const_iterator boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::expression() const
```

AST · строки 240–243

```
242 Возвращает this->m_expression
```

<a id="sym-1742290"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::subexpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 244 · function

```
std::pair<const_iterator,const_iterator> boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::subexpression(std::size_t n) const
```

AST · строки 244–249

```
246 Объявляет — const std::pair<std::size_t, std::size_t>& pi = this->m_subs.at(n);
247 Объявляет — std::pair<const_iterator, const_iterator> p(expression() + pi.first, expression() + pi.second);
248 Возвращает p
```

<a id="sym-1742291"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 252 · function

```
const_iterator boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::begin() const
```

AST · строки 252–255

```
254 Возвращает (this->m_status ? 0 : this->m_expression)
```

<a id="sym-1742292"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 256 · function

```
const_iterator boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::end() const
```

AST · строки 256–259

```
258 Возвращает (this->m_status ? 0 : this->m_expression + this->m_expression_len)
```

<a id="sym-1742293"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 260 · function

```
flag_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::flags() const
```

AST · строки 260–263

```
262 Возвращает this->m_flags
```

<a id="sym-1742294"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 264 · function

```
size_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::size() const
```

AST · строки 264–267

```
266 Возвращает this->m_expression_len
```

<a id="sym-1742295"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 268 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::status() const
```

AST · строки 268–271

```
270 Возвращает this->m_status
```

<a id="sym-1742296"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::mark_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 272 · function

```
size_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::mark_count() const
```

AST · строки 272–275

```
274 Возвращает this->m_mark_count - 1
```

<a id="sym-1742297"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_first_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 276 · function

```
const BOOST_REGEX_DETAIL_NS::re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_first_state() const
```

AST · строки 276–279

```
278 Возвращает this->m_first_state
```

<a id="sym-1742298"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_restart_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 280 · function

```
unsigned boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_restart_type() const
```

AST · строки 280–283

```
282 Возвращает this->m_restart_type
```

<a id="sym-1742299"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 284 · function

```
const unsigned char * boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_map() const
```

AST · строки 284–287

```
286 Возвращает this->m_startmap
```

<a id="sym-1742300"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 288 · function

```
const::boost::regex_traits_wrapper<traits> & boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_traits() const
```

Границы Ctags · строки 288–291

```
290 Возвращает *(this->m_ptraits)
```

<a id="sym-1742301"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::can_be_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 292 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::can_be_null() const
```

AST · строки 292–295

```
294 Возвращает this->m_can_be_null
```

<a id="sym-1742302"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 296 · function

```
const regex_data<charT,traits> & boost::BOOST_REGEX_DETAIL_NS::basic_regex_implementation::get_data() const
```

Границы Ctags · строки 296–300

```
298 Объявляет — basic_regex_implementation<charT, traits> const* p = this;
299 Возвращает *static_cast<const regex_data<charT, traits>*>(p)
```

<a id="sym-1742303"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 338 · function

```
boost::basic_regex::basic_regex()
```

AST · строки 338–338

```
338 Пустое тело функции.
```

<a id="sym-1742304"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 339 · function

```
boost::basic_regex::basic_regex(const charT * p,flag_type f=regex_constants::normal)
```

Передаёт управление assign с аргументами p, f. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает assign(p, f)
```

<a id="sym-1742305"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 343 · function

```
boost::basic_regex::basic_regex(const charT * p1,const charT * p2,flag_type f=regex_constants::normal)
```

Передаёт управление assign с аргументами p1, p2, f. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает assign(p1, p2, f)
```

<a id="sym-1742306"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 347 · function

```
boost::basic_regex::basic_regex(const charT * p,size_type len,flag_type f)
```

Передаёт управление assign с аргументами p, len, f. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает assign(p, len, f)
```

<a id="sym-1742307"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 351 · function

```
boost::basic_regex::basic_regex(const basic_regex & that)
```

AST · строки 351–352

```
352 Инициализирует — : m_pimpl(that.m_pimpl)
352 Пустое тело функции.
```

<a id="sym-1742308"></a>

## boost::basic_regex::~basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 353 · function

```
boost::basic_regex::~basic_regex()
```

AST · строки 353–353

```
353 Пустое тело функции.
```

<a id="sym-1742309"></a>

## boost::basic_regex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 354 · function

```
basic_regex & boost::basic_regex::operator =(const basic_regex & that)
```

Возвращает результат assign с аргументами that. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 354–357

```
356 Возвращает assign(that)
```

<a id="sym-1742310"></a>

## boost::basic_regex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 358 · function

```
basic_regex & boost::basic_regex::operator =(const charT * ptr)
```

Возвращает результат assign с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 358–361

```
360 Возвращает assign(ptr)
```

<a id="sym-1742311"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 365 · function

```
basic_regex & boost::basic_regex::assign(const basic_regex & that)
```

Границы Ctags · строки 365–369

```
367 Записывает в m_pimpl значение that.m_pimpl
368 Возвращает *this
```

<a id="sym-1742312"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 370 · function

```
basic_regex & boost::basic_regex::assign(const charT * p,flag_type f=regex_constants::normal)
```

Границы Ctags · строки 370–373

```
372 Возвращает assign(p, p + traits::length(p), f)
```

<a id="sym-1742313"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 374 · function

```
basic_regex & boost::basic_regex::assign(const charT * p,size_type len,flag_type f)
```

Возвращает результат assign с аргументами p, p + len, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 374–377

```
376 Возвращает assign(p, p + len, f)
```

<a id="sym-1742314"></a>

## boost::basic_regex::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 379 · prototype

```
basic_regex & boost::basic_regex::do_assign(const charT * p1,const charT * p2,flag_type f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 398](symbols-1741.md#sym-1740915) · [строка 387](symbols-1743.md#sym-1742315)

<a id="sym-1742315"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 383 · function

```
basic_regex & boost::basic_regex::assign(const charT * p1,const charT * p2,flag_type f=regex_constants::normal)
```

Возвращает результат do_assign с аргументами p1, p2, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 383–388

```
387 Возвращает do_assign(p1, p2, f)
```

<a id="sym-1742316"></a>

## boost::basic_regex::set_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 391 · function

```
unsigned int boost::basic_regex::set_expression(const std::basic_string<charT,ST,SA> & p,flag_type f=regex_constants::normal)
```

AST · строки 391–394

```
393 Возвращает set_expression(p.data(), p.data() + p.size(), f)
```

<a id="sym-1742317"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 397 · function

```
boost::basic_regex::basic_regex(const std::basic_string<charT,ST,SA> & p,flag_type f=regex_constants::normal)
```

Передаёт управление assign с аргументами p, f. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает assign(p, f)
```

<a id="sym-1742318"></a>

## boost::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 403 · function

```
boost::basic_regex::basic_regex(InputIterator arg_first,InputIterator arg_last,flag_type f=regex_constants::normal)
```

AST · строки 403–411

```
405 Операция — typedef typename traits::string_type seq_type;
406 Объявляет — seq_type a(arg_first, arg_last);
407 Если (!a.empty())
408   Вызывает assign(static_cast<const charT*>(&*a.begin()), static_cast<const charT*>(&*a.begin() + a.size()), f)
409 Иначе
410   Вызывает assign(static_cast<const charT*>(0), static_cast<const charT*>(0), f)
```

<a id="sym-1742319"></a>

## boost::basic_regex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 414 · function

```
basic_regex & boost::basic_regex::operator =(const std::basic_string<charT,ST,SA> & p)
```

Границы Ctags · строки 414–417

```
416 Возвращает assign(p.data(), p.data() + p.size(), regex_constants::normal)
```

<a id="sym-1742320"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 420 · function

```
basic_regex & boost::basic_regex::assign(const std::basic_string<charT,string_traits,A> & s,flag_type f=regex_constants::normal)
```

Границы Ctags · строки 420–425

```
424 Возвращает assign(s.data(), s.data() + s.size(), f)
```

<a id="sym-1742321"></a>

## boost::basic_regex::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 428 · function

```
basic_regex & boost::basic_regex::assign(InputIterator arg_first,InputIterator arg_last,flag_type f=regex_constants::normal)
```

Границы Ctags · строки 428–441

```
432 Операция — typedef typename traits::string_type seq_type;
433 Объявляет — seq_type a(arg_first, arg_last);
434 Если (a.size())
436   Объявляет — const charT* p1 = &*a.begin();
437   Объявляет — const charT* p2 = &*a.begin() + a.size();
438   Возвращает assign(p1, p2, f)
440 Возвращает assign(static_cast<const charT*>(0), static_cast<const charT*>(0), f)
```

<a id="sym-1742322"></a>

## boost::basic_regex::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 445 · prototype

```
locale_type boost::basic_regex::imbue(locale_type l)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742355)

Комментарий исходника

```

locale:
```

<a id="sym-1742323"></a>

## boost::basic_regex::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 446 · function

```
locale_type boost::basic_regex::getloc() const
```

AST · строки 446–449

```
448 Возвращает m_pimpl.get() ? m_pimpl->getloc() : locale_type()
```

<a id="sym-1742324"></a>

## boost::basic_regex::getflags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 454 · function

```
flag_type boost::basic_regex::getflags() const
```

Возвращает результат flags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает flags()
```

<a id="sym-1742325"></a>

## boost::basic_regex::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 458 · function

```
flag_type boost::basic_regex::flags() const
```

AST · строки 458–461

```
460 Возвращает m_pimpl.get() ? m_pimpl->flags() : 0
```

<a id="sym-1742326"></a>

## boost::basic_regex::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 464 · function

```
std::basic_string<charT> boost::basic_regex::str() const
```

AST · строки 464–467

```
466 Возвращает m_pimpl.get() ? m_pimpl->str() : std::basic_string<charT>()
```

<a id="sym-1742327"></a>

## boost::basic_regex::subexpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 470 · function

```
std::pair<const_iterator,const_iterator> boost::basic_regex::subexpression(std::size_t n) const
```

AST · строки 470–480

```
472 Ветка препроцессора — #ifdef BOOST_REGEX_STANDALONE
473   Если (!m_pimpl.get())
474     Выбрасывает исключение — throw std::logic_error("Can't access subexpressions in an invalid regex.");
475   Ветка препроцессора — #else
476     Если (!m_pimpl.get())
477       Вызывает boost::throw_exception(std::logic_error("Can't access subexpressions in an invalid regex."))
479 Возвращает m_pimpl->subexpression(n)
```

<a id="sym-1742328"></a>

## boost::basic_regex::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 481 · function

```
const_iterator boost::basic_regex::begin() const
```

AST · строки 481–484

```
483 Возвращает (m_pimpl.get() ? m_pimpl->begin() : 0)
```

<a id="sym-1742329"></a>

## boost::basic_regex::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 485 · function

```
const_iterator boost::basic_regex::end() const
```

AST · строки 485–488

```
487 Возвращает (m_pimpl.get() ? m_pimpl->end() : 0)
```

<a id="sym-1742330"></a>

## boost::basic_regex::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 491 · function

```
void boost::basic_regex::swap(basic_regex & that)
```

Передаёт управление m_pimpl.swap с аргументами that.m_pimpl. Сам вызов записан как отдельная инструкция.

AST · строки 491–494

```
493 Вызывает m_pimpl.swap(that.m_pimpl)
```

<a id="sym-1742331"></a>

## boost::basic_regex::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 497 · function

```
size_type boost::basic_regex::size() const
```

AST · строки 497–500

```
499 Возвращает (m_pimpl.get() ? m_pimpl->size() : 0)
```

<a id="sym-1742332"></a>

## boost::basic_regex::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 503 · function

```
size_type boost::basic_regex::max_size() const
```

AST · строки 503–506

```
505 Возвращает UINT_MAX
```

<a id="sym-1742333"></a>

## boost::basic_regex::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 509 · function

```
bool boost::basic_regex::empty() const
```

AST · строки 509–512

```
511 Возвращает (m_pimpl.get() ? 0 != m_pimpl->status() : true)
```

<a id="sym-1742334"></a>

## boost::basic_regex::mark_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 514 · function

```
size_type boost::basic_regex::mark_count() const
```

AST · строки 514–517

```
516 Возвращает (m_pimpl.get() ? m_pimpl->mark_count() : 0)
```

<a id="sym-1742335"></a>

## boost::basic_regex::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 519 · function

```
int boost::basic_regex::status() const
```

AST · строки 519–522

```
521 Возвращает (m_pimpl.get() ? m_pimpl->status() : regex_constants::error_empty)
```

<a id="sym-1742336"></a>

## boost::basic_regex::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 524 · function

```
int boost::basic_regex::compare(const basic_regex & that) const
```

AST · строки 524–537

```
526 Если (m_pimpl.get() == that.m_pimpl.get())
527   Возвращает 0
528 Если (!m_pimpl.get())
529   Возвращает -1
530 Если (!that.m_pimpl.get())
531   Возвращает 1
532 Если (status() != that.status())
533   Возвращает status() - that.status()
534 Если (flags() != that.flags())
535   Возвращает flags() - that.flags()
536 Возвращает str().compare(that.str())
```

<a id="sym-1742337"></a>

## boost::basic_regex::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 538 · function

```
bool boost::basic_regex::operator ==(const basic_regex & e) const
```

AST · строки 538–541

```
540 Возвращает compare(e) == 0
```

<a id="sym-1742338"></a>

## boost::basic_regex::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 542 · function

```
bool boost::basic_regex::operator !=(const basic_regex & e) const
```

AST · строки 542–545

```
544 Возвращает compare(e) != 0
```

<a id="sym-1742339"></a>

## boost::basic_regex::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 546 · function

```
bool boost::basic_regex::operator <(const basic_regex & e) const
```

AST · строки 546–549

```
548 Возвращает compare(e) < 0
```

<a id="sym-1742340"></a>

## boost::basic_regex::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 550 · function

```
bool boost::basic_regex::operator >(const basic_regex & e) const
```

AST · строки 550–553

```
552 Возвращает compare(e) > 0
```

<a id="sym-1742341"></a>

## boost::basic_regex::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 554 · function

```
bool boost::basic_regex::operator <=(const basic_regex & e) const
```

AST · строки 554–557

```
556 Возвращает compare(e) <= 0
```

<a id="sym-1742342"></a>

## boost::basic_regex::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 558 · function

```
bool boost::basic_regex::operator >=(const basic_regex & e) const
```

AST · строки 558–561

```
560 Возвращает compare(e) >= 0
```

<a id="sym-1742343"></a>

## boost::basic_regex::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 566 · function

```
const charT * boost::basic_regex::expression() const
```

AST · строки 566–569

```
568 Возвращает (m_pimpl.get() && !m_pimpl->status() ? m_pimpl->expression() : 0)
```

<a id="sym-1742344"></a>

## boost::basic_regex::set_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 570 · function

```
unsigned int boost::basic_regex::set_expression(const charT * p1,const charT * p2,flag_type f=regex_constants::normal)
```

AST · строки 570–574

```
572 Вызывает assign(p1, p2, f | regex_constants::no_except)
573 Возвращает status()
```

<a id="sym-1742345"></a>

## boost::basic_regex::set_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 575 · function

```
unsigned int boost::basic_regex::set_expression(const charT * p,flag_type f=regex_constants::normal)
```

AST · строки 575–579

```
577 Вызывает assign(p, f | regex_constants::no_except)
578 Возвращает status()
```

<a id="sym-1742346"></a>

## boost::basic_regex::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 580 · function

```
unsigned int boost::basic_regex::error_code() const
```

Возвращает результат status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает status()
```

<a id="sym-1742347"></a>

## boost::basic_regex::get_first_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 587 · function

```
const BOOST_REGEX_DETAIL_NS::re_syntax_base * boost::basic_regex::get_first_state() const
```

AST · строки 587–591

```
589 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
590 Возвращает m_pimpl->get_first_state()
```

<a id="sym-1742348"></a>

## boost::basic_regex::get_restart_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 592 · function

```
unsigned boost::basic_regex::get_restart_type() const
```

AST · строки 592–596

```
594 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
595 Возвращает m_pimpl->get_restart_type()
```

<a id="sym-1742349"></a>

## boost::basic_regex::get_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 597 · function

```
const unsigned char * boost::basic_regex::get_map() const
```

AST · строки 597–601

```
599 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
600 Возвращает m_pimpl->get_map()
```

<a id="sym-1742350"></a>

## boost::basic_regex::get_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 602 · function

```
const::boost::regex_traits_wrapper<traits> & boost::basic_regex::get_traits() const
```

Границы Ctags · строки 602–606

```
604 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
605 Возвращает m_pimpl->get_traits()
```

<a id="sym-1742351"></a>

## boost::basic_regex::can_be_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 607 · function

```
bool boost::basic_regex::can_be_null() const
```

AST · строки 607–611

```
609 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
610 Возвращает m_pimpl->can_be_null()
```

<a id="sym-1742352"></a>

## boost::basic_regex::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 612 · function

```
const BOOST_REGEX_DETAIL_NS::regex_data<charT,traits> & boost::basic_regex::get_data() const
```

Границы Ctags · строки 612–616

```
614 Вызывает BOOST_REGEX_ASSERT(0 != m_pimpl.get())
615 Возвращает m_pimpl->get_data()
```

<a id="sym-1742353"></a>

## boost::basic_regex::get_named_subs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 617 · function

```
std::shared_ptr<BOOST_REGEX_DETAIL_NS::named_subexpressions> boost::basic_regex::get_named_subs() const
```

AST · строки 617–620

```
619 Возвращает m_pimpl
```

<a id="sym-1742354"></a>

## boost::basic_regex::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 633 · function

```
basic_regex<charT,traits> & boost::basic_regex::do_assign(const charT * p1,const charT * p2,flag_type f)
```

Границы Ctags · строки 633–649

```
637 Объявляет — std::shared_ptr<BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits> > temp;
638 Если (!m_pimpl.get())
640   Записывает в temp значение std::shared_ptr<BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits> >(new BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits>())
642 Иначе
644   Записывает в temp значение std::shared_ptr<BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits> >(new BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits>(m_pimpl->m_ptraits))
646 Вызывает temp->assign(p1, p2, f)
647 Вызывает temp.swap(m_pimpl)
648 Возвращает *this
```

<a id="sym-1742355"></a>

## boost::basic_regex::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 652 · function

```
basic_regex<charT,traits>::locale_type boost::basic_regex::imbue(locale_type l)
```

AST · строки 652–658

```
654 Объявляет — std::shared_ptr<BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits> > temp(new BOOST_REGEX_DETAIL_NS::basic_regex_implementation<charT, traits>());
655 Объявляет — locale_type result = temp->imbue(l);
656 Вызывает temp.swap(m_pimpl)
657 Возвращает result
```

<a id="sym-1742356"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 664 · function

```
void boost::swap(basic_regex<charT,traits> & e1,basic_regex<charT,traits> & e2)
```

Передаёт управление e1.swap с аргументами e2. Сам вызов записан как отдельная инструкция.

AST · строки 664–667

```
666 Вызывает e1.swap(e2)
```

<a id="sym-1742357"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 671 · function

```
std::basic_ostream<charT,traits> & boost::operator <<(std::basic_ostream<charT,traits> & os,const basic_regex<charT,traits2> & e)
```

AST · строки 671–675

```
674 Возвращает (os << e.str())
```

<a id="sym-1742358"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 692 · function

```
boost::reg_expression::reg_expression()
```

AST · строки 692–692

```
692 Пустое тело функции.
```

<a id="sym-1742359"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 693 · function

```
boost::reg_expression::reg_expression(const charT * p,flag_type f=regex_constants::normal)
```

AST · строки 693–694

```
694 Инициализирует — : basic_regex<charT, traits>(p, f)
694 Пустое тело функции.
```

<a id="sym-1742360"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 695 · function

```
boost::reg_expression::reg_expression(const charT * p1,const charT * p2,flag_type f=regex_constants::normal)
```

AST · строки 695–696

```
696 Инициализирует — : basic_regex<charT, traits>(p1, p2, f)
696 Пустое тело функции.
```

<a id="sym-1742361"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 697 · function

```
boost::reg_expression::reg_expression(const charT * p,size_type len,flag_type f)
```

AST · строки 697–698

```
698 Инициализирует — : basic_regex<charT, traits>(p, len, f)
698 Пустое тело функции.
```

<a id="sym-1742362"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 699 · function

```
boost::reg_expression::reg_expression(const reg_expression & that)
```

AST · строки 699–700

```
700 Инициализирует — : basic_regex<charT, traits>(that)
700 Пустое тело функции.
```

<a id="sym-1742363"></a>

## boost::reg_expression::~reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 701 · function

```
boost::reg_expression::~reg_expression()
```

AST · строки 701–701

```
701 Пустое тело функции.
```

<a id="sym-1742364"></a>

## boost::reg_expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 702 · function

```
reg_expression & boost::reg_expression::operator =(const reg_expression & that)
```

Возвращает результат this->assign с аргументами that. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 702–705

```
704 Возвращает this->assign(that)
```

<a id="sym-1742365"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 708 · function

```
boost::reg_expression::reg_expression(const std::basic_string<charT,ST,SA> & p,flag_type f=regex_constants::normal)
```

AST · строки 708–711

```
709 Инициализирует — : basic_regex<charT, traits>(p, f)
710 Пустое тело функции.
```

<a id="sym-1742366"></a>

## boost::reg_expression::reg_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 714 · function

```
boost::reg_expression::reg_expression(InputIterator arg_first,InputIterator arg_last,flag_type f=regex_constants::normal)
```

AST · строки 714–717

```
715 Инициализирует — : basic_regex<charT, traits>(arg_first, arg_last, f)
716 Пустое тело функции.
```

<a id="sym-1742367"></a>

## boost::reg_expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex.hpp, строка 720 · function

```
reg_expression & boost::reg_expression::operator =(const std::basic_string<charT,ST,SA> & p)
```

Границы Ctags · строки 720–724

```
722 Вызывает this->assign(p)
723 Возвращает *this
```

<a id="sym-1742368"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 40 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph()
```

AST · строки 40–40

```
40 Инициализирует — : std::pair<charT, charT>(charT(0), charT(0))
40 Пустое тело функции.
```

<a id="sym-1742369"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 41 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph(charT c1)
```

AST · строки 41–41

```
41 Инициализирует — : std::pair<charT, charT>(c1, charT(0))
41 Пустое тело функции.
```

<a id="sym-1742370"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 42 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph(charT c1,charT c2)
```

AST · строки 42–43

```
42 Инициализирует — : std::pair<charT, charT>(c1, c2)
43 Пустое тело функции.
```

<a id="sym-1742371"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 44 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph(const digraph<charT> & d)
```

AST · строки 44–44

```
44 Инициализирует — : std::pair<charT, charT>(d.first, d.second)
44 Пустое тело функции.
```

<a id="sym-1742372"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 45 · prototype

```
digraph<charT> & boost::BOOST_REGEX_DETAIL_NS::digraph::operator =(const digraph<charT> &)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1742373"></a>

## boost::BOOST_REGEX_DETAIL_NS::digraph::digraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 47 · function

```
boost::BOOST_REGEX_DETAIL_NS::digraph::digraph(const Seq & s)
```

AST · строки 47–53

```
47 Инициализирует — : std::pair<charT, charT>()
49 Вызывает BOOST_REGEX_ASSERT(s.size() <= 2)
50 Вызывает BOOST_REGEX_ASSERT(s.size())
51 Записывает в this->first значение s[0]
52 Записывает в this->second значение (s.size() > 1) ? s[1] : 0
```

<a id="sym-1742374"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::basic_char_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 64 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_char_set::basic_char_set()
```

AST · строки 64–71

```
66 Записывает в m_negate значение false
67 Записывает в m_has_digraphs значение false
68 Записывает в m_classes значение 0
69 Записывает в m_negated_classes значение 0
70 Записывает в m_empty значение true
```

<a id="sym-1742375"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_single

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 73 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_single(const digraph_type & s)
```

AST · строки 73–79

```
75 Вызывает m_singles.insert(s)
76 Если (s.second)
77   Записывает в m_has_digraphs значение true
78 Записывает в m_empty значение false
```

<a id="sym-1742376"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 80 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_range(const digraph_type & first,const digraph_type & end)
```

AST · строки 80–95

```
82 Вызывает m_ranges.push_back(first)
83 Вызывает m_ranges.push_back(end)
84 Если (first.second)
86   Записывает в m_has_digraphs значение true
87   Вызывает add_single(first)
89 Если (end.second)
91   Записывает в m_has_digraphs значение true
92   Вызывает add_single(end)
94 Записывает в m_empty значение false
```

<a id="sym-1742377"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 96 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_class(m_type m)
```

AST · строки 96–100

```
98 Обновляет m_classes операцией |= с m
99 Записывает в m_empty значение false
```

<a id="sym-1742378"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_negated_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 101 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_negated_class(m_type m)
```

AST · строки 101–105

```
103 Обновляет m_negated_classes операцией |= с m
104 Записывает в m_empty значение false
```

<a id="sym-1742379"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 106 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::add_equivalent(const digraph_type & s)
```

AST · строки 106–115

```
108 Вызывает m_equivalents.insert(s)
109 Если (s.second)
111   Записывает в m_has_digraphs значение true
112   Вызывает add_single(s)
114 Записывает в m_empty значение false
```

<a id="sym-1742380"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 116 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_char_set::negate()
```

Выполняет присваивание m_negate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–120

```
118 Записывает в m_negate значение true
```

<a id="sym-1742381"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::has_digraphs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 125 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_char_set::has_digraphs() const
```

AST · строки 125–128

```
127 Возвращает m_has_digraphs
```

<a id="sym-1742382"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::is_negated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 129 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_char_set::is_negated() const
```

AST · строки 129–132

```
131 Возвращает m_negate
```

<a id="sym-1742383"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::singles_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 135 · function

```
set_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::singles_begin() const
```

Возвращает результат m_singles.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает m_singles.begin()
```

<a id="sym-1742384"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::singles_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 139 · function

```
set_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::singles_end() const
```

Возвращает результат m_singles.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает m_singles.end()
```

<a id="sym-1742385"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::ranges_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 143 · function

```
list_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::ranges_begin() const
```

Возвращает результат m_ranges.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает m_ranges.begin()
```

<a id="sym-1742386"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::ranges_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 147 · function

```
list_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::ranges_end() const
```

Возвращает результат m_ranges.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает m_ranges.end()
```

<a id="sym-1742387"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::equivalents_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 151 · function

```
set_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::equivalents_begin() const
```

Возвращает результат m_equivalents.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает m_equivalents.begin()
```

<a id="sym-1742388"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::equivalents_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 155 · function

```
set_iterator boost::BOOST_REGEX_DETAIL_NS::basic_char_set::equivalents_end() const
```

Возвращает результат m_equivalents.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает m_equivalents.end()
```

<a id="sym-1742389"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::classes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 159 · function

```
m_type boost::BOOST_REGEX_DETAIL_NS::basic_char_set::classes() const
```

AST · строки 159–162

```
161 Возвращает m_classes
```

<a id="sym-1742390"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::negated_classes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 163 · function

```
m_type boost::BOOST_REGEX_DETAIL_NS::basic_char_set::negated_classes() const
```

AST · строки 163–166

```
165 Возвращает m_negated_classes
```

<a id="sym-1742391"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_char_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 167 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_char_set::empty() const
```

AST · строки 167–170

```
169 Возвращает m_empty
```

<a id="sym-1742392"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 186 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator(regex_data<charT,traits> * data)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741027) · [вариант 2](symbols-1743.md#sym-1742420)

<a id="sym-1742393"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getoffset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 187 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getoffset(void * addr)
```

AST · строки 187–190

```
189 Возвращает getoffset(addr, m_pdata->m_data.data())
```

<a id="sym-1742394"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getoffset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 191 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getoffset(const void * addr,const void * base)
```

AST · строки 191–194

```
193 Возвращает static_cast<const char*>(addr) - static_cast<const char*>(base)
```

<a id="sym-1742395"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 195 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getaddress(std::ptrdiff_t off)
```

AST · строки 195–198

```
197 Возвращает getaddress(off, m_pdata->m_data.data())
```

<a id="sym-1742396"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 199 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getaddress(std::ptrdiff_t off,void * base)
```

AST · строки 199–202

```
201 Возвращает static_cast<re_syntax_base*>(static_cast<void*>(static_cast<char*>(base) + off))
```

<a id="sym-1742397"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 203 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::init(unsigned l_flags)
```

AST · строки 203–207

```
205 Записывает в m_pdata->m_flags значение l_flags
206 Записывает в m_icase значение l_flags & regex_constants::icase
```

<a id="sym-1742398"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 208 · function

```
regbase::flag_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::flags()
```

AST · строки 208–211

```
210 Возвращает m_pdata->m_flags
```

<a id="sym-1742399"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 212 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::flags(regbase::flag_type f)
```

AST · строки 212–219

```
214 Записывает в m_pdata->m_flags значение f
215 Если (m_icase != static_cast<bool>(f & regbase::icase))
217   Записывает в m_icase значение static_cast<bool>(f & regbase::icase)
```

<a id="sym-1742400"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 220 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_state(syntax_element_type t,std::size_t s=sizeof (re_syntax_base))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741028) · [вариант 2](symbols-1743.md#sym-1742421)

Употребления имени в той же области · [строка 678](symbols-1742.md#sym-1741037) · [строка 665](symbols-1743.md#sym-1742430)

<a id="sym-1742401"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::insert_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 221 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::insert_state(std::ptrdiff_t pos,syntax_element_type t,std::size_t s=sizeof (re_syntax_base))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741029) · [вариант 2](symbols-1743.md#sym-1742422)

<a id="sym-1742402"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 222 · prototype

```
re_literal * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_literal(charT c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741030) · [вариант 2](symbols-1743.md#sym-1742423)

<a id="sym-1742403"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 223 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741031) · [вариант 2](symbols-1743.md#sym-1742424)

<a id="sym-1742404"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 224 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set,std::integral_constant<bool,false> *)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742425)

<a id="sym-1742405"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 225 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set,std::integral_constant<bool,true> *)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742429)

<a id="sym-1742406"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::finalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 226 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::finalize(const charT * p1,const charT * p2)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741037) · [вариант 2](symbols-1743.md#sym-1742430)

<a id="sym-1742407"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 244 · prototype

```
basic_regex_creator & boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::operator =(const basic_regex_creator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742408"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 245 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator(const basic_regex_creator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742409"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 247 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_pointers(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741038) · [вариант 2](symbols-1743.md#sym-1742431)

Употребления имени в той же области · [строка 692](symbols-1742.md#sym-1741037) · [строка 679](symbols-1743.md#sym-1742430)

<a id="sym-1742410"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_recursions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 248 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_recursions(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741039) · [вариант 2](symbols-1743.md#sym-1742432)

Употребления имени в той же области · [строка 696](symbols-1742.md#sym-1741037) · [строка 683](symbols-1743.md#sym-1742430)

<a id="sym-1742411"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 249 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmaps(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741040) · [вариант 2](symbols-1743.md#sym-1742433)

Употребления имени в той же области · [строка 703](symbols-1742.md#sym-1741037) · [строка 690](symbols-1743.md#sym-1742430)

<a id="sym-1742412"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::calculate_backstep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 250 · prototype

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::calculate_backstep(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741041) · [вариант 2](symbols-1743.md#sym-1742434)

<a id="sym-1742413"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 251 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmap(re_syntax_base * state,unsigned char * l_map,unsigned int * pnull,unsigned char mask)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741044) · [вариант 2](symbols-1743.md#sym-1742437)

Употребления имени в той же области · [строка 711](symbols-1742.md#sym-1741037) · [строка 970](symbols-1742.md#sym-1741040) · [строка 698](symbols-1743.md#sym-1742430) · [строка 957](symbols-1743.md#sym-1742433)

<a id="sym-1742414"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_restart_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 252 · prototype

```
unsigned boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_restart_type(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741045) · [вариант 2](symbols-1743.md#sym-1742438)

<a id="sym-1742415"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_all_masks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 253 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_all_masks(unsigned char * bits,unsigned char)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741046) · [вариант 2](symbols-1743.md#sym-1742439)

Употребления имени в той же области · [строка 1183](symbols-1742.md#sym-1741044) · [строка 1172](symbols-1743.md#sym-1742437)

<a id="sym-1742416"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::is_bad_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 254 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::is_bad_repeat(re_syntax_base * pt)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741047) · [вариант 2](symbols-1743.md#sym-1742440)

<a id="sym-1742417"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_bad_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 255 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_bad_repeat(re_syntax_base * pt)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741048) · [вариант 2](symbols-1743.md#sym-1742441)

Употребления имени в той же области · [строка 1304](symbols-1742.md#sym-1741044) · [строка 1293](symbols-1743.md#sym-1742437)

<a id="sym-1742418"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_repeat_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 256 · prototype

```
syntax_element_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_repeat_type(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741049) · [вариант 2](symbols-1743.md#sym-1742442)

<a id="sym-1742419"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::probe_leading_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 257 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::probe_leading_repeat(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741050) · [вариант 2](symbols-1743.md#sym-1742443)

Употребления имени в той же области · [строка 715](symbols-1742.md#sym-1741037) · [строка 702](symbols-1743.md#sym-1742430)

<a id="sym-1742420"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 261 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator(regex_data<charT,traits> * data)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 261–283

```
262 Инициализирует — : m_pdata(data), m_traits(*(data->m_ptraits)), m_last_state(0), m_icase(false), m_repeater_id(0), m_has_backrefs(false), m_bad_repeats(0), m_has_recursions(false), m_word_mask(0), m_mask_space(0), m_lower_mask(0), m_upper_mask(0), m_alpha_mask(0)
265 Вызывает m_pdata->m_data.clear()
266 Записывает в m_pdata->m_status значение ::boost::regex_constants::error_ok
267 Объявляет — static const charT w = 'w';
268 Объявляет — static const charT s = 's';
269 Объявляет — static const charT l[5] = { 'l', 'o', 'w', 'e', 'r', };
270 Объявляет — static const charT u[5] = { 'u', 'p', 'p', 'e', 'r', };
271 Объявляет — static const charT a[5] = { 'a', 'l', 'p', 'h', 'a', };
272 Записывает в m_word_mask значение m_traits.lookup_classname(&w, &w +1)
273 Записывает в m_mask_space значение m_traits.lookup_classname(&s, &s +1)
274 Записывает в m_lower_mask значение m_traits.lookup_classname(l, l + 5)
275 Записывает в m_upper_mask значение m_traits.lookup_classname(u, u + 5)
276 Записывает в m_alpha_mask значение m_traits.lookup_classname(a, a + 5)
277 Записывает в m_pdata->m_word_mask значение m_word_mask
278 Вызывает BOOST_REGEX_ASSERT(m_word_mask != 0)
279 Вызывает BOOST_REGEX_ASSERT(m_mask_space != 0)
280 Вызывает BOOST_REGEX_ASSERT(m_lower_mask != 0)
281 Вызывает BOOST_REGEX_ASSERT(m_upper_mask != 0)
282 Вызывает BOOST_REGEX_ASSERT(m_alpha_mask != 0)
```

<a id="sym-1742421"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 286 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_state(syntax_element_type t,std::size_t s)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 286–302

```
289 Если (t == syntax_element_backref)
290   Записывает в this->m_has_backrefs значение true
292 Вызывает m_pdata->m_data.align()
294 Если (m_last_state)
295   Записывает в m_last_state->next.i значение m_pdata->m_data.size() - getoffset(m_last_state)
297 Записывает в m_last_state значение static_cast<re_syntax_base*>(m_pdata->m_data.extend(s))
299 Записывает в m_last_state->next.i значение 0
300 Записывает в m_last_state->type значение t
301 Возвращает m_last_state
```

<a id="sym-1742422"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::insert_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 305 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::insert_state(std::ptrdiff_t pos,syntax_element_type t,std::size_t s)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 305–321

```
308 Вызывает m_pdata->m_data.align()
310 Если (m_last_state)
311   Записывает в m_last_state->next.i значение m_pdata->m_data.size() - getoffset(m_last_state)
313 Объявляет — std::ptrdiff_t off = getoffset(m_last_state) + s;
315 Объявляет — re_syntax_base* new_state = static_cast<re_syntax_base*>(m_pdata->m_data.insert(pos, s));
317 Записывает в new_state->next.i значение s
318 Записывает в new_state->type значение t
319 Записывает в m_last_state значение getaddress(off)
320 Возвращает new_state
```

<a id="sym-1742423"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 324 · function

```
re_literal * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_literal(charT c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 324–346

```
326 Объявляет — re_literal* result;
328 Если ((0 == m_last_state) || (m_last_state->type != syntax_element_literal))
331   Записывает в result значение static_cast<re_literal*>(append_state(syntax_element_literal, sizeof(re_literal) + sizeof(charT)))
332   Записывает в result->length значение 1
333   Записывает в *static_cast<charT*>(static_cast<void*>(result+1)) значение m_traits.translate(c, m_icase)
335 Иначе
338   Объявляет — std::ptrdiff_t off = getoffset(m_last_state);
339   Вызывает m_pdata->m_data.extend(sizeof(charT))
340   Записывает в m_last_state значение result = static_cast<re_literal*>(getaddress(off))
341   Объявляет — charT* characters = static_cast<charT*>(static_cast<void*>(result+1));
342   Записывает в characters[result->length] значение m_traits.translate(c, m_icase)
343   Обновляет result->length операцией += с 1
345 Возвращает result
```

<a id="sym-1742424"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 349 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 349–356

```
352 Операция — typedef std::integral_constant<bool, (sizeof(charT) == 1) > truth_type;
353 Возвращает char_set.has_digraphs() ? append_set(char_set, static_cast<std::integral_constant<bool, false>*>(0)) : append_set(char_set, static_cast<truth_type*>(0))
```

<a id="sym-1742425"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 359 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set,std::integral_constant<bool,false> *)
```

AST · строки 359–501

```
362 Операция — typedef typename traits::string_type string_type;
363 Операция — typedef typename basic_char_set<charT, traits>::list_iterator item_iterator;
364 Операция — typedef typename basic_char_set<charT, traits>::set_iterator set_iterator;
365 Операция — typedef typename traits::char_class_type m_type;
367 Объявляет — re_set_long<m_type>* result = static_cast<re_set_long<m_type>*>(append_state(syntax_element_long_set, sizeof(re_set_long<m_type>)));
371 Записывает в result->csingles значение static_cast<unsigned int>(std::distance(char_set.singles_begin(), char_set.singles_end()))
372 Записывает в result->cranges значение static_cast<unsigned int>(std::distance(char_set.ranges_begin(), char_set.ranges_end())) / 2
373 Записывает в result->cequivalents значение static_cast<unsigned int>(std::distance(char_set.equivalents_begin(), char_set.equivalents_end()))
374 Записывает в result->cclasses значение char_set.classes()
375 Записывает в result->cnclasses значение char_set.negated_classes()
376 Если (flags() & regbase::icase)
379   Если (((result->cclasses & m_lower_mask) == m_lower_mask) || ((result->cclasses & m_upper_mask) == m_upper_mask))
380     Обновляет result->cclasses операцией |= с m_alpha_mask
381   Если (((result->cnclasses & m_lower_mask) == m_lower_mask) || ((result->cnclasses & m_upper_mask) == m_upper_mask))
382     Обновляет result->cnclasses операцией |= с m_alpha_mask
385 Записывает в result->isnot значение char_set.is_negated()
386 Записывает в result->singleton значение !char_set.has_digraphs()
390 Объявляет — std::ptrdiff_t offset = getoffset(result);
394 Объявляет — item_iterator first, last;
395 Объявляет — set_iterator sfirst, slast;
396 Записывает в sfirst значение char_set.singles_begin()
397 Записывает в slast значение char_set.singles_end()
398 Цикл с условием — while(sfirst != slast)
400   Объявляет — charT* p = static_cast<charT*>(this->m_pdata->m_data.extend(sizeof(charT) * (sfirst->first == static_cast<charT>(0) ? 1 : sfirst->second ? 3 : 2)));
401   Записывает в p[0] значение m_traits.translate(sfirst->first, m_icase)
402   Если (sfirst->first == static_cast<charT>(0))
404     Записывает в p[0] значение 0
406   Иначе
406     Если (sfirst->second)
408       Записывает в p[1] значение m_traits.translate(sfirst->second, m_icase)
409       Записывает в p[2] значение 0
411     Иначе
412       Записывает в p[1] значение 0
413   Операция — ++sfirst
418 Записывает в first значение char_set.ranges_begin()
419 Записывает в last значение char_set.ranges_end()
420 Цикл с условием — while(first != last)
423   Объявляет — digraph<charT> c1 = *first;
424   Записывает в c1.first значение this->m_traits.translate(c1.first, this->m_icase)
425   Записывает в c1.second значение this->m_traits.translate(c1.second, this->m_icase)
426   Операция — ++first
427   Объявляет — digraph<charT> c2 = *first;
428   Записывает в c2.first значение this->m_traits.translate(c2.first, this->m_icase)
429   Записывает в c2.second значение this->m_traits.translate(c2.second, this->m_icase)
430   Операция — ++first
431   Объявляет — string_type s1, s2;
433   Если (flags() & regex_constants::collate)
436     Объявляет — charT a1[3] = { c1.first, c1.second, charT(0), };
437     Объявляет — charT a2[3] = { c2.first, c2.second, charT(0), };
438     Записывает в s1 значение this->m_traits.transform(a1, (a1[1] ? a1+2 : a1+1))
439     Записывает в s2 значение this->m_traits.transform(a2, (a2[1] ? a2+2 : a2+1))
440     Если (s1.empty())
441       Записывает в s1 значение string_type(1, charT(0))
442     Если (s2.empty())
443       Записывает в s2 значение string_type(1, charT(0))
445   Иначе
447     Если (c1.second)
449       Вызывает s1.insert(s1.end(), c1.first)
450       Вызывает s1.insert(s1.end(), c1.second)
452     Иначе
453       Записывает в s1 значение string_type(1, c1.first)
454     Если (c2.second)
456       Вызывает s2.insert(s2.end(), c2.first)
457       Вызывает s2.insert(s2.end(), c2.second)
459     Иначе
460       Вызывает s2.insert(s2.end(), c2.first)
462   Если (s1 > s2)
465     Возвращает 0
467   Объявляет — charT* p = static_cast<charT*>(this->m_pdata->m_data.extend(sizeof(charT) * (s1.size() + s2.size() + 2) ) );
468   Вызывает BOOST_REGEX_DETAIL_NS::copy(s1.begin(), s1.end(), p)
469   Записывает в p[s1.size()] значение charT(0)
470   Обновляет p операцией += с s1.size() + 1
471   Вызывает BOOST_REGEX_DETAIL_NS::copy(s2.begin(), s2.end(), p)
472   Записывает в p[s2.size()] значение charT(0)
477 Записывает в sfirst значение char_set.equivalents_begin()
478 Записывает в slast значение char_set.equivalents_end()
479 Цикл с условием — while(sfirst != slast)
481   Объявляет — string_type s;
482   Если (sfirst->second)
484     Объявляет — charT cs[3] = { sfirst->first, sfirst->second, charT(0), };
485     Записывает в s значение m_traits.transform_primary(cs, cs+2)
487   Иначе
488     Записывает в s значение m_traits.transform_primary(&sfirst->first, &sfirst->first+1)
489   Если (s.empty())
490     Возвращает 0
491   Объявляет — charT* p = static_cast<charT*>(this->m_pdata->m_data.extend(sizeof(charT) * (s.size()+1) ) );
492   Вызывает BOOST_REGEX_DETAIL_NS::copy(s.begin(), s.end(), p)
493   Записывает в p[s.size()] значение charT(0)
494   Операция — ++sfirst
499 Записывает в m_last_state значение result = static_cast<re_set_long<m_type>*>(getaddress(offset))
500 Возвращает result
```

<a id="sym-1742426"></a>

## boost::BOOST_REGEX_DETAIL_NS::char_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 504 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::char_less(T t1,T t2)
```

Результат определяет оператор < для левого операнда t1 и правого операнда t2.

AST · строки 504–507

```
506 Возвращает t1 < t2
```

<a id="sym-1742427"></a>

## boost::BOOST_REGEX_DETAIL_NS::char_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 508 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::char_less(char t1,char t2)
```

AST · строки 508–511

```
510 Возвращает static_cast<unsigned char>(t1) < static_cast<unsigned char>(t2)
```

<a id="sym-1742428"></a>

## boost::BOOST_REGEX_DETAIL_NS::char_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 512 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::char_less(signed char t1,signed char t2)
```

AST · строки 512–515

```
514 Возвращает static_cast<unsigned char>(t1) < static_cast<unsigned char>(t2)
```

<a id="sym-1742429"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 518 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set,std::integral_constant<bool,true> *)
```

AST · строки 518–656

```
521 Операция — typedef typename traits::string_type string_type;
522 Операция — typedef typename basic_char_set<charT, traits>::list_iterator item_iterator;
523 Операция — typedef typename basic_char_set<charT, traits>::set_iterator set_iterator;
525 Объявляет — re_set* result = static_cast<re_set*>(append_state(syntax_element_set, sizeof(re_set)));
526 Объявляет — bool negate = char_set.is_negated();
527 Вызывает std::memset(result->_map, 0, sizeof(result->_map))
531 Объявляет — item_iterator first, last;
532 Объявляет — set_iterator sfirst, slast;
533 Записывает в sfirst значение char_set.singles_begin()
534 Записывает в slast значение char_set.singles_end()
535 Цикл с условием — while(sfirst != slast)
537   Цикл — for(unsigned int i = 0; i < (1 << CHAR_BIT); ++i)
539     Если (this->m_traits.translate(static_cast<charT>(i), this->m_icase) == this->m_traits.translate(sfirst->first, this->m_icase))
541       Записывает в result->_map[i] значение true
543   Операция — ++sfirst
548 Записывает в first значение char_set.ranges_begin()
549 Записывает в last значение char_set.ranges_end()
550 Цикл с условием — while(first != last)
553   Объявляет — charT c1 = this->m_traits.translate(first->first, this->m_icase);
554   Операция — ++first
555   Объявляет — charT c2 = this->m_traits.translate(first->first, this->m_icase);
556   Операция — ++first
558   Если (flags() & regex_constants::collate)
561     Объявляет — charT c3[2] = { c1, charT(0), };
562     Объявляет — string_type s1 = this->m_traits.transform(c3, c3+1);
563     Записывает в c3[0] значение c2
564     Объявляет — string_type s2 = this->m_traits.transform(c3, c3+1);
565     Если (s1 > s2)
568       Возвращает 0
570     Вызывает BOOST_REGEX_ASSERT(c3[1] == charT(0))
571     Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
573       Записывает в c3[0] значение static_cast<charT>(i)
574       Объявляет — string_type s3 = this->m_traits.transform(c3, c3 +1);
575       Если ((s1 <= s3) && (s3 <= s2))
576         Записывает в result->_map[i] значение true
579   Иначе
581     Если (char_less(c2, c1))
584       Возвращает 0
587     Вызывает std::memset(result->_map + static_cast<unsigned char>(c1), true, static_cast<unsigned char>(1u) + static_cast<unsigned char>(static_cast<unsigned char>(c2) - static_cast<unsigned char>(c1)))
593 Операция — typedef typename traits::char_class_type m_type;
594 Объявляет — m_type m = char_set.classes();
595 Если (flags() & regbase::icase)
598   Если (((m & m_lower_mask) == m_lower_mask) || ((m & m_upper_mask) == m_upper_mask))
599     Обновляет m операцией |= с m_alpha_mask
601 Если (m != 0)
603   Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
605     Если (this->m_traits.isctype(static_cast<charT>(i), m))
606       Записывает в result->_map[i] значение true
612 Записывает в m значение char_set.negated_classes()
613 Если (flags() & regbase::icase)
616   Если (((m & m_lower_mask) == m_lower_mask) || ((m & m_upper_mask) == m_upper_mask))
617     Обновляет m операцией |= с m_alpha_mask
619 Если (m != 0)
621   Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
623     Если (0 == this->m_traits.isctype(static_cast<charT>(i), m))
624       Записывает в result->_map[i] значение true
630 Записывает в sfirst значение char_set.equivalents_begin()
631 Записывает в slast значение char_set.equivalents_end()
632 Цикл с условием — while(sfirst != slast)
634   Объявляет — string_type s;
635   Вызывает BOOST_REGEX_ASSERT(static_cast<charT>(0) == sfirst->second)
636   Записывает в s значение m_traits.transform_primary(&sfirst->first, &sfirst->first+1)
637   Если (s.empty())
638     Возвращает 0
639   Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
641     Объявляет — charT c[2] = { (static_cast<charT>(i)), charT(0), };
642     Объявляет — string_type s2 = this->m_traits.transform_primary(c, c+1);
643     Если (s == s2)
644       Записывает в result->_map[i] значение true
646   Операция — ++sfirst
648 Если (negate)
650   Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
652     Записывает в result->_map[i] значение !(result->_map[i])
655 Возвращает result
```

<a id="sym-1742430"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::finalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 659 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::finalize(const charT * p1,const charT * p2)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 659–703

```
661 Если (this->m_pdata->m_status)
662   Завершает вызов без значения
665 Вызывает append_state(syntax_element_match)
667 Объявляет — std::ptrdiff_t len = p2 - p1;
668 Записывает в m_pdata->m_expression_len значение len
669 Объявляет — charT* ps = static_cast<charT*>(m_pdata->m_data.extend(sizeof(charT) * (1 + (p2 - p1))));
670 Записывает в m_pdata->m_expression значение ps
671 Вызывает BOOST_REGEX_DETAIL_NS::copy(p1, p2, ps)
672 Записывает в ps[p2 - p1] значение 0
675 Записывает в m_pdata->m_status значение 0
677 Записывает в m_pdata->m_first_state значение static_cast<re_syntax_base*>(m_pdata->m_data.data())
679 Вызывает fixup_pointers(m_pdata->m_first_state)
680 Если (m_has_recursions)
682   Записывает в m_pdata->m_has_recursions значение true
683   Вызывает fixup_recursions(m_pdata->m_first_state)
684   Если (this->m_pdata->m_status)
685     Завершает вызов без значения
687 Иначе
688   Записывает в m_pdata->m_has_recursions значение false
690 Вызывает create_startmaps(m_pdata->m_first_state)
692 Вызывает std::memset(m_pdata->m_startmap, 0, sizeof(m_pdata->m_startmap))
693 Записывает в m_pdata->m_can_be_null значение 0
695 Записывает в m_bad_repeats значение 0
696 Если (m_has_recursions)
697   Вызывает m_recursion_checks.assign(1 + m_pdata->m_mark_count, 0u)
698 Вызывает create_startmap(m_pdata->m_first_state, m_pdata->m_startmap, &(m_pdata->m_can_be_null), mask_all)
700 Записывает в m_pdata->m_restart_type значение get_restart_type(m_pdata->m_first_state)
702 Вызывает probe_leading_repeat(m_pdata->m_first_state)
```

<a id="sym-1742431"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 706 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_pointers(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 706–742

```
708 Цикл с условием — while(state)
710   Выбор ветви — switch(state->type)
712     Ветка syntax_element_recurse
713       Записывает в m_has_recursions значение true
714       Если (state->next.i)
715         Записывает в state->next.p значение getaddress(state->next.i, state)
716       Иначе
717         Записывает в state->next.p значение 0
718       Выходит из ближайшего цикла или switch — break;
719     Ветка syntax_element_rep
720     Ветка syntax_element_dot_rep
721     Ветка syntax_element_char_rep
722     Ветка syntax_element_short_set_rep
723     Ветка syntax_element_long_set_rep
725       Записывает в static_cast<re_repeat*>(state)->state_id значение m_repeater_id++
726       Операция — BOOST_REGEX_FALLTHROUGH
727     Ветка syntax_element_alt
728       Вызывает std::memset(static_cast<re_alt*>(state)->_map, 0, sizeof(static_cast<re_alt*>(state)->_map))
729       Записывает в static_cast<re_alt*>(state)->can_be_null значение 0
730       Операция — BOOST_REGEX_FALLTHROUGH
731     Ветка syntax_element_jump
732       Записывает в static_cast<re_jump*>(state)->alt.p значение getaddress(static_cast<re_jump*>(state)->alt.i, state)
733       Операция — BOOST_REGEX_FALLTHROUGH
734     Ветка default
735       Если (state->next.i)
736         Записывает в state->next.p значение getaddress(state->next.i, state)
737       Иначе
738         Записывает в state->next.p значение 0
740   Записывает в state значение state->next.p
```

<a id="sym-1742432"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_recursions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 745 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_recursions(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 745–878

```
747 Объявляет — re_syntax_base* base = state;
748 Цикл с условием — while(state)
750   Выбор ветви — switch(state->type)
752     Ветка syntax_element_assert_backref
755       Объявляет — int idx = static_cast<const re_brace*>(state)->index;
756       Если (idx < 0)
758         Записывает в idx значение -idx-1
759         Если (idx >= hash_value_mask)
761           Записывает в idx значение m_pdata->get_id(idx)
762           Если (idx <= 0)
765             Если (0 == this->m_pdata->m_status)
766               Записывает в this->m_pdata->m_status значение boost::regex_constants::error_bad_pattern
770             Записывает в this->m_pdata->m_expression значение 0
771             Записывает в this->m_pdata->m_expression_len значение 0
775             Если (0 == (this->flags() & regex_constants::no_except))
777               Объявляет — std::string message = "Encountered a forward reference to a marked sub-expression that does not exist.";
778               Объявляет — boost::regex_error e(message, boost::regex_constants::error_bad_pattern, 0);
779               Вызывает e.raise()
785       Выходит из ближайшего цикла или switch — break;
786     Ветка syntax_element_recurse
788       Объявляет — bool ok = false;
789       Объявляет — re_syntax_base* p = base;
790       Объявляет — std::ptrdiff_t idx = static_cast<re_jump*>(state)->alt.i;
791       Если (idx >= hash_value_mask)
797         Записывает в idx значение m_pdata->get_id(static_cast<int>(idx))
799       Если (idx < 0)
801         Записывает в ok значение false
803       Иначе
805         Цикл с условием — while(p)
807           Если ((p->type == syntax_element_startmark) && (static_cast<re_brace*>(p)->index == idx))
812             Записывает в static_cast<re_jump*>(state)->alt.p значение p
813             Записывает в ok значение true
817             Записывает в p значение p->next.p
818             Объявляет — int next_rep_id = 0;
819             Цикл с условием — while(p)
821               Выбор ветви — switch(p->type)
823                 Ветка syntax_element_rep
824                 Ветка syntax_element_dot_rep
825                 Ветка syntax_element_char_rep
826                 Ветка syntax_element_short_set_rep
827                 Ветка syntax_element_long_set_rep
828                   Записывает в next_rep_id значение static_cast<re_repeat*>(p)->state_id
829                   Выходит из ближайшего цикла или switch — break;
830                 Ветка syntax_element_endmark
831                   Если (static_cast<const re_brace*>(p)->index == idx)
832                     Записывает в next_rep_id значение -1
833                   Выходит из ближайшего цикла или switch — break;
834                 Ветка default
835                   Выходит из ближайшего цикла или switch — break;
837               Если (next_rep_id)
838                 Выходит из ближайшего цикла или switch — break;
839               Записывает в p значение p->next.p
841             Если (next_rep_id > 0)
843               Записывает в static_cast<re_recurse*>(state)->state_id значение next_rep_id - 1
846             Выходит из ближайшего цикла или switch — break;
848           Записывает в p значение p->next.p
851       Если (!ok)
854         Если (0 == this->m_pdata->m_status)
855           Записывает в this->m_pdata->m_status значение boost::regex_constants::error_bad_pattern
859         Записывает в this->m_pdata->m_expression значение 0
860         Записывает в this->m_pdata->m_expression_len значение 0
864         Если (0 == (this->flags() & regex_constants::no_except))
866           Объявляет — std::string message = "Encountered a forward reference to a recursive sub-expression that does not exist.";
867           Объявляет — boost::regex_error e(message, boost::regex_constants::error_bad_pattern, 0);
868           Вызывает e.raise()
872       Выходит из ближайшего цикла или switch — break;
873     Ветка default
874       Выходит из ближайшего цикла или switch — break;
876   Записывает в state значение state->next.p
```

<a id="sym-1742433"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 881 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmaps(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 881–968

```
891 Объявляет — bool l_icase = m_icase;
892 Объявляет — std::vector<std::pair<bool, re_syntax_base*> > v;
894 Цикл с условием — while(state)
896   Выбор ветви — switch(state->type)
898     Ветка syntax_element_toggle_case
900       Записывает в m_icase значение static_cast<re_case*>(state)->icase
901       Записывает в state значение state->next.p
902       Переходит к следующей итерации — continue;
903     Ветка syntax_element_alt
904     Ветка syntax_element_rep
905     Ветка syntax_element_dot_rep
906     Ветка syntax_element_char_rep
907     Ветка syntax_element_short_set_rep
908     Ветка syntax_element_long_set_rep
910       Вызывает v.push_back(std::pair<bool, re_syntax_base*>(m_icase, state))
911       Записывает в state значение state->next.p
912       Выходит из ближайшего цикла или switch — break;
913     Ветка syntax_element_backstep
915       Записывает в static_cast<re_brace*>(state)->index значение this->calculate_backstep(state->next.p)
917       Если (static_cast<re_brace*>(state)->index < 0)
920         Если (0 == this->m_pdata->m_status)
921           Записывает в this->m_pdata->m_status значение boost::regex_constants::error_bad_pattern
925         Записывает в this->m_pdata->m_expression значение 0
926         Записывает в this->m_pdata->m_expression_len значение 0
930         Если (0 == (this->flags() & regex_constants::no_except))
932           Объявляет — std::string message = "Invalid lookbehind assertion encountered in the regular expression.";
933           Объявляет — boost::regex_error e(message, boost::regex_constants::error_bad_pattern, 0);
934           Вызывает e.raise()
937       Операция — BOOST_REGEX_FALLTHROUGH
938     Ветка default
939       Записывает в state значение state->next.p
944 Цикл с условием — while(!v.empty())
947   Если (m_has_recursions)
948     Вызывает m_recursion_checks.assign(1 + m_pdata->m_mark_count, 0u)
950   Объявляет — const std::pair<bool, re_syntax_base*>& p = v.back();
951   Записывает в m_icase значение p.first
952   Записывает в state значение p.second
953   Вызывает v.pop_back()
956   Записывает в m_bad_repeats значение 0
957   Вызывает create_startmap(state->next.p, static_cast<re_alt*>(state)->_map, &static_cast<re_alt*>(state)->can_be_null, mask_take)
958   Записывает в m_bad_repeats значение 0
960   Если (m_has_recursions)
961     Вызывает m_recursion_checks.assign(1 + m_pdata->m_mark_count, 0u)
962   Вызывает create_startmap(static_cast<re_alt*>(state)->alt.p, static_cast<re_alt*>(state)->_map, &static_cast<re_alt*>(state)->can_be_null, mask_skip)
964   Записывает в state->type значение this->get_repeat_type(state)
967 Записывает в m_icase значение l_icase
```

<a id="sym-1742434"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::calculate_backstep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 971 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::calculate_backstep(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 971–1063

```
973 Операция — typedef typename traits::char_class_type m_type;
974 Объявляет — int result = 0;
975 Цикл с условием — while(state)
977   Выбор ветви — switch(state->type)
979     Ветка syntax_element_startmark
980       Если ((static_cast<re_brace*>(state)->index == -1) || (static_cast<re_brace*>(state)->index == -2))
983         Записывает в state значение static_cast<re_jump*>(state->next.p)->alt.p->next.p
984         Переходит к следующей итерации — continue;
986       Иначе
986         Если (static_cast<re_brace*>(state)->index == -3)
988           Записывает в state значение state->next.p->next.p
989           Переходит к следующей итерации — continue;
991       Выходит из ближайшего цикла или switch — break;
992     Ветка syntax_element_endmark
993       Если ((static_cast<re_brace*>(state)->index == -1) || (static_cast<re_brace*>(state)->index == -2))
995         Возвращает result
996       Выходит из ближайшего цикла или switch — break;
997     Ветка syntax_element_literal
998       Обновляет result операцией += с static_cast<re_literal*>(state)->length
999       Выходит из ближайшего цикла или switch — break;
1000     Ветка syntax_element_wild
1001     Ветка syntax_element_set
1002       Обновляет result операцией += с 1
1003       Выходит из ближайшего цикла или switch — break;
1004     Ветка syntax_element_dot_rep
1005     Ветка syntax_element_char_rep
1006     Ветка syntax_element_short_set_rep
1007     Ветка syntax_element_backref
1008     Ветка syntax_element_rep
1009     Ветка syntax_element_combining
1010     Ветка syntax_element_long_set_rep
1011     Ветка syntax_element_backstep
1013       Объявляет — re_repeat* rep = static_cast<re_repeat *>(state);
1015       Записывает в state->type значение this->get_repeat_type(state)
1016       Если ((state->type == syntax_element_dot_rep) || (state->type == syntax_element_char_rep) || (state->type == syntax_element_short_set_rep))
1020         Если (rep->max != rep->min)
1021           Возвращает -1
1022         Если (static_cast<std::size_t>((std::numeric_limits<int>::max)() - result) < rep->min)
1023           Возвращает -1
1024         Обновляет result операцией += с static_cast<int>(rep->min)
1025         Записывает в state значение rep->alt.p
1026         Переходит к следующей итерации — continue;
1028       Иначе
1028         Если (state->type == syntax_element_long_set_rep)
1030           Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_long_set)
1031           Если (static_cast<re_set_long<m_type>*>(rep->next.p)->singleton == 0)
1032             Возвращает -1
1033           Если (rep->max != rep->min)
1034             Возвращает -1
1035           Обновляет result операцией += с static_cast<int>(rep->min)
1036           Записывает в state значение rep->alt.p
1037           Переходит к следующей итерации — continue;
1040       Возвращает -1
1041     Ветка syntax_element_long_set
1042       Если (static_cast<re_set_long<m_type>*>(state)->singleton == 0)
1043         Возвращает -1
1044       Обновляет result операцией += с 1
1045       Выходит из ближайшего цикла или switch — break;
1046     Ветка syntax_element_jump
1047       Записывает в state значение static_cast<re_jump*>(state)->alt.p
1048       Переходит к следующей итерации — continue;
1049     Ветка syntax_element_alt
1051       Объявляет — int r1 = calculate_backstep(state->next.p);
1052       Объявляет — int r2 = calculate_backstep(static_cast<re_alt*>(state)->alt.p);
1053       Если ((r1 < 0) || (r1 != r2))
1054         Возвращает -1
1055       Возвращает result + r1
1057     Ветка default
1058       Выходит из ближайшего цикла или switch — break;
1060   Записывает в state значение state->next.p
1062 Возвращает -1
```

<a id="sym-1742435"></a>

## boost::BOOST_REGEX_DETAIL_NS::recursion_saver::recursion_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 1069 · function

```
boost::BOOST_REGEX_DETAIL_NS::recursion_saver::recursion_saver(std::vector<unsigned char> * p)
```

AST · строки 1069–1069

```
1069 Инициализирует — : saved_state(*p), state(p)
1069 Пустое тело функции.
```

<a id="sym-1742436"></a>

## boost::BOOST_REGEX_DETAIL_NS::recursion_saver::~recursion_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 1070 · function

```
boost::BOOST_REGEX_DETAIL_NS::recursion_saver::~recursion_saver()
```

Передаёт управление state->swap с аргументами saved_state. Сам вызов записан как отдельная инструкция.

AST · строки 1070–1073

```
1072 Вызывает state->swap(saved_state)
```

<a id="sym-1742437"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 1077 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmap(re_syntax_base * state,unsigned char * l_map,unsigned int * pnull,unsigned char mask)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1077–1381

```
1079 Объявляет — recursion_saver saved_recursions(&m_recursion_checks);
1080 Объявляет — int not_last_jump = 1;
1081 Объявляет — re_syntax_base* recursion_start = 0;
1082 Объявляет — int recursion_sub = 0;
1083 Объявляет — re_syntax_base* recursion_restart = 0;
1086 Объявляет — bool l_icase = m_icase;
1088 Цикл с условием — while(state)
1090   Выбор ветви — switch(state->type)
1092     Ветка syntax_element_toggle_case
1093       Записывает в l_icase значение static_cast<re_case*>(state)->icase
1094       Записывает в state значение state->next.p
1095       Выходит из ближайшего цикла или switch — break;
1096     Ветка syntax_element_literal
1100       Если (l_map)
1102         Обновляет l_map[0] операцией |= с mask_init
1103         Объявляет — charT first_char = *static_cast<charT*>(static_cast<void*>(static_cast<re_literal*>(state) + 1));
1104         Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1106           Если (m_traits.translate(static_cast<charT>(i), l_icase) == first_char)
1107             Обновляет l_map[i] операцией |= с mask
1110       Завершает вызов без значения
1112     Ветка syntax_element_end_line
1115       Если (l_map)
1117         Обновляет l_map[0] операцией |= с mask_init
1118         Обновляет l_map[static_cast<unsigned>('\n')] операцией |= с mask
1119         Обновляет l_map[static_cast<unsigned>('\r')] операцией |= с mask
1120         Обновляет l_map[static_cast<unsigned>('\f')] операцией |= с mask
1121         Обновляет l_map[0x85] операцией |= с mask
1124       Если (pnull)
1125         Вызывает create_startmap(state->next.p, 0, pnull, mask)
1126       Завершает вызов без значения
1128     Ветка syntax_element_recurse
1130       Вызывает BOOST_REGEX_ASSERT(static_cast<const re_jump*>(state)->alt.p->type == syntax_element_startmark)
1131       Записывает в recursion_sub значение static_cast<re_brace*>(static_cast<const re_jump*>(state)->alt.p)->index
1132       Если (m_recursion_checks[recursion_sub] & 1u)
1135         Если (0 == this->m_pdata->m_status)
1136           Записывает в this->m_pdata->m_status значение boost::regex_constants::error_bad_pattern
1140         Записывает в this->m_pdata->m_expression значение 0
1141         Записывает в this->m_pdata->m_expression_len значение 0
1145         Если (0 == (this->flags() & regex_constants::no_except))
1147           Объявляет — std::string message = "Encountered an infinite recursion.";
1148           Объявляет — boost::regex_error e(message, boost::regex_constants::error_bad_pattern, 0);
1149           Вызывает e.raise()
1152       Иначе
1152         Если (recursion_start == 0)
1154           Записывает в recursion_start значение state
1155           Записывает в recursion_restart значение state->next.p
1156           Записывает в state значение static_cast<re_jump*>(state)->alt.p
1157           Обновляет m_recursion_checks[recursion_sub] операцией |= с 1u
1158           Выходит из ближайшего цикла или switch — break;
1160       Обновляет m_recursion_checks[recursion_sub] операцией |= с 1u
1162       Операция — BOOST_REGEX_FALLTHROUGH
1164     Ветка syntax_element_backref
1166       Если (pnull)
1167         Обновляет *pnull операцией |= с mask
1168       Операция — BOOST_REGEX_FALLTHROUGH
1169     Ветка syntax_element_wild
1172       Вызывает set_all_masks(l_map, mask)
1173       Завершает вызов без значения
1175     Ветка syntax_element_accept
1176     Ветка syntax_element_match
1179       Вызывает set_all_masks(l_map, mask)
1180       Если (pnull)
1181         Обновляет *pnull операцией |= с mask
1182       Завершает вызов без значения
1184     Ветка syntax_element_word_start
1187       Вызывает create_startmap(state->next.p, l_map, pnull, mask)
1188       Если (l_map)
1190         Обновляет l_map[0] операцией |= с mask_init
1191         Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1193           Если (!m_traits.isctype(static_cast<charT>(i), m_word_mask))
1194             Обновляет l_map[i] операцией &= с static_cast<unsigned char>(~mask)
1197       Завершает вызов без значения
1199     Ветка syntax_element_word_end
1202       Вызывает create_startmap(state->next.p, l_map, pnull, mask)
1203       Если (l_map)
1205         Обновляет l_map[0] операцией |= с mask_init
1206         Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1208           Если (m_traits.isctype(static_cast<charT>(i), m_word_mask))
1209             Обновляет l_map[i] операцией &= с static_cast<unsigned char>(~mask)
1212       Завершает вызов без значения
1214     Ветка syntax_element_buffer_end
1217       Если (pnull)
1218         Обновляет *pnull операцией |= с mask
1219       Завершает вызов без значения
1221     Ветка syntax_element_long_set
1222       Если (l_map)
1224         Операция — typedef typename traits::char_class_type m_type;
1225         Если (static_cast<re_set_long<m_type>*>(state)->singleton)
1227           Обновляет l_map[0] операцией |= с mask_init
1228           Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1230             Объявляет — charT c = static_cast<charT>(i);
1231             Если (&c != re_is_set_member(&c, &c + 1, static_cast<re_set_long<m_type>*>(state), *m_pdata, l_icase))
1232               Обновляет l_map[i] операцией |= с mask
1235         Иначе
1236           Вызывает set_all_masks(l_map, mask)
1238       Завершает вызов без значения
1239     Ветка syntax_element_set
1240       Если (l_map)
1242         Обновляет l_map[0] операцией |= с mask_init
1243         Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1245           Если (static_cast<re_set*>(state)->_map[ static_cast<unsigned char>(m_traits.translate(static_cast<charT>(i), l_icase))])
1247             Обновляет l_map[i] операцией |= с mask
1250       Завершает вызов без значения
1251     Ветка syntax_element_jump
1253       Записывает в state значение static_cast<re_alt*>(state)->alt.p
1254       Записывает в not_last_jump значение -1
1255       Выходит из ближайшего цикла или switch — break;
1256     Ветка syntax_element_alt
1257     Ветка syntax_element_rep
1258     Ветка syntax_element_dot_rep
1259     Ветка syntax_element_char_rep
1260     Ветка syntax_element_short_set_rep
1261     Ветка syntax_element_long_set_rep
1263       Объявляет — re_alt* rep = static_cast<re_alt*>(state);
1264       Если (rep->_map[0] & mask_init)
1266         Если (l_map)
1269           Обновляет l_map[0] операцией |= с mask_init
1270           Цикл — for(unsigned int i = 0; i <= UCHAR_MAX; ++i)
1272             Если (rep->_map[i] & mask_any)
1273               Обновляет l_map[i] операцией |= с mask
1276         Если (pnull)
1278           Если (rep->can_be_null & mask_any)
1279             Обновляет *pnull операцией |= с mask
1282       Иначе
1286         Если (is_bad_repeat(state))
1288           Вызывает set_all_masks(l_map, mask)
1289           Если (pnull)
1290             Обновляет *pnull операцией |= с mask
1291           Завершает вызов без значения
1293         Вызывает set_bad_repeat(state)
1294         Вызывает create_startmap(state->next.p, l_map, pnull, mask)
1295         Если ((state->type == syntax_element_alt) || (static_cast<re_repeat*>(state)->min == 0) || (not_last_jump == 0))
1298           Вызывает create_startmap(rep->alt.p, l_map, pnull, mask)
1301       Завершает вызов без значения
1302     Ветка syntax_element_soft_buffer_end
1304       Если (l_map)
1306         Обновляет l_map[0] операцией |= с mask_init
1307         Обновляет l_map[static_cast<unsigned>('\n')] операцией |= с mask
1308         Обновляет l_map[static_cast<unsigned>('\r')] операцией |= с mask
1310       Если (pnull)
1311         Обновляет *pnull операцией |= с mask
1312       Завершает вызов без значения
1313     Ветка syntax_element_endmark
1315       Если (static_cast<re_brace*>(state)->index < 0)
1318         Вызывает set_all_masks(l_map, mask)
1319         Если (pnull)
1320           Обновляет *pnull операцией |= с mask
1321         Завершает вызов без значения
1323       Иначе
1323         Если (recursion_start && (recursion_sub != 0) && (recursion_sub == static_cast<re_brace*>(state)->index))
1326           Записывает в recursion_start значение 0
1327           Записывает в state значение recursion_restart
1328           Выходит из ближайшего цикла или switch — break;
1337       Если (m_pdata->m_has_recursions && static_cast<re_brace*>(state)->index)
1339         Объявляет — bool ok = false;
1340         Объявляет — re_syntax_base* p = m_pdata->m_first_state;
1341         Цикл с условием — while(p)
1343           Если (p->type == syntax_element_recurse)
1345             Объявляет — re_brace* p2 = static_cast<re_brace*>(static_cast<re_jump*>(p)->alt.p);
1346             Если ((p2->type == syntax_element_startmark) && (p2->index == static_cast<re_brace*>(state)->index))
1348               Записывает в ok значение true
1349               Выходит из ближайшего цикла или switch — break;
1352           Записывает в p значение p->next.p
1354         Если (ok && ((m_recursion_checks[static_cast<re_brace*>(state)->index] & 2u) == 0))
1356           Обновляет m_recursion_checks[static_cast<re_brace*>(state)->index] операцией |= с 2u
1357           Вызывает create_startmap(p->next.p, l_map, pnull, mask)
1360       Записывает в state значение state->next.p
1361       Выходит из ближайшего цикла или switch — break;
1363     Ветка syntax_element_commit
1364       Вызывает set_all_masks(l_map, mask)
1366       Записывает в state значение state->next.p
1367       Выходит из ближайшего цикла или switch — break;
1368     Ветка syntax_element_startmark
1370       Если (static_cast<re_brace*>(state)->index == -3)
1372         Записывает в state значение state->next.p->next.p
1373         Выходит из ближайшего цикла или switch — break;
1375       Операция — BOOST_REGEX_FALLTHROUGH
1376     Ветка default
1377       Записывает в state значение state->next.p
1379   Операция — ++not_last_jump
```

<a id="sym-1742438"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_restart_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 1384 · function

```
unsigned boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_restart_type(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1384–1411

```
1389 Цикл с условием — while(state)
1391   Выбор ветви — switch(state->type)
1393     Ветка syntax_element_startmark
1394     Ветка syntax_element_endmark
1395       Записывает в state значение state->next.p
1396       Переходит к следующей итерации — continue;
1397     Ветка syntax_element_start_line
1398       Возвращает regbase::restart_line
1399     Ветка syntax_element_word_start
1400       Возвращает regbase::restart_word
1401     Ветка syntax_element_buffer_start
1402       Возвращает regbase::restart_buf
1403     Ветка syntax_element_restart_continue
1404       Возвращает regbase::restart_continue
1405     Ветка default
1406       Записывает в state значение 0
1407       Переходит к следующей итерации — continue;
1410 Возвращает regbase::restart_any
```

<a id="sym-1742439"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_all_masks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 1414 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_all_masks(unsigned char * bits,unsigned char mask)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1414–1432

```
1421 Если (bits)
1423   Если (bits[0] == 0)
1424     Операция — (std::memset)(bits, mask, 1u << CHAR_BIT)
1425   Иначе
1427     Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
1428       Обновляет bits[i] операцией |= с mask
1430   Обновляет bits[0] операцией |= с mask_init
```

<a id="sym-1742440"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::is_bad_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 1435 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::is_bad_repeat(re_syntax_base * pt)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1435–1454

```
1437 Выбор ветви — switch(pt->type)
1439   Ветка syntax_element_rep
1440   Ветка syntax_element_dot_rep
1441   Ветка syntax_element_char_rep
1442   Ветка syntax_element_short_set_rep
1443   Ветка syntax_element_long_set_rep
1445     Объявляет — unsigned state_id = static_cast<re_repeat*>(pt)->state_id;
1446     Если (state_id >= sizeof(m_bad_repeats) * CHAR_BIT)
1447       Возвращает true
1448     Объявляет — static const std::uintmax_t one = 1uL;
1449     Возвращает m_bad_repeats & (one << state_id)
1451   Ветка default
1452     Возвращает false
```

<a id="sym-1742441"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_bad_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 1457 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_bad_repeat(re_syntax_base * pt)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1457–1476

```
1459 Выбор ветви — switch(pt->type)
1461   Ветка syntax_element_rep
1462   Ветка syntax_element_dot_rep
1463   Ветка syntax_element_char_rep
1464   Ветка syntax_element_short_set_rep
1465   Ветка syntax_element_long_set_rep
1467     Объявляет — unsigned state_id = static_cast<re_repeat*>(pt)->state_id;
1468     Объявляет — static const std::uintmax_t one = 1uL;
1469     Если (state_id <= sizeof(m_bad_repeats) * CHAR_BIT)
1470       Обновляет m_bad_repeats операцией |= с (one << state_id)
1472     Выходит из ближайшего цикла или switch — break;
1473   Ветка default
1474     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1742442"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_repeat_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 1479 · function

```
syntax_element_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_repeat_type(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1479–1505

```
1481 Операция — typedef typename traits::char_class_type m_type;
1482 Если (state->type == syntax_element_rep)
1485   Если (state->next.p->next.p->next.p == static_cast<re_alt*>(state)->alt.p)
1487     Выбор ветви — switch(state->next.p->type)
1489       Ветка BOOST_REGEX_DETAIL_NS::syntax_element_wild
1490         Возвращает BOOST_REGEX_DETAIL_NS::syntax_element_dot_rep
1491       Ветка BOOST_REGEX_DETAIL_NS::syntax_element_literal
1492         Возвращает BOOST_REGEX_DETAIL_NS::syntax_element_char_rep
1493       Ветка BOOST_REGEX_DETAIL_NS::syntax_element_set
1494         Возвращает BOOST_REGEX_DETAIL_NS::syntax_element_short_set_rep
1495       Ветка BOOST_REGEX_DETAIL_NS::syntax_element_long_set
1496         Если (static_cast<BOOST_REGEX_DETAIL_NS::re_set_long<m_type>*>(state->next.p)->singleton)
1497           Возвращает BOOST_REGEX_DETAIL_NS::syntax_element_long_set_rep
1498         Выходит из ближайшего цикла или switch — break;
1499       Ветка default
1500         Выходит из ближайшего цикла или switch — break;
1504 Возвращает state->type
```

<a id="sym-1742443"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::probe_leading_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_creator.hpp, строка 1508 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::probe_leading_repeat(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1508–1566

```
1512 Тело цикла — do
1514   Выбор ветви — switch(state->type)
1516     Ветка syntax_element_startmark
1517       Если (static_cast<re_brace*>(state)->index >= 0)
1519         Записывает в state значение state->next.p
1520         Переходит к следующей итерации — continue;
1522     Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
1523       Операция — # pragma warning(push)
1524       Операция — #pragma warning(disable:6011)
1526     Если ((static_cast<re_brace*>(state)->index == -1) || (static_cast<re_brace*>(state)->index == -2))
1530       Записывает в state значение static_cast<const re_jump*>(state->next.p)->alt.p->next.p
1531       Переходит к следующей итерации — continue;
1533     Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
1534       Операция — # pragma warning(pop)
1536     Если (static_cast<re_brace*>(state)->index == -3)
1539       Записывает в state значение state->next.p->next.p
1540       Переходит к следующей итерации — continue;
1542     Завершает вызов без значения
1543     Ветка syntax_element_endmark
1544     Ветка syntax_element_start_line
1545     Ветка syntax_element_end_line
1546     Ветка syntax_element_word_boundary
1547     Ветка syntax_element_within_word
1548     Ветка syntax_element_word_start
1549     Ветка syntax_element_word_end
1550     Ветка syntax_element_buffer_start
1551     Ветка syntax_element_buffer_end
1552     Ветка syntax_element_restart_continue
1553       Записывает в state значение state->next.p
1554       Выходит из ближайшего цикла или switch — break;
1555     Ветка syntax_element_dot_rep
1556     Ветка syntax_element_char_rep
1557     Ветка syntax_element_short_set_rep
1558     Ветка syntax_element_long_set_rep
1559       Если (this->m_has_backrefs == 0)
1560         Записывает в static_cast<re_repeat*>(state)->leading значение true
1561       Операция — BOOST_REGEX_FALLTHROUGH
1562     Ветка default
1563       Завершает вызов без значения
1512 Условие продолжения — (state)
```

<a id="sym-1742444"></a>

## boost::BOOST_REGEX_DETAIL_NS::umax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 33 · function

```
std::intmax_t boost::BOOST_REGEX_DETAIL_NS::umax(std::integral_constant<bool,false> const &)
```

AST · строки 33–37

```
36 Возвращает std::numeric_limits<std::intmax_t>::is_specialized ? (std::numeric_limits<std::intmax_t>::max)() : INT_MAX
```

<a id="sym-1742445"></a>

## boost::BOOST_REGEX_DETAIL_NS::umax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 38 · function

```
std::intmax_t boost::BOOST_REGEX_DETAIL_NS::umax(std::integral_constant<bool,true> const &)
```

AST · строки 38–41

```
40 Возвращает (std::numeric_limits<std::size_t>::max)()
```

<a id="sym-1742446"></a>

## boost::BOOST_REGEX_DETAIL_NS::umax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 43 · function

```
std::intmax_t boost::BOOST_REGEX_DETAIL_NS::umax()
```

AST с фрагментами · строки 43–46

```
45 Возвращает umax(std::integral_constant<bool, std::numeric_limits<std::intmax_t>::digits >= std::numeric_limits<std::size_t>::digits>())
```

<a id="sym-1742447"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 52 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser(regex_data<charT,traits> * data)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741085) · [вариант 2](symbols-1743.md#sym-1742478)

<a id="sym-1742448"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 53 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse(const charT * p1,const charT * p2,unsigned flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742449"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 54 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741087) · [вариант 2](symbols-1743.md#sym-1742480)

Употребления имени в той же области · [строка 151](symbols-1742.md#sym-1741086) · [строка 259](symbols-1742.md#sym-1741089) · [строка 361](symbols-1742.md#sym-1741091) · [строка 451](symbols-1742.md#sym-1741093)

<a id="sym-1742450"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 55 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position,std::string message,std::ptrdiff_t start_pos)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741088) · [вариант 2](symbols-1743.md#sym-1742481)

Употребления имени в той же области · [строка 151](symbols-1742.md#sym-1741086) · [строка 259](symbols-1742.md#sym-1741089) · [строка 361](symbols-1742.md#sym-1741091) · [строка 451](symbols-1742.md#sym-1741093)

<a id="sym-1742451"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 56 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position,const std::string & message)
```

Передаёт управление fail с аргументами error_code, position, message, position. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает fail(error_code, position, message, position)
```

<a id="sym-1742452"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 61 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_all()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741089) · [вариант 2](symbols-1743.md#sym-1742482)

Употребления имени в той же области · [строка 505](symbols-1742.md#sym-1741093) · [строка 2593](symbols-1742.md#sym-1741110) · [строка 492](symbols-1743.md#sym-1742486) · [строка 2569](symbols-1743.md#sym-1742503)

<a id="sym-1742453"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 62 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741090) · [вариант 2](symbols-1743.md#sym-1742483)

<a id="sym-1742454"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 63 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741091) · [вариант 2](symbols-1743.md#sym-1742484)

<a id="sym-1742455"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 64 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_literal()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741092) · [вариант 2](symbols-1743.md#sym-1742485)

Употребления имени в той же области · [строка 293](symbols-1742.md#sym-1741090) · [строка 401](symbols-1742.md#sym-1741091) · [строка 589](symbols-1742.md#sym-1741094) · [строка 1172](symbols-1742.md#sym-1741098)

<a id="sym-1742456"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_open_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 65 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_open_paren()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741093) · [вариант 2](symbols-1743.md#sym-1742486)

Употребления имени в той же области · [строка 341](symbols-1742.md#sym-1741091) · [строка 579](symbols-1742.md#sym-1741094) · [строка 333](symbols-1743.md#sym-1742484) · [строка 556](symbols-1743.md#sym-1742487)

<a id="sym-1742457"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 66 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic_escape()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741094) · [вариант 2](symbols-1743.md#sym-1742487)

Употребления имени в той же области · [строка 280](symbols-1742.md#sym-1741090) · [строка 272](symbols-1743.md#sym-1742483)

<a id="sym-1742458"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 67 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended_escape()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741095) · [вариант 2](symbols-1743.md#sym-1742488)

Употребления имени в той же области · [строка 345](symbols-1742.md#sym-1741091) · [строка 337](symbols-1743.md#sym-1742484)

<a id="sym-1742459"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_match_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 68 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_match_any()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741096) · [вариант 2](symbols-1743.md#sym-1742489)

Употребления имени в той же области · [строка 282](symbols-1742.md#sym-1741090) · [строка 347](symbols-1742.md#sym-1741091) · [строка 786](symbols-1742.md#sym-1741095) · [строка 274](symbols-1743.md#sym-1742483)

<a id="sym-1742460"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 69 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat(std::size_t low=0,std::size_t high=(std::numeric_limits<std::size_t>::max)())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741097) · [вариант 2](symbols-1743.md#sym-1742490)

Употребления имени в той же области · [строка 297](symbols-1742.md#sym-1741090) · [строка 365](symbols-1742.md#sym-1741091) · [строка 586](symbols-1742.md#sym-1741094) · [строка 1287](symbols-1742.md#sym-1741098)

<a id="sym-1742461"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 70 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat_range(bool isbasic)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741098) · [вариант 2](symbols-1743.md#sym-1742491)

Употребления имени в той же области · [строка 384](symbols-1742.md#sym-1741091) · [строка 602](symbols-1742.md#sym-1741094) · [строка 376](symbols-1743.md#sym-1742484) · [строка 579](symbols-1743.md#sym-1742487)

<a id="sym-1742462"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 71 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_alt()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741099) · [вариант 2](symbols-1743.md#sym-1742492)

Употребления имени в той же области · [строка 319](symbols-1742.md#sym-1741090) · [строка 394](symbols-1742.md#sym-1741091) · [строка 610](symbols-1742.md#sym-1741094) · [строка 311](symbols-1743.md#sym-1742483)

<a id="sym-1742463"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 72 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741100) · [вариант 2](symbols-1743.md#sym-1742493)

Употребления имени в той же области · [строка 316](symbols-1742.md#sym-1741090) · [строка 396](symbols-1742.md#sym-1741091) · [строка 308](symbols-1743.md#sym-1742483) · [строка 388](symbols-1743.md#sym-1742484)

<a id="sym-1742464"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 73 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_backref()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741108) · [вариант 2](symbols-1743.md#sym-1742501)

Употребления имени в той же области · [строка 615](symbols-1742.md#sym-1741094) · [строка 754](symbols-1742.md#sym-1741095) · [строка 592](symbols-1743.md#sym-1742487) · [строка 731](symbols-1743.md#sym-1742488)

<a id="sym-1742465"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 74 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set_literal(basic_char_set<charT,traits> & char_set)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741102) · [вариант 2](symbols-1743.md#sym-1742495)

Употребления имени в той же области · [строка 1383](symbols-1742.md#sym-1741100) · [строка 1469](symbols-1742.md#sym-1741101) · [строка 1362](symbols-1743.md#sym-1742493) · [строка 1448](symbols-1743.md#sym-1742494)

<a id="sym-1742466"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_inner_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 75 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_inner_set(basic_char_set<charT,traits> & char_set)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741101) · [вариант 2](symbols-1743.md#sym-1742494)

<a id="sym-1742467"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_QE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 76 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_QE()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741109) · [вариант 2](symbols-1743.md#sym-1742502)

Употребления имени в той же области · [строка 784](symbols-1742.md#sym-1741095) · [строка 761](symbols-1743.md#sym-1742488)

<a id="sym-1742468"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 77 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_extension()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741110) · [вариант 2](symbols-1743.md#sym-1742503)

Употребления имени в той же области · [строка 463](symbols-1742.md#sym-1741093) · [строка 455](symbols-1743.md#sym-1742486)

<a id="sym-1742469"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 78 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_verb()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741112) · [вариант 2](symbols-1743.md#sym-1742505)

Употребления имени в той же области · [строка 465](symbols-1742.md#sym-1741093) · [строка 457](symbols-1743.md#sym-1742486)

<a id="sym-1742470"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::match_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 79 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::match_verb(const char *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741111) · [вариант 2](symbols-1743.md#sym-1742504)

<a id="sym-1742471"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::add_emacs_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 80 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::add_emacs_code(bool negate)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741113) · [вариант 2](symbols-1743.md#sym-1742506)

Употребления имени в той же области · [строка 697](symbols-1742.md#sym-1741094) · [строка 674](symbols-1743.md#sym-1742487)

<a id="sym-1742472"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unwind_alts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 81 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unwind_alts(std::ptrdiff_t last_paren_start)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741115) · [вариант 2](symbols-1743.md#sym-1742508)

Употребления имени в той же области · [строка 186](symbols-1742.md#sym-1741086) · [строка 173](symbols-1743.md#sym-1742479)

<a id="sym-1742473"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::get_next_set_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 82 · prototype

```
digraph<charT> boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::get_next_set_literal(basic_char_set<charT,traits> & char_set)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741103) · [вариант 2](symbols-1743.md#sym-1742496)

<a id="sym-1742474"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unescape_character

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 83 · prototype

```
charT boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unescape_character()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741107) · [вариант 2](symbols-1743.md#sym-1742500)

<a id="sym-1742475"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 84 · prototype

```
regex_constants::syntax_option_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_options()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741114) · [вариант 2](symbols-1743.md#sym-1742507)

<a id="sym-1742476"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 111 · prototype

```
basic_regex_parser & boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::operator =(const basic_regex_parser &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742477"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 112 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser(const basic_regex_parser &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742478"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 116 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser(regex_data<charT,traits> * data)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 116–120

```
117 Инициализирует — : basic_regex_creator<charT, traits>(data), m_parser_proc(), m_base(0), m_end(0), m_position(0), m_mark_count(0), m_mark_reset(-1), m_max_mark(0), m_paren_start(0), m_alt_insert_point(0), m_has_case_change(false), m_recursion_count(0), m_max_backref(0)
119 Пустое тело функции.
```

<a id="sym-1742479"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 123 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse(const charT * p1,const charT * p2,unsigned l_flags)
```

AST · строки 123–196

```
126 Вызывает this->init(l_flags)
128 Записывает в m_position значение m_base = p1
129 Записывает в m_end значение p2
131 Если ((p1 == p2) && ( ((l_flags & regbase::main_option_type) != regbase::perl_syntax_group) || (l_flags & regbase::no_empty_expressions) ) )
138   Вызывает fail(regex_constants::error_empty, 0)
139   Завершает вызов без значения
142 Выбор ветви — switch(l_flags & regbase::main_option_type)
144   Ветка regbase::perl_syntax_group
146     Записывает в m_parser_proc значение &basic_regex_parser<charT, traits>::parse_extended
150     Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_startmark, sizeof(re_brace)));
151     Записывает в br->index значение 0
152     Записывает в br->icase значение this->flags() & regbase::icase
153     Выходит из ближайшего цикла или switch — break;
155   Ветка regbase::basic_syntax_group
156     Записывает в m_parser_proc значение &basic_regex_parser<charT, traits>::parse_basic
157     Выходит из ближайшего цикла или switch — break;
158   Ветка regbase::literal
159     Записывает в m_parser_proc значение &basic_regex_parser<charT, traits>::parse_literal
160     Выходит из ближайшего цикла или switch — break;
161   Ветка default
164     Вызывает fail(regex_constants::error_unknown, 0, "An invalid combination of regular expression syntax flags was used.")
165     Завершает вызов без значения
169 Объявляет — bool result = parse_all();
173 Вызывает unwind_alts(-1)
175 Вызывает this->flags(l_flags)
178 Если (!result)
180   Вызывает fail(regex_constants::error_paren, std::distance(m_base, m_position), "Found a closing ) with no corresponding opening parenthesis.")
181   Завершает вызов без значения
184 Если (this->m_pdata->m_status)
185   Завершает вызов без значения
187 Записывает в this->m_pdata->m_mark_count значение 1u + (std::size_t)m_mark_count
191 Если (m_max_backref > m_mark_count)
193   Вызывает fail(regex_constants::error_backref, std::distance(m_base, m_position), "Found a backreference to a non-existant sub-expression.")
195 Вызывает this->finalize(p1, p2)
```

<a id="sym-1742480"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 199 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 199–204

```
202 Объявляет — std::string message = this->m_pdata->m_ptraits->error_string(error_code);
203 Вызывает fail(error_code, position, message)
```

<a id="sym-1742481"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 207 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position,std::string message,std::ptrdiff_t start_pos)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 207–243

```
209 Если (0 == this->m_pdata->m_status)
210   Записывает в this->m_pdata->m_status значение error_code
211 Записывает в m_position значение m_end
216 Если (start_pos == position)
217   Записывает в start_pos значение (std::max)(static_cast<std::ptrdiff_t>(0), position - static_cast<std::ptrdiff_t>(10))
218 Объявляет — std::ptrdiff_t end_pos = (std::min)(position + static_cast<std::ptrdiff_t>(10), static_cast<std::ptrdiff_t>(m_end - m_base));
219 Если (error_code != regex_constants::error_empty)
221   Если ((start_pos != 0) || (end_pos != (m_end - m_base)))
222     Обновляет message операцией += с "  The error occurred while parsing the regular expression fragment: '"
223   Иначе
224     Обновляет message операцией += с "  The error occurred while parsing the regular expression: '"
225   Если (start_pos != end_pos)
227     Обновляет message операцией += с std::string(m_base + start_pos, m_base + position)
228     Обновляет message операцией += с ">>>HERE>>>"
229     Обновляет message операцией += с std::string(m_base + position, m_base + end_pos)
231   Обновляет message операцией += с "'."
234 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
235   Если (0 == (this->flags() & regex_constants::no_except))
237     Объявляет — boost::regex_error e(message, error_code, position);
238     Вызывает e.raise()
240   Ветка препроцессора — #else
241     Операция — (void)position
```

<a id="sym-1742482"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 246 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_all()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST с фрагментами · строки 246–260

```
248 Если (++m_recursion_count > 400)
251   Вызывает fail(boost::regex_constants::error_complexity, m_position - m_base, "Exceeded nested brace limit.")
253 Объявляет — bool result = true;
254 Цикл с условием — while(result && (m_position != m_end))
256   Записывает в result значение (this->*m_parser_proc)()
258 Операция — --m_recursion_count
259 Возвращает result
```

<a id="sym-1742483"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 267 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 267–318

```
269 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
271   Ветка regex_constants::syntax_escape
272     Возвращает parse_basic_escape()
273   Ветка regex_constants::syntax_dot
274     Возвращает parse_match_any()
275   Ветка regex_constants::syntax_caret
276     Операция — ++m_position
277     Вызывает this->append_state(syntax_element_start_line)
278     Выходит из ближайшего цикла или switch — break;
279   Ветка regex_constants::syntax_dollar
280     Операция — ++m_position
281     Вызывает this->append_state(syntax_element_end_line)
282     Выходит из ближайшего цикла или switch — break;
283   Ветка regex_constants::syntax_star
284     Если (!(this->m_last_state) || (this->m_last_state->type == syntax_element_start_line))
285       Возвращает parse_literal()
286     Иначе
288       Операция — ++m_position
289       Возвращает parse_repeat()
291   Ветка regex_constants::syntax_plus
292     Если (!(this->m_last_state) || (this->m_last_state->type == syntax_element_start_line) || !(this->flags() & regbase::emacs_ex))
293       Возвращает parse_literal()
294     Иначе
296       Операция — ++m_position
297       Возвращает parse_repeat(1)
299   Ветка regex_constants::syntax_question
300     Если (!(this->m_last_state) || (this->m_last_state->type == syntax_element_start_line) || !(this->flags() & regbase::emacs_ex))
301       Возвращает parse_literal()
302     Иначе
304       Операция — ++m_position
305       Возвращает parse_repeat(0, 1)
307   Ветка regex_constants::syntax_open_set
308     Возвращает parse_set()
309   Ветка regex_constants::syntax_newline
310     Если (this->flags() & regbase::newline_alt)
311       Возвращает parse_alt()
312     Иначе
313       Возвращает parse_literal()
314   Ветка default
315     Возвращает parse_literal()
317 Возвращает true
```

<a id="sym-1742484"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 327 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 327–412

```
329 Объявляет — bool result = true;
330 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
332   Ветка regex_constants::syntax_open_mark
333     Возвращает parse_open_paren()
334   Ветка regex_constants::syntax_close_mark
335     Возвращает false
336   Ветка regex_constants::syntax_escape
337     Возвращает parse_extended_escape()
338   Ветка regex_constants::syntax_dot
339     Возвращает parse_match_any()
340   Ветка regex_constants::syntax_caret
341     Операция — ++m_position
342     Вызывает this->append_state( (this->flags() & regex_constants::no_mod_m ? syntax_element_buffer_start : syntax_element_start_line))
344     Выходит из ближайшего цикла или switch — break;
345   Ветка regex_constants::syntax_dollar
346     Операция — ++m_position
347     Вызывает this->append_state( (this->flags() & regex_constants::no_mod_m ? syntax_element_buffer_end : syntax_element_end_line))
349     Выходит из ближайшего цикла или switch — break;
350   Ветка regex_constants::syntax_star
351     Если (m_position == this->m_base)
353       Вызывает fail(regex_constants::error_badrepeat, 0, "The repeat operator \"*\" cannot start a regular expression.")
354       Возвращает false
356     Операция — ++m_position
357     Возвращает parse_repeat()
358   Ветка regex_constants::syntax_question
359     Если (m_position == this->m_base)
361       Вызывает fail(regex_constants::error_badrepeat, 0, "The repeat operator \"?\" cannot start a regular expression.")
362       Возвращает false
364     Операция — ++m_position
365     Возвращает parse_repeat(0,1)
366   Ветка regex_constants::syntax_plus
367     Если (m_position == this->m_base)
369       Вызывает fail(regex_constants::error_badrepeat, 0, "The repeat operator \"+\" cannot start a regular expression.")
370       Возвращает false
372     Операция — ++m_position
373     Возвращает parse_repeat(1)
374   Ветка regex_constants::syntax_open_brace
375     Операция — ++m_position
376     Возвращает parse_repeat_range(false)
377   Ветка regex_constants::syntax_close_brace
378     Если ((this->flags() & regbase::no_perl_ex) == regbase::no_perl_ex)
380       Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, "Found a closing repetition operator } with no corresponding {.")
381       Возвращает false
383     Записывает в result значение parse_literal()
384     Выходит из ближайшего цикла или switch — break;
385   Ветка regex_constants::syntax_or
386     Возвращает parse_alt()
387   Ветка regex_constants::syntax_open_set
388     Возвращает parse_set()
389   Ветка regex_constants::syntax_newline
390     Если (this->flags() & regbase::newline_alt)
391       Возвращает parse_alt()
392     Иначе
393       Возвращает parse_literal()
394   Ветка regex_constants::syntax_hash
399     Если ((this->flags() & (regbase::no_perl_ex|regbase::mod_x)) == regbase::mod_x)
403       Цикл с условием — while((m_position != m_end) && !is_separator(*m_position++))
404       Возвращает true
406     Операция — BOOST_REGEX_FALLTHROUGH
407   Ветка default
408     Записывает в result значение parse_literal()
409     Выходит из ближайшего цикла или switch — break;
411 Возвращает result
```

<a id="sym-1742485"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 421 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_literal()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 421–433

```
425 Если ( ((this->flags() & (regbase::main_option_type|regbase::mod_x|regbase::no_perl_ex)) != regbase::mod_x) || !this->m_traits.isctype(*m_position, this->m_mask_space))
430   Вызывает this->append_literal(*m_position)
431 Операция — ++m_position
432 Возвращает true
```

<a id="sym-1742486"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_open_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 436 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_open_paren()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 436–542

```
441 Если (++m_position == m_end)
443   Вызывает fail(regex_constants::error_paren, m_position - m_base)
444   Возвращает false
449 Если ( ((this->flags() & (regbase::main_option_type | regbase::no_perl_ex)) == 0) || ((this->flags() & (regbase::main_option_type | regbase::emacs_ex)) == (regbase::basic_syntax_group|regbase::emacs_ex)) )
454   Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_question)
455     Возвращает parse_perl_extension()
456   Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_star)
457     Возвращает parse_perl_verb()
462 Объявляет — unsigned markid = 0;
463 Если (0 == (this->flags() & regbase::nosubs))
465   Записывает в markid значение ++m_mark_count
466   Если (this->flags() & regbase::save_subexpression_location)
467     Вызывает this->m_pdata->m_subs.push_back(std::pair<std::size_t, std::size_t>(std::distance(m_base, m_position) - 1, 0))
469 Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_startmark, sizeof(re_brace)));
470 Записывает в pb->index значение markid
471 Записывает в pb->icase значение this->flags() & regbase::icase
472 Объявляет — std::ptrdiff_t last_paren_start = this->getoffset(pb);
474 Объявляет — std::ptrdiff_t last_alt_point = m_alt_insert_point;
475 Вызывает this->m_pdata->m_data.align()
476 Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
480 Объявляет — regex_constants::syntax_option_type opts = this->flags();
481 Объявляет — bool old_case_change = m_has_case_change;
482 Записывает в m_has_case_change значение false
486 Объявляет — int mark_reset = m_mark_reset;
487 Записывает в m_mark_reset значение -1
492 Вызывает parse_all()
496 Если (0 == unwind_alts(last_paren_start))
497   Возвращает false
501 Если (m_has_case_change)
506   Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение opts & regbase::icase
510 Вызывает this->flags(opts)
511 Записывает в m_has_case_change значение old_case_change
515 Записывает в m_mark_reset значение mark_reset
519 Если (m_position == m_end)
521   Вызывает this->fail(regex_constants::error_paren, std::distance(m_base, m_end))
522   Возвращает false
524 Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
525   Возвращает false
526 Если (markid && (this->flags() & regbase::save_subexpression_location))
527   Записывает в this->m_pdata->m_subs.at(markid - 1).second значение std::distance(m_base, m_position)
528 Операция — ++m_position
532 Записывает в pb значение static_cast<re_brace*>(this->append_state(syntax_element_endmark, sizeof(re_brace)))
533 Записывает в pb->index значение markid
534 Записывает в pb->icase значение this->flags() & regbase::icase
535 Записывает в this->m_paren_start значение last_paren_start
539 Записывает в this->m_alt_insert_point значение last_alt_point
541 Возвращает true
```

<a id="sym-1742487"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 545 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic_escape()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 545–688

```
547 Если (++m_position == m_end)
549   Вызывает fail(regex_constants::error_paren, m_position - m_base)
550   Возвращает false
552 Объявляет — bool result = true;
553 Выбор ветви — switch(this->m_traits.escape_syntax_type(*m_position))
555   Ветка regex_constants::syntax_open_mark
556     Возвращает parse_open_paren()
557   Ветка regex_constants::syntax_close_mark
558     Возвращает false
559   Ветка regex_constants::syntax_plus
560     Если (this->flags() & regex_constants::bk_plus_qm)
562       Операция — ++m_position
563       Возвращает parse_repeat(1)
565     Иначе
566       Возвращает parse_literal()
567   Ветка regex_constants::syntax_question
568     Если (this->flags() & regex_constants::bk_plus_qm)
570       Операция — ++m_position
571       Возвращает parse_repeat(0, 1)
573     Иначе
574       Возвращает parse_literal()
575   Ветка regex_constants::syntax_open_brace
576     Если (this->flags() & regbase::no_intervals)
577       Возвращает parse_literal()
578     Операция — ++m_position
579     Возвращает parse_repeat_range(true)
580   Ветка regex_constants::syntax_close_brace
581     Если (this->flags() & regbase::no_intervals)
582       Возвращает parse_literal()
583     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, "Found a closing repetition operator } with no corresponding {.")
584     Возвращает false
585   Ветка regex_constants::syntax_or
586     Если (this->flags() & regbase::bk_vbar)
587       Возвращает parse_alt()
588     Иначе
589       Записывает в result значение parse_literal()
590     Выходит из ближайшего цикла или switch — break;
591   Ветка regex_constants::syntax_digit
592     Возвращает parse_backref()
593   Ветка regex_constants::escape_type_start_buffer
594     Если (this->flags() & regbase::emacs_ex)
596       Операция — ++m_position
597       Вызывает this->append_state(syntax_element_buffer_start)
599     Иначе
600       Записывает в result значение parse_literal()
601     Выходит из ближайшего цикла или switch — break;
602   Ветка regex_constants::escape_type_end_buffer
603     Если (this->flags() & regbase::emacs_ex)
605       Операция — ++m_position
606       Вызывает this->append_state(syntax_element_buffer_end)
608     Иначе
609       Записывает в result значение parse_literal()
610     Выходит из ближайшего цикла или switch — break;
611   Ветка regex_constants::escape_type_word_assert
612     Если (this->flags() & regbase::emacs_ex)
614       Операция — ++m_position
615       Вызывает this->append_state(syntax_element_word_boundary)
617     Иначе
618       Записывает в result значение parse_literal()
619     Выходит из ближайшего цикла или switch — break;
620   Ветка regex_constants::escape_type_not_word_assert
621     Если (this->flags() & regbase::emacs_ex)
623       Операция — ++m_position
624       Вызывает this->append_state(syntax_element_within_word)
626     Иначе
627       Записывает в result значение parse_literal()
628     Выходит из ближайшего цикла или switch — break;
629   Ветка regex_constants::escape_type_left_word
630     Если (this->flags() & regbase::emacs_ex)
632       Операция — ++m_position
633       Вызывает this->append_state(syntax_element_word_start)
635     Иначе
636       Записывает в result значение parse_literal()
637     Выходит из ближайшего цикла или switch — break;
638   Ветка regex_constants::escape_type_right_word
639     Если (this->flags() & regbase::emacs_ex)
641       Операция — ++m_position
642       Вызывает this->append_state(syntax_element_word_end)
644     Иначе
645       Записывает в result значение parse_literal()
646     Выходит из ближайшего цикла или switch — break;
647   Ветка default
648     Если (this->flags() & regbase::emacs_ex)
650       Объявляет — bool negate = true;
651       Выбор ветви — switch(*m_position)
653         Ветка 'w'
654           Записывает в negate значение false
655           Операция — BOOST_REGEX_FALLTHROUGH
656         Ветка 'W'
658           Объявляет — basic_char_set<charT, traits> char_set;
659           Если (negate)
660             Вызывает char_set.negate()
661           Вызывает char_set.add_class(this->m_word_mask)
662           Если (0 == this->append_set(char_set))
664             Вызывает fail(regex_constants::error_ctype, m_position - m_base)
665             Возвращает false
667           Операция — ++m_position
668           Возвращает true
670         Ветка 's'
671           Записывает в negate значение false
672           Операция — BOOST_REGEX_FALLTHROUGH
673         Ветка 'S'
674           Возвращает add_emacs_code(negate)
675         Ветка 'c'
676         Ветка 'C'
678           Вызывает fail(regex_constants::error_escape, m_position - m_base, "The \\c and \\C escape sequences are not supported by POSIX basic regular expressions: try the Perl syntax instead.")
679           Возвращает false
680         Ветка default
681           Выходит из ближайшего цикла или switch — break;
684     Записывает в result значение parse_literal()
685     Выходит из ближайшего цикла или switch — break;
687 Возвращает result
```

<a id="sym-1742488"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 691 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended_escape()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST с фрагментами · строки 691–941

```
693 Операция — ++m_position
694 Если (m_position == m_end)
696   Вызывает fail(regex_constants::error_escape, m_position - m_base, "Incomplete escape sequence found.")
697   Возвращает false
699 Объявляет — bool negate = false;
700 Выбор ветви — switch(this->m_traits.escape_syntax_type(*m_position))
702   Ветка regex_constants::escape_type_not_class
703     Записывает в negate значение true
704     Операция — BOOST_REGEX_FALLTHROUGH
705   Ветка regex_constants::escape_type_class
707     Операция — escape_type_class_jump: typedef typename traits::char_class_type m_type;
709     Объявляет — m_type m = this->m_traits.lookup_classname(m_position, m_position+1);
710     Если (m != 0)
712       Объявляет — basic_char_set<charT, traits> char_set;
713       Если (negate)
714         Вызывает char_set.negate()
715       Вызывает char_set.add_class(m)
716       Если (0 == this->append_set(char_set))
718         Вызывает fail(regex_constants::error_ctype, m_position - m_base)
719         Возвращает false
721       Операция — ++m_position
722       Возвращает true
727     Вызывает this->append_literal(unescape_character())
728     Выходит из ближайшего цикла или switch — break;
730   Ветка regex_constants::syntax_digit
731     Возвращает parse_backref()
732   Ветка regex_constants::escape_type_left_word
733     Операция — ++m_position
734     Вызывает this->append_state(syntax_element_word_start)
735     Выходит из ближайшего цикла или switch — break;
736   Ветка regex_constants::escape_type_right_word
737     Операция — ++m_position
738     Вызывает this->append_state(syntax_element_word_end)
739     Выходит из ближайшего цикла или switch — break;
740   Ветка regex_constants::escape_type_start_buffer
741     Операция — ++m_position
742     Вызывает this->append_state(syntax_element_buffer_start)
743     Выходит из ближайшего цикла или switch — break;
744   Ветка regex_constants::escape_type_end_buffer
745     Операция — ++m_position
746     Вызывает this->append_state(syntax_element_buffer_end)
747     Выходит из ближайшего цикла или switch — break;
748   Ветка regex_constants::escape_type_word_assert
749     Операция — ++m_position
750     Вызывает this->append_state(syntax_element_word_boundary)
751     Выходит из ближайшего цикла или switch — break;
752   Ветка regex_constants::escape_type_not_word_assert
753     Операция — ++m_position
754     Вызывает this->append_state(syntax_element_within_word)
755     Выходит из ближайшего цикла или switch — break;
756   Ветка regex_constants::escape_type_Z
757     Операция — ++m_position
758     Вызывает this->append_state(syntax_element_soft_buffer_end)
759     Выходит из ближайшего цикла или switch — break;
760   Ветка regex_constants::escape_type_Q
761     Возвращает parse_QE()
762   Ветка regex_constants::escape_type_C
763     Возвращает parse_match_any()
764   Ветка regex_constants::escape_type_X
765     Операция — ++m_position
766     Вызывает this->append_state(syntax_element_combining)
767     Выходит из ближайшего цикла или switch — break;
768   Ветка regex_constants::escape_type_G
769     Операция — ++m_position
770     Вызывает this->append_state(syntax_element_restart_continue)
771     Выходит из ближайшего цикла или switch — break;
772   Ветка regex_constants::escape_type_not_property
773     Записывает в negate значение true
774     Операция — BOOST_REGEX_FALLTHROUGH
775   Ветка regex_constants::escape_type_property
777     Операция — ++m_position
778     Объявляет — char_class_type m;
779     Если (m_position == m_end)
781       Вызывает fail(regex_constants::error_escape, m_position - m_base, "Incomplete property escape found.")
782       Возвращает false
785     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_open_brace)
787       Объявляет — const charT* base = m_position;
789       Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_brace))
790         Операция — ++m_position
791       Если (m_position == m_end)
793         Вызывает fail(regex_constants::error_escape, m_position - m_base, "Closing } missing from property escape sequence.")
794         Возвращает false
796       Записывает в m значение this->m_traits.lookup_classname(++base, m_position++)
798     Иначе
800       Записывает в m значение this->m_traits.lookup_classname(m_position, m_position+1)
801       Операция — ++m_position
803     Если (m != 0)
805       Объявляет — basic_char_set<charT, traits> char_set;
806       Если (negate)
807         Вызывает char_set.negate()
808       Вызывает char_set.add_class(m)
809       Если (0 == this->append_set(char_set))
811         Вызывает fail(regex_constants::error_ctype, m_position - m_base)
812         Возвращает false
814       Возвращает true
816     Вызывает fail(regex_constants::error_ctype, m_position - m_base, "Escape sequence was neither a valid property nor a valid character class name.")
817     Возвращает false
819   Ветка regex_constants::escape_type_reset_start_mark
820     Если (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex)))
822       Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_startmark, sizeof(re_brace)));
823       Записывает в pb->index значение -5
824       Записывает в pb->icase значение this->flags() & regbase::icase
825       Вызывает this->m_pdata->m_data.align()
826       Операция — ++m_position
827       Возвращает true
829     Переходит к метке — goto escape_type_class_jump;
830   Ветка regex_constants::escape_type_line_ending
831     Если (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex)))
833       Объявляет — const charT* e = get_escape_R_string<charT>();
834       Объявляет — const charT* old_position = m_position;
835       Объявляет — const charT* old_end = m_end;
836       Объявляет — const charT* old_base = m_base;
837       Записывает в m_position значение e
838       Записывает в m_base значение e
839       Записывает в m_end значение e + traits::length(e)
840       Объявляет — bool r = parse_all();
841       Записывает в m_position значение ++old_position
842       Записывает в m_end значение old_end
843       Записывает в m_base значение old_base
844       Возвращает r
846     Переходит к метке — goto escape_type_class_jump;
847   Ветка regex_constants::escape_type_extended_backref
848     Если (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex)))
850       Объявляет — bool have_brace = false;
851       Объявляет — bool negative = false;
852       Объявляет — static const char incomplete_message[] = "Incomplete \\g escape found.";
853       Если (++m_position == m_end)
855         Вызывает fail(regex_constants::error_escape, m_position - m_base, incomplete_message)
856         Возвращает false
859       Объявляет — regex_constants::syntax_type syn = this->m_traits.syntax_type(*m_position);
860       Объявляет — regex_constants::syntax_type syn_end = 0;
861       Если ((syn == regex_constants::syntax_open_brace) || (syn == regex_constants::escape_type_left_word) || (syn == regex_constants::escape_type_end_buffer))
865         Если (++m_position == m_end)
867           Вызывает fail(regex_constants::error_escape, m_position - m_base, incomplete_message)
868           Возвращает false
870         Записывает в have_brace значение true
871         Выбор ветви — switch(syn)
873           Ветка regex_constants::syntax_open_brace
874             Записывает в syn_end значение regex_constants::syntax_close_brace
875             Выходит из ближайшего цикла или switch — break;
876           Ветка regex_constants::escape_type_left_word
877             Записывает в syn_end значение regex_constants::escape_type_right_word
878             Выходит из ближайшего цикла или switch — break;
879           Ветка default
880             Записывает в syn_end значение regex_constants::escape_type_end_buffer
881             Выходит из ближайшего цикла или switch — break;
884       Записывает в negative значение (*m_position == static_cast<charT>('-'))
885       Если ((negative) && (++m_position == m_end))
887         Вызывает fail(regex_constants::error_escape, m_position - m_base, incomplete_message)
888         Возвращает false
890       Объявляет — const charT* pc = m_position;
891       Объявляет — std::intmax_t i = this->m_traits.toi(pc, m_end, 10);
892       Если ((i < 0) && syn_end)
895         Объявляет — const charT* base = m_position;
896         Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != syn_end))
898           Операция — ++m_position
900         Записывает в i значение hash_value_from_capture_name(base, m_position)
901         Записывает в pc значение m_position
903       Если (negative)
904         Записывает в i значение 1 + (static_cast<std::intmax_t>(m_mark_count) - i)
905       Если (((i < hash_value_mask) && (i > 0)) || ((i >= hash_value_mask) && (this->m_pdata->get_id((int)i) > 0)))
907         Записывает в m_position значение pc
908         Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_backref, sizeof(re_brace)));
909         Записывает в pb->index значение (int)i
910         Записывает в pb->icase значение this->flags() & regbase::icase
911         Если ((i > m_max_backref) && (i < hash_value_mask))
912           Записывает в m_max_backref значение i
914       Иначе
916         Вызывает fail(regex_constants::error_backref, m_position - m_base)
917         Возвращает false
919       Записывает в m_position значение pc
920       Если (have_brace)
922         Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != syn_end))
924           Вызывает fail(regex_constants::error_escape, m_position - m_base, incomplete_message)
925           Возвращает false
927         Операция — ++m_position
929       Возвращает true
931     Переходит к метке — goto escape_type_class_jump;
932   Ветка regex_constants::escape_type_control_v
933     Если (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex)))
934       Переходит к метке — goto escape_type_class_jump;
935     Операция — BOOST_REGEX_FALLTHROUGH
936   Ветка default
937     Вызывает this->append_literal(unescape_character())
938     Выходит из ближайшего цикла или switch — break;
940 Возвращает true
```

<a id="sym-1742489"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_match_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 944 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_match_any()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 944–957

```
949 Операция — ++m_position
950 Записывает в static_cast<re_dot*>( this->append_state(syntax_element_wild, sizeof(re_dot)) )->mask значение static_cast<unsigned char>(this->flags() & regbase::no_mod_s ? BOOST_REGEX_DETAIL_NS::force_not_newline : this->flags() & regbase::mod_s ? BOOST_REGEX_DETAIL_NS::force_newline : BOOST_REGEX_DETAIL_NS::dont_care)
956 Возвращает true
```

<a id="sym-1742490"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 960 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat(std::size_t low,std::size_t high)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 960–1127

```
962 Объявляет — bool greedy = true;
963 Объявляет — bool possessive = false;
964 Объявляет — std::size_t insert_point;
968 Если ((m_position != m_end) && ( (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))) || ((regbase::basic_syntax_group|regbase::emacs_ex) == (this->flags() & (regbase::main_option_type | regbase::emacs_ex))) ) )
976   Если ((this->flags() & (regbase::main_option_type | regbase::mod_x | regbase::no_perl_ex)) == regbase::mod_x)
979     Цикл с условием — while ((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
980       Операция — ++m_position
982   Если ((m_position != m_end) && (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_question))
984     Записывает в greedy значение false
985     Операция — ++m_position
988   Если ((m_position != m_end) && (0 == (this->flags() & regbase::main_option_type)) && (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_plus))
992     Записывает в possessive значение true
993     Операция — ++m_position
996 Если (0 == this->m_last_state)
998   Вызывает fail(regex_constants::error_badrepeat, std::distance(m_base, m_position), "Nothing to repeat.")
999   Возвращает false
1001 Если (this->m_last_state->type == syntax_element_endmark)
1004   Записывает в insert_point значение this->m_paren_start
1006 Иначе
1006   Если ((this->m_last_state->type == syntax_element_literal) && (static_cast<re_literal*>(this->m_last_state)->length > 1))
1009     Объявляет — re_literal* lit = static_cast<re_literal*>(this->m_last_state);
1010     Объявляет — charT c = (static_cast<charT*>(static_cast<void*>(lit+1)))[lit->length - 1];
1011     Обновляет lit->length операцией -= с 1
1013     Записывает в lit значение static_cast<re_literal*>(this->append_state(syntax_element_literal, sizeof(re_literal) + sizeof(charT)))
1014     Записывает в lit->length значение 1
1015     Записывает в (static_cast<charT*>(static_cast<void*>(lit+1)))[0] значение c
1016     Записывает в insert_point значение this->getoffset(this->m_last_state)
1018   Иначе
1021     Выбор ветви — switch(this->m_last_state->type)
1023       Ветка syntax_element_start_line
1024       Ветка syntax_element_end_line
1025       Ветка syntax_element_word_boundary
1026       Ветка syntax_element_within_word
1027       Ветка syntax_element_word_start
1028       Ветка syntax_element_word_end
1029       Ветка syntax_element_buffer_start
1030       Ветка syntax_element_buffer_end
1031       Ветка syntax_element_alt
1032       Ветка syntax_element_soft_buffer_end
1033       Ветка syntax_element_restart_continue
1034       Ветка syntax_element_jump
1035       Ветка syntax_element_startmark
1036       Ветка syntax_element_backstep
1037       Ветка syntax_element_toggle_case
1039         Вызывает fail(regex_constants::error_badrepeat, m_position - m_base)
1040         Возвращает false
1041       Ветка default
1043         Выходит из ближайшего цикла или switch — break;
1045     Записывает в insert_point значение this->getoffset(this->m_last_state)
1050 Объявляет — re_repeat* rep = static_cast<re_repeat*>(this->insert_state(insert_point, syntax_element_rep, re_repeater_size));
1051 Записывает в rep->min значение low
1052 Записывает в rep->max значение high
1053 Записывает в rep->greedy значение greedy
1054 Записывает в rep->leading значение false
1056 Объявляет — std::ptrdiff_t rep_off = this->getoffset(rep);
1058 Объявляет — re_jump* jmp = static_cast<re_jump*>(this->append_state(syntax_element_jump, sizeof(re_jump)));
1059 Записывает в jmp->alt.i значение rep_off - this->getoffset(jmp)
1060 Вызывает this->m_pdata->m_data.align()
1062 Записывает в rep значение static_cast<re_repeat*>(this->getaddress(rep_off))
1063 Записывает в rep->alt.i значение this->m_pdata->m_data.size() - rep_off
1068 Если (possessive)
1070   Если (m_position != m_end)
1076     Объявляет — bool contin = false;
1077     Тело цикла — do
1079       Если ((this->flags() & (regbase::main_option_type | regbase::mod_x | regbase::no_perl_ex)) == regbase::mod_x)
1082         Цикл с условием — while ((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1083           Операция — ++m_position
1085       Если (m_position != m_end)
1087         Выбор ветви — switch (this->m_traits.syntax_type(*m_position))
1089           Ветка regex_constants::syntax_star
1090           Ветка regex_constants::syntax_plus
1091           Ветка regex_constants::syntax_question
1092           Ветка regex_constants::syntax_open_brace
1093             Вызывает fail(regex_constants::error_badrepeat, m_position - m_base)
1094             Возвращает false
1095           Ветка regex_constants::syntax_open_mark
1097             Если ((m_position + 2 < m_end) && this->m_traits.syntax_type(*(m_position + 1)) == regex_constants::syntax_question && this->m_traits.syntax_type(*(m_position + 2)) == regex_constants::syntax_hash)
1100               Цикл с условием — while ((m_position != m_end) && (this->m_traits.syntax_type(*m_position++) != regex_constants::syntax_close_mark))
1103               Записывает в contin значение true
1105             Иначе
1106               Записывает в contin значение false
1107             Выходит из ближайшего цикла или switch — break;
1108           Ветка default
1109             Записывает в contin значение false
1112       Иначе
1113         Записывает в contin значение false
1077     Условие продолжения — (contin)
1116   Объявляет — re_brace* pb = static_cast<re_brace*>(this->insert_state(insert_point, syntax_element_startmark, sizeof(re_brace)));
1117   Записывает в pb->index значение -3
1118   Записывает в pb->icase значение this->flags() & regbase::icase
1119   Записывает в jmp значение static_cast<re_jump*>(this->insert_state(insert_point + sizeof(re_brace), syntax_element_jump, sizeof(re_jump)))
1120   Вызывает this->m_pdata->m_data.align()
1121   Записывает в jmp->alt.i значение this->m_pdata->m_data.size() - this->getoffset(jmp)
1122   Записывает в pb значение static_cast<re_brace*>(this->append_state(syntax_element_endmark, sizeof(re_brace)))
1123   Записывает в pb->index значение -3
1124   Записывает в pb->icase значение this->flags() & regbase::icase
1126 Возвращает true
```

<a id="sym-1742491"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1130 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat_range(bool isbasic)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 1130–1267

```
1132 Объявляет — static const char incomplete_message[] = "Missing } in quantified repetition.";
1136 Объявляет — std::size_t min, max;
1137 Объявляет — std::intmax_t v;
1139 Цикл с условием — while((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1140   Операция — ++m_position
1141 Если (this->m_position == this->m_end)
1143   Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1145     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1146     Возвращает false
1149   Операция — --m_position
1150   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1150     Операция — --m_position
1151   Возвращает parse_literal()
1154 Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
1156 Если ((v < 0) || (v > umax()))
1158   Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1160     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1161     Возвращает false
1164   Операция — --m_position
1165   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1165     Операция — --m_position
1166   Возвращает parse_literal()
1168 Цикл с условием — while((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1169   Операция — ++m_position
1170 Если (this->m_position == this->m_end)
1172   Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1174     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1175     Возвращает false
1178   Операция — --m_position
1179   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1179     Операция — --m_position
1180   Возвращает parse_literal()
1182 Записывает в min значение static_cast<std::size_t>(v)
1184 Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_comma)
1187   Операция — ++m_position
1189   Цикл с условием — while((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1190     Операция — ++m_position
1191   Если (this->m_position == this->m_end)
1193     Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1195       Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1196       Возвращает false
1199     Операция — --m_position
1200     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1200       Операция — --m_position
1201     Возвращает parse_literal()
1204   Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
1205   Записывает в max значение ((v >= 0) && (v < umax())) ? (std::size_t)v : (std::numeric_limits<std::size_t>::max)()
1207 Иначе
1210   Записывает в max значение min
1213 Цикл с условием — while((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1214   Операция — ++m_position
1216 Если (this->m_position == this->m_end)
1218   Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1220     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1221     Возвращает false
1224   Операция — --m_position
1225   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1225     Операция — --m_position
1226   Возвращает parse_literal()
1228 Если (isbasic)
1230   Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_escape)
1232     Операция — ++m_position
1233     Если (this->m_position == this->m_end)
1235       Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1236       Возвращает false
1239   Иначе
1241     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1242     Возвращает false
1245 Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_brace)
1246   Операция — ++m_position
1247 Иначе
1250   Операция — --m_position
1251   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1251     Операция — --m_position
1252   Возвращает parse_literal()
1257 Если (min > max)
1260   Обновляет m_position операцией -= с 2
1261   Цикл с условием — while(this->m_traits.isctype(*m_position, this->m_word_mask))
1261     Операция — --m_position
1262   Операция — ++m_position
1263   Вызывает fail(regex_constants::error_badbrace, m_position - m_base)
1264   Возвращает false
1266 Возвращает parse_repeat(min, max)
```

<a id="sym-1742492"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1270 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_alt()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 1270–1333

```
1276 Если ( ((this->m_last_state == 0) || (this->m_last_state->type == syntax_element_startmark)) && !( ((this->flags() & regbase::main_option_type) == regbase::perl_syntax_group) && ((this->flags() & regbase::no_empty_expressions) == 0) ) )
1286   Вызывает fail(regex_constants::error_empty, this->m_position - this->m_base, "A regular expression cannot start with the alternation operator |.")
1287   Возвращает false
1292 Если (m_max_mark < m_mark_count)
1293   Записывает в m_max_mark значение m_mark_count
1294 Если (m_mark_reset >= 0)
1295   Записывает в m_mark_count значение m_mark_reset
1297 Операция — ++m_position
1301 Объявляет — re_syntax_base* pj = this->append_state(BOOST_REGEX_DETAIL_NS::syntax_element_jump, sizeof(re_jump));
1302 Объявляет — std::ptrdiff_t jump_offset = this->getoffset(pj);
1306 Объявляет — re_alt* palt = static_cast<re_alt*>(this->insert_state(this->m_alt_insert_point, syntax_element_alt, re_alt_size));
1307 Обновляет jump_offset операцией += с re_alt_size
1308 Вызывает this->m_pdata->m_data.align()
1309 Записывает в palt->alt.i значение this->m_pdata->m_data.size() - this->getoffset(palt)
1314 Записывает в this->m_alt_insert_point значение this->m_pdata->m_data.size()
1319 Если (m_has_case_change)
1321   Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение this->m_icase
1331 Вызывает m_alt_jumps.push_back(jump_offset)
1332 Возвращает true
```

<a id="sym-1742493"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1336 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 1336–1425

```
1338 Объявляет — static const char incomplete_message[] = "Character set declaration starting with [ terminated prematurely - either no ] was found or the set had no content.";
1339 Операция — ++m_position
1340 Если (m_position == m_end)
1342   Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1343   Возвращает false
1345 Объявляет — basic_char_set<charT, traits> char_set;
1347 Объявляет — const charT* base = m_position;
1348 Объявляет — const charT* item_base = m_position;
1350 Цикл с условием — while(m_position != m_end)
1352   Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
1354     Ветка regex_constants::syntax_caret
1355       Если (m_position == base)
1357         Вызывает char_set.negate()
1358         Операция — ++m_position
1359         Записывает в item_base значение m_position
1361       Иначе
1362         Вызывает parse_set_literal(char_set)
1363       Выходит из ближайшего цикла или switch — break;
1364     Ветка regex_constants::syntax_close_set
1365       Если (m_position == item_base)
1367         Вызывает parse_set_literal(char_set)
1368         Выходит из ближайшего цикла или switch — break;
1370       Иначе
1372         Операция — ++m_position
1373         Если (0 == this->append_set(char_set))
1375           Вызывает fail(regex_constants::error_ctype, m_position - m_base)
1376           Возвращает false
1379       Возвращает true
1380     Ветка regex_constants::syntax_open_set
1381       Если (parse_inner_set(char_set))
1382         Выходит из ближайшего цикла или switch — break;
1383       Возвращает true
1384     Ветка regex_constants::syntax_escape
1390       Операция — ++m_position
1391       Если (this->m_traits.escape_syntax_type(*m_position) == regex_constants::escape_type_class)
1394         Объявляет — char_class_type m = this->m_traits.lookup_classname(m_position, m_position+1);
1395         Если (m != 0)
1397           Вызывает char_set.add_class(m)
1398           Операция — ++m_position
1399           Выходит из ближайшего цикла или switch — break;
1402       Иначе
1402         Если (this->m_traits.escape_syntax_type(*m_position) == regex_constants::escape_type_not_class)
1406           Объявляет — char_class_type m = this->m_traits.lookup_classname(m_position, m_position+1);
1407           Если (m != 0)
1409             Вызывает char_set.add_negated_class(m)
1410             Операция — ++m_position
1411             Выходит из ближайшего цикла или switch — break;
1415       Операция — --m_position
1416       Вызывает parse_set_literal(char_set)
1417       Выходит из ближайшего цикла или switch — break;
1419     Ветка default
1420       Вызывает parse_set_literal(char_set)
1421       Выходит из ближайшего цикла или switch — break;
1424 Возвращает m_position != m_end
```

<a id="sym-1742494"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_inner_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1428 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_inner_set(basic_char_set<charT,traits> & char_set)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 1428–1587

```
1430 Объявляет — static const char incomplete_message[] = "Character class declaration starting with [ terminated prematurely - either no ] was found or the set had no content.";
1436 Если (m_end == ++m_position)
1438   Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1439   Возвращает false
1441 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
1443   Ветка regex_constants::syntax_dot
1447     Операция — --m_position
1448     Вызывает parse_set_literal(char_set)
1449     Возвращает true
1450   Ветка regex_constants::syntax_colon
1453     Если ((this->flags() & (regbase::main_option_type | regbase::no_char_classes)) == (regbase::basic_syntax_group | regbase::no_char_classes))
1456       Операция — --m_position
1457       Вызывает parse_set_literal(char_set)
1458       Возвращает true
1461     Если (m_end == ++m_position)
1463       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1464       Возвращает false
1466     Объявляет — const charT* name_first = m_position;
1468     Если (m_end == ++m_position)
1470       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1471       Возвращает false
1473     Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_colon))
1475       Операция — ++m_position
1476     Объявляет — const charT* name_last = m_position;
1477     Если (m_end == m_position)
1479       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1480       Возвращает false
1482     Если ((m_end == ++m_position) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set))
1485       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1486       Возвращает false
1491     Объявляет — bool negated = false;
1492     Если (this->m_traits.syntax_type(*name_first) == regex_constants::syntax_caret)
1494       Операция — ++name_first
1495       Записывает в negated значение true
1497     Операция — typedef typename traits::char_class_type m_type;
1498     Объявляет — m_type m = this->m_traits.lookup_classname(name_first, name_last);
1499     Если (m == 0)
1501       Если (char_set.empty() && (name_last - name_first == 1))
1504         Операция — ++m_position
1505         Если ( (m_position != m_end) && (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_set))
1509           Если (this->m_traits.escape_syntax_type(*name_first) == regex_constants::escape_type_left_word)
1512             Операция — ++m_position
1513             Вызывает this->append_state(syntax_element_word_start)
1514             Возвращает false
1516           Если (this->m_traits.escape_syntax_type(*name_first) == regex_constants::escape_type_right_word)
1519             Операция — ++m_position
1520             Вызывает this->append_state(syntax_element_word_end)
1521             Возвращает false
1525       Вызывает fail(regex_constants::error_ctype, name_first - m_base)
1526       Возвращает false
1528     Если (!negated)
1529       Вызывает char_set.add_class(m)
1530     Иначе
1531       Вызывает char_set.add_negated_class(m)
1532     Операция — ++m_position
1533     Выходит из ближайшего цикла или switch — break;
1535   Ветка regex_constants::syntax_equal
1538     Если (m_end == ++m_position)
1540       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1541       Возвращает false
1543     Объявляет — const charT* name_first = m_position;
1545     Если (m_end == ++m_position)
1547       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1548       Возвращает false
1550     Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_equal))
1552       Операция — ++m_position
1553     Объявляет — const charT* name_last = m_position;
1554     Если (m_end == m_position)
1556       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1557       Возвращает false
1559     Если ((m_end == ++m_position) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set))
1562       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1563       Возвращает false
1565     Объявляет — string_type m = this->m_traits.lookup_collatename(name_first, name_last);
1566     Если (m.empty() || (m.size() > 2))
1568       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1569       Возвращает false
1571     Объявляет — digraph<charT> d;
1572     Записывает в d.first значение m[0]
1573     Если (m.size() > 1)
1574       Записывает в d.second значение m[1]
1575     Иначе
1576       Записывает в d.second значение 0
1577     Вызывает char_set.add_equivalent(d)
1578     Операция — ++m_position
1579     Выходит из ближайшего цикла или switch — break;
1581   Ветка default
1582     Операция — --m_position
1583     Вызывает parse_set_literal(char_set)
1584     Выходит из ближайшего цикла или switch — break;
1586 Возвращает true
```

<a id="sym-1742495"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1590 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set_literal(basic_char_set<charT,traits> & char_set)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 1590–1631

```
1592 Объявляет — digraph<charT> start_range(get_next_set_literal(char_set));
1593 Если (m_end == m_position)
1595   Вызывает fail(regex_constants::error_brack, m_position - m_base)
1596   Завершает вызов без значения
1598 Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_dash)
1601   Если (m_end == ++m_position)
1603     Вызывает fail(regex_constants::error_brack, m_position - m_base)
1604     Завершает вызов без значения
1606   Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set)
1608     Объявляет — digraph<charT> end_range = get_next_set_literal(char_set);
1609     Вызывает char_set.add_range(start_range, end_range)
1610     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_dash)
1612       Если (m_end == ++m_position)
1614         Вызывает fail(regex_constants::error_brack, m_position - m_base)
1615         Завершает вызов без значения
1617       Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_set)
1620         Операция — --m_position
1621         Завершает вызов без значения
1623       Вызывает fail(regex_constants::error_range, m_position - m_base)
1624       Завершает вызов без значения
1626     Завершает вызов без значения
1628   Операция — --m_position
1630 Вызывает char_set.add_single(start_range)
```

<a id="sym-1742496"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::get_next_set_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1634 · function

```
digraph<charT> boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::get_next_set_literal(basic_char_set<charT,traits> & char_set)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 1634–1721

```
1636 Объявляет — digraph<charT> result;
1637 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
1639   Ветка regex_constants::syntax_dash
1640     Если (!char_set.empty())
1643       Если ((++m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set))
1645         Вызывает fail(regex_constants::error_range, m_position - m_base)
1646         Возвращает result
1648       Операция — --m_position
1650     Записывает в result.first значение *m_position++
1651     Возвращает result
1652   Ветка regex_constants::syntax_escape
1654     Если (this->flags() & regex_constants::no_escape_in_lists)
1656       Записывает в result значение *m_position++
1657       Выходит из ближайшего цикла или switch — break;
1659     Операция — ++m_position
1660     Записывает в result значение unescape_character()
1661     Выходит из ближайшего цикла или switch — break;
1662   Ветка regex_constants::syntax_open_set
1664     Если (m_end == ++m_position)
1666       Вызывает fail(regex_constants::error_collate, m_position - m_base)
1667       Возвращает result
1669     Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_dot)
1671       Операция — --m_position
1672       Записывает в result.first значение *m_position
1673       Операция — ++m_position
1674       Возвращает result
1676     Если (m_end == ++m_position)
1678       Вызывает fail(regex_constants::error_collate, m_position - m_base)
1679       Возвращает result
1681     Объявляет — const charT* name_first = m_position;
1683     Если (m_end == ++m_position)
1685       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1686       Возвращает result
1688     Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_dot))
1690       Операция — ++m_position
1691     Объявляет — const charT* name_last = m_position;
1692     Если (m_end == m_position)
1694       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1695       Возвращает result
1697     Если ((m_end == ++m_position) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set))
1700       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1701       Возвращает result
1703     Операция — ++m_position
1704     Объявляет — string_type s = this->m_traits.lookup_collatename(name_first, name_last);
1705     Если (s.empty() || (s.size() > 2))
1707       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1708       Возвращает result
1710     Записывает в result.first значение s[0]
1711     Если (s.size() > 1)
1712       Записывает в result.second значение s[1]
1713     Иначе
1714       Записывает в result.second значение 0
1715     Возвращает result
1717   Ветка default
1718     Записывает в result значение *m_position++
1720 Возвращает result
```

<a id="sym-1742497"></a>

## boost::BOOST_REGEX_DETAIL_NS::valid_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1727 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::valid_value(charT,std::intmax_t v,const std::integral_constant<bool,true> &)
```

AST · строки 1727–1730

```
1729 Возвращает (v >> (sizeof(charT) * CHAR_BIT)) == 0
```

<a id="sym-1742498"></a>

## boost::BOOST_REGEX_DETAIL_NS::valid_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1732 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::valid_value(charT,std::intmax_t,const std::integral_constant<bool,false> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1732–1735

```
1734 Возвращает true
```

<a id="sym-1742499"></a>

## boost::BOOST_REGEX_DETAIL_NS::valid_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1737 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::valid_value(charT c,std::intmax_t v)
```

AST · строки 1737–1740

```
1739 Возвращает valid_value(c, v, std::integral_constant<bool, (sizeof(charT) < sizeof(std::intmax_t))>())
```

<a id="sym-1742500"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unescape_character

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1743 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unescape_character()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 1743–1929

```
1745 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
1746   Операция — #pragma warning(push)
1747   Операция — #pragma warning(disable:4127)
1749 Объявляет — charT result(0);
1750 Если (m_position == m_end)
1752   Вызывает fail(regex_constants::error_escape, m_position - m_base, "Escape sequence terminated prematurely.")
1753   Возвращает false
1755 Выбор ветви — switch(this->m_traits.escape_syntax_type(*m_position))
1757   Ветка regex_constants::escape_type_control_a
1758     Записывает в result значение charT('\a')
1759     Выходит из ближайшего цикла или switch — break;
1760   Ветка regex_constants::escape_type_e
1761     Записывает в result значение charT(27)
1762     Выходит из ближайшего цикла или switch — break;
1763   Ветка regex_constants::escape_type_control_f
1764     Записывает в result значение charT('\f')
1765     Выходит из ближайшего цикла или switch — break;
1766   Ветка regex_constants::escape_type_control_n
1767     Записывает в result значение charT('\n')
1768     Выходит из ближайшего цикла или switch — break;
1769   Ветка regex_constants::escape_type_control_r
1770     Записывает в result значение charT('\r')
1771     Выходит из ближайшего цикла или switch — break;
1772   Ветка regex_constants::escape_type_control_t
1773     Записывает в result значение charT('\t')
1774     Выходит из ближайшего цикла или switch — break;
1775   Ветка regex_constants::escape_type_control_v
1776     Записывает в result значение charT('\v')
1777     Выходит из ближайшего цикла или switch — break;
1778   Ветка regex_constants::escape_type_word_assert
1779     Записывает в result значение charT('\b')
1780     Выходит из ближайшего цикла или switch — break;
1781   Ветка regex_constants::escape_type_ascii_control
1782     Операция — ++m_position
1783     Если (m_position == m_end)
1786       Операция — --m_position
1787       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1787         Операция — --m_position
1788       Вызывает fail(regex_constants::error_escape, m_position - m_base, "ASCII escape sequence terminated prematurely.")
1789       Возвращает result
1791     Записывает в result значение static_cast<charT>(*m_position % 32)
1792     Выходит из ближайшего цикла или switch — break;
1793   Ветка regex_constants::escape_type_hex
1794     Операция — ++m_position
1795     Если (m_position == m_end)
1798       Операция — --m_position
1799       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1799         Операция — --m_position
1800       Вызывает fail(regex_constants::error_escape, m_position - m_base, "Hexadecimal escape sequence terminated prematurely.")
1801       Возвращает result
1804     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_open_brace)
1806       Операция — ++m_position
1807       Если (m_position == m_end)
1810         Операция — --m_position
1811         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1811           Операция — --m_position
1812         Вызывает fail(regex_constants::error_escape, m_position - m_base, "Missing } in hexadecimal escape sequence.")
1813         Возвращает result
1815       Объявляет — std::intmax_t i = this->m_traits.toi(m_position, m_end, 16);
1816       Если ((m_position == m_end) || (i < 0) || ((std::numeric_limits<charT>::is_specialized) && (i > (std::intmax_t)(std::numeric_limits<charT>::max)())) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_brace))
1822         Операция — --m_position
1823         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1823           Операция — --m_position
1824         Вызывает fail(regex_constants::error_badbrace, m_position - m_base, "Hexadecimal escape sequence was invalid.")
1825         Возвращает result
1827       Операция — ++m_position
1828       Записывает в result значение charT(i)
1830     Иначе
1832       Объявляет — std::ptrdiff_t len = (std::min)(static_cast<std::ptrdiff_t>(2), static_cast<std::ptrdiff_t>(m_end - m_position));
1833       Объявляет — std::intmax_t i = this->m_traits.toi(m_position, m_position + len, 16);
1834       Если ((i < 0) || !valid_value(charT(0), i))
1838         Операция — --m_position
1839         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1839           Операция — --m_position
1840         Вызывает fail(regex_constants::error_escape, m_position - m_base, "Escape sequence did not encode a valid character.")
1841         Возвращает result
1843       Записывает в result значение charT(i)
1845     Возвращает result
1846   Ветка regex_constants::syntax_digit
1850     Объявляет — std::ptrdiff_t len = (std::min)(std::distance(m_position, m_end), static_cast<std::ptrdiff_t>(4));
1851     Объявляет — const charT* bp = m_position;
1852     Объявляет — std::intmax_t val = this->m_traits.toi(bp, bp + 1, 8);
1853     Если (val != 0)
1856       Операция — --m_position
1857       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1857         Операция — --m_position
1859       Вызывает fail(regex_constants::error_escape, m_position - m_base, "Invalid octal escape sequence.")
1860       Возвращает result
1862     Записывает в val значение this->m_traits.toi(m_position, m_position + len, 8)
1863     Если ((val < 0) || (val > (std::intmax_t)(std::numeric_limits<charT>::max)()))
1866       Операция — --m_position
1867       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1867         Операция — --m_position
1868       Вызывает fail(regex_constants::error_escape, m_position - m_base, "Octal escape sequence is invalid.")
1869       Возвращает result
1871     Возвращает static_cast<charT>(val)
1873   Ветка regex_constants::escape_type_named_char
1875     Операция — ++m_position
1876     Если (m_position == m_end)
1879       Операция — --m_position
1880       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1880         Операция — --m_position
1881       Вызывает fail(regex_constants::error_escape, m_position - m_base)
1882       Возвращает false
1885     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_open_brace)
1887       Объявляет — const charT* base = m_position;
1889       Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_brace))
1890         Операция — ++m_position
1891       Если (m_position == m_end)
1894         Операция — --m_position
1895         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1895           Операция — --m_position
1896         Вызывает fail(regex_constants::error_escape, m_position - m_base)
1897         Возвращает false
1899       Объявляет — string_type s = this->m_traits.lookup_collatename(++base, m_position++);
1900       Если (s.empty())
1903         Операция — --m_position
1904         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1904           Операция — --m_position
1905         Вызывает fail(regex_constants::error_collate, m_position - m_base)
1906         Возвращает false
1908       Если (s.size() == 1)
1910         Возвращает s[0]
1915     Операция — --m_position
1916     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1916       Операция — --m_position
1917     Вызывает fail(regex_constants::error_escape, m_position - m_base)
1918     Возвращает false
1920   Ветка default
1921     Записывает в result значение *m_position
1922     Выходит из ближайшего цикла или switch — break;
1924 Операция — ++m_position
1925 Возвращает result
1926 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
1927   Операция — #pragma warning(pop)
```

<a id="sym-1742501"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1932 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_backref()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 1932–1961

```
1934 Вызывает BOOST_REGEX_ASSERT(m_position != m_end)
1935 Объявляет — const charT* pc = m_position;
1936 Объявляет — std::intmax_t i = this->m_traits.toi(pc, pc + 1, 10);
1937 Если ((i == 0) || (((this->flags() & regbase::main_option_type) == regbase::perl_syntax_group) && (this->flags() & regbase::no_bk_refs)))
1940   Объявляет — charT c = unescape_character();
1941   Вызывает this->append_literal(c)
1943 Иначе
1943   Если ((i > 0))
1945     Записывает в m_position значение pc
1946     Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_backref, sizeof(re_brace)));
1947     Записывает в pb->index значение (int)i
1948     Записывает в pb->icase значение this->flags() & regbase::icase
1949     Если (i > m_max_backref)
1950       Записывает в m_max_backref значение i
1952   Иначе
1955     Операция — --m_position
1956     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1956       Операция — --m_position
1957     Вызывает fail(regex_constants::error_backref, m_position - m_base)
1958     Возвращает false
1960 Возвращает true
```

<a id="sym-1742502"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_QE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 1964 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_QE()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 1964–2013

```
1966 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
1967   Операция — #pragma warning(push)
1968   Операция — #pragma warning(disable:4127)
1973 Операция — ++m_position
1974 Объявляет — const charT* start = m_position;
1975 Объявляет — const charT* end;
1976 Тело цикла — do
1978   Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape))
1980     Операция — ++m_position
1981   Если (m_position == m_end)
1984     Записывает в end значение m_position
1985     Выходит из ближайшего цикла или switch — break;
1987   Если (++m_position == m_end)
1989     Вызывает fail(regex_constants::error_escape, m_position - m_base, "Unterminated \\Q...\\E sequence.")
1990     Возвращает false
1993   Если (this->m_traits.escape_syntax_type(*m_position) == regex_constants::escape_type_E)
1995     Операция — ++m_position
1996     Записывает в end значение m_position - 2
1997     Выходит из ближайшего цикла или switch — break;
1976 Условие продолжения — (true)
2004 Цикл с условием — while(start != end)
2006   Вызывает this->append_literal(*start)
2007   Операция — ++start
2009 Возвращает true
2010 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
2011   Операция — #pragma warning(pop)
```

<a id="sym-1742503"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 2016 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_extension()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 2016–2708

```
2018 Если (++m_position == m_end)
2021   Операция — --m_position
2022   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2022     Операция — --m_position
2023   Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2024   Возвращает false
2031 Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_hash)
2033   Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position++) != regex_constants::syntax_close_mark))
2036   Возвращает true
2041 Объявляет — int markid = 0;
2042 Объявляет — std::ptrdiff_t jump_offset = 0;
2043 Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_startmark, sizeof(re_brace)));
2044 Записывает в pb->icase значение this->flags() & regbase::icase
2045 Объявляет — std::ptrdiff_t last_paren_start = this->getoffset(pb);
2047 Объявляет — std::ptrdiff_t last_alt_point = m_alt_insert_point;
2048 Вызывает this->m_pdata->m_data.align()
2049 Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2050 Объявляет — std::ptrdiff_t expected_alt_point = m_alt_insert_point;
2051 Объявляет — bool restore_flags = true;
2052 Объявляет — regex_constants::syntax_option_type old_flags = this->flags();
2053 Объявляет — bool old_case_change = m_has_case_change;
2054 Записывает в m_has_case_change значение false
2055 Объявляет — charT name_delim;
2056 Объявляет — int mark_reset = m_mark_reset;
2057 Объявляет — int max_mark = m_max_mark;
2058 Записывает в m_mark_reset значение -1
2059 Записывает в m_max_mark значение m_mark_count
2060 Объявляет — std::intmax_t v;
2064 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
2066   Ветка regex_constants::syntax_or
2067     Записывает в m_mark_reset значение m_mark_count
2068     Операция — BOOST_REGEX_FALLTHROUGH
2069   Ветка regex_constants::syntax_colon
2073     Записывает в pb->index значение markid = 0
2074     Операция — ++m_position
2075     Выходит из ближайшего цикла или switch — break;
2076   Ветка regex_constants::syntax_digit
2081     Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
2082     Если ((v < 0) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2085       Операция — --m_position
2086       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2086         Операция — --m_position
2087       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "The recursive sub-expression refers to an invalid marking group, or is unterminated.")
2088       Возвращает false
2090     Операция — insert_recursion: pb->index = markid = 0;
2092     Объявляет — re_recurse* pr = static_cast<re_recurse*>(this->append_state(syntax_element_recurse, sizeof(re_recurse)));
2093     Записывает в pr->alt.i значение (std::ptrdiff_t)v
2094     Записывает в pr->state_id значение 0
2095     Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение this->flags() & regbase::icase
2098     Выходит из ближайшего цикла или switch — break;
2100   Ветка regex_constants::syntax_plus
2104     Операция — ++m_position
2105     Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
2106     Если ((v <= 0) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2109       Операция — --m_position
2110       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2110         Операция — --m_position
2111       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "An invalid or unterminated recursive sub-expression.")
2112       Возвращает false
2114     Если ((std::numeric_limits<std::intmax_t>::max)() - m_mark_count < v)
2116       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "An invalid or unterminated recursive sub-expression.")
2117       Возвращает false
2119     Обновляет v операцией += с m_mark_count
2120     Переходит к метке — goto insert_recursion;
2121   Ветка regex_constants::syntax_dash
2125     Операция — ++m_position
2126     Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
2127     Если (v <= 0)
2129       Операция — --m_position
2131       Переходит к метке — goto option_group_jump;
2133     Записывает в v значение static_cast<std::intmax_t>(m_mark_count) + 1 - v
2134     Если (v <= 0)
2137       Операция — --m_position
2138       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2138         Операция — --m_position
2139       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "An invalid or unterminated recursive sub-expression.")
2140       Возвращает false
2142     Переходит к метке — goto insert_recursion;
2143   Ветка regex_constants::syntax_equal
2144     Записывает в pb->index значение markid = -1
2145     Операция — ++m_position
2146     Записывает в jump_offset значение this->getoffset(this->append_state(syntax_element_jump, sizeof(re_jump)))
2147     Вызывает this->m_pdata->m_data.align()
2148     Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2149     Выходит из ближайшего цикла или switch — break;
2150   Ветка regex_constants::syntax_not
2151     Записывает в pb->index значение markid = -2
2152     Операция — ++m_position
2153     Записывает в jump_offset значение this->getoffset(this->append_state(syntax_element_jump, sizeof(re_jump)))
2154     Вызывает this->m_pdata->m_data.align()
2155     Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2156     Выходит из ближайшего цикла или switch — break;
2157   Ветка regex_constants::escape_type_left_word
2160     Если (++m_position == m_end)
2163       Операция — --m_position
2164       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2164         Операция — --m_position
2165       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2166       Возвращает false
2168     Объявляет — regex_constants::syntax_type t = this->m_traits.syntax_type(*m_position);
2169     Если (t == regex_constants::syntax_not)
2170       Записывает в pb->index значение markid = -2
2171     Иначе
2171       Если (t == regex_constants::syntax_equal)
2172         Записывает в pb->index значение markid = -1
2173       Иначе
2176         Записывает в name_delim значение '>'
2177         Операция — --m_position
2178         Переходит к метке — goto named_capture_jump;
2180     Операция — ++m_position
2181     Записывает в jump_offset значение this->getoffset(this->append_state(syntax_element_jump, sizeof(re_jump)))
2182     Вызывает this->append_state(syntax_element_backstep, sizeof(re_brace))
2183     Вызывает this->m_pdata->m_data.align()
2184     Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2185     Выходит из ближайшего цикла или switch — break;
2187   Ветка regex_constants::escape_type_right_word
2191     Записывает в pb->index значение markid = -3
2192     Операция — ++m_position
2193     Записывает в jump_offset значение this->getoffset(this->append_state(syntax_element_jump, sizeof(re_jump)))
2194     Вызывает this->m_pdata->m_data.align()
2195     Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2196     Выходит из ближайшего цикла или switch — break;
2197   Ветка regex_constants::syntax_open_mark
2200     Записывает в pb->index значение markid = -4
2201     Если (++m_position == m_end)
2204       Операция — --m_position
2205       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2205         Операция — --m_position
2206       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2207       Возвращает false
2209     Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
2210     Если (m_position == m_end)
2213       Операция — --m_position
2214       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2214         Операция — --m_position
2215       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2216       Возвращает false
2218     Если (*m_position == charT('R'))
2220       Если (++m_position == m_end)
2223         Операция — --m_position
2224         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2224           Операция — --m_position
2225         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2226         Возвращает false
2228       Если (*m_position == charT('&'))
2230         Объявляет — const charT* base = ++m_position;
2231         Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2232           Операция — ++m_position
2233         Если (m_position == m_end)
2236           Операция — --m_position
2237           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2237             Операция — --m_position
2238           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2239           Возвращает false
2241         Записывает в v значение -static_cast<int>(hash_value_from_capture_name(base, m_position))
2243       Иначе
2245         Записывает в v значение -this->m_traits.toi(m_position, m_end, 10)
2247       Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_assert_backref, sizeof(re_brace)));
2248       Записывает в br->index значение v < 0 ? (int)(v - 1) : 0
2249       Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2252         Операция — --m_position
2253         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2253           Операция — --m_position
2254         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2255         Возвращает false
2257       Если (++m_position == m_end)
2260         Операция — --m_position
2261         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2261           Операция — --m_position
2262         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2263         Возвращает false
2266     Иначе
2266       Если ((*m_position == charT('\'')) || (*m_position == charT('<')))
2268         Объявляет — const charT* base = ++m_position;
2269         Цикл с условием — while((m_position != m_end) && (*m_position != charT('>')) && (*m_position != charT('\'')))
2270           Операция — ++m_position
2271         Если (m_position == m_end)
2274           Операция — --m_position
2275           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2275             Операция — --m_position
2276           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2277           Возвращает false
2279         Записывает в v значение static_cast<int>(hash_value_from_capture_name(base, m_position))
2280         Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_assert_backref, sizeof(re_brace)));
2281         Записывает в br->index значение (int)v
2282         Если (((*m_position != charT('>')) && (*m_position != charT('\''))) || (++m_position == m_end))
2285           Операция — --m_position
2286           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2286             Операция — --m_position
2287           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "Unterminated named capture.")
2288           Возвращает false
2290         Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2293           Операция — --m_position
2294           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2294             Операция — --m_position
2295           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2296           Возвращает false
2298         Если (++m_position == m_end)
2301           Операция — --m_position
2302           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2302             Операция — --m_position
2303           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2304           Возвращает false
2307       Иначе
2307         Если (*m_position == charT('D'))
2309           Объявляет — const char* def = "DEFINE";
2310           Цикл с условием — while(*def && (m_position != m_end) && (*m_position == charT(*def)))
2311             Операция — ++m_position, ++def
2312           Если ((m_position == m_end) || *def)
2315             Операция — --m_position
2316             Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2316               Операция — --m_position
2317             Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2318             Возвращает false
2320           Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_assert_backref, sizeof(re_brace)));
2321           Записывает в br->index значение 9999
2322           Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2325             Операция — --m_position
2326             Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2326               Операция — --m_position
2327             Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2328             Возвращает false
2330           Если (++m_position == m_end)
2333             Операция — --m_position
2334             Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2334               Операция — --m_position
2335             Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2336             Возвращает false
2339         Иначе
2339           Если (v > 0)
2341             Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_assert_backref, sizeof(re_brace)));
2342             Записывает в br->index значение (int)v
2343             Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2346               Операция — --m_position
2347               Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2347                 Операция — --m_position
2348               Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2349               Возвращает false
2351             Если (++m_position == m_end)
2354               Операция — --m_position
2355               Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2355                 Операция — --m_position
2356               Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2357               Возвращает false
2360           Иначе
2363             Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_question)
2366               Операция — --m_position
2367               Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2367                 Операция — --m_position
2368               Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2369               Возвращает false
2371             Если (++m_position == m_end)
2374               Операция — --m_position
2375               Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2375                 Операция — --m_position
2376               Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2377               Возвращает false
2379             Если (this->m_traits.syntax_type(*m_position) == regex_constants::escape_type_left_word)
2381               Если (++m_position == m_end)
2384                 Операция — --m_position
2385                 Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2385                   Операция — --m_position
2386                 Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2387                 Возвращает false
2389               Если ((this->m_traits.syntax_type(*m_position) != regex_constants::syntax_equal) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_not))
2393                 Операция — --m_position
2394                 Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2394                   Операция — --m_position
2395                 Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2396                 Возвращает false
2398               Обновляет m_position операцией -= с 3
2400             Иначе
2402               Если ((this->m_traits.syntax_type(*m_position) != regex_constants::syntax_equal) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_not))
2406                 Операция — --m_position
2407                 Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2407                   Операция — --m_position
2408                 Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2409                 Возвращает false
2411               Обновляет m_position операцией -= с 2
2414     Выходит из ближайшего цикла или switch — break;
2416   Ветка regex_constants::syntax_close_mark
2418     Операция — --m_position
2419     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2419       Операция — --m_position
2420     Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2421     Возвращает false
2422   Ветка regex_constants::escape_type_end_buffer
2424     Записывает в name_delim значение *m_position
2425     Операция — named_capture_jump: markid = 0;
2427     Если (0 == (this->flags() & regbase::nosubs))
2429       Записывает в markid значение ++m_mark_count
2430       Если (this->flags() & regbase::save_subexpression_location)
2431         Вызывает this->m_pdata->m_subs.push_back(std::pair<std::size_t, std::size_t>(std::distance(m_base, m_position) - 2, 0))
2433     Записывает в pb->index значение markid
2434     Объявляет — const charT* base = ++m_position;
2435     Если (m_position == m_end)
2438       Операция — --m_position
2439       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2439         Операция — --m_position
2440       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2441       Возвращает false
2443     Цикл с условием — while((m_position != m_end) && (*m_position != name_delim))
2444       Операция — ++m_position
2445     Если (m_position == m_end)
2448       Операция — --m_position
2449       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2449         Операция — --m_position
2450       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2451       Возвращает false
2453     Вызывает this->m_pdata->set_name(base, m_position, markid)
2454     Операция — ++m_position
2455     Выходит из ближайшего цикла или switch — break;
2457   Ветка default
2458     Если (*m_position == charT('R'))
2460       Операция — ++m_position
2461       Записывает в v значение 0
2462       Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2465         Операция — --m_position
2466         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2466           Операция — --m_position
2467         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2468         Возвращает false
2470       Переходит к метке — goto insert_recursion;
2472     Если (*m_position == charT('&'))
2474       Операция — ++m_position
2475       Объявляет — const charT* base = m_position;
2476       Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2477         Операция — ++m_position
2478       Если (m_position == m_end)
2481         Операция — --m_position
2482         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2482           Операция — --m_position
2483         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2484         Возвращает false
2486       Записывает в v значение static_cast<int>(hash_value_from_capture_name(base, m_position))
2487       Переходит к метке — goto insert_recursion;
2489     Если (*m_position == charT('P'))
2491       Операция — ++m_position
2492       Если (m_position == m_end)
2495         Операция — --m_position
2496         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2496           Операция — --m_position
2497         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2498         Возвращает false
2500       Если (*m_position == charT('>'))
2502         Операция — ++m_position
2503         Объявляет — const charT* base = m_position;
2504         Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2505           Операция — ++m_position
2506         Если (m_position == m_end)
2509           Операция — --m_position
2510           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2510             Операция — --m_position
2511           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2512           Возвращает false
2514         Записывает в v значение static_cast<int>(hash_value_from_capture_name(base, m_position))
2515         Переходит к метке — goto insert_recursion;
2521     Операция — option_group_jump: regex_constants::syntax_option_type opts = parse_options();
2523     Если (m_position == m_end)
2526       Операция — --m_position
2527       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2527         Операция — --m_position
2528       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2529       Возвращает false
2532     Записывает в m_has_case_change значение ((opts & regbase::icase) != (this->flags() & regbase::icase))
2533     Записывает в pb->index значение markid = 0
2534     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_mark)
2537       Вызывает this->flags(opts)
2538       Записывает в restore_flags значение false
2539       Обновляет old_case_change операцией |= с m_has_case_change
2541     Иначе
2541       Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_colon)
2544         Вызывает this->flags(opts)
2545         Операция — ++m_position
2547       Иначе
2550         Операция — --m_position
2551         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2551           Операция — --m_position
2552         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2553         Возвращает false
2557     Если (m_has_case_change)
2559       Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение opts & regbase::icase
2569 Вызывает parse_all()
2573 Если (0 == unwind_alts(last_paren_start))
2576   Операция — --m_position
2577   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2577     Операция — --m_position
2578   Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "Invalid alternation operators within (?...) block.")
2579   Возвращает false
2584 Если (m_position == m_end)
2587   Операция — --m_position
2588   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2588     Операция — --m_position
2589   Вызывает this->fail(regex_constants::error_paren, std::distance(m_base, m_end))
2590   Возвращает false
2592 Вызывает BOOST_REGEX_ASSERT(this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_mark)
2593 Операция — ++m_position
2597 Если (restore_flags)
2600   Если (m_has_case_change)
2602     Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение old_flags & regbase::icase
2606   Вызывает this->flags(old_flags)
2611 Если (jump_offset)
2613   Вызывает this->m_pdata->m_data.align()
2614   Объявляет — re_jump* jmp = static_cast<re_jump*>(this->getaddress(jump_offset));
2615   Записывает в jmp->alt.i значение this->m_pdata->m_data.size() - this->getoffset(jmp)
2616   Если ((this->m_last_state == jmp) && (markid != -2))
2622     Операция — --m_position
2623     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2623       Операция — --m_position
2624     Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "Invalid or empty zero width assertion.")
2625     Возвращает false
2632 Если (markid == -4)
2634   Объявляет — re_syntax_base* b = this->getaddress(expected_alt_point);
2636   Если (b->type != syntax_element_alt)
2638     Объявляет — re_alt* alt = static_cast<re_alt*>(this->insert_state(expected_alt_point, syntax_element_alt, sizeof(re_alt)));
2639     Записывает в alt->alt.i значение this->m_pdata->m_data.size() - this->getoffset(alt)
2641   Иначе
2641     Если (((std::ptrdiff_t)this->m_pdata->m_data.size() > (static_cast<re_alt*>(b)->alt.i + this->getoffset(b))) && (static_cast<re_alt*>(b)->alt.i > 0) && this->getaddress(static_cast<re_alt*>(b)->alt.i, b)->type == syntax_element_alt)
2645       Операция — --m_position
2646       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2646         Операция — --m_position
2647       Вызывает fail(regex_constants::error_bad_pattern, m_position - m_base, "More than one alternation operator | was encountered inside a conditional expression.")
2648       Возвращает false
2650     Иначе
2653       Записывает в b значение this->getaddress(b->next.i, b)
2654       Если ((b->type == syntax_element_assert_backref) && (static_cast<re_brace*>(b)->index == 9999))
2657         Операция — --m_position
2658         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2658           Операция — --m_position
2659         Вызывает fail(regex_constants::error_bad_pattern, m_position - m_base, "Alternation operators are not allowed inside a DEFINE block.")
2660         Возвращает false
2664   Записывает в b значение this->getaddress(expected_alt_point)
2665   Записывает в b значение this->getaddress(static_cast<re_alt*>(b)->next.i, b)
2666   Если ((b->type != syntax_element_assert_backref) && (b->type != syntax_element_startmark))
2670     Операция — --m_position
2671     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2671       Операция — --m_position
2672     Вызывает fail(regex_constants::error_badrepeat, m_position - m_base, "A repetition operator cannot be applied to a zero-width assertion.")
2673     Возвращает false
2679 Записывает в pb значение static_cast<re_brace*>(this->append_state(syntax_element_endmark, sizeof(re_brace)))
2680 Записывает в pb->index значение markid
2681 Записывает в pb->icase значение this->flags() & regbase::icase
2682 Записывает в this->m_paren_start значение last_paren_start
2686 Записывает в this->m_alt_insert_point значение last_alt_point
2690 Записывает в m_has_case_change значение old_case_change
2694 Если (m_max_mark > m_mark_count)
2696   Записывает в m_mark_count значение m_max_mark
2698 Записывает в m_mark_reset значение mark_reset
2699 Записывает в m_max_mark значение max_mark
2702 Если (markid > 0)
2704   Если (this->flags() & regbase::save_subexpression_location)
2705     Записывает в this->m_pdata->m_subs.at((std::size_t)markid - 1).second значение std::distance(m_base, m_position) - 1
2707 Возвращает true
```

<a id="sym-1742504"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::match_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 2711 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::match_verb(const char * verb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 2711–2731

```
2713 Цикл с условием — while(*verb)
2715   Если (static_cast<charT>(*verb) != *m_position)
2717     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2717       Операция — --m_position
2718     Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2719     Возвращает false
2721   Если (++m_position == m_end)
2723     Операция — --m_position
2724     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2724       Операция — --m_position
2725     Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2726     Возвращает false
2728   Операция — ++verb
2730 Возвращает true
```

<a id="sym-1742505"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 2740 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_verb()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 2740–2906

```
2742 Если (++m_position == m_end)
2745   Операция — --m_position
2746   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2746     Операция — --m_position
2747   Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2748   Возвращает false
2750 Выбор ветви — switch(*m_position)
2752   Ветка 'F'
2753     Если (++m_position == m_end)
2756       Операция — --m_position
2757       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2757         Операция — --m_position
2758       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2759       Возвращает false
2761     Если ((this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_mark) || match_verb("AIL"))
2763       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2766         Операция — --m_position
2767         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2767           Операция — --m_position
2768         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2769         Возвращает false
2771       Операция — ++m_position
2772       Вызывает this->append_state(syntax_element_fail)
2773       Возвращает true
2775     Выходит из ближайшего цикла или switch — break;
2776   Ветка 'A'
2777     Если (++m_position == m_end)
2780       Операция — --m_position
2781       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2781         Операция — --m_position
2782       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2783       Возвращает false
2785     Если (match_verb("CCEPT"))
2787       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2790         Операция — --m_position
2791         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2791           Операция — --m_position
2792         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2793         Возвращает false
2795       Операция — ++m_position
2796       Вызывает this->append_state(syntax_element_accept)
2797       Возвращает true
2799     Выходит из ближайшего цикла или switch — break;
2800   Ветка 'C'
2801     Если (++m_position == m_end)
2804       Операция — --m_position
2805       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2805         Операция — --m_position
2806       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2807       Возвращает false
2809     Если (match_verb("OMMIT"))
2811       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2814         Операция — --m_position
2815         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2815           Операция — --m_position
2816         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2817         Возвращает false
2819       Операция — ++m_position
2820       Записывает в static_cast<re_commit*>(this->append_state(syntax_element_commit, sizeof(re_commit)))->action значение commit_commit
2821       Записывает в this->m_pdata->m_disable_match_any значение true
2822       Возвращает true
2824     Выходит из ближайшего цикла или switch — break;
2825   Ветка 'P'
2826     Если (++m_position == m_end)
2829       Операция — --m_position
2830       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2830         Операция — --m_position
2831       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2832       Возвращает false
2834     Если (match_verb("RUNE"))
2836       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2839         Операция — --m_position
2840         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2840           Операция — --m_position
2841         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2842         Возвращает false
2844       Операция — ++m_position
2845       Записывает в static_cast<re_commit*>(this->append_state(syntax_element_commit, sizeof(re_commit)))->action значение commit_prune
2846       Записывает в this->m_pdata->m_disable_match_any значение true
2847       Возвращает true
2849     Выходит из ближайшего цикла или switch — break;
2850   Ветка 'S'
2851     Если (++m_position == m_end)
2854       Операция — --m_position
2855       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2855         Операция — --m_position
2856       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2857       Возвращает false
2859     Если (match_verb("KIP"))
2861       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2864         Операция — --m_position
2865         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2865           Операция — --m_position
2866         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2867         Возвращает false
2869       Операция — ++m_position
2870       Записывает в static_cast<re_commit*>(this->append_state(syntax_element_commit, sizeof(re_commit)))->action значение commit_skip
2871       Записывает в this->m_pdata->m_disable_match_any значение true
2872       Возвращает true
2874     Выходит из ближайшего цикла или switch — break;
2875   Ветка 'T'
2876     Если (++m_position == m_end)
2879       Операция — --m_position
2880       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2880         Операция — --m_position
2881       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2882       Возвращает false
2884     Если (match_verb("HEN"))
2886       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2889         Операция — --m_position
2890         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2890           Операция — --m_position
2891         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2892         Возвращает false
2894       Операция — ++m_position
2895       Вызывает this->append_state(syntax_element_then)
2896       Записывает в this->m_pdata->m_disable_match_any значение true
2897       Возвращает true
2899     Выходит из ближайшего цикла или switch — break;
2902 Операция — --m_position
2903 Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2903   Операция — --m_position
2904 Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2905 Возвращает false
```

<a id="sym-1742506"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::add_emacs_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 2912 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::add_emacs_code(bool negate)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 2912–2991

```
2917 Если (++m_position == m_end)
2920   Операция — --m_position
2921   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
2921     Операция — --m_position
2922   Вызывает fail(regex_constants::error_escape, m_position - m_base)
2923   Возвращает false
2925 Объявляет — basic_char_set<charT, traits> char_set;
2926 Если (negate)
2927   Вызывает char_set.negate()
2929 Объявляет — static const charT s_punct[5] = { 'p', 'u', 'n', 'c', 't', };
2931 Выбор ветви — switch(*m_position)
2933   Ветка 's'
2934   Ветка ' '
2935     Вызывает char_set.add_class(this->m_mask_space)
2936     Выходит из ближайшего цикла или switch — break;
2937   Ветка 'w'
2938     Вызывает char_set.add_class(this->m_word_mask)
2939     Выходит из ближайшего цикла или switch — break;
2940   Ветка '_'
2941     Вызывает char_set.add_single(digraph<charT>(charT('$')))
2942     Вызывает char_set.add_single(digraph<charT>(charT('&')))
2943     Вызывает char_set.add_single(digraph<charT>(charT('*')))
2944     Вызывает char_set.add_single(digraph<charT>(charT('+')))
2945     Вызывает char_set.add_single(digraph<charT>(charT('-')))
2946     Вызывает char_set.add_single(digraph<charT>(charT('_')))
2947     Вызывает char_set.add_single(digraph<charT>(charT('<')))
2948     Вызывает char_set.add_single(digraph<charT>(charT('>')))
2949     Выходит из ближайшего цикла или switch — break;
2950   Ветка '.'
2951     Вызывает char_set.add_class(this->m_traits.lookup_classname(s_punct, s_punct+5))
2952     Выходит из ближайшего цикла или switch — break;
2953   Ветка '('
2954     Вызывает char_set.add_single(digraph<charT>(charT('(')))
2955     Вызывает char_set.add_single(digraph<charT>(charT('[')))
2956     Вызывает char_set.add_single(digraph<charT>(charT('{')))
2957     Выходит из ближайшего цикла или switch — break;
2958   Ветка ')'
2959     Вызывает char_set.add_single(digraph<charT>(charT(')')))
2960     Вызывает char_set.add_single(digraph<charT>(charT(']')))
2961     Вызывает char_set.add_single(digraph<charT>(charT('}')))
2962     Выходит из ближайшего цикла или switch — break;
2963   Ветка '"'
2964     Вызывает char_set.add_single(digraph<charT>(charT('"')))
2965     Вызывает char_set.add_single(digraph<charT>(charT('\'')))
2966     Вызывает char_set.add_single(digraph<charT>(charT('`')))
2967     Выходит из ближайшего цикла или switch — break;
2968   Ветка '\''
2969     Вызывает char_set.add_single(digraph<charT>(charT('\'')))
2970     Вызывает char_set.add_single(digraph<charT>(charT(',')))
2971     Вызывает char_set.add_single(digraph<charT>(charT('#')))
2972     Выходит из ближайшего цикла или switch — break;
2973   Ветка '<'
2974     Вызывает char_set.add_single(digraph<charT>(charT(';')))
2975     Выходит из ближайшего цикла или switch — break;
2976   Ветка '>'
2977     Вызывает char_set.add_single(digraph<charT>(charT('\n')))
2978     Вызывает char_set.add_single(digraph<charT>(charT('\f')))
2979     Выходит из ближайшего цикла или switch — break;
2980   Ветка default
2981     Вызывает fail(regex_constants::error_ctype, m_position - m_base)
2982     Возвращает false
2984 Если (0 == this->append_set(char_set))
2986   Вызывает fail(regex_constants::error_ctype, m_position - m_base)
2987   Возвращает false
2989 Операция — ++m_position
2990 Возвращает true
```

<a id="sym-1742507"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 2994 · function

```
regex_constants::syntax_option_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_options()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 2994–3076

```
2997 Объявляет — regex_constants::syntax_option_type f = this->flags();
2998 Объявляет — bool breakout = false;
2999 Тело цикла — do
3001   Выбор ветви — switch(*m_position)
3003     Ветка 's'
3004       Обновляет f операцией |= с regex_constants::mod_s
3005       Обновляет f операцией &= с ~regex_constants::no_mod_s
3006       Выходит из ближайшего цикла или switch — break;
3007     Ветка 'm'
3008       Обновляет f операцией &= с ~regex_constants::no_mod_m
3009       Выходит из ближайшего цикла или switch — break;
3010     Ветка 'i'
3011       Обновляет f операцией |= с regex_constants::icase
3012       Выходит из ближайшего цикла или switch — break;
3013     Ветка 'x'
3014       Обновляет f операцией |= с regex_constants::mod_x
3015       Выходит из ближайшего цикла или switch — break;
3016     Ветка default
3017       Записывает в breakout значение true
3018       Переходит к следующей итерации — continue;
3020   Если (++m_position == m_end)
3023     Операция — --m_position
3024     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
3024       Операция — --m_position
3025     Вызывает fail(regex_constants::error_paren, m_position - m_base)
3026     Возвращает false
2999 Условие продолжения — (!breakout)
3031 Записывает в breakout значение false
3033 Если (*m_position == static_cast<charT>('-'))
3035   Если (++m_position == m_end)
3038     Операция — --m_position
3039     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
3039       Операция — --m_position
3040     Вызывает fail(regex_constants::error_paren, m_position - m_base)
3041     Возвращает false
3043   Тело цикла — do
3045     Выбор ветви — switch(*m_position)
3047       Ветка 's'
3048         Обновляет f операцией &= с ~regex_constants::mod_s
3049         Обновляет f операцией |= с regex_constants::no_mod_s
3050         Выходит из ближайшего цикла или switch — break;
3051       Ветка 'm'
3052         Обновляет f операцией |= с regex_constants::no_mod_m
3053         Выходит из ближайшего цикла или switch — break;
3054       Ветка 'i'
3055         Обновляет f операцией &= с ~regex_constants::icase
3056         Выходит из ближайшего цикла или switch — break;
3057       Ветка 'x'
3058         Обновляет f операцией &= с ~regex_constants::mod_x
3059         Выходит из ближайшего цикла или switch — break;
3060       Ветка default
3061         Записывает в breakout значение true
3062         Переходит к следующей итерации — continue;
3064     Если (++m_position == m_end)
3067       Операция — --m_position
3068       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
3068         Операция — --m_position
3069       Вызывает fail(regex_constants::error_paren, m_position - m_base)
3070       Возвращает false
3043   Условие продолжения — (!breakout)
3075 Возвращает f
```

<a id="sym-1742508"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unwind_alts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/basic_regex_parser.hpp, строка 3079 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unwind_alts(std::ptrdiff_t last_paren_start)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_BASIC_REGEX_PARSER_HPP
```

AST · строки 3079–3121

```
3085 Если ((this->m_alt_insert_point == static_cast<std::ptrdiff_t>(this->m_pdata->m_data.size())) && (!m_alt_jumps.empty()) && (m_alt_jumps.back() > last_paren_start) && !( ((this->flags() & regbase::main_option_type) == regbase::perl_syntax_group) && ((this->flags() & regbase::no_empty_expressions) == 0) ) )
3095   Вызывает fail(regex_constants::error_empty, this->m_position - this->m_base, "Can't terminate a sub-expression with an alternation operator |.")
3096   Возвращает false
3101 Цикл с условием — while((!m_alt_jumps.empty()) && (m_alt_jumps.back() > last_paren_start))
3107   Объявляет — std::ptrdiff_t jump_offset = m_alt_jumps.back();
3108   Вызывает m_alt_jumps.pop_back()
3109   Вызывает this->m_pdata->m_data.align()
3110   Объявляет — re_jump* jmp = static_cast<re_jump*>(this->getaddress(jump_offset));
3111   Если (jmp->type != syntax_element_jump)
3115     Вызывает fail(regex_constants::error_unknown, this->m_position - this->m_base, "Internal logic failed while compiling the expression, probably you added a repeat to something non-repeatable!")
3116     Возвращает false
3118   Записывает в jmp->alt.i значение this->m_pdata->m_data.size() - jump_offset
3120 Возвращает true
```

<a id="sym-1742509"></a>

## boost::c_regex_traits::c_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 58 · function

```
boost::c_regex_traits::c_regex_traits()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1742510"></a>

## boost::c_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 65 · function

```
size_type boost::c_regex_traits::length(const char_type * p)
```

AST · строки 65–68

```
67 Возвращает (std::strlen)(p)
```

<a id="sym-1742511"></a>

## boost::c_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 70 · function

```
char boost::c_regex_traits::translate(char c) const
```

AST · строки 70–73

```
72 Возвращает c
```

<a id="sym-1742512"></a>

## boost::c_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 74 · function

```
char boost::c_regex_traits::translate_nocase(char c) const
```

AST · строки 74–77

```
76 Возвращает static_cast<char>((std::tolower)(static_cast<unsigned char>(c)))
```

<a id="sym-1742513"></a>

## boost::c_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 79 · prototype

```
string_type boost::c_regex_traits::transform(const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742537)

<a id="sym-1742514"></a>

## boost::c_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 80 · prototype

```
string_type boost::c_regex_traits::transform_primary(const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742538)

<a id="sym-1742515"></a>

## boost::c_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 82 · prototype

```
char_class_type boost::c_regex_traits::lookup_classname(const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742539)

<a id="sym-1742516"></a>

## boost::c_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 83 · prototype

```
string_type boost::c_regex_traits::lookup_collatename(const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742541)

<a id="sym-1742517"></a>

## boost::c_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 85 · prototype

```
bool boost::c_regex_traits::isctype(char,char_class_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742540)

<a id="sym-1742518"></a>

## boost::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 86 · prototype

```
int boost::c_regex_traits::value(char,int)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742542)

<a id="sym-1742519"></a>

## boost::c_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 88 · function

```
locale_type boost::c_regex_traits::imbue(locale_type l)
```

AST · строки 88–89

```
89 Возвращает l
```

<a id="sym-1742520"></a>

## boost::c_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 90 · function

```
locale_type boost::c_regex_traits::getloc() const
```

Возвращает результат locale_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–91

```
91 Возвращает locale_type()
```

<a id="sym-1742521"></a>

## boost::c_regex_traits::c_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 95 · prototype

```
boost::c_regex_traits::c_regex_traits(const c_regex_traits &)
```

Комментарий исходника

```
this type is not copyable:
```

<a id="sym-1742522"></a>

## boost::c_regex_traits::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 96 · prototype

```
c_regex_traits & boost::c_regex_traits::operator =(const c_regex_traits &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742523"></a>

## boost::c_regex_traits::c_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 103 · function

```
boost::c_regex_traits::c_regex_traits()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1742524"></a>

## boost::c_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 110 · function

```
size_type boost::c_regex_traits::length(const char_type * p)
```

AST · строки 110–113

```
112 Возвращает (std::wcslen)(p)
```

<a id="sym-1742525"></a>

## boost::c_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 115 · function

```
wchar_t boost::c_regex_traits::translate(wchar_t c) const
```

AST · строки 115–118

```
117 Возвращает c
```

<a id="sym-1742526"></a>

## boost::c_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 119 · function

```
wchar_t boost::c_regex_traits::translate_nocase(wchar_t c) const
```

AST · строки 119–122

```
121 Возвращает (std::towlower)(c)
```

<a id="sym-1742527"></a>

## boost::c_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 124 · prototype

```
string_type boost::c_regex_traits::transform(const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742543)

<a id="sym-1742528"></a>

## boost::c_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 125 · prototype

```
string_type boost::c_regex_traits::transform_primary(const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742544)

<a id="sym-1742529"></a>

## boost::c_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 127 · prototype

```
char_class_type boost::c_regex_traits::lookup_classname(const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742545)

<a id="sym-1742530"></a>

## boost::c_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 128 · prototype

```
string_type boost::c_regex_traits::lookup_collatename(const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742547)

<a id="sym-1742531"></a>

## boost::c_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 130 · prototype

```
bool boost::c_regex_traits::isctype(wchar_t,char_class_type)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742546)

<a id="sym-1742532"></a>

## boost::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 131 · prototype

```
int boost::c_regex_traits::value(wchar_t,int)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742548)

<a id="sym-1742533"></a>

## boost::c_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 133 · function

```
locale_type boost::c_regex_traits::imbue(locale_type l)
```

AST · строки 133–134

```
134 Возвращает l
```

<a id="sym-1742534"></a>

## boost::c_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 135 · function

```
locale_type boost::c_regex_traits::getloc() const
```

Возвращает результат locale_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–136

```
136 Возвращает locale_type()
```

<a id="sym-1742535"></a>

## boost::c_regex_traits::c_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 140 · prototype

```
boost::c_regex_traits::c_regex_traits(const c_regex_traits &)
```

Комментарий исходника

```
this type is not copyable:
```

<a id="sym-1742536"></a>

## boost::c_regex_traits::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 141 · prototype

```
c_regex_traits & boost::c_regex_traits::operator =(const c_regex_traits &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742537"></a>

## boost::c_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 146 · function

```
c_regex_traits<char>::string_type boost::c_regex_traits::transform(const char * p1,const char * p2)
```

AST · строки 146–172

```
148 Объявляет — std::string result(10, ' ');
149 Объявляет — std::size_t s = result.size();
150 Объявляет — std::size_t r;
151 Объявляет — std::string src(p1, p2);
152 Цикл с условием — while (s < (r = std::strxfrm(&*result.begin(), src.c_str(), s)))
154   Ветка препроцессора — #if defined(_CPPLIB_VER)
160     Если (r == INT_MAX)
162       Вызывает result.erase()
163       Вызывает result.insert(result.begin(), static_cast<char>(0))
164       Возвращает result
167   Вызывает result.append(r - s + 3, ' ')
168   Записывает в s значение result.size()
170 Вызывает result.erase(r)
171 Возвращает result
```

<a id="sym-1742538"></a>

## boost::c_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 174 · function

```
c_regex_traits<char>::string_type boost::c_regex_traits::transform_primary(const char * p1,const char * p2)
```

AST · строки 174–219

```
176 Объявляет — static char s_delim;
177 Объявляет — static const int s_collate_type = ::boost::BOOST_REGEX_DETAIL_NS::find_sort_syntax(static_cast<c_regex_traits<char>*>(0), &s_delim);
178 Объявляет — std::string result;
183 Выбор ветви — switch (s_collate_type)
185   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_C
186   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_unknown
189     Вызывает result.assign(p1, p2)
190     Цикл — for (std::string::size_type i = 0; i < result.size(); ++i)
191       Записывает в result[i] значение static_cast<char>((std::tolower)(static_cast<unsigned char>(result[i])))
192     Записывает в result значение transform(&*result.begin(), &*result.begin() + result.size())
193     Выходит из ближайшего цикла или switch — break;
195   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_fixed
198     Записывает в result значение transform(p1, p2)
199     Вызывает result.erase(s_delim)
200     Выходит из ближайшего цикла или switch — break;
202   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_delim
204     Записывает в result значение transform(p1, p2)
205     Если ((!result.empty()) && (result[0] == s_delim))
206       Выходит из ближайшего цикла или switch — break;
207     Объявляет — std::size_t i;
208     Цикл — for (i = 0; i < result.size(); ++i)
210       Если (result[i] == s_delim)
211         Выходит из ближайшего цикла или switch — break;
213     Вызывает result.erase(i)
214     Выходит из ближайшего цикла или switch — break;
216 Если (result.empty())
217   Записывает в result значение std::string(1, char(0))
218 Возвращает result
```

<a id="sym-1742539"></a>

## boost::c_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 221 · function

```
c_regex_traits<char>::char_class_type boost::c_regex_traits::lookup_classname(const char * p1,const char * p2)
```

AST · строки 221–260

```
223 Объявляет — using namespace BOOST_REGEX_DETAIL_NS;
224 Объявляет — static const char_class_type masks[] = { 0, char_class_alnum, char_class_alpha, char_class_blank, char_class_cntrl, char_class_digit, char_class_digit, char_class_graph, char_class_horizontal, char_class_lower, char_class_lower, char_class_print, char_class_punct, char_class_space, char_class_space, char_class_upper, char_class_unicode, char_class_upper, char_class_vertical, char_class_alnum | char_class_word, char_class_alnum | char_class_word, char_class_xdigit, };
250 Объявляет — int idx = ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
251 Если (idx < 0)
253   Объявляет — std::string s(p1, p2);
254   Цикл — for (std::string::size_type i = 0; i < s.size(); ++i)
255     Записывает в s[i] значение static_cast<char>((std::tolower)(static_cast<unsigned char>(s[i])))
256   Записывает в idx значение ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(&*s.begin(), &*s.begin() + s.size())
258 Вызывает BOOST_REGEX_ASSERT(std::size_t(idx) + 1u < sizeof(masks) / sizeof(masks[0]))
259 Возвращает masks[idx + 1]
```

<a id="sym-1742540"></a>

## boost::c_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 262 · function

```
bool boost::c_regex_traits::isctype(char c,char_class_type mask)
```

AST · строки 262–279

```
264 Объявляет — using namespace BOOST_REGEX_DETAIL_NS;
265 Возвращает ((mask & char_class_space) && (std::isspace)(static_cast<unsigned char>(c))) || ((mask & char_class_print) && (std::isprint)(static_cast<unsigned char>(c))) || ((mask & char_class_cntrl) && (std::iscntrl)(static_cast<unsigned char>(c))) || ((mask & char_class_upper) && (std::isupper)(static_cast<unsigned char>(c))) || ((mask & char_class_lower) && (std::islower)(static_cast<unsigned char>(c))) || ((mask & char_class_alpha) && (std::isalpha)(static_cast<unsigned char>(c))) || ((mask & char_class_digit) && (std::isdigit)(static_cast<unsigned char>(c))) || ((mask & char_class_punct) && (std::ispunct)(static_cast<unsigned char>(c))) || ((mask & char_class_xdigit) && (std::isxdigit)(static_cast<unsigned char>(c))) || ((mask & char_class_blank) && (std::isspace)(static_cast<unsigned char>(c)) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c)) || ((mask & char_class_word) && (c == '_')) || ((mask & char_class_vertical) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == '\v'))) || ((mask & char_class_horizontal) && (std::isspace)(static_cast<unsigned char>(c)) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) && (c != '\v'))
```

<a id="sym-1742541"></a>

## boost::c_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 281 · function

```
c_regex_traits<char>::string_type boost::c_regex_traits::lookup_collatename(const char * p1,const char * p2)
```

AST · строки 281–288

```
283 Объявляет — std::string s(p1, p2);
284 Записывает в s значение ::boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name(s)
285 Если (s.empty() && (p2 - p1 == 1))
286   Вызывает s.append(1, *p1)
287 Возвращает s
```

<a id="sym-1742542"></a>

## boost::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 290 · function

```
int boost::c_regex_traits::value(char c,int radix)
```

AST · строки 290–298

```
292 Объявляет — char b[2] = { c, '\0', };
293 Объявляет — char* ep;
294 Объявляет — int result = std::strtol(b, &ep, radix);
295 Если (ep == b)
296   Возвращает -1
297 Возвращает result
```

<a id="sym-1742543"></a>

## boost::c_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 302 · function

```
c_regex_traits<wchar_t>::string_type boost::c_regex_traits::transform(const wchar_t * p1,const wchar_t * p2)
```

AST · строки 302–328

```
304 Объявляет — std::size_t r;
305 Объявляет — std::size_t s = 10;
306 Объявляет — std::wstring src(p1, p2);
307 Объявляет — std::wstring result(s, L' ');
308 Цикл с условием — while (s < (r = std::wcsxfrm(&*result.begin(), src.c_str(), s)))
310   Ветка препроцессора — #if defined(_CPPLIB_VER)
316     Если (r == INT_MAX)
318       Вызывает result.erase()
319       Вызывает result.insert(result.begin(), static_cast<wchar_t>(0))
320       Возвращает result
323   Вызывает result.append(r - s + 3, L' ')
324   Записывает в s значение result.size()
326 Вызывает result.erase(r)
327 Возвращает result
```

<a id="sym-1742544"></a>

## boost::c_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 330 · function

```
c_regex_traits<wchar_t>::string_type boost::c_regex_traits::transform_primary(const wchar_t * p1,const wchar_t * p2)
```

AST · строки 330–375

```
332 Объявляет — static wchar_t s_delim;
333 Объявляет — static const int s_collate_type = ::boost::BOOST_REGEX_DETAIL_NS::find_sort_syntax(static_cast<const c_regex_traits<wchar_t>*>(0), &s_delim);
334 Объявляет — std::wstring result;
339 Выбор ветви — switch (s_collate_type)
341   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_C
342   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_unknown
345     Вызывает result.assign(p1, p2)
346     Цикл — for (std::wstring::size_type i = 0; i < result.size(); ++i)
347       Записывает в result[i] значение (std::towlower)(result[i])
348     Записывает в result значение c_regex_traits<wchar_t>::transform(&*result.begin(), &*result.begin() + result.size())
349     Выходит из ближайшего цикла или switch — break;
351   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_fixed
354     Записывает в result значение c_regex_traits<wchar_t>::transform(&*result.begin(), &*result.begin() + result.size())
355     Вызывает result.erase(s_delim)
356     Выходит из ближайшего цикла или switch — break;
358   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_delim
360     Записывает в result значение c_regex_traits<wchar_t>::transform(&*result.begin(), &*result.begin() + result.size())
361     Если ((!result.empty()) && (result[0] == s_delim))
362       Выходит из ближайшего цикла или switch — break;
363     Объявляет — std::size_t i;
364     Цикл — for (i = 0; i < result.size(); ++i)
366       Если (result[i] == s_delim)
367         Выходит из ближайшего цикла или switch — break;
369     Вызывает result.erase(i)
370     Выходит из ближайшего цикла или switch — break;
372 Если (result.empty())
373   Записывает в result значение std::wstring(1, char(0))
374 Возвращает result
```

<a id="sym-1742545"></a>

## boost::c_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 377 · function

```
c_regex_traits<wchar_t>::char_class_type boost::c_regex_traits::lookup_classname(const wchar_t * p1,const wchar_t * p2)
```

AST · строки 377–416

```
379 Объявляет — using namespace BOOST_REGEX_DETAIL_NS;
380 Объявляет — static const char_class_type masks[] = { 0, char_class_alnum, char_class_alpha, char_class_blank, char_class_cntrl, char_class_digit, char_class_digit, char_class_graph, char_class_horizontal, char_class_lower, char_class_lower, char_class_print, char_class_punct, char_class_space, char_class_space, char_class_upper, char_class_unicode, char_class_upper, char_class_vertical, char_class_alnum | char_class_word, char_class_alnum | char_class_word, char_class_xdigit, };
406 Объявляет — int idx = ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
407 Если (idx < 0)
409   Объявляет — std::wstring s(p1, p2);
410   Цикл — for (std::wstring::size_type i = 0; i < s.size(); ++i)
411     Записывает в s[i] значение (std::towlower)(s[i])
412   Записывает в idx значение ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(&*s.begin(), &*s.begin() + s.size())
414 Вызывает BOOST_REGEX_ASSERT(idx + 1 < static_cast<int>(sizeof(masks) / sizeof(masks[0])))
415 Возвращает masks[idx + 1]
```

<a id="sym-1742546"></a>

## boost::c_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 418 · function

```
bool boost::c_regex_traits::isctype(wchar_t c,char_class_type mask)
```

AST · строки 418–436

```
420 Объявляет — using namespace BOOST_REGEX_DETAIL_NS;
421 Возвращает ((mask & char_class_space) && (std::iswspace)(c)) || ((mask & char_class_print) && (std::iswprint)(c)) || ((mask & char_class_cntrl) && (std::iswcntrl)(c)) || ((mask & char_class_upper) && (std::iswupper)(c)) || ((mask & char_class_lower) && (std::iswlower)(c)) || ((mask & char_class_alpha) && (std::iswalpha)(c)) || ((mask & char_class_digit) && (std::iswdigit)(c)) || ((mask & char_class_punct) && (std::iswpunct)(c)) || ((mask & char_class_xdigit) && (std::iswxdigit)(c)) || ((mask & char_class_blank) && (std::iswspace)(c) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c)) || ((mask & char_class_word) && (c == '_')) || ((mask & char_class_unicode) && (c & ~static_cast<wchar_t>(0xff))) || ((mask & char_class_vertical) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == L'\v'))) || ((mask & char_class_horizontal) && (std::iswspace)(c) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) && (c != L'\v'))
```

<a id="sym-1742547"></a>

## boost::c_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 438 · function

```
c_regex_traits<wchar_t>::string_type boost::c_regex_traits::lookup_collatename(const wchar_t * p1,const wchar_t * p2)
```

AST · строки 438–450

```
440 Объявляет — std::string name;
442 Цикл — for (const wchar_t* pos = p1; pos != p2; ++pos)
443   Вызывает name.push_back((char)*pos)
444 Записывает в name значение ::boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name(name)
445 Если (!name.empty())
446   Возвращает string_type(name.begin(), name.end())
447 Если (p2 - p1 == 1)
448   Возвращает string_type(1, *p1)
449 Возвращает string_type()
```

<a id="sym-1742548"></a>

## boost::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/c_regex_traits.hpp, строка 452 · function

```
int boost::c_regex_traits::value(wchar_t c,int radix)
```

AST · строки 452–465

```
454 Ветка препроцессора — #ifdef BOOST_BORLANDC
456   Если ((std::iswxdigit)(c) == 0)
457     Возвращает -1
459 Объявляет — wchar_t b[2] = { c, '\0', };
460 Объявляет — wchar_t* ep;
461 Объявляет — int result = std::wcstol(b, &ep, radix);
462 Если (ep == b)
463   Возвращает -1
464 Возвращает result
```

<a id="sym-1742549"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::parser_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 70 · function

```
boost::BOOST_REGEX_DETAIL_NS::parser_buf::parser_buf()
```

AST · строки 70–70

```
70 Инициализирует — : base_type()
70 Вызывает setbuf(0, 0)
```

<a id="sym-1742550"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::getnext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 71 · function

```
const charT * boost::BOOST_REGEX_DETAIL_NS::parser_buf::getnext()
```

Возвращает результат this->gptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает this->gptr()
```

<a id="sym-1742551"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::setbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 73 · prototype

```
std::basic_streambuf<charT,traits> * boost::BOOST_REGEX_DETAIL_NS::parser_buf::setbuf(char_type * s,streamsize n)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741163) · [вариант 2](symbols-1743.md#sym-1742556)

Употребления имени в той же области · [строка 89](symbols-1742.md#sym-1741156) · [строка 70](symbols-1743.md#sym-1742549)

<a id="sym-1742552"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 74 · prototype

```
parser_buf<charT,traits>::pos_type boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekpos(pos_type sp,::std::ios_base::openmode which)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741165) · [вариант 2](symbols-1743.md#sym-1742558)

<a id="sym-1742553"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 75 · prototype

```
parser_buf<charT,traits>::pos_type boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekoff(off_type off,::std::ios_base::seekdir way,::std::ios_base::openmode which)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741164) · [вариант 2](symbols-1743.md#sym-1742557)

<a id="sym-1742554"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 77 · prototype

```
parser_buf & boost::BOOST_REGEX_DETAIL_NS::parser_buf::operator =(const parser_buf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742555"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::parser_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 78 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::parser_buf::parser_buf(const parser_buf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742556"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::setbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 83 · function

```
std::basic_streambuf<charT,traits> * boost::BOOST_REGEX_DETAIL_NS::parser_buf::setbuf(char_type * s,streamsize n)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 83–87

```
85 Вызывает this->setg(s, s, s + n)
86 Возвращает this
```

<a id="sym-1742557"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 91 · function

```
parser_buf<charT,traits>::pos_type boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekoff(off_type off,::std::ios_base::seekdir way,::std::ios_base::openmode which)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 91–131

```
93 Если (which & ::std::ios_base::out)
94   Возвращает pos_type(off_type(-1))
95 Объявляет — std::ptrdiff_t size = this->egptr() - this->eback();
96 Объявляет — std::ptrdiff_t pos = this->gptr() - this->eback();
97 Объявляет — charT* g = this->eback();
98 Выбор ветви — switch(static_cast<std::intmax_t>(way))
100   Ветка ::std::ios_base::beg
101     Если ((off < 0) || (off > size))
102       Возвращает pos_type(off_type(-1))
103     Иначе
104       Вызывает this->setg(g, g + off, g + size)
105     Выходит из ближайшего цикла или switch — break;
106   Ветка ::std::ios_base::end
107     Если ((off < 0) || (off > size))
108       Возвращает pos_type(off_type(-1))
109     Иначе
110       Вызывает this->setg(g, g + size - off, g + size)
111     Выходит из ближайшего цикла или switch — break;
112   Ветка ::std::ios_base::cur
114     Объявляет — std::ptrdiff_t newpos = static_cast<std::ptrdiff_t>(pos + off);
115     Если ((newpos < 0) || (newpos > size))
116       Возвращает pos_type(off_type(-1))
117     Иначе
118       Вызывает this->setg(g, g + newpos, g + size)
119     Выходит из ближайшего цикла или switch — break;
121   Ветка default
121     Операция — ;
123 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
124   Операция — #pragma warning(push)
125   Операция — #pragma warning(disable:4244)
127 Возвращает static_cast<pos_type>(this->gptr() - this->eback())
128 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
129   Операция — #pragma warning(pop)
```

<a id="sym-1742558"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 135 · function

```
parser_buf<charT,traits>::pos_type boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekpos(pos_type sp,::std::ios_base::openmode which)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 135–146

```
137 Если (which & ::std::ios_base::out)
138   Возвращает pos_type(off_type(-1))
139 Объявляет — off_type size = static_cast<off_type>(this->egptr() - this->eback());
140 Объявляет — charT* g = this->eback();
141 Если (off_type(sp) <= size)
143   Вызывает this->setg(g, g + off_type(sp), g + size)
145 Возвращает pos_type(off_type(-1))
```

<a id="sym-1742559"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::cpp_regex_traits_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 155 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::cpp_regex_traits_base(const std::locale & l)
```

AST · строки 155–156

```
156 Операция — (void)imbue(l)
```

<a id="sym-1742560"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 157 · prototype

```
std::locale boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::imbue(const std::locale & l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741170) · [вариант 2](symbols-1743.md#sym-1742563)

<a id="sym-1742561"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 164 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::operator <(const cpp_regex_traits_base & b) const
```

AST · строки 164–175

```
166 Если (m_pctype == b.m_pctype)
168   Если (m_pmessages == b.m_pmessages)
170     Возвращает m_pcollate < b.m_pcollate
172   Возвращает m_pmessages < b.m_pmessages
174 Возвращает m_pctype < b.m_pctype
```

<a id="sym-1742562"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 176 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::operator ==(const cpp_regex_traits_base & b) const
```

AST · строки 176–181

```
178 Возвращает (m_pctype == b.m_pctype) && (m_pmessages == b.m_pmessages) && (m_pcollate == b.m_pcollate)
```

<a id="sym-1742563"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 185 · function

```
std::locale boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::imbue(const std::locale & l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 185–193

```
187 Объявляет — std::locale result(m_locale);
188 Записывает в m_locale значение l
189 Записывает в m_pctype значение &std::use_facet<std::ctype<charT>>(l)
190 Записывает в m_pmessages значение std::has_facet<std::messages<charT> >(l) ? &std::use_facet<std::messages<charT> >(l) : 0
191 Записывает в m_pcollate значение &std::use_facet<std::collate<charT> >(l)
192 Возвращает result
```

<a id="sym-1742564"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 206 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer(const std::locale & l)
```

AST · строки 206–210

```
207 Инициализирует — : cpp_regex_traits_base<charT>(l)
209 Вызывает init()
```

<a id="sym-1742565"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 211 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer(const cpp_regex_traits_base<charT> & b)
```

AST · строки 211–215

```
212 Инициализирует — : cpp_regex_traits_base<charT>(b)
214 Вызывает init()
```

<a id="sym-1742566"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 216 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741177) · [вариант 2](symbols-1742.md#sym-1741234) · [вариант 3](symbols-1743.md#sym-1742570) · [вариант 4](symbols-1743.md#sym-1742620)

Употребления имени в той же области · [строка 240](symbols-1742.md#sym-1741171) · [строка 245](symbols-1742.md#sym-1741172) · [строка 365](symbols-1742.md#sym-1741179) · [строка 370](symbols-1742.md#sym-1741180)

<a id="sym-1742567"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 218 · function

```
regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::syntax_type(charT c) const
```

AST · строки 218–222

```
220 Объявляет — map_iterator_type i = m_char_map.find(c);
221 Возвращает ((i == m_char_map.end()) ? 0 : i->second)
```

<a id="sym-1742568"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 223 · function

```
regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::escape_syntax_type(charT c) const
```

AST · строки 223–233

```
225 Объявляет — map_iterator_type i = m_char_map.find(c);
226 Если (i == m_char_map.end())
228   Если (this->m_pctype->is(std::ctype_base::lower, c))
228     Возвращает regex_constants::escape_type_class
229   Если (this->m_pctype->is(std::ctype_base::upper, c))
229     Возвращает regex_constants::escape_type_not_class
230   Возвращает 0
232 Возвращает i->second
```

<a id="sym-1742569"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::get_default_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 236 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::get_default_message(regex_constants::syntax_type)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741178) · [вариант 2](symbols-1743.md#sym-1742571)

<a id="sym-1742570"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 242 · function

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST с фрагментами · строки 242–303

```
246 Ветка препроцессора — #ifndef __IBMCPP__
247   Объявляет — typename std::messages<charT>::catalog cat = static_cast<std::messages<char>::catalog>(-1);
248   Ветка препроцессора — #else
249     Объявляет — typename std::messages<charT>::catalog cat = reinterpret_cast<std::messages<char>::catalog>(-1);
251 Объявляет — std::string cat_name(cpp_regex_traits<charT>::get_catalog_name());
252 Если ((!cat_name.empty()) && (this->m_pmessages != 0))
254   Записывает в cat значение this->m_pmessages->open( cat_name, this->m_locale)
257   Если ((int)cat < 0)
259     Объявляет — std::string m("Unable to open message catalog: ");
260     Объявляет — std::runtime_error err(m + cat_name);
261     Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
267 Если ((int)cat >= 0)
269   Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
270     Защищённый блок — try
271       Операция — #endif
272       Цикл — for(regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
274         Объявляет — string_type mss = this->m_pmessages->get(cat, 0, i, get_default_message(i));
275         Цикл — for(typename string_type::size_type j = 0; j < mss.size(); ++j)
277           Записывает в m_char_map[mss[j]] значение i
280       Вызывает this->m_pmessages->close(cat)
281       Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
283       Обработчик исключения — catch(...)
285         Если (this->m_pmessages)
286           Вызывает this->m_pmessages->close(cat)
287         Выбрасывает исключение — throw;
291 Иначе
293   Цикл — for(regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
295     Объявляет — const char* ptr = get_default_syntax(i);
296     Цикл с условием — while(ptr && *ptr)
298       Записывает в m_char_map[this->m_pctype->widen(*ptr)] значение i
299       Операция — ++ptr
```

<a id="sym-1742571"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::get_default_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 307 · function

```
cpp_regex_traits_char_layer<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::get_default_message(regex_constants::syntax_type i)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 307–317

```
309 Объявляет — const char* ptr = get_default_syntax(i);
310 Объявляет — string_type result;
311 Цикл с условием — while(ptr && *ptr)
313   Вызывает result.append(1, this->m_pctype->widen(*ptr))
314   Операция — ++ptr
316 Возвращает result
```

<a id="sym-1742572"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 327 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer(const std::locale & l)
```

AST · строки 327–331

```
328 Инициализирует — : cpp_regex_traits_base<char>(l)
330 Вызывает init()
```

<a id="sym-1742573"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 332 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer(const cpp_regex_traits_base<char> & l)
```

AST · строки 332–336

```
333 Инициализирует — : cpp_regex_traits_base<char>(l)
335 Вызывает init()
```

<a id="sym-1742574"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 338 · function

```
regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::syntax_type(char c) const
```

AST · строки 338–341

```
340 Возвращает m_char_map[static_cast<unsigned char>(c)]
```

<a id="sym-1742575"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 342 · function

```
regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::escape_syntax_type(char c) const
```

AST · строки 342–345

```
344 Возвращает m_char_map[static_cast<unsigned char>(c)]
```

<a id="sym-1742576"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 349 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741177) · [вариант 2](symbols-1742.md#sym-1741234) · [вариант 3](symbols-1743.md#sym-1742570) · [вариант 4](symbols-1743.md#sym-1742620)

Употребления имени в той же области · [строка 240](symbols-1742.md#sym-1741171) · [строка 245](symbols-1742.md#sym-1741172) · [строка 365](symbols-1742.md#sym-1741179) · [строка 370](symbols-1742.md#sym-1741180)

<a id="sym-1742577"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::cpp_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 372 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::cpp_regex_traits_implementation(const std::locale & l)
```

AST · строки 372–376

```
373 Инициализирует — : cpp_regex_traits_char_layer<charT>(l)
375 Вызывает init()
```

<a id="sym-1742578"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::cpp_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 377 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::cpp_regex_traits_implementation(const cpp_regex_traits_base<charT> & l)
```

AST · строки 377–381

```
378 Инициализирует — : cpp_regex_traits_char_layer<charT>(l)
380 Вызывает init()
```

<a id="sym-1742579"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 382 · function

```
std::string boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::error_string(regex_constants::error_type n) const
```

AST · строки 382–390

```
384 Если (!m_error_strings.empty())
386   Объявляет — std::map<int, std::string>::const_iterator p = m_error_strings.find(n);
387   Возвращает (p == m_error_strings.end()) ? std::string(get_default_error_string(n)) : p->second
389 Возвращает get_default_error_string(n)
```

<a id="sym-1742580"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 391 · function

```
char_class_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname(const charT * p1,const charT * p2) const
```

AST · строки 391–401

```
393 Объявляет — char_class_type result = lookup_classname_imp(p1, p2);
394 Если (result == 0)
396   Объявляет — string_type temp(p1, p2);
397   Вызывает this->m_pctype->tolower(&*temp.begin(), &*temp.begin() + temp.size())
398   Записывает в result значение lookup_classname_imp(&*temp.begin(), &*temp.begin() + temp.size())
400 Возвращает result
```

<a id="sym-1742581"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 402 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_collatename(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741201) · [вариант 2](symbols-1743.md#sym-1742588)

<a id="sym-1742582"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 403 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform_primary(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741199) · [вариант 2](symbols-1743.md#sym-1742586)

<a id="sym-1742583"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 404 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741200) · [вариант 2](symbols-1743.md#sym-1742587)

<a id="sym-1742584"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 414 · prototype

```
char_class_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname_imp(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741203) · [вариант 2](symbols-1743.md#sym-1742590)

Комментарий исходника

```

helpers:
```

<a id="sym-1742585"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 415 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741202) · [вариант 2](symbols-1743.md#sym-1742589)

Употребления имени в той же области · [строка 435](symbols-1742.md#sym-1741189) · [строка 440](symbols-1742.md#sym-1741190) · [строка 375](symbols-1743.md#sym-1742577) · [строка 380](symbols-1743.md#sym-1742578)

<a id="sym-1742586"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 431 · function

```
cpp_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform_primary(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST с фрагментами · строки 431–507

```
441 Вызывает BOOST_REGEX_ASSERT(*p2 == 0)
442 Объявляет — string_type result;
443 Ветка препроцессора — #if defined(_CPPLIB_VER)
449   Если (*p1 == 0)
451     Возвращает string_type(1, charT(0))
459 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
460   Защищённый блок — try
461     Операция — #endif
466     Выбор ветви — switch(m_collate_type)
468       Ветка sort_C
469       Ветка sort_unknown
472         Вызывает result.assign(p1, p2)
473         Вызывает this->m_pctype->tolower(&*result.begin(), &*result.begin() + result.size())
474         Записывает в result значение this->m_pcollate->transform(&*result.begin(), &*result.begin() + result.size())
475         Выходит из ближайшего цикла или switch — break;
477       Ветка sort_fixed
480         Вызывает result.assign(this->m_pcollate->transform(p1, p2))
481         Вызывает result.erase(this->m_collate_delim)
482         Выходит из ближайшего цикла или switch — break;
484       Ветка sort_delim
486         Вызывает result.assign(this->m_pcollate->transform(p1, p2))
487         Объявляет — std::size_t i;
488         Цикл — for(i = 0; i < result.size(); ++i)
490           Если (result[i] == m_collate_delim)
491             Выходит из ближайшего цикла или switch — break;
493         Вызывает result.erase(i)
494         Выходит из ближайшего цикла или switch — break;
496     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
497     Обработчик исключения — catch(...)
499 Цикл с условием — while((!result.empty()) && (charT(0) == *result.rbegin()))
500   Вызывает result.erase(result.size() - 1)
501 Если (result.empty())
504   Записывает в result значение string_type(1, charT(0))
506 Возвращает result
```

<a id="sym-1742587"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 511 · function

```
cpp_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST с фрагментами · строки 511–577

```
521 Вызывает BOOST_REGEX_ASSERT(*p2 == 0)
527 Объявляет — string_type result, result2;
528 Ветка препроцессора — #if defined(_CPPLIB_VER)
534   Если (*p1 == 0)
536     Возвращает result
539 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
540   Защищённый блок — try
541     Операция — #endif
542     Записывает в result значение this->m_pcollate->transform(p1, p2)
545     Цикл с условием — while((!result.empty()) && (charT(0) == *result.rbegin()))
546       Вызывает result.erase(result.size() - 1)
556     Операция — typedef typename std::make_unsigned<charT>::type uchar_type;
557     Вызывает result2.reserve(result.size() * 2 + 2)
558     Цикл — for(unsigned i = 0; i < result.size(); ++i)
560       Если (static_cast<uchar_type>(result[i]) == (std::numeric_limits<uchar_type>::max)())
562         Вызывает result2.append(1, charT((std::numeric_limits<uchar_type>::max)())).append(1, charT('b'))
564       Иначе
566         Вызывает result2.append(1, static_cast<charT>(1 + static_cast<uchar_type>(result[i]))).append(1, charT('b') - 1)
569     Вызывает BOOST_REGEX_ASSERT(std::find(result2.begin(), result2.end(), charT(0)) == result2.end())
570     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
572     Обработчик исключения — catch(...)
576 Возвращает result2
```

<a id="sym-1742588"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 582 · function

```
cpp_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_collatename(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 582–598

```
584 Операция — typedef typename std::map<string_type, string_type>::const_iterator iter_type;
585 Если (!m_custom_collate_names.empty())
587   Объявляет — iter_type pos = m_custom_collate_names.find(string_type(p1, p2));
588   Если (pos != m_custom_collate_names.end())
589     Возвращает pos->second
591 Объявляет — std::string name(p1, p2);
592 Записывает в name значение lookup_default_collate_name(name)
593 Если (!name.empty())
594   Возвращает string_type(name.begin(), name.end())
595 Если (p2 - p1 == 1)
596   Возвращает string_type(1, *p1)
597 Возвращает string_type()
```

<a id="sym-1742589"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 601 · function

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::init()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 601–682

```
603 Ветка препроцессора — #ifndef __IBMCPP__
604   Объявляет — typename std::messages<charT>::catalog cat = static_cast<std::messages<char>::catalog>(-1);
605   Ветка препроцессора — #else
606     Объявляет — typename std::messages<charT>::catalog cat = reinterpret_cast<std::messages<char>::catalog>(-1);
608 Объявляет — std::string cat_name(cpp_regex_traits<charT>::get_catalog_name());
609 Если ((!cat_name.empty()) && (this->m_pmessages != 0))
611   Записывает в cat значение this->m_pmessages->open( cat_name, this->m_locale)
614   Если ((int)cat < 0)
616     Объявляет — std::string m("Unable to open message catalog: ");
617     Объявляет — std::runtime_error err(m + cat_name);
618     Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
624 Если ((int)cat >= 0)
629   Цикл — for(boost::regex_constants::error_type i = static_cast<boost::regex_constants::error_type>(0); i <= boost::regex_constants::error_unknown; i = static_cast<boost::regex_constants::error_type>(i + 1))
633     Объявляет — const char* p = get_default_error_string(i);
634     Объявляет — string_type default_message;
635     Цикл с условием — while(*p)
637       Вызывает default_message.append(1, this->m_pctype->widen(*p))
638       Операция — ++p
640     Объявляет — string_type s = this->m_pmessages->get(cat, 0, i+200, default_message);
641     Объявляет — std::string result;
642     Цикл — for(std::string::size_type j = 0; j < s.size(); ++j)
644       Вызывает result.append(1, this->m_pctype->narrow(s[j], 0))
646     Записывает в m_error_strings[i] значение result
651   Объявляет — static const char_class_type masks[16] = { static_cast<unsigned_native_mask_type>(std::ctype<charT>::alnum), static_cast<unsigned_native_mask_type>(std::ctype<charT>::alpha), static_cast<unsigned_native_mask_type>(std::ctype<charT>::cntrl), static_cast<unsigned_native_mask_type>(std::ctype<charT>::digit), static_cast<unsigned_native_mask_type>(std::ctype<charT>::graph), cpp_regex_traits_implementation<charT>::mask_horizontal, static_cast<unsigned_native_mask_type>(std::ctype<charT>::lower), static_cast<unsigned_native_mask_type>(std::ctype<charT>::print), static_cast<unsigned_native_mask_type>(std::ctype<charT>::punct), static_cast<unsigned_native_mask_type>(std::ctype<charT>::space), static_cast<unsigned_native_mask_type>(std::ctype<charT>::upper), cpp_regex_traits_implementation<charT>::mask_vertical, static_cast<unsigned_native_mask_type>(std::ctype<charT>::xdigit), cpp_regex_traits_implementation<charT>::mask_blank, cpp_regex_traits_implementation<charT>::mask_word, cpp_regex_traits_implementation<charT>::mask_unicode, };
670   Объявляет — static const string_type null_string;
671   Цикл — for(unsigned int j = 0; j <= 13; ++j)
673     Объявляет — string_type s(this->m_pmessages->get(cat, 0, j+300, null_string));
674     Если (!s.empty())
675       Записывает в this->m_custom_class_names[s] значение masks[j]
681 Записывает в m_collate_type значение BOOST_REGEX_DETAIL_NS::find_sort_syntax(this, &m_collate_delim)
```

<a id="sym-1742590"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 686 · function

```
cpp_regex_traits_implementation<charT>::char_class_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname_imp(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 686–723

```
688 Объявляет — static const char_class_type masks[22] = { 0, static_cast<unsigned_native_mask_type>(std::ctype<char>::alnum), static_cast<unsigned_native_mask_type>(std::ctype<char>::alpha), cpp_regex_traits_implementation<charT>::mask_blank, static_cast<unsigned_native_mask_type>(std::ctype<char>::cntrl), static_cast<unsigned_native_mask_type>(std::ctype<char>::digit), static_cast<unsigned_native_mask_type>(std::ctype<char>::digit), static_cast<unsigned_native_mask_type>(std::ctype<char>::graph), cpp_regex_traits_implementation<charT>::mask_horizontal, static_cast<unsigned_native_mask_type>(std::ctype<char>::lower), static_cast<unsigned_native_mask_type>(std::ctype<char>::lower), static_cast<unsigned_native_mask_type>(std::ctype<char>::print), static_cast<unsigned_native_mask_type>(std::ctype<char>::punct), static_cast<unsigned_native_mask_type>(std::ctype<char>::space), static_cast<unsigned_native_mask_type>(std::ctype<char>::space), static_cast<unsigned_native_mask_type>(std::ctype<char>::upper), cpp_regex_traits_implementation<charT>::mask_unicode, static_cast<unsigned_native_mask_type>(std::ctype<char>::upper), cpp_regex_traits_implementation<charT>::mask_vertical, static_cast<unsigned_native_mask_type>(std::ctype<char>::alnum) | cpp_regex_traits_implementation<charT>::mask_word, static_cast<unsigned_native_mask_type>(std::ctype<char>::alnum) | cpp_regex_traits_implementation<charT>::mask_word, static_cast<unsigned_native_mask_type>(std::ctype<char>::xdigit), };
713 Если (!m_custom_class_names.empty())
715   Операция — typedef typename std::map<std::basic_string<charT>, char_class_type>::const_iterator map_iter;
716   Объявляет — map_iter pos = m_custom_class_names.find(string_type(p1, p2));
717   Если (pos != m_custom_class_names.end())
718     Возвращает pos->second
720 Объявляет — std::size_t state_id = 1 + BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
721 Вызывает BOOST_REGEX_ASSERT(state_id < sizeof(masks) / sizeof(masks[0]))
722 Возвращает masks[state_id]
```

<a id="sym-1742591"></a>

## boost::BOOST_REGEX_DETAIL_NS::create_cpp_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 726 · function

```
std::shared_ptr<const cpp_regex_traits_implementation<charT>> boost::BOOST_REGEX_DETAIL_NS::create_cpp_regex_traits(const std::locale & l)
```

AST · строки 726–730

```
728 Объявляет — cpp_regex_traits_base<charT> key(l);
729 Возвращает ::boost::object_cache<cpp_regex_traits_base<charT>, cpp_regex_traits_implementation<charT> >::get(key, 5)
```

<a id="sym-1742592"></a>

## boost::cpp_regex_traits::cpp_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 748 · function

```
boost::cpp_regex_traits::cpp_regex_traits()
```

AST · строки 748–750

```
749 Инициализирует — : m_pimpl(BOOST_REGEX_DETAIL_NS::create_cpp_regex_traits<charT>(std::locale()))
750 Пустое тело функции.
```

<a id="sym-1742593"></a>

## boost::cpp_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 751 · function

```
size_type boost::cpp_regex_traits::length(const char_type * p)
```

AST · строки 751–754

```
753 Возвращает std::char_traits<charT>::length(p)
```

<a id="sym-1742594"></a>

## boost::cpp_regex_traits::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 755 · function

```
regex_constants::syntax_type boost::cpp_regex_traits::syntax_type(charT c) const
```

Возвращает результат m_pimpl->syntax_type с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает m_pimpl->syntax_type(c)
```

<a id="sym-1742595"></a>

## boost::cpp_regex_traits::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 759 · function

```
regex_constants::escape_syntax_type boost::cpp_regex_traits::escape_syntax_type(charT c) const
```

Возвращает результат m_pimpl->escape_syntax_type с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает m_pimpl->escape_syntax_type(c)
```

<a id="sym-1742596"></a>

## boost::cpp_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 763 · function

```
charT boost::cpp_regex_traits::translate(charT c) const
```

AST · строки 763–766

```
765 Возвращает c
```

<a id="sym-1742597"></a>

## boost::cpp_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 767 · function

```
charT boost::cpp_regex_traits::translate_nocase(charT c) const
```

Возвращает результат m_pimpl->m_pctype->tolower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает m_pimpl->m_pctype->tolower(c)
```

<a id="sym-1742598"></a>

## boost::cpp_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 771 · function

```
charT boost::cpp_regex_traits::translate(charT c,bool icase) const
```

AST · строки 771–774

```
773 Возвращает icase ? m_pimpl->m_pctype->tolower(c) : c
```

<a id="sym-1742599"></a>

## boost::cpp_regex_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 775 · function

```
charT boost::cpp_regex_traits::tolower(charT c) const
```

Возвращает результат m_pimpl->m_pctype->tolower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–778

```
777 Возвращает m_pimpl->m_pctype->tolower(c)
```

<a id="sym-1742600"></a>

## boost::cpp_regex_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 779 · function

```
charT boost::cpp_regex_traits::toupper(charT c) const
```

Возвращает результат m_pimpl->m_pctype->toupper с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает m_pimpl->m_pctype->toupper(c)
```

<a id="sym-1742601"></a>

## boost::cpp_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 783 · function

```
string_type boost::cpp_regex_traits::transform(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->transform с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает m_pimpl->transform(p1, p2)
```

<a id="sym-1742602"></a>

## boost::cpp_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 787 · function

```
string_type boost::cpp_regex_traits::transform_primary(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->transform_primary с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает m_pimpl->transform_primary(p1, p2)
```

<a id="sym-1742603"></a>

## boost::cpp_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 791 · function

```
char_class_type boost::cpp_regex_traits::lookup_classname(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->lookup_classname с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает m_pimpl->lookup_classname(p1, p2)
```

<a id="sym-1742604"></a>

## boost::cpp_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 795 · function

```
string_type boost::cpp_regex_traits::lookup_collatename(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->lookup_collatename с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает m_pimpl->lookup_collatename(p1, p2)
```

<a id="sym-1742605"></a>

## boost::cpp_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 799 · function

```
bool boost::cpp_regex_traits::isctype(charT c,char_class_type f) const
```

AST с фрагментами · строки 799–848

```
801 Операция — typedef typename std::ctype<charT>::mask ctype_mask;
803 Объявляет — static const ctype_mask mask_base = static_cast<ctype_mask>( std::ctype<charT>::alnum | std::ctype<charT>::alpha | std::ctype<charT>::cntrl | std::ctype<charT>::digit | std::ctype<charT>::graph | std::ctype<charT>::lower | std::ctype<charT>::print | std::ctype<charT>::punct | std::ctype<charT>::space | std::ctype<charT>::upper | std::ctype<charT>::xdigit);
817 Если ((f & mask_base) && (m_pimpl->m_pctype->is( static_cast<ctype_mask>(f & mask_base), c)))
820   Возвращает true
821 Иначе
821   Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_unicode) && BOOST_REGEX_DETAIL_NS::is_extended(c))
822     Возвращает true
823   Иначе
823     Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_word) && (c == '_'))
824       Возвращает true
825     Иначе
825       Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_blank) && m_pimpl->m_pctype->is(std::ctype<charT>::space, c) && !BOOST_REGEX_DETAIL_NS::is_separator(c))
828         Возвращает true
829       Иначе
829         Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_vertical) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == '\v')))
831           Возвращает true
832         Иначе
832           Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_horizontal) && this->isctype(c, std::ctype<charT>::space) && !this->isctype(c, BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_vertical))
834             Возвращает true
835 Ветка препроцессора — #ifdef __CYGWIN__
839   Объявляет — else if((f & std::ctype<charT>::xdigit) == std::ctype<charT>::xdigit)
841   Если ((c >= 'a') && (c <= 'f'))
842     Возвращает true
843   Если ((c >= 'A') && (c <= 'F'))
844     Возвращает true
847 Возвращает false
```

<a id="sym-1742606"></a>

## boost::cpp_regex_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 849 · prototype

```
std::intmax_t boost::cpp_regex_traits::toi(const charT * & p1,const charT * p2,int radix) const
```

[Разбор связанной реализации](symbols-1743.md#sym-1742615)

<a id="sym-1742607"></a>

## boost::cpp_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 850 · function

```
int boost::cpp_regex_traits::value(charT c,int radix) const
```

AST · строки 850–854

```
852 Объявляет — const charT* pc = &c;
853 Возвращает (int)toi(pc, pc + 1, radix)
```

<a id="sym-1742608"></a>

## boost::cpp_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 855 · function

```
locale_type boost::cpp_regex_traits::imbue(locale_type l)
```

AST · строки 855–860

```
857 Объявляет — std::locale result(getloc());
858 Записывает в m_pimpl значение BOOST_REGEX_DETAIL_NS::create_cpp_regex_traits<charT>(l)
859 Возвращает result
```

<a id="sym-1742609"></a>

## boost::cpp_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 861 · function

```
locale_type boost::cpp_regex_traits::getloc() const
```

AST · строки 861–864

```
863 Возвращает m_pimpl->m_locale
```

<a id="sym-1742610"></a>

## boost::cpp_regex_traits::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 865 · function

```
std::string boost::cpp_regex_traits::error_string(regex_constants::error_type n) const
```

Возвращает результат m_pimpl->error_string с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 865–868

```
867 Возвращает m_pimpl->error_string(n)
```

<a id="sym-1742611"></a>

## boost::cpp_regex_traits::catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 874 · prototype

```
std::string boost::cpp_regex_traits::catalog_name(const std::string & name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741230) · [вариант 2](symbols-1743.md#sym-1742616)

Комментарий исходника

```

extension:
set the name of the message catalog in use (defaults to "boost_regex").
```

<a id="sym-1742612"></a>

## boost::cpp_regex_traits::get_catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 875 · prototype

```
std::string boost::cpp_regex_traits::get_catalog_name()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741232) · [вариант 2](symbols-1743.md#sym-1742618)

<a id="sym-1742613"></a>

## boost::cpp_regex_traits::get_catalog_name_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 882 · prototype

```
std::string & boost::cpp_regex_traits::get_catalog_name_inst()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741231) · [вариант 2](symbols-1743.md#sym-1742617)

Комментарий исходника

```

catalog name handler:
```

<a id="sym-1742614"></a>

## boost::cpp_regex_traits::get_mutex_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 885 · prototype

```
std::mutex & boost::cpp_regex_traits::get_mutex_inst()
```

[Разбор связанной реализации](symbols-1743.md#sym-1742619)

<a id="sym-1742615"></a>

## boost::cpp_regex_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 891 · function

```
std::intmax_t boost::cpp_regex_traits::toi(const charT * & first,const charT * last,int radix) const
```

AST · строки 891–912

```
893 Объявляет — BOOST_REGEX_DETAIL_NS::parser_buf<charT> sbuf;
894 Объявляет — std::basic_istream<charT> is(&sbuf);
897 Записывает в last значение std::find(first, last, std::use_facet<std::numpunct<charT>>(is.getloc()).thousands_sep())
899 Вызывает sbuf.pubsetbuf(const_cast<charT*>(static_cast<const charT*>(first)), static_cast<std::streamsize>(last-first))
900 Вызывает is.clear()
901 Если (std::abs(radix) == 16)
901   Операция — is >> std::hex
902 Иначе
902   Если (std::abs(radix) == 8)
902     Операция — is >> std::oct
903   Иначе
903     Операция — is >> std::dec
904 Объявляет — std::intmax_t val;
905 Если (is >> val)
907   Записывает в first значение first + ((last - first) - sbuf.in_avail())
908   Возвращает val
910 Иначе
911   Возвращает -1
```

<a id="sym-1742616"></a>

## boost::cpp_regex_traits::catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 915 · function

```
std::string boost::cpp_regex_traits::catalog_name(const std::string & name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 915–923

```
917 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
918   Объявляет — std::lock_guard<std::mutex> lk(get_mutex_inst());
920 Объявляет — std::string result(get_catalog_name_inst());
921 Записывает в get_catalog_name_inst() значение name
922 Возвращает result
```

<a id="sym-1742617"></a>

## boost::cpp_regex_traits::get_catalog_name_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 926 · function

```
std::string & boost::cpp_regex_traits::get_catalog_name_inst()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

Границы Ctags · строки 926–930

```
928 Объявляет — static std::string s_name;
929 Возвращает s_name
```

<a id="sym-1742618"></a>

## boost::cpp_regex_traits::get_catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 933 · function

```
std::string boost::cpp_regex_traits::get_catalog_name()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST · строки 933–940

```
935 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
936   Объявляет — std::lock_guard<std::mutex> lk(get_mutex_inst());
938 Объявляет — std::string result(get_catalog_name_inst());
939 Возвращает result
```

<a id="sym-1742619"></a>

## boost::cpp_regex_traits::get_mutex_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 944 · function

```
std::mutex & boost::cpp_regex_traits::get_mutex_inst()
```

Границы Ctags · строки 944–948

```
946 Объявляет — static std::mutex s_mutex;
947 Возвращает s_mutex
```

<a id="sym-1742620"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cpp_regex_traits.hpp, строка 953 · function

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
```

AST с фрагментами · строки 953–1028

```
957 Вызывает std::memset(m_char_map, 0, sizeof(m_char_map))
958 Ветка препроцессора — #ifndef __IBMCPP__
959   Объявляет — std::messages<char>::catalog cat = static_cast<std::messages<char>::catalog>(-1);
960   Ветка препроцессора — #else
961     Объявляет — std::messages<char>::catalog cat = reinterpret_cast<std::messages<char>::catalog>(-1);
963 Объявляет — std::string cat_name(cpp_regex_traits<char>::get_catalog_name());
964 Если ((!cat_name.empty()) && (m_pmessages != 0))
966   Записывает в cat значение this->m_pmessages->open( cat_name, this->m_locale)
969   Если ((int)cat < 0)
971     Объявляет — std::string m("Unable to open message catalog: ");
972     Объявляет — std::runtime_error err(m + cat_name);
973     Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
979 Если ((int)cat >= 0)
981   Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
982     Защищённый блок — try
983       Операция — #endif
984       Цикл — for (regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
986         Объявляет — string_type mss = this->m_pmessages->get(cat, 0, i, get_default_syntax(i));
987         Цикл — for (string_type::size_type j = 0; j < mss.size(); ++j)
989           Записывает в m_char_map[static_cast<unsigned char>(mss[j])] значение i
992       Вызывает this->m_pmessages->close(cat)
993       Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
995       Обработчик исключения — catch (...)
997         Вызывает this->m_pmessages->close(cat)
998         Выбрасывает исключение — throw;
1002 Иначе
1004   Цикл — for (regex_constants::syntax_type j = 1; j < regex_constants::syntax_max; ++j)
1006     Объявляет — const char* ptr = get_default_syntax(j);
1007     Цикл с условием — while (ptr && *ptr)
1009       Записывает в m_char_map[static_cast<unsigned char>(*ptr)] значение j
1010       Операция — ++ptr
1017 Объявляет — unsigned char i = 'A';
1018 Тело цикла — do
1020   Если (m_char_map[i] == 0)
1022     Если (this->m_pctype->is(std::ctype_base::lower, i))
1023       Записывает в m_char_map[i] значение regex_constants::escape_type_class
1024     Иначе
1024       Если (this->m_pctype->is(std::ctype_base::upper, i))
1025         Записывает в m_char_map[i] значение regex_constants::escape_type_not_class
1018 Условие продолжения — (0xFF != i++)
```

<a id="sym-1742621"></a>

## boost::regcompA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cregex.hpp, строка 163 · prototype

```
BOOST_REGEX_DECL int BOOST_REGEX_CCALL boost::regcompA(regex_tA *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742622"></a>

## boost::regerrorA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cregex.hpp, строка 164 · prototype

```
BOOST_REGEX_DECL regsize_t BOOST_REGEX_CCALL boost::regerrorA(int,const regex_tA *,char *,regsize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742623"></a>

## boost::regexecA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cregex.hpp, строка 165 · prototype

```
BOOST_REGEX_DECL int BOOST_REGEX_CCALL boost::regexecA(const regex_tA *,const char *,regsize_t,regmatch_t *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742624"></a>

## boost::regfreeA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cregex.hpp, строка 166 · prototype

```
BOOST_REGEX_DECL void BOOST_REGEX_CCALL boost::regfreeA(regex_tA *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742625"></a>

## boost::regcompW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cregex.hpp, строка 169 · prototype

```
BOOST_REGEX_DECL int BOOST_REGEX_CCALL boost::regcompW(regex_tW *,const wchar_t *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742626"></a>

## boost::regerrorW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cregex.hpp, строка 170 · prototype

```
BOOST_REGEX_DECL regsize_t BOOST_REGEX_CCALL boost::regerrorW(int,const regex_tW *,wchar_t *,regsize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742627"></a>

## boost::regexecW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cregex.hpp, строка 171 · prototype

```
BOOST_REGEX_DECL int BOOST_REGEX_CCALL boost::regexecW(const regex_tW *,const wchar_t *,regsize_t,regmatch_t *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742628"></a>

## boost::regfreeW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/cregex.hpp, строка 172 · prototype

```
BOOST_REGEX_DECL void BOOST_REGEX_CCALL boost::regfreeW(regex_tW *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742629"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::icu_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 50 · function

```
boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::icu_regex_traits_implementation(const U_NAMESPACE_QUALIFIER Locale & l)
```

AST с фрагментами · строки 50–63

```
51 Инициализирует — : m_locale(l)
53 Объявляет — UErrorCode success = U_ZERO_ERROR;
54 Вызывает m_collator.reset(U_NAMESPACE_QUALIFIER Collator::createInstance(l, success))
55 Если (U_SUCCESS(success) == 0)
56   Вызывает init_error()
57 Вызывает m_collator->setStrength(U_NAMESPACE_QUALIFIER Collator::IDENTICAL)
58 Записывает в success значение U_ZERO_ERROR
59 Вызывает m_primary_collator.reset(U_NAMESPACE_QUALIFIER Collator::createInstance(l, success))
60 Если (U_SUCCESS(success) == 0)
61   Вызывает init_error()
62 Вызывает m_primary_collator->setStrength(U_NAMESPACE_QUALIFIER Collator::PRIMARY)
```

<a id="sym-1742630"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 64 · function

```
U_NAMESPACE_QUALIFIER Locale boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::getloc() const
```

AST · строки 64–67

```
66 Возвращает m_locale
```

<a id="sym-1742631"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::do_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 68 · function

```
string_type boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::do_transform(const char_type * p1,const char_type * p2,const U_NAMESPACE_QUALIFIER Collator * pcoll) const
```

AST · строки 68–94

```
71 Операция — typedef u32_to_u16_iterator<const char_type*, ::UChar> itt;
72 Объявляет — itt i(p1), j(p2);
73 Объявляет — std::vector< ::UChar> t(i, j);
74 Объявляет — std::uint8_t result[100];
75 Объявляет — std::int32_t len;
76 Если (!t.empty())
77   Записывает в len значение pcoll->getSortKey(&*t.begin(), static_cast<std::int32_t>(t.size()), result, sizeof(result))
78 Иначе
79   Записывает в len значение pcoll->getSortKey(static_cast<UChar const*>(0), static_cast<std::int32_t>(0), result, sizeof(result))
80 Если (std::size_t(len) > sizeof(result))
82   Объявляет — std::unique_ptr< std::uint8_t[]> presult(new ::uint8_t[len + 1]);
83   Если (!t.empty())
84     Записывает в len значение pcoll->getSortKey(&*t.begin(), static_cast<std::int32_t>(t.size()), presult.get(), len + 1)
85   Иначе
86     Записывает в len значение pcoll->getSortKey(static_cast<UChar const*>(0), static_cast<std::int32_t>(0), presult.get(), len + 1)
87   Если ((0 == presult[len - 1]) && (len > 1))
88     Операция — --len
89   Возвращает string_type(presult.get(), presult.get() + len)
91 Если ((0 == result[len - 1]) && (len > 1))
92   Операция — --len
93 Возвращает string_type(result, result + len)
```

<a id="sym-1742632"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 95 · function

```
string_type boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::transform(const char_type * p1,const char_type * p2) const
```

AST · строки 95–98

```
97 Возвращает do_transform(p1, p2, m_collator.get())
```

<a id="sym-1742633"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 99 · function

```
string_type boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::transform_primary(const char_type * p1,const char_type * p2) const
```

AST · строки 99–102

```
101 Возвращает do_transform(p1, p2, m_primary_collator.get())
```

<a id="sym-1742634"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::init_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 104 · function

```
void boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::init_error()
```

AST · строки 104–112

```
106 Объявляет — std::runtime_error e("Could not initialize ICU resources");
107 Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
108   Вызывает boost::throw_exception(e)
109   Ветка препроцессора — #else
110     Выбрасывает исключение — throw e;
```

<a id="sym-1742635"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_icu_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 117 · function

```
std::shared_ptr<icu_regex_traits_implementation> boost::BOOST_REGEX_DETAIL_NS::get_icu_regex_traits_implementation(const U_NAMESPACE_QUALIFIER Locale & loc)
```

AST · строки 117–120

```
119 Возвращает std::shared_ptr<icu_regex_traits_implementation>(new icu_regex_traits_implementation(loc))
```

<a id="sym-1742636"></a>

## boost::icu_regex_traits::icu_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 135 · function

```
boost::icu_regex_traits::icu_regex_traits()
```

AST · строки 135–138

```
136 Инициализирует — : m_pimpl(BOOST_REGEX_DETAIL_NS::get_icu_regex_traits_implementation(U_NAMESPACE_QUALIFIER Locale()))
137 Пустое тело функции.
```

<a id="sym-1742637"></a>

## boost::icu_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 139 · function

```
size_type boost::icu_regex_traits::length(const char_type * p)
```

AST · строки 139–148

```
141 Объявляет — size_type result = 0;
142 Цикл с условием — while (*p)
144   Операция — ++p
145   Операция — ++result
147 Возвращает result
```

<a id="sym-1742638"></a>

## boost::icu_regex_traits::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 150 · function

```
::boost::regex_constants::syntax_type boost::icu_regex_traits::syntax_type(char_type c) const
```

AST · строки 150–153

```
152 Возвращает ((c < 0x7f) && (c > 0)) ? BOOST_REGEX_DETAIL_NS::get_default_syntax_type(static_cast<char>(c)) : regex_constants::syntax_char
```

<a id="sym-1742639"></a>

## boost::icu_regex_traits::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 154 · function

```
::boost::regex_constants::escape_syntax_type boost::icu_regex_traits::escape_syntax_type(char_type c) const
```

AST · строки 154–157

```
156 Возвращает ((c < 0x7f) && (c > 0)) ? BOOST_REGEX_DETAIL_NS::get_default_escape_syntax_type(static_cast<char>(c)) : regex_constants::syntax_char
```

<a id="sym-1742640"></a>

## boost::icu_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 158 · function

```
char_type boost::icu_regex_traits::translate(char_type c) const
```

AST · строки 158–161

```
160 Возвращает c
```

<a id="sym-1742641"></a>

## boost::icu_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 162 · function

```
char_type boost::icu_regex_traits::translate_nocase(char_type c) const
```

AST · строки 162–165

```
164 Возвращает ::u_foldCase(c, U_FOLD_CASE_DEFAULT)
```

<a id="sym-1742642"></a>

## boost::icu_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 166 · function

```
char_type boost::icu_regex_traits::translate(char_type c,bool icase) const
```

AST · строки 166–169

```
168 Возвращает icase ? translate_nocase(c) : translate(c)
```

<a id="sym-1742643"></a>

## boost::icu_regex_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 170 · function

```
char_type boost::icu_regex_traits::tolower(char_type c) const
```

AST · строки 170–173

```
172 Возвращает ::u_tolower(c)
```

<a id="sym-1742644"></a>

## boost::icu_regex_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 174 · function

```
char_type boost::icu_regex_traits::toupper(char_type c) const
```

AST · строки 174–177

```
176 Возвращает ::u_toupper(c)
```

<a id="sym-1742645"></a>

## boost::icu_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 178 · function

```
string_type boost::icu_regex_traits::transform(const char_type * p1,const char_type * p2) const
```

Возвращает результат m_pimpl->transform с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает m_pimpl->transform(p1, p2)
```

<a id="sym-1742646"></a>

## boost::icu_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 182 · function

```
string_type boost::icu_regex_traits::transform_primary(const char_type * p1,const char_type * p2) const
```

Возвращает результат m_pimpl->transform_primary с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает m_pimpl->transform_primary(p1, p2)
```

<a id="sym-1742647"></a>

## boost::icu_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 186 · function

```
char_class_type boost::icu_regex_traits::lookup_classname(const char_type * p1,const char_type * p2) const
```

AST · строки 186–257

```
188 Объявляет — constexpr char_class_type mask_blank = char_class_type(1) << offset_blank;
189 Объявляет — constexpr char_class_type mask_space = char_class_type(1) << offset_space;
190 Объявляет — constexpr char_class_type mask_xdigit = char_class_type(1) << offset_xdigit;
191 Объявляет — constexpr char_class_type mask_underscore = char_class_type(1) << offset_underscore;
192 Объявляет — constexpr char_class_type mask_unicode = char_class_type(1) << offset_unicode;
195 Объявляет — constexpr char_class_type mask_horizontal = char_class_type(1) << offset_horizontal;
196 Объявляет — constexpr char_class_type mask_vertical = char_class_type(1) << offset_vertical;
198 Объявляет — static const char_class_type masks[] = { 0, U_GC_L_MASK | U_GC_ND_MASK, U_GC_L_MASK, mask_blank, U_GC_CC_MASK | U_GC_CF_MASK | U_GC_ZL_MASK | U_GC_ZP_MASK, U_GC_ND_MASK, U_GC_ND_MASK, (0x3FFFFFFFu) & ~(U_GC_CC_MASK | U_GC_CF_MASK | U_GC_CS_MASK | U_GC_CN_MASK | U_GC_Z_MASK), mask_horizontal, U_GC_LL_MASK, U_GC_LL_MASK, ~(U_GC_C_MASK), U_GC_P_MASK, char_class_type(U_GC_Z_MASK) | mask_space, char_class_type(U_GC_Z_MASK) | mask_space, U_GC_LU_MASK, mask_unicode, U_GC_LU_MASK, mask_vertical, char_class_type(U_GC_L_MASK | U_GC_ND_MASK | U_GC_MN_MASK) | mask_underscore, char_class_type(U_GC_L_MASK | U_GC_ND_MASK | U_GC_MN_MASK) | mask_underscore, char_class_type(U_GC_ND_MASK) | mask_xdigit, };
224 Объявляет — int idx = ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
225 Если (idx >= 0)
226   Возвращает masks[idx + 1]
227 Объявляет — char_class_type result = lookup_icu_mask(p1, p2);
228 Если (result != 0)
229   Возвращает result
231 Если (idx < 0)
233   Объявляет — string_type s(p1, p2);
234   Объявляет — string_type::size_type i = 0;
235   Цикл с условием — while (i < s.size())
237     Записывает в s[i] значение static_cast<char>((::u_tolower)(s[i]))
238     Если (::u_isspace(s[i]) || (s[i] == '-') || (s[i] == '_'))
239       Вызывает s.erase(s.begin() + i, s.begin() + i + 1)
240     Иначе
242       Записывает в s[i] значение static_cast<char>((::u_tolower)(s[i]))
243       Операция — ++i
246   Если (!s.empty())
247     Записывает в idx значение ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(&*s.begin(), &*s.begin() + s.size())
248   Если (idx >= 0)
249     Возвращает masks[idx + 1]
250   Если (!s.empty())
251     Записывает в result значение lookup_icu_mask(&*s.begin(), &*s.begin() + s.size())
252   Если (result != 0)
253     Возвращает result
255 Вызывает BOOST_REGEX_ASSERT(std::size_t(idx + 1) < sizeof(masks) / sizeof(masks[0]))
256 Возвращает masks[idx + 1]
```

<a id="sym-1742648"></a>

## boost::icu_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 258 · function

```
string_type boost::icu_regex_traits::lookup_collatename(const char_type * p1,const char_type * p2) const
```

AST · строки 258–287

```
260 Объявляет — string_type result;
261 Если (std::find_if(p1, p2, std::bind(std::greater< ::UChar32>(), std::placeholders::_1, 0x7f)) == p2)
263   Объявляет — std::string s(p1, p2);
265   Объявляет — UErrorCode err = U_ZERO_ERROR;
266   Объявляет — UChar32 c = ::u_charFromName(U_UNICODE_CHAR_NAME, s.c_str(), &err);
267   Если (U_SUCCESS(err))
269     Вызывает result.push_back(c)
270     Возвращает result
273   Записывает в err значение U_ZERO_ERROR
274   Записывает в c значение ::u_charFromName(U_EXTENDED_CHAR_NAME, s.c_str(), &err)
275   Если (U_SUCCESS(err))
277     Вызывает result.push_back(c)
278     Возвращает result
281   Записывает в s значение ::boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name(s)
282   Вызывает result.assign(s.begin(), s.end())
284 Если (result.empty() && (p2 - p1 == 1))
285   Вызывает result.push_back(*p1)
286 Возвращает result
```

<a id="sym-1742649"></a>

## boost::icu_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 288 · function

```
bool boost::icu_regex_traits::isctype(char_type c,char_class_type f) const
```

AST · строки 288–324

```
290 Объявляет — constexpr char_class_type mask_blank = char_class_type(1) << offset_blank;
291 Объявляет — constexpr char_class_type mask_space = char_class_type(1) << offset_space;
292 Объявляет — constexpr char_class_type mask_xdigit = char_class_type(1) << offset_xdigit;
293 Объявляет — constexpr char_class_type mask_underscore = char_class_type(1) << offset_underscore;
294 Объявляет — constexpr char_class_type mask_unicode = char_class_type(1) << offset_unicode;
295 Объявляет — constexpr char_class_type mask_any = char_class_type(1) << offset_any;
296 Объявляет — constexpr char_class_type mask_ascii = char_class_type(1) << offset_ascii;
297 Объявляет — constexpr char_class_type mask_horizontal = char_class_type(1) << offset_horizontal;
298 Объявляет — constexpr char_class_type mask_vertical = char_class_type(1) << offset_vertical;
301 Объявляет — char_class_type m = char_class_type(static_cast<char_class_type>(1) << u_charType(c));
302 Если ((m & f) != 0)
303   Возвращает true
305 Если (((f & mask_blank) != 0) && u_isblank(c))
306   Возвращает true
307 Если (((f & mask_space) != 0) && u_isspace(c))
308   Возвращает true
309 Если (((f & mask_xdigit) != 0) && (u_digit(c, 16) >= 0))
310   Возвращает true
311 Если (((f & mask_unicode) != 0) && (c >= 0x100))
312   Возвращает true
313 Если (((f & mask_underscore) != 0) && (c == '_'))
314   Возвращает true
315 Если (((f & mask_any) != 0) && (c <= 0x10FFFF))
316   Возвращает true
317 Если (((f & mask_ascii) != 0) && (c <= 0x7F))
318   Возвращает true
319 Если (((f & mask_vertical) != 0) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == static_cast<char_type>('\v')) || (m == U_GC_ZL_MASK) || (m == U_GC_ZP_MASK)))
320   Возвращает true
321 Если (((f & mask_horizontal) != 0) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) && u_isspace(c) && (c != static_cast<char_type>('\v')))
322   Возвращает true
323 Возвращает false
```

<a id="sym-1742650"></a>

## boost::icu_regex_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 325 · function

```
std::intmax_t boost::icu_regex_traits::toi(const char_type * & p1,const char_type * p2,int radix) const
```

Возвращает результат BOOST_REGEX_DETAIL_NS::global_toi с аргументами p1, p2, radix, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает BOOST_REGEX_DETAIL_NS::global_toi(p1, p2, radix, *this)
```

<a id="sym-1742651"></a>

## boost::icu_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 329 · function

```
int boost::icu_regex_traits::value(char_type c,int radix) const
```

AST · строки 329–332

```
331 Возвращает u_digit(c, static_cast< std::int8_t>(radix))
```

<a id="sym-1742652"></a>

## boost::icu_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 333 · function

```
locale_type boost::icu_regex_traits::imbue(locale_type l)
```

AST · строки 333–338

```
335 Объявляет — locale_type result(m_pimpl->getloc());
336 Записывает в m_pimpl значение BOOST_REGEX_DETAIL_NS::get_icu_regex_traits_implementation(l)
337 Возвращает result
```

<a id="sym-1742653"></a>

## boost::icu_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 339 · function

```
locale_type boost::icu_regex_traits::getloc() const
```

Возвращает результат locale_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает locale_type()
```

<a id="sym-1742654"></a>

## boost::icu_regex_traits::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 343 · function

```
std::string boost::icu_regex_traits::error_string(::boost::regex_constants::error_type n) const
```

Возвращает результат BOOST_REGEX_DETAIL_NS::get_default_error_string с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает BOOST_REGEX_DETAIL_NS::get_default_error_string(n)
```

<a id="sym-1742655"></a>

## boost::icu_regex_traits::icu_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 348 · prototype

```
boost::icu_regex_traits::icu_regex_traits(const icu_regex_traits &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742656"></a>

## boost::icu_regex_traits::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 349 · prototype

```
icu_regex_traits & boost::icu_regex_traits::operator =(const icu_regex_traits &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1742657"></a>

## boost::icu_regex_traits::lookup_icu_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 366 · function

```
char_class_type boost::icu_regex_traits::lookup_icu_mask(const::UChar32 * p1,const::UChar32 * p2)
```

AST · строки 366–630

```
373 Объявляет — constexpr char_class_type mask_any = char_class_type(1) << offset_any;
374 Объявляет — constexpr char_class_type mask_ascii = char_class_type(1) << offset_ascii;
378 Объявляет — static const ::UChar32 prop_name_table[] = { /* any */ 'a', 'n', 'y', /* ascii */ 'a', 's', 'c', 'i', 'i', /* assigned */ 'a', 's', 's', 'i', 'g', 'n', 'e', 'd', /* c* */ 'c', '*', /* cc */ 'c', 'c', /* cf */ 'c', 'f', /* closepunctuation */ 'c', 'l', 'o', 's', 'e', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* cn */ 'c', 'n', /* co */ 'c', 'o', /* connectorpunctuation */ 'c', 'o', 'n', 'n', 'e', 'c', 't', 'o', 'r', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* control */ 'c', 'o', 'n', 't', 'r', 'o', 'l', /* cs */ 'c', 's', /* currencysymbol */ 'c', 'u', 'r', 'r', 'e', 'n', 'c', 'y', 's', 'y', 'm', 'b', 'o', 'l', /* dashpunctuation */ 'd', 'a', 's', 'h', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* decimaldigitnumber */ 'd', 'e', 'c', 'i', 'm', 'a', 'l', 'd', 'i', 'g', 'i', 't', 'n', 'u', 'm', 'b', 'e', 'r', /* enclosingmark */ 'e', 'n', 'c', 'l', 'o', 's', 'i', 'n', 'g', 'm', 'a', 'r', 'k', /* finalpunctuation */ 'f', 'i', 'n', 'a', 'l', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* format */ 'f', 'o', 'r', 'm', 'a', 't', /* initialpunctuation */ 'i', 'n', 'i', 't', 'i', 'a', 'l', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* l* */ 'l', '*', /* letter */ 'l', 'e', 't', 't', 'e', 'r', /* letternumber */ 'l', 'e', 't', 't', 'e', 'r', 'n', 'u', 'm', 'b', 'e', 'r', /* lineseparator */ 'l', 'i', 'n', 'e', 's', 'e', 'p', 'a', 'r', 'a', 't', 'o', 'r', /* ll */ 'l', 'l', /* lm */ 'l', 'm', /* lo */ 'l', 'o', /* lowercaseletter */ 'l', 'o', 'w', 'e', 'r', 'c', 'a', 's', 'e', 'l', 'e', 't', 't', 'e', 'r', /* lt */ 'l', 't', /* lu */ 'l', 'u', /* m* */ 'm', '*', /* mark */ 'm', 'a', 'r', 'k', /* mathsymbol */ 'm', 'a', 't', 'h', 's', 'y', 'm', 'b', 'o', 'l', /* mc */ 'm', 'c', /* me */ 'm', 'e', /* mn */ 'm', 'n', /* modifierletter */ 'm', 'o', 'd', 'i', 'f', 'i', 'e', 'r', 'l', 'e', 't', 't', 'e', 'r', /* modifiersymbol */ 'm', 'o', 'd', 'i', 'f', 'i', 'e', 'r', 's', 'y', 'm', 'b', 'o', 'l', /* n* */ 'n', '*', /* nd */ 'n', 'd', /* nl */ 'n', 'l', /* no */ 'n', 'o', /* nonspacingmark */ 'n', 'o', 'n', 's', 'p', 'a', 'c', 'i', 'n', 'g', 'm', 'a', 'r', 'k', /* notassigned */ 'n', 'o', 't', 'a', 's', 's', 'i', 'g', 'n', 'e', 'd', /* number */ 'n', 'u', 'm', 'b', 'e', 'r', /* openpunctuation */ 'o', 'p', 'e', 'n', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* other */ 'o', 't', 'h', 'e', 'r', /* otherletter */ 'o', 't', 'h', 'e', 'r', 'l', 'e', 't', 't', 'e', 'r', /* othernumber */ 'o', 't', 'h', 'e', 'r', 'n', 'u', 'm', 'b', 'e', 'r', /* otherpunctuation */ 'o', 't', 'h', 'e', 'r', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* othersymbol */ 'o', 't', 'h', 'e', 'r', 's', 'y', 'm', 'b', 'o', 'l', /* p* */ 'p', '*', /* paragraphseparator */ 'p', 'a', 'r', 'a', 'g', 'r', 'a', 'p', 'h', 's', 'e', 'p', 'a', 'r', 'a', 't', 'o', 'r', /* pc */ 'p', 'c', /* pd */ 'p', 'd', /* pe */ 'p', 'e', /* pf */ 'p', 'f', /* pi */ 'p', 'i', /* po */ 'p', 'o', /* privateuse */ 'p', 'r', 'i', 'v', 'a', 't', 'e', 'u', 's', 'e', /* ps */ 'p', 's', /* punctuation */ 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* s* */ 's', '*', /* sc */ 's', 'c', /* separator */ 's', 'e', 'p', 'a', 'r', 'a', 't', 'o', 'r', /* sk */ 's', 'k', /* sm */ 's', 'm', /* so */ 's', 'o', /* spaceseparator */ 's', 'p', 'a', 'c', 'e', 's', 'e', 'p', 'a', 'r', 'a', 't', 'o', 'r', /* spacingcombiningmark */ 's', 'p', 'a', 'c', 'i', 'n', 'g', 'c', 'o', 'm', 'b', 'i', 'n', 'i', 'n', 'g', 'm', 'a', 'r', 'k', /* surrogate */ 's', 'u', 'r', 'r', 'o', 'g', 'a', 't', 'e', /* symbol */ 's', 'y', 'm', 'b', 'o', 'l', /* titlecase */ 't', 'i', 't', 'l', 'e', 'c', 'a', 's', 'e', /* titlecaseletter */ 't', 'i', 't', 'l', 'e', 'c', 'a', 's', 'e', 'l', 'e', 't', 't', 'e', 'r', /* uppercaseletter */ 'u', 'p', 'p', 'e', 'r', 'c', 'a', 's', 'e', 'l', 'e', 't', 't', 'e', 'r', /* z* */ 'z', '*', /* zl */ 'z', 'l', /* zp */ 'z', 'p', /* zs */ 'z', 's', };
459 Объявляет — static const BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32> range_data[] = { { prop_name_table + 0, prop_name_table + 3, }, // any { prop_name_table + 3, prop_name_table + 8, }, // ascii { prop_name_table + 8, prop_name_table + 16, }, // assigned { prop_name_table + 16, prop_name_table + 18, }, // c* { prop_name_table + 18, prop_name_table + 20, }, // cc { prop_name_table + 20, prop_name_table + 22, }, // cf { prop_name_table + 22, prop_name_table + 38, }, // closepunctuation { prop_name_table + 38, prop_name_table + 40, }, // cn { prop_name_table + 40, prop_name_table + 42, }, // co { prop_name_table + 42, prop_name_table + 62, }, // connectorpunctuation { prop_name_table + 62, prop_name_table + 69, }, // control { prop_name_table + 69, prop_name_table + 71, }, // cs { prop_name_table + 71, prop_name_table + 85, }, // currencysymbol { prop_name_table + 85, prop_name_table + 100, }, // dashpunctuation { prop_name_table + 100, prop_name_table + 118, }, // decimaldigitnumber { prop_name_table + 118, prop_name_table + 131, }, // enclosingmark { prop_name_table + 131, prop_name_table + 147, }, // finalpunctuation { prop_name_table + 147, prop_name_table + 153, }, // format { prop_name_table + 153, prop_name_table + 171, }, // initialpunctuation { prop_name_table + 171, prop_name_table + 173, }, // l* { prop_name_table + 173, prop_name_table + 179, }, // letter { prop_name_table + 179, prop_name_table + 191, }, // letternumber { prop_name_table + 191, prop_name_table + 204, }, // lineseparator { prop_name_table + 204, prop_name_table + 206, }, // ll { prop_name_table + 206, prop_name_table + 208, }, // lm { prop_name_table + 208, prop_name_table + 210, }, // lo { prop_name_table + 210, prop_name_table + 225, }, // lowercaseletter { prop_name_table + 225, prop_name_table + 227, }, // lt { prop_name_table + 227, prop_name_table + 229, }, // lu { prop_name_table + 229, prop_name_table + 231, }, // m* { prop_name_table + 231, prop_name_table + 235, }, // mark { prop_name_table + 235, prop_name_table + 245, }, // mathsymbol { prop_name_table + 245, prop_name_table + 247, }, // mc { prop_name_table + 247, prop_name_table + 249, }, // me { prop_name_table + 249, prop_name_table + 251, }, // mn { prop_name_table + 251, prop_name_table + 265, }, // modifierletter { prop_name_table + 265, prop_name_table + 279, }, // modifiersymbol { prop_name_table + 279, prop_name_table + 281, }, // n* { prop_name_table + 281, prop_name_table + 283, }, // nd { prop_name_table + 283, prop_name_table + 285, }, // nl { prop_name_table + 285, prop_name_table + 287, }, // no { prop_name_table + 287, prop_name_table + 301, }, // nonspacingmark { prop_name_table + 301, prop_name_table + 312, }, // notassigned { prop_name_table + 312, prop_name_table + 318, }, // number { prop_name_table + 318, prop_name_table + 333, }, // openpunctuation { prop_name_table + 333, prop_name_table + 338, }, // other { prop_name_table + 338, prop_name_table + 349, }, // otherletter { prop_name_table + 349, prop_name_table + 360, }, // othernumber { prop_name_table + 360, prop_name_table + 376, }, // otherpunctuation { prop_name_table + 376, prop_name_table + 387, }, // othersymbol { prop_name_table + 387, prop_name_table + 389, }, // p* { prop_name_table + 389, prop_name_table + 407, }, // paragraphseparator { prop_name_table + 407, prop_name_table + 409, }, // pc { prop_name_table + 409, prop_name_table + 411, }, // pd { prop_name_table + 411, prop_name_table + 413, }, // pe { prop_name_table + 413, prop_name_table + 415, }, // pf { prop_name_table + 415, prop_name_table + 417, }, // pi { prop_name_table + 417, prop_name_table + 419, }, // po { prop_name_table + 419, prop_name_table + 429, }, // privateuse { prop_name_table + 429, prop_name_table + 431, }, // ps { prop_name_table + 431, prop_name_table + 442, }, // punctuation { prop_name_table + 442, prop_name_table + 444, }, // s* { prop_name_table + 444, prop_name_table + 446, }, // sc { prop_name_table + 446, prop_name_table + 455, }, // separator { prop_name_table + 455, prop_name_table + 457, }, // sk { prop_name_table + 457, prop_name_table + 459, }, // sm { prop_name_table + 459, prop_name_table + 461, }, // so { prop_name_table + 461, prop_name_table + 475, }, // spaceseparator { prop_name_table + 475, prop_name_table + 495, }, // spacingcombiningmark { prop_name_table + 495, prop_name_table + 504, }, // surrogate { prop_name_table + 504, prop_name_table + 510, }, // symbol { prop_name_table + 510, prop_name_table + 519, }, // titlecase { prop_name_table + 519, prop_name_table + 534, }, // titlecaseletter { prop_name_table + 534, prop_name_table + 549, }, // uppercaseletter { prop_name_table + 549, prop_name_table + 551, }, // z* { prop_name_table + 551, prop_name_table + 553, }, // zl { prop_name_table + 553, prop_name_table + 555, }, // zp { prop_name_table + 555, prop_name_table + 557, }, // zs };
540 Объявляет — static const icu_regex_traits::char_class_type icu_class_map[] = { mask_any, // any mask_ascii, // ascii (0x3FFFFFFFu) & ~(U_GC_CN_MASK), // assigned U_GC_C_MASK, // c* U_GC_CC_MASK, // cc U_GC_CF_MASK, // cf U_GC_PE_MASK, // closepunctuation U_GC_CN_MASK, // cn U_GC_CO_MASK, // co U_GC_PC_MASK, // connectorpunctuation U_GC_CC_MASK, // control U_GC_CS_MASK, // cs U_GC_SC_MASK, // currencysymbol U_GC_PD_MASK, // dashpunctuation U_GC_ND_MASK, // decimaldigitnumber U_GC_ME_MASK, // enclosingmark U_GC_PF_MASK, // finalpunctuation U_GC_CF_MASK, // format U_GC_PI_MASK, // initialpunctuation U_GC_L_MASK, // l* U_GC_L_MASK, // letter U_GC_NL_MASK, // letternumber U_GC_ZL_MASK, // lineseparator U_GC_LL_MASK, // ll U_GC_LM_MASK, // lm U_GC_LO_MASK, // lo U_GC_LL_MASK, // lowercaseletter U_GC_LT_MASK, // lt U_GC_LU_MASK, // lu U_GC_M_MASK, // m* U_GC_M_MASK, // mark U_GC_SM_MASK, // mathsymbol U_GC_MC_MASK, // mc U_GC_ME_MASK, // me U_GC_MN_MASK, // mn U_GC_LM_MASK, // modifierletter U_GC_SK_MASK, // modifiersymbol U_GC_N_MASK, // n* U_GC_ND_MASK, // nd U_GC_NL_MASK, // nl U_GC_NO_MASK, // no U_GC_MN_MASK, // nonspacingmark U_GC_CN_MASK, // notassigned U_GC_N_MASK, // number U_GC_PS_MASK, // openpunctuation U_GC_C_MASK, // other U_GC_LO_MASK, // otherletter U_GC_NO_MASK, // othernumber U_GC_PO_MASK, // otherpunctuation U_GC_SO_MASK, // othersymbol U_GC_P_MASK, // p* U_GC_ZP_MASK, // paragraphseparator U_GC_PC_MASK, // pc U_GC_PD_MASK, // pd U_GC_PE_MASK, // pe U_GC_PF_MASK, // pf U_GC_PI_MASK, // pi U_GC_PO_MASK, // po U_GC_CO_MASK, // privateuse U_GC_PS_MASK, // ps U_GC_P_MASK, // punctuation U_GC_S_MASK, // s* U_GC_SC_MASK, // sc U_GC_Z_MASK, // separator U_GC_SK_MASK, // sk U_GC_SM_MASK, // sm U_GC_SO_MASK, // so U_GC_ZS_MASK, // spaceseparator U_GC_MC_MASK, // spacingcombiningmark U_GC_CS_MASK, // surrogate U_GC_S_MASK, // symbol U_GC_LT_MASK, // titlecase U_GC_LT_MASK, // titlecaseletter U_GC_LU_MASK, // uppercaseletter U_GC_Z_MASK, // z* U_GC_ZL_MASK, // zl U_GC_ZP_MASK, // zp U_GC_ZS_MASK, // zs };
622 Объявляет — const BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32>* ranges_begin = range_data;
623 Объявляет — const BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32>* ranges_end = range_data + (sizeof(range_data) / sizeof(range_data[0]));
625 Объявляет — BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32> t = { p1, p2, };
626 Объявляет — const BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32>* p = std::lower_bound(ranges_begin, ranges_end, t);
627 Если ((p != ranges_end) && (t == *p))
628   Возвращает icu_class_map[p - ranges_begin]
629 Возвращает 0
```

<a id="sym-1742658"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 649 · function

```
u32regex boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex(InputIterator i,InputIterator j,boost::regex_constants::syntax_option_type opt,const std::integral_constant<int,1> *)
```

AST · строки 649–656

```
654 Операция — typedef boost::u8_to_u32_iterator<InputIterator, UChar32> conv_type;
655 Возвращает u32regex(conv_type(i, i, j), conv_type(j, i, j), opt)
```

<a id="sym-1742659"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 659 · function

```
u32regex boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex(InputIterator i,InputIterator j,boost::regex_constants::syntax_option_type opt,const std::integral_constant<int,2> *)
```

AST · строки 659–666

```
664 Операция — typedef boost::u16_to_u32_iterator<InputIterator, UChar32> conv_type;
665 Возвращает u32regex(conv_type(i, i, j), conv_type(j, i, j), opt)
```

<a id="sym-1742660"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 669 · function

```
u32regex boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex(InputIterator i,InputIterator j,boost::regex_constants::syntax_option_type opt,const std::integral_constant<int,4> *)
```

Возвращает результат u32regex с аргументами i, j, opt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–675

```
674 Возвращает u32regex(i, j, opt)
```

<a id="sym-1742661"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 710 · function

```
u32regex boost::make_u32regex(InputIterator i,InputIterator j,boost::regex_constants::syntax_option_type opt)
```

AST · строки 710–715

```
714 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(i, j, opt, static_cast<std::integral_constant<int, sizeof(*i)> const*>(0))
```

<a id="sym-1742662"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 719 · function

```
u32regex boost::make_u32regex(const char * p,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 719–722

```
721 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(p, p + std::strlen(p), opt, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742663"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 723 · function

```
u32regex boost::make_u32regex(const unsigned char * p,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 723–726

```
725 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(p, p + std::strlen(reinterpret_cast<const char*>(p)), opt, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742664"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 731 · function

```
u32regex boost::make_u32regex(const wchar_t * p,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 731–734

```
733 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(p, p + std::wcslen(p), opt, static_cast<std::integral_constant<int, sizeof(wchar_t)> const*>(0))
```

<a id="sym-1742665"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 737 · function

```
u32regex boost::make_u32regex(const UChar * p,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 737–740

```
739 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(p, p + u_strlen(p), opt, static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742666"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 746 · function

```
u32regex boost::make_u32regex(const std::basic_string<C,T,A> & s,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 746–749

```
748 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(s.begin(), s.end(), opt, static_cast<std::integral_constant<int, sizeof(C)> const*>(0))
```

<a id="sym-1742667"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 753 · function

```
u32regex boost::make_u32regex(const U_NAMESPACE_QUALIFIER UnicodeString & s,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 753–756

```
755 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(s.getBuffer(), s.getBuffer() + s.length(), opt, static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742668"></a>

## boost::BOOST_REGEX_DETAIL_NS::copy_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 763 · function

```
void boost::BOOST_REGEX_DETAIL_NS::copy_results(MR1 & out,MR2 const & in,NSubs named_subs)
```

AST с фрагментами · строки 763–793

```
766 Вызывает out.set_size(in.size(), in.prefix().first.base(), in.suffix().second.base())
767 Вызывает out.set_base(in.base().base())
768 Вызывает out.set_named_subs(named_subs)
769 Цикл — for(int i = 0; i < (int)in.size(); ++i)
771   Если (in[i].matched || !i)
773     Вызывает out.set_first(in[i].first.base(), i)
774     Вызывает out.set_second(in[i].second.base(), i, in[i].matched)
777 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
779   Цикл — for(int i = 0; i < (int)in.size(); ++i)
781     Если (in[i].captures().size())
783       Вызывает out[i].get_captures().assign(in[i].captures().size(), typename MR1::value_type())
784       Цикл — for(int j = 0; j < (int)out[i].captures().size(); ++j)
786         Записывает в out[i].get_captures()[j].first значение in[i].captures()[j].first.base()
787         Записывает в out[i].get_captures()[j].second значение in[i].captures()[j].second.base()
788         Записывает в out[i].get_captures()[j].matched значение in[i].captures()[j].matched
```

<a id="sym-1742669"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 796 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,std::integral_constant<int,4> const *)
```

AST · строки 796–803

```
802 Возвращает ::boost::regex_match(first, last, m, e, flags)
```

<a id="sym-1742670"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 805 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,std::integral_constant<int,2> const *)
```

AST · строки 805–819

```
811 Операция — typedef u16_to_u32_iterator<BidiIterator, UChar32> conv_type;
812 Операция — typedef match_results<conv_type> match_type;
814 Объявляет — match_type what;
815 Объявляет — bool result = ::boost::regex_match(conv_type(first, first, last), conv_type(last, first, last), what, e, flags);
817 Если (result)
817   Вызывает copy_results(m, what, e.get_named_subs())
818 Возвращает result
```

<a id="sym-1742671"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 821 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,std::integral_constant<int,1> const *)
```

AST · строки 821–835

```
827 Операция — typedef u8_to_u32_iterator<BidiIterator, UChar32> conv_type;
828 Операция — typedef match_results<conv_type> match_type;
830 Объявляет — match_type what;
831 Объявляет — bool result = ::boost::regex_match(conv_type(first, first, last), conv_type(last, first, last), what, e, flags);
833 Если (result)
833   Вызывает copy_results(m, what, e.get_named_subs())
834 Возвращает result
```

<a id="sym-1742672"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 839 · function

```
bool boost::u32regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 839–845

```
844 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(first, last, m, e, flags, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0))
```

<a id="sym-1742673"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 846 · function

```
bool boost::u32regex_match(const UChar * p,match_results<const UChar * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 846–852

```
851 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p+u_strlen(p), m, e, flags, static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742674"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 854 · function

```
bool boost::u32regex_match(const wchar_t * p,match_results<const wchar_t * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 854–860

```
859 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p+std::wcslen(p), m, e, flags, static_cast<std::integral_constant<int, sizeof(wchar_t)> const*>(0))
```

<a id="sym-1742675"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 862 · function

```
bool boost::u32regex_match(const char * p,match_results<const char * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 862–868

```
867 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p+std::strlen(p), m, e, flags, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742676"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 869 · function

```
bool boost::u32regex_match(const unsigned char * p,match_results<const unsigned char * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 869–875

```
874 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p+std::strlen((const char*)p), m, e, flags, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742677"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 876 · function

```
bool boost::u32regex_match(const std::string & s,match_results<std::string::const_iterator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 876–882

```
881 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.begin(), s.end(), m, e, flags, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742678"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 884 · function

```
bool boost::u32regex_match(const std::wstring & s,match_results<std::wstring::const_iterator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 884–890

```
889 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.begin(), s.end(), m, e, flags, static_cast<std::integral_constant<int, sizeof(wchar_t)> const*>(0))
```

<a id="sym-1742679"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 892 · function

```
bool boost::u32regex_match(const U_NAMESPACE_QUALIFIER UnicodeString & s,match_results<const UChar * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 892–898

```
897 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.getBuffer(), s.getBuffer() + s.length(), m, e, flags, static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742680"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 903 · function

```
bool boost::u32regex_match(BidiIterator first,BidiIterator last,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 903–909

```
907 Объявляет — match_results<BidiIterator> m;
908 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(first, last, m, e, flags, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0))
```

<a id="sym-1742681"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 910 · function

```
bool boost::u32regex_match(const UChar * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 910–916

```
914 Объявляет — match_results<const UChar*> m;
915 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p+u_strlen(p), m, e, flags, static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742682"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 918 · function

```
bool boost::u32regex_match(const wchar_t * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 918–924

```
922 Объявляет — match_results<const wchar_t*> m;
923 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p+std::wcslen(p), m, e, flags, static_cast<std::integral_constant<int, sizeof(wchar_t)> const*>(0))
```

<a id="sym-1742683"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 926 · function

```
bool boost::u32regex_match(const char * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 926–932

```
930 Объявляет — match_results<const char*> m;
931 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p+std::strlen(p), m, e, flags, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742684"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 933 · function

```
bool boost::u32regex_match(const unsigned char * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 933–939

```
937 Объявляет — match_results<const unsigned char*> m;
938 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p+std::strlen((const char*)p), m, e, flags, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742685"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 940 · function

```
bool boost::u32regex_match(const std::string & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 940–946

```
944 Объявляет — match_results<std::string::const_iterator> m;
945 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.begin(), s.end(), m, e, flags, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742686"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 948 · function

```
bool boost::u32regex_match(const std::wstring & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 948–954

```
952 Объявляет — match_results<std::wstring::const_iterator> m;
953 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.begin(), s.end(), m, e, flags, static_cast<std::integral_constant<int, sizeof(wchar_t)> const*>(0))
```

<a id="sym-1742687"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 956 · function

```
bool boost::u32regex_match(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 956–962

```
960 Объявляет — match_results<const UChar*> m;
961 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.getBuffer(), s.getBuffer() + s.length(), m, e, flags, static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742688"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 969 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,BidiIterator base,std::integral_constant<int,4> const *)
```

AST · строки 969–977

```
976 Возвращает ::boost::regex_search(first, last, m, e, flags, base)
```

<a id="sym-1742689"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 979 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,BidiIterator base,std::integral_constant<int,2> const *)
```

AST · строки 979–994

```
986 Операция — typedef u16_to_u32_iterator<BidiIterator, UChar32> conv_type;
987 Операция — typedef match_results<conv_type> match_type;
989 Объявляет — match_type what;
990 Объявляет — bool result = ::boost::regex_search(conv_type(first, first, last), conv_type(last, first, last), what, e, flags, conv_type(base));
992 Если (result)
992   Вызывает copy_results(m, what, e.get_named_subs())
993 Возвращает result
```

<a id="sym-1742690"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 996 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,BidiIterator base,std::integral_constant<int,1> const *)
```

AST · строки 996–1011

```
1003 Операция — typedef u8_to_u32_iterator<BidiIterator, UChar32> conv_type;
1004 Операция — typedef match_results<conv_type> match_type;
1006 Объявляет — match_type what;
1007 Объявляет — bool result = ::boost::regex_search(conv_type(first, first, last), conv_type(last, first, last), what, e, flags, conv_type(base));
1009 Если (result)
1009   Вызывает copy_results(m, what, e.get_named_subs())
1010 Возвращает result
```

<a id="sym-1742691"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1015 · function

```
bool boost::u32regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1015–1021

```
1020 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(first, last, m, e, flags, first, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0))
```

<a id="sym-1742692"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1023 · function

```
bool boost::u32regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,BidiIterator base)
```

AST · строки 1023–1030

```
1029 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(first, last, m, e, flags, base, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0))
```

<a id="sym-1742693"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1031 · function

```
bool boost::u32regex_search(const UChar * p,match_results<const UChar * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1031–1037

```
1036 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p+u_strlen(p), m, e, flags, p, static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742694"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1039 · function

```
bool boost::u32regex_search(const wchar_t * p,match_results<const wchar_t * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1039–1045

```
1044 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p+std::wcslen(p), m, e, flags, p, static_cast<std::integral_constant<int, sizeof(wchar_t)> const*>(0))
```

<a id="sym-1742695"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1047 · function

```
bool boost::u32regex_search(const char * p,match_results<const char * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1047–1053

```
1052 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p+std::strlen(p), m, e, flags, p, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742696"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1054 · function

```
bool boost::u32regex_search(const unsigned char * p,match_results<const unsigned char * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1054–1060

```
1059 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p+std::strlen((const char*)p), m, e, flags, p, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742697"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1061 · function

```
bool boost::u32regex_search(const std::string & s,match_results<std::string::const_iterator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1061–1067

```
1066 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.begin(), s.end(), m, e, flags, s.begin(), static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742698"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1069 · function

```
bool boost::u32regex_search(const std::wstring & s,match_results<std::wstring::const_iterator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1069–1075

```
1074 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.begin(), s.end(), m, e, flags, s.begin(), static_cast<std::integral_constant<int, sizeof(wchar_t)> const*>(0))
```

<a id="sym-1742699"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1077 · function

```
bool boost::u32regex_search(const U_NAMESPACE_QUALIFIER UnicodeString & s,match_results<const UChar * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1077–1083

```
1082 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.getBuffer(), s.getBuffer() + s.length(), m, e, flags, s.getBuffer(), static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742700"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1085 · function

```
bool boost::u32regex_search(BidiIterator first,BidiIterator last,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1085–1091

```
1089 Объявляет — match_results<BidiIterator> m;
1090 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(first, last, m, e, flags, first, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0))
```

<a id="sym-1742701"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1092 · function

```
bool boost::u32regex_search(const UChar * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1092–1098

```
1096 Объявляет — match_results<const UChar*> m;
1097 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p+u_strlen(p), m, e, flags, p, static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742702"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1100 · function

```
bool boost::u32regex_search(const wchar_t * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1100–1106

```
1104 Объявляет — match_results<const wchar_t*> m;
1105 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p+std::wcslen(p), m, e, flags, p, static_cast<std::integral_constant<int, sizeof(wchar_t)> const*>(0))
```

<a id="sym-1742703"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1108 · function

```
bool boost::u32regex_search(const char * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1108–1114

```
1112 Объявляет — match_results<const char*> m;
1113 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p+std::strlen(p), m, e, flags, p, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742704"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1115 · function

```
bool boost::u32regex_search(const unsigned char * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1115–1121

```
1119 Объявляет — match_results<const unsigned char*> m;
1120 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p+std::strlen((const char*)p), m, e, flags, p, static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742705"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1122 · function

```
bool boost::u32regex_search(const std::string & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1122–1128

```
1126 Объявляет — match_results<std::string::const_iterator> m;
1127 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.begin(), s.end(), m, e, flags, s.begin(), static_cast<std::integral_constant<int, 1> const*>(0))
```

<a id="sym-1742706"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1130 · function

```
bool boost::u32regex_search(const std::wstring & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1130–1136

```
1134 Объявляет — match_results<std::wstring::const_iterator> m;
1135 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.begin(), s.end(), m, e, flags, s.begin(), static_cast<std::integral_constant<int, sizeof(wchar_t)> const*>(0))
```

<a id="sym-1742707"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1138 · function

```
bool boost::u32regex_search(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1138–1144

```
1142 Объявляет — match_results<const UChar*> m;
1143 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.getBuffer(), s.getBuffer() + s.length(), m, e, flags, s.getBuffer(), static_cast<std::integral_constant<int, 2> const*>(0))
```

<a id="sym-1742708"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1152 · function

```
std::pair<boost::u8_to_u32_iterator<I>,boost::u8_to_u32_iterator<I>> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(I i,I j,std::integral_constant<int,1> const *)
```

AST · строки 1152–1155

```
1154 Возвращает std::pair< boost::u8_to_u32_iterator<I>, boost::u8_to_u32_iterator<I> >(boost::u8_to_u32_iterator<I>(i, i, j), boost::u8_to_u32_iterator<I>(j, i, j))
```

<a id="sym-1742709"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1158 · function

```
std::pair<boost::u16_to_u32_iterator<I>,boost::u16_to_u32_iterator<I>> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(I i,I j,std::integral_constant<int,2> const *)
```

AST · строки 1158–1161

```
1160 Возвращает std::pair< boost::u16_to_u32_iterator<I>, boost::u16_to_u32_iterator<I> >(boost::u16_to_u32_iterator<I>(i, i, j), boost::u16_to_u32_iterator<I>(j, i, j))
```

<a id="sym-1742710"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1164 · function

```
std::pair<I,I> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(I i,I j,std::integral_constant<int,4> const *)
```

AST · строки 1164–1167

```
1166 Возвращает std::pair< I, I >(i, j)
```

<a id="sym-1742711"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1170 · function

```
std::pair<boost::u8_to_u32_iterator<const charT * >,boost::u8_to_u32_iterator<const charT * >> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(const charT * p,std::integral_constant<int,1> const *)
```

AST · строки 1170–1174

```
1172 Объявляет — std::size_t len = std::strlen((const char*)p);
1173 Возвращает std::pair< boost::u8_to_u32_iterator<const charT*>, boost::u8_to_u32_iterator<const charT*> >(boost::u8_to_u32_iterator<const charT*>(p, p, p+len), boost::u8_to_u32_iterator<const charT*>(p+len, p, p+len))
```

<a id="sym-1742712"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1177 · function

```
std::pair<boost::u16_to_u32_iterator<const charT * >,boost::u16_to_u32_iterator<const charT * >> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(const charT * p,std::integral_constant<int,2> const *)
```

AST · строки 1177–1181

```
1179 Объявляет — std::size_t len = u_strlen((const UChar*)p);
1180 Возвращает std::pair< boost::u16_to_u32_iterator<const charT*>, boost::u16_to_u32_iterator<const charT*> >(boost::u16_to_u32_iterator<const charT*>(p, p, p + len), boost::u16_to_u32_iterator<const charT*>(p+len, p, p + len))
```

<a id="sym-1742713"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1184 · function

```
std::pair<const charT *,const charT * > boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(const charT * p,std::integral_constant<int,4> const *)
```

AST · строки 1184–1187

```
1186 Возвращает std::pair< const charT*, const charT* >(p, p+icu_regex_traits::length((UChar32 const*)p))
```

<a id="sym-1742714"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1189 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::make_utf32_out(OutputIterator o,std::integral_constant<int,4> const *)
```

AST · строки 1189–1192

```
1191 Возвращает o
```

<a id="sym-1742715"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1194 · function

```
utf16_output_iterator<OutputIterator> boost::BOOST_REGEX_DETAIL_NS::make_utf32_out(OutputIterator o,std::integral_constant<int,2> const *)
```

AST · строки 1194–1197

```
1196 Возвращает o
```

<a id="sym-1742716"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1199 · function

```
utf8_output_iterator<OutputIterator> boost::BOOST_REGEX_DETAIL_NS::make_utf32_out(OutputIterator o,std::integral_constant<int,1> const *)
```

AST · строки 1199–1202

```
1201 Возвращает o
```

<a id="sym-1742717"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1205 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::do_regex_replace(OutputIterator out,std::pair<I1,I1> const & in,const u32regex & e,const std::pair<I2,I2> & fmt,match_flag_type flags)
```

AST · строки 1205–1243

```
1213 Объявляет — std::vector<UChar32> f;
1214 Вызывает f.assign(fmt.first, fmt.second)
1216 Объявляет — regex_iterator<I1, UChar32, icu_regex_traits> i(in.first, in.second, e, flags);
1217 Объявляет — regex_iterator<I1, UChar32, icu_regex_traits> j;
1218 Если (i == j)
1220   Если (!(flags & regex_constants::format_no_copy))
1221     Записывает в out значение std::copy(in.first, in.second, out)
1223 Иначе
1225   Объявляет — I1 last_m = in.first;
1226   Цикл с условием — while(i != j)
1228     Если (!(flags & regex_constants::format_no_copy))
1229       Записывает в out значение std::copy(i->prefix().first, i->prefix().second, out)
1230     Если (!f.empty())
1231       Записывает в out значение ::boost::BOOST_REGEX_DETAIL_NS::regex_format_imp(out, *i, &*f.begin(), &*f.begin() + f.size(), flags, e.get_traits())
1232     Иначе
1233       Записывает в out значение ::boost::BOOST_REGEX_DETAIL_NS::regex_format_imp(out, *i, static_cast<UChar32 const*>(0), static_cast<UChar32 const*>(0), flags, e.get_traits())
1234     Записывает в last_m значение (*i)[0].second
1235     Если (flags & regex_constants::format_first_only)
1236       Выходит из ближайшего цикла или switch — break;
1237     Операция — ++i
1239   Если (!(flags & regex_constants::format_no_copy))
1240     Записывает в out значение std::copy(last_m, in.second, out)
1242 Возвращает out
```

<a id="sym-1742718"></a>

## boost::BOOST_REGEX_DETAIL_NS::extract_output_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1245 · function

```
const BaseIterator & boost::BOOST_REGEX_DETAIL_NS::extract_output_base(const BaseIterator & b)
```

Границы Ctags · строки 1245–1248

```
1247 Возвращает b
```

<a id="sym-1742719"></a>

## boost::BOOST_REGEX_DETAIL_NS::extract_output_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1250 · function

```
BaseIterator boost::BOOST_REGEX_DETAIL_NS::extract_output_base(const utf8_output_iterator<BaseIterator> & b)
```

Возвращает результат b.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1250–1253

```
1252 Возвращает b.base()
```

<a id="sym-1742720"></a>

## boost::BOOST_REGEX_DETAIL_NS::extract_output_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1255 · function

```
BaseIterator boost::BOOST_REGEX_DETAIL_NS::extract_output_base(const utf16_output_iterator<BaseIterator> & b)
```

Возвращает результат b.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1258

```
1257 Возвращает b.base()
```

<a id="sym-1742721"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1262 · function

```
OutputIterator boost::u32regex_replace(OutputIterator out,BidirectionalIterator first,BidirectionalIterator last,const u32regex & e,const charT * fmt,match_flag_type flags=match_default)
```

AST · строки 1262–1278

```
1269 Возвращает BOOST_REGEX_DETAIL_NS::extract_output_base ( BOOST_REGEX_DETAIL_NS::do_regex_replace( BOOST_REGEX_DETAIL_NS::make_utf32_out(out, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0)), BOOST_REGEX_DETAIL_NS::make_utf32_seq(first, last, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0)), e, BOOST_REGEX_DETAIL_NS::make_utf32_seq(fmt, static_cast<std::integral_constant<int, sizeof(*fmt)> const*>(0)), flags) )
```

<a id="sym-1742722"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1281 · function

```
OutputIterator boost::u32regex_replace(OutputIterator out,Iterator first,Iterator last,const u32regex & e,const std::basic_string<charT> & fmt,match_flag_type flags=match_default)
```

AST · строки 1281–1297

```
1288 Возвращает BOOST_REGEX_DETAIL_NS::extract_output_base ( BOOST_REGEX_DETAIL_NS::do_regex_replace( BOOST_REGEX_DETAIL_NS::make_utf32_out(out, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0)), BOOST_REGEX_DETAIL_NS::make_utf32_seq(first, last, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0)), e, BOOST_REGEX_DETAIL_NS::make_utf32_seq(fmt.begin(), fmt.end(), static_cast<std::integral_constant<int, sizeof(charT)> const*>(0)), flags) )
```

<a id="sym-1742723"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1300 · function

```
OutputIterator boost::u32regex_replace(OutputIterator out,Iterator first,Iterator last,const u32regex & e,const U_NAMESPACE_QUALIFIER UnicodeString & fmt,match_flag_type flags=match_default)
```

AST · строки 1300–1316

```
1307 Возвращает BOOST_REGEX_DETAIL_NS::extract_output_base ( BOOST_REGEX_DETAIL_NS::do_regex_replace( BOOST_REGEX_DETAIL_NS::make_utf32_out(out, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0)), BOOST_REGEX_DETAIL_NS::make_utf32_seq(first, last, static_cast<std::integral_constant<int, sizeof(*first)> const*>(0)), e, BOOST_REGEX_DETAIL_NS::make_utf32_seq(fmt.getBuffer(), fmt.getBuffer() + fmt.length(), static_cast<std::integral_constant<int, 2> const*>(0)), flags) )
```

<a id="sym-1742724"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1319 · function

```
std::basic_string<charT> boost::u32regex_replace(const std::basic_string<charT> & s,const u32regex & e,const charT * fmt,match_flag_type flags=match_default)
```

AST · строки 1319–1328

```
1324 Объявляет — std::basic_string<charT> result;
1325 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<charT> > i(result);
1326 Вызывает u32regex_replace(i, s.begin(), s.end(), e, fmt, flags)
1327 Возвращает result
```

<a id="sym-1742725"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1331 · function

```
std::basic_string<charT> boost::u32regex_replace(const std::basic_string<charT> & s,const u32regex & e,const std::basic_string<charT> & fmt,match_flag_type flags=match_default)
```

AST · строки 1331–1340

```
1336 Объявляет — std::basic_string<charT> result;
1337 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<charT> > i(result);
1338 Вызывает u32regex_replace(i, s.begin(), s.end(), e, fmt.c_str(), flags)
1339 Возвращает result
```

<a id="sym-1742726"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::unicode_string_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1348 · function

```
boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::unicode_string_out_iterator(U_NAMESPACE_QUALIFIER UnicodeString & s)
```

AST · строки 1348–1348

```
1348 Инициализирует — : out(&s)
1348 Пустое тело функции.
```

<a id="sym-1742727"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1349 · function

```
unicode_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1349–1349

```
1349 Возвращает *this
```

<a id="sym-1742728"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1350 · function

```
unicode_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1350–1350

```
1350 Возвращает *this
```

<a id="sym-1742729"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1351 · function

```
unicode_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1351–1351

```
1351 Возвращает *this
```

<a id="sym-1742730"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1352 · function

```
unicode_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator =(UChar v)
```

Границы Ctags · строки 1352–1356

```
1354 Обновляет *out операцией += с v
1355 Возвращает *this
```

<a id="sym-1742731"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1366 · function

```
U_NAMESPACE_QUALIFIER UnicodeString boost::u32regex_replace(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,const UChar * fmt,match_flag_type flags=match_default)
```

AST с фрагментами · строки 1366–1375

```
1371 Объявляет — U_NAMESPACE_QUALIFIER UnicodeString result;
1372 Объявляет — BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator i(result);
1373 Вызывает u32regex_replace(i, s.getBuffer(), s.getBuffer()+s.length(), e, fmt, flags)
1374 Возвращает result
```

<a id="sym-1742732"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/icu.hpp, строка 1377 · function

```
U_NAMESPACE_QUALIFIER UnicodeString boost::u32regex_replace(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,const U_NAMESPACE_QUALIFIER UnicodeString & fmt,match_flag_type flags=match_default)
```

AST с фрагментами · строки 1377–1391

```
1382 Объявляет — U_NAMESPACE_QUALIFIER UnicodeString result;
1383 Объявляет — BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator i(result);
1384 Вызывает BOOST_REGEX_DETAIL_NS::do_regex_replace( BOOST_REGEX_DETAIL_NS::make_utf32_out(i, static_cast<std::integral_constant<int, 2> const*>(0)), BOOST_REGEX_DETAIL_NS::make_utf32_seq(s.getBuffer(), s.getBuffer()+s.length(), static_cast<std::integral_constant<int, 2> const*>(0)), e, BOOST_REGEX_DETAIL_NS::make_utf32_seq(fmt.getBuffer(), fmt.getBuffer() + fmt.length(), static_cast<std::integral_constant<int, 2> const*>(0)), flags)
1390 Возвращает result
```

<a id="sym-1742733"></a>

## boost::regex_constants::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_flags.hpp, строка 95 · function

```
match_flags boost::regex_constants::operator &(match_flags m1,match_flags m2)
```

AST · строки 95–96

```
96 Возвращает static_cast<match_flags>(static_cast<std::int32_t>(m1) & static_cast<std::int32_t>(m2))
```

<a id="sym-1742734"></a>

## boost::regex_constants::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_flags.hpp, строка 97 · function

```
match_flags boost::regex_constants::operator |(match_flags m1,match_flags m2)
```

AST · строки 97–98

```
98 Возвращает static_cast<match_flags>(static_cast<std::int32_t>(m1) | static_cast<std::int32_t>(m2))
```

<a id="sym-1742735"></a>

## boost::regex_constants::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_flags.hpp, строка 99 · function

```
match_flags boost::regex_constants::operator ^(match_flags m1,match_flags m2)
```

AST · строки 99–100

```
100 Возвращает static_cast<match_flags>(static_cast<std::int32_t>(m1) ^ static_cast<std::int32_t>(m2))
```

<a id="sym-1742736"></a>

## boost::regex_constants::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_flags.hpp, строка 101 · function

```
match_flags boost::regex_constants::operator ~(match_flags m1)
```

AST · строки 101–102

```
102 Возвращает static_cast<match_flags>(~static_cast<std::int32_t>(m1))
```

<a id="sym-1742737"></a>

## boost::regex_constants::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_flags.hpp, строка 103 · function

```
match_flags & boost::regex_constants::operator &=(match_flags & m1,match_flags m2)
```

Границы Ctags · строки 103–104

```
104 Записывает в m1 значение m1&m2
104 Возвращает m1
```

<a id="sym-1742738"></a>

## boost::regex_constants::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_flags.hpp, строка 105 · function

```
match_flags & boost::regex_constants::operator |=(match_flags & m1,match_flags m2)
```

Границы Ctags · строки 105–106

```
106 Записывает в m1 значение m1|m2
106 Возвращает m1
```

<a id="sym-1742739"></a>

## boost::regex_constants::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_flags.hpp, строка 107 · function

```
match_flags & boost::regex_constants::operator ^=(match_flags & m1,match_flags m2)
```

Границы Ctags · строки 107–108

```
108 Записывает в m1 значение m1^m2
108 Возвращает m1
```

<a id="sym-1742740"></a>

## boost::match_results::match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 61 · function

```
boost::match_results::match_results(const Allocator & a=Allocator ())
```

AST · строки 61–62

```
62 Инициализирует — : m_subs(a), m_base(), m_null(), m_last_closed_paren(0), m_is_singular(true)
62 Пустое тело функции.
```

<a id="sym-1742741"></a>

## boost::match_results::match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 68 · function

```
boost::match_results::match_results(const match_results & m)
```

AST · строки 68–76

```
69 Инициализирует — : m_subs(m.m_subs), m_base(), m_null(), m_named_subs(m.m_named_subs), m_last_closed_paren(m.m_last_closed_paren), m_is_singular(m.m_is_singular)
71 Если (!m_is_singular)
73   Записывает в m_base значение m.m_base
74   Записывает в m_null значение m.m_null
```

<a id="sym-1742742"></a>

## boost::match_results::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 77 · function

```
match_results & boost::match_results::operator =(const match_results & m)
```

Границы Ctags · строки 77–89

```
79 Записывает в m_subs значение m.m_subs
80 Записывает в m_named_subs значение m.m_named_subs
81 Записывает в m_last_closed_paren значение m.m_last_closed_paren
82 Записывает в m_is_singular значение m.m_is_singular
83 Если (!m_is_singular)
85   Записывает в m_base значение m.m_base
86   Записывает в m_null значение m.m_null
88 Возвращает *this
```

<a id="sym-1742743"></a>

## boost::match_results::~match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 90 · function

```
boost::match_results::~match_results()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1742744"></a>

## boost::match_results::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 93 · function

```
size_type boost::match_results::size() const
```

AST · строки 93–94

```
94 Возвращает empty() ? 0 : m_subs.size() - 2
```

<a id="sym-1742745"></a>

## boost::match_results::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 95 · function

```
size_type boost::match_results::max_size() const
```

Возвращает результат m_subs.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–96

```
96 Возвращает m_subs.max_size()
```

<a id="sym-1742746"></a>

## boost::match_results::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 97 · function

```
bool boost::match_results::empty() const
```

AST · строки 97–98

```
98 Возвращает m_subs.size() < 2
```

<a id="sym-1742747"></a>

## boost::match_results::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 100 · function

```
difference_type boost::match_results::length(int sub=0) const
```

AST · строки 100–108

```
102 Если (m_is_singular)
103   Вызывает raise_logic_error()
104 Обновляет sub операцией += с 2
105 Если ((sub < (int)m_subs.size()) && (sub > 0))
106   Возвращает m_subs[sub].length()
107 Возвращает 0
```

<a id="sym-1742748"></a>

## boost::match_results::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 109 · function

```
difference_type boost::match_results::length(const char_type * sub) const
```

AST · строки 109–116

```
111 Если (m_is_singular)
112   Вызывает raise_logic_error()
113 Объявляет — const char_type* sub_end = sub;
114 Цикл с условием — while(*sub_end)
114   Операция — ++sub_end
115 Возвращает length(named_subexpression_index(sub, sub_end))
```

<a id="sym-1742749"></a>

## boost::match_results::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 118 · function

```
difference_type boost::match_results::length(const charT * sub) const
```

AST · строки 118–125

```
120 Если (m_is_singular)
121   Вызывает raise_logic_error()
122 Объявляет — const charT* sub_end = sub;
123 Цикл с условием — while(*sub_end)
123   Операция — ++sub_end
124 Возвращает length(named_subexpression_index(sub, sub_end))
```

<a id="sym-1742750"></a>

## boost::match_results::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 127 · function

```
difference_type boost::match_results::length(const std::basic_string<charT,Traits,A> & sub) const
```

AST · строки 127–130

```
129 Возвращает length(sub.c_str())
```

<a id="sym-1742751"></a>

## boost::match_results::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 131 · function

```
difference_type boost::match_results::position(size_type sub=0) const
```

AST · строки 131–145

```
133 Если (m_is_singular)
134   Вызывает raise_logic_error()
135 Обновляет sub операцией += с 2
136 Если (sub < m_subs.size())
138   Объявляет — const sub_match<BidiIterator>& s = m_subs[sub];
139   Если (s.matched || (sub == 2))
141     Возвращает std::distance((BidiIterator)(m_base), (BidiIterator)(s.first))
144 Возвращает ~static_cast<difference_type>(0)
```

<a id="sym-1742752"></a>

## boost::match_results::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 146 · function

```
difference_type boost::match_results::position(const char_type * sub) const
```

AST · строки 146–151

```
148 Объявляет — const char_type* sub_end = sub;
149 Цикл с условием — while(*sub_end)
149   Операция — ++sub_end
150 Возвращает position(named_subexpression_index(sub, sub_end))
```

<a id="sym-1742753"></a>

## boost::match_results::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 153 · function

```
difference_type boost::match_results::position(const charT * sub) const
```

AST · строки 153–158

```
155 Объявляет — const charT* sub_end = sub;
156 Цикл с условием — while(*sub_end)
156   Операция — ++sub_end
157 Возвращает position(named_subexpression_index(sub, sub_end))
```

<a id="sym-1742754"></a>

## boost::match_results::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 160 · function

```
difference_type boost::match_results::position(const std::basic_string<charT,Traits,A> & sub) const
```

AST · строки 160–163

```
162 Возвращает position(sub.c_str())
```

<a id="sym-1742755"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 164 · function

```
string_type boost::match_results::str(int sub=0) const
```

AST · строки 164–179

```
166 Если (m_is_singular)
167   Вызывает raise_logic_error()
168 Обновляет sub операцией += с 2
169 Объявляет — string_type result;
170 Если (sub < (int)m_subs.size() && (sub > 0))
172   Объявляет — const sub_match<BidiIterator>& s = m_subs[sub];
173   Если (s.matched)
175     Записывает в result значение s.str()
178 Возвращает result
```

<a id="sym-1742756"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 180 · function

```
string_type boost::match_results::str(const char_type * sub) const
```

AST · строки 180–183

```
182 Возвращает (*this)[sub].str()
```

<a id="sym-1742757"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 185 · function

```
string_type boost::match_results::str(const std::basic_string<char_type,Traits,A> & sub) const
```

AST · строки 185–188

```
187 Возвращает (*this)[sub].str()
```

<a id="sym-1742758"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 190 · function

```
string_type boost::match_results::str(const charT * sub) const
```

AST · строки 190–193

```
192 Возвращает (*this)[sub].str()
```

<a id="sym-1742759"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 195 · function

```
string_type boost::match_results::str(const std::basic_string<charT,Traits,A> & sub) const
```

AST · строки 195–198

```
197 Возвращает (*this)[sub].str()
```

<a id="sym-1742760"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 199 · function

```
const_reference boost::match_results::operator [](int sub) const
```

AST · строки 199–209

```
201 Если (m_is_singular && m_subs.empty())
202   Вызывает raise_logic_error()
203 Обновляет sub операцией += с 2
204 Если (sub < (int)m_subs.size() && (sub >= 0))
206   Возвращает m_subs[sub]
208 Возвращает m_null
```

<a id="sym-1742761"></a>

## boost::match_results::named_subexpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 213 · function

```
const_reference boost::match_results::named_subexpression(const char_type * i,const char_type * j) const
```

AST · строки 213–224

```
218 Если (m_is_singular)
219   Вызывает raise_logic_error()
220 Объявляет — BOOST_REGEX_DETAIL_NS::named_subexpressions::range_type r = m_named_subs->equal_range(i, j);
221 Цикл с условием — while((r.first != r.second) && ((*this)[r.first->index].matched == false))
222   Операция — ++r.first
223 Возвращает r.first != r.second ? (*this)[r.first->index] : m_null
```

<a id="sym-1742762"></a>

## boost::match_results::named_subexpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 226 · function

```
const_reference boost::match_results::named_subexpression(const charT * i,const charT * j) const
```

AST · строки 226–235

```
228 Операция — static_assert(sizeof(charT) <= sizeof(char_type), "Failed internal logic");
229 Если (i == j)
230   Возвращает m_null
231 Объявляет — std::vector<char_type> s;
232 Цикл с условием — while(i != j)
233   Вызывает s.insert(s.end(), *i++)
234 Возвращает named_subexpression(&*s.begin(), &*s.begin() + s.size())
```

<a id="sym-1742763"></a>

## boost::match_results::named_subexpression_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 236 · function

```
int boost::match_results::named_subexpression_index(const char_type * i,const char_type * j) const
```

AST · строки 236–252

```
243 Если (m_is_singular)
244   Вызывает raise_logic_error()
245 Объявляет — BOOST_REGEX_DETAIL_NS::named_subexpressions::range_type s, r;
246 Записывает в s значение r = m_named_subs->equal_range(i, j)
247 Цикл с условием — while((r.first != r.second) && ((*this)[r.first->index].matched == false))
248   Операция — ++r.first
249 Если (r.first == r.second)
250   Записывает в r значение s
251 Возвращает r.first != r.second ? r.first->index : -20
```

<a id="sym-1742764"></a>

## boost::match_results::named_subexpression_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 254 · function

```
int boost::match_results::named_subexpression_index(const charT * i,const charT * j) const
```

AST · строки 254–263

```
256 Операция — static_assert(sizeof(charT) <= sizeof(char_type), "Failed internal logic");
257 Если (i == j)
258   Возвращает -20
259 Объявляет — std::vector<char_type> s;
260 Цикл с условием — while(i != j)
261   Вызывает s.insert(s.end(), *i++)
262 Возвращает named_subexpression_index(&*s.begin(), &*s.begin() + s.size())
```

<a id="sym-1742765"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 265 · function

```
const_reference boost::match_results::operator [](const std::basic_string<char_type,Traits,A> & s) const
```

AST · строки 265–268

```
267 Возвращает named_subexpression(s.c_str(), s.c_str() + s.size())
```

<a id="sym-1742766"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 269 · function

```
const_reference boost::match_results::operator [](const char_type * p) const
```

AST · строки 269–274

```
271 Объявляет — const char_type* e = p;
272 Цикл с условием — while(*e)
272   Операция — ++e
273 Возвращает named_subexpression(p, e)
```

<a id="sym-1742767"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 277 · function

```
const_reference boost::match_results::operator [](const charT * p) const
```

AST · строки 277–286

```
279 Операция — static_assert(sizeof(charT) <= sizeof(char_type), "Failed internal logic");
280 Если (*p == 0)
281   Возвращает m_null
282 Объявляет — std::vector<char_type> s;
283 Цикл с условием — while(*p)
284   Вызывает s.insert(s.end(), *p++)
285 Возвращает named_subexpression(&*s.begin(), &*s.begin() + s.size())
```

<a id="sym-1742768"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 288 · function

```
const_reference boost::match_results::operator [](const std::basic_string<charT,Traits,A> & ns) const
```

AST · строки 288–297

```
290 Операция — static_assert(sizeof(charT) <= sizeof(char_type), "Failed internal logic");
291 Если (ns.empty())
292   Возвращает m_null
293 Объявляет — std::vector<char_type> s;
294 Цикл — for(unsigned i = 0; i < ns.size(); ++i)
295   Вызывает s.insert(s.end(), ns[i])
296 Возвращает named_subexpression(&*s.begin(), &*s.begin() + s.size())
```

<a id="sym-1742769"></a>

## boost::match_results::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 299 · function

```
const_reference boost::match_results::prefix() const
```

AST · строки 299–304

```
301 Если (m_is_singular)
302   Вызывает raise_logic_error()
303 Возвращает (*this)[-1]
```

<a id="sym-1742770"></a>

## boost::match_results::suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 306 · function

```
const_reference boost::match_results::suffix() const
```

AST · строки 306–311

```
308 Если (m_is_singular)
309   Вызывает raise_logic_error()
310 Возвращает (*this)[-2]
```

<a id="sym-1742771"></a>

## boost::match_results::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 312 · function

```
const_iterator boost::match_results::begin() const
```

AST · строки 312–315

```
314 Возвращает (m_subs.size() > 2) ? (m_subs.begin() + 2) : m_subs.end()
```

<a id="sym-1742772"></a>

## boost::match_results::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 316 · function

```
const_iterator boost::match_results::end() const
```

Возвращает результат m_subs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает m_subs.end()
```

<a id="sym-1742773"></a>

## boost::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 322 · function

```
OutputIterator boost::match_results::format(OutputIterator out,Functor fmt,match_flag_type flags=format_default) const
```

AST · строки 322–331

```
326 Если (m_is_singular)
327   Вызывает raise_logic_error()
328 Операция — typedef typename BOOST_REGEX_DETAIL_NS::compute_functor_type<Functor, match_results<BidiIterator, Allocator>, OutputIterator>::type F;
329 Объявляет — F func(fmt);
330 Возвращает func(*this, out, flags)
```

<a id="sym-1742774"></a>

## boost::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 333 · function

```
string_type boost::match_results::format(Functor fmt,match_flag_type flags=format_default) const
```

AST · строки 333–345

```
335 Если (m_is_singular)
336   Вызывает raise_logic_error()
337 Объявляет — std::basic_string<char_type> result;
338 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<char_type> > i(result);
340 Операция — typedef typename BOOST_REGEX_DETAIL_NS::compute_functor_type<Functor, match_results<BidiIterator, Allocator>, BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<char_type> > >::type F;
341 Объявляет — F func(fmt);
343 Вызывает func(*this, i, flags)
344 Возвращает result
```

<a id="sym-1742775"></a>

## boost::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 348 · function

```
OutputIterator boost::match_results::format(OutputIterator out,Functor fmt,match_flag_type flags,const RegexT & re) const
```

AST · строки 348–359

```
353 Если (m_is_singular)
354   Вызывает raise_logic_error()
355 Операция — typedef ::boost::regex_traits_wrapper<typename RegexT::traits_type> traits_type;
356 Операция — typedef typename BOOST_REGEX_DETAIL_NS::compute_functor_type<Functor, match_results<BidiIterator, Allocator>, OutputIterator, traits_type>::type F;
357 Объявляет — F func(fmt);
358 Возвращает func(*this, out, flags, re.get_traits())
```

<a id="sym-1742776"></a>

## boost::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 361 · function

```
string_type boost::match_results::format(Functor fmt,match_flag_type flags,const RegexT & re) const
```

AST · строки 361–376

```
365 Если (m_is_singular)
366   Вызывает raise_logic_error()
367 Операция — typedef ::boost::regex_traits_wrapper<typename RegexT::traits_type> traits_type;
368 Объявляет — std::basic_string<char_type> result;
369 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<char_type> > i(result);
371 Операция — typedef typename BOOST_REGEX_DETAIL_NS::compute_functor_type<Functor, match_results<BidiIterator, Allocator>, BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<char_type> >, traits_type >::type F;
372 Объявляет — F func(fmt);
374 Вызывает func(*this, i, flags, re.get_traits())
375 Возвращает result
```

<a id="sym-1742777"></a>

## boost::match_results::get_last_closed_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 378 · function

```
const_reference boost::match_results::get_last_closed_paren() const
```

AST · строки 378–383

```
380 Если (m_is_singular)
381   Вызывает raise_logic_error()
382 Возвращает m_last_closed_paren == 0 ? m_null : (*this)[m_last_closed_paren]
```

<a id="sym-1742778"></a>

## boost::match_results::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 385 · function

```
allocator_type boost::match_results::get_allocator() const
```

Возвращает результат m_subs.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает m_subs.get_allocator()
```

<a id="sym-1742779"></a>

## boost::match_results::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 389 · function

```
void boost::match_results::swap(match_results & that)
```

AST · строки 389–413

```
391 Вызывает std::swap(m_subs, that.m_subs)
392 Вызывает std::swap(m_named_subs, that.m_named_subs)
393 Вызывает std::swap(m_last_closed_paren, that.m_last_closed_paren)
394 Если (m_is_singular)
396   Если (!that.m_is_singular)
398     Записывает в m_base значение that.m_base
399     Записывает в m_null значение that.m_null
402 Иначе
402   Если (that.m_is_singular)
404     Записывает в that.m_base значение m_base
405     Записывает в that.m_null значение m_null
407   Иначе
409     Вызывает std::swap(m_base, that.m_base)
410     Вызывает std::swap(m_null, that.m_null)
412 Вызывает std::swap(m_is_singular, that.m_is_singular)
```

<a id="sym-1742780"></a>

## boost::match_results::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 414 · function

```
bool boost::match_results::operator ==(const match_results & that) const
```

AST · строки 414–425

```
416 Если (m_is_singular)
418   Возвращает that.m_is_singular
420 Иначе
420   Если (that.m_is_singular)
422     Возвращает false
424 Возвращает (m_subs == that.m_subs) && (m_base == that.m_base) && (m_last_closed_paren == that.m_last_closed_paren)
```

<a id="sym-1742781"></a>

## boost::match_results::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 426 · function

```
bool boost::match_results::operator !=(const match_results & that) const
```

AST · строки 426–427

```
427 Возвращает !(*this == that)
```

<a id="sym-1742782"></a>

## boost::match_results::captures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 432 · function

```
const capture_sequence_type & boost::match_results::captures(int i) const
```

Границы Ctags · строки 432–437

```
434 Если (m_is_singular)
435   Вызывает raise_logic_error()
436 Возвращает (*this)[i].captures()
```

<a id="sym-1742783"></a>

## boost::match_results::set_second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 442 · function

```
void boost::match_results::set_second(BidiIterator i)
```

AST · строки 442–453

```
444 Вызывает BOOST_REGEX_ASSERT(m_subs.size() > 2)
445 Записывает в m_subs[2].second значение i
446 Записывает в m_subs[2].matched значение true
447 Записывает в m_subs[0].first значение i
448 Записывает в m_subs[0].matched значение (m_subs[0].first != m_subs[0].second)
449 Записывает в m_null.first значение i
450 Записывает в m_null.second значение i
451 Записывает в m_null.matched значение false
452 Записывает в m_is_singular значение false
```

<a id="sym-1742784"></a>

## boost::match_results::set_second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 455 · function

```
void boost::match_results::set_second(BidiIterator i,size_type pos,bool m=true,bool escape_k=false)
```

AST · строки 455–472

```
457 Если (pos)
458   Записывает в m_last_closed_paren значение static_cast<int>(pos)
459 Обновляет pos операцией += с 2
460 Вызывает BOOST_REGEX_ASSERT(m_subs.size() > pos)
461 Записывает в m_subs[pos].second значение i
462 Записывает в m_subs[pos].matched значение m
463 Если ((pos == 2) && !escape_k)
465   Записывает в m_subs[0].first значение i
466   Записывает в m_subs[0].matched значение (m_subs[0].first != m_subs[0].second)
467   Записывает в m_null.first значение i
468   Записывает в m_null.second значение i
469   Записывает в m_null.matched значение false
470   Записывает в m_is_singular значение false
```

<a id="sym-1742785"></a>

## boost::match_results::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 473 · function

```
void boost::match_results::set_size(size_type n,BidiIterator i,BidiIterator j)
```

AST · строки 473–490

```
475 Объявляет — value_type v(j);
476 Объявляет — size_type len = m_subs.size();
477 Если (len > n + 2)
479   Вызывает m_subs.erase(m_subs.begin()+n+2, m_subs.end())
480   Вызывает std::fill(m_subs.begin(), m_subs.end(), v)
482 Иначе
484   Вызывает std::fill(m_subs.begin(), m_subs.end(), v)
485   Если (n+2 != len)
486     Вызывает m_subs.insert(m_subs.end(), n+2-len, v)
488 Записывает в m_subs[1].first значение i
489 Записывает в m_last_closed_paren значение 0
```

<a id="sym-1742786"></a>

## boost::match_results::set_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 491 · function

```
void boost::match_results::set_base(BidiIterator pos)
```

Выполняет присваивание m_base из pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–494

```
493 Записывает в m_base значение pos
```

<a id="sym-1742787"></a>

## boost::match_results::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 495 · function

```
BidiIterator boost::match_results::base() const
```

AST · строки 495–498

```
497 Возвращает m_base
```

<a id="sym-1742788"></a>

## boost::match_results::set_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 499 · function

```
void boost::match_results::set_first(BidiIterator i)
```

AST · строки 499–513

```
501 Вызывает BOOST_REGEX_ASSERT(m_subs.size() > 2)
503 Записывает в m_subs[1].second значение i
504 Записывает в m_subs[1].matched значение (m_subs[1].first != i)
506 Записывает в m_subs[2].first значение i
508 Цикл — for(size_type n = 3; n < m_subs.size(); ++n)
510   Записывает в m_subs[n].first значение m_subs[n].second = m_subs[0].second
511   Записывает в m_subs[n].matched значение false
```

<a id="sym-1742789"></a>

## boost::match_results::set_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 514 · function

```
void boost::match_results::set_first(BidiIterator i,size_type pos,bool escape_k=false)
```

AST · строки 514–528

```
516 Вызывает BOOST_REGEX_ASSERT(pos+2 < m_subs.size())
517 Если (pos || escape_k)
519   Записывает в m_subs[pos+2].first значение i
520   Если (escape_k)
522     Записывает в m_subs[1].second значение i
523     Записывает в m_subs[1].matched значение (m_subs[1].first != m_subs[1].second)
526 Иначе
527   Вызывает set_first(i)
```

<a id="sym-1742790"></a>

## boost::match_results::maybe_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 529 · prototype

```
void boost::match_results::maybe_assign(const match_results<BidiIterator,Allocator> & m)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742793)

<a id="sym-1742791"></a>

## boost::match_results::set_named_subs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 531 · function

```
void boost::match_results::set_named_subs(std::shared_ptr<named_sub_type> subs)
```

Выполняет присваивание m_named_subs из subs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–534

```
533 Записывает в m_named_subs значение subs
```

<a id="sym-1742792"></a>

## boost::match_results::raise_logic_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 540 · function

```
void boost::match_results::raise_logic_error()
```

AST · строки 540–548

```
542 Объявляет — std::logic_error e("Attempt to access an uninitialized boost::match_results<> class.");
543 Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
544   Вызывает boost::throw_exception(e)
545   Ветка препроцессора — #else
546     Выбрасывает исключение — throw e;
```

<a id="sym-1742793"></a>

## boost::match_results::maybe_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 560 · function

```
void boost::match_results::maybe_assign(const match_results<BidiIterator,Allocator> & m)
```

AST · строки 560–644

```
562 Если (m_is_singular)
564   Записывает в *this значение m
565   Завершает вызов без значения
567 Объявляет — const_iterator p1, p2;
568 Записывает в p1 значение begin()
569 Записывает в p2 значение m.begin()
580 Объявляет — BidiIterator l_end = this->suffix().second;
581 Объявляет — BidiIterator l_base = (p1->first == l_end) ? this->prefix().first : (*this)[0].first;
582 Объявляет — difference_type len1 = 0;
583 Объявляет — difference_type len2 = 0;
584 Объявляет — difference_type base1 = 0;
585 Объявляет — difference_type base2 = 0;
586 Объявляет — std::size_t i;
587 Цикл — for(i = 0; i < size(); ++i, ++p1, ++p2)
596   Если (p1->first == l_end)
598     Если (p2->first != l_end)
602       Записывает в base1 значение 1
603       Записывает в base2 значение 0
604       Выходит из ближайшего цикла или switch — break;
606     Иначе
610       Если ((p1->matched == false) && (p2->matched == true))
611         Выходит из ближайшего цикла или switch — break;
612       Если ((p1->matched == true) && (p2->matched == false))
613         Завершает вызов без значения
614       Переходит к следующей итерации — continue;
617   Иначе
617     Если (p2->first == l_end)
620       Завершает вызов без значения
622   Записывает в base1 значение std::distance(l_base, p1->first)
623   Записывает в base2 значение std::distance(l_base, p2->first)
624   Вызывает BOOST_REGEX_ASSERT(base1 >= 0)
625   Вызывает BOOST_REGEX_ASSERT(base2 >= 0)
626   Если (base1 < base2)
626     Завершает вызов без значения
627   Если (base2 < base1)
627     Выходит из ближайшего цикла или switch — break;
629   Записывает в len1 значение std::distance((BidiIterator)p1->first, (BidiIterator)p1->second)
630   Записывает в len2 значение std::distance((BidiIterator)p2->first, (BidiIterator)p2->second)
631   Вызывает BOOST_REGEX_ASSERT(len1 >= 0)
632   Вызывает BOOST_REGEX_ASSERT(len2 >= 0)
633   Если ((len1 != len2) || ((p1->matched == false) && (p2->matched == true)))
634     Выходит из ближайшего цикла или switch — break;
635   Если ((p1->matched == true) && (p2->matched == false))
636     Завершает вызов без значения
638 Если (i == size())
639   Завершает вызов без значения
640 Если (base2 < base1)
641   Записывает в *this значение m
642 Иначе
642   Если ((len2 > len1) || ((p1->matched == false) && (p2->matched == true)) )
643     Записывает в *this значение m
```

<a id="sym-1742794"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 647 · function

```
void boost::swap(match_results<BidiIterator,Allocator> & a,match_results<BidiIterator,Allocator> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 647–650

```
649 Вызывает a.swap(b)
```

<a id="sym-1742795"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/match_results.hpp, строка 654 · function

```
std::basic_ostream<charT,traits> & boost::operator <<(std::basic_ostream<charT,traits> & os,const match_results<BidiIterator,Allocator> & s)
```

AST · строки 654–658

```
657 Возвращает (os << s.str())
```

<a id="sym-1742796"></a>

## boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::~mem_block_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/mem_block_cache.hpp, строка 43 · function

```
boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::~mem_block_cache()
```

AST · строки 43–48

```
45 Цикл — for (size_t i = 0;i < BOOST_REGEX_MAX_CACHE_BLOCKS; ++i)
46   Если (cache[i].load())
46     Вызывает ::operator delete(cache[i].load())
```

<a id="sym-1742797"></a>

## boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/mem_block_cache.hpp, строка 49 · function

```
void * boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::get()
```

AST · строки 49–58

```
51 Цикл — for (size_t i = 0;i < BOOST_REGEX_MAX_CACHE_BLOCKS; ++i)
52   Объявляет — void* p = cache[i].load();
53   Если (p != NULL)
54     Если (cache[i].compare_exchange_strong(p, NULL))
54       Возвращает p
57 Возвращает ::operator new(BOOST_REGEX_BLOCKSIZE)
```

<a id="sym-1742798"></a>

## boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/mem_block_cache.hpp, строка 59 · function

```
void boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::put(void * ptr)
```

AST · строки 59–68

```
61 Цикл — for (size_t i = 0;i < BOOST_REGEX_MAX_CACHE_BLOCKS; ++i)
62   Объявляет — void* p = cache[i].load();
63   Если (p == NULL)
64     Если (cache[i].compare_exchange_strong(p, ptr))
64       Завершает вызов без значения
67 Вызывает ::operator delete(ptr)
```

<a id="sym-1742799"></a>

## boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/mem_block_cache.hpp, строка 70 · function

```
mem_block_cache & boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::instance()
```

Границы Ctags · строки 70–74

```
72 Объявляет — static mem_block_cache block_cache = { { {nullptr} } };
73 Возвращает block_cache
```

<a id="sym-1742800"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_mem_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/mem_block_cache.hpp, строка 146 · function

```
void * boost::BOOST_REGEX_DETAIL_NS::get_mem_block()
```

AST · строки 146–149

```
148 Возвращает ::operator new(BOOST_REGEX_BLOCKSIZE)
```

<a id="sym-1742801"></a>

## boost::BOOST_REGEX_DETAIL_NS::put_mem_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/mem_block_cache.hpp, строка 151 · function

```
void boost::BOOST_REGEX_DETAIL_NS::put_mem_block(void * p)
```

AST · строки 151–154

```
153 Вызывает ::operator delete(p)
```

<a id="sym-1742802"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_mem_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/mem_block_cache.hpp, строка 158 · function

```
void * boost::BOOST_REGEX_DETAIL_NS::get_mem_block()
```

AST · строки 158–161

```
160 Возвращает mem_block_cache::instance().get()
```

<a id="sym-1742803"></a>

## boost::BOOST_REGEX_DETAIL_NS::put_mem_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/mem_block_cache.hpp, строка 163 · function

```
void boost::BOOST_REGEX_DETAIL_NS::put_mem_block(void * p)
```

AST · строки 163–166

```
165 Вызывает mem_block_cache::instance().put(p)
```

<a id="sym-1742804"></a>

## boost::object_cache::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/object_cache.hpp, строка 44 · prototype

```
std::shared_ptr<Object const> boost::object_cache::get(const Key & k,size_type l_max_cache_size)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742806)

<a id="sym-1742805"></a>

## boost::object_cache::do_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/object_cache.hpp, строка 47 · prototype

```
std::shared_ptr<Object const> boost::object_cache::do_get(const Key & k,size_type l_max_cache_size)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742807)

<a id="sym-1742806"></a>

## boost::object_cache::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/object_cache.hpp, строка 65 · function

```
std::shared_ptr<Object const> boost::object_cache::get(const Key & k,size_type l_max_cache_size)
```

AST · строки 65–74

```
67 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
68   Объявляет — static std::mutex mut;
69   Объявляет — std::lock_guard<std::mutex> l(mut);
70   Возвращает do_get(k, l_max_cache_size)
71   Ветка препроцессора — #else
72     Возвращает do_get(k, l_max_cache_size)
```

<a id="sym-1742807"></a>

## boost::object_cache::do_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/object_cache.hpp, строка 80 · function

```
std::shared_ptr<Object const> boost::object_cache::do_get(const Key & k,size_type l_max_cache_size)
```

AST · строки 80–156

```
82 Операция — typedef typename object_cache<Key, Object>::data object_data;
83 Операция — typedef typename map_type::size_type map_size_type;
84 Объявляет — static object_data s_data;
89 Объявляет — map_iterator mpos = s_data.index.find(k);
90 Если (mpos != s_data.index.end())
96   Если (--(s_data.cont.end()) != mpos->second)
99     Объявляет — list_type temp;
100     Вызывает temp.splice(temp.end(), s_data.cont, mpos->second)
102     Вызывает s_data.cont.splice(s_data.cont.end(), temp, temp.begin())
103     Вызывает BOOST_REGEX_ASSERT(*(s_data.cont.back().second) == k)
105     Записывает в mpos->second значение --(s_data.cont.end())
106     Вызывает BOOST_REGEX_ASSERT(&(mpos->first) == mpos->second->second)
107     Вызывает BOOST_REGEX_ASSERT(&(mpos->first) == s_data.cont.back().second)
109   Возвращает s_data.cont.back().first
115 Объявляет — std::shared_ptr<Object const> result(new Object(k));
119 Вызывает s_data.cont.push_back(value_type(result, static_cast<Key const*>(0)))
120 Вызывает s_data.index.insert(std::make_pair(k, --(s_data.cont.end())))
121 Записывает в s_data.cont.back().second значение &(s_data.index.find(k)->first)
122 Объявляет — map_size_type s = s_data.index.size();
123 Вызывает BOOST_REGEX_ASSERT(s_data.index[k]->first.get() == result.get())
124 Вызывает BOOST_REGEX_ASSERT(&(s_data.index.find(k)->first) == s_data.cont.back().second)
125 Вызывает BOOST_REGEX_ASSERT(s_data.index.find(k)->first == k)
126 Если (s > l_max_cache_size)
133   Объявляет — list_iterator pos = s_data.cont.begin();
134   Объявляет — list_iterator last = s_data.cont.end();
135   Цикл с условием — while((pos != last) && (s > l_max_cache_size))
137     Если (pos->first.use_count() == 1)
139       Объявляет — list_iterator condemmed(pos);
140       Операция — ++pos
143       Вызывает BOOST_REGEX_ASSERT(s_data.index.find(*(condemmed->second)) != s_data.index.end())
144       Вызывает s_data.index.erase(*(condemmed->second))
145       Вызывает s_data.cont.erase(condemmed)
146       Операция — --s
148     Иначе
149       Операция — ++pos
151   Вызывает BOOST_REGEX_ASSERT(s_data.index[k]->first.get() == result.get())
152   Вызывает BOOST_REGEX_ASSERT(&(s_data.index.find(k)->first) == s_data.cont.back().second)
153   Вызывает BOOST_REGEX_ASSERT(s_data.index.find(k)->first == k)
155 Возвращает result
```

<a id="sym-1742808"></a>

## boost::regex_error::regex_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/pattern_except.hpp, строка 43 · function

```
boost::regex_error::regex_error(const std::string & s,regex_constants::error_type err=regex_constants::error_unknown,std::ptrdiff_t pos=0)
```

AST · строки 43–48

```
44 Инициализирует — : std::runtime_error(s) , m_error_code(err) , m_position(pos)
47 Пустое тело функции.
```

<a id="sym-1742809"></a>

## boost::regex_error::regex_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/pattern_except.hpp, строка 49 · function

```
boost::regex_error::regex_error(regex_constants::error_type err)
```

AST · строки 49–54

```
50 Инициализирует — : std::runtime_error(::boost::BOOST_REGEX_DETAIL_NS::get_default_error_string(err)) , m_error_code(err) , m_position(0)
53 Пустое тело функции.
```

<a id="sym-1742810"></a>

## boost::regex_error::~regex_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/pattern_except.hpp, строка 55 · function

```
boost::regex_error::~regex_error()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1742811"></a>

## boost::regex_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/pattern_except.hpp, строка 56 · function

```
regex_constants::error_type boost::regex_error::code() const
```

AST · строки 56–57

```
57 Возвращает m_error_code
```

<a id="sym-1742812"></a>

## boost::regex_error::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/pattern_except.hpp, строка 58 · function

```
std::ptrdiff_t boost::regex_error::position() const
```

AST · строки 58–59

```
59 Возвращает m_position
```

<a id="sym-1742813"></a>

## boost::regex_error::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/pattern_except.hpp, строка 60 · function

```
void boost::regex_error::raise() const
```

AST · строки 60–69

```
62 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
63   Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
64     Вызывает ::boost::throw_exception(*this)
65     Ветка препроцессора — #else
66       Выбрасывает исключение — throw* this;
```

<a id="sym-1742814"></a>

## boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/pattern_except.hpp, строка 81 · function

```
void boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(const E & ex)
```

AST · строки 81–88

```
83 Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
84   Вызывает ::boost::throw_exception(ex)
85   Ветка препроцессора — #else
86     Выбрасывает исключение — throw ex;
```

<a id="sym-1742815"></a>

## boost::BOOST_REGEX_DETAIL_NS::raise_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/pattern_except.hpp, строка 91 · function

```
void boost::BOOST_REGEX_DETAIL_NS::raise_error(const traits & t,regex_constants::error_type code)
```

AST · строки 91–96

```
93 Операция — (void)t
94 Объявляет — regex_error e(t.error_string(code), code, 0);
95 Вызывает ::boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(e)
```

<a id="sym-1742816"></a>

## boost::BOOST_REGEX_DETAIL_NS::verify_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 37 · function

```
void boost::BOOST_REGEX_DETAIL_NS::verify_options(boost::regex_constants::syntax_option_type,match_flag_type mf)
```

AST · строки 37–51

```
42 Если ((mf & match_extra) && (mf & match_posix))
44   Объявляет — std::logic_error msg("Usage Error: Can't mix regular expression captures with POSIX matching rules");
45   Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
46     Вызывает throw_exception(msg)
47     Ветка препроцессора — #else
48       Выбрасывает исключение — throw msg;
```

<a id="sym-1742817"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 56 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(charT c,const unsigned char * map,unsigned char mask)
```

AST · строки 56–59

```
58 Возвращает ((c < static_cast<charT>(0)) ? true : ((c >= static_cast<charT>(1 << CHAR_BIT)) ? true : map[c] & mask))
```

<a id="sym-1742818"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 60 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(char c,const unsigned char * map,unsigned char mask)
```

AST · строки 60–63

```
62 Возвращает map[(unsigned char)c] & mask
```

<a id="sym-1742819"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 64 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(signed char c,const unsigned char * map,unsigned char mask)
```

AST · строки 64–67

```
66 Возвращает map[(unsigned char)c] & mask
```

<a id="sym-1742820"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 68 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(unsigned char c,const unsigned char * map,unsigned char mask)
```

AST · строки 68–71

```
70 Возвращает map[c] & mask
```

<a id="sym-1742821"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 72 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(unsigned short c,const unsigned char * map,unsigned char mask)
```

AST · строки 72–75

```
74 Возвращает ((c >= (1 << CHAR_BIT)) ? true : map[c] & mask)
```

<a id="sym-1742822"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 77 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(wchar_t c,const unsigned char * map,unsigned char mask)
```

AST · строки 77–80

```
79 Возвращает ((c >= static_cast<wchar_t>(1u << CHAR_BIT)) ? true : map[c] & mask)
```

<a id="sym-1742823"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 83 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(unsigned int c,const unsigned char * map,unsigned char mask)
```

AST · строки 83–86

```
85 Возвращает (((c >= static_cast<unsigned int>(1u << CHAR_BIT)) ? true : map[c] & mask))
```

<a id="sym-1742824"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 90 · function

```
int boost::BOOST_REGEX_DETAIL_NS::string_compare(const std::basic_string<C,T,A> & s,const C * p)
```

AST · строки 90–98

```
92 Если (0 == *p)
94   Если (s.empty() || ((s.size() == 1) && (s[0] == 0)))
95     Возвращает 0
97 Возвращает s.compare(p)
```

<a id="sym-1742825"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 100 · function

```
int boost::BOOST_REGEX_DETAIL_NS::string_compare(const Seq & s,const C * p)
```

AST · строки 100–108

```
102 Объявляет — std::size_t i = 0;
103 Цикл с условием — while((i < s.size()) && (p[i] == s[i]))
105   Операция — ++i
107 Возвращает (i == s.size()) ? -(int)p[i] : (int)s[i] - (int)p[i]
```

<a id="sym-1742826"></a>

## boost::BOOST_REGEX_DETAIL_NS::re_skip_past_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 112 · function

```
const charT * boost::BOOST_REGEX_DETAIL_NS::re_skip_past_null(const charT * p)
```

AST · строки 112–116

```
114 Цикл с условием — while (*p != static_cast<charT>(0))
114   Операция — ++p
115 Возвращает ++p
```

<a id="sym-1742827"></a>

## boost::BOOST_REGEX_DETAIL_NS::re_is_set_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 119 · function

```
iterator boost::BOOST_REGEX_DETAIL_NS::re_is_set_member(iterator next,iterator last,const re_set_long<char_classT> * set_,const regex_data<charT,traits_type> & e,bool icase)
```

AST · строки 119–228

```
124 Объявляет — const charT* p = reinterpret_cast<const charT*>(set_+1);
125 Объявляет — iterator ptr;
126 Объявляет — unsigned int i;
129 Если (next == last)
129   Возвращает next
131 Операция — typedef typename traits_type::string_type traits_string_type;
132 Объявляет — const ::boost::regex_traits_wrapper<traits_type>& traits_inst = *(e.m_ptraits);
136 Операция — (void)traits_inst
140 Цикл — for(i = 0; i < set_->csingles; ++i)
142   Записывает в ptr значение next
143   Если (*p == static_cast<charT>(0))
146     Если (traits_inst.translate(*ptr, icase))
148       Операция — ++p
149       Переходит к следующей итерации — continue;
151     Возвращает set_->isnot ? next : (ptr == next) ? ++next : ptr
153   Иначе
155     Цикл с условием — while(*p && (ptr != last))
157       Если (traits_inst.translate(*ptr, icase) != *p)
158         Выходит из ближайшего цикла или switch — break;
159       Операция — ++p
160       Операция — ++ptr
163     Если (*p == static_cast<charT>(0))
164       Возвращает set_->isnot ? next : (ptr == next) ? ++next : ptr
166     Записывает в p значение re_skip_past_null(p)
170 Объявляет — charT col = traits_inst.translate(*next, icase);
173 Если (set_->cranges || set_->cequivalents)
175   Объявляет — traits_string_type s1;
178   Если (set_->cranges)
180     Если ((e.m_flags & regex_constants::collate) == 0)
181       Вызывает s1.assign(1, col)
182     Иначе
184       Объявляет — charT a[2] = { col, charT(0), };
185       Записывает в s1 значение traits_inst.transform(a, a + 1)
187     Цикл — for(i = 0; i < set_->cranges; ++i)
189       Если (STR_COMP(s1, p) >= 0)
191         Тело цикла — do
191           Операция — ++p
191         Условие продолжения — (*p)
192         Операция — ++p
193         Если (STR_COMP(s1, p) <= 0)
194           Возвращает set_->isnot ? next : ++next
196       Иначе
199         Тело цикла — do
199           Операция — ++p
199         Условие продолжения — (*p)
200         Операция — ++p
203       Тело цикла — do
203         Операция — ++p
203       Условие продолжения — (*p)
204       Операция — ++p
209   Если (set_->cequivalents)
211     Объявляет — charT a[2] = { col, charT(0), };
212     Записывает в s1 значение traits_inst.transform_primary(a, a +1)
213     Цикл — for(i = 0; i < set_->cequivalents; ++i)
215       Если (STR_COMP(s1, p) == 0)
216         Возвращает set_->isnot ? next : ++next
218       Тело цикла — do
218         Операция — ++p
218       Условие продолжения — (*p)
219       Операция — ++p
223 Если (traits_inst.isctype(col, set_->cclasses) == true)
224   Возвращает set_->isnot ? next : ++next
225 Если ((set_->cnclasses != 0) && (traits_inst.isctype(col, set_->cnclasses) == false))
226   Возвращает set_->isnot ? next : ++next
227 Возвращает set_->isnot ? ++next : next
```

<a id="sym-1742828"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::unwind_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 239 · function

```
repeater_count * boost::BOOST_REGEX_DETAIL_NS::repeater_count::unwind_until(int n,repeater_count * p,int current_recursion_id)
```

AST · строки 239–255

```
241 Цикл с условием — while(p && (p->state_id != n))
243   Если (-2 - current_recursion_id == p->state_id)
244     Возвращает 0
245   Записывает в p значение p->next
246   Если (p && (p->state_id < 0))
248     Записывает в p значение unwind_until(p->state_id, p, current_recursion_id)
249     Если (!p)
250       Возвращает p
251     Записывает в p значение p->next
254 Возвращает p
```

<a id="sym-1742829"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 257 · function

```
boost::BOOST_REGEX_DETAIL_NS::repeater_count::repeater_count(repeater_count ** s)
```

AST · строки 257–257

```
257 Инициализирует — : stack(s), next(0), state_id(-1), count(0), start_pos()
257 Пустое тело функции.
```

<a id="sym-1742830"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 259 · function

```
boost::BOOST_REGEX_DETAIL_NS::repeater_count::repeater_count(int i,repeater_count ** s,BidiIterator start,int current_recursion_id)
```

AST · строки 259–280

```
260 Инициализирует — : start_pos(start)
262 Записывает в state_id значение i
263 Записывает в stack значение s
264 Записывает в next значение *stack
265 Записывает в *stack значение this
266 Если ((state_id > next->state_id) && (next->state_id >= 0))
267   Записывает в count значение 0
268 Иначе
270   Объявляет — repeater_count* p = next;
271   Записывает в p значение unwind_until(state_id, p, current_recursion_id)
272   Если (p)
274     Записывает в count значение p->count
275     Записывает в start_pos значение p->start_pos
277   Иначе
278     Записывает в count значение 0
```

<a id="sym-1742831"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::~repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 281 · function

```
boost::BOOST_REGEX_DETAIL_NS::repeater_count::~repeater_count()
```

AST · строки 281–285

```
283 Если (next)
284   Записывает в *stack значение next
```

<a id="sym-1742832"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::get_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 286 · function

```
std::size_t boost::BOOST_REGEX_DETAIL_NS::repeater_count::get_count()
```

AST · строки 286–286

```
286 Возвращает count
```

<a id="sym-1742833"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 287 · function

```
int boost::BOOST_REGEX_DETAIL_NS::repeater_count::get_id()
```

AST · строки 287–287

```
287 Возвращает state_id
```

<a id="sym-1742834"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 288 · function

```
std::size_t boost::BOOST_REGEX_DETAIL_NS::repeater_count::operator ++()
```

AST · строки 288–288

```
288 Возвращает ++count
```

<a id="sym-1742835"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::check_null_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 289 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::repeater_count::check_null_repeat(const BidiIterator & pos,std::size_t max)
```

AST · строки 289–300

```
294 Объявляет — bool result = (count == 0) ? false : (pos == start_pos);
295 Если (result)
296   Записывает в count значение max
297 Иначе
298   Записывает в start_pos значение pos
299 Возвращает result
```

<a id="sym-1742836"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::perl_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 357 · function

```
boost::BOOST_REGEX_DETAIL_NS::perl_matcher::perl_matcher(BidiIterator first,BidiIterator end,match_results<BidiIterator,Allocator> & what,const basic_regex<char_type,traits> & e,match_flag_type f,BidiIterator l_base)
```

AST · строки 357–368

```
362 Инициализирует — : m_result(what), base(first), last(end), position(first), backstop(l_base), re(e), traits_inst(e.get_traits()), m_independent(false), next_count(&rep_obj), rep_obj(&next_count) , m_recursions(0)
367 Вызывает construct_init(e, f)
```

<a id="sym-1742837"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 370 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741554) · [вариант 2](symbols-1743.md#sym-1742927)

<a id="sym-1742838"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 371 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741556) · [вариант 2](symbols-1743.md#sym-1742929)

<a id="sym-1742839"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::setf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 373 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::setf(match_flag_type f)
```

AST · строки 373–374

```
374 Обновляет m_match_flags операцией |= с f
```

<a id="sym-1742840"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unsetf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 375 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unsetf(match_flag_type f)
```

AST · строки 375–376

```
376 Обновляет m_match_flags операцией &= с ~f
```

<a id="sym-1742841"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::construct_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 379 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::construct_init(const basic_regex<char_type,traits> & e,match_flag_type f)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741550) · [вариант 2](symbols-1743.md#sym-1742924)

Употребления имени в той же области · [строка 406](symbols-1742.md#sym-1741460) · [строка 367](symbols-1743.md#sym-1742836)

<a id="sym-1742842"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 381 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_imp()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741557) · [вариант 2](symbols-1743.md#sym-1742930)

Употребления имени в той же области · [строка 255](symbols-1742.md#sym-1741556) · [строка 216](symbols-1743.md#sym-1742929)

<a id="sym-1742843"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 382 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_imp()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741555) · [вариант 2](symbols-1743.md#sym-1742928)

Употребления имени в той же области · [строка 205](symbols-1742.md#sym-1741554) · [строка 172](symbols-1743.md#sym-1742927)

<a id="sym-1742844"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 383 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count(std::random_access_iterator_tag *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741551) · [вариант 2](symbols-1743.md#sym-1742925)

Употребления имени в той же области · [строка 68](symbols-1742.md#sym-1741550) · [строка 56](symbols-1743.md#sym-1742924)

<a id="sym-1742845"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 384 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count(void *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741552) · [вариант 2](symbols-1743.md#sym-1742926)

Употребления имени в той же области · [строка 68](symbols-1742.md#sym-1741550) · [строка 56](symbols-1743.md#sym-1742924)

<a id="sym-1742846"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 385 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_prefix()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741558) · [вариант 2](symbols-1743.md#sym-1742931)

Употребления имени в той же области · [строка 852](symbols-1742.md#sym-1741580) · [строка 941](symbols-1742.md#sym-1741583) · [строка 1001](symbols-1742.md#sym-1741584) · [строка 813](symbols-1743.md#sym-1742953)

<a id="sym-1742847"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 386 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741600) · [вариант 2](symbols-1742.md#sym-1741651) · [вариант 3](symbols-1743.md#sym-1742973)

Употребления имени в той же области · [строка 348](symbols-1742.md#sym-1741558) · [строка 361](symbols-1742.md#sym-1741654) · [строка 306](symbols-1743.md#sym-1742931)

<a id="sym-1742848"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 389 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741612) · [вариант 2](symbols-1742.md#sym-1741652) · [вариант 3](symbols-1743.md#sym-1742985)

Комментарий исходника

```
match procs, stored in s_match_vtable:
```

<a id="sym-1742849"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 390 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741621) · [вариант 2](symbols-1742.md#sym-1741662) · [вариант 3](symbols-1743.md#sym-1742994)

Употребления имени в той же области · [строка 1190](symbols-1742.md#sym-1741625) · [строка 1083](symbols-1742.md#sym-1741667) · [строка 1181](symbols-1743.md#sym-1742998)

<a id="sym-1742850"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 391 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_literal()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741559) · [вариант 2](symbols-1743.md#sym-1742932)

<a id="sym-1742851"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 392 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_start_line()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741560) · [вариант 2](symbols-1743.md#sym-1742933)

<a id="sym-1742852"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_end_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 393 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_end_line()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741561) · [вариант 2](symbols-1743.md#sym-1742934)

<a id="sym-1742853"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_wild

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 394 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_wild()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741562) · [вариант 2](symbols-1743.md#sym-1742935)

<a id="sym-1742854"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 395 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741622) · [вариант 2](symbols-1742.md#sym-1741663) · [вариант 3](symbols-1743.md#sym-1742995)

<a id="sym-1742855"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 396 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_boundary()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741563) · [вариант 2](symbols-1743.md#sym-1742936)

<a id="sym-1742856"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_within_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 397 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_within_word()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741564) · [вариант 2](symbols-1743.md#sym-1742937)

<a id="sym-1742857"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 398 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_start()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741565) · [вариант 2](symbols-1743.md#sym-1742938)

<a id="sym-1742858"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 399 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_end()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741566) · [вариант 2](symbols-1743.md#sym-1742939)

<a id="sym-1742859"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 400 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_start()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741567) · [вариант 2](symbols-1743.md#sym-1742940)

<a id="sym-1742860"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 401 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_end()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741568) · [вариант 2](symbols-1743.md#sym-1742941)

<a id="sym-1742861"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 402 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backref()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741569) · [вариант 2](symbols-1743.md#sym-1742942)

<a id="sym-1742862"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 403 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741570) · [вариант 2](symbols-1743.md#sym-1742943)

<a id="sym-1742863"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 404 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741571) · [вариант 2](symbols-1743.md#sym-1742944)

<a id="sym-1742864"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_jump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 405 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_jump()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741572) · [вариант 2](symbols-1743.md#sym-1742945)

<a id="sym-1742865"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 406 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741613) · [вариант 2](symbols-1742.md#sym-1741653) · [вариант 3](symbols-1743.md#sym-1742986)

<a id="sym-1742866"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 407 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741614) · [вариант 2](symbols-1742.md#sym-1741654) · [вариант 3](symbols-1743.md#sym-1742987)

<a id="sym-1742867"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 408 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_combining()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741573) · [вариант 2](symbols-1743.md#sym-1742946)

<a id="sym-1742868"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_soft_buffer_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 409 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_soft_buffer_end()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741574) · [вариант 2](symbols-1743.md#sym-1742947)

<a id="sym-1742869"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_restart_continue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 410 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_restart_continue()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741575) · [вариант 2](symbols-1743.md#sym-1742948)

<a id="sym-1742870"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 411 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741619) · [вариант 2](symbols-1742.md#sym-1741659) · [вариант 3](symbols-1743.md#sym-1742992)

<a id="sym-1742871"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 412 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741618) · [вариант 2](symbols-1742.md#sym-1741658) · [вариант 3](symbols-1743.md#sym-1742991)

<a id="sym-1742872"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 413 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741617) · [вариант 2](symbols-1742.md#sym-1741657) · [вариант 3](symbols-1743.md#sym-1742990)

<a id="sym-1742873"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 414 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741616) · [вариант 2](symbols-1742.md#sym-1741656) · [вариант 3](symbols-1743.md#sym-1742989)

<a id="sym-1742874"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 415 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741615) · [вариант 2](symbols-1742.md#sym-1741655) · [вариант 3](symbols-1743.md#sym-1742988)

Употребления имени в той же области · [строка 751](symbols-1742.md#sym-1741616) · [строка 488](symbols-1742.md#sym-1741656) · [строка 742](symbols-1743.md#sym-1742989)

<a id="sym-1742875"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 416 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_dispatch()
```

AST · строки 416–419

```
418 Возвращает ::boost::is_random_access_iterator<BidiIterator>::value ? match_dot_repeat_fast() : match_dot_repeat_slow()
```

<a id="sym-1742876"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backstep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 420 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backstep()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741576) · [вариант 2](symbols-1743.md#sym-1742949)

<a id="sym-1742877"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_assert_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 421 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_assert_backref()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741577) · [вариант 2](symbols-1743.md#sym-1742950)

<a id="sym-1742878"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 422 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741611) · [вариант 2](symbols-1742.md#sym-1741666) · [вариант 3](symbols-1743.md#sym-1742984)

<a id="sym-1742879"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 423 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741620) · [вариант 2](symbols-1742.md#sym-1741661) · [вариант 3](symbols-1743.md#sym-1742993)

<a id="sym-1742880"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 424 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_fail()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741578) · [вариант 2](symbols-1743.md#sym-1742951)

<a id="sym-1742881"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 425 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_accept()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741579) · [вариант 2](symbols-1743.md#sym-1742952)

<a id="sym-1742882"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 426 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741623) · [вариант 2](symbols-1742.md#sym-1741664) · [вариант 3](symbols-1743.md#sym-1742996)

<a id="sym-1742883"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 427 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741624) · [вариант 2](symbols-1742.md#sym-1741665) · [вариант 3](symbols-1743.md#sym-1742997)

<a id="sym-1742884"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 428 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren(int index,bool match=true)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741625) · [вариант 2](symbols-1742.md#sym-1741667) · [вариант 3](symbols-1743.md#sym-1742998)

Употребления имени в той же области · [строка 827](symbols-1742.md#sym-1741579) · [строка 788](symbols-1743.md#sym-1742952)

<a id="sym-1742885"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 431 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_any()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741580) · [вариант 2](symbols-1743.md#sym-1742953)

Комментарий исходника

```
find procs stored in s_find_vtable:
```

<a id="sym-1742886"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 432 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_word()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741581) · [вариант 2](symbols-1743.md#sym-1742954)

<a id="sym-1742887"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 433 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_line()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741582) · [вариант 2](symbols-1743.md#sym-1742955)

<a id="sym-1742888"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 434 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_buf()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741583) · [вариант 2](symbols-1743.md#sym-1742956)

<a id="sym-1742889"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 435 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_lit()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741584) · [вариант 2](symbols-1743.md#sym-1742957)

<a id="sym-1742890"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::extend_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 491 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::extend_stack()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741601) · [вариант 2](symbols-1743.md#sym-1742974)

Употребления имени в той же области · [строка 256](symbols-1742.md#sym-1741602) · [строка 272](symbols-1742.md#sym-1741603) · [строка 287](symbols-1742.md#sym-1741604) · [строка 302](symbols-1742.md#sym-1741605)

<a id="sym-1742891"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 492 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741626) · [вариант 2](symbols-1743.md#sym-1742999)

Употребления имени в той же области · [строка 1202](symbols-1742.md#sym-1741625) · [строка 1868](symbols-1742.md#sym-1741647) · [строка 421](symbols-1743.md#sym-1742985) · [строка 1193](symbols-1743.md#sym-1742998)

<a id="sym-1742892"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 493 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_end(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741627) · [вариант 2](symbols-1743.md#sym-1743000)

<a id="sym-1742893"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 494 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_paren(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741629) · [вариант 2](symbols-1744.md#sym-1743002)

<a id="sym-1742894"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_stopper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 495 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_stopper(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741630) · [вариант 2](symbols-1744.md#sym-1743003)

<a id="sym-1742895"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 496 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_assertion(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741631) · [вариант 2](symbols-1744.md#sym-1743004)

<a id="sym-1742896"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 497 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_alt(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741632) · [вариант 2](symbols-1744.md#sym-1743005)

<a id="sym-1742897"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_repeater_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 498 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_repeater_counter(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741633) · [вариант 2](symbols-1744.md#sym-1743006)

<a id="sym-1742898"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_extra_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 499 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_extra_block(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741634) · [вариант 2](symbols-1744.md#sym-1743007)

<a id="sym-1742899"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_greedy_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 500 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_greedy_single_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741636) · [вариант 2](symbols-1744.md#sym-1743009)

<a id="sym-1742900"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_slow_dot_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 501 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_slow_dot_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741637) · [вариант 2](symbols-1744.md#sym-1743010)

<a id="sym-1742901"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_fast_dot_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 502 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_fast_dot_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741638) · [вариант 2](symbols-1744.md#sym-1743011)

<a id="sym-1742902"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_char_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 503 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_char_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741639) · [вариант 2](symbols-1744.md#sym-1743012)

<a id="sym-1742903"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_short_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 504 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_short_set_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741640) · [вариант 2](symbols-1744.md#sym-1743013)

<a id="sym-1742904"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_long_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 505 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_long_set_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741641) · [вариант 2](symbols-1744.md#sym-1743014)

<a id="sym-1742905"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_non_greedy_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 506 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_non_greedy_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741642) · [вариант 2](symbols-1744.md#sym-1743015)

<a id="sym-1742906"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 507 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741643) · [вариант 2](symbols-1744.md#sym-1743016)

<a id="sym-1742907"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 508 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_pop(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741644) · [вариант 2](symbols-1744.md#sym-1743017)

<a id="sym-1742908"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 509 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_commit(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741646) · [вариант 2](symbols-1744.md#sym-1743019)

<a id="sym-1742909"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 510 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_then(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741647) · [вариант 2](symbols-1744.md#sym-1743020)

<a id="sym-1742910"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 511 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_case(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741628) · [вариант 2](symbols-1744.md#sym-1743001)

<a id="sym-1742911"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::destroy_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 512 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::destroy_single_repeat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741635) · [вариант 2](symbols-1744.md#sym-1743008)

Употребления имени в той же области · [строка 1392](symbols-1742.md#sym-1741636) · [строка 1441](symbols-1742.md#sym-1741637) · [строка 1505](symbols-1742.md#sym-1741638) · [строка 1562](symbols-1742.md#sym-1741639)

<a id="sym-1742912"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_matched_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 513 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_matched_paren(int index,const sub_match<BidiIterator> & sub)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741602) · [вариант 2](symbols-1743.md#sym-1742975)

Употребления имени в той же области · [строка 539](symbols-1742.md#sym-1741612) · [строка 530](symbols-1743.md#sym-1742985)

<a id="sym-1742913"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_stopper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 514 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_stopper()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741604) · [вариант 2](symbols-1743.md#sym-1742977)

Употребления имени в той же области · [строка 205](symbols-1742.md#sym-1741600) · [строка 195](symbols-1743.md#sym-1742973)

<a id="sym-1742914"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 515 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_assertion(const re_syntax_base * ps,bool positive)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741605) · [вариант 2](symbols-1743.md#sym-1742978)

Употребления имени в той же области · [строка 411](symbols-1742.md#sym-1741612) · [строка 401](symbols-1743.md#sym-1742985)

<a id="sym-1742915"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 516 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_alt(const re_syntax_base * ps)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741606) · [вариант 2](symbols-1743.md#sym-1742979)

Употребления имени в той же области · [строка 583](symbols-1742.md#sym-1741613) · [строка 658](symbols-1742.md#sym-1741614) · [строка 574](symbols-1743.md#sym-1742986) · [строка 649](symbols-1743.md#sym-1742987)

<a id="sym-1742916"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 517 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_repeater_count(int i,repeater_count<BidiIterator> ** s)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741608) · [вариант 2](symbols-1743.md#sym-1742981)

Употребления имени в той же области · [строка 627](symbols-1742.md#sym-1741614) · [строка 1046](symbols-1742.md#sym-1741620) · [строка 1071](symbols-1742.md#sym-1741621) · [строка 618](symbols-1743.md#sym-1742987)

<a id="sym-1742917"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 518 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_single_repeat(std::size_t c,const re_repeat * r,BidiIterator last_position,int state_id)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741609) · [вариант 2](symbols-1743.md#sym-1742982)

Употребления имени в той же области · [строка 732](symbols-1742.md#sym-1741615) · [строка 771](symbols-1742.md#sym-1741616) · [строка 840](symbols-1742.md#sym-1741617) · [строка 914](symbols-1742.md#sym-1741618)

<a id="sym-1742918"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_non_greedy_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 519 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_non_greedy_repeat(const re_syntax_base * ps)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741607) · [вариант 2](symbols-1743.md#sym-1742980)

Употребления имени в той же области · [строка 680](symbols-1742.md#sym-1741614) · [строка 671](symbols-1743.md#sym-1742987)

<a id="sym-1742919"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 520 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion(int idx,const re_syntax_base * p,results_type * presults,results_type * presults2)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741610) · [вариант 2](symbols-1743.md#sym-1742983)

Употребления имени в той же области · [строка 1069](symbols-1742.md#sym-1741621) · [строка 1092](symbols-1742.md#sym-1741622) · [строка 1060](symbols-1743.md#sym-1742994) · [строка 1083](symbols-1743.md#sym-1742995)

<a id="sym-1742920"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 521 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_pop()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741645) · [вариант 2](symbols-1744.md#sym-1743018)

Употребления имени в той же области · [строка 1030](symbols-1742.md#sym-1741620) · [строка 1021](symbols-1743.md#sym-1742993)

<a id="sym-1742921"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_case_change

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 522 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_case_change(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741603) · [вариант 2](symbols-1743.md#sym-1742976)

Употребления имени в той же области · [строка 389](symbols-1742.md#sym-1741611) · [строка 379](symbols-1743.md#sym-1742984)

<a id="sym-1742922"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 550 · function

```
perl_matcher & boost::BOOST_REGEX_DETAIL_NS::perl_matcher::operator =(const perl_matcher &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 550–553

```
552 Возвращает *this
```

<a id="sym-1742923"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::perl_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher.hpp, строка 554 · function

```
boost::BOOST_REGEX_DETAIL_NS::perl_matcher::perl_matcher(const perl_matcher & that)
```

AST · строки 554–555

```
555 Инициализирует — : m_result(that.m_result), re(that.re), traits_inst(that.traits_inst), rep_obj(0)
555 Пустое тело функции.
```

<a id="sym-1742924"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::construct_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 39 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::construct_init(const basic_regex<char_type,traits> & e,match_flag_type f)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 39–86

```
41 Операция — typedef typename std::iterator_traits<BidiIterator>::iterator_category category;
42 Операция — typedef typename basic_regex<char_type, traits>::flag_type expression_flag_type;
44 Если (e.empty())
47   Объявляет — std::invalid_argument ex("Invalid regular expression object");
48   Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
49     Вызывает boost::throw_exception(ex)
50     Ветка препроцессора — #else
51       Выбрасывает исключение — throw e;
54 Записывает в pstate значение 0
55 Записывает в m_match_flags значение f
56 Вызывает estimate_max_state_count(static_cast<category*>(0))
57 Объявляет — expression_flag_type re_f = re.flags();
58 Записывает в icase значение re_f & regex_constants::icase
59 Если (!(m_match_flags & (match_perl|match_posix)))
61   Если ((re_f & (regbase::main_option_type|regbase::no_perl_ex)) == 0)
62     Обновляет m_match_flags операцией |= с match_perl
63   Иначе
63     Если ((re_f & (regbase::main_option_type|regbase::emacs_ex)) == (regbase::basic_syntax_group|regbase::emacs_ex))
64       Обновляет m_match_flags операцией |= с match_perl
65     Иначе
65       Если ((re_f & (regbase::main_option_type|regbase::literal)) == (regbase::literal))
66         Обновляет m_match_flags операцией |= с match_perl
67       Иначе
68         Обновляет m_match_flags операцией |= с match_posix
70 Если (m_match_flags & match_posix)
72   Вызывает m_temp_match.reset(new match_results<BidiIterator, Allocator>())
73   Записывает в m_presult значение m_temp_match.get()
75 Иначе
76   Записывает в m_presult значение &m_result
77 Записывает в m_stack_base значение 0
78 Записывает в m_backup_state значение 0
80 Записывает в m_word_mask значение re.get_data().m_word_mask
82 Записывает в match_any_mask значение static_cast<unsigned char>((f & match_not_dot_newline) ? BOOST_REGEX_DETAIL_NS::test_not_newline : BOOST_REGEX_DETAIL_NS::test_newline)
84 Если (e.get_data().m_disable_match_any)
85   Обновляет m_match_flags операцией &= с regex_constants::match_not_any
```

<a id="sym-1742925"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 92 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count(std::random_access_iterator_tag *)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 92–160

```
104 Объявляет — static const std::ptrdiff_t k = 100000;
105 Объявляет — std::ptrdiff_t dist = std::distance(base, last);
106 Если (dist == 0)
107   Записывает в dist значение 1
108 Объявляет — std::ptrdiff_t states = re.size();
109 Если (states == 0)
110   Записывает в states значение 1
111 Если ((std::numeric_limits<std::ptrdiff_t>::max)() / states < states)
113   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
114   Завершает вызов без значения
116 Обновляет states операцией *= с states
117 Если ((std::numeric_limits<std::ptrdiff_t>::max)() / dist < states)
119   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
120   Завершает вызов без значения
122 Обновляет states операцией *= с dist
123 Если ((std::numeric_limits<std::ptrdiff_t>::max)() - k < states)
125   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
126   Завершает вызов без значения
128 Обновляет states операцией += с k
130 Записывает в max_state_count значение states
135 Записывает в states значение dist
136 Если ((std::numeric_limits<std::ptrdiff_t>::max)() / dist < states)
138   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
139   Завершает вызов без значения
141 Обновляет states операцией *= с dist
142 Если ((std::numeric_limits<std::ptrdiff_t>::max)() - k < states)
144   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
145   Завершает вызов без значения
147 Обновляет states операцией += с k
152 Если (states > BOOST_REGEX_MAX_STATE_COUNT)
153   Записывает в states значение BOOST_REGEX_MAX_STATE_COUNT
158 Если (states > max_state_count)
159   Записывает в max_state_count значение states
```

<a id="sym-1742926"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 163 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count(void *)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

Выполняет присваивание max_state_count из BOOST_REGEX_MAX_STATE_COUNT. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–167

```
166 Записывает в max_state_count значение BOOST_REGEX_MAX_STATE_COUNT
```

<a id="sym-1742927"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 170 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

Возвращает результат match_imp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает match_imp()
```

<a id="sym-1742928"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 176 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_imp()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST с фрагментами · строки 176–211

```
179 Объявляет — save_state_init init(&m_stack_base, &m_backup_state);
180 Записывает в used_block_count значение BOOST_REGEX_MAX_BLOCKS
181 Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
182   Защищённый блок — try
183     Операция — #endif
186     Записывает в position значение base
187     Записывает в search_base значение base
188     Записывает в state_count значение 0
189     Обновляет m_match_flags операцией |= с regex_constants::match_all
190     Вызывает m_presult->set_size((m_match_flags & match_nosubs) ? 1u : static_cast<typename results_type::size_type>(1u + re.mark_count()), search_base, last)
191     Вызывает m_presult->set_base(base)
192     Вызывает m_presult->set_named_subs(this->re.get_named_subs())
193     Если (m_match_flags & match_posix)
194       Записывает в m_result значение *m_presult
195     Вызывает verify_options(re.flags(), m_match_flags)
196     Если (0 == match_prefix())
197       Возвращает false
198     Возвращает (m_result[0].second == last) && (m_result[0].first == base)
200     Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
202     Обработчик исключения — catch(...)
207       Цикл с условием — while(unwind(true))
208       Выбрасывает исключение — throw;
```

<a id="sym-1742929"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 214 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

Возвращает результат find_imp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает find_imp()
```

<a id="sym-1742930"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 220 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_imp()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST с фрагментами · строки 220–296

```
222 Объявляет — static matcher_proc_type const s_find_vtable[7] = { &perl_matcher<BidiIterator, Allocator, traits>::find_restart_any, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_word, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_line, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_buf, &perl_matcher<BidiIterator, Allocator, traits>::match_prefix, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_lit, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_lit, };
234 Объявляет — save_state_init init(&m_stack_base, &m_backup_state);
235 Записывает в used_block_count значение BOOST_REGEX_MAX_BLOCKS
236 Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
237   Защищённый блок — try
238     Операция — #endif
240     Записывает в state_count значение 0
241     Если ((m_match_flags & regex_constants::match_init) == 0)
244       Записывает в search_base значение position = base
245       Записывает в pstate значение re.get_first_state()
246       Вызывает m_presult->set_size((m_match_flags & match_nosubs) ? 1u : static_cast<typename results_type::size_type>(1u + re.mark_count()), base, last)
247       Вызывает m_presult->set_base(base)
248       Вызывает m_presult->set_named_subs(this->re.get_named_subs())
249       Обновляет m_match_flags операцией |= с regex_constants::match_init
251     Иначе
254       Записывает в search_base значение position = m_result[0].second
257       Если (((m_match_flags & match_not_null) == 0) && (m_result.length() == 0))
259         Если (position == last)
260           Возвращает false
261         Иначе
262           Операция — ++position
265       Вызывает m_presult->set_size((m_match_flags & match_nosubs) ? 1u : static_cast<typename results_type::size_type>(1u + re.mark_count()), search_base, last)
269     Если (m_match_flags & match_posix)
271       Вызывает m_result.set_size(static_cast<typename results_type::size_type>(1u + re.mark_count()), base, last)
272       Вызывает m_result.set_base(base)
275     Вызывает verify_options(re.flags(), m_match_flags)
277     Объявляет — unsigned type = (m_match_flags & match_continuous) ? static_cast<unsigned int>(regbase::restart_continue) : static_cast<unsigned int>(re.get_restart_type());
282     Объявляет — matcher_proc_type proc = s_find_vtable[type];
283     Возвращает (this->*proc)()
285     Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
287     Обработчик исключения — catch(...)
292       Цикл с условием — while(unwind(true))
293       Выбрасывает исключение — throw;
```

<a id="sym-1742931"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 299 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_prefix()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 299–333

```
301 Записывает в m_has_partial_match значение false
302 Записывает в m_has_found_match значение false
303 Записывает в pstate значение re.get_first_state()
304 Вызывает m_presult->set_first(position)
305 Записывает в restart значение position
306 Вызывает match_all_states()
307 Если (!m_has_found_match && m_has_partial_match && (m_match_flags & match_partial))
309   Записывает в m_has_found_match значение true
310   Вызывает m_presult->set_second(last, 0, false)
311   Записывает в position значение last
312   Если ((m_match_flags & match_posix) == match_posix)
314     Вызывает m_result.maybe_assign(*m_presult)
317 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
318   Если (m_has_found_match && (match_extra & m_match_flags))
323     Цикл — for(unsigned i = 0; i < m_presult->size(); ++i)
325       Объявляет — typename sub_match<BidiIterator>::capture_sequence_type & seq = ((*m_presult)[i]).get_captures();
326       Вызывает std::reverse(seq.begin(), seq.end())
330 Если (!m_has_found_match)
331   Записывает в position значение restart
332 Возвращает m_has_found_match
```

<a id="sym-1742932"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 336 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_literal()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 336–350

```
338 Объявляет — unsigned int len = static_cast<const re_literal*>(pstate)->length;
339 Объявляет — const char_type* what = reinterpret_cast<const char_type*>(static_cast<const re_literal*>(pstate) + 1);
343 Цикл — for(unsigned int i = 0; i < len; ++i, ++position)
345   Если ((position == last) || (traits_inst.translate(*position, icase) != what[i]))
346     Возвращает false
348 Записывает в pstate значение pstate->next.p
349 Возвращает true
```

<a id="sym-1742933"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 353 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_start_line()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 353–387

```
355 Если (position == backstop)
357   Если ((m_match_flags & match_prev_avail) == 0)
359     Если ((m_match_flags & match_not_bol) == 0)
361       Записывает в pstate значение pstate->next.p
362       Возвращает true
364     Возвращает false
367 Иначе
367   Если (m_match_flags & match_single_line)
368     Возвращает false
371 Объявляет — BidiIterator t(position);
372 Операция — --t
373 Если (position != last)
375   Если (is_separator(*t) && !((*t == static_cast<char_type>('\r')) && (*position == static_cast<char_type>('\n'))) )
377     Записывает в pstate значение pstate->next.p
378     Возвращает true
381 Иначе
381   Если (is_separator(*t))
383     Записывает в pstate значение pstate->next.p
384     Возвращает true
386 Возвращает false
```

<a id="sym-1742934"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_end_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 390 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_end_line()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 390–419

```
392 Если (position != last)
394   Если (m_match_flags & match_single_line)
395     Возвращает false
397   Если (is_separator(*position))
399     Если ((position != backstop) || (m_match_flags & match_prev_avail))
402       Объявляет — BidiIterator t(position);
403       Операция — --t
404       Если ((*t == static_cast<char_type>('\r')) && (*position == static_cast<char_type>('\n')))
406         Возвращает false
409     Записывает в pstate значение pstate->next.p
410     Возвращает true
413 Иначе
413   Если ((m_match_flags & match_not_eol) == 0)
415     Записывает в pstate значение pstate->next.p
416     Возвращает true
418 Возвращает false
```

<a id="sym-1742935"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_wild

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 422 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_wild()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 422–433

```
424 Если (position == last)
425   Возвращает false
426 Если (is_separator(*position) && ((match_any_mask & static_cast<const re_dot*>(pstate)->mask) == 0))
427   Возвращает false
428 Если ((*position == char_type(0)) && (m_match_flags & match_not_dot_null))
429   Возвращает false
430 Записывает в pstate значение pstate->next.p
431 Операция — ++position
432 Возвращает true
```

<a id="sym-1742936"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 436 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_boundary()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 436–469

```
438 Объявляет — bool b;
439 Если (position != last)
442   Записывает в b значение traits_inst.isctype(*position, m_word_mask)
444 Иначе
446   Если (m_match_flags & match_not_eow)
447     Возвращает false
448   Записывает в b значение false
450 Если ((position == backstop) && ((m_match_flags & match_prev_avail) == 0))
452   Если (m_match_flags & match_not_bow)
453     Возвращает false
454   Иначе
455     Обновляет b операцией ^= с false
457 Иначе
459   Операция — --position
460   Обновляет b операцией ^= с traits_inst.isctype(*position, m_word_mask)
461   Операция — ++position
463 Если (b)
465   Записывает в pstate значение pstate->next.p
466   Возвращает true
468 Возвращает false
```

<a id="sym-1742937"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_within_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 472 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_within_word()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 472–501

```
474 Объявляет — bool b = !match_word_boundary();
475 Если (b)
476   Записывает в pstate значение pstate->next.p
477 Возвращает b
```

<a id="sym-1742938"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 504 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_start()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 504–526

```
506 Если (position == last)
507   Возвращает false
508 Если (!traits_inst.isctype(*position, m_word_mask))
509   Возвращает false
510 Если ((position == backstop) && ((m_match_flags & match_prev_avail) == 0))
512   Если (m_match_flags & match_not_bow)
513     Возвращает false
515 Иначе
518   Объявляет — BidiIterator t(position);
519   Операция — --t
520   Если (traits_inst.isctype(*t, m_word_mask))
521     Возвращает false
524 Записывает в pstate значение pstate->next.p
525 Возвращает true
```

<a id="sym-1742939"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 529 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_end()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 529–551

```
531 Если ((position == backstop) && ((m_match_flags & match_prev_avail) == 0))
532   Возвращает false
533 Объявляет — BidiIterator t(position);
534 Операция — --t
535 Если (traits_inst.isctype(*t, m_word_mask) == false)
536   Возвращает false
538 Если (position == last)
540   Если (m_match_flags & match_not_eow)
541     Возвращает false
543 Иначе
546   Если (traits_inst.isctype(*position, m_word_mask))
547     Возвращает false
549 Записывает в pstate значение pstate->next.p
550 Возвращает true
```

<a id="sym-1742940"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 554 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_start()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 554–561

```
556 Если ((position != backstop) || (m_match_flags & match_not_bob))
557   Возвращает false
559 Записывает в pstate значение pstate->next.p
560 Возвращает true
```

<a id="sym-1742941"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 564 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_end()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 564–571

```
566 Если ((position != last) || (m_match_flags & match_not_eob))
567   Возвращает false
569 Записывает в pstate значение pstate->next.p
570 Возвращает true
```

<a id="sym-1742942"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 574 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backref()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 574–608

```
582 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
583 Если (index >= hash_value_mask)
585   Объявляет — named_subexpressions::range_type r = re.get_data().equal_range(index);
586   Вызывает BOOST_REGEX_ASSERT(r.first != r.second)
587   Тело цикла — do
589     Записывает в index значение r.first->index
590     Операция — ++r.first
587   Условие продолжения — ((r.first != r.second) && ((*m_presult)[index].matched != true))
594 Если ((m_match_flags & match_perl) && !(*m_presult)[index].matched)
595   Возвращает false
597 Объявляет — BidiIterator i = (*m_presult)[index].first;
598 Объявляет — BidiIterator j = (*m_presult)[index].second;
599 Цикл с условием — while(i != j)
601   Если ((position == last) || (traits_inst.translate(*position, icase) != traits_inst.translate(*i, icase)))
602     Возвращает false
603   Операция — ++i
604   Операция — ++position
606 Записывает в pstate значение pstate->next.p
607 Возвращает true
```

<a id="sym-1742943"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 611 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 611–625

```
613 Операция — typedef typename traits::char_class_type char_class_type;
615 Если (position == last)
616   Возвращает false
617 Объявляет — BidiIterator t = re_is_set_member(position, last, static_cast<const re_set_long<char_class_type>*>(pstate), re.get_data(), icase);
618 Если (t != position)
620   Записывает в pstate значение pstate->next.p
621   Записывает в position значение t
622   Возвращает true
624 Возвращает false
```

<a id="sym-1742944"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 628 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 628–639

```
630 Если (position == last)
631   Возвращает false
632 Если (static_cast<const re_set*>(pstate)->_map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
634   Записывает в pstate значение pstate->next.p
635   Операция — ++position
636   Возвращает true
638 Возвращает false
```

<a id="sym-1742945"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_jump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 642 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_jump()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 642–646

```
644 Записывает в pstate значение static_cast<const re_jump*>(pstate)->alt.p
645 Возвращает true
```

<a id="sym-1742946"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 649 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_combining()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 649–660

```
651 Если (position == last)
652   Возвращает false
653 Если (is_combining(traits_inst.translate(*position, icase)))
654   Возвращает false
655 Операция — ++position
656 Цикл с условием — while((position != last) && is_combining(traits_inst.translate(*position, icase)))
657   Операция — ++position
658 Записывает в pstate значение pstate->next.p
659 Возвращает true
```

<a id="sym-1742947"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_soft_buffer_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 663 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_soft_buffer_end()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 663–673

```
665 Если (m_match_flags & match_not_eob)
666   Возвращает false
667 Объявляет — BidiIterator p(position);
668 Цикл с условием — while((p != last) && is_separator(traits_inst.translate(*p, icase)))
668   Операция — ++p
669 Если (p != last)
670   Возвращает false
671 Записывает в pstate значение pstate->next.p
672 Возвращает true
```

<a id="sym-1742948"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_restart_continue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 676 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_restart_continue()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 676–684

```
678 Если (position == search_base)
680   Записывает в pstate значение pstate->next.p
681   Возвращает true
683 Возвращает false
```

<a id="sym-1742949"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backstep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 687 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backstep()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 687–715

```
689 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
690   Операция — #pragma warning(push)
691   Операция — #pragma warning(disable:4127)
693 Если ( ::boost::is_random_access_iterator<BidiIterator>::value)
695   Объявляет — std::ptrdiff_t maxlen = std::distance(backstop, position);
696   Если (maxlen < static_cast<const re_brace*>(pstate)->index)
697     Возвращает false
698   Вызывает std::advance(position, -static_cast<const re_brace*>(pstate)->index)
700 Иначе
702   Объявляет — int c = static_cast<const re_brace*>(pstate)->index;
703   Цикл с условием — while(c--)
705     Если (position == backstop)
706       Возвращает false
707     Операция — --position
710 Записывает в pstate значение pstate->next.p
711 Возвращает true
712 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
713   Операция — #pragma warning(pop)
```

<a id="sym-1742950"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_assert_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 718 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_assert_backref()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 718–774

```
721 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
722 Объявляет — bool result = false;
723 Если (index == 9999)
726   Возвращает false
728 Иначе
728   Если (index > 0)
732     Если (index >= hash_value_mask)
734       Объявляет — named_subexpressions::range_type r = re.get_data().equal_range(index);
735       Цикл с условием — while(r.first != r.second)
737         Если ((*m_presult)[r.first->index].matched)
739           Записывает в result значение true
740           Выходит из ближайшего цикла или switch — break;
742         Операция — ++r.first
745     Иначе
747       Записывает в result значение (*m_presult)[index].matched
749     Записывает в pstate значение pstate->next.p
751   Иначе
755     Объявляет — int idx = -(index+1);
756     Если (idx >= hash_value_mask)
758       Объявляет — named_subexpressions::range_type r = re.get_data().equal_range(idx);
759       Объявляет — int stack_index = recursion_stack.empty() ? -1 : recursion_stack.back().idx;
760       Цикл с условием — while(r.first != r.second)
762         Обновляет result операцией |= с (stack_index == r.first->index)
763         Если (result)
763           Выходит из ближайшего цикла или switch — break;
764         Операция — ++r.first
767     Иначе
769       Записывает в result значение !recursion_stack.empty() && ((recursion_stack.back().idx == idx) || (index == 0))
771     Записывает в pstate значение pstate->next.p
773 Возвращает result
```

<a id="sym-1742951"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 777 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_fail()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 777–781

```
780 Возвращает false
```

<a id="sym-1742952"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 784 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_accept()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 784–794

```
786 Если (!recursion_stack.empty())
788   Возвращает skip_until_paren(recursion_stack.back().idx)
790 Иначе
792   Возвращает skip_until_paren(INT_MAX)
```

<a id="sym-1742953"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 797 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_any()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 797–827

```
799 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
800   Операция — #pragma warning(push)
801   Операция — #pragma warning(disable:4127)
803 Объявляет — const unsigned char* _map = re.get_map();
804 Цикл с условием — while(true)
807   Цикл с условием — while((position != last) && !can_start(*position, _map, (unsigned char)mask_any) )
808     Операция — ++position
809   Если (position == last)
812     Если (re.can_be_null())
813       Возвращает match_prefix()
814     Выходит из ближайшего цикла или switch — break;
817   Если (match_prefix())
818     Возвращает true
819   Если (position == last)
820     Возвращает false
821   Операция — ++position
823 Возвращает false
824 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
825   Операция — #pragma warning(pop)
```

<a id="sym-1742954"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 830 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_word()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 830–863

```
832 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
833   Операция — #pragma warning(push)
834   Операция — #pragma warning(disable:4127)
837 Объявляет — const unsigned char* _map = re.get_map();
838 Если ((m_match_flags & match_prev_avail) || (position != base))
839   Операция — --position
840 Иначе
840   Если (match_prefix())
841     Возвращает true
842 Тело цикла — do
844   Цикл с условием — while((position != last) && traits_inst.isctype(*position, m_word_mask))
845     Операция — ++position
846   Цикл с условием — while((position != last) && !traits_inst.isctype(*position, m_word_mask))
847     Операция — ++position
848   Если (position == last)
849     Выходит из ближайшего цикла или switch — break;
851   Если (can_start(*position, _map, (unsigned char)mask_any) )
853     Если (match_prefix())
854       Возвращает true
856   Если (position == last)
857     Выходит из ближайшего цикла или switch — break;
842 Условие продолжения — (true)
859 Возвращает false
860 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
861   Операция — #pragma warning(pop)
```

<a id="sym-1742955"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 866 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_line()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 866–896

```
869 Объявляет — const unsigned char* _map = re.get_map();
870 Если (match_prefix())
871   Возвращает true
872 Цикл с условием — while(position != last)
874   Цикл с условием — while((position != last) && !is_separator(*position))
875     Операция — ++position
876   Если (position == last)
877     Возвращает false
878   Операция — ++position
879   Если (position == last)
881     Если (re.can_be_null() && match_prefix())
882       Возвращает true
883     Возвращает false
886   Если ( can_start(*position, _map, (unsigned char)mask_any) )
888     Если (match_prefix())
889       Возвращает true
891   Если (position == last)
892     Возвращает false
895 Возвращает false
```

<a id="sym-1742956"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 899 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_buf()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

AST · строки 899–904

```
901 Если ((position == base) && ((m_match_flags & match_not_bob) == 0))
902   Возвращает match_prefix()
903 Возвращает false
```

<a id="sym-1742957"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_common.hpp, строка 907 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_lit()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_COMMON_HPP
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 907–910

```
909 Возвращает false
```

<a id="sym-1742958"></a>

## boost::BOOST_REGEX_DETAIL_NS::inplace_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 37 · function

```
void boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(T * p)
```

AST · строки 37–41

```
39 Операция — (void)p
40 Вызывает p->~T()
```

<a id="sym-1742959"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_state::saved_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 52 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_state::saved_state(unsigned i)
```

AST · строки 52–52

```
52 Инициализирует — : state_id(i)
52 Пустое тело функции.
```

<a id="sym-1742960"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_matched_paren::saved_matched_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 60 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_matched_paren::saved_matched_paren(int i,const sub_match<BidiIterator> & s)
```

AST · строки 60–60

```
60 Инициализирует — : saved_state(1), index(i), sub(s)
60 Пустое тело функции.
```

<a id="sym-1742961"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_position::saved_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 68 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_position::saved_position(const re_syntax_base * ps,BidiIterator pos,int i)
```

AST · строки 68–68

```
68 Инициализирует — : saved_state(i), pstate(ps), position(pos)
68 Пустое тело функции.
```

<a id="sym-1742962"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_assertion::saved_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 75 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_assertion::saved_assertion(bool p,const re_syntax_base * ps,BidiIterator pos)
```

AST · строки 75–76

```
76 Инициализирует — : saved_position<BidiIterator>(ps, pos, saved_type_assertion), positive(p)
76 Пустое тело функции.
```

<a id="sym-1742963"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_repeater::saved_repeater

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 83 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_repeater::saved_repeater(int i,repeater_count<BidiIterator> ** s,BidiIterator start,int current_recursion_id)
```

AST · строки 83–84

```
84 Инициализирует — : saved_state(saved_state_repeater_count), count(i, s, start, current_recursion_id)
84 Пустое тело функции.
```

<a id="sym-1742964"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_extra_block::saved_extra_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 90 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_extra_block::saved_extra_block(saved_state * b,saved_state * e)
```

AST · строки 90–91

```
91 Инициализирует — : saved_state(saved_state_extra_block), base(b), end(e)
91 Пустое тело функции.
```

<a id="sym-1742965"></a>

## boost::BOOST_REGEX_DETAIL_NS::save_state_init::save_state_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 97 · function

```
boost::BOOST_REGEX_DETAIL_NS::save_state_init::save_state_init(saved_state ** base,saved_state ** end)
```

AST · строки 97–105

```
98 Инициализирует — : stack(base)
100 Записывает в *base значение static_cast<saved_state*>(get_mem_block())
101 Записывает в *end значение reinterpret_cast<saved_state*>(reinterpret_cast<char*>(*base)+BOOST_REGEX_BLOCKSIZE)
102 Операция — --(*end)
103 Операция — (void) new (*end)saved_state(0)
104 Вызывает BOOST_REGEX_ASSERT(*end > *base)
```

<a id="sym-1742966"></a>

## boost::BOOST_REGEX_DETAIL_NS::save_state_init::~save_state_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 106 · function

```
boost::BOOST_REGEX_DETAIL_NS::save_state_init::~save_state_init()
```

AST · строки 106–110

```
108 Вызывает put_mem_block(*stack)
109 Записывает в *stack значение 0
```

<a id="sym-1742967"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_single_repeat::saved_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 119 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_single_repeat::saved_single_repeat(std::size_t c,const re_repeat * r,BidiIterator lp,int arg_id)
```

AST · строки 119–120

```
120 Инициализирует — : saved_state(arg_id), count(c), rep(r), last_position(lp)
120 Пустое тело функции.
```

<a id="sym-1742968"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_recursion::saved_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 126 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_recursion::saved_recursion(int idx,const re_syntax_base * p,Results * pr,Results * pr2)
```

AST · строки 126–127

```
127 Инициализирует — : saved_state(14), recursion_id(idx), preturn_address(p), internal_results(*pr), prior_results(*pr2)
127 Пустое тело функции.
```

<a id="sym-1742969"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_change_case::saved_change_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 136 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_change_case::saved_change_case(bool c)
```

AST · строки 136–136

```
136 Инициализирует — : saved_state(18), icase(c)
136 Пустое тело функции.
```

<a id="sym-1742970"></a>

## boost::BOOST_REGEX_DETAIL_NS::incrementer::incrementer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 141 · function

```
boost::BOOST_REGEX_DETAIL_NS::incrementer::incrementer(unsigned * pu)
```

AST · строки 141–141

```
141 Инициализирует — : m_pu(pu)
141 Операция — ++*m_pu
```

<a id="sym-1742971"></a>

## boost::BOOST_REGEX_DETAIL_NS::incrementer::~incrementer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 142 · function

```
boost::BOOST_REGEX_DETAIL_NS::incrementer::~incrementer()
```

AST · строки 142–142

```
142 Операция — --*m_pu
```

<a id="sym-1742972"></a>

## boost::BOOST_REGEX_DETAIL_NS::incrementer::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 143 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::incrementer::operator >(unsigned i)
```

AST · строки 143–143

```
143 Возвращает *m_pu > i
```

<a id="sym-1742973"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 149 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST с фрагментами · строки 149–216

```
151 Объявляет — static matcher_proc_type const s_match_vtable[34] = { (&perl_matcher<BidiIterator, Allocator, traits>::match_startmark), &perl_matcher<BidiIterator, Allocator, traits>::match_endmark, &perl_matcher<BidiIterator, Allocator, traits>::match_literal, &perl_matcher<BidiIterator, Allocator, traits>::match_start_line, &perl_matcher<BidiIterator, Allocator, traits>::match_end_line, &perl_matcher<BidiIterator, Allocator, traits>::match_wild, &perl_matcher<BidiIterator, Allocator, traits>::match_match, &perl_matcher<BidiIterator, Allocator, traits>::match_word_boundary, &perl_matcher<BidiIterator, Allocator, traits>::match_within_word, &perl_matcher<BidiIterator, Allocator, traits>::match_word_start, &perl_matcher<BidiIterator, Allocator, traits>::match_word_end, &perl_matcher<BidiIterator, Allocator, traits>::match_buffer_start, &perl_matcher<BidiIterator, Allocator, traits>::match_buffer_end, &perl_matcher<BidiIterator, Allocator, traits>::match_backref, &perl_matcher<BidiIterator, Allocator, traits>::match_long_set, &perl_matcher<BidiIterator, Allocator, traits>::match_set, &perl_matcher<BidiIterator, Allocator, traits>::match_jump, &perl_matcher<BidiIterator, Allocator, traits>::match_alt, &perl_matcher<BidiIterator, Allocator, traits>::match_rep, &perl_matcher<BidiIterator, Allocator, traits>::match_combining, &perl_matcher<BidiIterator, Allocator, traits>::match_soft_buffer_end, &perl_matcher<BidiIterator, Allocator, traits>::match_restart_continue, // Although this next line *should* be evaluated at compile time, in practice // some compilers (VC++) emit run-time initialisation which breaks thread // safety, so use a dispatch function instead: //(::boost::is_random_access_iterator<BidiIterator>::value ? &perl_matcher<BidiIterator, Allocator, traits>::match_dot_repeat_fast : &perl_matcher<BidiIterator, Allocator, traits>::match_dot_repeat_slow), &perl_matcher<BidiIterator, Allocator, traits>::match_dot_repeat_dispatch, &perl_matcher<BidiIterator, Allocator, traits>::match_char_repeat, &perl_matcher<BidiIterator, Allocator, traits>::match_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::match_long_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::match_backstep, &perl_matcher<BidiIterator, Allocator, traits>::match_assert_backref, &perl_matcher<BidiIterator, Allocator, traits>::match_toggle_case, &perl_matcher<BidiIterator, Allocator, traits>::match_recursion, &perl_matcher<BidiIterator, Allocator, traits>::match_fail, &perl_matcher<BidiIterator, Allocator, traits>::match_accept, &perl_matcher<BidiIterator, Allocator, traits>::match_commit, &perl_matcher<BidiIterator, Allocator, traits>::match_then, };
192 Объявляет — incrementer inc(&m_recursions);
193 Если (inc > 80)
194   Вызывает raise_error(traits_inst, regex_constants::error_complexity)
195 Вызывает push_recursion_stopper()
196 Тело цикла — do
197   Цикл с условием — while(pstate)
199     Объявляет — matcher_proc_type proc = s_match_vtable[pstate->type];
200     Операция — ++state_count
201     Если (!(this->*proc)())
203       Если (state_count > max_state_count)
204         Вызывает raise_error(traits_inst, regex_constants::error_complexity)
205       Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
206         Записывает в m_has_partial_match значение true
207       Объявляет — bool successful_unwind = unwind(false);
208       Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
209         Записывает в m_has_partial_match значение true
210       Если (!successful_unwind)
211         Возвращает m_recursive_result
196 Условие продолжения — (unwind(true))
215 Возвращает m_recursive_result
```

<a id="sym-1742974"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::extend_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 219 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::extend_stack()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 219–236

```
221 Если (used_block_count)
223   Операция — --used_block_count
224   Объявляет — saved_state* stack_base;
225   Объявляет — saved_state* backup_state;
226   Записывает в stack_base значение static_cast<saved_state*>(get_mem_block())
227   Записывает в backup_state значение reinterpret_cast<saved_state*>(reinterpret_cast<char*>(stack_base)+BOOST_REGEX_BLOCKSIZE)
228   Объявляет — saved_extra_block* block = static_cast<saved_extra_block*>(backup_state);
229   Операция — --block
230   Операция — (void) new (block) saved_extra_block(m_stack_base, m_backup_state)
231   Записывает в m_stack_base значение stack_base
232   Записывает в m_backup_state значение block
234 Иначе
235   Вызывает raise_error(traits_inst, regex_constants::error_stack)
```

<a id="sym-1742975"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_matched_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 239 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_matched_paren(int index,const sub_match<BidiIterator> & sub)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 239–252

```
242 Объявляет — saved_matched_paren<BidiIterator>* pmp = static_cast<saved_matched_paren<BidiIterator>*>(m_backup_state);
243 Операция — --pmp
244 Если (pmp < m_stack_base)
246   Вызывает extend_stack()
247   Записывает в pmp значение static_cast<saved_matched_paren<BidiIterator>*>(m_backup_state)
248   Операция — --pmp
250 Операция — (void) new (pmp)saved_matched_paren<BidiIterator>(index, sub)
251 Записывает в m_backup_state значение pmp
```

<a id="sym-1742976"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_case_change

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 255 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_case_change(bool c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 255–268

```
258 Объявляет — saved_change_case* pmp = static_cast<saved_change_case*>(m_backup_state);
259 Операция — --pmp
260 Если (pmp < m_stack_base)
262   Вызывает extend_stack()
263   Записывает в pmp значение static_cast<saved_change_case*>(m_backup_state)
264   Операция — --pmp
266 Операция — (void) new (pmp)saved_change_case(c)
267 Записывает в m_backup_state значение pmp
```

<a id="sym-1742977"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_stopper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 271 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_stopper()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 271–283

```
273 Объявляет — saved_state* pmp = m_backup_state;
274 Операция — --pmp
275 Если (pmp < m_stack_base)
277   Вызывает extend_stack()
278   Записывает в pmp значение m_backup_state
279   Операция — --pmp
281 Операция — (void) new (pmp)saved_state(saved_type_recurse)
282 Записывает в m_backup_state значение pmp
```

<a id="sym-1742978"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 286 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_assertion(const re_syntax_base * ps,bool positive)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 286–298

```
288 Объявляет — saved_assertion<BidiIterator>* pmp = static_cast<saved_assertion<BidiIterator>*>(m_backup_state);
289 Операция — --pmp
290 Если (pmp < m_stack_base)
292   Вызывает extend_stack()
293   Записывает в pmp значение static_cast<saved_assertion<BidiIterator>*>(m_backup_state)
294   Операция — --pmp
296 Операция — (void) new (pmp)saved_assertion<BidiIterator>(positive, ps, position)
297 Записывает в m_backup_state значение pmp
```

<a id="sym-1742979"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 301 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_alt(const re_syntax_base * ps)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 301–313

```
303 Объявляет — saved_position<BidiIterator>* pmp = static_cast<saved_position<BidiIterator>*>(m_backup_state);
304 Операция — --pmp
305 Если (pmp < m_stack_base)
307   Вызывает extend_stack()
308   Записывает в pmp значение static_cast<saved_position<BidiIterator>*>(m_backup_state)
309   Операция — --pmp
311 Операция — (void) new (pmp)saved_position<BidiIterator>(ps, position, saved_state_alt)
312 Записывает в m_backup_state значение pmp
```

<a id="sym-1742980"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_non_greedy_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 316 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_non_greedy_repeat(const re_syntax_base * ps)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 316–328

```
318 Объявляет — saved_position<BidiIterator>* pmp = static_cast<saved_position<BidiIterator>*>(m_backup_state);
319 Операция — --pmp
320 Если (pmp < m_stack_base)
322   Вызывает extend_stack()
323   Записывает в pmp значение static_cast<saved_position<BidiIterator>*>(m_backup_state)
324   Операция — --pmp
326 Операция — (void) new (pmp)saved_position<BidiIterator>(ps, position, saved_state_non_greedy_long_repeat)
327 Записывает в m_backup_state значение pmp
```

<a id="sym-1742981"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 331 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_repeater_count(int i,repeater_count<BidiIterator> ** s)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 331–343

```
333 Объявляет — saved_repeater<BidiIterator>* pmp = static_cast<saved_repeater<BidiIterator>*>(m_backup_state);
334 Операция — --pmp
335 Если (pmp < m_stack_base)
337   Вызывает extend_stack()
338   Записывает в pmp значение static_cast<saved_repeater<BidiIterator>*>(m_backup_state)
339   Операция — --pmp
341 Операция — (void) new (pmp)saved_repeater<BidiIterator>(i, s, position, this->recursion_stack.empty() ? (INT_MIN + 3) : this->recursion_stack.back().idx)
342 Записывает в m_backup_state значение pmp
```

<a id="sym-1742982"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 346 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_single_repeat(std::size_t c,const re_repeat * r,BidiIterator last_position,int state_id)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 346–358

```
348 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
349 Операция — --pmp
350 Если (pmp < m_stack_base)
352   Вызывает extend_stack()
353   Записывает в pmp значение static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state)
354   Операция — --pmp
356 Операция — (void) new (pmp)saved_single_repeat<BidiIterator>(c, r, last_position, state_id)
357 Записывает в m_backup_state значение pmp
```

<a id="sym-1742983"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 361 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion(int idx,const re_syntax_base * p,results_type * presults,results_type * presults2)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 361–373

```
363 Объявляет — saved_recursion<results_type>* pmp = static_cast<saved_recursion<results_type>*>(m_backup_state);
364 Операция — --pmp
365 Если (pmp < m_stack_base)
367   Вызывает extend_stack()
368   Записывает в pmp значение static_cast<saved_recursion<results_type>*>(m_backup_state)
369   Операция — --pmp
371 Операция — (void) new (pmp)saved_recursion<results_type>(idx, p, presults, presults2)
372 Записывает в m_backup_state значение pmp
```

<a id="sym-1742984"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 376 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 376–383

```
379 Вызывает push_case_change(this->icase)
380 Записывает в this->icase значение static_cast<const re_case*>(pstate)->icase
381 Записывает в pstate значение pstate->next.p
382 Возвращает true
```

<a id="sym-1742985"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 386 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST с фрагментами · строки 386–548

```
388 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
389 Записывает в icase значение static_cast<const re_brace*>(pstate)->icase
390 Выбор ветви — switch(index)
392   Ветка 0
393     Записывает в pstate значение pstate->next.p
394     Выходит из ближайшего цикла или switch — break;
395   Ветка -1
396   Ветка -2
399     Объявляет — const re_syntax_base* next_pstate = static_cast<const re_jump*>(pstate->next.p)->alt.p->next.p;
400     Записывает в pstate значение pstate->next.p->next.p
401     Вызывает push_assertion(next_pstate, index == -1)
402     Выходит из ближайшего цикла или switch — break;
404   Ветка -3
407     Объявляет — bool old_independent = m_independent;
408     Записывает в m_independent значение true
409     Объявляет — const re_syntax_base* next_pstate = static_cast<const re_jump*>(pstate->next.p)->alt.p->next.p;
410     Записывает в pstate значение pstate->next.p->next.p
411     Объявляет — bool r = false;
412     Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
413       Защищённый блок — try
414         Операция — #endif
415         Записывает в r значение match_all_states()
416         Если (!r && !m_independent)
420           Цикл с условием — while (m_backup_state->state_id)
421             Вызывает unwind(false)
422           Возвращает false
424         Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
426         Обработчик исключения — catch(...)
428           Записывает в pstate значение next_pstate
432           Цикл с условием — while(unwind(true))
433           Выбрасывает исключение — throw;
436     Записывает в pstate значение next_pstate
437     Записывает в m_independent значение old_independent
438     Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
439       Если (r && (m_match_flags & match_extra))
446         Объявляет — match_results<BidiIterator, Allocator> temp_match(*m_presult);
447         Объявляет — unsigned i;
448         Цикл — for(i = 0; i < temp_match.size(); ++i)
449           Вызывает (*m_presult)[i].get_captures().clear()
451         Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
452           Защищённый блок — try
453             Операция — #endif
454             Записывает в r значение match_all_states()
455             Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
457             Обработчик исключения — catch(...)
459               Записывает в pstate значение next_pstate
463               Цикл с условием — while(unwind(true))
464               Выбрасывает исключение — throw;
468         Цикл — for(i = 0; i < temp_match.size(); ++i)
470           Операция — typedef typename sub_match<BidiIterator>::capture_sequence_type seq;
471           Объявляет — seq& s1 = (*m_presult)[i].get_captures();
472           Объявляет — const seq& s2 = temp_match[i].captures();
473           Вызывает s1.insert( s1.end(), s2.begin(), s2.end())
480     Возвращает r
482   Ветка -4
485     Объявляет — const re_alt* alt = static_cast<const re_alt*>(pstate->next.p);
486     Вызывает BOOST_REGEX_ASSERT(alt->type == syntax_element_alt)
487     Записывает в pstate значение alt->next.p
488     Если (pstate->type == syntax_element_assert_backref)
490       Если (!match_assert_backref())
491         Записывает в pstate значение alt->alt.p
492       Выходит из ближайшего цикла или switch — break;
494     Иначе
497       Вызывает BOOST_REGEX_ASSERT(pstate->type == syntax_element_startmark)
498       Объявляет — bool negated = static_cast<const re_brace*>(pstate)->index == -2;
499       Объявляет — BidiIterator saved_position = position;
500       Объявляет — const re_syntax_base* next_pstate = static_cast<const re_jump*>(pstate->next.p)->alt.p->next.p;
501       Записывает в pstate значение pstate->next.p->next.p
502       Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
503         Защищённый блок — try
504           Операция — #endif
505           Объявляет — bool r = match_all_states();
506           Записывает в position значение saved_position
507           Если (negated)
508             Записывает в r значение !r
509           Если (r)
510             Записывает в pstate значение next_pstate
511           Иначе
512             Записывает в pstate значение alt->alt.p
513           Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
515           Обработчик исключения — catch(...)
517             Записывает в pstate значение next_pstate
521             Цикл с условием — while(unwind(true))
522             Выбрасывает исключение — throw;
525       Выходит из ближайшего цикла или switch — break;
528   Ветка -5
530     Вызывает push_matched_paren(0, (*m_presult)[0])
531     Вызывает m_presult->set_first(position, 0, true)
532     Записывает в pstate значение pstate->next.p
533     Выходит из ближайшего цикла или switch — break;
535   Ветка default
537     Вызывает BOOST_REGEX_ASSERT(index > 0)
538     Если ((m_match_flags & match_nosubs) == 0)
540       Вызывает push_matched_paren(index, (*m_presult)[index])
541       Вызывает m_presult->set_first(position, index)
543     Записывает в pstate значение pstate->next.p
544     Выходит из ближайшего цикла или switch — break;
547 Возвращает true
```

<a id="sym-1742986"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 551 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 551–585

```
553 Объявляет — bool take_first, take_second;
554 Объявляет — const re_alt* jmp = static_cast<const re_alt*>(pstate);
557 Если (position == last)
559   Записывает в take_first значение jmp->can_be_null & mask_take
560   Записывает в take_second значение jmp->can_be_null & mask_skip
562 Иначе
564   Записывает в take_first значение can_start(*position, jmp->_map, (unsigned char)mask_take)
565   Записывает в take_second значение can_start(*position, jmp->_map, (unsigned char)mask_skip)
568 Если (take_first)
572   Если (take_second)
574     Вызывает push_alt(jmp->alt.p)
576   Записывает в pstate значение pstate->next.p
577   Возвращает true
579 Если (take_second)
581   Записывает в pstate значение jmp->alt.p
582   Возвращает true
584 Возвращает false
```

<a id="sym-1742987"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 588 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 588–691

```
590 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
591   Операция — #pragma warning(push)
592   Операция — #pragma warning(disable:4127 4244)
594 Ветка препроцессора — #ifdef BOOST_BORLANDC
595   Операция — #pragma option push -w-8008 -w-8066 -w-8004
597 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
600 Объявляет — bool take_first, take_second;
601 Если (position == last)
603   Записывает в take_first значение rep->can_be_null & mask_take
604   Записывает в take_second значение rep->can_be_null & mask_skip
606 Иначе
608   Записывает в take_first значение can_start(*position, rep->_map, (unsigned char)mask_take)
609   Записывает в take_second значение can_start(*position, rep->_map, (unsigned char)mask_skip)
612 Если ((m_backup_state->state_id != saved_state_repeater_count) || (static_cast<saved_repeater<BidiIterator>*>(m_backup_state)->count.get_id() != rep->state_id) || (next_count->get_id() != rep->state_id))
618   Вызывает push_repeater_count(rep->state_id, &next_count)
625 Вызывает next_count->check_null_repeat(position, rep->max)
627 Если (next_count->get_count() < rep->min)
630   Если (take_first)
633     Операция — ++(*next_count)
634     Записывает в pstate значение rep->next.p
635     Возвращает true
637   Возвращает false
640 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
641 Если (greedy)
644   Если ((next_count->get_count() < rep->max) && take_first)
646     Если (take_second)
649       Вызывает push_alt(rep->alt.p)
652     Операция — ++(*next_count)
653     Записывает в pstate значение rep->next.p
654     Возвращает true
656   Иначе
656     Если (take_second)
658       Записывает в pstate значение rep->alt.p
659       Возвращает true
661   Возвращает false
663 Иначе
666   Если (take_second)
668     Если ((next_count->get_count() < rep->max) && take_first)
671       Вызывает push_non_greedy_repeat(rep->next.p)
673     Записывает в pstate значение rep->alt.p
674     Возвращает true
676   Если ((next_count->get_count() < rep->max) && take_first)
679     Операция — ++(*next_count)
680     Записывает в pstate значение rep->next.p
681     Возвращает true
684 Возвращает false
685 Ветка препроцессора — #ifdef BOOST_BORLANDC
686   Операция — #pragma option pop
688 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
689   Операция — #pragma warning(pop)
```

<a id="sym-1742988"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 694 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 694–736

```
696 Объявляет — std::size_t count = 0;
697 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
698 Объявляет — re_syntax_base* psingle = rep->next.p;
700 Цикл с условием — while(count < rep->min)
702   Записывает в pstate значение psingle
703   Если (!match_wild())
704     Возвращает false
705   Операция — ++count
707 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
708 Если (greedy)
711   Цикл с условием — while(count < rep->max)
713     Записывает в pstate значение psingle
714     Если (!match_wild())
715       Выходит из ближайшего цикла или switch — break;
716     Операция — ++count
719   Если ((rep->leading) && (count < rep->max))
720     Записывает в restart значение position
722   Если (count - rep->min)
723     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
725   Записывает в pstate значение rep->alt.p
726   Возвращает true
728 Иначе
731   Если (count < rep->max)
732     Вызывает push_single_repeat(count, rep, position, saved_state_rep_slow_dot)
733   Записывает в pstate значение rep->alt.p
734   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
```

<a id="sym-1742989"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 739 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 739–775

```
741 Если (m_match_flags & match_not_dot_null)
742   Возвращает match_dot_repeat_slow()
743 Если ((static_cast<const re_dot*>(pstate->next.p)->mask & match_any_mask) == 0)
744   Возвращает match_dot_repeat_slow()
746 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
747 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
748 Объявляет — std::size_t count = static_cast<std::size_t>((std::min)(static_cast<std::size_t>(std::distance(position, last)), greedy ? rep->max : rep->min));
749 Если (rep->min > count)
751   Записывает в position значение last
752   Возвращает false
754 Вызывает std::advance(position, count)
756 Если (greedy)
758   Если ((rep->leading) && (count < rep->max))
759     Записывает в restart значение position
761   Если (count - rep->min)
762     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
764   Записывает в pstate значение rep->alt.p
765   Возвращает true
767 Иначе
770   Если (count < rep->max)
771     Вызывает push_single_repeat(count, rep, position, saved_state_rep_fast_dot)
772   Записывает в pstate значение rep->alt.p
773   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
```

<a id="sym-1742990"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 778 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 778–850

```
780 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
781   Операция — #pragma warning(push)
782   Операция — #pragma warning(disable:4127)
784 Ветка препроцессора — #ifdef BOOST_BORLANDC
785   Операция — #pragma option push -w-8008 -w-8066 -w-8004
787 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
788 Вызывает BOOST_REGEX_ASSERT(1 == static_cast<const re_literal*>(rep->next.p)->length)
789 Объявляет — const char_type what = *reinterpret_cast<const char_type*>(static_cast<const re_literal*>(rep->next.p) + 1);
790 Объявляет — std::size_t count = 0;
794 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
795 Объявляет — std::size_t desired = greedy ? rep->max : rep->min;
796 Если (::boost::is_random_access_iterator<BidiIterator>::value)
798   Объявляет — BidiIterator end = position;
801   Объявляет — std::size_t len = (desired == (std::numeric_limits<std::size_t>::max)()) ? 0u : std::distance(position, last);
802   Если (desired >= len)
803     Записывает в end значение last
804   Иначе
805     Вызывает std::advance(end, desired)
806   Объявляет — BidiIterator origin(position);
807   Цикл с условием — while((position != end) && (traits_inst.translate(*position, icase) == what))
809     Операция — ++position
811   Записывает в count значение (unsigned)std::distance(origin, position)
813 Иначе
815   Цикл с условием — while((count < desired) && (position != last) && (traits_inst.translate(*position, icase) == what))
817     Операция — ++position
818     Операция — ++count
822 Если (count < rep->min)
823   Возвращает false
825 Если (greedy)
827   Если ((rep->leading) && (count < rep->max))
828     Записывает в restart значение position
830   Если (count - rep->min)
831     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
833   Записывает в pstate значение rep->alt.p
834   Возвращает true
836 Иначе
839   Если (count < rep->max)
840     Вызывает push_single_repeat(count, rep, position, saved_state_rep_char)
841   Записывает в pstate значение rep->alt.p
842   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
844 Ветка препроцессора — #ifdef BOOST_BORLANDC
845   Операция — #pragma option pop
847 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
848   Операция — #pragma warning(pop)
```

<a id="sym-1742991"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 853 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 853–924

```
855 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
856   Операция — #pragma warning(push)
857   Операция — #pragma warning(disable:4127)
859 Ветка препроцессора — #ifdef BOOST_BORLANDC
860   Операция — #pragma option push -w-8008 -w-8066 -w-8004
862 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
863 Объявляет — const unsigned char* map = static_cast<const re_set*>(rep->next.p)->_map;
864 Объявляет — std::size_t count = 0;
868 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
869 Объявляет — std::size_t desired = greedy ? rep->max : rep->min;
870 Если (::boost::is_random_access_iterator<BidiIterator>::value)
872   Объявляет — BidiIterator end = position;
875   Объявляет — std::size_t len = (desired == (std::numeric_limits<std::size_t>::max)()) ? 0u : std::distance(position, last);
876   Если (desired >= len)
877     Записывает в end значение last
878   Иначе
879     Вызывает std::advance(end, desired)
880   Объявляет — BidiIterator origin(position);
881   Цикл с условием — while((position != end) && map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
883     Операция — ++position
885   Записывает в count значение (unsigned)std::distance(origin, position)
887 Иначе
889   Цикл с условием — while((count < desired) && (position != last) && map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
891     Операция — ++position
892     Операция — ++count
896 Если (count < rep->min)
897   Возвращает false
899 Если (greedy)
901   Если ((rep->leading) && (count < rep->max))
902     Записывает в restart значение position
904   Если (count - rep->min)
905     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
907   Записывает в pstate значение rep->alt.p
908   Возвращает true
910 Иначе
913   Если (count < rep->max)
914     Вызывает push_single_repeat(count, rep, position, saved_state_rep_short_set)
915   Записывает в pstate значение rep->alt.p
916   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
918 Ветка препроцессора — #ifdef BOOST_BORLANDC
919   Операция — #pragma option pop
921 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
922   Операция — #pragma warning(pop)
```

<a id="sym-1742992"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 927 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 927–999

```
929 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
930   Операция — #pragma warning(push)
931   Операция — #pragma warning(disable:4127)
933 Ветка препроцессора — #ifdef BOOST_BORLANDC
934   Операция — #pragma option push -w-8008 -w-8066 -w-8004
936 Операция — typedef typename traits::char_class_type m_type;
937 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
938 Объявляет — const re_set_long<m_type>* set = static_cast<const re_set_long<m_type>*>(pstate->next.p);
939 Объявляет — std::size_t count = 0;
943 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
944 Объявляет — std::size_t desired = greedy ? rep->max : rep->min;
945 Если (::boost::is_random_access_iterator<BidiIterator>::value)
947   Объявляет — BidiIterator end = position;
950   Объявляет — std::size_t len = (desired == (std::numeric_limits<std::size_t>::max)()) ? 0u : std::distance(position, last);
951   Если (desired >= len)
952     Записывает в end значение last
953   Иначе
954     Вызывает std::advance(end, desired)
955   Объявляет — BidiIterator origin(position);
956   Цикл с условием — while((position != end) && (position != re_is_set_member(position, last, set, re.get_data(), icase)))
958     Операция — ++position
960   Записывает в count значение (unsigned)std::distance(origin, position)
962 Иначе
964   Цикл с условием — while((count < desired) && (position != last) && (position != re_is_set_member(position, last, set, re.get_data(), icase)))
966     Операция — ++position
967     Операция — ++count
971 Если (count < rep->min)
972   Возвращает false
974 Если (greedy)
976   Если ((rep->leading) && (count < rep->max))
977     Записывает в restart значение position
979   Если (count - rep->min)
980     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
982   Записывает в pstate значение rep->alt.p
983   Возвращает true
985 Иначе
988   Если (count < rep->max)
989     Вызывает push_single_repeat(count, rep, position, saved_state_rep_long_set)
990   Записывает в pstate значение rep->alt.p
991   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
993 Ветка препроцессора — #ifdef BOOST_BORLANDC
994   Операция — #pragma option pop
996 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
997   Операция — #pragma warning(pop)
```

<a id="sym-1742993"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1002 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1002–1041

```
1004 Вызывает BOOST_REGEX_ASSERT(pstate->type == syntax_element_recurse)
1009 Цикл — for(typename std::vector<recursion_info<results_type> >::reverse_iterator i = recursion_stack.rbegin(); i != recursion_stack.rend(); ++i)
1011   Если (i->idx == static_cast<const re_brace*>(static_cast<const re_jump*>(pstate)->alt.p)->index)
1013     Если (i->location_of_start == position)
1014       Возвращает false
1015     Выходит из ближайшего цикла или switch — break;
1021 Вызывает push_recursion_pop()
1025 Если (recursion_stack.capacity() == 0)
1027   Вызывает recursion_stack.reserve(50)
1029 Вызывает recursion_stack.push_back(recursion_info<results_type>())
1030 Записывает в recursion_stack.back().preturn_address значение pstate->next.p
1031 Записывает в recursion_stack.back().results значение *m_presult
1032 Записывает в pstate значение static_cast<const re_jump*>(pstate)->alt.p
1033 Записывает в recursion_stack.back().idx значение static_cast<const re_brace*>(pstate)->index
1034 Записывает в recursion_stack.back().location_of_start значение position
1037 Вызывает push_repeater_count(-(2 + static_cast<const re_brace*>(pstate)->index), &next_count)
1040 Возвращает true
```

<a id="sym-1742994"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1044 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1044–1074

```
1046 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
1047 Записывает в icase значение static_cast<const re_brace*>(pstate)->icase
1048 Если (index > 0)
1050   Если ((m_match_flags & match_nosubs) == 0)
1052     Вызывает m_presult->set_second(position, index)
1054   Если (!recursion_stack.empty())
1056     Если (index == recursion_stack.back().idx)
1058       Записывает в pstate значение recursion_stack.back().preturn_address
1059       Записывает в *m_presult значение recursion_stack.back().results
1060       Вызывает push_recursion(recursion_stack.back().idx, recursion_stack.back().preturn_address, m_presult, &recursion_stack.back().results)
1061       Вызывает recursion_stack.pop_back()
1062       Вызывает push_repeater_count(-(2 + index), &next_count)
1066 Иначе
1066   Если ((index < 0) && (index != -4))
1069     Записывает в pstate значение 0
1070     Возвращает true
1072 Записывает в pstate значение pstate->next.p
1073 Возвращает true
```

<a id="sym-1742995"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1077 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1077–1112

```
1079 Если (!recursion_stack.empty())
1081   Вызывает BOOST_REGEX_ASSERT(0 == recursion_stack.back().idx)
1082   Записывает в pstate значение recursion_stack.back().preturn_address
1083   Вызывает push_recursion(recursion_stack.back().idx, recursion_stack.back().preturn_address, m_presult, &recursion_stack.back().results)
1084   Записывает в *m_presult значение recursion_stack.back().results
1085   Вызывает recursion_stack.pop_back()
1086   Возвращает true
1088 Если ((m_match_flags & match_not_null) && (position == (*m_presult)[0].first))
1089   Возвращает false
1090 Если ((m_match_flags & match_all) && (position != last))
1091   Возвращает false
1092 Если ((m_match_flags & regex_constants::match_not_initial_null) && (position == search_base))
1093   Возвращает false
1094 Вызывает m_presult->set_second(position)
1095 Записывает в pstate значение 0
1096 Записывает в m_has_found_match значение true
1097 Если ((m_match_flags & match_posix) == match_posix)
1099   Вызывает m_result.maybe_assign(*m_presult)
1100   Если ((m_match_flags & match_any) == 0)
1101     Возвращает false
1103 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
1104   Если (match_extra & m_match_flags)
1106     Цикл — for(unsigned i = 0; i < m_presult->size(); ++i)
1107       Если ((*m_presult)[i].matched)
1108         Вызывает ((*m_presult)[i]).get_captures().push_back((*m_presult)[i])
1111 Возвращает true
```

<a id="sym-1742996"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1115 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1115–1151

```
1122 Выбор ветви — switch(static_cast<const re_commit*>(pstate)->action)
1124   Ветка commit_commit
1125     Записывает в restart значение last
1126     Выходит из ближайшего цикла или switch — break;
1127   Ветка commit_skip
1128     Если (base != position)
1130       Записывает в restart значение position
1132       Операция — --restart
1134     Выходит из ближайшего цикла или switch — break;
1135   Ветка commit_prune
1136     Выходит из ближайшего цикла или switch — break;
1139 Объявляет — saved_state* pmp = m_backup_state;
1140 Операция — --pmp
1141 Если (pmp < m_stack_base)
1143   Вызывает extend_stack()
1144   Записывает в pmp значение m_backup_state
1145   Операция — --pmp
1147 Операция — (void) new (pmp)saved_state(16)
1148 Записывает в m_backup_state значение pmp
1149 Записывает в pstate значение pstate->next.p
1150 Возвращает true
```

<a id="sym-1742997"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1154 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1154–1169

```
1157 Объявляет — saved_state* pmp = m_backup_state;
1158 Операция — --pmp
1159 Если (pmp < m_stack_base)
1161   Вызывает extend_stack()
1162   Записывает в pmp значение m_backup_state
1163   Операция — --pmp
1165 Операция — (void) new (pmp)saved_state(17)
1166 Записывает в m_backup_state значение pmp
1167 Записывает в pstate значение pstate->next.p
1168 Возвращает true
```

<a id="sym-1742998"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1172 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren(int index,bool have_match)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1172–1214

```
1174 Цикл с условием — while(pstate)
1176   Если (pstate->type == syntax_element_endmark)
1178     Если (static_cast<const re_brace*>(pstate)->index == index)
1180       Если (have_match)
1181         Возвращает this->match_endmark()
1182       Записывает в pstate значение pstate->next.p
1183       Возвращает true
1185     Иначе
1189       Объявляет — const re_syntax_base* sp = pstate;
1190       Вызывает match_endmark()
1191       Если (!pstate)
1193         Вызывает unwind(true)
1196         Если (!pstate)
1197           Записывает в pstate значение sp->next.p
1200     Переходит к следующей итерации — continue;
1202   Иначе
1202     Если (pstate->type == syntax_element_match)
1203       Возвращает true
1204     Иначе
1204       Если (pstate->type == syntax_element_startmark)
1206         Объявляет — int idx = static_cast<const re_brace*>(pstate)->index;
1207         Записывает в pstate значение pstate->next.p
1208         Вызывает skip_until_paren(idx, false)
1209         Переходит к следующей итерации — continue;
1211   Записывает в pstate значение pstate->next.p
1213 Возвращает true
```

<a id="sym-1742999"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1224 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind(bool have_match)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST с фрагментами · строки 1224–1266

```
1226 Объявляет — static unwind_proc_type const s_unwind_table[19] = { &perl_matcher<BidiIterator, Allocator, traits>::unwind_end, &perl_matcher<BidiIterator, Allocator, traits>::unwind_paren, &perl_matcher<BidiIterator, Allocator, traits>::unwind_recursion_stopper, &perl_matcher<BidiIterator, Allocator, traits>::unwind_assertion, &perl_matcher<BidiIterator, Allocator, traits>::unwind_alt, &perl_matcher<BidiIterator, Allocator, traits>::unwind_repeater_counter, &perl_matcher<BidiIterator, Allocator, traits>::unwind_extra_block, &perl_matcher<BidiIterator, Allocator, traits>::unwind_greedy_single_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_slow_dot_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_fast_dot_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_char_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_short_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_long_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_non_greedy_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_recursion, &perl_matcher<BidiIterator, Allocator, traits>::unwind_recursion_pop, &perl_matcher<BidiIterator, Allocator, traits>::unwind_commit, &perl_matcher<BidiIterator, Allocator, traits>::unwind_then, &perl_matcher<BidiIterator, Allocator, traits>::unwind_case, };
1249 Записывает в m_recursive_result значение have_match
1250 Записывает в m_unwound_lookahead значение false
1251 Записывает в m_unwound_alt значение false
1252 Объявляет — unwind_proc_type unwinder;
1253 Объявляет — bool cont;
1257 Тело цикла — do
1259   Записывает в unwinder значение s_unwind_table[m_backup_state->state_id]
1260   Записывает в cont значение (this->*unwinder)(m_recursive_result)
1257 Условие продолжения — (cont)
1265 Возвращает pstate ? true : false
```

<a id="sym-1743000"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1269 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_end(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1269–1273

```
1271 Записывает в pstate значение 0
1272 Возвращает false
```

