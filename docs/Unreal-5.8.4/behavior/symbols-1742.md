# Записи 1741001–1742000

[По модулям](README.md) · [Предыдущий том](symbols-1741.md) · [Следующий том](symbols-1743.md)

<a id="sym-1741001"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getoffset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 203 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getoffset(const void * addr,const void * base)
```

AST · строки 203–206

```
205 Возвращает static_cast<const char*>(addr) - static_cast<const char*>(base)
```

<a id="sym-1741002"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 207 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getaddress(std::ptrdiff_t off)
```

AST · строки 207–210

```
209 Возвращает getaddress(off, m_pdata->m_data.data())
```

<a id="sym-1741003"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 211 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::getaddress(std::ptrdiff_t off,void * base)
```

AST · строки 211–214

```
213 Возвращает static_cast<re_syntax_base*>(static_cast<void*>(static_cast<char*>(base) + off))
```

<a id="sym-1741004"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 215 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::init(unsigned l_flags)
```

AST · строки 215–219

```
217 Записывает в m_pdata->m_flags значение l_flags
218 Записывает в m_icase значение l_flags & regex_constants::icase
```

<a id="sym-1741005"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 220 · function

```
regbase::flag_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::flags()
```

AST · строки 220–223

```
222 Возвращает m_pdata->m_flags
```

<a id="sym-1741006"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 224 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::flags(regbase::flag_type f)
```

AST · строки 224–231

```
226 Записывает в m_pdata->m_flags значение f
227 Если (m_icase != static_cast<bool>(f & regbase::icase))
229   Записывает в m_icase значение static_cast<bool>(f & regbase::icase)
```

<a id="sym-1741007"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 232 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_state(syntax_element_type t,std::size_t s=sizeof (re_syntax_base))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741028) · [вариант 2](symbols-1743.md#sym-1742421)

Употребления имени в той же области · [строка 678](symbols-1742.md#sym-1741037) · [строка 665](symbols-1743.md#sym-1742430)

<a id="sym-1741008"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::insert_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 233 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::insert_state(std::ptrdiff_t pos,syntax_element_type t,std::size_t s=sizeof (re_syntax_base))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741029) · [вариант 2](symbols-1743.md#sym-1742422)

<a id="sym-1741009"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 234 · prototype

```
re_literal * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_literal(charT c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741030) · [вариант 2](symbols-1743.md#sym-1742423)

<a id="sym-1741010"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 235 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741031) · [вариант 2](symbols-1743.md#sym-1742424)

<a id="sym-1741011"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 236 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set,mpl::false_ *)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741032)

<a id="sym-1741012"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 237 · prototype

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set,mpl::true_ *)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741036)

<a id="sym-1741013"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::finalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 238 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::finalize(const charT * p1,const charT * p2)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741037) · [вариант 2](symbols-1743.md#sym-1742430)

<a id="sym-1741014"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 257 · prototype

```
basic_regex_creator & boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::operator =(const basic_regex_creator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741015"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 258 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator(const basic_regex_creator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741016"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 260 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_pointers(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741038) · [вариант 2](symbols-1743.md#sym-1742431)

Употребления имени в той же области · [строка 692](symbols-1742.md#sym-1741037) · [строка 679](symbols-1743.md#sym-1742430)

<a id="sym-1741017"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_recursions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 261 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_recursions(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741039) · [вариант 2](symbols-1743.md#sym-1742432)

Употребления имени в той же области · [строка 696](symbols-1742.md#sym-1741037) · [строка 683](symbols-1743.md#sym-1742430)

<a id="sym-1741018"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 262 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmaps(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741040) · [вариант 2](symbols-1743.md#sym-1742433)

Употребления имени в той же области · [строка 703](symbols-1742.md#sym-1741037) · [строка 690](symbols-1743.md#sym-1742430)

<a id="sym-1741019"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::calculate_backstep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 263 · prototype

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::calculate_backstep(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741041) · [вариант 2](symbols-1743.md#sym-1742434)

<a id="sym-1741020"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 264 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmap(re_syntax_base * state,unsigned char * l_map,unsigned int * pnull,unsigned char mask)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741044) · [вариант 2](symbols-1743.md#sym-1742437)

Употребления имени в той же области · [строка 711](symbols-1742.md#sym-1741037) · [строка 970](symbols-1742.md#sym-1741040) · [строка 698](symbols-1743.md#sym-1742430) · [строка 957](symbols-1743.md#sym-1742433)

<a id="sym-1741021"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_restart_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 265 · prototype

```
unsigned boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_restart_type(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741045) · [вариант 2](symbols-1743.md#sym-1742438)

<a id="sym-1741022"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_all_masks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 266 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_all_masks(unsigned char * bits,unsigned char)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741046) · [вариант 2](symbols-1743.md#sym-1742439)

Употребления имени в той же области · [строка 1183](symbols-1742.md#sym-1741044) · [строка 1172](symbols-1743.md#sym-1742437)

<a id="sym-1741023"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::is_bad_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 267 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::is_bad_repeat(re_syntax_base * pt)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741047) · [вариант 2](symbols-1743.md#sym-1742440)

<a id="sym-1741024"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_bad_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 268 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_bad_repeat(re_syntax_base * pt)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741048) · [вариант 2](symbols-1743.md#sym-1742441)

Употребления имени в той же области · [строка 1304](symbols-1742.md#sym-1741044) · [строка 1293](symbols-1743.md#sym-1742437)

<a id="sym-1741025"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_repeat_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 269 · prototype

```
syntax_element_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_repeat_type(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741049) · [вариант 2](symbols-1743.md#sym-1742442)

<a id="sym-1741026"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::probe_leading_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 270 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::probe_leading_repeat(re_syntax_base * state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741050) · [вариант 2](symbols-1743.md#sym-1742443)

Употребления имени в той же области · [строка 715](symbols-1742.md#sym-1741037) · [строка 702](symbols-1743.md#sym-1742430)

<a id="sym-1741027"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 274 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::basic_regex_creator(regex_data<charT,traits> * data)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 274–296

```
275 Инициализирует — : m_pdata(data), m_traits(*(data->m_ptraits)), m_last_state(0), m_icase(false), m_repeater_id(0), m_has_backrefs(false), m_bad_repeats(0), m_has_recursions(false), m_word_mask(0), m_mask_space(0), m_lower_mask(0), m_upper_mask(0), m_alpha_mask(0)
278 Вызывает m_pdata->m_data.clear()
279 Записывает в m_pdata->m_status значение ::boost::regex_constants::error_ok
280 Объявляет — static const charT w = 'w';
281 Объявляет — static const charT s = 's';
282 Объявляет — static const charT l[5] = { 'l', 'o', 'w', 'e', 'r', };
283 Объявляет — static const charT u[5] = { 'u', 'p', 'p', 'e', 'r', };
284 Объявляет — static const charT a[5] = { 'a', 'l', 'p', 'h', 'a', };
285 Записывает в m_word_mask значение m_traits.lookup_classname(&w, &w +1)
286 Записывает в m_mask_space значение m_traits.lookup_classname(&s, &s +1)
287 Записывает в m_lower_mask значение m_traits.lookup_classname(l, l + 5)
288 Записывает в m_upper_mask значение m_traits.lookup_classname(u, u + 5)
289 Записывает в m_alpha_mask значение m_traits.lookup_classname(a, a + 5)
290 Записывает в m_pdata->m_word_mask значение m_word_mask
291 Вызывает BOOST_REGEX_ASSERT(m_word_mask != 0)
292 Вызывает BOOST_REGEX_ASSERT(m_mask_space != 0)
293 Вызывает BOOST_REGEX_ASSERT(m_lower_mask != 0)
294 Вызывает BOOST_REGEX_ASSERT(m_upper_mask != 0)
295 Вызывает BOOST_REGEX_ASSERT(m_alpha_mask != 0)
```

<a id="sym-1741028"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 299 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_state(syntax_element_type t,std::size_t s)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 299–315

```
302 Если (t == syntax_element_backref)
303   Записывает в this->m_has_backrefs значение true
305 Вызывает m_pdata->m_data.align()
307 Если (m_last_state)
308   Записывает в m_last_state->next.i значение m_pdata->m_data.size() - getoffset(m_last_state)
310 Записывает в m_last_state значение static_cast<re_syntax_base*>(m_pdata->m_data.extend(s))
312 Записывает в m_last_state->next.i значение 0
313 Записывает в m_last_state->type значение t
314 Возвращает m_last_state
```

<a id="sym-1741029"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::insert_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 318 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::insert_state(std::ptrdiff_t pos,syntax_element_type t,std::size_t s)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 318–334

```
321 Вызывает m_pdata->m_data.align()
323 Если (m_last_state)
324   Записывает в m_last_state->next.i значение m_pdata->m_data.size() - getoffset(m_last_state)
326 Объявляет — std::ptrdiff_t off = getoffset(m_last_state) + s;
328 Объявляет — re_syntax_base* new_state = static_cast<re_syntax_base*>(m_pdata->m_data.insert(pos, s));
330 Записывает в new_state->next.i значение s
331 Записывает в new_state->type значение t
332 Записывает в m_last_state значение getaddress(off)
333 Возвращает new_state
```

<a id="sym-1741030"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 337 · function

```
re_literal * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_literal(charT c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 337–359

```
339 Объявляет — re_literal* result;
341 Если ((0 == m_last_state) || (m_last_state->type != syntax_element_literal))
344   Записывает в result значение static_cast<re_literal*>(append_state(syntax_element_literal, sizeof(re_literal) + sizeof(charT)))
345   Записывает в result->length значение 1
346   Записывает в *static_cast<charT*>(static_cast<void*>(result+1)) значение m_traits.translate(c, m_icase)
348 Иначе
351   Объявляет — std::ptrdiff_t off = getoffset(m_last_state);
352   Вызывает m_pdata->m_data.extend(sizeof(charT))
353   Записывает в m_last_state значение result = static_cast<re_literal*>(getaddress(off))
354   Объявляет — charT* characters = static_cast<charT*>(static_cast<void*>(result+1));
355   Записывает в characters[result->length] значение m_traits.translate(c, m_icase)
356   Обновляет result->length операцией += с 1
358 Возвращает result
```

<a id="sym-1741031"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 362 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 362–369

```
365 Операция — typedef mpl::bool_< (sizeof(charT) == 1) > truth_type;
366 Возвращает char_set.has_digraphs() ? append_set(char_set, static_cast<mpl::false_*>(0)) : append_set(char_set, static_cast<truth_type*>(0))
```

<a id="sym-1741032"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 372 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set,mpl::false_ *)
```

AST · строки 372–514

```
375 Операция — typedef typename traits::string_type string_type;
376 Операция — typedef typename basic_char_set<charT, traits>::list_iterator item_iterator;
377 Операция — typedef typename basic_char_set<charT, traits>::set_iterator set_iterator;
378 Операция — typedef typename traits::char_class_type m_type;
380 Объявляет — re_set_long<m_type>* result = static_cast<re_set_long<m_type>*>(append_state(syntax_element_long_set, sizeof(re_set_long<m_type>)));
384 Записывает в result->csingles значение static_cast<unsigned int>(::boost::BOOST_REGEX_DETAIL_NS::distance(char_set.singles_begin(), char_set.singles_end()))
385 Записывает в result->cranges значение static_cast<unsigned int>(::boost::BOOST_REGEX_DETAIL_NS::distance(char_set.ranges_begin(), char_set.ranges_end())) / 2
386 Записывает в result->cequivalents значение static_cast<unsigned int>(::boost::BOOST_REGEX_DETAIL_NS::distance(char_set.equivalents_begin(), char_set.equivalents_end()))
387 Записывает в result->cclasses значение char_set.classes()
388 Записывает в result->cnclasses значение char_set.negated_classes()
389 Если (flags() & regbase::icase)
392   Если (((result->cclasses & m_lower_mask) == m_lower_mask) || ((result->cclasses & m_upper_mask) == m_upper_mask))
393     Обновляет result->cclasses операцией |= с m_alpha_mask
394   Если (((result->cnclasses & m_lower_mask) == m_lower_mask) || ((result->cnclasses & m_upper_mask) == m_upper_mask))
395     Обновляет result->cnclasses операцией |= с m_alpha_mask
398 Записывает в result->isnot значение char_set.is_negated()
399 Записывает в result->singleton значение !char_set.has_digraphs()
403 Объявляет — std::ptrdiff_t offset = getoffset(result);
407 Объявляет — item_iterator first, last;
408 Объявляет — set_iterator sfirst, slast;
409 Записывает в sfirst значение char_set.singles_begin()
410 Записывает в slast значение char_set.singles_end()
411 Цикл с условием — while(sfirst != slast)
413   Объявляет — charT* p = static_cast<charT*>(this->m_pdata->m_data.extend(sizeof(charT) * (sfirst->first == static_cast<charT>(0) ? 1 : sfirst->second ? 3 : 2)));
414   Записывает в p[0] значение m_traits.translate(sfirst->first, m_icase)
415   Если (sfirst->first == static_cast<charT>(0))
417     Записывает в p[0] значение 0
419   Иначе
419     Если (sfirst->second)
421       Записывает в p[1] значение m_traits.translate(sfirst->second, m_icase)
422       Записывает в p[2] значение 0
424     Иначе
425       Записывает в p[1] значение 0
426   Операция — ++sfirst
431 Записывает в first значение char_set.ranges_begin()
432 Записывает в last значение char_set.ranges_end()
433 Цикл с условием — while(first != last)
436   Объявляет — digraph<charT> c1 = *first;
437   Записывает в c1.first значение this->m_traits.translate(c1.first, this->m_icase)
438   Записывает в c1.second значение this->m_traits.translate(c1.second, this->m_icase)
439   Операция — ++first
440   Объявляет — digraph<charT> c2 = *first;
441   Записывает в c2.first значение this->m_traits.translate(c2.first, this->m_icase)
442   Записывает в c2.second значение this->m_traits.translate(c2.second, this->m_icase)
443   Операция — ++first
444   Объявляет — string_type s1, s2;
446   Если (flags() & regex_constants::collate)
449     Объявляет — charT a1[3] = { c1.first, c1.second, charT(0), };
450     Объявляет — charT a2[3] = { c2.first, c2.second, charT(0), };
451     Записывает в s1 значение this->m_traits.transform(a1, (a1[1] ? a1+2 : a1+1))
452     Записывает в s2 значение this->m_traits.transform(a2, (a2[1] ? a2+2 : a2+1))
453     Если (s1.empty())
454       Записывает в s1 значение string_type(1, charT(0))
455     Если (s2.empty())
456       Записывает в s2 значение string_type(1, charT(0))
458   Иначе
460     Если (c1.second)
462       Вызывает s1.insert(s1.end(), c1.first)
463       Вызывает s1.insert(s1.end(), c1.second)
465     Иначе
466       Записывает в s1 значение string_type(1, c1.first)
467     Если (c2.second)
469       Вызывает s2.insert(s2.end(), c2.first)
470       Вызывает s2.insert(s2.end(), c2.second)
472     Иначе
473       Вызывает s2.insert(s2.end(), c2.first)
475   Если (s1 > s2)
478     Возвращает 0
480   Объявляет — charT* p = static_cast<charT*>(this->m_pdata->m_data.extend(sizeof(charT) * (s1.size() + s2.size() + 2) ) );
481   Вызывает BOOST_REGEX_DETAIL_NS::copy(s1.begin(), s1.end(), p)
482   Записывает в p[s1.size()] значение charT(0)
483   Обновляет p операцией += с s1.size() + 1
484   Вызывает BOOST_REGEX_DETAIL_NS::copy(s2.begin(), s2.end(), p)
485   Записывает в p[s2.size()] значение charT(0)
490 Записывает в sfirst значение char_set.equivalents_begin()
491 Записывает в slast значение char_set.equivalents_end()
492 Цикл с условием — while(sfirst != slast)
494   Объявляет — string_type s;
495   Если (sfirst->second)
497     Объявляет — charT cs[3] = { sfirst->first, sfirst->second, charT(0), };
498     Записывает в s значение m_traits.transform_primary(cs, cs+2)
500   Иначе
501     Записывает в s значение m_traits.transform_primary(&sfirst->first, &sfirst->first+1)
502   Если (s.empty())
503     Возвращает 0
504   Объявляет — charT* p = static_cast<charT*>(this->m_pdata->m_data.extend(sizeof(charT) * (s.size()+1) ) );
505   Вызывает BOOST_REGEX_DETAIL_NS::copy(s.begin(), s.end(), p)
506   Записывает в p[s.size()] значение charT(0)
507   Операция — ++sfirst
512 Записывает в m_last_state значение result = static_cast<re_set_long<m_type>*>(getaddress(offset))
513 Возвращает result
```

<a id="sym-1741033"></a>

## boost::BOOST_REGEX_DETAIL_NS::char_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 517 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::char_less(T t1,T t2)
```

Результат определяет оператор < для левого операнда t1 и правого операнда t2.

AST · строки 517–520

```
519 Возвращает t1 < t2
```

<a id="sym-1741034"></a>

## boost::BOOST_REGEX_DETAIL_NS::char_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 521 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::char_less(char t1,char t2)
```

AST · строки 521–524

```
523 Возвращает static_cast<unsigned char>(t1) < static_cast<unsigned char>(t2)
```

<a id="sym-1741035"></a>

## boost::BOOST_REGEX_DETAIL_NS::char_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 525 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::char_less(signed char t1,signed char t2)
```

AST · строки 525–528

```
527 Возвращает static_cast<unsigned char>(t1) < static_cast<unsigned char>(t2)
```

<a id="sym-1741036"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 531 · function

```
re_syntax_base * boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::append_set(const basic_char_set<charT,traits> & char_set,mpl::true_ *)
```

AST · строки 531–669

```
534 Операция — typedef typename traits::string_type string_type;
535 Операция — typedef typename basic_char_set<charT, traits>::list_iterator item_iterator;
536 Операция — typedef typename basic_char_set<charT, traits>::set_iterator set_iterator;
538 Объявляет — re_set* result = static_cast<re_set*>(append_state(syntax_element_set, sizeof(re_set)));
539 Объявляет — bool negate = char_set.is_negated();
540 Вызывает std::memset(result->_map, 0, sizeof(result->_map))
544 Объявляет — item_iterator first, last;
545 Объявляет — set_iterator sfirst, slast;
546 Записывает в sfirst значение char_set.singles_begin()
547 Записывает в slast значение char_set.singles_end()
548 Цикл с условием — while(sfirst != slast)
550   Цикл — for(unsigned int i = 0; i < (1 << CHAR_BIT); ++i)
552     Если (this->m_traits.translate(static_cast<charT>(i), this->m_icase) == this->m_traits.translate(sfirst->first, this->m_icase))
554       Записывает в result->_map[i] значение true
556   Операция — ++sfirst
561 Записывает в first значение char_set.ranges_begin()
562 Записывает в last значение char_set.ranges_end()
563 Цикл с условием — while(first != last)
566   Объявляет — charT c1 = this->m_traits.translate(first->first, this->m_icase);
567   Операция — ++first
568   Объявляет — charT c2 = this->m_traits.translate(first->first, this->m_icase);
569   Операция — ++first
571   Если (flags() & regex_constants::collate)
574     Объявляет — charT c3[2] = { c1, charT(0), };
575     Объявляет — string_type s1 = this->m_traits.transform(c3, c3+1);
576     Записывает в c3[0] значение c2
577     Объявляет — string_type s2 = this->m_traits.transform(c3, c3+1);
578     Если (s1 > s2)
581       Возвращает 0
583     Вызывает BOOST_REGEX_ASSERT(c3[1] == charT(0))
584     Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
586       Записывает в c3[0] значение static_cast<charT>(i)
587       Объявляет — string_type s3 = this->m_traits.transform(c3, c3 +1);
588       Если ((s1 <= s3) && (s3 <= s2))
589         Записывает в result->_map[i] значение true
592   Иначе
594     Если (char_less(c2, c1))
597       Возвращает 0
600     Вызывает std::memset(result->_map + static_cast<unsigned char>(c1), true, static_cast<unsigned char>(1u) + static_cast<unsigned char>(static_cast<unsigned char>(c2) - static_cast<unsigned char>(c1)))
606 Операция — typedef typename traits::char_class_type m_type;
607 Объявляет — m_type m = char_set.classes();
608 Если (flags() & regbase::icase)
611   Если (((m & m_lower_mask) == m_lower_mask) || ((m & m_upper_mask) == m_upper_mask))
612     Обновляет m операцией |= с m_alpha_mask
614 Если (m != 0)
616   Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
618     Если (this->m_traits.isctype(static_cast<charT>(i), m))
619       Записывает в result->_map[i] значение true
625 Записывает в m значение char_set.negated_classes()
626 Если (flags() & regbase::icase)
629   Если (((m & m_lower_mask) == m_lower_mask) || ((m & m_upper_mask) == m_upper_mask))
630     Обновляет m операцией |= с m_alpha_mask
632 Если (m != 0)
634   Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
636     Если (0 == this->m_traits.isctype(static_cast<charT>(i), m))
637       Записывает в result->_map[i] значение true
643 Записывает в sfirst значение char_set.equivalents_begin()
644 Записывает в slast значение char_set.equivalents_end()
645 Цикл с условием — while(sfirst != slast)
647   Объявляет — string_type s;
648   Вызывает BOOST_REGEX_ASSERT(static_cast<charT>(0) == sfirst->second)
649   Записывает в s значение m_traits.transform_primary(&sfirst->first, &sfirst->first+1)
650   Если (s.empty())
651     Возвращает 0
652   Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
654     Объявляет — charT c[2] = { (static_cast<charT>(i)), charT(0), };
655     Объявляет — string_type s2 = this->m_traits.transform_primary(c, c+1);
656     Если (s == s2)
657       Записывает в result->_map[i] значение true
659   Операция — ++sfirst
661 Если (negate)
663   Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
665     Записывает в result->_map[i] значение !(result->_map[i])
668 Возвращает result
```

<a id="sym-1741037"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::finalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 672 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::finalize(const charT * p1,const charT * p2)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 672–716

```
674 Если (this->m_pdata->m_status)
675   Завершает вызов без значения
678 Вызывает append_state(syntax_element_match)
680 Объявляет — std::ptrdiff_t len = p2 - p1;
681 Записывает в m_pdata->m_expression_len значение len
682 Объявляет — charT* ps = static_cast<charT*>(m_pdata->m_data.extend(sizeof(charT) * (1 + (p2 - p1))));
683 Записывает в m_pdata->m_expression значение ps
684 Вызывает BOOST_REGEX_DETAIL_NS::copy(p1, p2, ps)
685 Записывает в ps[p2 - p1] значение 0
688 Записывает в m_pdata->m_status значение 0
690 Записывает в m_pdata->m_first_state значение static_cast<re_syntax_base*>(m_pdata->m_data.data())
692 Вызывает fixup_pointers(m_pdata->m_first_state)
693 Если (m_has_recursions)
695   Записывает в m_pdata->m_has_recursions значение true
696   Вызывает fixup_recursions(m_pdata->m_first_state)
697   Если (this->m_pdata->m_status)
698     Завершает вызов без значения
700 Иначе
701   Записывает в m_pdata->m_has_recursions значение false
703 Вызывает create_startmaps(m_pdata->m_first_state)
705 Вызывает std::memset(m_pdata->m_startmap, 0, sizeof(m_pdata->m_startmap))
706 Записывает в m_pdata->m_can_be_null значение 0
708 Записывает в m_bad_repeats значение 0
709 Если (m_has_recursions)
710   Вызывает m_recursion_checks.assign(1 + m_pdata->m_mark_count, 0u)
711 Вызывает create_startmap(m_pdata->m_first_state, m_pdata->m_startmap, &(m_pdata->m_can_be_null), mask_all)
713 Записывает в m_pdata->m_restart_type значение get_restart_type(m_pdata->m_first_state)
715 Вызывает probe_leading_repeat(m_pdata->m_first_state)
```

<a id="sym-1741038"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 719 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_pointers(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 719–755

```
721 Цикл с условием — while(state)
723   Выбор ветви — switch(state->type)
725     Ветка syntax_element_recurse
726       Записывает в m_has_recursions значение true
727       Если (state->next.i)
728         Записывает в state->next.p значение getaddress(state->next.i, state)
729       Иначе
730         Записывает в state->next.p значение 0
731       Выходит из ближайшего цикла или switch — break;
732     Ветка syntax_element_rep
733     Ветка syntax_element_dot_rep
734     Ветка syntax_element_char_rep
735     Ветка syntax_element_short_set_rep
736     Ветка syntax_element_long_set_rep
738       Записывает в static_cast<re_repeat*>(state)->state_id значение m_repeater_id++
739       Операция — BOOST_FALLTHROUGH
740     Ветка syntax_element_alt
741       Вызывает std::memset(static_cast<re_alt*>(state)->_map, 0, sizeof(static_cast<re_alt*>(state)->_map))
742       Записывает в static_cast<re_alt*>(state)->can_be_null значение 0
743       Операция — BOOST_FALLTHROUGH
744     Ветка syntax_element_jump
745       Записывает в static_cast<re_jump*>(state)->alt.p значение getaddress(static_cast<re_jump*>(state)->alt.i, state)
746       Операция — BOOST_FALLTHROUGH
747     Ветка default
748       Если (state->next.i)
749         Записывает в state->next.p значение getaddress(state->next.i, state)
750       Иначе
751         Записывает в state->next.p значение 0
753   Записывает в state значение state->next.p
```

<a id="sym-1741039"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_recursions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 758 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::fixup_recursions(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 758–891

```
760 Объявляет — re_syntax_base* base = state;
761 Цикл с условием — while(state)
763   Выбор ветви — switch(state->type)
765     Ветка syntax_element_assert_backref
768       Объявляет — int idx = static_cast<const re_brace*>(state)->index;
769       Если (idx < 0)
771         Записывает в idx значение -idx-1
772         Если (idx >= hash_value_mask)
774           Записывает в idx значение m_pdata->get_id(idx)
775           Если (idx <= 0)
778             Если (0 == this->m_pdata->m_status)
779               Записывает в this->m_pdata->m_status значение boost::regex_constants::error_bad_pattern
783             Записывает в this->m_pdata->m_expression значение 0
784             Записывает в this->m_pdata->m_expression_len значение 0
788             Если (0 == (this->flags() & regex_constants::no_except))
790               Объявляет — std::string message = "Encountered a forward reference to a marked sub-expression that does not exist.";
791               Объявляет — boost::regex_error e(message, boost::regex_constants::error_bad_pattern, 0);
792               Вызывает e.raise()
798       Выходит из ближайшего цикла или switch — break;
799     Ветка syntax_element_recurse
801       Объявляет — bool ok = false;
802       Объявляет — re_syntax_base* p = base;
803       Объявляет — std::ptrdiff_t idx = static_cast<re_jump*>(state)->alt.i;
804       Если (idx >= hash_value_mask)
810         Записывает в idx значение m_pdata->get_id(static_cast<int>(idx))
812       Если (idx < 0)
814         Записывает в ok значение false
816       Иначе
818         Цикл с условием — while(p)
820           Если ((p->type == syntax_element_startmark) && (static_cast<re_brace*>(p)->index == idx))
825             Записывает в static_cast<re_jump*>(state)->alt.p значение p
826             Записывает в ok значение true
830             Записывает в p значение p->next.p
831             Объявляет — int next_rep_id = 0;
832             Цикл с условием — while(p)
834               Выбор ветви — switch(p->type)
836                 Ветка syntax_element_rep
837                 Ветка syntax_element_dot_rep
838                 Ветка syntax_element_char_rep
839                 Ветка syntax_element_short_set_rep
840                 Ветка syntax_element_long_set_rep
841                   Записывает в next_rep_id значение static_cast<re_repeat*>(p)->state_id
842                   Выходит из ближайшего цикла или switch — break;
843                 Ветка syntax_element_endmark
844                   Если (static_cast<const re_brace*>(p)->index == idx)
845                     Записывает в next_rep_id значение -1
846                   Выходит из ближайшего цикла или switch — break;
847                 Ветка default
848                   Выходит из ближайшего цикла или switch — break;
850               Если (next_rep_id)
851                 Выходит из ближайшего цикла или switch — break;
852               Записывает в p значение p->next.p
854             Если (next_rep_id > 0)
856               Записывает в static_cast<re_recurse*>(state)->state_id значение next_rep_id - 1
859             Выходит из ближайшего цикла или switch — break;
861           Записывает в p значение p->next.p
864       Если (!ok)
867         Если (0 == this->m_pdata->m_status)
868           Записывает в this->m_pdata->m_status значение boost::regex_constants::error_bad_pattern
872         Записывает в this->m_pdata->m_expression значение 0
873         Записывает в this->m_pdata->m_expression_len значение 0
877         Если (0 == (this->flags() & regex_constants::no_except))
879           Объявляет — std::string message = "Encountered a forward reference to a recursive sub-expression that does not exist.";
880           Объявляет — boost::regex_error e(message, boost::regex_constants::error_bad_pattern, 0);
881           Вызывает e.raise()
885       Выходит из ближайшего цикла или switch — break;
886     Ветка default
887       Выходит из ближайшего цикла или switch — break;
889   Записывает в state значение state->next.p
```

<a id="sym-1741040"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 894 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmaps(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 894–981

```
904 Объявляет — bool l_icase = m_icase;
905 Объявляет — std::vector<std::pair<bool, re_syntax_base*> > v;
907 Цикл с условием — while(state)
909   Выбор ветви — switch(state->type)
911     Ветка syntax_element_toggle_case
913       Записывает в m_icase значение static_cast<re_case*>(state)->icase
914       Записывает в state значение state->next.p
915       Переходит к следующей итерации — continue;
916     Ветка syntax_element_alt
917     Ветка syntax_element_rep
918     Ветка syntax_element_dot_rep
919     Ветка syntax_element_char_rep
920     Ветка syntax_element_short_set_rep
921     Ветка syntax_element_long_set_rep
923       Вызывает v.push_back(std::pair<bool, re_syntax_base*>(m_icase, state))
924       Записывает в state значение state->next.p
925       Выходит из ближайшего цикла или switch — break;
926     Ветка syntax_element_backstep
928       Записывает в static_cast<re_brace*>(state)->index значение this->calculate_backstep(state->next.p)
930       Если (static_cast<re_brace*>(state)->index < 0)
933         Если (0 == this->m_pdata->m_status)
934           Записывает в this->m_pdata->m_status значение boost::regex_constants::error_bad_pattern
938         Записывает в this->m_pdata->m_expression значение 0
939         Записывает в this->m_pdata->m_expression_len значение 0
943         Если (0 == (this->flags() & regex_constants::no_except))
945           Объявляет — std::string message = "Invalid lookbehind assertion encountered in the regular expression.";
946           Объявляет — boost::regex_error e(message, boost::regex_constants::error_bad_pattern, 0);
947           Вызывает e.raise()
950       Операция — BOOST_FALLTHROUGH
951     Ветка default
952       Записывает в state значение state->next.p
957 Цикл с условием — while(!v.empty())
960   Если (m_has_recursions)
961     Вызывает m_recursion_checks.assign(1 + m_pdata->m_mark_count, 0u)
963   Объявляет — const std::pair<bool, re_syntax_base*>& p = v.back();
964   Записывает в m_icase значение p.first
965   Записывает в state значение p.second
966   Вызывает v.pop_back()
969   Записывает в m_bad_repeats значение 0
970   Вызывает create_startmap(state->next.p, static_cast<re_alt*>(state)->_map, &static_cast<re_alt*>(state)->can_be_null, mask_take)
971   Записывает в m_bad_repeats значение 0
973   Если (m_has_recursions)
974     Вызывает m_recursion_checks.assign(1 + m_pdata->m_mark_count, 0u)
975   Вызывает create_startmap(static_cast<re_alt*>(state)->alt.p, static_cast<re_alt*>(state)->_map, &static_cast<re_alt*>(state)->can_be_null, mask_skip)
977   Записывает в state->type значение this->get_repeat_type(state)
980 Записывает в m_icase значение l_icase
```

<a id="sym-1741041"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::calculate_backstep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 984 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::calculate_backstep(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 984–1074

```
986 Операция — typedef typename traits::char_class_type m_type;
987 Объявляет — int result = 0;
988 Цикл с условием — while(state)
990   Выбор ветви — switch(state->type)
992     Ветка syntax_element_startmark
993       Если ((static_cast<re_brace*>(state)->index == -1) || (static_cast<re_brace*>(state)->index == -2))
996         Записывает в state значение static_cast<re_jump*>(state->next.p)->alt.p->next.p
997         Переходит к следующей итерации — continue;
999       Иначе
999         Если (static_cast<re_brace*>(state)->index == -3)
1001           Записывает в state значение state->next.p->next.p
1002           Переходит к следующей итерации — continue;
1004       Выходит из ближайшего цикла или switch — break;
1005     Ветка syntax_element_endmark
1006       Если ((static_cast<re_brace*>(state)->index == -1) || (static_cast<re_brace*>(state)->index == -2))
1008         Возвращает result
1009       Выходит из ближайшего цикла или switch — break;
1010     Ветка syntax_element_literal
1011       Обновляет result операцией += с static_cast<re_literal*>(state)->length
1012       Выходит из ближайшего цикла или switch — break;
1013     Ветка syntax_element_wild
1014     Ветка syntax_element_set
1015       Обновляет result операцией += с 1
1016       Выходит из ближайшего цикла или switch — break;
1017     Ветка syntax_element_dot_rep
1018     Ветка syntax_element_char_rep
1019     Ветка syntax_element_short_set_rep
1020     Ветка syntax_element_backref
1021     Ветка syntax_element_rep
1022     Ветка syntax_element_combining
1023     Ветка syntax_element_long_set_rep
1024     Ветка syntax_element_backstep
1026       Объявляет — re_repeat* rep = static_cast<re_repeat *>(state);
1028       Записывает в state->type значение this->get_repeat_type(state)
1029       Если ((state->type == syntax_element_dot_rep) || (state->type == syntax_element_char_rep) || (state->type == syntax_element_short_set_rep))
1033         Если (rep->max != rep->min)
1034           Возвращает -1
1035         Обновляет result операцией += с static_cast<int>(rep->min)
1036         Записывает в state значение rep->alt.p
1037         Переходит к следующей итерации — continue;
1039       Иначе
1039         Если (state->type == syntax_element_long_set_rep)
1041           Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_long_set)
1042           Если (static_cast<re_set_long<m_type>*>(rep->next.p)->singleton == 0)
1043             Возвращает -1
1044           Если (rep->max != rep->min)
1045             Возвращает -1
1046           Обновляет result операцией += с static_cast<int>(rep->min)
1047           Записывает в state значение rep->alt.p
1048           Переходит к следующей итерации — continue;
1051       Возвращает -1
1052     Ветка syntax_element_long_set
1053       Если (static_cast<re_set_long<m_type>*>(state)->singleton == 0)
1054         Возвращает -1
1055       Обновляет result операцией += с 1
1056       Выходит из ближайшего цикла или switch — break;
1057     Ветка syntax_element_jump
1058       Записывает в state значение static_cast<re_jump*>(state)->alt.p
1059       Переходит к следующей итерации — continue;
1060     Ветка syntax_element_alt
1062       Объявляет — int r1 = calculate_backstep(state->next.p);
1063       Объявляет — int r2 = calculate_backstep(static_cast<re_alt*>(state)->alt.p);
1064       Если ((r1 < 0) || (r1 != r2))
1065         Возвращает -1
1066       Возвращает result + r1
1068     Ветка default
1069       Выходит из ближайшего цикла или switch — break;
1071   Записывает в state значение state->next.p
1073 Возвращает -1
```

<a id="sym-1741042"></a>

## boost::BOOST_REGEX_DETAIL_NS::recursion_saver::recursion_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 1080 · function

```
boost::BOOST_REGEX_DETAIL_NS::recursion_saver::recursion_saver(std::vector<unsigned char> * p)
```

AST · строки 1080–1080

```
1080 Инициализирует — : saved_state(*p), state(p)
1080 Пустое тело функции.
```

<a id="sym-1741043"></a>

## boost::BOOST_REGEX_DETAIL_NS::recursion_saver::~recursion_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 1081 · function

```
boost::BOOST_REGEX_DETAIL_NS::recursion_saver::~recursion_saver()
```

Передаёт управление state->swap с аргументами saved_state. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1084

```
1083 Вызывает state->swap(saved_state)
```

<a id="sym-1741044"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 1088 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::create_startmap(re_syntax_base * state,unsigned char * l_map,unsigned int * pnull,unsigned char mask)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1088–1392

```
1090 Объявляет — recursion_saver saved_recursions(&m_recursion_checks);
1091 Объявляет — int not_last_jump = 1;
1092 Объявляет — re_syntax_base* recursion_start = 0;
1093 Объявляет — int recursion_sub = 0;
1094 Объявляет — re_syntax_base* recursion_restart = 0;
1097 Объявляет — bool l_icase = m_icase;
1099 Цикл с условием — while(state)
1101   Выбор ветви — switch(state->type)
1103     Ветка syntax_element_toggle_case
1104       Записывает в l_icase значение static_cast<re_case*>(state)->icase
1105       Записывает в state значение state->next.p
1106       Выходит из ближайшего цикла или switch — break;
1107     Ветка syntax_element_literal
1111       Если (l_map)
1113         Обновляет l_map[0] операцией |= с mask_init
1114         Объявляет — charT first_char = *static_cast<charT*>(static_cast<void*>(static_cast<re_literal*>(state) + 1));
1115         Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1117           Если (m_traits.translate(static_cast<charT>(i), l_icase) == first_char)
1118             Обновляет l_map[i] операцией |= с mask
1121       Завершает вызов без значения
1123     Ветка syntax_element_end_line
1126       Если (l_map)
1128         Обновляет l_map[0] операцией |= с mask_init
1129         Обновляет l_map[static_cast<unsigned>('\n')] операцией |= с mask
1130         Обновляет l_map[static_cast<unsigned>('\r')] операцией |= с mask
1131         Обновляет l_map[static_cast<unsigned>('\f')] операцией |= с mask
1132         Обновляет l_map[0x85] операцией |= с mask
1135       Если (pnull)
1136         Вызывает create_startmap(state->next.p, 0, pnull, mask)
1137       Завершает вызов без значения
1139     Ветка syntax_element_recurse
1141       Вызывает BOOST_REGEX_ASSERT(static_cast<const re_jump*>(state)->alt.p->type == syntax_element_startmark)
1142       Записывает в recursion_sub значение static_cast<re_brace*>(static_cast<const re_jump*>(state)->alt.p)->index
1143       Если (m_recursion_checks[recursion_sub] & 1u)
1146         Если (0 == this->m_pdata->m_status)
1147           Записывает в this->m_pdata->m_status значение boost::regex_constants::error_bad_pattern
1151         Записывает в this->m_pdata->m_expression значение 0
1152         Записывает в this->m_pdata->m_expression_len значение 0
1156         Если (0 == (this->flags() & regex_constants::no_except))
1158           Объявляет — std::string message = "Encountered an infinite recursion.";
1159           Объявляет — boost::regex_error e(message, boost::regex_constants::error_bad_pattern, 0);
1160           Вызывает e.raise()
1163       Иначе
1163         Если (recursion_start == 0)
1165           Записывает в recursion_start значение state
1166           Записывает в recursion_restart значение state->next.p
1167           Записывает в state значение static_cast<re_jump*>(state)->alt.p
1168           Обновляет m_recursion_checks[recursion_sub] операцией |= с 1u
1169           Выходит из ближайшего цикла или switch — break;
1171       Обновляет m_recursion_checks[recursion_sub] операцией |= с 1u
1173       Операция — BOOST_FALLTHROUGH
1175     Ветка syntax_element_backref
1177       Если (pnull)
1178         Обновляет *pnull операцией |= с mask
1179       Операция — BOOST_FALLTHROUGH
1180     Ветка syntax_element_wild
1183       Вызывает set_all_masks(l_map, mask)
1184       Завершает вызов без значения
1186     Ветка syntax_element_accept
1187     Ветка syntax_element_match
1190       Вызывает set_all_masks(l_map, mask)
1191       Если (pnull)
1192         Обновляет *pnull операцией |= с mask
1193       Завершает вызов без значения
1195     Ветка syntax_element_word_start
1198       Вызывает create_startmap(state->next.p, l_map, pnull, mask)
1199       Если (l_map)
1201         Обновляет l_map[0] операцией |= с mask_init
1202         Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1204           Если (!m_traits.isctype(static_cast<charT>(i), m_word_mask))
1205             Обновляет l_map[i] операцией &= с static_cast<unsigned char>(~mask)
1208       Завершает вызов без значения
1210     Ветка syntax_element_word_end
1213       Вызывает create_startmap(state->next.p, l_map, pnull, mask)
1214       Если (l_map)
1216         Обновляет l_map[0] операцией |= с mask_init
1217         Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1219           Если (m_traits.isctype(static_cast<charT>(i), m_word_mask))
1220             Обновляет l_map[i] операцией &= с static_cast<unsigned char>(~mask)
1223       Завершает вызов без значения
1225     Ветка syntax_element_buffer_end
1228       Если (pnull)
1229         Обновляет *pnull операцией |= с mask
1230       Завершает вызов без значения
1232     Ветка syntax_element_long_set
1233       Если (l_map)
1235         Операция — typedef typename traits::char_class_type m_type;
1236         Если (static_cast<re_set_long<m_type>*>(state)->singleton)
1238           Обновляет l_map[0] операцией |= с mask_init
1239           Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1241             Объявляет — charT c = static_cast<charT>(i);
1242             Если (&c != re_is_set_member(&c, &c + 1, static_cast<re_set_long<m_type>*>(state), *m_pdata, l_icase))
1243               Обновляет l_map[i] операцией |= с mask
1246         Иначе
1247           Вызывает set_all_masks(l_map, mask)
1249       Завершает вызов без значения
1250     Ветка syntax_element_set
1251       Если (l_map)
1253         Обновляет l_map[0] операцией |= с mask_init
1254         Цикл — for(unsigned int i = 0; i < (1u << CHAR_BIT); ++i)
1256           Если (static_cast<re_set*>(state)->_map[ static_cast<unsigned char>(m_traits.translate(static_cast<charT>(i), l_icase))])
1258             Обновляет l_map[i] операцией |= с mask
1261       Завершает вызов без значения
1262     Ветка syntax_element_jump
1264       Записывает в state значение static_cast<re_alt*>(state)->alt.p
1265       Записывает в not_last_jump значение -1
1266       Выходит из ближайшего цикла или switch — break;
1267     Ветка syntax_element_alt
1268     Ветка syntax_element_rep
1269     Ветка syntax_element_dot_rep
1270     Ветка syntax_element_char_rep
1271     Ветка syntax_element_short_set_rep
1272     Ветка syntax_element_long_set_rep
1274       Объявляет — re_alt* rep = static_cast<re_alt*>(state);
1275       Если (rep->_map[0] & mask_init)
1277         Если (l_map)
1280           Обновляет l_map[0] операцией |= с mask_init
1281           Цикл — for(unsigned int i = 0; i <= UCHAR_MAX; ++i)
1283             Если (rep->_map[i] & mask_any)
1284               Обновляет l_map[i] операцией |= с mask
1287         Если (pnull)
1289           Если (rep->can_be_null & mask_any)
1290             Обновляет *pnull операцией |= с mask
1293       Иначе
1297         Если (is_bad_repeat(state))
1299           Вызывает set_all_masks(l_map, mask)
1300           Если (pnull)
1301             Обновляет *pnull операцией |= с mask
1302           Завершает вызов без значения
1304         Вызывает set_bad_repeat(state)
1305         Вызывает create_startmap(state->next.p, l_map, pnull, mask)
1306         Если ((state->type == syntax_element_alt) || (static_cast<re_repeat*>(state)->min == 0) || (not_last_jump == 0))
1309           Вызывает create_startmap(rep->alt.p, l_map, pnull, mask)
1312       Завершает вызов без значения
1313     Ветка syntax_element_soft_buffer_end
1315       Если (l_map)
1317         Обновляет l_map[0] операцией |= с mask_init
1318         Обновляет l_map[static_cast<unsigned>('\n')] операцией |= с mask
1319         Обновляет l_map[static_cast<unsigned>('\r')] операцией |= с mask
1321       Если (pnull)
1322         Обновляет *pnull операцией |= с mask
1323       Завершает вызов без значения
1324     Ветка syntax_element_endmark
1326       Если (static_cast<re_brace*>(state)->index < 0)
1329         Вызывает set_all_masks(l_map, mask)
1330         Если (pnull)
1331           Обновляет *pnull операцией |= с mask
1332         Завершает вызов без значения
1334       Иначе
1334         Если (recursion_start && (recursion_sub != 0) && (recursion_sub == static_cast<re_brace*>(state)->index))
1337           Записывает в recursion_start значение 0
1338           Записывает в state значение recursion_restart
1339           Выходит из ближайшего цикла или switch — break;
1348       Если (m_pdata->m_has_recursions && static_cast<re_brace*>(state)->index)
1350         Объявляет — bool ok = false;
1351         Объявляет — re_syntax_base* p = m_pdata->m_first_state;
1352         Цикл с условием — while(p)
1354           Если (p->type == syntax_element_recurse)
1356             Объявляет — re_brace* p2 = static_cast<re_brace*>(static_cast<re_jump*>(p)->alt.p);
1357             Если ((p2->type == syntax_element_startmark) && (p2->index == static_cast<re_brace*>(state)->index))
1359               Записывает в ok значение true
1360               Выходит из ближайшего цикла или switch — break;
1363           Записывает в p значение p->next.p
1365         Если (ok && ((m_recursion_checks[static_cast<re_brace*>(state)->index] & 2u) == 0))
1367           Обновляет m_recursion_checks[static_cast<re_brace*>(state)->index] операцией |= с 2u
1368           Вызывает create_startmap(p->next.p, l_map, pnull, mask)
1371       Записывает в state значение state->next.p
1372       Выходит из ближайшего цикла или switch — break;
1374     Ветка syntax_element_commit
1375       Вызывает set_all_masks(l_map, mask)
1377       Записывает в state значение state->next.p
1378       Выходит из ближайшего цикла или switch — break;
1379     Ветка syntax_element_startmark
1381       Если (static_cast<re_brace*>(state)->index == -3)
1383         Записывает в state значение state->next.p->next.p
1384         Выходит из ближайшего цикла или switch — break;
1386       Операция — BOOST_FALLTHROUGH
1387     Ветка default
1388       Записывает в state значение state->next.p
1390   Операция — ++not_last_jump
```

<a id="sym-1741045"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_restart_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 1395 · function

```
unsigned boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_restart_type(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1395–1422

```
1400 Цикл с условием — while(state)
1402   Выбор ветви — switch(state->type)
1404     Ветка syntax_element_startmark
1405     Ветка syntax_element_endmark
1406       Записывает в state значение state->next.p
1407       Переходит к следующей итерации — continue;
1408     Ветка syntax_element_start_line
1409       Возвращает regbase::restart_line
1410     Ветка syntax_element_word_start
1411       Возвращает regbase::restart_word
1412     Ветка syntax_element_buffer_start
1413       Возвращает regbase::restart_buf
1414     Ветка syntax_element_restart_continue
1415       Возвращает regbase::restart_continue
1416     Ветка default
1417       Записывает в state значение 0
1418       Переходит к следующей итерации — continue;
1421 Возвращает regbase::restart_any
```

<a id="sym-1741046"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_all_masks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 1425 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_all_masks(unsigned char * bits,unsigned char mask)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1425–1443

```
1432 Если (bits)
1434   Если (bits[0] == 0)
1435     Операция — (std::memset)(bits, mask, 1u << CHAR_BIT)
1436   Иначе
1438     Цикл — for(unsigned i = 0; i < (1u << CHAR_BIT); ++i)
1439       Обновляет bits[i] операцией |= с mask
1441   Обновляет bits[0] операцией |= с mask_init
```

<a id="sym-1741047"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::is_bad_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 1446 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::is_bad_repeat(re_syntax_base * pt)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1446–1465

```
1448 Выбор ветви — switch(pt->type)
1450   Ветка syntax_element_rep
1451   Ветка syntax_element_dot_rep
1452   Ветка syntax_element_char_rep
1453   Ветка syntax_element_short_set_rep
1454   Ветка syntax_element_long_set_rep
1456     Объявляет — unsigned state_id = static_cast<re_repeat*>(pt)->state_id;
1457     Если (state_id >= sizeof(m_bad_repeats) * CHAR_BIT)
1458       Возвращает true
1459     Объявляет — static const boost::uintmax_t one = 1uL;
1460     Возвращает m_bad_repeats & (one << state_id)
1462   Ветка default
1463     Возвращает false
```

<a id="sym-1741048"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_bad_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 1468 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::set_bad_repeat(re_syntax_base * pt)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1468–1487

```
1470 Выбор ветви — switch(pt->type)
1472   Ветка syntax_element_rep
1473   Ветка syntax_element_dot_rep
1474   Ветка syntax_element_char_rep
1475   Ветка syntax_element_short_set_rep
1476   Ветка syntax_element_long_set_rep
1478     Объявляет — unsigned state_id = static_cast<re_repeat*>(pt)->state_id;
1479     Объявляет — static const boost::uintmax_t one = 1uL;
1480     Если (state_id <= sizeof(m_bad_repeats) * CHAR_BIT)
1481       Обновляет m_bad_repeats операцией |= с (one << state_id)
1483     Выходит из ближайшего цикла или switch — break;
1484   Ветка default
1485     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1741049"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_repeat_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 1490 · function

```
syntax_element_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::get_repeat_type(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1490–1516

```
1492 Операция — typedef typename traits::char_class_type m_type;
1493 Если (state->type == syntax_element_rep)
1496   Если (state->next.p->next.p->next.p == static_cast<re_alt*>(state)->alt.p)
1498     Выбор ветви — switch(state->next.p->type)
1500       Ветка BOOST_REGEX_DETAIL_NS::syntax_element_wild
1501         Возвращает BOOST_REGEX_DETAIL_NS::syntax_element_dot_rep
1502       Ветка BOOST_REGEX_DETAIL_NS::syntax_element_literal
1503         Возвращает BOOST_REGEX_DETAIL_NS::syntax_element_char_rep
1504       Ветка BOOST_REGEX_DETAIL_NS::syntax_element_set
1505         Возвращает BOOST_REGEX_DETAIL_NS::syntax_element_short_set_rep
1506       Ветка BOOST_REGEX_DETAIL_NS::syntax_element_long_set
1507         Если (static_cast<BOOST_REGEX_DETAIL_NS::re_set_long<m_type>*>(state->next.p)->singleton)
1508           Возвращает BOOST_REGEX_DETAIL_NS::syntax_element_long_set_rep
1509         Выходит из ближайшего цикла или switch — break;
1510       Ветка default
1511         Выходит из ближайшего цикла или switch — break;
1515 Возвращает state->type
```

<a id="sym-1741050"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::probe_leading_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_creator.hpp, строка 1519 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_creator::probe_leading_repeat(re_syntax_base * state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_CREATOR_HPP
```

AST · строки 1519–1577

```
1523 Тело цикла — do
1525   Выбор ветви — switch(state->type)
1527     Ветка syntax_element_startmark
1528       Если (static_cast<re_brace*>(state)->index >= 0)
1530         Записывает в state значение state->next.p
1531         Переходит к следующей итерации — continue;
1533     Ветка препроцессора — #ifdef BOOST_MSVC
1534       Операция — # pragma warning(push)
1535       Операция — #pragma warning(disable:6011)
1537     Если ((static_cast<re_brace*>(state)->index == -1) || (static_cast<re_brace*>(state)->index == -2))
1541       Записывает в state значение static_cast<const re_jump*>(state->next.p)->alt.p->next.p
1542       Переходит к следующей итерации — continue;
1544     Ветка препроцессора — #ifdef BOOST_MSVC
1545       Операция — # pragma warning(pop)
1547     Если (static_cast<re_brace*>(state)->index == -3)
1550       Записывает в state значение state->next.p->next.p
1551       Переходит к следующей итерации — continue;
1553     Завершает вызов без значения
1554     Ветка syntax_element_endmark
1555     Ветка syntax_element_start_line
1556     Ветка syntax_element_end_line
1557     Ветка syntax_element_word_boundary
1558     Ветка syntax_element_within_word
1559     Ветка syntax_element_word_start
1560     Ветка syntax_element_word_end
1561     Ветка syntax_element_buffer_start
1562     Ветка syntax_element_buffer_end
1563     Ветка syntax_element_restart_continue
1564       Записывает в state значение state->next.p
1565       Выходит из ближайшего цикла или switch — break;
1566     Ветка syntax_element_dot_rep
1567     Ветка syntax_element_char_rep
1568     Ветка syntax_element_short_set_rep
1569     Ветка syntax_element_long_set_rep
1570       Если (this->m_has_backrefs == 0)
1571         Записывает в static_cast<re_repeat*>(state)->leading значение true
1572       Операция — BOOST_FALLTHROUGH
1573     Ветка default
1574       Завершает вызов без значения
1523 Условие продолжения — (state)
```

<a id="sym-1741051"></a>

## boost::BOOST_REGEX_DETAIL_NS::umax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 47 · function

```
boost::intmax_t boost::BOOST_REGEX_DETAIL_NS::umax(mpl::false_ const &)
```

AST · строки 47–51

```
50 Возвращает std::numeric_limits<boost::intmax_t>::is_specialized ? (std::numeric_limits<boost::intmax_t>::max)() : INT_MAX
```

<a id="sym-1741052"></a>

## boost::BOOST_REGEX_DETAIL_NS::umax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 52 · function

```
boost::intmax_t boost::BOOST_REGEX_DETAIL_NS::umax(mpl::true_ const &)
```

AST · строки 52–55

```
54 Возвращает (std::numeric_limits<std::size_t>::max)()
```

<a id="sym-1741053"></a>

## boost::BOOST_REGEX_DETAIL_NS::umax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 57 · function

```
boost::intmax_t boost::BOOST_REGEX_DETAIL_NS::umax()
```

AST с фрагментами · строки 57–60

```
59 Возвращает umax(mpl::bool_<std::numeric_limits<boost::intmax_t>::digits >= std::numeric_limits<std::size_t>::digits>())
```

<a id="sym-1741054"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 66 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser(regex_data<charT,traits> * data)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741085) · [вариант 2](symbols-1743.md#sym-1742478)

<a id="sym-1741055"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 67 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse(const charT * p1,const charT * p2,unsigned flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741056"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 68 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741087) · [вариант 2](symbols-1743.md#sym-1742480)

Употребления имени в той же области · [строка 151](symbols-1742.md#sym-1741086) · [строка 259](symbols-1742.md#sym-1741089) · [строка 361](symbols-1742.md#sym-1741091) · [строка 451](symbols-1742.md#sym-1741093)

<a id="sym-1741057"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 69 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position,std::string message,std::ptrdiff_t start_pos)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741088) · [вариант 2](symbols-1743.md#sym-1742481)

Употребления имени в той же области · [строка 151](symbols-1742.md#sym-1741086) · [строка 259](symbols-1742.md#sym-1741089) · [строка 361](symbols-1742.md#sym-1741091) · [строка 451](symbols-1742.md#sym-1741093)

<a id="sym-1741058"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 70 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position,const std::string & message)
```

Передаёт управление fail с аргументами error_code, position, message, position. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает fail(error_code, position, message, position)
```

<a id="sym-1741059"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 75 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_all()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741089) · [вариант 2](symbols-1743.md#sym-1742482)

Употребления имени в той же области · [строка 505](symbols-1742.md#sym-1741093) · [строка 2593](symbols-1742.md#sym-1741110) · [строка 492](symbols-1743.md#sym-1742486) · [строка 2569](symbols-1743.md#sym-1742503)

<a id="sym-1741060"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 76 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741090) · [вариант 2](symbols-1743.md#sym-1742483)

<a id="sym-1741061"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 77 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741091) · [вариант 2](symbols-1743.md#sym-1742484)

<a id="sym-1741062"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 78 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_literal()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741092) · [вариант 2](symbols-1743.md#sym-1742485)

Употребления имени в той же области · [строка 293](symbols-1742.md#sym-1741090) · [строка 401](symbols-1742.md#sym-1741091) · [строка 589](symbols-1742.md#sym-1741094) · [строка 1172](symbols-1742.md#sym-1741098)

<a id="sym-1741063"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_open_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 79 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_open_paren()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741093) · [вариант 2](symbols-1743.md#sym-1742486)

Употребления имени в той же области · [строка 341](symbols-1742.md#sym-1741091) · [строка 579](symbols-1742.md#sym-1741094) · [строка 333](symbols-1743.md#sym-1742484) · [строка 556](symbols-1743.md#sym-1742487)

<a id="sym-1741064"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 80 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic_escape()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741094) · [вариант 2](symbols-1743.md#sym-1742487)

Употребления имени в той же области · [строка 280](symbols-1742.md#sym-1741090) · [строка 272](symbols-1743.md#sym-1742483)

<a id="sym-1741065"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 81 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended_escape()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741095) · [вариант 2](symbols-1743.md#sym-1742488)

Употребления имени в той же области · [строка 345](symbols-1742.md#sym-1741091) · [строка 337](symbols-1743.md#sym-1742484)

<a id="sym-1741066"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_match_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 82 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_match_any()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741096) · [вариант 2](symbols-1743.md#sym-1742489)

Употребления имени в той же области · [строка 282](symbols-1742.md#sym-1741090) · [строка 347](symbols-1742.md#sym-1741091) · [строка 786](symbols-1742.md#sym-1741095) · [строка 274](symbols-1743.md#sym-1742483)

<a id="sym-1741067"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 83 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat(std::size_t low=0,std::size_t high=(std::numeric_limits<std::size_t>::max)())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741097) · [вариант 2](symbols-1743.md#sym-1742490)

Употребления имени в той же области · [строка 297](symbols-1742.md#sym-1741090) · [строка 365](symbols-1742.md#sym-1741091) · [строка 586](symbols-1742.md#sym-1741094) · [строка 1287](symbols-1742.md#sym-1741098)

<a id="sym-1741068"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 84 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat_range(bool isbasic)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741098) · [вариант 2](symbols-1743.md#sym-1742491)

Употребления имени в той же области · [строка 384](symbols-1742.md#sym-1741091) · [строка 602](symbols-1742.md#sym-1741094) · [строка 376](symbols-1743.md#sym-1742484) · [строка 579](symbols-1743.md#sym-1742487)

<a id="sym-1741069"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 85 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_alt()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741099) · [вариант 2](symbols-1743.md#sym-1742492)

Употребления имени в той же области · [строка 319](symbols-1742.md#sym-1741090) · [строка 394](symbols-1742.md#sym-1741091) · [строка 610](symbols-1742.md#sym-1741094) · [строка 311](symbols-1743.md#sym-1742483)

<a id="sym-1741070"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 86 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741100) · [вариант 2](symbols-1743.md#sym-1742493)

Употребления имени в той же области · [строка 316](symbols-1742.md#sym-1741090) · [строка 396](symbols-1742.md#sym-1741091) · [строка 308](symbols-1743.md#sym-1742483) · [строка 388](symbols-1743.md#sym-1742484)

<a id="sym-1741071"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 87 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_backref()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741108) · [вариант 2](symbols-1743.md#sym-1742501)

Употребления имени в той же области · [строка 615](symbols-1742.md#sym-1741094) · [строка 754](symbols-1742.md#sym-1741095) · [строка 592](symbols-1743.md#sym-1742487) · [строка 731](symbols-1743.md#sym-1742488)

<a id="sym-1741072"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 88 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set_literal(basic_char_set<charT,traits> & char_set)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741102) · [вариант 2](symbols-1743.md#sym-1742495)

Употребления имени в той же области · [строка 1383](symbols-1742.md#sym-1741100) · [строка 1469](symbols-1742.md#sym-1741101) · [строка 1362](symbols-1743.md#sym-1742493) · [строка 1448](symbols-1743.md#sym-1742494)

<a id="sym-1741073"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_inner_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 89 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_inner_set(basic_char_set<charT,traits> & char_set)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741101) · [вариант 2](symbols-1743.md#sym-1742494)

<a id="sym-1741074"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_QE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 90 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_QE()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741109) · [вариант 2](symbols-1743.md#sym-1742502)

Употребления имени в той же области · [строка 784](symbols-1742.md#sym-1741095) · [строка 761](symbols-1743.md#sym-1742488)

<a id="sym-1741075"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 91 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_extension()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741110) · [вариант 2](symbols-1743.md#sym-1742503)

Употребления имени в той же области · [строка 463](symbols-1742.md#sym-1741093) · [строка 455](symbols-1743.md#sym-1742486)

<a id="sym-1741076"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 92 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_verb()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741112) · [вариант 2](symbols-1743.md#sym-1742505)

Употребления имени в той же области · [строка 465](symbols-1742.md#sym-1741093) · [строка 457](symbols-1743.md#sym-1742486)

<a id="sym-1741077"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::match_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 93 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::match_verb(const char *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741111) · [вариант 2](symbols-1743.md#sym-1742504)

<a id="sym-1741078"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::add_emacs_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 94 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::add_emacs_code(bool negate)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741113) · [вариант 2](symbols-1743.md#sym-1742506)

Употребления имени в той же области · [строка 697](symbols-1742.md#sym-1741094) · [строка 674](symbols-1743.md#sym-1742487)

<a id="sym-1741079"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unwind_alts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 95 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unwind_alts(std::ptrdiff_t last_paren_start)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741115) · [вариант 2](symbols-1743.md#sym-1742508)

Употребления имени в той же области · [строка 186](symbols-1742.md#sym-1741086) · [строка 173](symbols-1743.md#sym-1742479)

<a id="sym-1741080"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::get_next_set_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 96 · prototype

```
digraph<charT> boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::get_next_set_literal(basic_char_set<charT,traits> & char_set)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741103) · [вариант 2](symbols-1743.md#sym-1742496)

<a id="sym-1741081"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unescape_character

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 97 · prototype

```
charT boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unescape_character()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741107) · [вариант 2](symbols-1743.md#sym-1742500)

<a id="sym-1741082"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 98 · prototype

```
regex_constants::syntax_option_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_options()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741114) · [вариант 2](symbols-1743.md#sym-1742507)

<a id="sym-1741083"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 124 · prototype

```
basic_regex_parser & boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::operator =(const basic_regex_parser &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741084"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 125 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser(const basic_regex_parser &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741085"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 129 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::basic_regex_parser(regex_data<charT,traits> * data)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 129–133

```
130 Инициализирует — : basic_regex_creator<charT, traits>(data), m_parser_proc(), m_base(0), m_end(0), m_position(0), m_mark_count(0), m_mark_reset(-1), m_max_mark(0), m_paren_start(0), m_alt_insert_point(0), m_has_case_change(false), m_recursion_count(0)
132 Пустое тело функции.
```

<a id="sym-1741086"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 136 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse(const charT * p1,const charT * p2,unsigned l_flags)
```

AST · строки 136–202

```
139 Вызывает this->init(l_flags)
141 Записывает в m_position значение m_base = p1
142 Записывает в m_end значение p2
144 Если ((p1 == p2) && ( ((l_flags & regbase::main_option_type) != regbase::perl_syntax_group) || (l_flags & regbase::no_empty_expressions) ) )
151   Вызывает fail(regex_constants::error_empty, 0)
152   Завершает вызов без значения
155 Выбор ветви — switch(l_flags & regbase::main_option_type)
157   Ветка regbase::perl_syntax_group
159     Записывает в m_parser_proc значение &basic_regex_parser<charT, traits>::parse_extended
163     Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_startmark, sizeof(re_brace)));
164     Записывает в br->index значение 0
165     Записывает в br->icase значение this->flags() & regbase::icase
166     Выходит из ближайшего цикла или switch — break;
168   Ветка regbase::basic_syntax_group
169     Записывает в m_parser_proc значение &basic_regex_parser<charT, traits>::parse_basic
170     Выходит из ближайшего цикла или switch — break;
171   Ветка regbase::literal
172     Записывает в m_parser_proc значение &basic_regex_parser<charT, traits>::parse_literal
173     Выходит из ближайшего цикла или switch — break;
174   Ветка default
177     Вызывает fail(regex_constants::error_unknown, 0, "An invalid combination of regular expression syntax flags was used.")
178     Завершает вызов без значения
182 Объявляет — bool result = parse_all();
186 Вызывает unwind_alts(-1)
188 Вызывает this->flags(l_flags)
191 Если (!result)
193   Вызывает fail(regex_constants::error_paren, ::boost::BOOST_REGEX_DETAIL_NS::distance(m_base, m_position), "Found a closing ) with no corresponding opening parenthesis.")
194   Завершает вызов без значения
197 Если (this->m_pdata->m_status)
198   Завершает вызов без значения
200 Записывает в this->m_pdata->m_mark_count значение 1u + (std::size_t)m_mark_count
201 Вызывает this->finalize(p1, p2)
```

<a id="sym-1741087"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 205 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 205–210

```
208 Объявляет — std::string message = this->m_pdata->m_ptraits->error_string(error_code);
209 Вызывает fail(error_code, position, message)
```

<a id="sym-1741088"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 213 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::fail(regex_constants::error_type error_code,std::ptrdiff_t position,std::string message,std::ptrdiff_t start_pos)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 213–251

```
215 Если (0 == this->m_pdata->m_status)
216   Записывает в this->m_pdata->m_status значение error_code
217 Записывает в m_position значение m_end
219 Ветка препроцессора — #ifndef BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS
223   Если (start_pos == position)
224     Записывает в start_pos значение (std::max)(static_cast<std::ptrdiff_t>(0), position - static_cast<std::ptrdiff_t>(10))
225   Объявляет — std::ptrdiff_t end_pos = (std::min)(position + static_cast<std::ptrdiff_t>(10), static_cast<std::ptrdiff_t>(m_end - m_base));
226   Если (error_code != regex_constants::error_empty)
228     Если ((start_pos != 0) || (end_pos != (m_end - m_base)))
229       Обновляет message операцией += с "  The error occurred while parsing the regular expression fragment: '"
230     Иначе
231       Обновляет message операцией += с "  The error occurred while parsing the regular expression: '"
232     Если (start_pos != end_pos)
234       Обновляет message операцией += с std::string(m_base + start_pos, m_base + position)
235       Обновляет message операцией += с ">>>HERE>>>"
236       Обновляет message операцией += с std::string(m_base + position, m_base + end_pos)
238     Обновляет message операцией += с "'."
242 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
243   Если (0 == (this->flags() & regex_constants::no_except))
245     Объявляет — boost::regex_error e(message, error_code, position);
246     Вызывает e.raise()
248   Ветка препроцессора — #else
249     Операция — (void)position
```

<a id="sym-1741089"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 254 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_all()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST с фрагментами · строки 254–268

```
256 Если (++m_recursion_count > 400)
259   Вызывает fail(boost::regex_constants::error_complexity, m_position - m_base, "Exceeded nested brace limit.")
261 Объявляет — bool result = true;
262 Цикл с условием — while(result && (m_position != m_end))
264   Записывает в result значение (this->*m_parser_proc)()
266 Операция — --m_recursion_count
267 Возвращает result
```

<a id="sym-1741090"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 275 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 275–326

```
277 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
279   Ветка regex_constants::syntax_escape
280     Возвращает parse_basic_escape()
281   Ветка regex_constants::syntax_dot
282     Возвращает parse_match_any()
283   Ветка regex_constants::syntax_caret
284     Операция — ++m_position
285     Вызывает this->append_state(syntax_element_start_line)
286     Выходит из ближайшего цикла или switch — break;
287   Ветка regex_constants::syntax_dollar
288     Операция — ++m_position
289     Вызывает this->append_state(syntax_element_end_line)
290     Выходит из ближайшего цикла или switch — break;
291   Ветка regex_constants::syntax_star
292     Если (!(this->m_last_state) || (this->m_last_state->type == syntax_element_start_line))
293       Возвращает parse_literal()
294     Иначе
296       Операция — ++m_position
297       Возвращает parse_repeat()
299   Ветка regex_constants::syntax_plus
300     Если (!(this->m_last_state) || (this->m_last_state->type == syntax_element_start_line) || !(this->flags() & regbase::emacs_ex))
301       Возвращает parse_literal()
302     Иначе
304       Операция — ++m_position
305       Возвращает parse_repeat(1)
307   Ветка regex_constants::syntax_question
308     Если (!(this->m_last_state) || (this->m_last_state->type == syntax_element_start_line) || !(this->flags() & regbase::emacs_ex))
309       Возвращает parse_literal()
310     Иначе
312       Операция — ++m_position
313       Возвращает parse_repeat(0, 1)
315   Ветка regex_constants::syntax_open_set
316     Возвращает parse_set()
317   Ветка regex_constants::syntax_newline
318     Если (this->flags() & regbase::newline_alt)
319       Возвращает parse_alt()
320     Иначе
321       Возвращает parse_literal()
322   Ветка default
323     Возвращает parse_literal()
325 Возвращает true
```

<a id="sym-1741091"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 335 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 335–420

```
337 Объявляет — bool result = true;
338 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
340   Ветка regex_constants::syntax_open_mark
341     Возвращает parse_open_paren()
342   Ветка regex_constants::syntax_close_mark
343     Возвращает false
344   Ветка regex_constants::syntax_escape
345     Возвращает parse_extended_escape()
346   Ветка regex_constants::syntax_dot
347     Возвращает parse_match_any()
348   Ветка regex_constants::syntax_caret
349     Операция — ++m_position
350     Вызывает this->append_state( (this->flags() & regex_constants::no_mod_m ? syntax_element_buffer_start : syntax_element_start_line))
352     Выходит из ближайшего цикла или switch — break;
353   Ветка regex_constants::syntax_dollar
354     Операция — ++m_position
355     Вызывает this->append_state( (this->flags() & regex_constants::no_mod_m ? syntax_element_buffer_end : syntax_element_end_line))
357     Выходит из ближайшего цикла или switch — break;
358   Ветка regex_constants::syntax_star
359     Если (m_position == this->m_base)
361       Вызывает fail(regex_constants::error_badrepeat, 0, "The repeat operator \"*\" cannot start a regular expression.")
362       Возвращает false
364     Операция — ++m_position
365     Возвращает parse_repeat()
366   Ветка regex_constants::syntax_question
367     Если (m_position == this->m_base)
369       Вызывает fail(regex_constants::error_badrepeat, 0, "The repeat operator \"?\" cannot start a regular expression.")
370       Возвращает false
372     Операция — ++m_position
373     Возвращает parse_repeat(0,1)
374   Ветка regex_constants::syntax_plus
375     Если (m_position == this->m_base)
377       Вызывает fail(regex_constants::error_badrepeat, 0, "The repeat operator \"+\" cannot start a regular expression.")
378       Возвращает false
380     Операция — ++m_position
381     Возвращает parse_repeat(1)
382   Ветка regex_constants::syntax_open_brace
383     Операция — ++m_position
384     Возвращает parse_repeat_range(false)
385   Ветка regex_constants::syntax_close_brace
386     Если ((this->flags() & regbase::no_perl_ex) == regbase::no_perl_ex)
388       Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, "Found a closing repetition operator } with no corresponding {.")
389       Возвращает false
391     Записывает в result значение parse_literal()
392     Выходит из ближайшего цикла или switch — break;
393   Ветка regex_constants::syntax_or
394     Возвращает parse_alt()
395   Ветка regex_constants::syntax_open_set
396     Возвращает parse_set()
397   Ветка regex_constants::syntax_newline
398     Если (this->flags() & regbase::newline_alt)
399       Возвращает parse_alt()
400     Иначе
401       Возвращает parse_literal()
402   Ветка regex_constants::syntax_hash
407     Если ((this->flags() & (regbase::no_perl_ex|regbase::mod_x)) == regbase::mod_x)
411       Цикл с условием — while((m_position != m_end) && !is_separator(*m_position++))
412       Возвращает true
414     Операция — BOOST_FALLTHROUGH
415   Ветка default
416     Записывает в result значение parse_literal()
417     Выходит из ближайшего цикла или switch — break;
419 Возвращает result
```

<a id="sym-1741092"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 429 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_literal()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 429–441

```
433 Если ( ((this->flags() & (regbase::main_option_type|regbase::mod_x|regbase::no_perl_ex)) != regbase::mod_x) || !this->m_traits.isctype(*m_position, this->m_mask_space))
438   Вызывает this->append_literal(*m_position)
439 Операция — ++m_position
440 Возвращает true
```

<a id="sym-1741093"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_open_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 444 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_open_paren()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 444–565

```
449 Если (++m_position == m_end)
451   Вызывает fail(regex_constants::error_paren, m_position - m_base)
452   Возвращает false
457 Если ( ((this->flags() & (regbase::main_option_type | regbase::no_perl_ex)) == 0) || ((this->flags() & (regbase::main_option_type | regbase::emacs_ex)) == (regbase::basic_syntax_group|regbase::emacs_ex)) )
462   Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_question)
463     Возвращает parse_perl_extension()
464   Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_star)
465     Возвращает parse_perl_verb()
470 Объявляет — unsigned markid = 0;
471 Если (0 == (this->flags() & regbase::nosubs))
473   Записывает в markid значение ++m_mark_count
474   Ветка препроцессора — #ifndef BOOST_NO_STD_DISTANCE
475     Если (this->flags() & regbase::save_subexpression_location)
476       Вызывает this->m_pdata->m_subs.push_back(std::pair<std::size_t, std::size_t>(std::distance(m_base, m_position) - 1, 0))
477     Ветка препроцессора — #else
478       Если (this->flags() & regbase::save_subexpression_location)
479         Вызывает this->m_pdata->m_subs.push_back(std::pair<std::size_t, std::size_t>((m_position - m_base) - 1, 0))
482 Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_startmark, sizeof(re_brace)));
483 Записывает в pb->index значение markid
484 Записывает в pb->icase значение this->flags() & regbase::icase
485 Объявляет — std::ptrdiff_t last_paren_start = this->getoffset(pb);
487 Объявляет — std::ptrdiff_t last_alt_point = m_alt_insert_point;
488 Вызывает this->m_pdata->m_data.align()
489 Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
493 Объявляет — regex_constants::syntax_option_type opts = this->flags();
494 Объявляет — bool old_case_change = m_has_case_change;
495 Записывает в m_has_case_change значение false
499 Объявляет — int mark_reset = m_mark_reset;
500 Записывает в m_mark_reset значение -1
505 Вызывает parse_all()
509 Если (0 == unwind_alts(last_paren_start))
510   Возвращает false
514 Если (m_has_case_change)
519   Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение opts & regbase::icase
523 Вызывает this->flags(opts)
524 Записывает в m_has_case_change значение old_case_change
528 Записывает в m_mark_reset значение mark_reset
532 Если (m_position == m_end)
534   Вызывает this->fail(regex_constants::error_paren, ::boost::BOOST_REGEX_DETAIL_NS::distance(m_base, m_end))
535   Возвращает false
537 Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
538   Возвращает false
539 Ветка препроцессора — #ifndef BOOST_NO_STD_DISTANCE
540   Если (markid && (this->flags() & regbase::save_subexpression_location))
541     Записывает в this->m_pdata->m_subs.at(markid - 1).second значение std::distance(m_base, m_position)
542   Ветка препроцессора — #else
543     Если (markid && (this->flags() & regbase::save_subexpression_location))
544       Записывает в this->m_pdata->m_subs.at(markid - 1).second значение (m_position - m_base)
546 Операция — ++m_position
550 Записывает в pb значение static_cast<re_brace*>(this->append_state(syntax_element_endmark, sizeof(re_brace)))
551 Записывает в pb->index значение markid
552 Записывает в pb->icase значение this->flags() & regbase::icase
553 Записывает в this->m_paren_start значение last_paren_start
557 Записывает в this->m_alt_insert_point значение last_alt_point
561 Если (markid > 0)
562   Вызывает this->m_backrefs.set(markid)
564 Возвращает true
```

<a id="sym-1741094"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 568 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_basic_escape()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 568–711

```
570 Если (++m_position == m_end)
572   Вызывает fail(regex_constants::error_paren, m_position - m_base)
573   Возвращает false
575 Объявляет — bool result = true;
576 Выбор ветви — switch(this->m_traits.escape_syntax_type(*m_position))
578   Ветка regex_constants::syntax_open_mark
579     Возвращает parse_open_paren()
580   Ветка regex_constants::syntax_close_mark
581     Возвращает false
582   Ветка regex_constants::syntax_plus
583     Если (this->flags() & regex_constants::bk_plus_qm)
585       Операция — ++m_position
586       Возвращает parse_repeat(1)
588     Иначе
589       Возвращает parse_literal()
590   Ветка regex_constants::syntax_question
591     Если (this->flags() & regex_constants::bk_plus_qm)
593       Операция — ++m_position
594       Возвращает parse_repeat(0, 1)
596     Иначе
597       Возвращает parse_literal()
598   Ветка regex_constants::syntax_open_brace
599     Если (this->flags() & regbase::no_intervals)
600       Возвращает parse_literal()
601     Операция — ++m_position
602     Возвращает parse_repeat_range(true)
603   Ветка regex_constants::syntax_close_brace
604     Если (this->flags() & regbase::no_intervals)
605       Возвращает parse_literal()
606     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, "Found a closing repetition operator } with no corresponding {.")
607     Возвращает false
608   Ветка regex_constants::syntax_or
609     Если (this->flags() & regbase::bk_vbar)
610       Возвращает parse_alt()
611     Иначе
612       Записывает в result значение parse_literal()
613     Выходит из ближайшего цикла или switch — break;
614   Ветка regex_constants::syntax_digit
615     Возвращает parse_backref()
616   Ветка regex_constants::escape_type_start_buffer
617     Если (this->flags() & regbase::emacs_ex)
619       Операция — ++m_position
620       Вызывает this->append_state(syntax_element_buffer_start)
622     Иначе
623       Записывает в result значение parse_literal()
624     Выходит из ближайшего цикла или switch — break;
625   Ветка regex_constants::escape_type_end_buffer
626     Если (this->flags() & regbase::emacs_ex)
628       Операция — ++m_position
629       Вызывает this->append_state(syntax_element_buffer_end)
631     Иначе
632       Записывает в result значение parse_literal()
633     Выходит из ближайшего цикла или switch — break;
634   Ветка regex_constants::escape_type_word_assert
635     Если (this->flags() & regbase::emacs_ex)
637       Операция — ++m_position
638       Вызывает this->append_state(syntax_element_word_boundary)
640     Иначе
641       Записывает в result значение parse_literal()
642     Выходит из ближайшего цикла или switch — break;
643   Ветка regex_constants::escape_type_not_word_assert
644     Если (this->flags() & regbase::emacs_ex)
646       Операция — ++m_position
647       Вызывает this->append_state(syntax_element_within_word)
649     Иначе
650       Записывает в result значение parse_literal()
651     Выходит из ближайшего цикла или switch — break;
652   Ветка regex_constants::escape_type_left_word
653     Если (this->flags() & regbase::emacs_ex)
655       Операция — ++m_position
656       Вызывает this->append_state(syntax_element_word_start)
658     Иначе
659       Записывает в result значение parse_literal()
660     Выходит из ближайшего цикла или switch — break;
661   Ветка regex_constants::escape_type_right_word
662     Если (this->flags() & regbase::emacs_ex)
664       Операция — ++m_position
665       Вызывает this->append_state(syntax_element_word_end)
667     Иначе
668       Записывает в result значение parse_literal()
669     Выходит из ближайшего цикла или switch — break;
670   Ветка default
671     Если (this->flags() & regbase::emacs_ex)
673       Объявляет — bool negate = true;
674       Выбор ветви — switch(*m_position)
676         Ветка 'w'
677           Записывает в negate значение false
678           Операция — BOOST_FALLTHROUGH
679         Ветка 'W'
681           Объявляет — basic_char_set<charT, traits> char_set;
682           Если (negate)
683             Вызывает char_set.negate()
684           Вызывает char_set.add_class(this->m_word_mask)
685           Если (0 == this->append_set(char_set))
687             Вызывает fail(regex_constants::error_ctype, m_position - m_base)
688             Возвращает false
690           Операция — ++m_position
691           Возвращает true
693         Ветка 's'
694           Записывает в negate значение false
695           Операция — BOOST_FALLTHROUGH
696         Ветка 'S'
697           Возвращает add_emacs_code(negate)
698         Ветка 'c'
699         Ветка 'C'
701           Вызывает fail(regex_constants::error_escape, m_position - m_base, "The \\c and \\C escape sequences are not supported by POSIX basic regular expressions: try the Perl syntax instead.")
702           Возвращает false
703         Ветка default
704           Выходит из ближайшего цикла или switch — break;
707     Записывает в result значение parse_literal()
708     Выходит из ближайшего цикла или switch — break;
710 Возвращает result
```

<a id="sym-1741095"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 714 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_extended_escape()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST с фрагментами · строки 714–962

```
716 Операция — ++m_position
717 Если (m_position == m_end)
719   Вызывает fail(regex_constants::error_escape, m_position - m_base, "Incomplete escape sequence found.")
720   Возвращает false
722 Объявляет — bool negate = false;
723 Выбор ветви — switch(this->m_traits.escape_syntax_type(*m_position))
725   Ветка regex_constants::escape_type_not_class
726     Записывает в negate значение true
727     Операция — BOOST_FALLTHROUGH
728   Ветка regex_constants::escape_type_class
730     Операция — escape_type_class_jump: typedef typename traits::char_class_type m_type;
732     Объявляет — m_type m = this->m_traits.lookup_classname(m_position, m_position+1);
733     Если (m != 0)
735       Объявляет — basic_char_set<charT, traits> char_set;
736       Если (negate)
737         Вызывает char_set.negate()
738       Вызывает char_set.add_class(m)
739       Если (0 == this->append_set(char_set))
741         Вызывает fail(regex_constants::error_ctype, m_position - m_base)
742         Возвращает false
744       Операция — ++m_position
745       Возвращает true
750     Вызывает this->append_literal(unescape_character())
751     Выходит из ближайшего цикла или switch — break;
753   Ветка regex_constants::syntax_digit
754     Возвращает parse_backref()
755   Ветка regex_constants::escape_type_left_word
756     Операция — ++m_position
757     Вызывает this->append_state(syntax_element_word_start)
758     Выходит из ближайшего цикла или switch — break;
759   Ветка regex_constants::escape_type_right_word
760     Операция — ++m_position
761     Вызывает this->append_state(syntax_element_word_end)
762     Выходит из ближайшего цикла или switch — break;
763   Ветка regex_constants::escape_type_start_buffer
764     Операция — ++m_position
765     Вызывает this->append_state(syntax_element_buffer_start)
766     Выходит из ближайшего цикла или switch — break;
767   Ветка regex_constants::escape_type_end_buffer
768     Операция — ++m_position
769     Вызывает this->append_state(syntax_element_buffer_end)
770     Выходит из ближайшего цикла или switch — break;
771   Ветка regex_constants::escape_type_word_assert
772     Операция — ++m_position
773     Вызывает this->append_state(syntax_element_word_boundary)
774     Выходит из ближайшего цикла или switch — break;
775   Ветка regex_constants::escape_type_not_word_assert
776     Операция — ++m_position
777     Вызывает this->append_state(syntax_element_within_word)
778     Выходит из ближайшего цикла или switch — break;
779   Ветка regex_constants::escape_type_Z
780     Операция — ++m_position
781     Вызывает this->append_state(syntax_element_soft_buffer_end)
782     Выходит из ближайшего цикла или switch — break;
783   Ветка regex_constants::escape_type_Q
784     Возвращает parse_QE()
785   Ветка regex_constants::escape_type_C
786     Возвращает parse_match_any()
787   Ветка regex_constants::escape_type_X
788     Операция — ++m_position
789     Вызывает this->append_state(syntax_element_combining)
790     Выходит из ближайшего цикла или switch — break;
791   Ветка regex_constants::escape_type_G
792     Операция — ++m_position
793     Вызывает this->append_state(syntax_element_restart_continue)
794     Выходит из ближайшего цикла или switch — break;
795   Ветка regex_constants::escape_type_not_property
796     Записывает в negate значение true
797     Операция — BOOST_FALLTHROUGH
798   Ветка regex_constants::escape_type_property
800     Операция — ++m_position
801     Объявляет — char_class_type m;
802     Если (m_position == m_end)
804       Вызывает fail(regex_constants::error_escape, m_position - m_base, "Incomplete property escape found.")
805       Возвращает false
808     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_open_brace)
810       Объявляет — const charT* base = m_position;
812       Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_brace))
813         Операция — ++m_position
814       Если (m_position == m_end)
816         Вызывает fail(regex_constants::error_escape, m_position - m_base, "Closing } missing from property escape sequence.")
817         Возвращает false
819       Записывает в m значение this->m_traits.lookup_classname(++base, m_position++)
821     Иначе
823       Записывает в m значение this->m_traits.lookup_classname(m_position, m_position+1)
824       Операция — ++m_position
826     Если (m != 0)
828       Объявляет — basic_char_set<charT, traits> char_set;
829       Если (negate)
830         Вызывает char_set.negate()
831       Вызывает char_set.add_class(m)
832       Если (0 == this->append_set(char_set))
834         Вызывает fail(regex_constants::error_ctype, m_position - m_base)
835         Возвращает false
837       Возвращает true
839     Вызывает fail(regex_constants::error_ctype, m_position - m_base, "Escape sequence was neither a valid property nor a valid character class name.")
840     Возвращает false
842   Ветка regex_constants::escape_type_reset_start_mark
843     Если (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex)))
845       Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_startmark, sizeof(re_brace)));
846       Записывает в pb->index значение -5
847       Записывает в pb->icase значение this->flags() & regbase::icase
848       Вызывает this->m_pdata->m_data.align()
849       Операция — ++m_position
850       Возвращает true
852     Переходит к метке — goto escape_type_class_jump;
853   Ветка regex_constants::escape_type_line_ending
854     Если (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex)))
856       Объявляет — const charT* e = get_escape_R_string<charT>();
857       Объявляет — const charT* old_position = m_position;
858       Объявляет — const charT* old_end = m_end;
859       Объявляет — const charT* old_base = m_base;
860       Записывает в m_position значение e
861       Записывает в m_base значение e
862       Записывает в m_end значение e + traits::length(e)
863       Объявляет — bool r = parse_all();
864       Записывает в m_position значение ++old_position
865       Записывает в m_end значение old_end
866       Записывает в m_base значение old_base
867       Возвращает r
869     Переходит к метке — goto escape_type_class_jump;
870   Ветка regex_constants::escape_type_extended_backref
871     Если (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex)))
873       Объявляет — bool have_brace = false;
874       Объявляет — bool negative = false;
875       Объявляет — static const char incomplete_message[] = "Incomplete \\g escape found.";
876       Если (++m_position == m_end)
878         Вызывает fail(regex_constants::error_escape, m_position - m_base, incomplete_message)
879         Возвращает false
882       Объявляет — regex_constants::syntax_type syn = this->m_traits.syntax_type(*m_position);
883       Объявляет — regex_constants::syntax_type syn_end = 0;
884       Если ((syn == regex_constants::syntax_open_brace) || (syn == regex_constants::escape_type_left_word) || (syn == regex_constants::escape_type_end_buffer))
888         Если (++m_position == m_end)
890           Вызывает fail(regex_constants::error_escape, m_position - m_base, incomplete_message)
891           Возвращает false
893         Записывает в have_brace значение true
894         Выбор ветви — switch(syn)
896           Ветка regex_constants::syntax_open_brace
897             Записывает в syn_end значение regex_constants::syntax_close_brace
898             Выходит из ближайшего цикла или switch — break;
899           Ветка regex_constants::escape_type_left_word
900             Записывает в syn_end значение regex_constants::escape_type_right_word
901             Выходит из ближайшего цикла или switch — break;
902           Ветка default
903             Записывает в syn_end значение regex_constants::escape_type_end_buffer
904             Выходит из ближайшего цикла или switch — break;
907       Записывает в negative значение (*m_position == static_cast<charT>('-'))
908       Если ((negative) && (++m_position == m_end))
910         Вызывает fail(regex_constants::error_escape, m_position - m_base, incomplete_message)
911         Возвращает false
913       Объявляет — const charT* pc = m_position;
914       Объявляет — boost::intmax_t i = this->m_traits.toi(pc, m_end, 10);
915       Если ((i < 0) && syn_end)
918         Объявляет — const charT* base = m_position;
919         Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != syn_end))
921           Операция — ++m_position
923         Записывает в i значение hash_value_from_capture_name(base, m_position)
924         Записывает в pc значение m_position
926       Если (negative)
927         Записывает в i значение 1 + (static_cast<boost::intmax_t>(m_mark_count) - i)
928       Если (((i < hash_value_mask) && (i > 0) && (this->m_backrefs.test(i))) || ((i >= hash_value_mask) && (this->m_pdata->get_id(i) > 0) && (this->m_backrefs.test(this->m_pdata->get_id(i)))))
930         Записывает в m_position значение pc
931         Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_backref, sizeof(re_brace)));
932         Записывает в pb->index значение i
933         Записывает в pb->icase значение this->flags() & regbase::icase
935       Иначе
937         Вызывает fail(regex_constants::error_backref, m_position - m_base)
938         Возвращает false
940       Записывает в m_position значение pc
941       Если (have_brace)
943         Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != syn_end))
945           Вызывает fail(regex_constants::error_escape, m_position - m_base, incomplete_message)
946           Возвращает false
948         Операция — ++m_position
950       Возвращает true
952     Переходит к метке — goto escape_type_class_jump;
953   Ветка regex_constants::escape_type_control_v
954     Если (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex)))
955       Переходит к метке — goto escape_type_class_jump;
956     Операция — BOOST_FALLTHROUGH
957   Ветка default
958     Вызывает this->append_literal(unescape_character())
959     Выходит из ближайшего цикла или switch — break;
961 Возвращает true
```

<a id="sym-1741096"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_match_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 965 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_match_any()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 965–978

```
970 Операция — ++m_position
971 Записывает в static_cast<re_dot*>( this->append_state(syntax_element_wild, sizeof(re_dot)) )->mask значение static_cast<unsigned char>(this->flags() & regbase::no_mod_s ? BOOST_REGEX_DETAIL_NS::force_not_newline : this->flags() & regbase::mod_s ? BOOST_REGEX_DETAIL_NS::force_newline : BOOST_REGEX_DETAIL_NS::dont_care)
977 Возвращает true
```

<a id="sym-1741097"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 981 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat(std::size_t low,std::size_t high)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 981–1148

```
983 Объявляет — bool greedy = true;
984 Объявляет — bool possessive = false;
985 Объявляет — std::size_t insert_point;
989 Если ((m_position != m_end) && ( (0 == (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))) || ((regbase::basic_syntax_group|regbase::emacs_ex) == (this->flags() & (regbase::main_option_type | regbase::emacs_ex))) ) )
997   Если ((this->flags() & (regbase::main_option_type | regbase::mod_x | regbase::no_perl_ex)) == regbase::mod_x)
1000     Цикл с условием — while ((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1001       Операция — ++m_position
1003   Если ((m_position != m_end) && (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_question))
1005     Записывает в greedy значение false
1006     Операция — ++m_position
1009   Если ((m_position != m_end) && (0 == (this->flags() & regbase::main_option_type)) && (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_plus))
1013     Записывает в possessive значение true
1014     Операция — ++m_position
1017 Если (0 == this->m_last_state)
1019   Вызывает fail(regex_constants::error_badrepeat, ::boost::BOOST_REGEX_DETAIL_NS::distance(m_base, m_position), "Nothing to repeat.")
1020   Возвращает false
1022 Если (this->m_last_state->type == syntax_element_endmark)
1025   Записывает в insert_point значение this->m_paren_start
1027 Иначе
1027   Если ((this->m_last_state->type == syntax_element_literal) && (static_cast<re_literal*>(this->m_last_state)->length > 1))
1030     Объявляет — re_literal* lit = static_cast<re_literal*>(this->m_last_state);
1031     Объявляет — charT c = (static_cast<charT*>(static_cast<void*>(lit+1)))[lit->length - 1];
1032     Обновляет lit->length операцией -= с 1
1034     Записывает в lit значение static_cast<re_literal*>(this->append_state(syntax_element_literal, sizeof(re_literal) + sizeof(charT)))
1035     Записывает в lit->length значение 1
1036     Записывает в (static_cast<charT*>(static_cast<void*>(lit+1)))[0] значение c
1037     Записывает в insert_point значение this->getoffset(this->m_last_state)
1039   Иначе
1042     Выбор ветви — switch(this->m_last_state->type)
1044       Ветка syntax_element_start_line
1045       Ветка syntax_element_end_line
1046       Ветка syntax_element_word_boundary
1047       Ветка syntax_element_within_word
1048       Ветка syntax_element_word_start
1049       Ветка syntax_element_word_end
1050       Ветка syntax_element_buffer_start
1051       Ветка syntax_element_buffer_end
1052       Ветка syntax_element_alt
1053       Ветка syntax_element_soft_buffer_end
1054       Ветка syntax_element_restart_continue
1055       Ветка syntax_element_jump
1056       Ветка syntax_element_startmark
1057       Ветка syntax_element_backstep
1058       Ветка syntax_element_toggle_case
1060         Вызывает fail(regex_constants::error_badrepeat, m_position - m_base)
1061         Возвращает false
1062       Ветка default
1064         Выходит из ближайшего цикла или switch — break;
1066     Записывает в insert_point значение this->getoffset(this->m_last_state)
1071 Объявляет — re_repeat* rep = static_cast<re_repeat*>(this->insert_state(insert_point, syntax_element_rep, re_repeater_size));
1072 Записывает в rep->min значение low
1073 Записывает в rep->max значение high
1074 Записывает в rep->greedy значение greedy
1075 Записывает в rep->leading значение false
1077 Объявляет — std::ptrdiff_t rep_off = this->getoffset(rep);
1079 Объявляет — re_jump* jmp = static_cast<re_jump*>(this->append_state(syntax_element_jump, sizeof(re_jump)));
1080 Записывает в jmp->alt.i значение rep_off - this->getoffset(jmp)
1081 Вызывает this->m_pdata->m_data.align()
1083 Записывает в rep значение static_cast<re_repeat*>(this->getaddress(rep_off))
1084 Записывает в rep->alt.i значение this->m_pdata->m_data.size() - rep_off
1089 Если (possessive)
1091   Если (m_position != m_end)
1097     Объявляет — bool contin = false;
1098     Тело цикла — do
1100       Если ((this->flags() & (regbase::main_option_type | regbase::mod_x | regbase::no_perl_ex)) == regbase::mod_x)
1103         Цикл с условием — while ((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1104           Операция — ++m_position
1106       Если (m_position != m_end)
1108         Выбор ветви — switch (this->m_traits.syntax_type(*m_position))
1110           Ветка regex_constants::syntax_star
1111           Ветка regex_constants::syntax_plus
1112           Ветка regex_constants::syntax_question
1113           Ветка regex_constants::syntax_open_brace
1114             Вызывает fail(regex_constants::error_badrepeat, m_position - m_base)
1115             Возвращает false
1116           Ветка regex_constants::syntax_open_mark
1118             Если ((m_position + 2 < m_end) && this->m_traits.syntax_type(*(m_position + 1)) == regex_constants::syntax_question && this->m_traits.syntax_type(*(m_position + 2)) == regex_constants::syntax_hash)
1121               Цикл с условием — while ((m_position != m_end) && (this->m_traits.syntax_type(*m_position++) != regex_constants::syntax_close_mark))
1124               Записывает в contin значение true
1126             Иначе
1127               Записывает в contin значение false
1128             Выходит из ближайшего цикла или switch — break;
1129           Ветка default
1130             Записывает в contin значение false
1133       Иначе
1134         Записывает в contin значение false
1098     Условие продолжения — (contin)
1137   Объявляет — re_brace* pb = static_cast<re_brace*>(this->insert_state(insert_point, syntax_element_startmark, sizeof(re_brace)));
1138   Записывает в pb->index значение -3
1139   Записывает в pb->icase значение this->flags() & regbase::icase
1140   Записывает в jmp значение static_cast<re_jump*>(this->insert_state(insert_point + sizeof(re_brace), syntax_element_jump, sizeof(re_jump)))
1141   Вызывает this->m_pdata->m_data.align()
1142   Записывает в jmp->alt.i значение this->m_pdata->m_data.size() - this->getoffset(jmp)
1143   Записывает в pb значение static_cast<re_brace*>(this->append_state(syntax_element_endmark, sizeof(re_brace)))
1144   Записывает в pb->index значение -3
1145   Записывает в pb->icase значение this->flags() & regbase::icase
1147 Возвращает true
```

<a id="sym-1741098"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1151 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_repeat_range(bool isbasic)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 1151–1288

```
1153 Объявляет — static const char incomplete_message[] = "Missing } in quantified repetition.";
1157 Объявляет — std::size_t min, max;
1158 Объявляет — boost::intmax_t v;
1160 Цикл с условием — while((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1161   Операция — ++m_position
1162 Если (this->m_position == this->m_end)
1164   Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1166     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1167     Возвращает false
1170   Операция — --m_position
1171   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1171     Операция — --m_position
1172   Возвращает parse_literal()
1175 Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
1177 Если ((v < 0) || (v > umax()))
1179   Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1181     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1182     Возвращает false
1185   Операция — --m_position
1186   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1186     Операция — --m_position
1187   Возвращает parse_literal()
1189 Цикл с условием — while((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1190   Операция — ++m_position
1191 Если (this->m_position == this->m_end)
1193   Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1195     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1196     Возвращает false
1199   Операция — --m_position
1200   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1200     Операция — --m_position
1201   Возвращает parse_literal()
1203 Записывает в min значение static_cast<std::size_t>(v)
1205 Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_comma)
1208   Операция — ++m_position
1210   Цикл с условием — while((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1211     Операция — ++m_position
1212   Если (this->m_position == this->m_end)
1214     Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1216       Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1217       Возвращает false
1220     Операция — --m_position
1221     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1221       Операция — --m_position
1222     Возвращает parse_literal()
1225   Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
1226   Записывает в max значение ((v >= 0) && (v < umax())) ? (std::size_t)v : (std::numeric_limits<std::size_t>::max)()
1228 Иначе
1231   Записывает в max значение min
1234 Цикл с условием — while((m_position != m_end) && this->m_traits.isctype(*m_position, this->m_mask_space))
1235   Операция — ++m_position
1237 Если (this->m_position == this->m_end)
1239   Если (this->flags() & (regbase::main_option_type | regbase::no_perl_ex))
1241     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1242     Возвращает false
1245   Операция — --m_position
1246   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1246     Операция — --m_position
1247   Возвращает parse_literal()
1249 Если (isbasic)
1251   Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_escape)
1253     Операция — ++m_position
1254     Если (this->m_position == this->m_end)
1256       Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1257       Возвращает false
1260   Иначе
1262     Вызывает fail(regex_constants::error_brace, this->m_position - this->m_base, incomplete_message)
1263     Возвращает false
1266 Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_brace)
1267   Операция — ++m_position
1268 Иначе
1271   Операция — --m_position
1272   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_brace)
1272     Операция — --m_position
1273   Возвращает parse_literal()
1278 Если (min > max)
1281   Обновляет m_position операцией -= с 2
1282   Цикл с условием — while(this->m_traits.isctype(*m_position, this->m_word_mask))
1282     Операция — --m_position
1283   Операция — ++m_position
1284   Вызывает fail(regex_constants::error_badbrace, m_position - m_base)
1285   Возвращает false
1287 Возвращает parse_repeat(min, max)
```

<a id="sym-1741099"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1291 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_alt()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 1291–1354

```
1297 Если ( ((this->m_last_state == 0) || (this->m_last_state->type == syntax_element_startmark)) && !( ((this->flags() & regbase::main_option_type) == regbase::perl_syntax_group) && ((this->flags() & regbase::no_empty_expressions) == 0) ) )
1307   Вызывает fail(regex_constants::error_empty, this->m_position - this->m_base, "A regular expression cannot start with the alternation operator |.")
1308   Возвращает false
1313 Если (m_max_mark < m_mark_count)
1314   Записывает в m_max_mark значение m_mark_count
1315 Если (m_mark_reset >= 0)
1316   Записывает в m_mark_count значение m_mark_reset
1318 Операция — ++m_position
1322 Объявляет — re_syntax_base* pj = this->append_state(BOOST_REGEX_DETAIL_NS::syntax_element_jump, sizeof(re_jump));
1323 Объявляет — std::ptrdiff_t jump_offset = this->getoffset(pj);
1327 Объявляет — re_alt* palt = static_cast<re_alt*>(this->insert_state(this->m_alt_insert_point, syntax_element_alt, re_alt_size));
1328 Обновляет jump_offset операцией += с re_alt_size
1329 Вызывает this->m_pdata->m_data.align()
1330 Записывает в palt->alt.i значение this->m_pdata->m_data.size() - this->getoffset(palt)
1335 Записывает в this->m_alt_insert_point значение this->m_pdata->m_data.size()
1340 Если (m_has_case_change)
1342   Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение this->m_icase
1352 Вызывает m_alt_jumps.push_back(jump_offset)
1353 Возвращает true
```

<a id="sym-1741100"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1357 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 1357–1446

```
1359 Объявляет — static const char incomplete_message[] = "Character set declaration starting with [ terminated prematurely - either no ] was found or the set had no content.";
1360 Операция — ++m_position
1361 Если (m_position == m_end)
1363   Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1364   Возвращает false
1366 Объявляет — basic_char_set<charT, traits> char_set;
1368 Объявляет — const charT* base = m_position;
1369 Объявляет — const charT* item_base = m_position;
1371 Цикл с условием — while(m_position != m_end)
1373   Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
1375     Ветка regex_constants::syntax_caret
1376       Если (m_position == base)
1378         Вызывает char_set.negate()
1379         Операция — ++m_position
1380         Записывает в item_base значение m_position
1382       Иначе
1383         Вызывает parse_set_literal(char_set)
1384       Выходит из ближайшего цикла или switch — break;
1385     Ветка regex_constants::syntax_close_set
1386       Если (m_position == item_base)
1388         Вызывает parse_set_literal(char_set)
1389         Выходит из ближайшего цикла или switch — break;
1391       Иначе
1393         Операция — ++m_position
1394         Если (0 == this->append_set(char_set))
1396           Вызывает fail(regex_constants::error_ctype, m_position - m_base)
1397           Возвращает false
1400       Возвращает true
1401     Ветка regex_constants::syntax_open_set
1402       Если (parse_inner_set(char_set))
1403         Выходит из ближайшего цикла или switch — break;
1404       Возвращает true
1405     Ветка regex_constants::syntax_escape
1411       Операция — ++m_position
1412       Если (this->m_traits.escape_syntax_type(*m_position) == regex_constants::escape_type_class)
1415         Объявляет — char_class_type m = this->m_traits.lookup_classname(m_position, m_position+1);
1416         Если (m != 0)
1418           Вызывает char_set.add_class(m)
1419           Операция — ++m_position
1420           Выходит из ближайшего цикла или switch — break;
1423       Иначе
1423         Если (this->m_traits.escape_syntax_type(*m_position) == regex_constants::escape_type_not_class)
1427           Объявляет — char_class_type m = this->m_traits.lookup_classname(m_position, m_position+1);
1428           Если (m != 0)
1430             Вызывает char_set.add_negated_class(m)
1431             Операция — ++m_position
1432             Выходит из ближайшего цикла или switch — break;
1436       Операция — --m_position
1437       Вызывает parse_set_literal(char_set)
1438       Выходит из ближайшего цикла или switch — break;
1440     Ветка default
1441       Вызывает parse_set_literal(char_set)
1442       Выходит из ближайшего цикла или switch — break;
1445 Возвращает m_position != m_end
```

<a id="sym-1741101"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_inner_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1449 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_inner_set(basic_char_set<charT,traits> & char_set)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 1449–1608

```
1451 Объявляет — static const char incomplete_message[] = "Character class declaration starting with [ terminated prematurely - either no ] was found or the set had no content.";
1457 Если (m_end == ++m_position)
1459   Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1460   Возвращает false
1462 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
1464   Ветка regex_constants::syntax_dot
1468     Операция — --m_position
1469     Вызывает parse_set_literal(char_set)
1470     Возвращает true
1471   Ветка regex_constants::syntax_colon
1474     Если ((this->flags() & (regbase::main_option_type | regbase::no_char_classes)) == (regbase::basic_syntax_group | regbase::no_char_classes))
1477       Операция — --m_position
1478       Вызывает parse_set_literal(char_set)
1479       Возвращает true
1482     Если (m_end == ++m_position)
1484       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1485       Возвращает false
1487     Объявляет — const charT* name_first = m_position;
1489     Если (m_end == ++m_position)
1491       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1492       Возвращает false
1494     Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_colon))
1496       Операция — ++m_position
1497     Объявляет — const charT* name_last = m_position;
1498     Если (m_end == m_position)
1500       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1501       Возвращает false
1503     Если ((m_end == ++m_position) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set))
1506       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1507       Возвращает false
1512     Объявляет — bool negated = false;
1513     Если (this->m_traits.syntax_type(*name_first) == regex_constants::syntax_caret)
1515       Операция — ++name_first
1516       Записывает в negated значение true
1518     Операция — typedef typename traits::char_class_type m_type;
1519     Объявляет — m_type m = this->m_traits.lookup_classname(name_first, name_last);
1520     Если (m == 0)
1522       Если (char_set.empty() && (name_last - name_first == 1))
1525         Операция — ++m_position
1526         Если ( (m_position != m_end) && (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_set))
1530           Если (this->m_traits.escape_syntax_type(*name_first) == regex_constants::escape_type_left_word)
1533             Операция — ++m_position
1534             Вызывает this->append_state(syntax_element_word_start)
1535             Возвращает false
1537           Если (this->m_traits.escape_syntax_type(*name_first) == regex_constants::escape_type_right_word)
1540             Операция — ++m_position
1541             Вызывает this->append_state(syntax_element_word_end)
1542             Возвращает false
1546       Вызывает fail(regex_constants::error_ctype, name_first - m_base)
1547       Возвращает false
1549     Если (!negated)
1550       Вызывает char_set.add_class(m)
1551     Иначе
1552       Вызывает char_set.add_negated_class(m)
1553     Операция — ++m_position
1554     Выходит из ближайшего цикла или switch — break;
1556   Ветка regex_constants::syntax_equal
1559     Если (m_end == ++m_position)
1561       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1562       Возвращает false
1564     Объявляет — const charT* name_first = m_position;
1566     Если (m_end == ++m_position)
1568       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1569       Возвращает false
1571     Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_equal))
1573       Операция — ++m_position
1574     Объявляет — const charT* name_last = m_position;
1575     Если (m_end == m_position)
1577       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1578       Возвращает false
1580     Если ((m_end == ++m_position) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set))
1583       Вызывает fail(regex_constants::error_brack, m_position - m_base, incomplete_message)
1584       Возвращает false
1586     Объявляет — string_type m = this->m_traits.lookup_collatename(name_first, name_last);
1587     Если (m.empty() || (m.size() > 2))
1589       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1590       Возвращает false
1592     Объявляет — digraph<charT> d;
1593     Записывает в d.first значение m[0]
1594     Если (m.size() > 1)
1595       Записывает в d.second значение m[1]
1596     Иначе
1597       Записывает в d.second значение 0
1598     Вызывает char_set.add_equivalent(d)
1599     Операция — ++m_position
1600     Выходит из ближайшего цикла или switch — break;
1602   Ветка default
1603     Операция — --m_position
1604     Вызывает parse_set_literal(char_set)
1605     Выходит из ближайшего цикла или switch — break;
1607 Возвращает true
```

<a id="sym-1741102"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1611 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_set_literal(basic_char_set<charT,traits> & char_set)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 1611–1652

```
1613 Объявляет — digraph<charT> start_range(get_next_set_literal(char_set));
1614 Если (m_end == m_position)
1616   Вызывает fail(regex_constants::error_brack, m_position - m_base)
1617   Завершает вызов без значения
1619 Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_dash)
1622   Если (m_end == ++m_position)
1624     Вызывает fail(regex_constants::error_brack, m_position - m_base)
1625     Завершает вызов без значения
1627   Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set)
1629     Объявляет — digraph<charT> end_range = get_next_set_literal(char_set);
1630     Вызывает char_set.add_range(start_range, end_range)
1631     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_dash)
1633       Если (m_end == ++m_position)
1635         Вызывает fail(regex_constants::error_brack, m_position - m_base)
1636         Завершает вызов без значения
1638       Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_set)
1641         Операция — --m_position
1642         Завершает вызов без значения
1644       Вызывает fail(regex_constants::error_range, m_position - m_base)
1645       Завершает вызов без значения
1647     Завершает вызов без значения
1649   Операция — --m_position
1651 Вызывает char_set.add_single(start_range)
```

<a id="sym-1741103"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::get_next_set_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1655 · function

```
digraph<charT> boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::get_next_set_literal(basic_char_set<charT,traits> & char_set)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 1655–1742

```
1657 Объявляет — digraph<charT> result;
1658 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
1660   Ветка regex_constants::syntax_dash
1661     Если (!char_set.empty())
1664       Если ((++m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set))
1666         Вызывает fail(regex_constants::error_range, m_position - m_base)
1667         Возвращает result
1669       Операция — --m_position
1671     Записывает в result.first значение *m_position++
1672     Возвращает result
1673   Ветка regex_constants::syntax_escape
1675     Если (this->flags() & regex_constants::no_escape_in_lists)
1677       Записывает в result значение *m_position++
1678       Выходит из ближайшего цикла или switch — break;
1680     Операция — ++m_position
1681     Записывает в result значение unescape_character()
1682     Выходит из ближайшего цикла или switch — break;
1683   Ветка regex_constants::syntax_open_set
1685     Если (m_end == ++m_position)
1687       Вызывает fail(regex_constants::error_collate, m_position - m_base)
1688       Возвращает result
1690     Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_dot)
1692       Операция — --m_position
1693       Записывает в result.first значение *m_position
1694       Операция — ++m_position
1695       Возвращает result
1697     Если (m_end == ++m_position)
1699       Вызывает fail(regex_constants::error_collate, m_position - m_base)
1700       Возвращает result
1702     Объявляет — const charT* name_first = m_position;
1704     Если (m_end == ++m_position)
1706       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1707       Возвращает result
1709     Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_dot))
1711       Операция — ++m_position
1712     Объявляет — const charT* name_last = m_position;
1713     Если (m_end == m_position)
1715       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1716       Возвращает result
1718     Если ((m_end == ++m_position) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_set))
1721       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1722       Возвращает result
1724     Операция — ++m_position
1725     Объявляет — string_type s = this->m_traits.lookup_collatename(name_first, name_last);
1726     Если (s.empty() || (s.size() > 2))
1728       Вызывает fail(regex_constants::error_collate, name_first - m_base)
1729       Возвращает result
1731     Записывает в result.first значение s[0]
1732     Если (s.size() > 1)
1733       Записывает в result.second значение s[1]
1734     Иначе
1735       Записывает в result.second значение 0
1736     Возвращает result
1738   Ветка default
1739     Записывает в result значение *m_position++
1741 Возвращает result
```

<a id="sym-1741104"></a>

## boost::BOOST_REGEX_DETAIL_NS::valid_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1748 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::valid_value(charT,boost::intmax_t v,const mpl::true_ &)
```

AST · строки 1748–1751

```
1750 Возвращает (v >> (sizeof(charT) * CHAR_BIT)) == 0
```

<a id="sym-1741105"></a>

## boost::BOOST_REGEX_DETAIL_NS::valid_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1753 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::valid_value(charT,boost::intmax_t,const mpl::false_ &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1753–1756

```
1755 Возвращает true
```

<a id="sym-1741106"></a>

## boost::BOOST_REGEX_DETAIL_NS::valid_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1758 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::valid_value(charT c,boost::intmax_t v)
```

AST · строки 1758–1761

```
1760 Возвращает valid_value(c, v, mpl::bool_<(sizeof(charT) < sizeof(boost::intmax_t))>())
```

<a id="sym-1741107"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unescape_character

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1764 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unescape_character()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 1764–1950

```
1766 Ветка препроцессора — #ifdef BOOST_MSVC
1767   Операция — #pragma warning(push)
1768   Операция — #pragma warning(disable:4127)
1770 Объявляет — charT result(0);
1771 Если (m_position == m_end)
1773   Вызывает fail(regex_constants::error_escape, m_position - m_base, "Escape sequence terminated prematurely.")
1774   Возвращает false
1776 Выбор ветви — switch(this->m_traits.escape_syntax_type(*m_position))
1778   Ветка regex_constants::escape_type_control_a
1779     Записывает в result значение charT('\a')
1780     Выходит из ближайшего цикла или switch — break;
1781   Ветка regex_constants::escape_type_e
1782     Записывает в result значение charT(27)
1783     Выходит из ближайшего цикла или switch — break;
1784   Ветка regex_constants::escape_type_control_f
1785     Записывает в result значение charT('\f')
1786     Выходит из ближайшего цикла или switch — break;
1787   Ветка regex_constants::escape_type_control_n
1788     Записывает в result значение charT('\n')
1789     Выходит из ближайшего цикла или switch — break;
1790   Ветка regex_constants::escape_type_control_r
1791     Записывает в result значение charT('\r')
1792     Выходит из ближайшего цикла или switch — break;
1793   Ветка regex_constants::escape_type_control_t
1794     Записывает в result значение charT('\t')
1795     Выходит из ближайшего цикла или switch — break;
1796   Ветка regex_constants::escape_type_control_v
1797     Записывает в result значение charT('\v')
1798     Выходит из ближайшего цикла или switch — break;
1799   Ветка regex_constants::escape_type_word_assert
1800     Записывает в result значение charT('\b')
1801     Выходит из ближайшего цикла или switch — break;
1802   Ветка regex_constants::escape_type_ascii_control
1803     Операция — ++m_position
1804     Если (m_position == m_end)
1807       Операция — --m_position
1808       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1808         Операция — --m_position
1809       Вызывает fail(regex_constants::error_escape, m_position - m_base, "ASCII escape sequence terminated prematurely.")
1810       Возвращает result
1812     Записывает в result значение static_cast<charT>(*m_position % 32)
1813     Выходит из ближайшего цикла или switch — break;
1814   Ветка regex_constants::escape_type_hex
1815     Операция — ++m_position
1816     Если (m_position == m_end)
1819       Операция — --m_position
1820       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1820         Операция — --m_position
1821       Вызывает fail(regex_constants::error_escape, m_position - m_base, "Hexadecimal escape sequence terminated prematurely.")
1822       Возвращает result
1825     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_open_brace)
1827       Операция — ++m_position
1828       Если (m_position == m_end)
1831         Операция — --m_position
1832         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1832           Операция — --m_position
1833         Вызывает fail(regex_constants::error_escape, m_position - m_base, "Missing } in hexadecimal escape sequence.")
1834         Возвращает result
1836       Объявляет — boost::intmax_t i = this->m_traits.toi(m_position, m_end, 16);
1837       Если ((m_position == m_end) || (i < 0) || ((std::numeric_limits<charT>::is_specialized) && (i > (boost::intmax_t)(std::numeric_limits<charT>::max)())) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_brace))
1843         Операция — --m_position
1844         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1844           Операция — --m_position
1845         Вызывает fail(regex_constants::error_badbrace, m_position - m_base, "Hexadecimal escape sequence was invalid.")
1846         Возвращает result
1848       Операция — ++m_position
1849       Записывает в result значение charT(i)
1851     Иначе
1853       Объявляет — std::ptrdiff_t len = (std::min)(static_cast<std::ptrdiff_t>(2), static_cast<std::ptrdiff_t>(m_end - m_position));
1854       Объявляет — boost::intmax_t i = this->m_traits.toi(m_position, m_position + len, 16);
1855       Если ((i < 0) || !valid_value(charT(0), i))
1859         Операция — --m_position
1860         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1860           Операция — --m_position
1861         Вызывает fail(regex_constants::error_escape, m_position - m_base, "Escape sequence did not encode a valid character.")
1862         Возвращает result
1864       Записывает в result значение charT(i)
1866     Возвращает result
1867   Ветка regex_constants::syntax_digit
1871     Объявляет — std::ptrdiff_t len = (std::min)(::boost::BOOST_REGEX_DETAIL_NS::distance(m_position, m_end), static_cast<std::ptrdiff_t>(4));
1872     Объявляет — const charT* bp = m_position;
1873     Объявляет — boost::intmax_t val = this->m_traits.toi(bp, bp + 1, 8);
1874     Если (val != 0)
1877       Операция — --m_position
1878       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1878         Операция — --m_position
1880       Вызывает fail(regex_constants::error_escape, m_position - m_base, "Invalid octal escape sequence.")
1881       Возвращает result
1883     Записывает в val значение this->m_traits.toi(m_position, m_position + len, 8)
1884     Если ((val < 0) || (val > (boost::intmax_t)(std::numeric_limits<charT>::max)()))
1887       Операция — --m_position
1888       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1888         Операция — --m_position
1889       Вызывает fail(regex_constants::error_escape, m_position - m_base, "Octal escape sequence is invalid.")
1890       Возвращает result
1892     Возвращает static_cast<charT>(val)
1894   Ветка regex_constants::escape_type_named_char
1896     Операция — ++m_position
1897     Если (m_position == m_end)
1900       Операция — --m_position
1901       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1901         Операция — --m_position
1902       Вызывает fail(regex_constants::error_escape, m_position - m_base)
1903       Возвращает false
1906     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_open_brace)
1908       Объявляет — const charT* base = m_position;
1910       Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_brace))
1911         Операция — ++m_position
1912       Если (m_position == m_end)
1915         Операция — --m_position
1916         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1916           Операция — --m_position
1917         Вызывает fail(regex_constants::error_escape, m_position - m_base)
1918         Возвращает false
1920       Объявляет — string_type s = this->m_traits.lookup_collatename(++base, m_position++);
1921       Если (s.empty())
1924         Операция — --m_position
1925         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1925           Операция — --m_position
1926         Вызывает fail(regex_constants::error_collate, m_position - m_base)
1927         Возвращает false
1929       Если (s.size() == 1)
1931         Возвращает s[0]
1936     Операция — --m_position
1937     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1937       Операция — --m_position
1938     Вызывает fail(regex_constants::error_escape, m_position - m_base)
1939     Возвращает false
1941   Ветка default
1942     Записывает в result значение *m_position
1943     Выходит из ближайшего цикла или switch — break;
1945 Операция — ++m_position
1946 Возвращает result
1947 Ветка препроцессора — #ifdef BOOST_MSVC
1948   Операция — #pragma warning(pop)
```

<a id="sym-1741108"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1953 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_backref()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 1953–1980

```
1955 Вызывает BOOST_REGEX_ASSERT(m_position != m_end)
1956 Объявляет — const charT* pc = m_position;
1957 Объявляет — boost::intmax_t i = this->m_traits.toi(pc, pc + 1, 10);
1958 Если ((i == 0) || (((this->flags() & regbase::main_option_type) == regbase::perl_syntax_group) && (this->flags() & regbase::no_bk_refs)))
1961   Объявляет — charT c = unescape_character();
1962   Вызывает this->append_literal(c)
1964 Иначе
1964   Если ((i > 0) && (this->m_backrefs.test(i)))
1966     Записывает в m_position значение pc
1967     Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_backref, sizeof(re_brace)));
1968     Записывает в pb->index значение i
1969     Записывает в pb->icase значение this->flags() & regbase::icase
1971   Иначе
1974     Операция — --m_position
1975     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
1975       Операция — --m_position
1976     Вызывает fail(regex_constants::error_backref, m_position - m_base)
1977     Возвращает false
1979 Возвращает true
```

<a id="sym-1741109"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_QE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 1983 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_QE()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 1983–2032

```
1985 Ветка препроцессора — #ifdef BOOST_MSVC
1986   Операция — #pragma warning(push)
1987   Операция — #pragma warning(disable:4127)
1992 Операция — ++m_position
1993 Объявляет — const charT* start = m_position;
1994 Объявляет — const charT* end;
1995 Тело цикла — do
1997   Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape))
1999     Операция — ++m_position
2000   Если (m_position == m_end)
2003     Записывает в end значение m_position
2004     Выходит из ближайшего цикла или switch — break;
2006   Если (++m_position == m_end)
2008     Вызывает fail(regex_constants::error_escape, m_position - m_base, "Unterminated \\Q...\\E sequence.")
2009     Возвращает false
2012   Если (this->m_traits.escape_syntax_type(*m_position) == regex_constants::escape_type_E)
2014     Операция — ++m_position
2015     Записывает в end значение m_position - 2
2016     Выходит из ближайшего цикла или switch — break;
1995 Условие продолжения — (true)
2023 Цикл с условием — while(start != end)
2025   Вызывает this->append_literal(*start)
2026   Операция — ++start
2028 Возвращает true
2029 Ветка препроцессора — #ifdef BOOST_MSVC
2030   Операция — #pragma warning(pop)
```

<a id="sym-1741110"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 2035 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_extension()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 2035–2741

```
2037 Если (++m_position == m_end)
2040   Операция — --m_position
2041   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2041     Операция — --m_position
2042   Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2043   Возвращает false
2050 Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_hash)
2052   Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position++) != regex_constants::syntax_close_mark))
2055   Возвращает true
2060 Объявляет — int markid = 0;
2061 Объявляет — std::ptrdiff_t jump_offset = 0;
2062 Объявляет — re_brace* pb = static_cast<re_brace*>(this->append_state(syntax_element_startmark, sizeof(re_brace)));
2063 Записывает в pb->icase значение this->flags() & regbase::icase
2064 Объявляет — std::ptrdiff_t last_paren_start = this->getoffset(pb);
2066 Объявляет — std::ptrdiff_t last_alt_point = m_alt_insert_point;
2067 Вызывает this->m_pdata->m_data.align()
2068 Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2069 Объявляет — std::ptrdiff_t expected_alt_point = m_alt_insert_point;
2070 Объявляет — bool restore_flags = true;
2071 Объявляет — regex_constants::syntax_option_type old_flags = this->flags();
2072 Объявляет — bool old_case_change = m_has_case_change;
2073 Записывает в m_has_case_change значение false
2074 Объявляет — charT name_delim;
2075 Объявляет — int mark_reset = m_mark_reset;
2076 Объявляет — int max_mark = m_max_mark;
2077 Записывает в m_mark_reset значение -1
2078 Записывает в m_max_mark значение m_mark_count
2079 Объявляет — boost::intmax_t v;
2083 Выбор ветви — switch(this->m_traits.syntax_type(*m_position))
2085   Ветка regex_constants::syntax_or
2086     Записывает в m_mark_reset значение m_mark_count
2087     Операция — BOOST_FALLTHROUGH
2088   Ветка regex_constants::syntax_colon
2092     Записывает в pb->index значение markid = 0
2093     Операция — ++m_position
2094     Выходит из ближайшего цикла или switch — break;
2095   Ветка regex_constants::syntax_digit
2100     Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
2101     Если ((v < 0) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2104       Операция — --m_position
2105       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2105         Операция — --m_position
2106       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "The recursive sub-expression refers to an invalid marking group, or is unterminated.")
2107       Возвращает false
2109     Операция — insert_recursion: pb->index = markid = 0;
2111     Объявляет — re_recurse* pr = static_cast<re_recurse*>(this->append_state(syntax_element_recurse, sizeof(re_recurse)));
2112     Записывает в pr->alt.i значение v
2113     Записывает в pr->state_id значение 0
2114     Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение this->flags() & regbase::icase
2117     Выходит из ближайшего цикла или switch — break;
2119   Ветка regex_constants::syntax_plus
2123     Операция — ++m_position
2124     Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
2125     Если ((v <= 0) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2128       Операция — --m_position
2129       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2129         Операция — --m_position
2130       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "An invalid or unterminated recursive sub-expression.")
2131       Возвращает false
2133     Если ((std::numeric_limits<boost::intmax_t>::max)() - m_mark_count < v)
2135       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "An invalid or unterminated recursive sub-expression.")
2136       Возвращает false
2138     Обновляет v операцией += с m_mark_count
2139     Переходит к метке — goto insert_recursion;
2140   Ветка regex_constants::syntax_dash
2144     Операция — ++m_position
2145     Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
2146     Если (v <= 0)
2148       Операция — --m_position
2150       Переходит к метке — goto option_group_jump;
2152     Записывает в v значение static_cast<boost::intmax_t>(m_mark_count) + 1 - v
2153     Если (v <= 0)
2156       Операция — --m_position
2157       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2157         Операция — --m_position
2158       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "An invalid or unterminated recursive sub-expression.")
2159       Возвращает false
2161     Переходит к метке — goto insert_recursion;
2162   Ветка regex_constants::syntax_equal
2163     Записывает в pb->index значение markid = -1
2164     Операция — ++m_position
2165     Записывает в jump_offset значение this->getoffset(this->append_state(syntax_element_jump, sizeof(re_jump)))
2166     Вызывает this->m_pdata->m_data.align()
2167     Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2168     Выходит из ближайшего цикла или switch — break;
2169   Ветка regex_constants::syntax_not
2170     Записывает в pb->index значение markid = -2
2171     Операция — ++m_position
2172     Записывает в jump_offset значение this->getoffset(this->append_state(syntax_element_jump, sizeof(re_jump)))
2173     Вызывает this->m_pdata->m_data.align()
2174     Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2175     Выходит из ближайшего цикла или switch — break;
2176   Ветка regex_constants::escape_type_left_word
2179     Если (++m_position == m_end)
2182       Операция — --m_position
2183       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2183         Операция — --m_position
2184       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2185       Возвращает false
2187     Объявляет — regex_constants::syntax_type t = this->m_traits.syntax_type(*m_position);
2188     Если (t == regex_constants::syntax_not)
2189       Записывает в pb->index значение markid = -2
2190     Иначе
2190       Если (t == regex_constants::syntax_equal)
2191         Записывает в pb->index значение markid = -1
2192       Иначе
2195         Записывает в name_delim значение '>'
2196         Операция — --m_position
2197         Переходит к метке — goto named_capture_jump;
2199     Операция — ++m_position
2200     Записывает в jump_offset значение this->getoffset(this->append_state(syntax_element_jump, sizeof(re_jump)))
2201     Вызывает this->append_state(syntax_element_backstep, sizeof(re_brace))
2202     Вызывает this->m_pdata->m_data.align()
2203     Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2204     Выходит из ближайшего цикла или switch — break;
2206   Ветка regex_constants::escape_type_right_word
2210     Записывает в pb->index значение markid = -3
2211     Операция — ++m_position
2212     Записывает в jump_offset значение this->getoffset(this->append_state(syntax_element_jump, sizeof(re_jump)))
2213     Вызывает this->m_pdata->m_data.align()
2214     Записывает в m_alt_insert_point значение this->m_pdata->m_data.size()
2215     Выходит из ближайшего цикла или switch — break;
2216   Ветка regex_constants::syntax_open_mark
2219     Записывает в pb->index значение markid = -4
2220     Если (++m_position == m_end)
2223       Операция — --m_position
2224       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2224         Операция — --m_position
2225       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2226       Возвращает false
2228     Записывает в v значение this->m_traits.toi(m_position, m_end, 10)
2229     Если (m_position == m_end)
2232       Операция — --m_position
2233       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2233         Операция — --m_position
2234       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2235       Возвращает false
2237     Если (*m_position == charT('R'))
2239       Если (++m_position == m_end)
2242         Операция — --m_position
2243         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2243           Операция — --m_position
2244         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2245         Возвращает false
2247       Если (*m_position == charT('&'))
2249         Объявляет — const charT* base = ++m_position;
2250         Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2251           Операция — ++m_position
2252         Если (m_position == m_end)
2255           Операция — --m_position
2256           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2256             Операция — --m_position
2257           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2258           Возвращает false
2260         Записывает в v значение -static_cast<int>(hash_value_from_capture_name(base, m_position))
2262       Иначе
2264         Записывает в v значение -this->m_traits.toi(m_position, m_end, 10)
2266       Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_assert_backref, sizeof(re_brace)));
2267       Записывает в br->index значение v < 0 ? (v - 1) : 0
2268       Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2271         Операция — --m_position
2272         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2272           Операция — --m_position
2273         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2274         Возвращает false
2276       Если (++m_position == m_end)
2279         Операция — --m_position
2280         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2280           Операция — --m_position
2281         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2282         Возвращает false
2285     Иначе
2285       Если ((*m_position == charT('\'')) || (*m_position == charT('<')))
2287         Объявляет — const charT* base = ++m_position;
2288         Цикл с условием — while((m_position != m_end) && (*m_position != charT('>')) && (*m_position != charT('\'')))
2289           Операция — ++m_position
2290         Если (m_position == m_end)
2293           Операция — --m_position
2294           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2294             Операция — --m_position
2295           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2296           Возвращает false
2298         Записывает в v значение static_cast<int>(hash_value_from_capture_name(base, m_position))
2299         Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_assert_backref, sizeof(re_brace)));
2300         Записывает в br->index значение v
2301         Если (((*m_position != charT('>')) && (*m_position != charT('\''))) || (++m_position == m_end))
2304           Операция — --m_position
2305           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2305             Операция — --m_position
2306           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "Unterminated named capture.")
2307           Возвращает false
2309         Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2312           Операция — --m_position
2313           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2313             Операция — --m_position
2314           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2315           Возвращает false
2317         Если (++m_position == m_end)
2320           Операция — --m_position
2321           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2321             Операция — --m_position
2322           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2323           Возвращает false
2326       Иначе
2326         Если (*m_position == charT('D'))
2328           Объявляет — const char* def = "DEFINE";
2329           Цикл с условием — while(*def && (m_position != m_end) && (*m_position == charT(*def)))
2330             Операция — ++m_position, ++def
2331           Если ((m_position == m_end) || *def)
2334             Операция — --m_position
2335             Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2335               Операция — --m_position
2336             Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2337             Возвращает false
2339           Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_assert_backref, sizeof(re_brace)));
2340           Записывает в br->index значение 9999
2341           Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2344             Операция — --m_position
2345             Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2345               Операция — --m_position
2346             Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2347             Возвращает false
2349           Если (++m_position == m_end)
2352             Операция — --m_position
2353             Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2353               Операция — --m_position
2354             Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2355             Возвращает false
2358         Иначе
2358           Если (v > 0)
2360             Объявляет — re_brace* br = static_cast<re_brace*>(this->append_state(syntax_element_assert_backref, sizeof(re_brace)));
2361             Записывает в br->index значение v
2362             Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2365               Операция — --m_position
2366               Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2366                 Операция — --m_position
2367               Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2368               Возвращает false
2370             Если (++m_position == m_end)
2373               Операция — --m_position
2374               Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2374                 Операция — --m_position
2375               Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2376               Возвращает false
2379           Иначе
2382             Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_question)
2385               Операция — --m_position
2386               Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2386                 Операция — --m_position
2387               Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2388               Возвращает false
2390             Если (++m_position == m_end)
2393               Операция — --m_position
2394               Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2394                 Операция — --m_position
2395               Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2396               Возвращает false
2398             Если (this->m_traits.syntax_type(*m_position) == regex_constants::escape_type_left_word)
2400               Если (++m_position == m_end)
2403                 Операция — --m_position
2404                 Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2404                   Операция — --m_position
2405                 Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2406                 Возвращает false
2408               Если ((this->m_traits.syntax_type(*m_position) != regex_constants::syntax_equal) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_not))
2412                 Операция — --m_position
2413                 Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2413                   Операция — --m_position
2414                 Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2415                 Возвращает false
2417               Обновляет m_position операцией -= с 3
2419             Иначе
2421               Если ((this->m_traits.syntax_type(*m_position) != regex_constants::syntax_equal) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_not))
2425                 Операция — --m_position
2426                 Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2426                   Операция — --m_position
2427                 Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2428                 Возвращает false
2430               Обновляет m_position операцией -= с 2
2433     Выходит из ближайшего цикла или switch — break;
2435   Ветка regex_constants::syntax_close_mark
2437     Операция — --m_position
2438     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2438       Операция — --m_position
2439     Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2440     Возвращает false
2441   Ветка regex_constants::escape_type_end_buffer
2443     Записывает в name_delim значение *m_position
2444     Операция — named_capture_jump: markid = 0;
2446     Если (0 == (this->flags() & regbase::nosubs))
2448       Записывает в markid значение ++m_mark_count
2449       Ветка препроцессора — #ifndef BOOST_NO_STD_DISTANCE
2450         Если (this->flags() & regbase::save_subexpression_location)
2451           Вызывает this->m_pdata->m_subs.push_back(std::pair<std::size_t, std::size_t>(std::distance(m_base, m_position) - 2, 0))
2452         Ветка препроцессора — #else
2453           Если (this->flags() & regbase::save_subexpression_location)
2454             Вызывает this->m_pdata->m_subs.push_back(std::pair<std::size_t, std::size_t>((m_position - m_base) - 2, 0))
2457     Записывает в pb->index значение markid
2458     Объявляет — const charT* base = ++m_position;
2459     Если (m_position == m_end)
2462       Операция — --m_position
2463       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2463         Операция — --m_position
2464       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2465       Возвращает false
2467     Цикл с условием — while((m_position != m_end) && (*m_position != name_delim))
2468       Операция — ++m_position
2469     Если (m_position == m_end)
2472       Операция — --m_position
2473       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2473         Операция — --m_position
2474       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2475       Возвращает false
2477     Вызывает this->m_pdata->set_name(base, m_position, markid)
2478     Операция — ++m_position
2479     Выходит из ближайшего цикла или switch — break;
2481   Ветка default
2482     Если (*m_position == charT('R'))
2484       Операция — ++m_position
2485       Записывает в v значение 0
2486       Если (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark)
2489         Операция — --m_position
2490         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2490           Операция — --m_position
2491         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2492         Возвращает false
2494       Переходит к метке — goto insert_recursion;
2496     Если (*m_position == charT('&'))
2498       Операция — ++m_position
2499       Объявляет — const charT* base = m_position;
2500       Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2501         Операция — ++m_position
2502       Если (m_position == m_end)
2505         Операция — --m_position
2506         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2506           Операция — --m_position
2507         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2508         Возвращает false
2510       Записывает в v значение static_cast<int>(hash_value_from_capture_name(base, m_position))
2511       Переходит к метке — goto insert_recursion;
2513     Если (*m_position == charT('P'))
2515       Операция — ++m_position
2516       Если (m_position == m_end)
2519         Операция — --m_position
2520         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2520           Операция — --m_position
2521         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2522         Возвращает false
2524       Если (*m_position == charT('>'))
2526         Операция — ++m_position
2527         Объявляет — const charT* base = m_position;
2528         Цикл с условием — while((m_position != m_end) && (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2529           Операция — ++m_position
2530         Если (m_position == m_end)
2533           Операция — --m_position
2534           Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2534             Операция — --m_position
2535           Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2536           Возвращает false
2538         Записывает в v значение static_cast<int>(hash_value_from_capture_name(base, m_position))
2539         Переходит к метке — goto insert_recursion;
2545     Операция — option_group_jump: regex_constants::syntax_option_type opts = parse_options();
2547     Если (m_position == m_end)
2550       Операция — --m_position
2551       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2551         Операция — --m_position
2552       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2553       Возвращает false
2556     Записывает в m_has_case_change значение ((opts & regbase::icase) != (this->flags() & regbase::icase))
2557     Записывает в pb->index значение markid = 0
2558     Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_mark)
2561       Вызывает this->flags(opts)
2562       Записывает в restore_flags значение false
2563       Обновляет old_case_change операцией |= с m_has_case_change
2565     Иначе
2565       Если (this->m_traits.syntax_type(*m_position) == regex_constants::syntax_colon)
2568         Вызывает this->flags(opts)
2569         Операция — ++m_position
2571       Иначе
2574         Операция — --m_position
2575         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2575           Операция — --m_position
2576         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2577         Возвращает false
2581     Если (m_has_case_change)
2583       Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение opts & regbase::icase
2593 Вызывает parse_all()
2597 Если (0 == unwind_alts(last_paren_start))
2600   Операция — --m_position
2601   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2601     Операция — --m_position
2602   Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "Invalid alternation operators within (?...) block.")
2603   Возвращает false
2608 Если (m_position == m_end)
2611   Операция — --m_position
2612   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2612     Операция — --m_position
2613   Вызывает this->fail(regex_constants::error_paren, ::boost::BOOST_REGEX_DETAIL_NS::distance(m_base, m_end))
2614   Возвращает false
2616 Вызывает BOOST_REGEX_ASSERT(this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_mark)
2617 Операция — ++m_position
2621 Если (restore_flags)
2624   Если (m_has_case_change)
2626     Записывает в static_cast<re_case*>( this->append_state(syntax_element_toggle_case, sizeof(re_case)) )->icase значение old_flags & regbase::icase
2630   Вызывает this->flags(old_flags)
2635 Если (jump_offset)
2637   Вызывает this->m_pdata->m_data.align()
2638   Объявляет — re_jump* jmp = static_cast<re_jump*>(this->getaddress(jump_offset));
2639   Записывает в jmp->alt.i значение this->m_pdata->m_data.size() - this->getoffset(jmp)
2640   Если ((this->m_last_state == jmp) && (markid != -2))
2646     Операция — --m_position
2647     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2647       Операция — --m_position
2648     Вызывает fail(regex_constants::error_perl_extension, m_position - m_base, "Invalid or empty zero width assertion.")
2649     Возвращает false
2656 Если (markid == -4)
2658   Объявляет — re_syntax_base* b = this->getaddress(expected_alt_point);
2660   Если (b->type != syntax_element_alt)
2662     Объявляет — re_alt* alt = static_cast<re_alt*>(this->insert_state(expected_alt_point, syntax_element_alt, sizeof(re_alt)));
2663     Записывает в alt->alt.i значение this->m_pdata->m_data.size() - this->getoffset(alt)
2665   Иначе
2665     Если (((std::ptrdiff_t)this->m_pdata->m_data.size() > (static_cast<re_alt*>(b)->alt.i + this->getoffset(b))) && (static_cast<re_alt*>(b)->alt.i > 0) && this->getaddress(static_cast<re_alt*>(b)->alt.i, b)->type == syntax_element_alt)
2669       Операция — --m_position
2670       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2670         Операция — --m_position
2671       Вызывает fail(regex_constants::error_bad_pattern, m_position - m_base, "More than one alternation operator | was encountered inside a conditional expression.")
2672       Возвращает false
2674     Иначе
2677       Записывает в b значение this->getaddress(b->next.i, b)
2678       Если ((b->type == syntax_element_assert_backref) && (static_cast<re_brace*>(b)->index == 9999))
2681         Операция — --m_position
2682         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2682           Операция — --m_position
2683         Вызывает fail(regex_constants::error_bad_pattern, m_position - m_base, "Alternation operators are not allowed inside a DEFINE block.")
2684         Возвращает false
2688   Записывает в b значение this->getaddress(expected_alt_point)
2689   Записывает в b значение this->getaddress(static_cast<re_alt*>(b)->next.i, b)
2690   Если ((b->type != syntax_element_assert_backref) && (b->type != syntax_element_startmark))
2694     Операция — --m_position
2695     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2695       Операция — --m_position
2696     Вызывает fail(regex_constants::error_badrepeat, m_position - m_base, "A repetition operator cannot be applied to a zero-width assertion.")
2697     Возвращает false
2703 Записывает в pb значение static_cast<re_brace*>(this->append_state(syntax_element_endmark, sizeof(re_brace)))
2704 Записывает в pb->index значение markid
2705 Записывает в pb->icase значение this->flags() & regbase::icase
2706 Записывает в this->m_paren_start значение last_paren_start
2710 Записывает в this->m_alt_insert_point значение last_alt_point
2714 Записывает в m_has_case_change значение old_case_change
2718 Если (m_max_mark > m_mark_count)
2720   Записывает в m_mark_count значение m_max_mark
2722 Записывает в m_mark_reset значение mark_reset
2723 Записывает в m_max_mark значение max_mark
2726 Если (markid > 0)
2728   Ветка препроцессора — #ifndef BOOST_NO_STD_DISTANCE
2729     Если (this->flags() & regbase::save_subexpression_location)
2730       Записывает в this->m_pdata->m_subs.at((std::size_t)markid - 1).second значение std::distance(m_base, m_position) - 1
2731     Ветка препроцессора — #else
2732       Если (this->flags() & regbase::save_subexpression_location)
2733         Записывает в this->m_pdata->m_subs.at(markid - 1).second значение (m_position - m_base) - 1
2738   Вызывает this->m_backrefs.set(markid)
2740 Возвращает true
```

<a id="sym-1741111"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::match_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 2744 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::match_verb(const char * verb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 2744–2764

```
2746 Цикл с условием — while(*verb)
2748   Если (static_cast<charT>(*verb) != *m_position)
2750     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2750       Операция — --m_position
2751     Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2752     Возвращает false
2754   Если (++m_position == m_end)
2756     Операция — --m_position
2757     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2757       Операция — --m_position
2758     Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2759     Возвращает false
2761   Операция — ++verb
2763 Возвращает true
```

<a id="sym-1741112"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 2773 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_perl_verb()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 2773–2939

```
2775 Если (++m_position == m_end)
2778   Операция — --m_position
2779   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2779     Операция — --m_position
2780   Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2781   Возвращает false
2783 Выбор ветви — switch(*m_position)
2785   Ветка 'F'
2786     Если (++m_position == m_end)
2789       Операция — --m_position
2790       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2790         Операция — --m_position
2791       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2792       Возвращает false
2794     Если ((this->m_traits.syntax_type(*m_position) == regex_constants::syntax_close_mark) || match_verb("AIL"))
2796       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2799         Операция — --m_position
2800         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2800           Операция — --m_position
2801         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2802         Возвращает false
2804       Операция — ++m_position
2805       Вызывает this->append_state(syntax_element_fail)
2806       Возвращает true
2808     Выходит из ближайшего цикла или switch — break;
2809   Ветка 'A'
2810     Если (++m_position == m_end)
2813       Операция — --m_position
2814       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2814         Операция — --m_position
2815       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2816       Возвращает false
2818     Если (match_verb("CCEPT"))
2820       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2823         Операция — --m_position
2824         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2824           Операция — --m_position
2825         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2826         Возвращает false
2828       Операция — ++m_position
2829       Вызывает this->append_state(syntax_element_accept)
2830       Возвращает true
2832     Выходит из ближайшего цикла или switch — break;
2833   Ветка 'C'
2834     Если (++m_position == m_end)
2837       Операция — --m_position
2838       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2838         Операция — --m_position
2839       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2840       Возвращает false
2842     Если (match_verb("OMMIT"))
2844       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2847         Операция — --m_position
2848         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2848           Операция — --m_position
2849         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2850         Возвращает false
2852       Операция — ++m_position
2853       Записывает в static_cast<re_commit*>(this->append_state(syntax_element_commit, sizeof(re_commit)))->action значение commit_commit
2854       Записывает в this->m_pdata->m_disable_match_any значение true
2855       Возвращает true
2857     Выходит из ближайшего цикла или switch — break;
2858   Ветка 'P'
2859     Если (++m_position == m_end)
2862       Операция — --m_position
2863       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2863         Операция — --m_position
2864       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2865       Возвращает false
2867     Если (match_verb("RUNE"))
2869       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2872         Операция — --m_position
2873         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2873           Операция — --m_position
2874         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2875         Возвращает false
2877       Операция — ++m_position
2878       Записывает в static_cast<re_commit*>(this->append_state(syntax_element_commit, sizeof(re_commit)))->action значение commit_prune
2879       Записывает в this->m_pdata->m_disable_match_any значение true
2880       Возвращает true
2882     Выходит из ближайшего цикла или switch — break;
2883   Ветка 'S'
2884     Если (++m_position == m_end)
2887       Операция — --m_position
2888       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2888         Операция — --m_position
2889       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2890       Возвращает false
2892     Если (match_verb("KIP"))
2894       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2897         Операция — --m_position
2898         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2898           Операция — --m_position
2899         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2900         Возвращает false
2902       Операция — ++m_position
2903       Записывает в static_cast<re_commit*>(this->append_state(syntax_element_commit, sizeof(re_commit)))->action значение commit_skip
2904       Записывает в this->m_pdata->m_disable_match_any значение true
2905       Возвращает true
2907     Выходит из ближайшего цикла или switch — break;
2908   Ветка 'T'
2909     Если (++m_position == m_end)
2912       Операция — --m_position
2913       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2913         Операция — --m_position
2914       Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2915       Возвращает false
2917     Если (match_verb("HEN"))
2919       Если ((m_position == m_end) || (this->m_traits.syntax_type(*m_position) != regex_constants::syntax_close_mark))
2922         Операция — --m_position
2923         Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2923           Операция — --m_position
2924         Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2925         Возвращает false
2927       Операция — ++m_position
2928       Вызывает this->append_state(syntax_element_then)
2929       Записывает в this->m_pdata->m_disable_match_any значение true
2930       Возвращает true
2932     Выходит из ближайшего цикла или switch — break;
2935 Операция — --m_position
2936 Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
2936   Операция — --m_position
2937 Вызывает fail(regex_constants::error_perl_extension, m_position - m_base)
2938 Возвращает false
```

<a id="sym-1741113"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::add_emacs_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 2945 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::add_emacs_code(bool negate)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 2945–3024

```
2950 Если (++m_position == m_end)
2953   Операция — --m_position
2954   Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_escape)
2954     Операция — --m_position
2955   Вызывает fail(regex_constants::error_escape, m_position - m_base)
2956   Возвращает false
2958 Объявляет — basic_char_set<charT, traits> char_set;
2959 Если (negate)
2960   Вызывает char_set.negate()
2962 Объявляет — static const charT s_punct[5] = { 'p', 'u', 'n', 'c', 't', };
2964 Выбор ветви — switch(*m_position)
2966   Ветка 's'
2967   Ветка ' '
2968     Вызывает char_set.add_class(this->m_mask_space)
2969     Выходит из ближайшего цикла или switch — break;
2970   Ветка 'w'
2971     Вызывает char_set.add_class(this->m_word_mask)
2972     Выходит из ближайшего цикла или switch — break;
2973   Ветка '_'
2974     Вызывает char_set.add_single(digraph<charT>(charT('$')))
2975     Вызывает char_set.add_single(digraph<charT>(charT('&')))
2976     Вызывает char_set.add_single(digraph<charT>(charT('*')))
2977     Вызывает char_set.add_single(digraph<charT>(charT('+')))
2978     Вызывает char_set.add_single(digraph<charT>(charT('-')))
2979     Вызывает char_set.add_single(digraph<charT>(charT('_')))
2980     Вызывает char_set.add_single(digraph<charT>(charT('<')))
2981     Вызывает char_set.add_single(digraph<charT>(charT('>')))
2982     Выходит из ближайшего цикла или switch — break;
2983   Ветка '.'
2984     Вызывает char_set.add_class(this->m_traits.lookup_classname(s_punct, s_punct+5))
2985     Выходит из ближайшего цикла или switch — break;
2986   Ветка '('
2987     Вызывает char_set.add_single(digraph<charT>(charT('(')))
2988     Вызывает char_set.add_single(digraph<charT>(charT('[')))
2989     Вызывает char_set.add_single(digraph<charT>(charT('{')))
2990     Выходит из ближайшего цикла или switch — break;
2991   Ветка ')'
2992     Вызывает char_set.add_single(digraph<charT>(charT(')')))
2993     Вызывает char_set.add_single(digraph<charT>(charT(']')))
2994     Вызывает char_set.add_single(digraph<charT>(charT('}')))
2995     Выходит из ближайшего цикла или switch — break;
2996   Ветка '"'
2997     Вызывает char_set.add_single(digraph<charT>(charT('"')))
2998     Вызывает char_set.add_single(digraph<charT>(charT('\'')))
2999     Вызывает char_set.add_single(digraph<charT>(charT('`')))
3000     Выходит из ближайшего цикла или switch — break;
3001   Ветка '\''
3002     Вызывает char_set.add_single(digraph<charT>(charT('\'')))
3003     Вызывает char_set.add_single(digraph<charT>(charT(',')))
3004     Вызывает char_set.add_single(digraph<charT>(charT('#')))
3005     Выходит из ближайшего цикла или switch — break;
3006   Ветка '<'
3007     Вызывает char_set.add_single(digraph<charT>(charT(';')))
3008     Выходит из ближайшего цикла или switch — break;
3009   Ветка '>'
3010     Вызывает char_set.add_single(digraph<charT>(charT('\n')))
3011     Вызывает char_set.add_single(digraph<charT>(charT('\f')))
3012     Выходит из ближайшего цикла или switch — break;
3013   Ветка default
3014     Вызывает fail(regex_constants::error_ctype, m_position - m_base)
3015     Возвращает false
3017 Если (0 == this->append_set(char_set))
3019   Вызывает fail(regex_constants::error_ctype, m_position - m_base)
3020   Возвращает false
3022 Операция — ++m_position
3023 Возвращает true
```

<a id="sym-1741114"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 3027 · function

```
regex_constants::syntax_option_type boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::parse_options()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 3027–3109

```
3030 Объявляет — regex_constants::syntax_option_type f = this->flags();
3031 Объявляет — bool breakout = false;
3032 Тело цикла — do
3034   Выбор ветви — switch(*m_position)
3036     Ветка 's'
3037       Обновляет f операцией |= с regex_constants::mod_s
3038       Обновляет f операцией &= с ~regex_constants::no_mod_s
3039       Выходит из ближайшего цикла или switch — break;
3040     Ветка 'm'
3041       Обновляет f операцией &= с ~regex_constants::no_mod_m
3042       Выходит из ближайшего цикла или switch — break;
3043     Ветка 'i'
3044       Обновляет f операцией |= с regex_constants::icase
3045       Выходит из ближайшего цикла или switch — break;
3046     Ветка 'x'
3047       Обновляет f операцией |= с regex_constants::mod_x
3048       Выходит из ближайшего цикла или switch — break;
3049     Ветка default
3050       Записывает в breakout значение true
3051       Переходит к следующей итерации — continue;
3053   Если (++m_position == m_end)
3056     Операция — --m_position
3057     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
3057       Операция — --m_position
3058     Вызывает fail(regex_constants::error_paren, m_position - m_base)
3059     Возвращает false
3032 Условие продолжения — (!breakout)
3064 Записывает в breakout значение false
3066 Если (*m_position == static_cast<charT>('-'))
3068   Если (++m_position == m_end)
3071     Операция — --m_position
3072     Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
3072       Операция — --m_position
3073     Вызывает fail(regex_constants::error_paren, m_position - m_base)
3074     Возвращает false
3076   Тело цикла — do
3078     Выбор ветви — switch(*m_position)
3080       Ветка 's'
3081         Обновляет f операцией &= с ~regex_constants::mod_s
3082         Обновляет f операцией |= с regex_constants::no_mod_s
3083         Выходит из ближайшего цикла или switch — break;
3084       Ветка 'm'
3085         Обновляет f операцией |= с regex_constants::no_mod_m
3086         Выходит из ближайшего цикла или switch — break;
3087       Ветка 'i'
3088         Обновляет f операцией &= с ~regex_constants::icase
3089         Выходит из ближайшего цикла или switch — break;
3090       Ветка 'x'
3091         Обновляет f операцией &= с ~regex_constants::mod_x
3092         Выходит из ближайшего цикла или switch — break;
3093       Ветка default
3094         Записывает в breakout значение true
3095         Переходит к следующей итерации — continue;
3097     Если (++m_position == m_end)
3100       Операция — --m_position
3101       Цикл с условием — while(this->m_traits.syntax_type(*m_position) != regex_constants::syntax_open_mark)
3101         Операция — --m_position
3102       Вызывает fail(regex_constants::error_paren, m_position - m_base)
3103       Возвращает false
3076   Условие продолжения — (!breakout)
3108 Возвращает f
```

<a id="sym-1741115"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unwind_alts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/basic_regex_parser.hpp, строка 3112 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_parser::unwind_alts(std::ptrdiff_t last_paren_start)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_BASIC_REGEX_PARSER_HPP
```

AST · строки 3112–3154

```
3118 Если ((this->m_alt_insert_point == static_cast<std::ptrdiff_t>(this->m_pdata->m_data.size())) && (!m_alt_jumps.empty()) && (m_alt_jumps.back() > last_paren_start) && !( ((this->flags() & regbase::main_option_type) == regbase::perl_syntax_group) && ((this->flags() & regbase::no_empty_expressions) == 0) ) )
3128   Вызывает fail(regex_constants::error_empty, this->m_position - this->m_base, "Can't terminate a sub-expression with an alternation operator |.")
3129   Возвращает false
3134 Цикл с условием — while((!m_alt_jumps.empty()) && (m_alt_jumps.back() > last_paren_start))
3140   Объявляет — std::ptrdiff_t jump_offset = m_alt_jumps.back();
3141   Вызывает m_alt_jumps.pop_back()
3142   Вызывает this->m_pdata->m_data.align()
3143   Объявляет — re_jump* jmp = static_cast<re_jump*>(this->getaddress(jump_offset));
3144   Если (jmp->type != syntax_element_jump)
3148     Вызывает fail(regex_constants::error_unknown, this->m_position - this->m_base, "Internal logic failed while compiling the expression, probably you added a repeat to something non-repeatable!")
3149     Возвращает false
3151   Записывает в jmp->alt.i значение this->m_pdata->m_data.size() - jump_offset
3153 Возвращает true
```

<a id="sym-1741116"></a>

## boost::c_regex_traits::c_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 80 · function

```
boost::c_regex_traits::c_regex_traits()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1741117"></a>

## boost::c_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 87 · function

```
size_type boost::c_regex_traits::length(const char_type * p)
```

AST · строки 87–90

```
89 Возвращает (std::strlen)(p)
```

<a id="sym-1741118"></a>

## boost::c_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 92 · function

```
char boost::c_regex_traits::translate(char c) const
```

AST · строки 92–95

```
94 Возвращает c
```

<a id="sym-1741119"></a>

## boost::c_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 96 · function

```
char boost::c_regex_traits::translate_nocase(char c) const
```

AST · строки 96–99

```
98 Возвращает static_cast<char>((std::tolower)(static_cast<unsigned char>(c)))
```

<a id="sym-1741120"></a>

## boost::c_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 101 · prototype

```
string_type BOOST_REGEX_CALL boost::c_regex_traits::transform(const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741144)

<a id="sym-1741121"></a>

## boost::c_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 102 · prototype

```
string_type BOOST_REGEX_CALL boost::c_regex_traits::transform_primary(const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741145)

<a id="sym-1741122"></a>

## boost::c_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 104 · prototype

```
char_class_type BOOST_REGEX_CALL boost::c_regex_traits::lookup_classname(const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741146)

<a id="sym-1741123"></a>

## boost::c_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 105 · prototype

```
string_type BOOST_REGEX_CALL boost::c_regex_traits::lookup_collatename(const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741148)

<a id="sym-1741124"></a>

## boost::c_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 107 · prototype

```
bool BOOST_REGEX_CALL boost::c_regex_traits::isctype(char,char_class_type)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741147)

<a id="sym-1741125"></a>

## boost::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 108 · prototype

```
int BOOST_REGEX_CALL boost::c_regex_traits::value(char,int)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741149)

<a id="sym-1741126"></a>

## boost::c_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 110 · function

```
locale_type boost::c_regex_traits::imbue(locale_type l)
```

AST · строки 110–111

```
111 Возвращает l
```

<a id="sym-1741127"></a>

## boost::c_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 112 · function

```
locale_type boost::c_regex_traits::getloc() const
```

Возвращает результат locale_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–113

```
113 Возвращает locale_type()
```

<a id="sym-1741128"></a>

## boost::c_regex_traits::c_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 117 · prototype

```
boost::c_regex_traits::c_regex_traits(const c_regex_traits &)
```

Комментарий исходника

```
this type is not copyable:
```

<a id="sym-1741129"></a>

## boost::c_regex_traits::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 118 · prototype

```
c_regex_traits & boost::c_regex_traits::operator =(const c_regex_traits &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741130"></a>

## boost::c_regex_traits::c_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 125 · function

```
boost::c_regex_traits::c_regex_traits()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1741131"></a>

## boost::c_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 132 · function

```
size_type boost::c_regex_traits::length(const char_type * p)
```

AST · строки 132–135

```
134 Возвращает (std::wcslen)(p)
```

<a id="sym-1741132"></a>

## boost::c_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 137 · function

```
wchar_t boost::c_regex_traits::translate(wchar_t c) const
```

AST · строки 137–140

```
139 Возвращает c
```

<a id="sym-1741133"></a>

## boost::c_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 141 · function

```
wchar_t boost::c_regex_traits::translate_nocase(wchar_t c) const
```

AST · строки 141–144

```
143 Возвращает (std::towlower)(c)
```

<a id="sym-1741134"></a>

## boost::c_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 146 · prototype

```
string_type BOOST_REGEX_CALL boost::c_regex_traits::transform(const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741150)

<a id="sym-1741135"></a>

## boost::c_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 147 · prototype

```
string_type BOOST_REGEX_CALL boost::c_regex_traits::transform_primary(const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741151)

<a id="sym-1741136"></a>

## boost::c_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 149 · prototype

```
char_class_type BOOST_REGEX_CALL boost::c_regex_traits::lookup_classname(const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741152)

<a id="sym-1741137"></a>

## boost::c_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 150 · prototype

```
string_type BOOST_REGEX_CALL boost::c_regex_traits::lookup_collatename(const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741154)

<a id="sym-1741138"></a>

## boost::c_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 152 · prototype

```
bool BOOST_REGEX_CALL boost::c_regex_traits::isctype(wchar_t,char_class_type)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741153)

<a id="sym-1741139"></a>

## boost::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 153 · prototype

```
int BOOST_REGEX_CALL boost::c_regex_traits::value(wchar_t,int)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741155)

<a id="sym-1741140"></a>

## boost::c_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 155 · function

```
locale_type boost::c_regex_traits::imbue(locale_type l)
```

AST · строки 155–156

```
156 Возвращает l
```

<a id="sym-1741141"></a>

## boost::c_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 157 · function

```
locale_type boost::c_regex_traits::getloc() const
```

Возвращает результат locale_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–158

```
158 Возвращает locale_type()
```

<a id="sym-1741142"></a>

## boost::c_regex_traits::c_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 162 · prototype

```
boost::c_regex_traits::c_regex_traits(const c_regex_traits &)
```

Комментарий исходника

```
this type is not copyable:
```

<a id="sym-1741143"></a>

## boost::c_regex_traits::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 163 · prototype

```
c_regex_traits & boost::c_regex_traits::operator =(const c_regex_traits &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741144"></a>

## boost::c_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 168 · function

```
c_regex_traits<char>::string_type BOOST_REGEX_CALL boost::c_regex_traits::transform(const char * p1,const char * p2)
```

Границы Ctags · строки 168–194

```
170 Объявляет — std::string result(10, ' ');
171 Объявляет — std::size_t s = result.size();
172 Объявляет — std::size_t r;
173 Объявляет — std::string src(p1, p2);
174 Цикл с условием — while (s < (r = std::strxfrm(&*result.begin(), src.c_str(), s)))
176   Ветка препроцессора — #if defined(_CPPLIB_VER)
182     Если (r == INT_MAX)
184       Вызывает result.erase()
185       Вызывает result.insert(result.begin(), static_cast<char>(0))
186       Возвращает result
189   Вызывает result.append(r - s + 3, ' ')
190   Записывает в s значение result.size()
192 Вызывает result.erase(r)
193 Возвращает result
```

<a id="sym-1741145"></a>

## boost::c_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 196 · function

```
c_regex_traits<char>::string_type BOOST_REGEX_CALL boost::c_regex_traits::transform_primary(const char * p1,const char * p2)
```

Границы Ctags · строки 196–241

```
198 Объявляет — static char s_delim;
199 Объявляет — static const int s_collate_type = ::boost::BOOST_REGEX_DETAIL_NS::find_sort_syntax(static_cast<c_regex_traits<char>*>(0), &s_delim);
200 Объявляет — std::string result;
205 Выбор ветви — switch (s_collate_type)
207   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_C
208   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_unknown
211     Вызывает result.assign(p1, p2)
212     Цикл — for (std::string::size_type i = 0; i < result.size(); ++i)
213       Записывает в result[i] значение static_cast<char>((std::tolower)(static_cast<unsigned char>(result[i])))
214     Записывает в result значение transform(&*result.begin(), &*result.begin() + result.size())
215     Выходит из ближайшего цикла или switch — break;
217   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_fixed
220     Записывает в result значение transform(p1, p2)
221     Вызывает result.erase(s_delim)
222     Выходит из ближайшего цикла или switch — break;
224   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_delim
226     Записывает в result значение transform(p1, p2)
227     Если ((!result.empty()) && (result[0] == s_delim))
228       Выходит из ближайшего цикла или switch — break;
229     Объявляет — std::size_t i;
230     Цикл — for (i = 0; i < result.size(); ++i)
232       Если (result[i] == s_delim)
233         Выходит из ближайшего цикла или switch — break;
235     Вызывает result.erase(i)
236     Выходит из ближайшего цикла или switch — break;
238 Если (result.empty())
239   Записывает в result значение std::string(1, char(0))
240 Возвращает result
```

<a id="sym-1741146"></a>

## boost::c_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 243 · function

```
c_regex_traits<char>::char_class_type BOOST_REGEX_CALL boost::c_regex_traits::lookup_classname(const char * p1,const char * p2)
```

Границы Ctags · строки 243–282

```
245 Объявляет — using namespace BOOST_REGEX_DETAIL_NS;
246 Объявляет — static const char_class_type masks[] = { 0, char_class_alnum, char_class_alpha, char_class_blank, char_class_cntrl, char_class_digit, char_class_digit, char_class_graph, char_class_horizontal, char_class_lower, char_class_lower, char_class_print, char_class_punct, char_class_space, char_class_space, char_class_upper, char_class_unicode, char_class_upper, char_class_vertical, char_class_alnum | char_class_word, char_class_alnum | char_class_word, char_class_xdigit, };
272 Объявляет — int idx = ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
273 Если (idx < 0)
275   Объявляет — std::string s(p1, p2);
276   Цикл — for (std::string::size_type i = 0; i < s.size(); ++i)
277     Записывает в s[i] значение static_cast<char>((std::tolower)(static_cast<unsigned char>(s[i])))
278   Записывает в idx значение ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(&*s.begin(), &*s.begin() + s.size())
280 Вызывает BOOST_REGEX_ASSERT(std::size_t(idx) + 1u < sizeof(masks) / sizeof(masks[0]))
281 Возвращает masks[idx + 1]
```

<a id="sym-1741147"></a>

## boost::c_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 284 · function

```
bool BOOST_REGEX_CALL boost::c_regex_traits::isctype(char c,char_class_type mask)
```

Границы Ctags · строки 284–301

```
286 Объявляет — using namespace BOOST_REGEX_DETAIL_NS;
287 Возвращает ((mask & char_class_space) && (std::isspace)(static_cast<unsigned char>(c))) || ((mask & char_class_print) && (std::isprint)(static_cast<unsigned char>(c))) || ((mask & char_class_cntrl) && (std::iscntrl)(static_cast<unsigned char>(c))) || ((mask & char_class_upper) && (std::isupper)(static_cast<unsigned char>(c))) || ((mask & char_class_lower) && (std::islower)(static_cast<unsigned char>(c))) || ((mask & char_class_alpha) && (std::isalpha)(static_cast<unsigned char>(c))) || ((mask & char_class_digit) && (std::isdigit)(static_cast<unsigned char>(c))) || ((mask & char_class_punct) && (std::ispunct)(static_cast<unsigned char>(c))) || ((mask & char_class_xdigit) && (std::isxdigit)(static_cast<unsigned char>(c))) || ((mask & char_class_blank) && (std::isspace)(static_cast<unsigned char>(c)) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c)) || ((mask & char_class_word) && (c == '_')) || ((mask & char_class_vertical) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == '\v'))) || ((mask & char_class_horizontal) && (std::isspace)(static_cast<unsigned char>(c)) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) && (c != '\v'))
```

<a id="sym-1741148"></a>

## boost::c_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 303 · function

```
c_regex_traits<char>::string_type BOOST_REGEX_CALL boost::c_regex_traits::lookup_collatename(const char * p1,const char * p2)
```

Границы Ctags · строки 303–310

```
305 Объявляет — std::string s(p1, p2);
306 Записывает в s значение ::boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name(s)
307 Если (s.empty() && (p2 - p1 == 1))
308   Вызывает s.append(1, *p1)
309 Возвращает s
```

<a id="sym-1741149"></a>

## boost::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 312 · function

```
int BOOST_REGEX_CALL boost::c_regex_traits::value(char c,int radix)
```

Границы Ctags · строки 312–320

```
314 Объявляет — char b[2] = { c, '\0', };
315 Объявляет — char* ep;
316 Объявляет — int result = std::strtol(b, &ep, radix);
317 Если (ep == b)
318   Возвращает -1
319 Возвращает result
```

<a id="sym-1741150"></a>

## boost::c_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 324 · function

```
c_regex_traits<wchar_t>::string_type BOOST_REGEX_CALL boost::c_regex_traits::transform(const wchar_t * p1,const wchar_t * p2)
```

Границы Ctags · строки 324–350

```
326 Объявляет — std::size_t r;
327 Объявляет — std::size_t s = 10;
328 Объявляет — std::wstring src(p1, p2);
329 Объявляет — std::wstring result(s, L' ');
330 Цикл с условием — while (s < (r = std::wcsxfrm(&*result.begin(), src.c_str(), s)))
332   Ветка препроцессора — #if defined(_CPPLIB_VER)
338     Если (r == INT_MAX)
340       Вызывает result.erase()
341       Вызывает result.insert(result.begin(), static_cast<wchar_t>(0))
342       Возвращает result
345   Вызывает result.append(r - s + 3, L' ')
346   Записывает в s значение result.size()
348 Вызывает result.erase(r)
349 Возвращает result
```

<a id="sym-1741151"></a>

## boost::c_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 352 · function

```
c_regex_traits<wchar_t>::string_type BOOST_REGEX_CALL boost::c_regex_traits::transform_primary(const wchar_t * p1,const wchar_t * p2)
```

Границы Ctags · строки 352–397

```
354 Объявляет — static wchar_t s_delim;
355 Объявляет — static const int s_collate_type = ::boost::BOOST_REGEX_DETAIL_NS::find_sort_syntax(static_cast<const c_regex_traits<wchar_t>*>(0), &s_delim);
356 Объявляет — std::wstring result;
361 Выбор ветви — switch (s_collate_type)
363   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_C
364   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_unknown
367     Вызывает result.assign(p1, p2)
368     Цикл — for (std::wstring::size_type i = 0; i < result.size(); ++i)
369       Записывает в result[i] значение (std::towlower)(result[i])
370     Записывает в result значение c_regex_traits<wchar_t>::transform(&*result.begin(), &*result.begin() + result.size())
371     Выходит из ближайшего цикла или switch — break;
373   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_fixed
376     Записывает в result значение c_regex_traits<wchar_t>::transform(&*result.begin(), &*result.begin() + result.size())
377     Вызывает result.erase(s_delim)
378     Выходит из ближайшего цикла или switch — break;
380   Ветка ::boost::BOOST_REGEX_DETAIL_NS::sort_delim
382     Записывает в result значение c_regex_traits<wchar_t>::transform(&*result.begin(), &*result.begin() + result.size())
383     Если ((!result.empty()) && (result[0] == s_delim))
384       Выходит из ближайшего цикла или switch — break;
385     Объявляет — std::size_t i;
386     Цикл — for (i = 0; i < result.size(); ++i)
388       Если (result[i] == s_delim)
389         Выходит из ближайшего цикла или switch — break;
391     Вызывает result.erase(i)
392     Выходит из ближайшего цикла или switch — break;
394 Если (result.empty())
395   Записывает в result значение std::wstring(1, char(0))
396 Возвращает result
```

<a id="sym-1741152"></a>

## boost::c_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 399 · function

```
c_regex_traits<wchar_t>::char_class_type BOOST_REGEX_CALL boost::c_regex_traits::lookup_classname(const wchar_t * p1,const wchar_t * p2)
```

Границы Ctags · строки 399–438

```
401 Объявляет — using namespace BOOST_REGEX_DETAIL_NS;
402 Объявляет — static const char_class_type masks[] = { 0, char_class_alnum, char_class_alpha, char_class_blank, char_class_cntrl, char_class_digit, char_class_digit, char_class_graph, char_class_horizontal, char_class_lower, char_class_lower, char_class_print, char_class_punct, char_class_space, char_class_space, char_class_upper, char_class_unicode, char_class_upper, char_class_vertical, char_class_alnum | char_class_word, char_class_alnum | char_class_word, char_class_xdigit, };
428 Объявляет — int idx = ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
429 Если (idx < 0)
431   Объявляет — std::wstring s(p1, p2);
432   Цикл — for (std::wstring::size_type i = 0; i < s.size(); ++i)
433     Записывает в s[i] значение (std::towlower)(s[i])
434   Записывает в idx значение ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(&*s.begin(), &*s.begin() + s.size())
436 Вызывает BOOST_REGEX_ASSERT(idx + 1 < static_cast<int>(sizeof(masks) / sizeof(masks[0])))
437 Возвращает masks[idx + 1]
```

<a id="sym-1741153"></a>

## boost::c_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 440 · function

```
bool BOOST_REGEX_CALL boost::c_regex_traits::isctype(wchar_t c,char_class_type mask)
```

Границы Ctags · строки 440–458

```
442 Объявляет — using namespace BOOST_REGEX_DETAIL_NS;
443 Возвращает ((mask & char_class_space) && (std::iswspace)(c)) || ((mask & char_class_print) && (std::iswprint)(c)) || ((mask & char_class_cntrl) && (std::iswcntrl)(c)) || ((mask & char_class_upper) && (std::iswupper)(c)) || ((mask & char_class_lower) && (std::iswlower)(c)) || ((mask & char_class_alpha) && (std::iswalpha)(c)) || ((mask & char_class_digit) && (std::iswdigit)(c)) || ((mask & char_class_punct) && (std::iswpunct)(c)) || ((mask & char_class_xdigit) && (std::iswxdigit)(c)) || ((mask & char_class_blank) && (std::iswspace)(c) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c)) || ((mask & char_class_word) && (c == '_')) || ((mask & char_class_unicode) && (c & ~static_cast<wchar_t>(0xff))) || ((mask & char_class_vertical) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == L'\v'))) || ((mask & char_class_horizontal) && (std::iswspace)(c) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) && (c != L'\v'))
```

<a id="sym-1741154"></a>

## boost::c_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 460 · function

```
c_regex_traits<wchar_t>::string_type BOOST_REGEX_CALL boost::c_regex_traits::lookup_collatename(const wchar_t * p1,const wchar_t * p2)
```

Границы Ctags · строки 460–476

```
462 Ветка препроцессора — #ifdef BOOST_MSVC
463   Операция — #pragma warning(push)
464   Операция — #pragma warning(disable: 4244)
466 Объявляет — std::string name(p1, p2);
467 Ветка препроцессора — #ifdef BOOST_MSVC
468   Операция — #pragma warning(pop)
470 Записывает в name значение ::boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name(name)
471 Если (!name.empty())
472   Возвращает string_type(name.begin(), name.end())
473 Если (p2 - p1 == 1)
474   Возвращает string_type(1, *p1)
475 Возвращает string_type()
```

<a id="sym-1741155"></a>

## boost::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/c_regex_traits.hpp, строка 478 · function

```
int BOOST_REGEX_CALL boost::c_regex_traits::value(wchar_t c,int radix)
```

Границы Ctags · строки 478–491

```
480 Ветка препроцессора — #ifdef BOOST_BORLANDC
482   Если ((std::iswxdigit)(c) == 0)
483     Возвращает -1
485 Объявляет — wchar_t b[2] = { c, '\0', };
486 Объявляет — wchar_t* ep;
487 Объявляет — int result = std::wcstol(b, &ep, radix);
488 Если (ep == b)
489   Возвращает -1
490 Возвращает result
```

<a id="sym-1741156"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::parser_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 89 · function

```
boost::BOOST_REGEX_DETAIL_NS::parser_buf::parser_buf()
```

AST · строки 89–89

```
89 Инициализирует — : base_type()
89 Вызывает setbuf(0, 0)
```

<a id="sym-1741157"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::getnext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 90 · function

```
const charT * boost::BOOST_REGEX_DETAIL_NS::parser_buf::getnext()
```

Возвращает результат this->gptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает this->gptr()
```

<a id="sym-1741158"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::setbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 92 · prototype

```
std::basic_streambuf<charT,traits> * boost::BOOST_REGEX_DETAIL_NS::parser_buf::setbuf(char_type * s,streamsize n)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741163) · [вариант 2](symbols-1743.md#sym-1742556)

Употребления имени в той же области · [строка 89](symbols-1742.md#sym-1741156) · [строка 70](symbols-1743.md#sym-1742549)

<a id="sym-1741159"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 93 · prototype

```
parser_buf<charT,traits>::pos_type boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekpos(pos_type sp,::std::ios_base::openmode which)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741165) · [вариант 2](symbols-1743.md#sym-1742558)

<a id="sym-1741160"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 94 · prototype

```
parser_buf<charT,traits>::pos_type boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekoff(off_type off,::std::ios_base::seekdir way,::std::ios_base::openmode which)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741164) · [вариант 2](symbols-1743.md#sym-1742557)

<a id="sym-1741161"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 96 · prototype

```
parser_buf & boost::BOOST_REGEX_DETAIL_NS::parser_buf::operator =(const parser_buf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741162"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::parser_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 97 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::parser_buf::parser_buf(const parser_buf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741163"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::setbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 102 · function

```
std::basic_streambuf<charT,traits> * boost::BOOST_REGEX_DETAIL_NS::parser_buf::setbuf(char_type * s,streamsize n)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST · строки 102–106

```
104 Вызывает this->setg(s, s, s + n)
105 Возвращает this
```

<a id="sym-1741164"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 110 · function

```
parser_buf<charT,traits>::pos_type boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekoff(off_type off,::std::ios_base::seekdir way,::std::ios_base::openmode which)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST · строки 110–152

```
112 Операция — typedef typename boost::int_t<sizeof(way) * CHAR_BIT>::least cast_type;
114 Если (which & ::std::ios_base::out)
115   Возвращает pos_type(off_type(-1))
116 Объявляет — std::ptrdiff_t size = this->egptr() - this->eback();
117 Объявляет — std::ptrdiff_t pos = this->gptr() - this->eback();
118 Объявляет — charT* g = this->eback();
119 Выбор ветви — switch(static_cast<cast_type>(way))
121   Ветка ::std::ios_base::beg
122     Если ((off < 0) || (off > size))
123       Возвращает pos_type(off_type(-1))
124     Иначе
125       Вызывает this->setg(g, g + off, g + size)
126     Выходит из ближайшего цикла или switch — break;
127   Ветка ::std::ios_base::end
128     Если ((off < 0) || (off > size))
129       Возвращает pos_type(off_type(-1))
130     Иначе
131       Вызывает this->setg(g, g + size - off, g + size)
132     Выходит из ближайшего цикла или switch — break;
133   Ветка ::std::ios_base::cur
135     Объявляет — std::ptrdiff_t newpos = static_cast<std::ptrdiff_t>(pos + off);
136     Если ((newpos < 0) || (newpos > size))
137       Возвращает pos_type(off_type(-1))
138     Иначе
139       Вызывает this->setg(g, g + newpos, g + size)
140     Выходит из ближайшего цикла или switch — break;
142   Ветка default
142     Операция — ;
144 Ветка препроцессора — #ifdef BOOST_MSVC
145   Операция — #pragma warning(push)
146   Операция — #pragma warning(disable:4244)
148 Возвращает static_cast<pos_type>(this->gptr() - this->eback())
149 Ветка препроцессора — #ifdef BOOST_MSVC
150   Операция — #pragma warning(pop)
```

<a id="sym-1741165"></a>

## boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 156 · function

```
parser_buf<charT,traits>::pos_type boost::BOOST_REGEX_DETAIL_NS::parser_buf::seekpos(pos_type sp,::std::ios_base::openmode which)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST · строки 156–167

```
158 Если (which & ::std::ios_base::out)
159   Возвращает pos_type(off_type(-1))
160 Объявляет — off_type size = static_cast<off_type>(this->egptr() - this->eback());
161 Объявляет — charT* g = this->eback();
162 Если (off_type(sp) <= size)
164   Вызывает this->setg(g, g + off_type(sp), g + size)
166 Возвращает pos_type(off_type(-1))
```

<a id="sym-1741166"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::cpp_regex_traits_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 176 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::cpp_regex_traits_base(const std::locale & l)
```

AST · строки 176–177

```
177 Операция — (void)imbue(l)
```

<a id="sym-1741167"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 178 · prototype

```
std::locale boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::imbue(const std::locale & l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741170) · [вариант 2](symbols-1743.md#sym-1742563)

<a id="sym-1741168"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 187 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::operator <(const cpp_regex_traits_base & b) const
```

AST · строки 187–202

```
189 Если (m_pctype == b.m_pctype)
191   Ветка препроцессора — #ifndef BOOST_NO_STD_MESSAGES
192     Если (m_pmessages == b.m_pmessages)
194       Возвращает m_pcollate < b.m_pcollate
196     Возвращает m_pmessages < b.m_pmessages
197     Ветка препроцессора — #else
198       Возвращает m_pcollate < b.m_pcollate
201 Возвращает m_pctype < b.m_pctype
```

<a id="sym-1741169"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 203 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::operator ==(const cpp_regex_traits_base & b) const
```

AST с фрагментами · строки 203–210

```
205 Возвращает (m_pctype == b.m_pctype) #ifndef BOOST_NO_STD_MESSAGES && (m_pmessages == b.m_pmessages) #endif && (m_pcollate == b.m_pcollate)
```

<a id="sym-1741170"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 214 · function

```
std::locale boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_base::imbue(const std::locale & l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST · строки 214–224

```
216 Объявляет — std::locale result(m_locale);
217 Записывает в m_locale значение l
218 Записывает в m_pctype значение &BOOST_USE_FACET(std::ctype<charT>, l)
219 Ветка препроцессора — #ifndef BOOST_NO_STD_MESSAGES
220   Записывает в m_pmessages значение BOOST_HAS_FACET(std::messages<charT>, l) ? &BOOST_USE_FACET(std::messages<charT>, l) : 0
222 Записывает в m_pcollate значение &BOOST_USE_FACET(std::collate<charT>, l)
223 Возвращает result
```

<a id="sym-1741171"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 237 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer(const std::locale & l)
```

AST · строки 237–241

```
238 Инициализирует — : cpp_regex_traits_base<charT>(l)
240 Вызывает init()
```

<a id="sym-1741172"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 242 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer(const cpp_regex_traits_base<charT> & b)
```

AST · строки 242–246

```
243 Инициализирует — : cpp_regex_traits_base<charT>(b)
245 Вызывает init()
```

<a id="sym-1741173"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 247 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741177) · [вариант 2](symbols-1742.md#sym-1741234) · [вариант 3](symbols-1743.md#sym-1742570) · [вариант 4](symbols-1743.md#sym-1742620)

Употребления имени в той же области · [строка 240](symbols-1742.md#sym-1741171) · [строка 245](symbols-1742.md#sym-1741172) · [строка 365](symbols-1742.md#sym-1741179) · [строка 370](symbols-1742.md#sym-1741180)

<a id="sym-1741174"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 249 · function

```
regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::syntax_type(charT c) const
```

AST · строки 249–253

```
251 Объявляет — map_iterator_type i = m_char_map.find(c);
252 Возвращает ((i == m_char_map.end()) ? 0 : i->second)
```

<a id="sym-1741175"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 254 · function

```
regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::escape_syntax_type(charT c) const
```

AST · строки 254–264

```
256 Объявляет — map_iterator_type i = m_char_map.find(c);
257 Если (i == m_char_map.end())
259   Если (this->m_pctype->is(std::ctype_base::lower, c))
259     Возвращает regex_constants::escape_type_class
260   Если (this->m_pctype->is(std::ctype_base::upper, c))
260     Возвращает regex_constants::escape_type_not_class
261   Возвращает 0
263 Возвращает i->second
```

<a id="sym-1741176"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::get_default_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 267 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::get_default_message(regex_constants::syntax_type)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741178) · [вариант 2](symbols-1743.md#sym-1742571)

<a id="sym-1741177"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 273 · function

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST с фрагментами · строки 273–338

```
277 Ветка препроцессора — #ifndef BOOST_NO_STD_MESSAGES
278   Ветка препроцессора — #ifndef __IBMCPP__
279     Объявляет — typename std::messages<charT>::catalog cat = static_cast<std::messages<char>::catalog>(-1);
280     Ветка препроцессора — #else
281       Объявляет — typename std::messages<charT>::catalog cat = reinterpret_cast<std::messages<char>::catalog>(-1);
283   Объявляет — std::string cat_name(cpp_regex_traits<charT>::get_catalog_name());
284   Если ((!cat_name.empty()) && (this->m_pmessages != 0))
286     Записывает в cat значение this->m_pmessages->open( cat_name, this->m_locale)
289     Если ((int)cat < 0)
291       Объявляет — std::string m("Unable to open message catalog: ");
292       Объявляет — std::runtime_error err(m + cat_name);
293       Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
299   Если ((int)cat >= 0)
301     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
302       Защищённый блок — try
303         Операция — #endif
304         Цикл — for(regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
306           Объявляет — string_type mss = this->m_pmessages->get(cat, 0, i, get_default_message(i));
307           Цикл — for(typename string_type::size_type j = 0; j < mss.size(); ++j)
309             Записывает в m_char_map[mss[j]] значение i
312         Вызывает this->m_pmessages->close(cat)
313         Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
315         Обработчик исключения — catch(...)
317           Если (this->m_pmessages)
318             Вызывает this->m_pmessages->close(cat)
319           Выбрасывает исключение — throw;
323   Иначе
325     Операция — #endif
326     Цикл — for(regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
328       Объявляет — const char* ptr = get_default_syntax(i);
329       Цикл с условием — while(ptr && *ptr)
331         Записывает в m_char_map[this->m_pctype->widen(*ptr)] значение i
332         Операция — ++ptr
335     Ветка препроцессора — #ifndef BOOST_NO_STD_MESSAGES
```

<a id="sym-1741178"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::get_default_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 342 · function

```
cpp_regex_traits_char_layer<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::get_default_message(regex_constants::syntax_type i)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST · строки 342–352

```
344 Объявляет — const char* ptr = get_default_syntax(i);
345 Объявляет — string_type result;
346 Цикл с условием — while(ptr && *ptr)
348   Вызывает result.append(1, this->m_pctype->widen(*ptr))
349   Операция — ++ptr
351 Возвращает result
```

<a id="sym-1741179"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 362 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer(const std::locale & l)
```

AST · строки 362–366

```
363 Инициализирует — : cpp_regex_traits_base<char>(l)
365 Вызывает init()
```

<a id="sym-1741180"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 367 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::cpp_regex_traits_char_layer(const cpp_regex_traits_base<char> & l)
```

AST · строки 367–371

```
368 Инициализирует — : cpp_regex_traits_base<char>(l)
370 Вызывает init()
```

<a id="sym-1741181"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 373 · function

```
regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::syntax_type(char c) const
```

AST · строки 373–376

```
375 Возвращает m_char_map[static_cast<unsigned char>(c)]
```

<a id="sym-1741182"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 377 · function

```
regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::escape_syntax_type(char c) const
```

AST · строки 377–380

```
379 Возвращает m_char_map[static_cast<unsigned char>(c)]
```

<a id="sym-1741183"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 384 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741177) · [вариант 2](symbols-1742.md#sym-1741234) · [вариант 3](symbols-1743.md#sym-1742570) · [вариант 4](symbols-1743.md#sym-1742620)

Употребления имени в той же области · [строка 240](symbols-1742.md#sym-1741171) · [строка 245](symbols-1742.md#sym-1741172) · [строка 365](symbols-1742.md#sym-1741179) · [строка 370](symbols-1742.md#sym-1741180)

<a id="sym-1741184"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 422 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_blank=1u<<24)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1741185"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 423 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_word=1u<<25)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1741186"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 424 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_unicode=1u<<26)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1741187"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 425 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_horizontal=1u<<27)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1741188"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 426 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::BOOST_STATIC_CONSTANT(char_class_type,mask_vertical=1u<<28)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1741189"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::cpp_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 432 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::cpp_regex_traits_implementation(const std::locale & l)
```

AST · строки 432–436

```
433 Инициализирует — : cpp_regex_traits_char_layer<charT>(l)
435 Вызывает init()
```

<a id="sym-1741190"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::cpp_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 437 · function

```
boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::cpp_regex_traits_implementation(const cpp_regex_traits_base<charT> & l)
```

AST · строки 437–441

```
438 Инициализирует — : cpp_regex_traits_char_layer<charT>(l)
440 Вызывает init()
```

<a id="sym-1741191"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 442 · function

```
std::string boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::error_string(regex_constants::error_type n) const
```

AST · строки 442–450

```
444 Если (!m_error_strings.empty())
446   Объявляет — std::map<int, std::string>::const_iterator p = m_error_strings.find(n);
447   Возвращает (p == m_error_strings.end()) ? std::string(get_default_error_string(n)) : p->second
449 Возвращает get_default_error_string(n)
```

<a id="sym-1741192"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 451 · function

```
char_class_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname(const charT * p1,const charT * p2) const
```

AST · строки 451–461

```
453 Объявляет — char_class_type result = lookup_classname_imp(p1, p2);
454 Если (result == 0)
456   Объявляет — string_type temp(p1, p2);
457   Вызывает this->m_pctype->tolower(&*temp.begin(), &*temp.begin() + temp.size())
458   Записывает в result значение lookup_classname_imp(&*temp.begin(), &*temp.begin() + temp.size())
460 Возвращает result
```

<a id="sym-1741193"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 462 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_collatename(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741201) · [вариант 2](symbols-1743.md#sym-1742588)

<a id="sym-1741194"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 463 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform_primary(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741199) · [вариант 2](symbols-1743.md#sym-1742586)

<a id="sym-1741195"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 464 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741200) · [вариант 2](symbols-1743.md#sym-1742587)

<a id="sym-1741196"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 474 · prototype

```
char_class_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname_imp(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741203) · [вариант 2](symbols-1743.md#sym-1742590)

Комментарий исходника

```

helpers:
```

<a id="sym-1741197"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 475 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741202) · [вариант 2](symbols-1743.md#sym-1742589)

Употребления имени в той же области · [строка 435](symbols-1742.md#sym-1741189) · [строка 440](symbols-1742.md#sym-1741190) · [строка 375](symbols-1743.md#sym-1742577) · [строка 380](symbols-1743.md#sym-1742578)

<a id="sym-1741198"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 478 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::isctype(charT c,char_class_type m) const
```

[Разбор связанной реализации](symbols-1742.md#sym-1741204)

<a id="sym-1741199"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 501 · function

```
cpp_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform_primary(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST с фрагментами · строки 501–577

```
511 Вызывает BOOST_REGEX_ASSERT(*p2 == 0)
512 Объявляет — string_type result;
513 Ветка препроцессора — #if defined(_CPPLIB_VER)
519   Если (*p1 == 0)
521     Возвращает string_type(1, charT(0))
529 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
530   Защищённый блок — try
531     Операция — #endif
536     Выбор ветви — switch(m_collate_type)
538       Ветка sort_C
539       Ветка sort_unknown
542         Вызывает result.assign(p1, p2)
543         Вызывает this->m_pctype->tolower(&*result.begin(), &*result.begin() + result.size())
544         Записывает в result значение this->m_pcollate->transform(&*result.begin(), &*result.begin() + result.size())
545         Выходит из ближайшего цикла или switch — break;
547       Ветка sort_fixed
550         Вызывает result.assign(this->m_pcollate->transform(p1, p2))
551         Вызывает result.erase(this->m_collate_delim)
552         Выходит из ближайшего цикла или switch — break;
554       Ветка sort_delim
556         Вызывает result.assign(this->m_pcollate->transform(p1, p2))
557         Объявляет — std::size_t i;
558         Цикл — for(i = 0; i < result.size(); ++i)
560           Если (result[i] == m_collate_delim)
561             Выходит из ближайшего цикла или switch — break;
563         Вызывает result.erase(i)
564         Выходит из ближайшего цикла или switch — break;
566     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
567     Обработчик исключения — catch(...)
569 Цикл с условием — while((!result.empty()) && (charT(0) == *result.rbegin()))
570   Вызывает result.erase(result.size() - 1)
571 Если (result.empty())
574   Записывает в result значение string_type(1, charT(0))
576 Возвращает result
```

<a id="sym-1741200"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 581 · function

```
cpp_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::transform(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST с фрагментами · строки 581–657

```
591 Вызывает BOOST_REGEX_ASSERT(*p2 == 0)
597 Объявляет — string_type result, result2;
598 Ветка препроцессора — #if defined(_CPPLIB_VER)
604   Если (*p1 == 0)
606     Возвращает result
609 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
610   Защищённый блок — try
611     Операция — #endif
612     Записывает в result значение this->m_pcollate->transform(p1, p2)
619     Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, < 0x580)
620       Вызывает result.erase(result.find(charT(0)))
621       Ветка препроцессора — #else
624         Цикл с условием — while((!result.empty()) && (charT(0) == *result.rbegin()))
625           Вызывает result.erase(result.size() - 1)
636     Операция — typedef typename make_unsigned<charT>::type uchar_type;
637     Вызывает result2.reserve(result.size() * 2 + 2)
638     Цикл — for(unsigned i = 0; i < result.size(); ++i)
640       Если (static_cast<uchar_type>(result[i]) == (std::numeric_limits<uchar_type>::max)())
642         Вызывает result2.append(1, charT((std::numeric_limits<uchar_type>::max)())).append(1, charT('b'))
644       Иначе
646         Вызывает result2.append(1, static_cast<charT>(1 + static_cast<uchar_type>(result[i]))).append(1, charT('b') - 1)
649     Вызывает BOOST_REGEX_ASSERT(std::find(result2.begin(), result2.end(), charT(0)) == result2.end())
650     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
652     Обработчик исключения — catch(...)
656 Возвращает result2
```

<a id="sym-1741201"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 662 · function

```
cpp_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_collatename(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST с фрагментами · строки 662–700

```
664 Операция — typedef typename std::map<string_type, string_type>::const_iterator iter_type;
665 Если (!m_custom_collate_names.empty())
667   Объявляет — iter_type pos = m_custom_collate_names.find(string_type(p1, p2));
668   Если (pos != m_custom_collate_names.end())
669     Возвращает pos->second
671 Ветка препроцессора — #if !defined(BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS)\
673   Объявляет — std::string name(p1, p2);
674   Ветка препроцессора — #else
675     Объявляет — std::string name;
676     Объявляет — const charT* p0 = p1;
677     Цикл с условием — while(p0 != p2)
678       Вызывает name.append(1, char(*p0++))
680 Записывает в name значение lookup_default_collate_name(name)
681 Ветка препроцессора — #if !defined(BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS)\
683   Если (!name.empty())
684     Возвращает string_type(name.begin(), name.end())
685   Ветка препроцессора — #else
686     Если (!name.empty())
688       Объявляет — string_type result;
689       Операция — typedef std::string::const_iterator iter;
690       Объявляет — iter b = name.begin();
691       Объявляет — iter e = name.end();
692       Цикл с условием — while(b != e)
693         Вызывает result.append(1, charT(*b++))
694       Возвращает result
697 Если (p2 - p1 == 1)
698   Возвращает string_type(1, *p1)
699 Возвращает string_type()
```

<a id="sym-1741202"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 703 · function

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::init()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST · строки 703–808

```
705 Ветка препроцессора — #ifndef BOOST_NO_STD_MESSAGES
706   Ветка препроцессора — #ifndef __IBMCPP__
707     Объявляет — typename std::messages<charT>::catalog cat = static_cast<std::messages<char>::catalog>(-1);
708     Ветка препроцессора — #else
709       Объявляет — typename std::messages<charT>::catalog cat = reinterpret_cast<std::messages<char>::catalog>(-1);
711   Объявляет — std::string cat_name(cpp_regex_traits<charT>::get_catalog_name());
712   Если ((!cat_name.empty()) && (this->m_pmessages != 0))
714     Записывает в cat значение this->m_pmessages->open( cat_name, this->m_locale)
717     Если ((int)cat < 0)
719       Объявляет — std::string m("Unable to open message catalog: ");
720       Объявляет — std::runtime_error err(m + cat_name);
721       Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
727   Если ((int)cat >= 0)
732     Цикл — for(boost::regex_constants::error_type i = static_cast<boost::regex_constants::error_type>(0); i <= boost::regex_constants::error_unknown; i = static_cast<boost::regex_constants::error_type>(i + 1))
736       Объявляет — const char* p = get_default_error_string(i);
737       Объявляет — string_type default_message;
738       Цикл с условием — while(*p)
740         Вызывает default_message.append(1, this->m_pctype->widen(*p))
741         Операция — ++p
743       Объявляет — string_type s = this->m_pmessages->get(cat, 0, i+200, default_message);
744       Объявляет — std::string result;
745       Цикл — for(std::string::size_type j = 0; j < s.size(); ++j)
747         Вызывает result.append(1, this->m_pctype->narrow(s[j], 0))
749       Записывает в m_error_strings[i] значение result
754     Ветка препроцессора — #ifndef BOOST_REGEX_BUGGY_CTYPE_FACET
755       Объявляет — static const char_class_type masks[16] = { static_cast<unsigned_native_mask_type>(std::ctype<charT>::alnum), static_cast<unsigned_native_mask_type>(std::ctype<charT>::alpha), static_cast<unsigned_native_mask_type>(std::ctype<charT>::cntrl), static_cast<unsigned_native_mask_type>(std::ctype<charT>::digit), static_cast<unsigned_native_mask_type>(std::ctype<charT>::graph), cpp_regex_traits_implementation<charT>::mask_horizontal, static_cast<unsigned_native_mask_type>(std::ctype<charT>::lower), static_cast<unsigned_native_mask_type>(std::ctype<charT>::print), static_cast<unsigned_native_mask_type>(std::ctype<charT>::punct), static_cast<unsigned_native_mask_type>(std::ctype<charT>::space), static_cast<unsigned_native_mask_type>(std::ctype<charT>::upper), cpp_regex_traits_implementation<charT>::mask_vertical, static_cast<unsigned_native_mask_type>(std::ctype<charT>::xdigit), cpp_regex_traits_implementation<charT>::mask_blank, cpp_regex_traits_implementation<charT>::mask_word, cpp_regex_traits_implementation<charT>::mask_unicode, };
774       Ветка препроцессора — #else
775         Объявляет — static const char_class_type masks[16] = { ::boost::BOOST_REGEX_DETAIL_NS::char_class_alnum, ::boost::BOOST_REGEX_DETAIL_NS::char_class_alpha, ::boost::BOOST_REGEX_DETAIL_NS::char_class_cntrl, ::boost::BOOST_REGEX_DETAIL_NS::char_class_digit, ::boost::BOOST_REGEX_DETAIL_NS::char_class_graph, ::boost::BOOST_REGEX_DETAIL_NS::char_class_horizontal_space, ::boost::BOOST_REGEX_DETAIL_NS::char_class_lower, ::boost::BOOST_REGEX_DETAIL_NS::char_class_print, ::boost::BOOST_REGEX_DETAIL_NS::char_class_punct, ::boost::BOOST_REGEX_DETAIL_NS::char_class_space, ::boost::BOOST_REGEX_DETAIL_NS::char_class_upper, ::boost::BOOST_REGEX_DETAIL_NS::char_class_vertical_space, ::boost::BOOST_REGEX_DETAIL_NS::char_class_xdigit, ::boost::BOOST_REGEX_DETAIL_NS::char_class_blank, ::boost::BOOST_REGEX_DETAIL_NS::char_class_word, ::boost::BOOST_REGEX_DETAIL_NS::char_class_unicode, };
795     Объявляет — static const string_type null_string;
796     Цикл — for(unsigned int j = 0; j <= 13; ++j)
798       Объявляет — string_type s(this->m_pmessages->get(cat, 0, j+300, null_string));
799       Если (!s.empty())
800         Записывает в this->m_custom_class_names[s] значение masks[j]
807 Записывает в m_collate_type значение BOOST_REGEX_DETAIL_NS::find_sort_syntax(this, &m_collate_delim)
```

<a id="sym-1741203"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 812 · function

```
cpp_regex_traits_implementation<charT>::char_class_type boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::lookup_classname_imp(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST · строки 812–877

```
814 Ветка препроцессора — #ifndef BOOST_REGEX_BUGGY_CTYPE_FACET
815   Объявляет — static const char_class_type masks[22] = { 0, static_cast<unsigned_native_mask_type>(std::ctype<char>::alnum), static_cast<unsigned_native_mask_type>(std::ctype<char>::alpha), cpp_regex_traits_implementation<charT>::mask_blank, static_cast<unsigned_native_mask_type>(std::ctype<char>::cntrl), static_cast<unsigned_native_mask_type>(std::ctype<char>::digit), static_cast<unsigned_native_mask_type>(std::ctype<char>::digit), static_cast<unsigned_native_mask_type>(std::ctype<char>::graph), cpp_regex_traits_implementation<charT>::mask_horizontal, static_cast<unsigned_native_mask_type>(std::ctype<char>::lower), static_cast<unsigned_native_mask_type>(std::ctype<char>::lower), static_cast<unsigned_native_mask_type>(std::ctype<char>::print), static_cast<unsigned_native_mask_type>(std::ctype<char>::punct), static_cast<unsigned_native_mask_type>(std::ctype<char>::space), static_cast<unsigned_native_mask_type>(std::ctype<char>::space), static_cast<unsigned_native_mask_type>(std::ctype<char>::upper), cpp_regex_traits_implementation<charT>::mask_unicode, static_cast<unsigned_native_mask_type>(std::ctype<char>::upper), cpp_regex_traits_implementation<charT>::mask_vertical, static_cast<unsigned_native_mask_type>(std::ctype<char>::alnum) | cpp_regex_traits_implementation<charT>::mask_word, static_cast<unsigned_native_mask_type>(std::ctype<char>::alnum) | cpp_regex_traits_implementation<charT>::mask_word, static_cast<unsigned_native_mask_type>(std::ctype<char>::xdigit), };
840   Ветка препроцессора — #else
841     Объявляет — static const char_class_type masks[22] = { 0, ::boost::BOOST_REGEX_DETAIL_NS::char_class_alnum, ::boost::BOOST_REGEX_DETAIL_NS::char_class_alpha, ::boost::BOOST_REGEX_DETAIL_NS::char_class_blank, ::boost::BOOST_REGEX_DETAIL_NS::char_class_cntrl, ::boost::BOOST_REGEX_DETAIL_NS::char_class_digit, ::boost::BOOST_REGEX_DETAIL_NS::char_class_digit, ::boost::BOOST_REGEX_DETAIL_NS::char_class_graph, ::boost::BOOST_REGEX_DETAIL_NS::char_class_horizontal_space, ::boost::BOOST_REGEX_DETAIL_NS::char_class_lower, ::boost::BOOST_REGEX_DETAIL_NS::char_class_lower, ::boost::BOOST_REGEX_DETAIL_NS::char_class_print, ::boost::BOOST_REGEX_DETAIL_NS::char_class_punct, ::boost::BOOST_REGEX_DETAIL_NS::char_class_space, ::boost::BOOST_REGEX_DETAIL_NS::char_class_space, ::boost::BOOST_REGEX_DETAIL_NS::char_class_upper, ::boost::BOOST_REGEX_DETAIL_NS::char_class_unicode, ::boost::BOOST_REGEX_DETAIL_NS::char_class_upper, ::boost::BOOST_REGEX_DETAIL_NS::char_class_vertical_space, ::boost::BOOST_REGEX_DETAIL_NS::char_class_alnum | ::boost::BOOST_REGEX_DETAIL_NS::char_class_word, ::boost::BOOST_REGEX_DETAIL_NS::char_class_alnum | ::boost::BOOST_REGEX_DETAIL_NS::char_class_word, ::boost::BOOST_REGEX_DETAIL_NS::char_class_xdigit, };
867 Если (!m_custom_class_names.empty())
869   Операция — typedef typename std::map<std::basic_string<charT>, char_class_type>::const_iterator map_iter;
870   Объявляет — map_iter pos = m_custom_class_names.find(string_type(p1, p2));
871   Если (pos != m_custom_class_names.end())
872     Возвращает pos->second
874 Объявляет — std::size_t state_id = 1 + BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
875 Вызывает BOOST_REGEX_ASSERT(state_id < sizeof(masks) / sizeof(masks[0]))
876 Возвращает masks[state_id]
```

<a id="sym-1741204"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 881 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation::isctype(const charT c,char_class_type mask) const
```

AST · строки 881–898

```
883 Возвращает ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_space) && (this->m_pctype->is(std::ctype<charT>::space, c))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_print) && (this->m_pctype->is(std::ctype<charT>::print, c))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_cntrl) && (this->m_pctype->is(std::ctype<charT>::cntrl, c))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_upper) && (this->m_pctype->is(std::ctype<charT>::upper, c))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_lower) && (this->m_pctype->is(std::ctype<charT>::lower, c))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_alpha) && (this->m_pctype->is(std::ctype<charT>::alpha, c))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_digit) && (this->m_pctype->is(std::ctype<charT>::digit, c))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_punct) && (this->m_pctype->is(std::ctype<charT>::punct, c))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_xdigit) && (this->m_pctype->is(std::ctype<charT>::xdigit, c))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_blank) && (this->m_pctype->is(std::ctype<charT>::space, c)) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c)) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_word) && (c == '_')) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_unicode) && ::boost::BOOST_REGEX_DETAIL_NS::is_extended(c)) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_vertical_space) && (is_separator(c) || (c == '\v'))) || ((mask & ::boost::BOOST_REGEX_DETAIL_NS::char_class_horizontal_space) && this->m_pctype->is(std::ctype<charT>::space, c) && !(is_separator(c) || (c == '\v')))
```

<a id="sym-1741205"></a>

## boost::BOOST_REGEX_DETAIL_NS::create_cpp_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 903 · function

```
boost::shared_ptr<const cpp_regex_traits_implementation<charT>> boost::BOOST_REGEX_DETAIL_NS::create_cpp_regex_traits(const std::locale & l)
```

AST · строки 903–907

```
905 Объявляет — cpp_regex_traits_base<charT> key(l);
906 Возвращает ::boost::object_cache<cpp_regex_traits_base<charT>, cpp_regex_traits_implementation<charT> >::get(key, 5)
```

<a id="sym-1741206"></a>

## boost::cpp_regex_traits::cpp_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 925 · function

```
boost::cpp_regex_traits::cpp_regex_traits()
```

AST · строки 925–927

```
926 Инициализирует — : m_pimpl(BOOST_REGEX_DETAIL_NS::create_cpp_regex_traits<charT>(std::locale()))
927 Пустое тело функции.
```

<a id="sym-1741207"></a>

## boost::cpp_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 928 · function

```
size_type boost::cpp_regex_traits::length(const char_type * p)
```

AST · строки 928–931

```
930 Возвращает std::char_traits<charT>::length(p)
```

<a id="sym-1741208"></a>

## boost::cpp_regex_traits::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 932 · function

```
regex_constants::syntax_type boost::cpp_regex_traits::syntax_type(charT c) const
```

Возвращает результат m_pimpl->syntax_type с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–935

```
934 Возвращает m_pimpl->syntax_type(c)
```

<a id="sym-1741209"></a>

## boost::cpp_regex_traits::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 936 · function

```
regex_constants::escape_syntax_type boost::cpp_regex_traits::escape_syntax_type(charT c) const
```

Возвращает результат m_pimpl->escape_syntax_type с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 936–939

```
938 Возвращает m_pimpl->escape_syntax_type(c)
```

<a id="sym-1741210"></a>

## boost::cpp_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 940 · function

```
charT boost::cpp_regex_traits::translate(charT c) const
```

AST · строки 940–943

```
942 Возвращает c
```

<a id="sym-1741211"></a>

## boost::cpp_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 944 · function

```
charT boost::cpp_regex_traits::translate_nocase(charT c) const
```

Возвращает результат m_pimpl->m_pctype->tolower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–947

```
946 Возвращает m_pimpl->m_pctype->tolower(c)
```

<a id="sym-1741212"></a>

## boost::cpp_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 948 · function

```
charT boost::cpp_regex_traits::translate(charT c,bool icase) const
```

AST · строки 948–951

```
950 Возвращает icase ? m_pimpl->m_pctype->tolower(c) : c
```

<a id="sym-1741213"></a>

## boost::cpp_regex_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 952 · function

```
charT boost::cpp_regex_traits::tolower(charT c) const
```

Возвращает результат m_pimpl->m_pctype->tolower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–955

```
954 Возвращает m_pimpl->m_pctype->tolower(c)
```

<a id="sym-1741214"></a>

## boost::cpp_regex_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 956 · function

```
charT boost::cpp_regex_traits::toupper(charT c) const
```

Возвращает результат m_pimpl->m_pctype->toupper с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–959

```
958 Возвращает m_pimpl->m_pctype->toupper(c)
```

<a id="sym-1741215"></a>

## boost::cpp_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 960 · function

```
string_type boost::cpp_regex_traits::transform(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->transform с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 960–963

```
962 Возвращает m_pimpl->transform(p1, p2)
```

<a id="sym-1741216"></a>

## boost::cpp_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 964 · function

```
string_type boost::cpp_regex_traits::transform_primary(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->transform_primary с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 964–967

```
966 Возвращает m_pimpl->transform_primary(p1, p2)
```

<a id="sym-1741217"></a>

## boost::cpp_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 968 · function

```
char_class_type boost::cpp_regex_traits::lookup_classname(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->lookup_classname с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает m_pimpl->lookup_classname(p1, p2)
```

<a id="sym-1741218"></a>

## boost::cpp_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 972 · function

```
string_type boost::cpp_regex_traits::lookup_collatename(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->lookup_collatename с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–975

```
974 Возвращает m_pimpl->lookup_collatename(p1, p2)
```

<a id="sym-1741219"></a>

## boost::cpp_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 976 · function

```
bool boost::cpp_regex_traits::isctype(charT c,char_class_type f) const
```

AST с фрагментами · строки 976–1029

```
978 Ветка препроцессора — #ifndef BOOST_REGEX_BUGGY_CTYPE_FACET
979   Операция — typedef typename std::ctype<charT>::mask ctype_mask;
981   Объявляет — static const ctype_mask mask_base = static_cast<ctype_mask>( std::ctype<charT>::alnum | std::ctype<charT>::alpha | std::ctype<charT>::cntrl | std::ctype<charT>::digit | std::ctype<charT>::graph | std::ctype<charT>::lower | std::ctype<charT>::print | std::ctype<charT>::punct | std::ctype<charT>::space | std::ctype<charT>::upper | std::ctype<charT>::xdigit);
995   Если ((f & mask_base) && (m_pimpl->m_pctype->is( static_cast<ctype_mask>(f & mask_base), c)))
998     Возвращает true
999   Иначе
999     Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_unicode) && BOOST_REGEX_DETAIL_NS::is_extended(c))
1000       Возвращает true
1001     Иначе
1001       Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_word) && (c == '_'))
1002         Возвращает true
1003       Иначе
1003         Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_blank) && m_pimpl->m_pctype->is(std::ctype<charT>::space, c) && !BOOST_REGEX_DETAIL_NS::is_separator(c))
1006           Возвращает true
1007         Иначе
1007           Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_vertical) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == '\v')))
1009             Возвращает true
1010           Иначе
1010             Если ((f & BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_horizontal) && this->isctype(c, std::ctype<charT>::space) && !this->isctype(c, BOOST_REGEX_DETAIL_NS::cpp_regex_traits_implementation<charT>::mask_vertical))
1012               Возвращает true
1013   Ветка препроцессора — #ifdef __CYGWIN__
1017     Объявляет — else if((f & std::ctype<charT>::xdigit) == std::ctype<charT>::xdigit)
1019     Если ((c >= 'a') && (c <= 'f'))
1020       Возвращает true
1021     Если ((c >= 'A') && (c <= 'F'))
1022       Возвращает true
1025   Возвращает false
1026   Ветка препроцессора — #else
1027     Возвращает m_pimpl->isctype(c, f)
```

<a id="sym-1741220"></a>

## boost::cpp_regex_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1030 · prototype

```
boost::intmax_t boost::cpp_regex_traits::toi(const charT * & p1,const charT * p2,int radix) const
```

[Разбор связанной реализации](symbols-1742.md#sym-1741229)

<a id="sym-1741221"></a>

## boost::cpp_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1031 · function

```
int boost::cpp_regex_traits::value(charT c,int radix) const
```

AST · строки 1031–1035

```
1033 Объявляет — const charT* pc = &c;
1034 Возвращает (int)toi(pc, pc + 1, radix)
```

<a id="sym-1741222"></a>

## boost::cpp_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1036 · function

```
locale_type boost::cpp_regex_traits::imbue(locale_type l)
```

AST · строки 1036–1041

```
1038 Объявляет — std::locale result(getloc());
1039 Записывает в m_pimpl значение BOOST_REGEX_DETAIL_NS::create_cpp_regex_traits<charT>(l)
1040 Возвращает result
```

<a id="sym-1741223"></a>

## boost::cpp_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1042 · function

```
locale_type boost::cpp_regex_traits::getloc() const
```

AST · строки 1042–1045

```
1044 Возвращает m_pimpl->m_locale
```

<a id="sym-1741224"></a>

## boost::cpp_regex_traits::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1046 · function

```
std::string boost::cpp_regex_traits::error_string(regex_constants::error_type n) const
```

Возвращает результат m_pimpl->error_string с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1049

```
1048 Возвращает m_pimpl->error_string(n)
```

<a id="sym-1741225"></a>

## boost::cpp_regex_traits::catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1055 · prototype

```
std::string boost::cpp_regex_traits::catalog_name(const std::string & name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741230) · [вариант 2](symbols-1743.md#sym-1742616)

Комментарий исходника

```

extension:
set the name of the message catalog in use (defaults to "boost_regex").
```

<a id="sym-1741226"></a>

## boost::cpp_regex_traits::get_catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1056 · prototype

```
std::string boost::cpp_regex_traits::get_catalog_name()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741232) · [вариант 2](symbols-1743.md#sym-1742618)

<a id="sym-1741227"></a>

## boost::cpp_regex_traits::get_catalog_name_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1063 · prototype

```
std::string & boost::cpp_regex_traits::get_catalog_name_inst()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741231) · [вариант 2](symbols-1743.md#sym-1742617)

Комментарий исходника

```

catalog name handler:
```

<a id="sym-1741228"></a>

## boost::cpp_regex_traits::get_mutex_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1066 · prototype

```
static_mutex & boost::cpp_regex_traits::get_mutex_inst()
```

[Разбор связанной реализации](symbols-1742.md#sym-1741233)

<a id="sym-1741229"></a>

## boost::cpp_regex_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1072 · function

```
boost::intmax_t boost::cpp_regex_traits::toi(const charT * & first,const charT * last,int radix) const
```

AST · строки 1072–1093

```
1074 Объявляет — BOOST_REGEX_DETAIL_NS::parser_buf<charT> sbuf;
1075 Объявляет — std::basic_istream<charT> is(&sbuf);
1078 Записывает в last значение std::find(first, last, BOOST_USE_FACET(std::numpunct<charT>, is.getloc()).thousands_sep())
1080 Вызывает sbuf.pubsetbuf(const_cast<charT*>(static_cast<const charT*>(first)), static_cast<std::streamsize>(last-first))
1081 Вызывает is.clear()
1082 Если (std::abs(radix) == 16)
1082   Операция — is >> std::hex
1083 Иначе
1083   Если (std::abs(radix) == 8)
1083     Операция — is >> std::oct
1084   Иначе
1084     Операция — is >> std::dec
1085 Объявляет — boost::intmax_t val;
1086 Если (is >> val)
1088   Записывает в first значение first + ((last - first) - sbuf.in_avail())
1089   Возвращает val
1091 Иначе
1092   Возвращает -1
```

<a id="sym-1741230"></a>

## boost::cpp_regex_traits::catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1096 · function

```
std::string boost::cpp_regex_traits::catalog_name(const std::string & name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST · строки 1096–1104

```
1098 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
1099   Объявляет — static_mutex::scoped_lock lk(get_mutex_inst());
1101 Объявляет — std::string result(get_catalog_name_inst());
1102 Записывает в get_catalog_name_inst() значение name
1103 Возвращает result
```

<a id="sym-1741231"></a>

## boost::cpp_regex_traits::get_catalog_name_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1107 · function

```
std::string & boost::cpp_regex_traits::get_catalog_name_inst()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

Границы Ctags · строки 1107–1111

```
1109 Объявляет — static std::string s_name;
1110 Возвращает s_name
```

<a id="sym-1741232"></a>

## boost::cpp_regex_traits::get_catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1114 · function

```
std::string boost::cpp_regex_traits::get_catalog_name()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST · строки 1114–1121

```
1116 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
1117   Объявляет — static_mutex::scoped_lock lk(get_mutex_inst());
1119 Объявляет — std::string result(get_catalog_name_inst());
1120 Возвращает result
```

<a id="sym-1741233"></a>

## boost::cpp_regex_traits::get_mutex_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1125 · function

```
static_mutex & boost::cpp_regex_traits::get_mutex_inst()
```

Границы Ctags · строки 1125–1129

```
1127 Объявляет — static static_mutex s_mutex = BOOST_STATIC_MUTEX_INIT;
1128 Возвращает s_mutex
```

<a id="sym-1741234"></a>

## boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cpp_regex_traits.hpp, строка 1134 · function

```
void boost::BOOST_REGEX_DETAIL_NS::cpp_regex_traits_char_layer::init()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CPP_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_NO_STD_LOCALE
```

AST с фрагментами · строки 1134–1213

```
1138 Вызывает std::memset(m_char_map, 0, sizeof(m_char_map))
1139 Ветка препроцессора — #ifndef BOOST_NO_STD_MESSAGES
1140   Ветка препроцессора — #ifndef __IBMCPP__
1141     Объявляет — std::messages<char>::catalog cat = static_cast<std::messages<char>::catalog>(-1);
1142     Ветка препроцессора — #else
1143       Объявляет — std::messages<char>::catalog cat = reinterpret_cast<std::messages<char>::catalog>(-1);
1145   Объявляет — std::string cat_name(cpp_regex_traits<char>::get_catalog_name());
1146   Если ((!cat_name.empty()) && (m_pmessages != 0))
1148     Записывает в cat значение this->m_pmessages->open( cat_name, this->m_locale)
1151     Если ((int)cat < 0)
1153       Объявляет — std::string m("Unable to open message catalog: ");
1154       Объявляет — std::runtime_error err(m + cat_name);
1155       Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
1161   Если ((int)cat >= 0)
1163     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
1164       Защищённый блок — try
1165         Операция — #endif
1166         Цикл — for (regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
1168           Объявляет — string_type mss = this->m_pmessages->get(cat, 0, i, get_default_syntax(i));
1169           Цикл — for (string_type::size_type j = 0; j < mss.size(); ++j)
1171             Записывает в m_char_map[static_cast<unsigned char>(mss[j])] значение i
1174         Вызывает this->m_pmessages->close(cat)
1175         Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
1177         Обработчик исключения — catch (...)
1179           Вызывает this->m_pmessages->close(cat)
1180           Выбрасывает исключение — throw;
1184   Иначе
1186     Операция — #endif
1187     Цикл — for (regex_constants::syntax_type j = 1; j < regex_constants::syntax_max; ++j)
1189       Объявляет — const char* ptr = get_default_syntax(j);
1190       Цикл с условием — while (ptr && *ptr)
1192         Записывает в m_char_map[static_cast<unsigned char>(*ptr)] значение j
1193         Операция — ++ptr
1196     Ветка препроцессора — #ifndef BOOST_NO_STD_MESSAGES
1202 Объявляет — unsigned char i = 'A';
1203 Тело цикла — do
1205   Если (m_char_map[i] == 0)
1207     Если (this->m_pctype->is(std::ctype_base::lower, i))
1208       Записывает в m_char_map[i] значение regex_constants::escape_type_class
1209     Иначе
1209       Если (this->m_pctype->is(std::ctype_base::upper, i))
1210         Записывает в m_char_map[i] значение regex_constants::escape_type_not_class
1203 Условие продолжения — (0xFF != i++)
```

<a id="sym-1741235"></a>

## boost::regcompA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cregex.hpp, строка 161 · prototype

```
BOOST_REGEX_DECL int BOOST_REGEX_CCALL boost::regcompA(regex_tA *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741236"></a>

## boost::regerrorA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cregex.hpp, строка 162 · prototype

```
BOOST_REGEX_DECL regsize_t BOOST_REGEX_CCALL boost::regerrorA(int,const regex_tA *,char *,regsize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741237"></a>

## boost::regexecA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cregex.hpp, строка 163 · prototype

```
BOOST_REGEX_DECL int BOOST_REGEX_CCALL boost::regexecA(const regex_tA *,const char *,regsize_t,regmatch_t *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741238"></a>

## boost::regfreeA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cregex.hpp, строка 164 · prototype

```
BOOST_REGEX_DECL void BOOST_REGEX_CCALL boost::regfreeA(regex_tA *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741239"></a>

## boost::regcompW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cregex.hpp, строка 167 · prototype

```
BOOST_REGEX_DECL int BOOST_REGEX_CCALL boost::regcompW(regex_tW *,const wchar_t *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741240"></a>

## boost::regerrorW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cregex.hpp, строка 168 · prototype

```
BOOST_REGEX_DECL regsize_t BOOST_REGEX_CCALL boost::regerrorW(int,const regex_tW *,wchar_t *,regsize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741241"></a>

## boost::regexecW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cregex.hpp, строка 169 · prototype

```
BOOST_REGEX_DECL int BOOST_REGEX_CCALL boost::regexecW(const regex_tW *,const wchar_t *,regsize_t,regmatch_t *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741242"></a>

## boost::regfreeW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/cregex.hpp, строка 170 · prototype

```
BOOST_REGEX_DECL void BOOST_REGEX_CCALL boost::regfreeW(regex_tW *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741243"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::icu_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 52 · function

```
boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::icu_regex_traits_implementation(const U_NAMESPACE_QUALIFIER Locale & l)
```

AST с фрагментами · строки 52–65

```
53 Инициализирует — : m_locale(l)
55 Объявляет — UErrorCode success = U_ZERO_ERROR;
56 Вызывает m_collator.reset(U_NAMESPACE_QUALIFIER Collator::createInstance(l, success))
57 Если (U_SUCCESS(success) == 0)
58   Вызывает init_error()
59 Вызывает m_collator->setStrength(U_NAMESPACE_QUALIFIER Collator::IDENTICAL)
60 Записывает в success значение U_ZERO_ERROR
61 Вызывает m_primary_collator.reset(U_NAMESPACE_QUALIFIER Collator::createInstance(l, success))
62 Если (U_SUCCESS(success) == 0)
63   Вызывает init_error()
64 Вызывает m_primary_collator->setStrength(U_NAMESPACE_QUALIFIER Collator::PRIMARY)
```

<a id="sym-1741244"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 66 · function

```
U_NAMESPACE_QUALIFIER Locale boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::getloc() const
```

AST · строки 66–69

```
68 Возвращает m_locale
```

<a id="sym-1741245"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::do_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 70 · function

```
string_type boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::do_transform(const char_type * p1,const char_type * p2,const U_NAMESPACE_QUALIFIER Collator * pcoll) const
```

AST · строки 70–120

```
73 Операция — typedef u32_to_u16_iterator<const char_type*, ::UChar> itt;
74 Объявляет — itt i(p1), j(p2);
75 Ветка препроцессора — #ifndef BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS
76   Объявляет — std::vector< ::UChar> t(i, j);
77   Ветка препроцессора — #else
78     Объявляет — std::vector< ::UChar> t;
79     Цикл с условием — while (i != j)
80       Вызывает t.push_back(*i++)
82 Объявляет — ::uint8_t result[100];
83 Объявляет — ::int32_t len;
84 Если (!t.empty())
85   Записывает в len значение pcoll->getSortKey(&*t.begin(), static_cast< ::int32_t>(t.size()), result, sizeof(result))
86 Иначе
87   Записывает в len значение pcoll->getSortKey(static_cast<UChar const*>(0), static_cast< ::int32_t>(0), result, sizeof(result))
88 Если (std::size_t(len) > sizeof(result))
90   Объявляет — scoped_array< ::uint8_t> presult(new ::uint8_t[len + 1]);
91   Если (!t.empty())
92     Записывает в len значение pcoll->getSortKey(&*t.begin(), static_cast< ::int32_t>(t.size()), presult.get(), len + 1)
93   Иначе
94     Записывает в len значение pcoll->getSortKey(static_cast<UChar const*>(0), static_cast< ::int32_t>(0), presult.get(), len + 1)
95   Если ((0 == presult[len - 1]) && (len > 1))
96     Операция — --len
97   Ветка препроцессора — #ifndef BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS
98     Возвращает string_type(presult.get(), presult.get() + len)
99     Ветка препроцессора — #else
100       Объявляет — string_type sresult;
101       Объявляет — ::uint8_t const* ia = presult.get();
102       Объявляет — ::uint8_t const* ib = presult.get() + len;
103       Цикл с условием — while (ia != ib)
104         Вызывает sresult.push_back(*ia++)
105       Возвращает sresult
108 Если ((0 == result[len - 1]) && (len > 1))
109   Операция — --len
110 Ветка препроцессора — #ifndef BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS
111   Возвращает string_type(result, result + len)
112   Ветка препроцессора — #else
113     Объявляет — string_type sresult;
114     Объявляет — ::uint8_t const* ia = result;
115     Объявляет — ::uint8_t const* ib = result + len;
116     Цикл с условием — while (ia != ib)
117       Вызывает sresult.push_back(*ia++)
118     Возвращает sresult
```

<a id="sym-1741246"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 121 · function

```
string_type boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::transform(const char_type * p1,const char_type * p2) const
```

AST · строки 121–124

```
123 Возвращает do_transform(p1, p2, m_collator.get())
```

<a id="sym-1741247"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 125 · function

```
string_type boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::transform_primary(const char_type * p1,const char_type * p2) const
```

AST · строки 125–128

```
127 Возвращает do_transform(p1, p2, m_primary_collator.get())
```

<a id="sym-1741248"></a>

## boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::init_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 130 · function

```
void boost::BOOST_REGEX_DETAIL_NS::icu_regex_traits_implementation::init_error()
```

AST · строки 130–134

```
132 Объявляет — std::runtime_error e("Could not initialize ICU resources");
133 Вызывает boost::throw_exception(e)
```

<a id="sym-1741249"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_icu_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 140 · function

```
boost::shared_ptr<icu_regex_traits_implementation> boost::BOOST_REGEX_DETAIL_NS::get_icu_regex_traits_implementation(const U_NAMESPACE_QUALIFIER Locale & loc)
```

AST · строки 140–143

```
142 Возвращает boost::shared_ptr<icu_regex_traits_implementation>(new icu_regex_traits_implementation(loc))
```

<a id="sym-1741250"></a>

## boost::icu_regex_traits::icu_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 162 · function

```
boost::icu_regex_traits::icu_regex_traits()
```

AST · строки 162–165

```
163 Инициализирует — : m_pimpl(BOOST_REGEX_DETAIL_NS::get_icu_regex_traits_implementation(U_NAMESPACE_QUALIFIER Locale()))
164 Пустое тело функции.
```

<a id="sym-1741251"></a>

## boost::icu_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 166 · function

```
size_type boost::icu_regex_traits::length(const char_type * p)
```

AST · строки 166–175

```
168 Объявляет — size_type result = 0;
169 Цикл с условием — while (*p)
171   Операция — ++p
172   Операция — ++result
174 Возвращает result
```

<a id="sym-1741252"></a>

## boost::icu_regex_traits::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 176 · function

```
::boost::regex_constants::syntax_type boost::icu_regex_traits::syntax_type(char_type c) const
```

AST · строки 176–179

```
178 Возвращает ((c < 0x7f) && (c > 0)) ? BOOST_REGEX_DETAIL_NS::get_default_syntax_type(static_cast<char>(c)) : regex_constants::syntax_char
```

<a id="sym-1741253"></a>

## boost::icu_regex_traits::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 180 · function

```
::boost::regex_constants::escape_syntax_type boost::icu_regex_traits::escape_syntax_type(char_type c) const
```

AST · строки 180–183

```
182 Возвращает ((c < 0x7f) && (c > 0)) ? BOOST_REGEX_DETAIL_NS::get_default_escape_syntax_type(static_cast<char>(c)) : regex_constants::syntax_char
```

<a id="sym-1741254"></a>

## boost::icu_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 184 · function

```
char_type boost::icu_regex_traits::translate(char_type c) const
```

AST · строки 184–187

```
186 Возвращает c
```

<a id="sym-1741255"></a>

## boost::icu_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 188 · function

```
char_type boost::icu_regex_traits::translate_nocase(char_type c) const
```

AST · строки 188–191

```
190 Возвращает ::u_foldCase(c, U_FOLD_CASE_DEFAULT)
```

<a id="sym-1741256"></a>

## boost::icu_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 192 · function

```
char_type boost::icu_regex_traits::translate(char_type c,bool icase) const
```

AST · строки 192–195

```
194 Возвращает icase ? translate_nocase(c) : translate(c)
```

<a id="sym-1741257"></a>

## boost::icu_regex_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 196 · function

```
char_type boost::icu_regex_traits::tolower(char_type c) const
```

AST · строки 196–199

```
198 Возвращает ::u_tolower(c)
```

<a id="sym-1741258"></a>

## boost::icu_regex_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 200 · function

```
char_type boost::icu_regex_traits::toupper(char_type c) const
```

AST · строки 200–203

```
202 Возвращает ::u_toupper(c)
```

<a id="sym-1741259"></a>

## boost::icu_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 204 · function

```
string_type boost::icu_regex_traits::transform(const char_type * p1,const char_type * p2) const
```

Возвращает результат m_pimpl->transform с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает m_pimpl->transform(p1, p2)
```

<a id="sym-1741260"></a>

## boost::icu_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 208 · function

```
string_type boost::icu_regex_traits::transform_primary(const char_type * p1,const char_type * p2) const
```

Возвращает результат m_pimpl->transform_primary с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает m_pimpl->transform_primary(p1, p2)
```

<a id="sym-1741261"></a>

## boost::icu_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 212 · function

```
char_class_type boost::icu_regex_traits::lookup_classname(const char_type * p1,const char_type * p2) const
```

AST · строки 212–283

```
214 Объявляет — static const char_class_type mask_blank = char_class_type(1) << offset_blank;
215 Объявляет — static const char_class_type mask_space = char_class_type(1) << offset_space;
216 Объявляет — static const char_class_type mask_xdigit = char_class_type(1) << offset_xdigit;
217 Объявляет — static const char_class_type mask_underscore = char_class_type(1) << offset_underscore;
218 Объявляет — static const char_class_type mask_unicode = char_class_type(1) << offset_unicode;
219 Объявляет — static const char_class_type mask_any = char_class_type(1) << offset_any;
220 Объявляет — static const char_class_type mask_ascii = char_class_type(1) << offset_ascii;
221 Объявляет — static const char_class_type mask_horizontal = char_class_type(1) << offset_horizontal;
222 Объявляет — static const char_class_type mask_vertical = char_class_type(1) << offset_vertical;
224 Объявляет — static const char_class_type masks[] = { 0, U_GC_L_MASK | U_GC_ND_MASK, U_GC_L_MASK, mask_blank, U_GC_CC_MASK | U_GC_CF_MASK | U_GC_ZL_MASK | U_GC_ZP_MASK, U_GC_ND_MASK, U_GC_ND_MASK, (0x3FFFFFFFu) & ~(U_GC_CC_MASK | U_GC_CF_MASK | U_GC_CS_MASK | U_GC_CN_MASK | U_GC_Z_MASK), mask_horizontal, U_GC_LL_MASK, U_GC_LL_MASK, ~(U_GC_C_MASK), U_GC_P_MASK, char_class_type(U_GC_Z_MASK) | mask_space, char_class_type(U_GC_Z_MASK) | mask_space, U_GC_LU_MASK, mask_unicode, U_GC_LU_MASK, mask_vertical, char_class_type(U_GC_L_MASK | U_GC_ND_MASK | U_GC_MN_MASK) | mask_underscore, char_class_type(U_GC_L_MASK | U_GC_ND_MASK | U_GC_MN_MASK) | mask_underscore, char_class_type(U_GC_ND_MASK) | mask_xdigit, };
250 Объявляет — int idx = ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
251 Если (idx >= 0)
252   Возвращает masks[idx + 1]
253 Объявляет — char_class_type result = lookup_icu_mask(p1, p2);
254 Если (result != 0)
255   Возвращает result
257 Если (idx < 0)
259   Объявляет — string_type s(p1, p2);
260   Объявляет — string_type::size_type i = 0;
261   Цикл с условием — while (i < s.size())
263     Записывает в s[i] значение static_cast<char>((::u_tolower)(s[i]))
264     Если (::u_isspace(s[i]) || (s[i] == '-') || (s[i] == '_'))
265       Вызывает s.erase(s.begin() + i, s.begin() + i + 1)
266     Иначе
268       Записывает в s[i] значение static_cast<char>((::u_tolower)(s[i]))
269       Операция — ++i
272   Если (!s.empty())
273     Записывает в idx значение ::boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(&*s.begin(), &*s.begin() + s.size())
274   Если (idx >= 0)
275     Возвращает masks[idx + 1]
276   Если (!s.empty())
277     Записывает в result значение lookup_icu_mask(&*s.begin(), &*s.begin() + s.size())
278   Если (result != 0)
279     Возвращает result
281 Вызывает BOOST_ASSERT(std::size_t(idx + 1) < sizeof(masks) / sizeof(masks[0]))
282 Возвращает masks[idx + 1]
```

<a id="sym-1741262"></a>

## boost::icu_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 284 · function

```
string_type boost::icu_regex_traits::lookup_collatename(const char_type * p1,const char_type * p2) const
```

AST с фрагментами · строки 284–333

```
286 Объявляет — string_type result;
287 Ветка препроцессора — #ifdef BOOST_NO_CXX98_BINDERS
288   Если (std::find_if(p1, p2, std::bind(std::greater< ::UChar32>(), std::placeholders::_1, 0x7f)) == p2)
290     Если (std::find_if(p1, p2, std::bind2nd(std::greater< ::UChar32>(), 0x7f)) == p2)
290       Операция — 
293 Ветка препроцессора — #ifndef BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS
294   Объявляет — std::string s(p1, p2);
295   Ветка препроцессора — #else
296     Объявляет — std::string s;
297     Объявляет — const char_type* p3 = p1;
298     Цикл с условием — while (p3 != p2)
299       Вызывает s.append(1, *p3++)
302 Объявляет — UErrorCode err = U_ZERO_ERROR;
303 Объявляет — UChar32 c = ::u_charFromName(U_UNICODE_CHAR_NAME, s.c_str(), &err);
304 Если (U_SUCCESS(err))
306   Вызывает result.push_back(c)
307   Возвращает result
310 Записывает в err значение U_ZERO_ERROR
311 Записывает в c значение ::u_charFromName(U_EXTENDED_CHAR_NAME, s.c_str(), &err)
312 Если (U_SUCCESS(err))
314   Вызывает result.push_back(c)
315   Возвращает result
318 Записывает в s значение ::boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name(s)
319 Ветка препроцессора — #ifndef BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS
320   Вызывает result.assign(s.begin(), s.end())
321   Ветка препроцессора — #else
322     Вызывает result.clear()
323     Объявляет — std::string::const_iterator si, sj;
324     Записывает в si значение s.begin()
325     Записывает в sj значение s.end()
326     Цикл с условием — while (si != sj)
327       Вызывает result.push_back(*si++)
330 Если (result.empty() && (p2 - p1 == 1))
331   Вызывает result.push_back(*p1)
332 Возвращает result
```

<a id="sym-1741263"></a>

## boost::icu_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 334 · function

```
bool boost::icu_regex_traits::isctype(char_type c,char_class_type f) const
```

AST · строки 334–370

```
336 Объявляет — static const char_class_type mask_blank = char_class_type(1) << offset_blank;
337 Объявляет — static const char_class_type mask_space = char_class_type(1) << offset_space;
338 Объявляет — static const char_class_type mask_xdigit = char_class_type(1) << offset_xdigit;
339 Объявляет — static const char_class_type mask_underscore = char_class_type(1) << offset_underscore;
340 Объявляет — static const char_class_type mask_unicode = char_class_type(1) << offset_unicode;
341 Объявляет — static const char_class_type mask_any = char_class_type(1) << offset_any;
342 Объявляет — static const char_class_type mask_ascii = char_class_type(1) << offset_ascii;
343 Объявляет — static const char_class_type mask_horizontal = char_class_type(1) << offset_horizontal;
344 Объявляет — static const char_class_type mask_vertical = char_class_type(1) << offset_vertical;
347 Объявляет — char_class_type m = char_class_type(static_cast<char_class_type>(1) << u_charType(c));
348 Если ((m & f) != 0)
349   Возвращает true
351 Если (((f & mask_blank) != 0) && u_isblank(c))
352   Возвращает true
353 Если (((f & mask_space) != 0) && u_isspace(c))
354   Возвращает true
355 Если (((f & mask_xdigit) != 0) && (u_digit(c, 16) >= 0))
356   Возвращает true
357 Если (((f & mask_unicode) != 0) && (c >= 0x100))
358   Возвращает true
359 Если (((f & mask_underscore) != 0) && (c == '_'))
360   Возвращает true
361 Если (((f & mask_any) != 0) && (c <= 0x10FFFF))
362   Возвращает true
363 Если (((f & mask_ascii) != 0) && (c <= 0x7F))
364   Возвращает true
365 Если (((f & mask_vertical) != 0) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == static_cast<char_type>('\v')) || (m == U_GC_ZL_MASK) || (m == U_GC_ZP_MASK)))
366   Возвращает true
367 Если (((f & mask_horizontal) != 0) && !::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) && u_isspace(c) && (c != static_cast<char_type>('\v')))
368   Возвращает true
369 Возвращает false
```

<a id="sym-1741264"></a>

## boost::icu_regex_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 371 · function

```
boost::intmax_t boost::icu_regex_traits::toi(const char_type * & p1,const char_type * p2,int radix) const
```

Возвращает результат BOOST_REGEX_DETAIL_NS::global_toi с аргументами p1, p2, radix, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает BOOST_REGEX_DETAIL_NS::global_toi(p1, p2, radix, *this)
```

<a id="sym-1741265"></a>

## boost::icu_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 375 · function

```
int boost::icu_regex_traits::value(char_type c,int radix) const
```

AST · строки 375–378

```
377 Возвращает u_digit(c, static_cast< ::int8_t>(radix))
```

<a id="sym-1741266"></a>

## boost::icu_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 379 · function

```
locale_type boost::icu_regex_traits::imbue(locale_type l)
```

AST · строки 379–384

```
381 Объявляет — locale_type result(m_pimpl->getloc());
382 Записывает в m_pimpl значение BOOST_REGEX_DETAIL_NS::get_icu_regex_traits_implementation(l)
383 Возвращает result
```

<a id="sym-1741267"></a>

## boost::icu_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 385 · function

```
locale_type boost::icu_regex_traits::getloc() const
```

Возвращает результат locale_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает locale_type()
```

<a id="sym-1741268"></a>

## boost::icu_regex_traits::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 389 · function

```
std::string boost::icu_regex_traits::error_string(::boost::regex_constants::error_type n) const
```

Возвращает результат BOOST_REGEX_DETAIL_NS::get_default_error_string с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает BOOST_REGEX_DETAIL_NS::get_default_error_string(n)
```

<a id="sym-1741269"></a>

## boost::icu_regex_traits::icu_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 394 · prototype

```
boost::icu_regex_traits::icu_regex_traits(const icu_regex_traits &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741270"></a>

## boost::icu_regex_traits::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 395 · prototype

```
icu_regex_traits & boost::icu_regex_traits::operator =(const icu_regex_traits &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741271"></a>

## boost::icu_regex_traits::lookup_icu_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 412 · function

```
char_class_type boost::icu_regex_traits::lookup_icu_mask(const::UChar32 * p1,const::UChar32 * p2)
```

AST · строки 412–676

```
414 Объявляет — static const char_class_type mask_blank = char_class_type(1) << offset_blank;
415 Объявляет — static const char_class_type mask_space = char_class_type(1) << offset_space;
416 Объявляет — static const char_class_type mask_xdigit = char_class_type(1) << offset_xdigit;
417 Объявляет — static const char_class_type mask_underscore = char_class_type(1) << offset_underscore;
418 Объявляет — static const char_class_type mask_unicode = char_class_type(1) << offset_unicode;
419 Объявляет — static const char_class_type mask_any = char_class_type(1) << offset_any;
420 Объявляет — static const char_class_type mask_ascii = char_class_type(1) << offset_ascii;
421 Объявляет — static const char_class_type mask_horizontal = char_class_type(1) << offset_horizontal;
422 Объявляет — static const char_class_type mask_vertical = char_class_type(1) << offset_vertical;
424 Объявляет — static const ::UChar32 prop_name_table[] = { /* any */ 'a', 'n', 'y', /* ascii */ 'a', 's', 'c', 'i', 'i', /* assigned */ 'a', 's', 's', 'i', 'g', 'n', 'e', 'd', /* c* */ 'c', '*', /* cc */ 'c', 'c', /* cf */ 'c', 'f', /* closepunctuation */ 'c', 'l', 'o', 's', 'e', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* cn */ 'c', 'n', /* co */ 'c', 'o', /* connectorpunctuation */ 'c', 'o', 'n', 'n', 'e', 'c', 't', 'o', 'r', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* control */ 'c', 'o', 'n', 't', 'r', 'o', 'l', /* cs */ 'c', 's', /* currencysymbol */ 'c', 'u', 'r', 'r', 'e', 'n', 'c', 'y', 's', 'y', 'm', 'b', 'o', 'l', /* dashpunctuation */ 'd', 'a', 's', 'h', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* decimaldigitnumber */ 'd', 'e', 'c', 'i', 'm', 'a', 'l', 'd', 'i', 'g', 'i', 't', 'n', 'u', 'm', 'b', 'e', 'r', /* enclosingmark */ 'e', 'n', 'c', 'l', 'o', 's', 'i', 'n', 'g', 'm', 'a', 'r', 'k', /* finalpunctuation */ 'f', 'i', 'n', 'a', 'l', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* format */ 'f', 'o', 'r', 'm', 'a', 't', /* initialpunctuation */ 'i', 'n', 'i', 't', 'i', 'a', 'l', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* l* */ 'l', '*', /* letter */ 'l', 'e', 't', 't', 'e', 'r', /* letternumber */ 'l', 'e', 't', 't', 'e', 'r', 'n', 'u', 'm', 'b', 'e', 'r', /* lineseparator */ 'l', 'i', 'n', 'e', 's', 'e', 'p', 'a', 'r', 'a', 't', 'o', 'r', /* ll */ 'l', 'l', /* lm */ 'l', 'm', /* lo */ 'l', 'o', /* lowercaseletter */ 'l', 'o', 'w', 'e', 'r', 'c', 'a', 's', 'e', 'l', 'e', 't', 't', 'e', 'r', /* lt */ 'l', 't', /* lu */ 'l', 'u', /* m* */ 'm', '*', /* mark */ 'm', 'a', 'r', 'k', /* mathsymbol */ 'm', 'a', 't', 'h', 's', 'y', 'm', 'b', 'o', 'l', /* mc */ 'm', 'c', /* me */ 'm', 'e', /* mn */ 'm', 'n', /* modifierletter */ 'm', 'o', 'd', 'i', 'f', 'i', 'e', 'r', 'l', 'e', 't', 't', 'e', 'r', /* modifiersymbol */ 'm', 'o', 'd', 'i', 'f', 'i', 'e', 'r', 's', 'y', 'm', 'b', 'o', 'l', /* n* */ 'n', '*', /* nd */ 'n', 'd', /* nl */ 'n', 'l', /* no */ 'n', 'o', /* nonspacingmark */ 'n', 'o', 'n', 's', 'p', 'a', 'c', 'i', 'n', 'g', 'm', 'a', 'r', 'k', /* notassigned */ 'n', 'o', 't', 'a', 's', 's', 'i', 'g', 'n', 'e', 'd', /* number */ 'n', 'u', 'm', 'b', 'e', 'r', /* openpunctuation */ 'o', 'p', 'e', 'n', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* other */ 'o', 't', 'h', 'e', 'r', /* otherletter */ 'o', 't', 'h', 'e', 'r', 'l', 'e', 't', 't', 'e', 'r', /* othernumber */ 'o', 't', 'h', 'e', 'r', 'n', 'u', 'm', 'b', 'e', 'r', /* otherpunctuation */ 'o', 't', 'h', 'e', 'r', 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* othersymbol */ 'o', 't', 'h', 'e', 'r', 's', 'y', 'm', 'b', 'o', 'l', /* p* */ 'p', '*', /* paragraphseparator */ 'p', 'a', 'r', 'a', 'g', 'r', 'a', 'p', 'h', 's', 'e', 'p', 'a', 'r', 'a', 't', 'o', 'r', /* pc */ 'p', 'c', /* pd */ 'p', 'd', /* pe */ 'p', 'e', /* pf */ 'p', 'f', /* pi */ 'p', 'i', /* po */ 'p', 'o', /* privateuse */ 'p', 'r', 'i', 'v', 'a', 't', 'e', 'u', 's', 'e', /* ps */ 'p', 's', /* punctuation */ 'p', 'u', 'n', 'c', 't', 'u', 'a', 't', 'i', 'o', 'n', /* s* */ 's', '*', /* sc */ 's', 'c', /* separator */ 's', 'e', 'p', 'a', 'r', 'a', 't', 'o', 'r', /* sk */ 's', 'k', /* sm */ 's', 'm', /* so */ 's', 'o', /* spaceseparator */ 's', 'p', 'a', 'c', 'e', 's', 'e', 'p', 'a', 'r', 'a', 't', 'o', 'r', /* spacingcombiningmark */ 's', 'p', 'a', 'c', 'i', 'n', 'g', 'c', 'o', 'm', 'b', 'i', 'n', 'i', 'n', 'g', 'm', 'a', 'r', 'k', /* surrogate */ 's', 'u', 'r', 'r', 'o', 'g', 'a', 't', 'e', /* symbol */ 's', 'y', 'm', 'b', 'o', 'l', /* titlecase */ 't', 'i', 't', 'l', 'e', 'c', 'a', 's', 'e', /* titlecaseletter */ 't', 'i', 't', 'l', 'e', 'c', 'a', 's', 'e', 'l', 'e', 't', 't', 'e', 'r', /* uppercaseletter */ 'u', 'p', 'p', 'e', 'r', 'c', 'a', 's', 'e', 'l', 'e', 't', 't', 'e', 'r', /* z* */ 'z', '*', /* zl */ 'z', 'l', /* zp */ 'z', 'p', /* zs */ 'z', 's', };
505 Объявляет — static const BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32> range_data[] = { { prop_name_table + 0, prop_name_table + 3, }, // any { prop_name_table + 3, prop_name_table + 8, }, // ascii { prop_name_table + 8, prop_name_table + 16, }, // assigned { prop_name_table + 16, prop_name_table + 18, }, // c* { prop_name_table + 18, prop_name_table + 20, }, // cc { prop_name_table + 20, prop_name_table + 22, }, // cf { prop_name_table + 22, prop_name_table + 38, }, // closepunctuation { prop_name_table + 38, prop_name_table + 40, }, // cn { prop_name_table + 40, prop_name_table + 42, }, // co { prop_name_table + 42, prop_name_table + 62, }, // connectorpunctuation { prop_name_table + 62, prop_name_table + 69, }, // control { prop_name_table + 69, prop_name_table + 71, }, // cs { prop_name_table + 71, prop_name_table + 85, }, // currencysymbol { prop_name_table + 85, prop_name_table + 100, }, // dashpunctuation { prop_name_table + 100, prop_name_table + 118, }, // decimaldigitnumber { prop_name_table + 118, prop_name_table + 131, }, // enclosingmark { prop_name_table + 131, prop_name_table + 147, }, // finalpunctuation { prop_name_table + 147, prop_name_table + 153, }, // format { prop_name_table + 153, prop_name_table + 171, }, // initialpunctuation { prop_name_table + 171, prop_name_table + 173, }, // l* { prop_name_table + 173, prop_name_table + 179, }, // letter { prop_name_table + 179, prop_name_table + 191, }, // letternumber { prop_name_table + 191, prop_name_table + 204, }, // lineseparator { prop_name_table + 204, prop_name_table + 206, }, // ll { prop_name_table + 206, prop_name_table + 208, }, // lm { prop_name_table + 208, prop_name_table + 210, }, // lo { prop_name_table + 210, prop_name_table + 225, }, // lowercaseletter { prop_name_table + 225, prop_name_table + 227, }, // lt { prop_name_table + 227, prop_name_table + 229, }, // lu { prop_name_table + 229, prop_name_table + 231, }, // m* { prop_name_table + 231, prop_name_table + 235, }, // mark { prop_name_table + 235, prop_name_table + 245, }, // mathsymbol { prop_name_table + 245, prop_name_table + 247, }, // mc { prop_name_table + 247, prop_name_table + 249, }, // me { prop_name_table + 249, prop_name_table + 251, }, // mn { prop_name_table + 251, prop_name_table + 265, }, // modifierletter { prop_name_table + 265, prop_name_table + 279, }, // modifiersymbol { prop_name_table + 279, prop_name_table + 281, }, // n* { prop_name_table + 281, prop_name_table + 283, }, // nd { prop_name_table + 283, prop_name_table + 285, }, // nl { prop_name_table + 285, prop_name_table + 287, }, // no { prop_name_table + 287, prop_name_table + 301, }, // nonspacingmark { prop_name_table + 301, prop_name_table + 312, }, // notassigned { prop_name_table + 312, prop_name_table + 318, }, // number { prop_name_table + 318, prop_name_table + 333, }, // openpunctuation { prop_name_table + 333, prop_name_table + 338, }, // other { prop_name_table + 338, prop_name_table + 349, }, // otherletter { prop_name_table + 349, prop_name_table + 360, }, // othernumber { prop_name_table + 360, prop_name_table + 376, }, // otherpunctuation { prop_name_table + 376, prop_name_table + 387, }, // othersymbol { prop_name_table + 387, prop_name_table + 389, }, // p* { prop_name_table + 389, prop_name_table + 407, }, // paragraphseparator { prop_name_table + 407, prop_name_table + 409, }, // pc { prop_name_table + 409, prop_name_table + 411, }, // pd { prop_name_table + 411, prop_name_table + 413, }, // pe { prop_name_table + 413, prop_name_table + 415, }, // pf { prop_name_table + 415, prop_name_table + 417, }, // pi { prop_name_table + 417, prop_name_table + 419, }, // po { prop_name_table + 419, prop_name_table + 429, }, // privateuse { prop_name_table + 429, prop_name_table + 431, }, // ps { prop_name_table + 431, prop_name_table + 442, }, // punctuation { prop_name_table + 442, prop_name_table + 444, }, // s* { prop_name_table + 444, prop_name_table + 446, }, // sc { prop_name_table + 446, prop_name_table + 455, }, // separator { prop_name_table + 455, prop_name_table + 457, }, // sk { prop_name_table + 457, prop_name_table + 459, }, // sm { prop_name_table + 459, prop_name_table + 461, }, // so { prop_name_table + 461, prop_name_table + 475, }, // spaceseparator { prop_name_table + 475, prop_name_table + 495, }, // spacingcombiningmark { prop_name_table + 495, prop_name_table + 504, }, // surrogate { prop_name_table + 504, prop_name_table + 510, }, // symbol { prop_name_table + 510, prop_name_table + 519, }, // titlecase { prop_name_table + 519, prop_name_table + 534, }, // titlecaseletter { prop_name_table + 534, prop_name_table + 549, }, // uppercaseletter { prop_name_table + 549, prop_name_table + 551, }, // z* { prop_name_table + 551, prop_name_table + 553, }, // zl { prop_name_table + 553, prop_name_table + 555, }, // zp { prop_name_table + 555, prop_name_table + 557, }, // zs };
586 Объявляет — static const icu_regex_traits::char_class_type icu_class_map[] = { mask_any, // any mask_ascii, // ascii (0x3FFFFFFFu) & ~(U_GC_CN_MASK), // assigned U_GC_C_MASK, // c* U_GC_CC_MASK, // cc U_GC_CF_MASK, // cf U_GC_PE_MASK, // closepunctuation U_GC_CN_MASK, // cn U_GC_CO_MASK, // co U_GC_PC_MASK, // connectorpunctuation U_GC_CC_MASK, // control U_GC_CS_MASK, // cs U_GC_SC_MASK, // currencysymbol U_GC_PD_MASK, // dashpunctuation U_GC_ND_MASK, // decimaldigitnumber U_GC_ME_MASK, // enclosingmark U_GC_PF_MASK, // finalpunctuation U_GC_CF_MASK, // format U_GC_PI_MASK, // initialpunctuation U_GC_L_MASK, // l* U_GC_L_MASK, // letter U_GC_NL_MASK, // letternumber U_GC_ZL_MASK, // lineseparator U_GC_LL_MASK, // ll U_GC_LM_MASK, // lm U_GC_LO_MASK, // lo U_GC_LL_MASK, // lowercaseletter U_GC_LT_MASK, // lt U_GC_LU_MASK, // lu U_GC_M_MASK, // m* U_GC_M_MASK, // mark U_GC_SM_MASK, // mathsymbol U_GC_MC_MASK, // mc U_GC_ME_MASK, // me U_GC_MN_MASK, // mn U_GC_LM_MASK, // modifierletter U_GC_SK_MASK, // modifiersymbol U_GC_N_MASK, // n* U_GC_ND_MASK, // nd U_GC_NL_MASK, // nl U_GC_NO_MASK, // no U_GC_MN_MASK, // nonspacingmark U_GC_CN_MASK, // notassigned U_GC_N_MASK, // number U_GC_PS_MASK, // openpunctuation U_GC_C_MASK, // other U_GC_LO_MASK, // otherletter U_GC_NO_MASK, // othernumber U_GC_PO_MASK, // otherpunctuation U_GC_SO_MASK, // othersymbol U_GC_P_MASK, // p* U_GC_ZP_MASK, // paragraphseparator U_GC_PC_MASK, // pc U_GC_PD_MASK, // pd U_GC_PE_MASK, // pe U_GC_PF_MASK, // pf U_GC_PI_MASK, // pi U_GC_PO_MASK, // po U_GC_CO_MASK, // privateuse U_GC_PS_MASK, // ps U_GC_P_MASK, // punctuation U_GC_S_MASK, // s* U_GC_SC_MASK, // sc U_GC_Z_MASK, // separator U_GC_SK_MASK, // sk U_GC_SM_MASK, // sm U_GC_SO_MASK, // so U_GC_ZS_MASK, // spaceseparator U_GC_MC_MASK, // spacingcombiningmark U_GC_CS_MASK, // surrogate U_GC_S_MASK, // symbol U_GC_LT_MASK, // titlecase U_GC_LT_MASK, // titlecaseletter U_GC_LU_MASK, // uppercaseletter U_GC_Z_MASK, // z* U_GC_ZL_MASK, // zl U_GC_ZP_MASK, // zp U_GC_ZS_MASK, // zs };
668 Объявляет — const BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32>* ranges_begin = range_data;
669 Объявляет — const BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32>* ranges_end = range_data + (sizeof(range_data) / sizeof(range_data[0]));
671 Объявляет — BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32> t = { p1, p2, };
672 Объявляет — const BOOST_REGEX_DETAIL_NS::character_pointer_range< ::UChar32>* p = std::lower_bound(ranges_begin, ranges_end, t);
673 Если ((p != ranges_end) && (t == *p))
674   Возвращает icu_class_map[p - ranges_begin]
675 Возвращает 0
```

<a id="sym-1741272"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 697 · function

```
u32regex boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex(InputIterator i,InputIterator j,boost::regex_constants::syntax_option_type opt,const boost::mpl::int_<1> *)
```

AST · строки 697–704

```
702 Операция — typedef boost::u8_to_u32_iterator<InputIterator, UChar32> conv_type;
703 Возвращает u32regex(conv_type(i, i, j), conv_type(j, i, j), opt)
```

<a id="sym-1741273"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 707 · function

```
u32regex boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex(InputIterator i,InputIterator j,boost::regex_constants::syntax_option_type opt,const boost::mpl::int_<2> *)
```

AST · строки 707–714

```
712 Операция — typedef boost::u16_to_u32_iterator<InputIterator, UChar32> conv_type;
713 Возвращает u32regex(conv_type(i, i, j), conv_type(j, i, j), opt)
```

<a id="sym-1741274"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 717 · function

```
u32regex boost::BOOST_REGEX_DETAIL_NS::do_make_u32regex(InputIterator i,InputIterator j,boost::regex_constants::syntax_option_type opt,const boost::mpl::int_<4> *)
```

Возвращает результат u32regex с аргументами i, j, opt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–723

```
722 Возвращает u32regex(i, j, opt)
```

<a id="sym-1741275"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 817 · function

```
u32regex boost::make_u32regex(InputIterator i,InputIterator j,boost::regex_constants::syntax_option_type opt)
```

AST · строки 817–822

```
821 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(i, j, opt, static_cast<boost::mpl::int_<sizeof(*i)> const*>(0))
```

<a id="sym-1741276"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 826 · function

```
u32regex boost::make_u32regex(const char * p,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 826–829

```
828 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(p, p + std::strlen(p), opt, static_cast<boost::mpl::int_<1> const*>(0))
```

<a id="sym-1741277"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 830 · function

```
u32regex boost::make_u32regex(const unsigned char * p,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 830–833

```
832 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(p, p + std::strlen(reinterpret_cast<const char*>(p)), opt, static_cast<boost::mpl::int_<1> const*>(0))
```

<a id="sym-1741278"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 838 · function

```
u32regex boost::make_u32regex(const wchar_t * p,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 838–841

```
840 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(p, p + std::wcslen(p), opt, static_cast<boost::mpl::int_<sizeof(wchar_t)> const*>(0))
```

<a id="sym-1741279"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 844 · function

```
u32regex boost::make_u32regex(const UChar * p,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 844–847

```
846 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(p, p + u_strlen(p), opt, static_cast<boost::mpl::int_<2> const*>(0))
```

<a id="sym-1741280"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 853 · function

```
u32regex boost::make_u32regex(const std::basic_string<C,T,A> & s,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 853–856

```
855 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(s.begin(), s.end(), opt, static_cast<boost::mpl::int_<sizeof(C)> const*>(0))
```

<a id="sym-1741281"></a>

## boost::make_u32regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 860 · function

```
u32regex boost::make_u32regex(const U_NAMESPACE_QUALIFIER UnicodeString & s,boost::regex_constants::syntax_option_type opt=boost::regex_constants::perl)
```

AST · строки 860–863

```
862 Возвращает BOOST_REGEX_DETAIL_NS::do_make_u32regex(s.getBuffer(), s.getBuffer() + s.length(), opt, static_cast<boost::mpl::int_<2> const*>(0))
```

<a id="sym-1741282"></a>

## boost::BOOST_REGEX_DETAIL_NS::copy_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 870 · function

```
void boost::BOOST_REGEX_DETAIL_NS::copy_results(MR1 & out,MR2 const & in,NSubs named_subs)
```

AST с фрагментами · строки 870–900

```
873 Вызывает out.set_size(in.size(), in.prefix().first.base(), in.suffix().second.base())
874 Вызывает out.set_base(in.base().base())
875 Вызывает out.set_named_subs(named_subs)
876 Цикл — for (int i = 0; i < (int)in.size(); ++i)
878   Если (in[i].matched || !i)
880     Вызывает out.set_first(in[i].first.base(), i)
881     Вызывает out.set_second(in[i].second.base(), i, in[i].matched)
884 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
886   Цикл — for (int i = 0; i < (int)in.size(); ++i)
888     Если (in[i].captures().size())
890       Вызывает out[i].get_captures().assign(in[i].captures().size(), typename MR1::value_type())
891       Цикл — for (int j = 0; j < (int)out[i].captures().size(); ++j)
893         Записывает в out[i].get_captures()[j].first значение in[i].captures()[j].first.base()
894         Записывает в out[i].get_captures()[j].second значение in[i].captures()[j].second.base()
895         Записывает в out[i].get_captures()[j].matched значение in[i].captures()[j].matched
```

<a id="sym-1741283"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 903 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,boost::mpl::int_<4> const *)
```

AST · строки 903–910

```
909 Возвращает ::boost::regex_match(first, last, m, e, flags)
```

<a id="sym-1741284"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 912 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,boost::mpl::int_<2> const *)
```

AST · строки 912–926

```
918 Операция — typedef u16_to_u32_iterator<BidiIterator, UChar32> conv_type;
919 Операция — typedef match_results<conv_type> match_type;
921 Объявляет — match_type what;
922 Объявляет — bool result = ::boost::regex_match(conv_type(first, first, last), conv_type(last, first, last), what, e, flags);
924 Если (result)
924   Вызывает copy_results(m, what, e.get_named_subs())
925 Возвращает result
```

<a id="sym-1741285"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 928 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,boost::mpl::int_<1> const *)
```

AST · строки 928–942

```
934 Операция — typedef u8_to_u32_iterator<BidiIterator, UChar32> conv_type;
935 Операция — typedef match_results<conv_type> match_type;
937 Объявляет — match_type what;
938 Объявляет — bool result = ::boost::regex_match(conv_type(first, first, last), conv_type(last, first, last), what, e, flags);
940 Если (result)
940   Вызывает copy_results(m, what, e.get_named_subs())
941 Возвращает result
```

<a id="sym-1741286"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 946 · function

```
bool boost::u32regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 946–952

```
951 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(first, last, m, e, flags, static_cast<mpl::int_<sizeof(*first)> const*>(0))
```

<a id="sym-1741287"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 953 · function

```
bool boost::u32regex_match(const UChar * p,match_results<const UChar * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 953–959

```
958 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p + u_strlen(p), m, e, flags, static_cast<mpl::int_<2> const*>(0))
```

<a id="sym-1741288"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 961 · function

```
bool boost::u32regex_match(const wchar_t * p,match_results<const wchar_t * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 961–967

```
966 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p + std::wcslen(p), m, e, flags, static_cast<mpl::int_<sizeof(wchar_t)> const*>(0))
```

<a id="sym-1741289"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 969 · function

```
bool boost::u32regex_match(const char * p,match_results<const char * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 969–975

```
974 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p + std::strlen(p), m, e, flags, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741290"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 976 · function

```
bool boost::u32regex_match(const unsigned char * p,match_results<const unsigned char * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 976–982

```
981 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p + std::strlen((const char*)p), m, e, flags, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741291"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 983 · function

```
bool boost::u32regex_match(const std::string & s,match_results<std::string::const_iterator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 983–989

```
988 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.begin(), s.end(), m, e, flags, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741292"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 991 · function

```
bool boost::u32regex_match(const std::wstring & s,match_results<std::wstring::const_iterator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 991–997

```
996 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.begin(), s.end(), m, e, flags, static_cast<mpl::int_<sizeof(wchar_t)> const*>(0))
```

<a id="sym-1741293"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 999 · function

```
bool boost::u32regex_match(const U_NAMESPACE_QUALIFIER UnicodeString & s,match_results<const UChar * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 999–1005

```
1004 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.getBuffer(), s.getBuffer() + s.length(), m, e, flags, static_cast<mpl::int_<2> const*>(0))
```

<a id="sym-1741294"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1010 · function

```
bool boost::u32regex_match(BidiIterator first,BidiIterator last,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1010–1016

```
1014 Объявляет — match_results<BidiIterator> m;
1015 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(first, last, m, e, flags, static_cast<mpl::int_<sizeof(*first)> const*>(0))
```

<a id="sym-1741295"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1017 · function

```
bool boost::u32regex_match(const UChar * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1017–1023

```
1021 Объявляет — match_results<const UChar*> m;
1022 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p + u_strlen(p), m, e, flags, static_cast<mpl::int_<2> const*>(0))
```

<a id="sym-1741296"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1025 · function

```
bool boost::u32regex_match(const wchar_t * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1025–1031

```
1029 Объявляет — match_results<const wchar_t*> m;
1030 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p + std::wcslen(p), m, e, flags, static_cast<mpl::int_<sizeof(wchar_t)> const*>(0))
```

<a id="sym-1741297"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1033 · function

```
bool boost::u32regex_match(const char * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1033–1039

```
1037 Объявляет — match_results<const char*> m;
1038 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p + std::strlen(p), m, e, flags, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741298"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1040 · function

```
bool boost::u32regex_match(const unsigned char * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1040–1046

```
1044 Объявляет — match_results<const unsigned char*> m;
1045 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(p, p + std::strlen((const char*)p), m, e, flags, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741299"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1047 · function

```
bool boost::u32regex_match(const std::string & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1047–1053

```
1051 Объявляет — match_results<std::string::const_iterator> m;
1052 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.begin(), s.end(), m, e, flags, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741300"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1055 · function

```
bool boost::u32regex_match(const std::wstring & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1055–1061

```
1059 Объявляет — match_results<std::wstring::const_iterator> m;
1060 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.begin(), s.end(), m, e, flags, static_cast<mpl::int_<sizeof(wchar_t)> const*>(0))
```

<a id="sym-1741301"></a>

## boost::u32regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1063 · function

```
bool boost::u32regex_match(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1063–1069

```
1067 Объявляет — match_results<const UChar*> m;
1068 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_match(s.getBuffer(), s.getBuffer() + s.length(), m, e, flags, static_cast<mpl::int_<2> const*>(0))
```

<a id="sym-1741302"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1076 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,BidiIterator base,boost::mpl::int_<4> const *)
```

AST · строки 1076–1084

```
1083 Возвращает ::boost::regex_search(first, last, m, e, flags, base)
```

<a id="sym-1741303"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1086 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,BidiIterator base,boost::mpl::int_<2> const *)
```

AST · строки 1086–1101

```
1093 Операция — typedef u16_to_u32_iterator<BidiIterator, UChar32> conv_type;
1094 Операция — typedef match_results<conv_type> match_type;
1096 Объявляет — match_type what;
1097 Объявляет — bool result = ::boost::regex_search(conv_type(first, first, last), conv_type(last, first, last), what, e, flags, conv_type(base));
1099 Если (result)
1099   Вызывает copy_results(m, what, e.get_named_subs())
1100 Возвращает result
```

<a id="sym-1741304"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1103 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::do_regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,BidiIterator base,boost::mpl::int_<1> const *)
```

AST · строки 1103–1118

```
1110 Операция — typedef u8_to_u32_iterator<BidiIterator, UChar32> conv_type;
1111 Операция — typedef match_results<conv_type> match_type;
1113 Объявляет — match_type what;
1114 Объявляет — bool result = ::boost::regex_search(conv_type(first, first, last), conv_type(last, first, last), what, e, flags, conv_type(base));
1116 Если (result)
1116   Вызывает copy_results(m, what, e.get_named_subs())
1117 Возвращает result
```

<a id="sym-1741305"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1122 · function

```
bool boost::u32regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1122–1128

```
1127 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(first, last, m, e, flags, first, static_cast<mpl::int_<sizeof(*first)> const*>(0))
```

<a id="sym-1741306"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1130 · function

```
bool boost::u32regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const u32regex & e,match_flag_type flags,BidiIterator base)
```

AST · строки 1130–1137

```
1136 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(first, last, m, e, flags, base, static_cast<mpl::int_<sizeof(*first)> const*>(0))
```

<a id="sym-1741307"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1138 · function

```
bool boost::u32regex_search(const UChar * p,match_results<const UChar * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1138–1144

```
1143 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p + u_strlen(p), m, e, flags, p, static_cast<mpl::int_<2> const*>(0))
```

<a id="sym-1741308"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1146 · function

```
bool boost::u32regex_search(const wchar_t * p,match_results<const wchar_t * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1146–1152

```
1151 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p + std::wcslen(p), m, e, flags, p, static_cast<mpl::int_<sizeof(wchar_t)> const*>(0))
```

<a id="sym-1741309"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1154 · function

```
bool boost::u32regex_search(const char * p,match_results<const char * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1154–1160

```
1159 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p + std::strlen(p), m, e, flags, p, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741310"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1161 · function

```
bool boost::u32regex_search(const unsigned char * p,match_results<const unsigned char * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1161–1167

```
1166 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p + std::strlen((const char*)p), m, e, flags, p, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741311"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1168 · function

```
bool boost::u32regex_search(const std::string & s,match_results<std::string::const_iterator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1168–1174

```
1173 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.begin(), s.end(), m, e, flags, s.begin(), static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741312"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1176 · function

```
bool boost::u32regex_search(const std::wstring & s,match_results<std::wstring::const_iterator> & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1176–1182

```
1181 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.begin(), s.end(), m, e, flags, s.begin(), static_cast<mpl::int_<sizeof(wchar_t)> const*>(0))
```

<a id="sym-1741313"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1184 · function

```
bool boost::u32regex_search(const U_NAMESPACE_QUALIFIER UnicodeString & s,match_results<const UChar * > & m,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1184–1190

```
1189 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.getBuffer(), s.getBuffer() + s.length(), m, e, flags, s.getBuffer(), static_cast<mpl::int_<2> const*>(0))
```

<a id="sym-1741314"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1192 · function

```
bool boost::u32regex_search(BidiIterator first,BidiIterator last,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1192–1198

```
1196 Объявляет — match_results<BidiIterator> m;
1197 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(first, last, m, e, flags, first, static_cast<mpl::int_<sizeof(*first)> const*>(0))
```

<a id="sym-1741315"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1199 · function

```
bool boost::u32regex_search(const UChar * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1199–1205

```
1203 Объявляет — match_results<const UChar*> m;
1204 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p + u_strlen(p), m, e, flags, p, static_cast<mpl::int_<2> const*>(0))
```

<a id="sym-1741316"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1207 · function

```
bool boost::u32regex_search(const wchar_t * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1207–1213

```
1211 Объявляет — match_results<const wchar_t*> m;
1212 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p + std::wcslen(p), m, e, flags, p, static_cast<mpl::int_<sizeof(wchar_t)> const*>(0))
```

<a id="sym-1741317"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1215 · function

```
bool boost::u32regex_search(const char * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1215–1221

```
1219 Объявляет — match_results<const char*> m;
1220 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p + std::strlen(p), m, e, flags, p, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741318"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1222 · function

```
bool boost::u32regex_search(const unsigned char * p,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1222–1228

```
1226 Объявляет — match_results<const unsigned char*> m;
1227 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(p, p + std::strlen((const char*)p), m, e, flags, p, static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741319"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1229 · function

```
bool boost::u32regex_search(const std::string & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1229–1235

```
1233 Объявляет — match_results<std::string::const_iterator> m;
1234 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.begin(), s.end(), m, e, flags, s.begin(), static_cast<mpl::int_<1> const*>(0))
```

<a id="sym-1741320"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1237 · function

```
bool boost::u32regex_search(const std::wstring & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1237–1243

```
1241 Объявляет — match_results<std::wstring::const_iterator> m;
1242 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.begin(), s.end(), m, e, flags, s.begin(), static_cast<mpl::int_<sizeof(wchar_t)> const*>(0))
```

<a id="sym-1741321"></a>

## boost::u32regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1245 · function

```
bool boost::u32regex_search(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,match_flag_type flags=match_default)
```

AST · строки 1245–1251

```
1249 Объявляет — match_results<const UChar*> m;
1250 Возвращает BOOST_REGEX_DETAIL_NS::do_regex_search(s.getBuffer(), s.getBuffer() + s.length(), m, e, flags, s.getBuffer(), static_cast<mpl::int_<2> const*>(0))
```

<a id="sym-1741322"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1259 · function

```
std::pair<boost::u8_to_u32_iterator<I>,boost::u8_to_u32_iterator<I>> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(I i,I j,mpl::int_<1> const *)
```

AST · строки 1259–1262

```
1261 Возвращает std::pair< boost::u8_to_u32_iterator<I>, boost::u8_to_u32_iterator<I> >(boost::u8_to_u32_iterator<I>(i, i, j), boost::u8_to_u32_iterator<I>(j, i, j))
```

<a id="sym-1741323"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1265 · function

```
std::pair<boost::u16_to_u32_iterator<I>,boost::u16_to_u32_iterator<I>> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(I i,I j,mpl::int_<2> const *)
```

AST · строки 1265–1268

```
1267 Возвращает std::pair< boost::u16_to_u32_iterator<I>, boost::u16_to_u32_iterator<I> >(boost::u16_to_u32_iterator<I>(i, i, j), boost::u16_to_u32_iterator<I>(j, i, j))
```

<a id="sym-1741324"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1271 · function

```
std::pair<I,I> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(I i,I j,mpl::int_<4> const *)
```

AST · строки 1271–1274

```
1273 Возвращает std::pair< I, I >(i, j)
```

<a id="sym-1741325"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1277 · function

```
std::pair<boost::u8_to_u32_iterator<const charT * >,boost::u8_to_u32_iterator<const charT * >> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(const charT * p,mpl::int_<1> const *)
```

AST · строки 1277–1281

```
1279 Объявляет — std::size_t len = std::strlen((const char*)p);
1280 Возвращает std::pair< boost::u8_to_u32_iterator<const charT*>, boost::u8_to_u32_iterator<const charT*> >(boost::u8_to_u32_iterator<const charT*>(p, p, p + len), boost::u8_to_u32_iterator<const charT*>(p + len, p, p + len))
```

<a id="sym-1741326"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1284 · function

```
std::pair<boost::u16_to_u32_iterator<const charT * >,boost::u16_to_u32_iterator<const charT * >> boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(const charT * p,mpl::int_<2> const *)
```

AST · строки 1284–1288

```
1286 Объявляет — std::size_t len = u_strlen((const UChar*)p);
1287 Возвращает std::pair< boost::u16_to_u32_iterator<const charT*>, boost::u16_to_u32_iterator<const charT*> >(boost::u16_to_u32_iterator<const charT*>(p, p, p + len), boost::u16_to_u32_iterator<const charT*>(p + len, p, p + len))
```

<a id="sym-1741327"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1291 · function

```
std::pair<const charT *,const charT * > boost::BOOST_REGEX_DETAIL_NS::make_utf32_seq(const charT * p,mpl::int_<4> const *)
```

AST · строки 1291–1294

```
1293 Возвращает std::pair< const charT*, const charT* >(p, p + icu_regex_traits::length((UChar32 const*)p))
```

<a id="sym-1741328"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1296 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::make_utf32_out(OutputIterator o,mpl::int_<4> const *)
```

AST · строки 1296–1299

```
1298 Возвращает o
```

<a id="sym-1741329"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1301 · function

```
utf16_output_iterator<OutputIterator> boost::BOOST_REGEX_DETAIL_NS::make_utf32_out(OutputIterator o,mpl::int_<2> const *)
```

AST · строки 1301–1304

```
1303 Возвращает o
```

<a id="sym-1741330"></a>

## boost::BOOST_REGEX_DETAIL_NS::make_utf32_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1306 · function

```
utf8_output_iterator<OutputIterator> boost::BOOST_REGEX_DETAIL_NS::make_utf32_out(OutputIterator o,mpl::int_<1> const *)
```

AST · строки 1306–1309

```
1308 Возвращает o
```

<a id="sym-1741331"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1312 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::do_regex_replace(OutputIterator out,std::pair<I1,I1> const & in,const u32regex & e,const std::pair<I2,I2> & fmt,match_flag_type flags)
```

AST · строки 1312–1357

```
1320 Объявляет — std::vector<UChar32> f;
1321 Ветка препроцессора — #ifndef BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS
1322   Вызывает f.assign(fmt.first, fmt.second)
1323   Ветка препроцессора — #else
1324     Вызывает f.clear()
1325     Объявляет — I2 pos = fmt.first;
1326     Цикл с условием — while (pos != fmt.second)
1327       Вызывает f.push_back(*pos++)
1330 Объявляет — regex_iterator<I1, UChar32, icu_regex_traits> i(in.first, in.second, e, flags);
1331 Объявляет — regex_iterator<I1, UChar32, icu_regex_traits> j;
1332 Если (i == j)
1334   Если (!(flags & regex_constants::format_no_copy))
1335     Записывает в out значение BOOST_REGEX_DETAIL_NS::copy(in.first, in.second, out)
1337 Иначе
1339   Объявляет — I1 last_m = in.first;
1340   Цикл с условием — while (i != j)
1342     Если (!(flags & regex_constants::format_no_copy))
1343       Записывает в out значение BOOST_REGEX_DETAIL_NS::copy(i->prefix().first, i->prefix().second, out)
1344     Если (!f.empty())
1345       Записывает в out значение ::boost::BOOST_REGEX_DETAIL_NS::regex_format_imp(out, *i, &*f.begin(), &*f.begin() + f.size(), flags, e.get_traits())
1346     Иначе
1347       Записывает в out значение ::boost::BOOST_REGEX_DETAIL_NS::regex_format_imp(out, *i, static_cast<UChar32 const*>(0), static_cast<UChar32 const*>(0), flags, e.get_traits())
1348     Записывает в last_m значение (*i)[0].second
1349     Если (flags & regex_constants::format_first_only)
1350       Выходит из ближайшего цикла или switch — break;
1351     Операция — ++i
1353   Если (!(flags & regex_constants::format_no_copy))
1354     Записывает в out значение BOOST_REGEX_DETAIL_NS::copy(last_m, in.second, out)
1356 Возвращает out
```

<a id="sym-1741332"></a>

## boost::BOOST_REGEX_DETAIL_NS::extract_output_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1359 · function

```
const BaseIterator & boost::BOOST_REGEX_DETAIL_NS::extract_output_base(const BaseIterator & b)
```

Границы Ctags · строки 1359–1362

```
1361 Возвращает b
```

<a id="sym-1741333"></a>

## boost::BOOST_REGEX_DETAIL_NS::extract_output_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1364 · function

```
BaseIterator boost::BOOST_REGEX_DETAIL_NS::extract_output_base(const utf8_output_iterator<BaseIterator> & b)
```

Возвращает результат b.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1364–1367

```
1366 Возвращает b.base()
```

<a id="sym-1741334"></a>

## boost::BOOST_REGEX_DETAIL_NS::extract_output_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1369 · function

```
BaseIterator boost::BOOST_REGEX_DETAIL_NS::extract_output_base(const utf16_output_iterator<BaseIterator> & b)
```

Возвращает результат b.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1369–1372

```
1371 Возвращает b.base()
```

<a id="sym-1741335"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1376 · function

```
OutputIterator boost::u32regex_replace(OutputIterator out,BidirectionalIterator first,BidirectionalIterator last,const u32regex & e,const charT * fmt,match_flag_type flags=match_default)
```

AST · строки 1376–1392

```
1383 Возвращает BOOST_REGEX_DETAIL_NS::extract_output_base ( BOOST_REGEX_DETAIL_NS::do_regex_replace( BOOST_REGEX_DETAIL_NS::make_utf32_out(out, static_cast<mpl::int_<sizeof(*first)> const*>(0)), BOOST_REGEX_DETAIL_NS::make_utf32_seq(first, last, static_cast<mpl::int_<sizeof(*first)> const*>(0)), e, BOOST_REGEX_DETAIL_NS::make_utf32_seq(fmt, static_cast<mpl::int_<sizeof(*fmt)> const*>(0)), flags) )
```

<a id="sym-1741336"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1395 · function

```
OutputIterator boost::u32regex_replace(OutputIterator out,Iterator first,Iterator last,const u32regex & e,const std::basic_string<charT> & fmt,match_flag_type flags=match_default)
```

AST · строки 1395–1411

```
1402 Возвращает BOOST_REGEX_DETAIL_NS::extract_output_base ( BOOST_REGEX_DETAIL_NS::do_regex_replace( BOOST_REGEX_DETAIL_NS::make_utf32_out(out, static_cast<mpl::int_<sizeof(*first)> const*>(0)), BOOST_REGEX_DETAIL_NS::make_utf32_seq(first, last, static_cast<mpl::int_<sizeof(*first)> const*>(0)), e, BOOST_REGEX_DETAIL_NS::make_utf32_seq(fmt.begin(), fmt.end(), static_cast<mpl::int_<sizeof(charT)> const*>(0)), flags) )
```

<a id="sym-1741337"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1414 · function

```
OutputIterator boost::u32regex_replace(OutputIterator out,Iterator first,Iterator last,const u32regex & e,const U_NAMESPACE_QUALIFIER UnicodeString & fmt,match_flag_type flags=match_default)
```

AST · строки 1414–1430

```
1421 Возвращает BOOST_REGEX_DETAIL_NS::extract_output_base ( BOOST_REGEX_DETAIL_NS::do_regex_replace( BOOST_REGEX_DETAIL_NS::make_utf32_out(out, static_cast<mpl::int_<sizeof(*first)> const*>(0)), BOOST_REGEX_DETAIL_NS::make_utf32_seq(first, last, static_cast<mpl::int_<sizeof(*first)> const*>(0)), e, BOOST_REGEX_DETAIL_NS::make_utf32_seq(fmt.getBuffer(), fmt.getBuffer() + fmt.length(), static_cast<mpl::int_<2> const*>(0)), flags) )
```

<a id="sym-1741338"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1433 · function

```
std::basic_string<charT> boost::u32regex_replace(const std::basic_string<charT> & s,const u32regex & e,const charT * fmt,match_flag_type flags=match_default)
```

AST · строки 1433–1442

```
1438 Объявляет — std::basic_string<charT> result;
1439 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<charT> > i(result);
1440 Вызывает u32regex_replace(i, s.begin(), s.end(), e, fmt, flags)
1441 Возвращает result
```

<a id="sym-1741339"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1445 · function

```
std::basic_string<charT> boost::u32regex_replace(const std::basic_string<charT> & s,const u32regex & e,const std::basic_string<charT> & fmt,match_flag_type flags=match_default)
```

AST · строки 1445–1454

```
1450 Объявляет — std::basic_string<charT> result;
1451 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<charT> > i(result);
1452 Вызывает u32regex_replace(i, s.begin(), s.end(), e, fmt.c_str(), flags)
1453 Возвращает result
```

<a id="sym-1741340"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::unicode_string_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1462 · function

```
boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::unicode_string_out_iterator(U_NAMESPACE_QUALIFIER UnicodeString & s)
```

AST · строки 1462–1462

```
1462 Инициализирует — : out(&s)
1462 Пустое тело функции.
```

<a id="sym-1741341"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1463 · function

```
unicode_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1463–1463

```
1463 Возвращает *this
```

<a id="sym-1741342"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1464 · function

```
unicode_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1464–1464

```
1464 Возвращает *this
```

<a id="sym-1741343"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1465 · function

```
unicode_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1465–1465

```
1465 Возвращает *this
```

<a id="sym-1741344"></a>

## boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1466 · function

```
unicode_string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator::operator =(UChar v)
```

Границы Ctags · строки 1466–1470

```
1468 Обновляет *out операцией += с v
1469 Возвращает *this
```

<a id="sym-1741345"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1480 · function

```
U_NAMESPACE_QUALIFIER UnicodeString boost::u32regex_replace(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,const UChar * fmt,match_flag_type flags=match_default)
```

AST с фрагментами · строки 1480–1489

```
1485 Объявляет — U_NAMESPACE_QUALIFIER UnicodeString result;
1486 Объявляет — BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator i(result);
1487 Вызывает u32regex_replace(i, s.getBuffer(), s.getBuffer() + s.length(), e, fmt, flags)
1488 Возвращает result
```

<a id="sym-1741346"></a>

## boost::u32regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/icu.hpp, строка 1491 · function

```
U_NAMESPACE_QUALIFIER UnicodeString boost::u32regex_replace(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,const U_NAMESPACE_QUALIFIER UnicodeString & fmt,match_flag_type flags=match_default)
```

AST с фрагментами · строки 1491–1505

```
1496 Объявляет — U_NAMESPACE_QUALIFIER UnicodeString result;
1497 Объявляет — BOOST_REGEX_DETAIL_NS::unicode_string_out_iterator i(result);
1498 Вызывает BOOST_REGEX_DETAIL_NS::do_regex_replace( BOOST_REGEX_DETAIL_NS::make_utf32_out(i, static_cast<mpl::int_<2> const*>(0)), BOOST_REGEX_DETAIL_NS::make_utf32_seq(s.getBuffer(), s.getBuffer() + s.length(), static_cast<mpl::int_<2> const*>(0)), e, BOOST_REGEX_DETAIL_NS::make_utf32_seq(fmt.getBuffer(), fmt.getBuffer() + fmt.length(), static_cast<mpl::int_<2> const*>(0)), flags)
1504 Возвращает result
```

<a id="sym-1741347"></a>

## boost::BOOST_REGEX_DETAIL_NS::indexed_bit_flag::indexed_bit_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/indexed_bit_flag.hpp, строка 33 · function

```
boost::BOOST_REGEX_DETAIL_NS::indexed_bit_flag::indexed_bit_flag()
```

AST · строки 33–33

```
33 Инициализирует — : low_mask(0)
33 Пустое тело функции.
```

<a id="sym-1741348"></a>

## boost::BOOST_REGEX_DETAIL_NS::indexed_bit_flag::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/indexed_bit_flag.hpp, строка 34 · function

```
void boost::BOOST_REGEX_DETAIL_NS::indexed_bit_flag::set(std::size_t i)
```

AST · строки 34–40

```
36 Если (i < std::numeric_limits<boost::uint64_t>::digits - 1)
37   Обновляет low_mask операцией |= с static_cast<boost::uint64_t>(1u) << i
38 Иначе
39   Вызывает mask_set.insert(i)
```

<a id="sym-1741349"></a>

## boost::BOOST_REGEX_DETAIL_NS::indexed_bit_flag::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/indexed_bit_flag.hpp, строка 41 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::indexed_bit_flag::test(std::size_t i)
```

AST · строки 41–47

```
43 Если (i < std::numeric_limits<boost::uint64_t>::digits - 1)
44   Возвращает low_mask & static_cast<boost::uint64_t>(1u) << i ? true : false
45 Иначе
46   Возвращает mask_set.find(i) != mask_set.end()
```

<a id="sym-1741350"></a>

## boost::detail::is_random_imp::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/iterator_category.hpp, строка 38 · prototype

```
boost::detail::is_random_imp::BOOST_STATIC_CONSTANT(bool,value=(::boost::is_convertible<cat *,std::random_access_iterator_tag * >::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1741351"></a>

## boost::detail::is_random_pointer_imp::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/iterator_category.hpp, строка 47 · prototype

```
boost::detail::is_random_pointer_imp::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1741352"></a>

## boost::is_random_access_iterator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/iterator_category.hpp, строка 80 · prototype

```
boost::is_random_access_iterator::BOOST_STATIC_CONSTANT(bool,value=answer::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1741353"></a>

## boost::regex_constants::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_flags.hpp, строка 99 · function

```
match_flags boost::regex_constants::operator &(match_flags m1,match_flags m2)
```

AST · строки 99–100

```
100 Возвращает static_cast<match_flags>(static_cast<boost::int32_t>(m1) & static_cast<boost::int32_t>(m2))
```

<a id="sym-1741354"></a>

## boost::regex_constants::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_flags.hpp, строка 101 · function

```
match_flags boost::regex_constants::operator |(match_flags m1,match_flags m2)
```

AST · строки 101–102

```
102 Возвращает static_cast<match_flags>(static_cast<boost::int32_t>(m1) | static_cast<boost::int32_t>(m2))
```

<a id="sym-1741355"></a>

## boost::regex_constants::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_flags.hpp, строка 103 · function

```
match_flags boost::regex_constants::operator ^(match_flags m1,match_flags m2)
```

AST · строки 103–104

```
104 Возвращает static_cast<match_flags>(static_cast<boost::int32_t>(m1) ^ static_cast<boost::int32_t>(m2))
```

<a id="sym-1741356"></a>

## boost::regex_constants::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_flags.hpp, строка 105 · function

```
match_flags boost::regex_constants::operator ~(match_flags m1)
```

AST · строки 105–106

```
106 Возвращает static_cast<match_flags>(~static_cast<boost::int32_t>(m1))
```

<a id="sym-1741357"></a>

## boost::regex_constants::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_flags.hpp, строка 107 · function

```
match_flags & boost::regex_constants::operator &=(match_flags & m1,match_flags m2)
```

Границы Ctags · строки 107–108

```
108 Записывает в m1 значение m1&m2
108 Возвращает m1
```

<a id="sym-1741358"></a>

## boost::regex_constants::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_flags.hpp, строка 109 · function

```
match_flags & boost::regex_constants::operator |=(match_flags & m1,match_flags m2)
```

Границы Ctags · строки 109–110

```
110 Записывает в m1 значение m1|m2
110 Возвращает m1
```

<a id="sym-1741359"></a>

## boost::regex_constants::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_flags.hpp, строка 111 · function

```
match_flags & boost::regex_constants::operator ^=(match_flags & m1,match_flags m2)
```

Границы Ctags · строки 111–112

```
112 Записывает в m1 значение m1^m2
112 Возвращает m1
```

<a id="sym-1741360"></a>

## boost::match_results::match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 86 · function

```
boost::match_results::match_results(const Allocator & a=Allocator ())
```

AST · строки 86–88

```
88 Инициализирует — : m_subs(a), m_base(), m_null(), m_last_closed_paren(0), m_is_singular(true)
88 Пустое тело функции.
```

<a id="sym-1741361"></a>

## boost::match_results::match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 97 · function

```
boost::match_results::match_results(const match_results & m)
```

AST · строки 97–105

```
98 Инициализирует — : m_subs(m.m_subs), m_base(), m_null(), m_named_subs(m.m_named_subs), m_last_closed_paren(m.m_last_closed_paren), m_is_singular(m.m_is_singular)
100 Если (!m_is_singular)
102   Записывает в m_base значение m.m_base
103   Записывает в m_null значение m.m_null
```

<a id="sym-1741362"></a>

## boost::match_results::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 106 · function

```
match_results & boost::match_results::operator =(const match_results & m)
```

Границы Ctags · строки 106–118

```
108 Записывает в m_subs значение m.m_subs
109 Записывает в m_named_subs значение m.m_named_subs
110 Записывает в m_last_closed_paren значение m.m_last_closed_paren
111 Записывает в m_is_singular значение m.m_is_singular
112 Если (!m_is_singular)
114   Записывает в m_base значение m.m_base
115   Записывает в m_null значение m.m_null
117 Возвращает *this
```

<a id="sym-1741363"></a>

## boost::match_results::~match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 119 · function

```
boost::match_results::~match_results()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1741364"></a>

## boost::match_results::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 122 · function

```
size_type boost::match_results::size() const
```

AST · строки 122–123

```
123 Возвращает empty() ? 0 : m_subs.size() - 2
```

<a id="sym-1741365"></a>

## boost::match_results::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 124 · function

```
size_type boost::match_results::max_size() const
```

Возвращает результат m_subs.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–125

```
125 Возвращает m_subs.max_size()
```

<a id="sym-1741366"></a>

## boost::match_results::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 126 · function

```
bool boost::match_results::empty() const
```

AST · строки 126–127

```
127 Возвращает m_subs.size() < 2
```

<a id="sym-1741367"></a>

## boost::match_results::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 129 · function

```
difference_type boost::match_results::length(int sub=0) const
```

AST · строки 129–137

```
131 Если (m_is_singular)
132   Вызывает raise_logic_error()
133 Обновляет sub операцией += с 2
134 Если ((sub < (int)m_subs.size()) && (sub > 0))
135   Возвращает m_subs[sub].length()
136 Возвращает 0
```

<a id="sym-1741368"></a>

## boost::match_results::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 138 · function

```
difference_type boost::match_results::length(const char_type * sub) const
```

AST · строки 138–145

```
140 Если (m_is_singular)
141   Вызывает raise_logic_error()
142 Объявляет — const char_type* sub_end = sub;
143 Цикл с условием — while(*sub_end)
143   Операция — ++sub_end
144 Возвращает length(named_subexpression_index(sub, sub_end))
```

<a id="sym-1741369"></a>

## boost::match_results::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 147 · function

```
difference_type boost::match_results::length(const charT * sub) const
```

AST · строки 147–154

```
149 Если (m_is_singular)
150   Вызывает raise_logic_error()
151 Объявляет — const charT* sub_end = sub;
152 Цикл с условием — while(*sub_end)
152   Операция — ++sub_end
153 Возвращает length(named_subexpression_index(sub, sub_end))
```

<a id="sym-1741370"></a>

## boost::match_results::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 156 · function

```
difference_type boost::match_results::length(const std::basic_string<charT,Traits,A> & sub) const
```

AST · строки 156–159

```
158 Возвращает length(sub.c_str())
```

<a id="sym-1741371"></a>

## boost::match_results::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 160 · function

```
difference_type boost::match_results::position(size_type sub=0) const
```

AST · строки 160–174

```
162 Если (m_is_singular)
163   Вызывает raise_logic_error()
164 Обновляет sub операцией += с 2
165 Если (sub < m_subs.size())
167   Объявляет — const sub_match<BidiIterator>& s = m_subs[sub];
168   Если (s.matched || (sub == 2))
170     Возвращает ::boost::BOOST_REGEX_DETAIL_NS::distance((BidiIterator)(m_base), (BidiIterator)(s.first))
173 Возвращает ~static_cast<difference_type>(0)
```

<a id="sym-1741372"></a>

## boost::match_results::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 175 · function

```
difference_type boost::match_results::position(const char_type * sub) const
```

AST · строки 175–180

```
177 Объявляет — const char_type* sub_end = sub;
178 Цикл с условием — while(*sub_end)
178   Операция — ++sub_end
179 Возвращает position(named_subexpression_index(sub, sub_end))
```

<a id="sym-1741373"></a>

## boost::match_results::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 182 · function

```
difference_type boost::match_results::position(const charT * sub) const
```

AST · строки 182–187

```
184 Объявляет — const charT* sub_end = sub;
185 Цикл с условием — while(*sub_end)
185   Операция — ++sub_end
186 Возвращает position(named_subexpression_index(sub, sub_end))
```

<a id="sym-1741374"></a>

## boost::match_results::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 189 · function

```
difference_type boost::match_results::position(const std::basic_string<charT,Traits,A> & sub) const
```

AST · строки 189–192

```
191 Возвращает position(sub.c_str())
```

<a id="sym-1741375"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 193 · function

```
string_type boost::match_results::str(int sub=0) const
```

AST · строки 193–208

```
195 Если (m_is_singular)
196   Вызывает raise_logic_error()
197 Обновляет sub операцией += с 2
198 Объявляет — string_type result;
199 Если (sub < (int)m_subs.size() && (sub > 0))
201   Объявляет — const sub_match<BidiIterator>& s = m_subs[sub];
202   Если (s.matched)
204     Записывает в result значение s.str()
207 Возвращает result
```

<a id="sym-1741376"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 209 · function

```
string_type boost::match_results::str(const char_type * sub) const
```

AST · строки 209–212

```
211 Возвращает (*this)[sub].str()
```

<a id="sym-1741377"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 214 · function

```
string_type boost::match_results::str(const std::basic_string<char_type,Traits,A> & sub) const
```

AST · строки 214–217

```
216 Возвращает (*this)[sub].str()
```

<a id="sym-1741378"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 219 · function

```
string_type boost::match_results::str(const charT * sub) const
```

AST · строки 219–222

```
221 Возвращает (*this)[sub].str()
```

<a id="sym-1741379"></a>

## boost::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 224 · function

```
string_type boost::match_results::str(const std::basic_string<charT,Traits,A> & sub) const
```

AST · строки 224–227

```
226 Возвращает (*this)[sub].str()
```

<a id="sym-1741380"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 228 · function

```
const_reference boost::match_results::operator [](int sub) const
```

AST · строки 228–238

```
230 Если (m_is_singular && m_subs.empty())
231   Вызывает raise_logic_error()
232 Обновляет sub операцией += с 2
233 Если (sub < (int)m_subs.size() && (sub >= 0))
235   Возвращает m_subs[sub]
237 Возвращает m_null
```

<a id="sym-1741381"></a>

## boost::match_results::named_subexpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 242 · function

```
const_reference boost::match_results::named_subexpression(const char_type * i,const char_type * j) const
```

AST · строки 242–253

```
247 Если (m_is_singular)
248   Вызывает raise_logic_error()
249 Объявляет — BOOST_REGEX_DETAIL_NS::named_subexpressions::range_type r = m_named_subs->equal_range(i, j);
250 Цикл с условием — while((r.first != r.second) && ((*this)[r.first->index].matched == false))
251   Операция — ++r.first
252 Возвращает r.first != r.second ? (*this)[r.first->index] : m_null
```

<a id="sym-1741382"></a>

## boost::match_results::named_subexpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 255 · function

```
const_reference boost::match_results::named_subexpression(const charT * i,const charT * j) const
```

AST · строки 255–264

```
257 Вызывает BOOST_STATIC_ASSERT(sizeof(charT) <= sizeof(char_type))
258 Если (i == j)
259   Возвращает m_null
260 Объявляет — std::vector<char_type> s;
261 Цикл с условием — while(i != j)
262   Вызывает s.insert(s.end(), *i++)
263 Возвращает named_subexpression(&*s.begin(), &*s.begin() + s.size())
```

<a id="sym-1741383"></a>

## boost::match_results::named_subexpression_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 265 · function

```
int boost::match_results::named_subexpression_index(const char_type * i,const char_type * j) const
```

AST · строки 265–281

```
272 Если (m_is_singular)
273   Вызывает raise_logic_error()
274 Объявляет — BOOST_REGEX_DETAIL_NS::named_subexpressions::range_type s, r;
275 Записывает в s значение r = m_named_subs->equal_range(i, j)
276 Цикл с условием — while((r.first != r.second) && ((*this)[r.first->index].matched == false))
277   Операция — ++r.first
278 Если (r.first == r.second)
279   Записывает в r значение s
280 Возвращает r.first != r.second ? r.first->index : -20
```

<a id="sym-1741384"></a>

## boost::match_results::named_subexpression_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 283 · function

```
int boost::match_results::named_subexpression_index(const charT * i,const charT * j) const
```

AST · строки 283–292

```
285 Вызывает BOOST_STATIC_ASSERT(sizeof(charT) <= sizeof(char_type))
286 Если (i == j)
287   Возвращает -20
288 Объявляет — std::vector<char_type> s;
289 Цикл с условием — while(i != j)
290   Вызывает s.insert(s.end(), *i++)
291 Возвращает named_subexpression_index(&*s.begin(), &*s.begin() + s.size())
```

<a id="sym-1741385"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 294 · function

```
const_reference boost::match_results::operator [](const std::basic_string<char_type,Traits,A> & s) const
```

AST · строки 294–297

```
296 Возвращает named_subexpression(s.c_str(), s.c_str() + s.size())
```

<a id="sym-1741386"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 298 · function

```
const_reference boost::match_results::operator [](const char_type * p) const
```

AST · строки 298–303

```
300 Объявляет — const char_type* e = p;
301 Цикл с условием — while(*e)
301   Операция — ++e
302 Возвращает named_subexpression(p, e)
```

<a id="sym-1741387"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 306 · function

```
const_reference boost::match_results::operator [](const charT * p) const
```

AST · строки 306–315

```
308 Вызывает BOOST_STATIC_ASSERT(sizeof(charT) <= sizeof(char_type))
309 Если (*p == 0)
310   Возвращает m_null
311 Объявляет — std::vector<char_type> s;
312 Цикл с условием — while(*p)
313   Вызывает s.insert(s.end(), *p++)
314 Возвращает named_subexpression(&*s.begin(), &*s.begin() + s.size())
```

<a id="sym-1741388"></a>

## boost::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 317 · function

```
const_reference boost::match_results::operator [](const std::basic_string<charT,Traits,A> & ns) const
```

AST · строки 317–326

```
319 Вызывает BOOST_STATIC_ASSERT(sizeof(charT) <= sizeof(char_type))
320 Если (ns.empty())
321   Возвращает m_null
322 Объявляет — std::vector<char_type> s;
323 Цикл — for(unsigned i = 0; i < ns.size(); ++i)
324   Вызывает s.insert(s.end(), ns[i])
325 Возвращает named_subexpression(&*s.begin(), &*s.begin() + s.size())
```

<a id="sym-1741389"></a>

## boost::match_results::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 328 · function

```
const_reference boost::match_results::prefix() const
```

AST · строки 328–333

```
330 Если (m_is_singular)
331   Вызывает raise_logic_error()
332 Возвращает (*this)[-1]
```

<a id="sym-1741390"></a>

## boost::match_results::suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 335 · function

```
const_reference boost::match_results::suffix() const
```

AST · строки 335–340

```
337 Если (m_is_singular)
338   Вызывает raise_logic_error()
339 Возвращает (*this)[-2]
```

<a id="sym-1741391"></a>

## boost::match_results::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 341 · function

```
const_iterator boost::match_results::begin() const
```

AST · строки 341–344

```
343 Возвращает (m_subs.size() > 2) ? (m_subs.begin() + 2) : m_subs.end()
```

<a id="sym-1741392"></a>

## boost::match_results::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 345 · function

```
const_iterator boost::match_results::end() const
```

Возвращает результат m_subs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает m_subs.end()
```

<a id="sym-1741393"></a>

## boost::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 351 · function

```
OutputIterator boost::match_results::format(OutputIterator out,Functor fmt,match_flag_type flags=format_default) const
```

AST · строки 351–360

```
355 Если (m_is_singular)
356   Вызывает raise_logic_error()
357 Операция — typedef typename BOOST_REGEX_DETAIL_NS::compute_functor_type<Functor, match_results<BidiIterator, Allocator>, OutputIterator>::type F;
358 Объявляет — F func(fmt);
359 Возвращает func(*this, out, flags)
```

<a id="sym-1741394"></a>

## boost::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 362 · function

```
string_type boost::match_results::format(Functor fmt,match_flag_type flags=format_default) const
```

AST · строки 362–374

```
364 Если (m_is_singular)
365   Вызывает raise_logic_error()
366 Объявляет — std::basic_string<char_type> result;
367 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<char_type> > i(result);
369 Операция — typedef typename BOOST_REGEX_DETAIL_NS::compute_functor_type<Functor, match_results<BidiIterator, Allocator>, BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<char_type> > >::type F;
370 Объявляет — F func(fmt);
372 Вызывает func(*this, i, flags)
373 Возвращает result
```

<a id="sym-1741395"></a>

## boost::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 377 · function

```
OutputIterator boost::match_results::format(OutputIterator out,Functor fmt,match_flag_type flags,const RegexT & re) const
```

AST · строки 377–388

```
382 Если (m_is_singular)
383   Вызывает raise_logic_error()
384 Операция — typedef ::boost::regex_traits_wrapper<typename RegexT::traits_type> traits_type;
385 Операция — typedef typename BOOST_REGEX_DETAIL_NS::compute_functor_type<Functor, match_results<BidiIterator, Allocator>, OutputIterator, traits_type>::type F;
386 Объявляет — F func(fmt);
387 Возвращает func(*this, out, flags, re.get_traits())
```

<a id="sym-1741396"></a>

## boost::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 390 · function

```
string_type boost::match_results::format(Functor fmt,match_flag_type flags,const RegexT & re) const
```

AST · строки 390–405

```
394 Если (m_is_singular)
395   Вызывает raise_logic_error()
396 Операция — typedef ::boost::regex_traits_wrapper<typename RegexT::traits_type> traits_type;
397 Объявляет — std::basic_string<char_type> result;
398 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<char_type> > i(result);
400 Операция — typedef typename BOOST_REGEX_DETAIL_NS::compute_functor_type<Functor, match_results<BidiIterator, Allocator>, BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<char_type> >, traits_type >::type F;
401 Объявляет — F func(fmt);
403 Вызывает func(*this, i, flags, re.get_traits())
404 Возвращает result
```

<a id="sym-1741397"></a>

## boost::match_results::get_last_closed_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 407 · function

```
const_reference boost::match_results::get_last_closed_paren() const
```

AST · строки 407–412

```
409 Если (m_is_singular)
410   Вызывает raise_logic_error()
411 Возвращает m_last_closed_paren == 0 ? m_null : (*this)[m_last_closed_paren]
```

<a id="sym-1741398"></a>

## boost::match_results::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 414 · function

```
allocator_type boost::match_results::get_allocator() const
```

AST · строки 414–421

```
416 Ветка препроцессора — #ifndef BOOST_NO_STD_ALLOCATOR
417   Возвращает m_subs.get_allocator()
418   Ветка препроцессора — #else
419     Возвращает allocator_type()
```

<a id="sym-1741399"></a>

## boost::match_results::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 422 · function

```
void boost::match_results::swap(match_results & that)
```

AST · строки 422–446

```
424 Вызывает std::swap(m_subs, that.m_subs)
425 Вызывает std::swap(m_named_subs, that.m_named_subs)
426 Вызывает std::swap(m_last_closed_paren, that.m_last_closed_paren)
427 Если (m_is_singular)
429   Если (!that.m_is_singular)
431     Записывает в m_base значение that.m_base
432     Записывает в m_null значение that.m_null
435 Иначе
435   Если (that.m_is_singular)
437     Записывает в that.m_base значение m_base
438     Записывает в that.m_null значение m_null
440   Иначе
442     Вызывает std::swap(m_base, that.m_base)
443     Вызывает std::swap(m_null, that.m_null)
445 Вызывает std::swap(m_is_singular, that.m_is_singular)
```

<a id="sym-1741400"></a>

## boost::match_results::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 447 · function

```
bool boost::match_results::operator ==(const match_results & that) const
```

AST · строки 447–458

```
449 Если (m_is_singular)
451   Возвращает that.m_is_singular
453 Иначе
453   Если (that.m_is_singular)
455     Возвращает false
457 Возвращает (m_subs == that.m_subs) && (m_base == that.m_base) && (m_last_closed_paren == that.m_last_closed_paren)
```

<a id="sym-1741401"></a>

## boost::match_results::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 459 · function

```
bool boost::match_results::operator !=(const match_results & that) const
```

AST · строки 459–460

```
460 Возвращает !(*this == that)
```

<a id="sym-1741402"></a>

## boost::match_results::captures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 465 · function

```
const capture_sequence_type & boost::match_results::captures(int i) const
```

Границы Ctags · строки 465–470

```
467 Если (m_is_singular)
468   Вызывает raise_logic_error()
469 Возвращает (*this)[i].captures()
```

<a id="sym-1741403"></a>

## boost::match_results::set_second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 475 · function

```
void BOOST_REGEX_CALL boost::match_results::set_second(BidiIterator i)
```

AST · строки 475–486

```
477 Вызывает BOOST_REGEX_ASSERT(m_subs.size() > 2)
478 Записывает в m_subs[2].second значение i
479 Записывает в m_subs[2].matched значение true
480 Записывает в m_subs[0].first значение i
481 Записывает в m_subs[0].matched значение (m_subs[0].first != m_subs[0].second)
482 Записывает в m_null.first значение i
483 Записывает в m_null.second значение i
484 Записывает в m_null.matched значение false
485 Записывает в m_is_singular значение false
```

<a id="sym-1741404"></a>

## boost::match_results::set_second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 488 · function

```
void BOOST_REGEX_CALL boost::match_results::set_second(BidiIterator i,size_type pos,bool m=true,bool escape_k=false)
```

AST · строки 488–505

```
490 Если (pos)
491   Записывает в m_last_closed_paren значение static_cast<int>(pos)
492 Обновляет pos операцией += с 2
493 Вызывает BOOST_REGEX_ASSERT(m_subs.size() > pos)
494 Записывает в m_subs[pos].second значение i
495 Записывает в m_subs[pos].matched значение m
496 Если ((pos == 2) && !escape_k)
498   Записывает в m_subs[0].first значение i
499   Записывает в m_subs[0].matched значение (m_subs[0].first != m_subs[0].second)
500   Записывает в m_null.first значение i
501   Записывает в m_null.second значение i
502   Записывает в m_null.matched значение false
503   Записывает в m_is_singular значение false
```

<a id="sym-1741405"></a>

## boost::match_results::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 506 · function

```
void BOOST_REGEX_CALL boost::match_results::set_size(size_type n,BidiIterator i,BidiIterator j)
```

AST · строки 506–523

```
508 Объявляет — value_type v(j);
509 Объявляет — size_type len = m_subs.size();
510 Если (len > n + 2)
512   Вызывает m_subs.erase(m_subs.begin()+n+2, m_subs.end())
513   Вызывает std::fill(m_subs.begin(), m_subs.end(), v)
515 Иначе
517   Вызывает std::fill(m_subs.begin(), m_subs.end(), v)
518   Если (n+2 != len)
519     Вызывает m_subs.insert(m_subs.end(), n+2-len, v)
521 Записывает в m_subs[1].first значение i
522 Записывает в m_last_closed_paren значение 0
```

<a id="sym-1741406"></a>

## boost::match_results::set_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 524 · function

```
void BOOST_REGEX_CALL boost::match_results::set_base(BidiIterator pos)
```

Выполняет присваивание m_base из pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 524–527

```
526 Записывает в m_base значение pos
```

<a id="sym-1741407"></a>

## boost::match_results::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 528 · function

```
BidiIterator boost::match_results::base() const
```

AST · строки 528–531

```
530 Возвращает m_base
```

<a id="sym-1741408"></a>

## boost::match_results::set_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 532 · function

```
void BOOST_REGEX_CALL boost::match_results::set_first(BidiIterator i)
```

AST · строки 532–546

```
534 Вызывает BOOST_REGEX_ASSERT(m_subs.size() > 2)
536 Записывает в m_subs[1].second значение i
537 Записывает в m_subs[1].matched значение (m_subs[1].first != i)
539 Записывает в m_subs[2].first значение i
541 Цикл — for(size_type n = 3; n < m_subs.size(); ++n)
543   Записывает в m_subs[n].first значение m_subs[n].second = m_subs[0].second
544   Записывает в m_subs[n].matched значение false
```

<a id="sym-1741409"></a>

## boost::match_results::set_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 547 · function

```
void BOOST_REGEX_CALL boost::match_results::set_first(BidiIterator i,size_type pos,bool escape_k=false)
```

AST · строки 547–561

```
549 Вызывает BOOST_REGEX_ASSERT(pos+2 < m_subs.size())
550 Если (pos || escape_k)
552   Записывает в m_subs[pos+2].first значение i
553   Если (escape_k)
555     Записывает в m_subs[1].second значение i
556     Записывает в m_subs[1].matched значение (m_subs[1].first != m_subs[1].second)
559 Иначе
560   Вызывает set_first(i)
```

<a id="sym-1741410"></a>

## boost::match_results::maybe_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 562 · prototype

```
void BOOST_REGEX_CALL boost::match_results::maybe_assign(const match_results<BidiIterator,Allocator> & m)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741413)

<a id="sym-1741411"></a>

## boost::match_results::set_named_subs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 564 · function

```
void BOOST_REGEX_CALL boost::match_results::set_named_subs(boost::shared_ptr<named_sub_type> subs)
```

Выполняет присваивание m_named_subs из subs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 564–567

```
566 Записывает в m_named_subs значение subs
```

<a id="sym-1741412"></a>

## boost::match_results::raise_logic_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 573 · function

```
void boost::match_results::raise_logic_error()
```

AST · строки 573–577

```
575 Объявляет — std::logic_error e("Attempt to access an uninitialized boost::match_results<> class.");
576 Вызывает boost::throw_exception(e)
```

<a id="sym-1741413"></a>

## boost::match_results::maybe_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 589 · function

```
void BOOST_REGEX_CALL boost::match_results::maybe_assign(const match_results<BidiIterator,Allocator> & m)
```

Границы Ctags · строки 589–673

```
591 Если (m_is_singular)
593   Записывает в *this значение m
594   Завершает вызов без значения
596 Объявляет — const_iterator p1, p2;
597 Записывает в p1 значение begin()
598 Записывает в p2 значение m.begin()
609 Объявляет — BidiIterator l_end = this->suffix().second;
610 Объявляет — BidiIterator l_base = (p1->first == l_end) ? this->prefix().first : (*this)[0].first;
611 Объявляет — difference_type len1 = 0;
612 Объявляет — difference_type len2 = 0;
613 Объявляет — difference_type base1 = 0;
614 Объявляет — difference_type base2 = 0;
615 Объявляет — std::size_t i;
616 Цикл — for(i = 0; i < size(); ++i, ++p1, ++p2)
625   Если (p1->first == l_end)
627     Если (p2->first != l_end)
631       Записывает в base1 значение 1
632       Записывает в base2 значение 0
633       Выходит из ближайшего цикла или switch — break;
635     Иначе
639       Если ((p1->matched == false) && (p2->matched == true))
640         Выходит из ближайшего цикла или switch — break;
641       Если ((p1->matched == true) && (p2->matched == false))
642         Завершает вызов без значения
643       Переходит к следующей итерации — continue;
646   Иначе
646     Если (p2->first == l_end)
649       Завершает вызов без значения
651   Записывает в base1 значение ::boost::BOOST_REGEX_DETAIL_NS::distance(l_base, p1->first)
652   Записывает в base2 значение ::boost::BOOST_REGEX_DETAIL_NS::distance(l_base, p2->first)
653   Вызывает BOOST_REGEX_ASSERT(base1 >= 0)
654   Вызывает BOOST_REGEX_ASSERT(base2 >= 0)
655   Если (base1 < base2)
655     Завершает вызов без значения
656   Если (base2 < base1)
656     Выходит из ближайшего цикла или switch — break;
658   Записывает в len1 значение ::boost::BOOST_REGEX_DETAIL_NS::distance((BidiIterator)p1->first, (BidiIterator)p1->second)
659   Записывает в len2 значение ::boost::BOOST_REGEX_DETAIL_NS::distance((BidiIterator)p2->first, (BidiIterator)p2->second)
660   Вызывает BOOST_REGEX_ASSERT(len1 >= 0)
661   Вызывает BOOST_REGEX_ASSERT(len2 >= 0)
662   Если ((len1 != len2) || ((p1->matched == false) && (p2->matched == true)))
663     Выходит из ближайшего цикла или switch — break;
664   Если ((p1->matched == true) && (p2->matched == false))
665     Завершает вызов без значения
667 Если (i == size())
668   Завершает вызов без значения
669 Если (base2 < base1)
670   Записывает в *this значение m
671 Иначе
671   Если ((len2 > len1) || ((p1->matched == false) && (p2->matched == true)) )
672     Записывает в *this значение m
```

<a id="sym-1741414"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 676 · function

```
void boost::swap(match_results<BidiIterator,Allocator> & a,match_results<BidiIterator,Allocator> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает a.swap(b)
```

<a id="sym-1741415"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 684 · function

```
std::basic_ostream<charT,traits> & boost::operator <<(std::basic_ostream<charT,traits> & os,const match_results<BidiIterator,Allocator> & s)
```

AST · строки 684–688

```
687 Возвращает (os << s.str())
```

<a id="sym-1741416"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/match_results.hpp, строка 691 · function

```
std::ostream & boost::operator <<(std::ostream & os,const match_results<BidiIterator,Allocator> & s)
```

Границы Ctags · строки 691–695

```
694 Возвращает (os << s.str())
```

<a id="sym-1741417"></a>

## boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::~mem_block_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/mem_block_cache.hpp, строка 46 · function

```
boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::~mem_block_cache()
```

AST · строки 46–51

```
48 Цикл — for (size_t i = 0;i < BOOST_REGEX_MAX_CACHE_BLOCKS; ++i)
49   Если (cache[i].load())
49     Вызывает ::operator delete(cache[i].load())
```

<a id="sym-1741418"></a>

## boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/mem_block_cache.hpp, строка 52 · function

```
void * boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::get()
```

AST · строки 52–61

```
54 Цикл — for (size_t i = 0;i < BOOST_REGEX_MAX_CACHE_BLOCKS; ++i)
55   Объявляет — void* p = cache[i].load();
56   Если (p != NULL)
57     Если (cache[i].compare_exchange_strong(p, NULL))
57       Возвращает p
60 Возвращает ::operator new(BOOST_REGEX_BLOCKSIZE)
```

<a id="sym-1741419"></a>

## boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/mem_block_cache.hpp, строка 62 · function

```
void boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::put(void * ptr)
```

AST · строки 62–71

```
64 Цикл — for (size_t i = 0;i < BOOST_REGEX_MAX_CACHE_BLOCKS; ++i)
65   Объявляет — void* p = cache[i].load();
66   Если (p == NULL)
67     Если (cache[i].compare_exchange_strong(p, ptr))
67       Завершает вызов без значения
70 Вызывает ::operator delete(ptr)
```

<a id="sym-1741420"></a>

## boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/mem_block_cache.hpp, строка 73 · function

```
mem_block_cache & boost::BOOST_REGEX_DETAIL_NS::mem_block_cache::instance()
```

Границы Ctags · строки 73–77

```
75 Объявляет — static mem_block_cache block_cache = { { {nullptr} } };
76 Возвращает block_cache
```

<a id="sym-1741421"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_mem_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/mem_block_cache.hpp, строка 152 · function

```
void * BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::get_mem_block()
```

AST · строки 152–155

```
154 Возвращает ::operator new(BOOST_REGEX_BLOCKSIZE)
```

<a id="sym-1741422"></a>

## boost::BOOST_REGEX_DETAIL_NS::put_mem_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/mem_block_cache.hpp, строка 157 · function

```
void BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::put_mem_block(void * p)
```

AST · строки 157–160

```
159 Вызывает ::operator delete(p)
```

<a id="sym-1741423"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_mem_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/mem_block_cache.hpp, строка 164 · function

```
void * BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::get_mem_block()
```

AST · строки 164–167

```
166 Возвращает mem_block_cache::instance().get()
```

<a id="sym-1741424"></a>

## boost::BOOST_REGEX_DETAIL_NS::put_mem_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/mem_block_cache.hpp, строка 169 · function

```
void BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::put_mem_block(void * p)
```

AST · строки 169–172

```
171 Вызывает mem_block_cache::instance().put(p)
```

<a id="sym-1741425"></a>

## boost::object_cache::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/object_cache.hpp, строка 44 · prototype

```
boost::shared_ptr<Object const> boost::object_cache::get(const Key & k,size_type l_max_cache_size)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741427)

<a id="sym-1741426"></a>

## boost::object_cache::do_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/object_cache.hpp, строка 47 · prototype

```
boost::shared_ptr<Object const> boost::object_cache::do_get(const Key & k,size_type l_max_cache_size)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741428)

<a id="sym-1741427"></a>

## boost::object_cache::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/object_cache.hpp, строка 65 · function

```
boost::shared_ptr<Object const> boost::object_cache::get(const Key & k,size_type l_max_cache_size)
```

AST · строки 65–85

```
67 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
68   Объявляет — static boost::static_mutex mut = BOOST_STATIC_MUTEX_INIT;
69   Объявляет — boost::static_mutex::scoped_lock l(mut);
70   Если (l)
72     Возвращает do_get(k, l_max_cache_size)
78   Вызывает ::boost::throw_exception(std::runtime_error("Error in thread safety code: could not acquire a lock"))
79   Ветка препроцессора — #if defined(BOOST_NO_UNREACHABLE_RETURN_DETECTION) || defined(BOOST_NO_EXCEPTIONS)
80     Возвращает boost::shared_ptr<Object>()
82   Ветка препроцессора — #else
83     Возвращает do_get(k, l_max_cache_size)
```

<a id="sym-1741428"></a>

## boost::object_cache::do_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/object_cache.hpp, строка 91 · function

```
boost::shared_ptr<Object const> boost::object_cache::do_get(const Key & k,size_type l_max_cache_size)
```

AST · строки 91–167

```
93 Операция — typedef typename object_cache<Key, Object>::data object_data;
94 Операция — typedef typename map_type::size_type map_size_type;
95 Объявляет — static object_data s_data;
100 Объявляет — map_iterator mpos = s_data.index.find(k);
101 Если (mpos != s_data.index.end())
107   Если (--(s_data.cont.end()) != mpos->second)
110     Объявляет — list_type temp;
111     Вызывает temp.splice(temp.end(), s_data.cont, mpos->second)
113     Вызывает s_data.cont.splice(s_data.cont.end(), temp, temp.begin())
114     Вызывает BOOST_REGEX_ASSERT(*(s_data.cont.back().second) == k)
116     Записывает в mpos->second значение --(s_data.cont.end())
117     Вызывает BOOST_REGEX_ASSERT(&(mpos->first) == mpos->second->second)
118     Вызывает BOOST_REGEX_ASSERT(&(mpos->first) == s_data.cont.back().second)
120   Возвращает s_data.cont.back().first
126 Объявляет — boost::shared_ptr<Object const> result(new Object(k));
130 Вызывает s_data.cont.push_back(value_type(result, static_cast<Key const*>(0)))
131 Вызывает s_data.index.insert(std::make_pair(k, --(s_data.cont.end())))
132 Записывает в s_data.cont.back().second значение &(s_data.index.find(k)->first)
133 Объявляет — map_size_type s = s_data.index.size();
134 Вызывает BOOST_REGEX_ASSERT(s_data.index[k]->first.get() == result.get())
135 Вызывает BOOST_REGEX_ASSERT(&(s_data.index.find(k)->first) == s_data.cont.back().second)
136 Вызывает BOOST_REGEX_ASSERT(s_data.index.find(k)->first == k)
137 Если (s > l_max_cache_size)
144   Объявляет — list_iterator pos = s_data.cont.begin();
145   Объявляет — list_iterator last = s_data.cont.end();
146   Цикл с условием — while((pos != last) && (s > l_max_cache_size))
148     Если (pos->first.unique())
150       Объявляет — list_iterator condemmed(pos);
151       Операция — ++pos
154       Вызывает BOOST_REGEX_ASSERT(s_data.index.find(*(condemmed->second)) != s_data.index.end())
155       Вызывает s_data.index.erase(*(condemmed->second))
156       Вызывает s_data.cont.erase(condemmed)
157       Операция — --s
159     Иначе
160       Операция — ++pos
162   Вызывает BOOST_REGEX_ASSERT(s_data.index[k]->first.get() == result.get())
163   Вызывает BOOST_REGEX_ASSERT(&(s_data.index.find(k)->first) == s_data.cont.back().second)
164   Вызывает BOOST_REGEX_ASSERT(s_data.index.find(k)->first == k)
166 Возвращает result
```

<a id="sym-1741429"></a>

## boost::regex_error::regex_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/pattern_except.hpp, строка 54 · function

```
boost::regex_error::regex_error(const std::string & s,regex_constants::error_type err=regex_constants::error_unknown,std::ptrdiff_t pos=0)
```

AST · строки 54–59

```
55 Инициализирует — : std::runtime_error(s) , m_error_code(err) , m_position(pos)
58 Пустое тело функции.
```

<a id="sym-1741430"></a>

## boost::regex_error::regex_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/pattern_except.hpp, строка 60 · function

```
boost::regex_error::regex_error(regex_constants::error_type err)
```

AST · строки 60–65

```
61 Инициализирует — : std::runtime_error(::boost::BOOST_REGEX_DETAIL_NS::get_default_error_string(err)) , m_error_code(err) , m_position(0)
64 Пустое тело функции.
```

<a id="sym-1741431"></a>

## boost::regex_error::~regex_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/pattern_except.hpp, строка 66 · function

```
boost::regex_error::~regex_error()
```

Границы Ctags · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1741432"></a>

## boost::regex_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/pattern_except.hpp, строка 67 · function

```
regex_constants::error_type boost::regex_error::code() const
```

AST · строки 67–68

```
68 Возвращает m_error_code
```

<a id="sym-1741433"></a>

## boost::regex_error::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/pattern_except.hpp, строка 69 · function

```
std::ptrdiff_t boost::regex_error::position() const
```

AST · строки 69–70

```
70 Возвращает m_position
```

<a id="sym-1741434"></a>

## boost::regex_error::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/pattern_except.hpp, строка 71 · function

```
void boost::regex_error::raise() const
```

AST · строки 71–80

```
73 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
74   Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
75     Вызывает ::boost::throw_exception(*this)
76     Ветка препроцессора — #else
77       Выбрасывает исключение — throw* this;
```

<a id="sym-1741435"></a>

## boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/pattern_except.hpp, строка 92 · function

```
void boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(const E & ex)
```

AST · строки 92–99

```
94 Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
95   Вызывает ::boost::throw_exception(ex)
96   Ветка препроцессора — #else
97     Выбрасывает исключение — throw ex;
```

<a id="sym-1741436"></a>

## boost::BOOST_REGEX_DETAIL_NS::raise_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/pattern_except.hpp, строка 102 · function

```
void boost::BOOST_REGEX_DETAIL_NS::raise_error(const traits & t,regex_constants::error_type code)
```

AST · строки 102–107

```
104 Операция — (void)t
105 Объявляет — regex_error e(t.error_string(code), code, 0);
106 Вызывает ::boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(e)
```

<a id="sym-1741437"></a>

## boost::BOOST_REGEX_DETAIL_NS::verify_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 48 · function

```
void BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::verify_options(boost::regex_constants::syntax_option_type,match_flag_type mf)
```

AST · строки 48–58

```
53 Если ((mf & match_extra) && (mf & match_posix))
55   Объявляет — std::logic_error msg("Usage Error: Can't mix regular expression captures with POSIX matching rules");
56   Вызывает throw_exception(msg)
```

<a id="sym-1741438"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 63 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(charT c,const unsigned char * map,unsigned char mask)
```

AST · строки 63–66

```
65 Возвращает ((c < static_cast<charT>(0)) ? true : ((c >= static_cast<charT>(1 << CHAR_BIT)) ? true : map[c] & mask))
```

<a id="sym-1741439"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 67 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(char c,const unsigned char * map,unsigned char mask)
```

AST · строки 67–70

```
69 Возвращает map[(unsigned char)c] & mask
```

<a id="sym-1741440"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 71 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(signed char c,const unsigned char * map,unsigned char mask)
```

AST · строки 71–74

```
73 Возвращает map[(unsigned char)c] & mask
```

<a id="sym-1741441"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 75 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(unsigned char c,const unsigned char * map,unsigned char mask)
```

AST · строки 75–78

```
77 Возвращает map[c] & mask
```

<a id="sym-1741442"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 79 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(unsigned short c,const unsigned char * map,unsigned char mask)
```

AST · строки 79–82

```
81 Возвращает ((c >= (1 << CHAR_BIT)) ? true : map[c] & mask)
```

<a id="sym-1741443"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 85 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(wchar_t c,const unsigned char * map,unsigned char mask)
```

AST · строки 85–88

```
87 Возвращает ((c >= static_cast<wchar_t>(1u << CHAR_BIT)) ? true : map[c] & mask)
```

<a id="sym-1741444"></a>

## boost::BOOST_REGEX_DETAIL_NS::can_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 92 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::can_start(unsigned int c,const unsigned char * map,unsigned char mask)
```

AST · строки 92–95

```
94 Возвращает (((c >= static_cast<unsigned int>(1u << CHAR_BIT)) ? true : map[c] & mask))
```

<a id="sym-1741445"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 109 · function

```
int boost::BOOST_REGEX_DETAIL_NS::string_compare(const std::basic_string<C,T,A> & s,const C * p)
```

AST · строки 109–117

```
111 Если (0 == *p)
113   Если (s.empty() || ((s.size() == 1) && (s[0] == 0)))
114     Возвращает 0
116 Возвращает s.compare(p)
```

<a id="sym-1741446"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 120 · function

```
int boost::BOOST_REGEX_DETAIL_NS::string_compare(const std::basic_string<C,T,A> & s,const C * p)
```

AST · строки 120–128

```
122 Если (0 == *p)
124   Если (s.empty() || ((s.size() == 1) && (s[0] == 0)))
125     Возвращает 0
127 Возвращает s.compare(p)
```

<a id="sym-1741447"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 129 · function

```
int boost::BOOST_REGEX_DETAIL_NS::string_compare(const std::string & s,const char * p)
```

AST · строки 129–130

```
130 Возвращает std::strcmp(s.c_str(), p)
```

<a id="sym-1741448"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 132 · function

```
int boost::BOOST_REGEX_DETAIL_NS::string_compare(const std::wstring & s,const wchar_t * p)
```

AST · строки 132–133

```
133 Возвращает std::wcscmp(s.c_str(), p)
```

<a id="sym-1741449"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 137 · function

```
int boost::BOOST_REGEX_DETAIL_NS::string_compare(const Seq & s,const C * p)
```

AST · строки 137–145

```
139 Объявляет — std::size_t i = 0;
140 Цикл с условием — while((i < s.size()) && (p[i] == s[i]))
142   Операция — ++i
144 Возвращает (i == s.size()) ? -(int)p[i] : (int)s[i] - (int)p[i]
```

<a id="sym-1741450"></a>

## boost::BOOST_REGEX_DETAIL_NS::re_skip_past_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 149 · function

```
const charT * boost::BOOST_REGEX_DETAIL_NS::re_skip_past_null(const charT * p)
```

AST · строки 149–153

```
151 Цикл с условием — while (*p != static_cast<charT>(0))
151   Операция — ++p
152 Возвращает ++p
```

<a id="sym-1741451"></a>

## boost::BOOST_REGEX_DETAIL_NS::re_is_set_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 156 · function

```
iterator BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::re_is_set_member(iterator next,iterator last,const re_set_long<char_classT> * set_,const regex_data<charT,traits_type> & e,bool icase)
```

AST · строки 156–265

```
161 Объявляет — const charT* p = reinterpret_cast<const charT*>(set_+1);
162 Объявляет — iterator ptr;
163 Объявляет — unsigned int i;
166 Если (next == last)
166   Возвращает next
168 Операция — typedef typename traits_type::string_type traits_string_type;
169 Объявляет — const ::boost::regex_traits_wrapper<traits_type>& traits_inst = *(e.m_ptraits);
173 Операция — (void)traits_inst
177 Цикл — for(i = 0; i < set_->csingles; ++i)
179   Записывает в ptr значение next
180   Если (*p == static_cast<charT>(0))
183     Если (traits_inst.translate(*ptr, icase))
185       Операция — ++p
186       Переходит к следующей итерации — continue;
188     Возвращает set_->isnot ? next : (ptr == next) ? ++next : ptr
190   Иначе
192     Цикл с условием — while(*p && (ptr != last))
194       Если (traits_inst.translate(*ptr, icase) != *p)
195         Выходит из ближайшего цикла или switch — break;
196       Операция — ++p
197       Операция — ++ptr
200     Если (*p == static_cast<charT>(0))
201       Возвращает set_->isnot ? next : (ptr == next) ? ++next : ptr
203     Записывает в p значение re_skip_past_null(p)
207 Объявляет — charT col = traits_inst.translate(*next, icase);
210 Если (set_->cranges || set_->cequivalents)
212   Объявляет — traits_string_type s1;
215   Если (set_->cranges)
217     Если ((e.m_flags & regex_constants::collate) == 0)
218       Вызывает s1.assign(1, col)
219     Иначе
221       Объявляет — charT a[2] = { col, charT(0), };
222       Записывает в s1 значение traits_inst.transform(a, a + 1)
224     Цикл — for(i = 0; i < set_->cranges; ++i)
226       Если (STR_COMP(s1, p) >= 0)
228         Тело цикла — do
228           Операция — ++p
228         Условие продолжения — (*p)
229         Операция — ++p
230         Если (STR_COMP(s1, p) <= 0)
231           Возвращает set_->isnot ? next : ++next
233       Иначе
236         Тело цикла — do
236           Операция — ++p
236         Условие продолжения — (*p)
237         Операция — ++p
240       Тело цикла — do
240         Операция — ++p
240       Условие продолжения — (*p)
241       Операция — ++p
246   Если (set_->cequivalents)
248     Объявляет — charT a[2] = { col, charT(0), };
249     Записывает в s1 значение traits_inst.transform_primary(a, a +1)
250     Цикл — for(i = 0; i < set_->cequivalents; ++i)
252       Если (STR_COMP(s1, p) == 0)
253         Возвращает set_->isnot ? next : ++next
255       Тело цикла — do
255         Операция — ++p
255       Условие продолжения — (*p)
256       Операция — ++p
260 Если (traits_inst.isctype(col, set_->cclasses) == true)
261   Возвращает set_->isnot ? next : ++next
262 Если ((set_->cnclasses != 0) && (traits_inst.isctype(col, set_->cnclasses) == false))
263   Возвращает set_->isnot ? next : ++next
264 Возвращает set_->isnot ? ++next : next
```

<a id="sym-1741452"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::unwind_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 276 · function

```
repeater_count * boost::BOOST_REGEX_DETAIL_NS::repeater_count::unwind_until(int n,repeater_count * p,int current_recursion_id)
```

AST · строки 276–292

```
278 Цикл с условием — while(p && (p->state_id != n))
280   Если (-2 - current_recursion_id == p->state_id)
281     Возвращает 0
282   Записывает в p значение p->next
283   Если (p && (p->state_id < 0))
285     Записывает в p значение unwind_until(p->state_id, p, current_recursion_id)
286     Если (!p)
287       Возвращает p
288     Записывает в p значение p->next
291 Возвращает p
```

<a id="sym-1741453"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 294 · function

```
boost::BOOST_REGEX_DETAIL_NS::repeater_count::repeater_count(repeater_count ** s)
```

AST · строки 294–294

```
294 Инициализирует — : stack(s), next(0), state_id(-1), count(0), start_pos()
294 Пустое тело функции.
```

<a id="sym-1741454"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 296 · function

```
boost::BOOST_REGEX_DETAIL_NS::repeater_count::repeater_count(int i,repeater_count ** s,BidiIterator start,int current_recursion_id)
```

AST · строки 296–317

```
297 Инициализирует — : start_pos(start)
299 Записывает в state_id значение i
300 Записывает в stack значение s
301 Записывает в next значение *stack
302 Записывает в *stack значение this
303 Если ((state_id > next->state_id) && (next->state_id >= 0))
304   Записывает в count значение 0
305 Иначе
307   Объявляет — repeater_count* p = next;
308   Записывает в p значение unwind_until(state_id, p, current_recursion_id)
309   Если (p)
311     Записывает в count значение p->count
312     Записывает в start_pos значение p->start_pos
314   Иначе
315     Записывает в count значение 0
```

<a id="sym-1741455"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::~repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 318 · function

```
boost::BOOST_REGEX_DETAIL_NS::repeater_count::~repeater_count()
```

AST · строки 318–322

```
320 Если (next)
321   Записывает в *stack значение next
```

<a id="sym-1741456"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::get_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 323 · function

```
std::size_t boost::BOOST_REGEX_DETAIL_NS::repeater_count::get_count()
```

AST · строки 323–323

```
323 Возвращает count
```

<a id="sym-1741457"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 324 · function

```
int boost::BOOST_REGEX_DETAIL_NS::repeater_count::get_id()
```

AST · строки 324–324

```
324 Возвращает state_id
```

<a id="sym-1741458"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 325 · function

```
std::size_t boost::BOOST_REGEX_DETAIL_NS::repeater_count::operator ++()
```

AST · строки 325–325

```
325 Возвращает ++count
```

<a id="sym-1741459"></a>

## boost::BOOST_REGEX_DETAIL_NS::repeater_count::check_null_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 326 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::repeater_count::check_null_repeat(const BidiIterator & pos,std::size_t max)
```

AST · строки 326–337

```
331 Объявляет — bool result = (count == 0) ? false : (pos == start_pos);
332 Если (result)
333   Записывает в count значение max
334 Иначе
335   Записывает в start_pos значение pos
336 Возвращает result
```

<a id="sym-1741460"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::perl_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 394 · function

```
boost::BOOST_REGEX_DETAIL_NS::perl_matcher::perl_matcher(BidiIterator first,BidiIterator end,match_results<BidiIterator,Allocator> & what,const basic_regex<char_type,traits> & e,match_flag_type f,BidiIterator l_base)
```

AST · строки 394–407

```
399 Инициализирует — : m_result(what), base(first), last(end), position(first), backstop(l_base), re(e), traits_inst(e.get_traits()), m_independent(false), next_count(&rep_obj), rep_obj(&next_count) #ifdef BOOST_REGEX_NON_RECURSIVE , m_recursions(0)
406 Вызывает construct_init(e, f)
```

<a id="sym-1741461"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 409 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741554) · [вариант 2](symbols-1743.md#sym-1742927)

<a id="sym-1741462"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 410 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741556) · [вариант 2](symbols-1743.md#sym-1742929)

<a id="sym-1741463"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::setf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 412 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::setf(match_flag_type f)
```

AST · строки 412–413

```
413 Обновляет m_match_flags операцией |= с f
```

<a id="sym-1741464"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unsetf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 414 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unsetf(match_flag_type f)
```

AST · строки 414–415

```
415 Обновляет m_match_flags операцией &= с ~f
```

<a id="sym-1741465"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::construct_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 418 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::construct_init(const basic_regex<char_type,traits> & e,match_flag_type f)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741550) · [вариант 2](symbols-1743.md#sym-1742924)

Употребления имени в той же области · [строка 406](symbols-1742.md#sym-1741460) · [строка 367](symbols-1743.md#sym-1742836)

<a id="sym-1741466"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 420 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_imp()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741557) · [вариант 2](symbols-1743.md#sym-1742930)

Употребления имени в той же области · [строка 255](symbols-1742.md#sym-1741556) · [строка 216](symbols-1743.md#sym-1742929)

<a id="sym-1741467"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 421 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_imp()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741555) · [вариант 2](symbols-1743.md#sym-1742928)

Употребления имени в той же области · [строка 205](symbols-1742.md#sym-1741554) · [строка 172](symbols-1743.md#sym-1742927)

<a id="sym-1741468"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::protected_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 424 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::protected_call(protected_proc_type)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741553)

<a id="sym-1741469"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 426 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count(std::random_access_iterator_tag *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741551) · [вариант 2](symbols-1743.md#sym-1742925)

Употребления имени в той же области · [строка 68](symbols-1742.md#sym-1741550) · [строка 56](symbols-1743.md#sym-1742924)

<a id="sym-1741470"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 427 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count(void *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741552) · [вариант 2](symbols-1743.md#sym-1742926)

Употребления имени в той же области · [строка 68](symbols-1742.md#sym-1741550) · [строка 56](symbols-1743.md#sym-1742924)

<a id="sym-1741471"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 428 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_prefix()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741558) · [вариант 2](symbols-1743.md#sym-1742931)

Употребления имени в той же области · [строка 852](symbols-1742.md#sym-1741580) · [строка 941](symbols-1742.md#sym-1741583) · [строка 1001](symbols-1742.md#sym-1741584) · [строка 813](symbols-1743.md#sym-1742953)

<a id="sym-1741472"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 429 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741600) · [вариант 2](symbols-1742.md#sym-1741651) · [вариант 3](symbols-1743.md#sym-1742973)

Употребления имени в той же области · [строка 348](symbols-1742.md#sym-1741558) · [строка 361](symbols-1742.md#sym-1741654) · [строка 306](symbols-1743.md#sym-1742931)

<a id="sym-1741473"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 432 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741612) · [вариант 2](symbols-1742.md#sym-1741652) · [вариант 3](symbols-1743.md#sym-1742985)

Комментарий исходника

```
match procs, stored in s_match_vtable:
```

<a id="sym-1741474"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 433 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741621) · [вариант 2](symbols-1742.md#sym-1741662) · [вариант 3](symbols-1743.md#sym-1742994)

Употребления имени в той же области · [строка 1190](symbols-1742.md#sym-1741625) · [строка 1083](symbols-1742.md#sym-1741667) · [строка 1181](symbols-1743.md#sym-1742998)

<a id="sym-1741475"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 434 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_literal()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741559) · [вариант 2](symbols-1743.md#sym-1742932)

<a id="sym-1741476"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 435 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_start_line()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741560) · [вариант 2](symbols-1743.md#sym-1742933)

<a id="sym-1741477"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_end_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 436 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_end_line()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741561) · [вариант 2](symbols-1743.md#sym-1742934)

<a id="sym-1741478"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_wild

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 437 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_wild()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741562) · [вариант 2](symbols-1743.md#sym-1742935)

<a id="sym-1741479"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 438 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741622) · [вариант 2](symbols-1742.md#sym-1741663) · [вариант 3](symbols-1743.md#sym-1742995)

<a id="sym-1741480"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 439 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_boundary()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741563) · [вариант 2](symbols-1743.md#sym-1742936)

<a id="sym-1741481"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_within_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 440 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_within_word()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741564) · [вариант 2](symbols-1743.md#sym-1742937)

<a id="sym-1741482"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 441 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_start()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741565) · [вариант 2](symbols-1743.md#sym-1742938)

<a id="sym-1741483"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 442 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_end()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741566) · [вариант 2](symbols-1743.md#sym-1742939)

<a id="sym-1741484"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 443 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_start()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741567) · [вариант 2](symbols-1743.md#sym-1742940)

<a id="sym-1741485"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 444 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_end()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741568) · [вариант 2](symbols-1743.md#sym-1742941)

<a id="sym-1741486"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 445 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backref()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741569) · [вариант 2](symbols-1743.md#sym-1742942)

<a id="sym-1741487"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 446 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741570) · [вариант 2](symbols-1743.md#sym-1742943)

<a id="sym-1741488"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 447 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741571) · [вариант 2](symbols-1743.md#sym-1742944)

<a id="sym-1741489"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_jump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 448 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_jump()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741572) · [вариант 2](symbols-1743.md#sym-1742945)

<a id="sym-1741490"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 449 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741613) · [вариант 2](symbols-1742.md#sym-1741653) · [вариант 3](symbols-1743.md#sym-1742986)

<a id="sym-1741491"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 450 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741614) · [вариант 2](symbols-1742.md#sym-1741654) · [вариант 3](symbols-1743.md#sym-1742987)

<a id="sym-1741492"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 451 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_combining()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741573) · [вариант 2](symbols-1743.md#sym-1742946)

<a id="sym-1741493"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_soft_buffer_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 452 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_soft_buffer_end()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741574) · [вариант 2](symbols-1743.md#sym-1742947)

<a id="sym-1741494"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_restart_continue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 453 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_restart_continue()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741575) · [вариант 2](symbols-1743.md#sym-1742948)

<a id="sym-1741495"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 454 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741619) · [вариант 2](symbols-1742.md#sym-1741659) · [вариант 3](symbols-1743.md#sym-1742992)

<a id="sym-1741496"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 455 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741618) · [вариант 2](symbols-1742.md#sym-1741658) · [вариант 3](symbols-1743.md#sym-1742991)

<a id="sym-1741497"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 456 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741617) · [вариант 2](symbols-1742.md#sym-1741657) · [вариант 3](symbols-1743.md#sym-1742990)

<a id="sym-1741498"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 457 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741616) · [вариант 2](symbols-1742.md#sym-1741656) · [вариант 3](symbols-1743.md#sym-1742989)

<a id="sym-1741499"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 458 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741615) · [вариант 2](symbols-1742.md#sym-1741655) · [вариант 3](symbols-1743.md#sym-1742988)

Употребления имени в той же области · [строка 751](symbols-1742.md#sym-1741616) · [строка 488](symbols-1742.md#sym-1741656) · [строка 742](symbols-1743.md#sym-1742989)

<a id="sym-1741500"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 459 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_dispatch()
```

AST · строки 459–462

```
461 Возвращает ::boost::is_random_access_iterator<BidiIterator>::value ? match_dot_repeat_fast() : match_dot_repeat_slow()
```

<a id="sym-1741501"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backstep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 463 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backstep()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741576) · [вариант 2](symbols-1743.md#sym-1742949)

<a id="sym-1741502"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_assert_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 464 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_assert_backref()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741577) · [вариант 2](symbols-1743.md#sym-1742950)

<a id="sym-1741503"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 465 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741611) · [вариант 2](symbols-1742.md#sym-1741666) · [вариант 3](symbols-1743.md#sym-1742984)

<a id="sym-1741504"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::backtrack_till_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 467 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::backtrack_till_match(std::size_t count)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741660)

<a id="sym-1741505"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 469 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741620) · [вариант 2](symbols-1742.md#sym-1741661) · [вариант 3](symbols-1743.md#sym-1742993)

<a id="sym-1741506"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 470 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_fail()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741578) · [вариант 2](symbols-1743.md#sym-1742951)

<a id="sym-1741507"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 471 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_accept()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741579) · [вариант 2](symbols-1743.md#sym-1742952)

<a id="sym-1741508"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 472 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741623) · [вариант 2](symbols-1742.md#sym-1741664) · [вариант 3](symbols-1743.md#sym-1742996)

<a id="sym-1741509"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 473 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741624) · [вариант 2](symbols-1742.md#sym-1741665) · [вариант 3](symbols-1743.md#sym-1742997)

<a id="sym-1741510"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 474 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren(int index,bool match=true)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741625) · [вариант 2](symbols-1742.md#sym-1741667) · [вариант 3](symbols-1743.md#sym-1742998)

Употребления имени в той же области · [строка 827](symbols-1742.md#sym-1741579) · [строка 788](symbols-1743.md#sym-1742952)

<a id="sym-1741511"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 477 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_any()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741580) · [вариант 2](symbols-1743.md#sym-1742953)

Комментарий исходника

```
find procs stored in s_find_vtable:
```

<a id="sym-1741512"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 478 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_word()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741581) · [вариант 2](symbols-1743.md#sym-1742954)

<a id="sym-1741513"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 479 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_line()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741582) · [вариант 2](symbols-1743.md#sym-1742955)

<a id="sym-1741514"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 480 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_buf()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741583) · [вариант 2](symbols-1743.md#sym-1742956)

<a id="sym-1741515"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 481 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_lit()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741584) · [вариант 2](symbols-1743.md#sym-1742957)

<a id="sym-1741516"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::extend_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 544 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::extend_stack()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741601) · [вариант 2](symbols-1743.md#sym-1742974)

Употребления имени в той же области · [строка 256](symbols-1742.md#sym-1741602) · [строка 272](symbols-1742.md#sym-1741603) · [строка 287](symbols-1742.md#sym-1741604) · [строка 302](symbols-1742.md#sym-1741605)

<a id="sym-1741517"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 545 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741626) · [вариант 2](symbols-1743.md#sym-1742999)

Употребления имени в той же области · [строка 1202](symbols-1742.md#sym-1741625) · [строка 1868](symbols-1742.md#sym-1741647) · [строка 421](symbols-1743.md#sym-1742985) · [строка 1193](symbols-1743.md#sym-1742998)

<a id="sym-1741518"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 546 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_end(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741627) · [вариант 2](symbols-1743.md#sym-1743000)

<a id="sym-1741519"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 547 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_paren(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741629) · [вариант 2](symbols-1744.md#sym-1743002)

<a id="sym-1741520"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_stopper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 548 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_stopper(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741630) · [вариант 2](symbols-1744.md#sym-1743003)

<a id="sym-1741521"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 549 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_assertion(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741631) · [вариант 2](symbols-1744.md#sym-1743004)

<a id="sym-1741522"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 550 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_alt(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741632) · [вариант 2](symbols-1744.md#sym-1743005)

<a id="sym-1741523"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_repeater_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 551 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_repeater_counter(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741633) · [вариант 2](symbols-1744.md#sym-1743006)

<a id="sym-1741524"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_extra_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 552 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_extra_block(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741634) · [вариант 2](symbols-1744.md#sym-1743007)

<a id="sym-1741525"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_greedy_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 553 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_greedy_single_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741636) · [вариант 2](symbols-1744.md#sym-1743009)

<a id="sym-1741526"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_slow_dot_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 554 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_slow_dot_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741637) · [вариант 2](symbols-1744.md#sym-1743010)

<a id="sym-1741527"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_fast_dot_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 555 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_fast_dot_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741638) · [вариант 2](symbols-1744.md#sym-1743011)

<a id="sym-1741528"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_char_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 556 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_char_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741639) · [вариант 2](symbols-1744.md#sym-1743012)

<a id="sym-1741529"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_short_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 557 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_short_set_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741640) · [вариант 2](symbols-1744.md#sym-1743013)

<a id="sym-1741530"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_long_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 558 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_long_set_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741641) · [вариант 2](symbols-1744.md#sym-1743014)

<a id="sym-1741531"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_non_greedy_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 559 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_non_greedy_repeat(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741642) · [вариант 2](symbols-1744.md#sym-1743015)

<a id="sym-1741532"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 560 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741643) · [вариант 2](symbols-1744.md#sym-1743016)

<a id="sym-1741533"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 561 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_pop(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741644) · [вариант 2](symbols-1744.md#sym-1743017)

<a id="sym-1741534"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 562 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_commit(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741646) · [вариант 2](symbols-1744.md#sym-1743019)

<a id="sym-1741535"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 563 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_then(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741647) · [вариант 2](symbols-1744.md#sym-1743020)

<a id="sym-1741536"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 564 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_case(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741628) · [вариант 2](symbols-1744.md#sym-1743001)

<a id="sym-1741537"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::destroy_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 565 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::destroy_single_repeat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741635) · [вариант 2](symbols-1744.md#sym-1743008)

Употребления имени в той же области · [строка 1392](symbols-1742.md#sym-1741636) · [строка 1441](symbols-1742.md#sym-1741637) · [строка 1505](symbols-1742.md#sym-1741638) · [строка 1562](symbols-1742.md#sym-1741639)

<a id="sym-1741538"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_matched_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 566 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_matched_paren(int index,const sub_match<BidiIterator> & sub)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741602) · [вариант 2](symbols-1743.md#sym-1742975)

Употребления имени в той же области · [строка 539](symbols-1742.md#sym-1741612) · [строка 530](symbols-1743.md#sym-1742985)

<a id="sym-1741539"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_stopper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 567 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_stopper()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741604) · [вариант 2](symbols-1743.md#sym-1742977)

Употребления имени в той же области · [строка 205](symbols-1742.md#sym-1741600) · [строка 195](symbols-1743.md#sym-1742973)

<a id="sym-1741540"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 568 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_assertion(const re_syntax_base * ps,bool positive)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741605) · [вариант 2](symbols-1743.md#sym-1742978)

Употребления имени в той же области · [строка 411](symbols-1742.md#sym-1741612) · [строка 401](symbols-1743.md#sym-1742985)

<a id="sym-1741541"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 569 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_alt(const re_syntax_base * ps)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741606) · [вариант 2](symbols-1743.md#sym-1742979)

Употребления имени в той же области · [строка 583](symbols-1742.md#sym-1741613) · [строка 658](symbols-1742.md#sym-1741614) · [строка 574](symbols-1743.md#sym-1742986) · [строка 649](symbols-1743.md#sym-1742987)

<a id="sym-1741542"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 570 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_repeater_count(int i,repeater_count<BidiIterator> ** s)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741608) · [вариант 2](symbols-1743.md#sym-1742981)

Употребления имени в той же области · [строка 627](symbols-1742.md#sym-1741614) · [строка 1046](symbols-1742.md#sym-1741620) · [строка 1071](symbols-1742.md#sym-1741621) · [строка 618](symbols-1743.md#sym-1742987)

<a id="sym-1741543"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 571 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_single_repeat(std::size_t c,const re_repeat * r,BidiIterator last_position,int state_id)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741609) · [вариант 2](symbols-1743.md#sym-1742982)

Употребления имени в той же области · [строка 732](symbols-1742.md#sym-1741615) · [строка 771](symbols-1742.md#sym-1741616) · [строка 840](symbols-1742.md#sym-1741617) · [строка 914](symbols-1742.md#sym-1741618)

<a id="sym-1741544"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_non_greedy_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 572 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_non_greedy_repeat(const re_syntax_base * ps)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741607) · [вариант 2](symbols-1743.md#sym-1742980)

Употребления имени в той же области · [строка 680](symbols-1742.md#sym-1741614) · [строка 671](symbols-1743.md#sym-1742987)

<a id="sym-1741545"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 573 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion(int idx,const re_syntax_base * p,results_type * presults,results_type * presults2)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741610) · [вариант 2](symbols-1743.md#sym-1742983)

Употребления имени в той же области · [строка 1069](symbols-1742.md#sym-1741621) · [строка 1092](symbols-1742.md#sym-1741622) · [строка 1060](symbols-1743.md#sym-1742994) · [строка 1083](symbols-1743.md#sym-1742995)

<a id="sym-1741546"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 574 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_pop()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741645) · [вариант 2](symbols-1744.md#sym-1743018)

Употребления имени в той же области · [строка 1030](symbols-1742.md#sym-1741620) · [строка 1021](symbols-1743.md#sym-1742993)

<a id="sym-1741547"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_case_change

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 575 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_case_change(bool)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741603) · [вариант 2](symbols-1743.md#sym-1742976)

Употребления имени в той же области · [строка 389](symbols-1742.md#sym-1741611) · [строка 379](symbols-1743.md#sym-1742984)

<a id="sym-1741548"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 604 · function

```
perl_matcher & boost::BOOST_REGEX_DETAIL_NS::perl_matcher::operator =(const perl_matcher &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 604–607

```
606 Возвращает *this
```

<a id="sym-1741549"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::perl_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher.hpp, строка 608 · function

```
boost::BOOST_REGEX_DETAIL_NS::perl_matcher::perl_matcher(const perl_matcher & that)
```

AST · строки 608–609

```
609 Инициализирует — : m_result(that.m_result), re(that.re), traits_inst(that.traits_inst), rep_obj(0)
609 Пустое тело функции.
```

<a id="sym-1741550"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::construct_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 55 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::construct_init(const basic_regex<char_type,traits> & e,match_flag_type f)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 55–103

```
57 Операция — typedef typename regex_iterator_traits<BidiIterator>::iterator_category category;
58 Операция — typedef typename basic_regex<char_type, traits>::flag_type expression_flag_type;
60 Если (e.empty())
63   Объявляет — std::invalid_argument ex("Invalid regular expression object");
64   Вызывает boost::throw_exception(ex)
66 Записывает в pstate значение 0
67 Записывает в m_match_flags значение f
68 Вызывает estimate_max_state_count(static_cast<category*>(0))
69 Объявляет — expression_flag_type re_f = re.flags();
70 Записывает в icase значение re_f & regex_constants::icase
71 Если (!(m_match_flags & (match_perl|match_posix)))
73   Если ((re_f & (regbase::main_option_type|regbase::no_perl_ex)) == 0)
74     Обновляет m_match_flags операцией |= с match_perl
75   Иначе
75     Если ((re_f & (regbase::main_option_type|regbase::emacs_ex)) == (regbase::basic_syntax_group|regbase::emacs_ex))
76       Обновляет m_match_flags операцией |= с match_perl
77     Иначе
77       Если ((re_f & (regbase::main_option_type|regbase::literal)) == (regbase::literal))
78         Обновляет m_match_flags операцией |= с match_perl
79       Иначе
80         Обновляет m_match_flags операцией |= с match_posix
82 Если (m_match_flags & match_posix)
84   Вызывает m_temp_match.reset(new match_results<BidiIterator, Allocator>())
85   Записывает в m_presult значение m_temp_match.get()
87 Иначе
88   Записывает в m_presult значение &m_result
89 Ветка препроцессора — #ifdef BOOST_REGEX_NON_RECURSIVE
90   Записывает в m_stack_base значение 0
91   Записывает в m_backup_state значение 0
92   Ветка препроцессора — #elif defined(BOOST_REGEX_RECURSIVE)
93     Записывает в m_can_backtrack значение true
94     Записывает в m_have_accept значение false
97 Записывает в m_word_mask значение re.get_data().m_word_mask
99 Записывает в match_any_mask значение static_cast<unsigned char>((f & match_not_dot_newline) ? BOOST_REGEX_DETAIL_NS::test_not_newline : BOOST_REGEX_DETAIL_NS::test_newline)
101 Если (e.get_data().m_disable_match_any)
102   Обновляет m_match_flags операцией &= с regex_constants::match_not_any
```

<a id="sym-1741551"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 109 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count(std::random_access_iterator_tag *)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 109–177

```
121 Объявляет — static const std::ptrdiff_t k = 100000;
122 Объявляет — std::ptrdiff_t dist = boost::BOOST_REGEX_DETAIL_NS::distance(base, last);
123 Если (dist == 0)
124   Записывает в dist значение 1
125 Объявляет — std::ptrdiff_t states = re.size();
126 Если (states == 0)
127   Записывает в states значение 1
128 Если ((std::numeric_limits<std::ptrdiff_t>::max)() / states < states)
130   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
131   Завершает вызов без значения
133 Обновляет states операцией *= с states
134 Если ((std::numeric_limits<std::ptrdiff_t>::max)() / dist < states)
136   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
137   Завершает вызов без значения
139 Обновляет states операцией *= с dist
140 Если ((std::numeric_limits<std::ptrdiff_t>::max)() - k < states)
142   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
143   Завершает вызов без значения
145 Обновляет states операцией += с k
147 Записывает в max_state_count значение states
152 Записывает в states значение dist
153 Если ((std::numeric_limits<std::ptrdiff_t>::max)() / dist < states)
155   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
156   Завершает вызов без значения
158 Обновляет states операцией *= с dist
159 Если ((std::numeric_limits<std::ptrdiff_t>::max)() - k < states)
161   Записывает в max_state_count значение (std::min)((std::ptrdiff_t)BOOST_REGEX_MAX_STATE_COUNT, (std::numeric_limits<std::ptrdiff_t>::max)() - 2)
162   Завершает вызов без значения
164 Обновляет states операцией += с k
169 Если (states > BOOST_REGEX_MAX_STATE_COUNT)
170   Записывает в states значение BOOST_REGEX_MAX_STATE_COUNT
175 Если (states > max_state_count)
176   Записывает в max_state_count значение states
```

<a id="sym-1741552"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 180 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::estimate_max_state_count(void *)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

Выполняет присваивание max_state_count из BOOST_REGEX_MAX_STATE_COUNT. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–184

```
183 Записывает в max_state_count значение BOOST_REGEX_MAX_STATE_COUNT
```

<a id="sym-1741553"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::protected_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 188 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::protected_call(protected_proc_type proc)
```

AST · строки 188–196

```
191 Объявляет — ::boost::BOOST_REGEX_DETAIL_NS::concrete_protected_call <perl_matcher<BidiIterator, Allocator, traits> > obj(this, proc);
194 Возвращает obj.execute()
```

<a id="sym-1741554"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 200 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 200–207

```
202 Ветка препроцессора — #ifdef BOOST_REGEX_HAS_MS_STACK_GUARD
203   Возвращает protected_call(&perl_matcher<BidiIterator, Allocator, traits>::match_imp)
204   Ветка препроцессора — #else
205     Возвращает match_imp()
```

<a id="sym-1741555"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 210 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_imp()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST с фрагментами · строки 210–247

```
213 Ветка препроцессора — #ifdef BOOST_REGEX_NON_RECURSIVE
214   Объявляет — save_state_init init(&m_stack_base, &m_backup_state);
215   Записывает в used_block_count значение BOOST_REGEX_MAX_BLOCKS
216   Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
217     Защищённый блок — try
218       Операция — #endif
219       Операция — #endif
222       Записывает в position значение base
223       Записывает в search_base значение base
224       Записывает в state_count значение 0
225       Обновляет m_match_flags операцией |= с regex_constants::match_all
226       Вызывает m_presult->set_size((m_match_flags & match_nosubs) ? 1u : static_cast<typename results_type::size_type>(1u + re.mark_count()), search_base, last)
227       Вызывает m_presult->set_base(base)
228       Вызывает m_presult->set_named_subs(this->re.get_named_subs())
229       Если (m_match_flags & match_posix)
230         Записывает в m_result значение *m_presult
231       Вызывает verify_options(re.flags(), m_match_flags)
232       Если (0 == match_prefix())
233         Возвращает false
234       Возвращает (m_result[0].second == last) && (m_result[0].first == base)
236       Ветка препроцессора — #if defined(BOOST_REGEX_NON_RECURSIVE) && !defined(BOOST_NO_EXCEPTIONS)
238       Обработчик исключения — catch(...)
243         Цикл с условием — while(unwind(true))
244         Выбрасывает исключение — throw;
```

<a id="sym-1741556"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 250 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 250–257

```
252 Ветка препроцессора — #ifdef BOOST_REGEX_HAS_MS_STACK_GUARD
253   Возвращает protected_call(&perl_matcher<BidiIterator, Allocator, traits>::find_imp)
254   Ветка препроцессора — #else
255     Возвращает find_imp()
```

<a id="sym-1741557"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 260 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_imp()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST с фрагментами · строки 260–338

```
262 Объявляет — static matcher_proc_type const s_find_vtable[7] = { &perl_matcher<BidiIterator, Allocator, traits>::find_restart_any, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_word, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_line, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_buf, &perl_matcher<BidiIterator, Allocator, traits>::match_prefix, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_lit, &perl_matcher<BidiIterator, Allocator, traits>::find_restart_lit, };
274 Ветка препроцессора — #ifdef BOOST_REGEX_NON_RECURSIVE
275   Объявляет — save_state_init init(&m_stack_base, &m_backup_state);
276   Записывает в used_block_count значение BOOST_REGEX_MAX_BLOCKS
277   Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
278     Защищённый блок — try
279       Операция — #endif
280       Операция — #endif
282       Записывает в state_count значение 0
283       Если ((m_match_flags & regex_constants::match_init) == 0)
286         Записывает в search_base значение position = base
287         Записывает в pstate значение re.get_first_state()
288         Вызывает m_presult->set_size((m_match_flags & match_nosubs) ? 1u : static_cast<typename results_type::size_type>(1u + re.mark_count()), base, last)
289         Вызывает m_presult->set_base(base)
290         Вызывает m_presult->set_named_subs(this->re.get_named_subs())
291         Обновляет m_match_flags операцией |= с regex_constants::match_init
293       Иначе
296         Записывает в search_base значение position = m_result[0].second
299         Если (((m_match_flags & match_not_null) == 0) && (m_result.length() == 0))
301           Если (position == last)
302             Возвращает false
303           Иначе
304             Операция — ++position
307         Вызывает m_presult->set_size((m_match_flags & match_nosubs) ? 1u : static_cast<typename results_type::size_type>(1u + re.mark_count()), search_base, last)
311       Если (m_match_flags & match_posix)
313         Вызывает m_result.set_size(static_cast<typename results_type::size_type>(1u + re.mark_count()), base, last)
314         Вызывает m_result.set_base(base)
317       Вызывает verify_options(re.flags(), m_match_flags)
319       Объявляет — unsigned type = (m_match_flags & match_continuous) ? static_cast<unsigned int>(regbase::restart_continue) : static_cast<unsigned int>(re.get_restart_type());
324       Объявляет — matcher_proc_type proc = s_find_vtable[type];
325       Возвращает (this->*proc)()
327       Ветка препроцессора — #if defined(BOOST_REGEX_NON_RECURSIVE) && !defined(BOOST_NO_EXCEPTIONS)
329       Обработчик исключения — catch(...)
334         Цикл с условием — while(unwind(true))
335         Выбрасывает исключение — throw;
```

<a id="sym-1741558"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 341 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_prefix()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 341–378

```
343 Записывает в m_has_partial_match значение false
344 Записывает в m_has_found_match значение false
345 Записывает в pstate значение re.get_first_state()
346 Вызывает m_presult->set_first(position)
347 Записывает в restart значение position
348 Вызывает match_all_states()
349 Если (!m_has_found_match && m_has_partial_match && (m_match_flags & match_partial))
351   Записывает в m_has_found_match значение true
352   Вызывает m_presult->set_second(last, 0, false)
353   Записывает в position значение last
354   Если ((m_match_flags & match_posix) == match_posix)
356     Вызывает m_result.maybe_assign(*m_presult)
359 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
360   Если (m_has_found_match && (match_extra & m_match_flags))
365     Цикл — for(unsigned i = 0; i < m_presult->size(); ++i)
367       Объявляет — typename sub_match<BidiIterator>::capture_sequence_type & seq = ((*m_presult)[i]).get_captures();
368       Вызывает std::reverse(seq.begin(), seq.end())
372 Если (!m_has_found_match)
373   Записывает в position значение restart
374 Ветка препроцессора — #ifdef BOOST_REGEX_RECURSIVE
375   Записывает в m_can_backtrack значение true
377 Возвращает m_has_found_match
```

<a id="sym-1741559"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 381 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_literal()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 381–395

```
383 Объявляет — unsigned int len = static_cast<const re_literal*>(pstate)->length;
384 Объявляет — const char_type* what = reinterpret_cast<const char_type*>(static_cast<const re_literal*>(pstate) + 1);
388 Цикл — for(unsigned int i = 0; i < len; ++i, ++position)
390   Если ((position == last) || (traits_inst.translate(*position, icase) != what[i]))
391     Возвращает false
393 Записывает в pstate значение pstate->next.p
394 Возвращает true
```

<a id="sym-1741560"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 398 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_start_line()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 398–432

```
400 Если (position == backstop)
402   Если ((m_match_flags & match_prev_avail) == 0)
404     Если ((m_match_flags & match_not_bol) == 0)
406       Записывает в pstate значение pstate->next.p
407       Возвращает true
409     Возвращает false
412 Иначе
412   Если (m_match_flags & match_single_line)
413     Возвращает false
416 Объявляет — BidiIterator t(position);
417 Операция — --t
418 Если (position != last)
420   Если (is_separator(*t) && !((*t == static_cast<char_type>('\r')) && (*position == static_cast<char_type>('\n'))) )
422     Записывает в pstate значение pstate->next.p
423     Возвращает true
426 Иначе
426   Если (is_separator(*t))
428     Записывает в pstate значение pstate->next.p
429     Возвращает true
431 Возвращает false
```

<a id="sym-1741561"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_end_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 435 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_end_line()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 435–464

```
437 Если (position != last)
439   Если (m_match_flags & match_single_line)
440     Возвращает false
442   Если (is_separator(*position))
444     Если ((position != backstop) || (m_match_flags & match_prev_avail))
447       Объявляет — BidiIterator t(position);
448       Операция — --t
449       Если ((*t == static_cast<char_type>('\r')) && (*position == static_cast<char_type>('\n')))
451         Возвращает false
454     Записывает в pstate значение pstate->next.p
455     Возвращает true
458 Иначе
458   Если ((m_match_flags & match_not_eol) == 0)
460     Записывает в pstate значение pstate->next.p
461     Возвращает true
463 Возвращает false
```

<a id="sym-1741562"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_wild

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 467 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_wild()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 467–478

```
469 Если (position == last)
470   Возвращает false
471 Если (is_separator(*position) && ((match_any_mask & static_cast<const re_dot*>(pstate)->mask) == 0))
472   Возвращает false
473 Если ((*position == char_type(0)) && (m_match_flags & match_not_dot_null))
474   Возвращает false
475 Записывает в pstate значение pstate->next.p
476 Операция — ++position
477 Возвращает true
```

<a id="sym-1741563"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 481 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_boundary()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 481–514

```
483 Объявляет — bool b;
484 Если (position != last)
487   Записывает в b значение traits_inst.isctype(*position, m_word_mask)
489 Иначе
491   Если (m_match_flags & match_not_eow)
492     Возвращает false
493   Записывает в b значение false
495 Если ((position == backstop) && ((m_match_flags & match_prev_avail) == 0))
497   Если (m_match_flags & match_not_bow)
498     Возвращает false
499   Иначе
500     Обновляет b операцией ^= с false
502 Иначе
504   Операция — --position
505   Обновляет b операцией ^= с traits_inst.isctype(*position, m_word_mask)
506   Операция — ++position
508 Если (b)
510   Записывает в pstate значение pstate->next.p
511   Возвращает true
513 Возвращает false
```

<a id="sym-1741564"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_within_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 517 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_within_word()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 517–540

```
519 Если (position == last)
520   Возвращает false
522 Объявляет — bool prev = traits_inst.isctype(*position, m_word_mask);
524 Объявляет — bool b;
525 Если ((position == backstop) && ((m_match_flags & match_prev_avail) == 0))
526   Возвращает false
527 Иначе
529   Операция — --position
530   Записывает в b значение traits_inst.isctype(*position, m_word_mask)
531   Операция — ++position
533 Если (b == prev)
535   Записывает в pstate значение pstate->next.p
536   Возвращает true
539 Возвращает false
```

<a id="sym-1741565"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 543 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_start()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 543–565

```
545 Если (position == last)
546   Возвращает false
547 Если (!traits_inst.isctype(*position, m_word_mask))
548   Возвращает false
549 Если ((position == backstop) && ((m_match_flags & match_prev_avail) == 0))
551   Если (m_match_flags & match_not_bow)
552     Возвращает false
554 Иначе
557   Объявляет — BidiIterator t(position);
558   Операция — --t
559   Если (traits_inst.isctype(*t, m_word_mask))
560     Возвращает false
563 Записывает в pstate значение pstate->next.p
564 Возвращает true
```

<a id="sym-1741566"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 568 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_word_end()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 568–590

```
570 Если ((position == backstop) && ((m_match_flags & match_prev_avail) == 0))
571   Возвращает false
572 Объявляет — BidiIterator t(position);
573 Операция — --t
574 Если (traits_inst.isctype(*t, m_word_mask) == false)
575   Возвращает false
577 Если (position == last)
579   Если (m_match_flags & match_not_eow)
580     Возвращает false
582 Иначе
585   Если (traits_inst.isctype(*position, m_word_mask))
586     Возвращает false
588 Записывает в pstate значение pstate->next.p
589 Возвращает true
```

<a id="sym-1741567"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 593 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_start()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 593–600

```
595 Если ((position != backstop) || (m_match_flags & match_not_bob))
596   Возвращает false
598 Записывает в pstate значение pstate->next.p
599 Возвращает true
```

<a id="sym-1741568"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 603 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_buffer_end()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 603–610

```
605 Если ((position != last) || (m_match_flags & match_not_eob))
606   Возвращает false
608 Записывает в pstate значение pstate->next.p
609 Возвращает true
```

<a id="sym-1741569"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 613 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backref()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 613–647

```
621 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
622 Если (index >= hash_value_mask)
624   Объявляет — named_subexpressions::range_type r = re.get_data().equal_range(index);
625   Вызывает BOOST_REGEX_ASSERT(r.first != r.second)
626   Тело цикла — do
628     Записывает в index значение r.first->index
629     Операция — ++r.first
626   Условие продолжения — ((r.first != r.second) && ((*m_presult)[index].matched != true))
633 Если ((m_match_flags & match_perl) && !(*m_presult)[index].matched)
634   Возвращает false
636 Объявляет — BidiIterator i = (*m_presult)[index].first;
637 Объявляет — BidiIterator j = (*m_presult)[index].second;
638 Цикл с условием — while(i != j)
640   Если ((position == last) || (traits_inst.translate(*position, icase) != traits_inst.translate(*i, icase)))
641     Возвращает false
642   Операция — ++i
643   Операция — ++position
645 Записывает в pstate значение pstate->next.p
646 Возвращает true
```

<a id="sym-1741570"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 650 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 650–664

```
652 Операция — typedef typename traits::char_class_type char_class_type;
654 Если (position == last)
655   Возвращает false
656 Объявляет — BidiIterator t = re_is_set_member(position, last, static_cast<const re_set_long<char_class_type>*>(pstate), re.get_data(), icase);
657 Если (t != position)
659   Записывает в pstate значение pstate->next.p
660   Записывает в position значение t
661   Возвращает true
663 Возвращает false
```

<a id="sym-1741571"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 667 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 667–678

```
669 Если (position == last)
670   Возвращает false
671 Если (static_cast<const re_set*>(pstate)->_map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
673   Записывает в pstate значение pstate->next.p
674   Операция — ++position
675   Возвращает true
677 Возвращает false
```

<a id="sym-1741572"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_jump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 681 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_jump()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 681–685

```
683 Записывает в pstate значение static_cast<const re_jump*>(pstate)->alt.p
684 Возвращает true
```

<a id="sym-1741573"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 688 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_combining()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 688–699

```
690 Если (position == last)
691   Возвращает false
692 Если (is_combining(traits_inst.translate(*position, icase)))
693   Возвращает false
694 Операция — ++position
695 Цикл с условием — while((position != last) && is_combining(traits_inst.translate(*position, icase)))
696   Операция — ++position
697 Записывает в pstate значение pstate->next.p
698 Возвращает true
```

<a id="sym-1741574"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_soft_buffer_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 702 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_soft_buffer_end()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 702–712

```
704 Если (m_match_flags & match_not_eob)
705   Возвращает false
706 Объявляет — BidiIterator p(position);
707 Цикл с условием — while((p != last) && is_separator(traits_inst.translate(*p, icase)))
707   Операция — ++p
708 Если (p != last)
709   Возвращает false
710 Записывает в pstate значение pstate->next.p
711 Возвращает true
```

<a id="sym-1741575"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_restart_continue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 715 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_restart_continue()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 715–723

```
717 Если (position == search_base)
719   Записывает в pstate значение pstate->next.p
720   Возвращает true
722 Возвращает false
```

<a id="sym-1741576"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backstep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 726 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_backstep()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 726–754

```
728 Ветка препроцессора — #ifdef BOOST_MSVC
729   Операция — #pragma warning(push)
730   Операция — #pragma warning(disable:4127)
732 Если ( ::boost::is_random_access_iterator<BidiIterator>::value)
734   Объявляет — std::ptrdiff_t maxlen = ::boost::BOOST_REGEX_DETAIL_NS::distance(backstop, position);
735   Если (maxlen < static_cast<const re_brace*>(pstate)->index)
736     Возвращает false
737   Вызывает std::advance(position, -static_cast<const re_brace*>(pstate)->index)
739 Иначе
741   Объявляет — int c = static_cast<const re_brace*>(pstate)->index;
742   Цикл с условием — while(c--)
744     Если (position == backstop)
745       Возвращает false
746     Операция — --position
749 Записывает в pstate значение pstate->next.p
750 Возвращает true
751 Ветка препроцессора — #ifdef BOOST_MSVC
752   Операция — #pragma warning(pop)
```

<a id="sym-1741577"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_assert_backref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 757 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_assert_backref()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 757–813

```
760 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
761 Объявляет — bool result = false;
762 Если (index == 9999)
765   Возвращает false
767 Иначе
767   Если (index > 0)
771     Если (index >= hash_value_mask)
773       Объявляет — named_subexpressions::range_type r = re.get_data().equal_range(index);
774       Цикл с условием — while(r.first != r.second)
776         Если ((*m_presult)[r.first->index].matched)
778           Записывает в result значение true
779           Выходит из ближайшего цикла или switch — break;
781         Операция — ++r.first
784     Иначе
786       Записывает в result значение (*m_presult)[index].matched
788     Записывает в pstate значение pstate->next.p
790   Иначе
794     Объявляет — int idx = -(index+1);
795     Если (idx >= hash_value_mask)
797       Объявляет — named_subexpressions::range_type r = re.get_data().equal_range(idx);
798       Объявляет — int stack_index = recursion_stack.empty() ? -1 : recursion_stack.back().idx;
799       Цикл с условием — while(r.first != r.second)
801         Обновляет result операцией |= с (stack_index == r.first->index)
802         Если (result)
802           Выходит из ближайшего цикла или switch — break;
803         Операция — ++r.first
806     Иначе
808       Записывает в result значение !recursion_stack.empty() && ((recursion_stack.back().idx == idx) || (index == 0))
810     Записывает в pstate значение pstate->next.p
812 Возвращает result
```

<a id="sym-1741578"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 816 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_fail()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 816–820

```
819 Возвращает false
```

<a id="sym-1741579"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 823 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_accept()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 823–833

```
825 Если (!recursion_stack.empty())
827   Возвращает skip_until_paren(recursion_stack.back().idx)
829 Иначе
831   Возвращает skip_until_paren(INT_MAX)
```

<a id="sym-1741580"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 836 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_any()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 836–866

```
838 Ветка препроцессора — #ifdef BOOST_MSVC
839   Операция — #pragma warning(push)
840   Операция — #pragma warning(disable:4127)
842 Объявляет — const unsigned char* _map = re.get_map();
843 Цикл с условием — while(true)
846   Цикл с условием — while((position != last) && !can_start(*position, _map, (unsigned char)mask_any) )
847     Операция — ++position
848   Если (position == last)
851     Если (re.can_be_null())
852       Возвращает match_prefix()
853     Выходит из ближайшего цикла или switch — break;
856   Если (match_prefix())
857     Возвращает true
858   Если (position == last)
859     Возвращает false
860   Операция — ++position
862 Возвращает false
863 Ветка препроцессора — #ifdef BOOST_MSVC
864   Операция — #pragma warning(pop)
```

<a id="sym-1741581"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 869 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_word()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 869–902

```
871 Ветка препроцессора — #ifdef BOOST_MSVC
872   Операция — #pragma warning(push)
873   Операция — #pragma warning(disable:4127)
876 Объявляет — const unsigned char* _map = re.get_map();
877 Если ((m_match_flags & match_prev_avail) || (position != base))
878   Операция — --position
879 Иначе
879   Если (match_prefix())
880     Возвращает true
881 Тело цикла — do
883   Цикл с условием — while((position != last) && traits_inst.isctype(*position, m_word_mask))
884     Операция — ++position
885   Цикл с условием — while((position != last) && !traits_inst.isctype(*position, m_word_mask))
886     Операция — ++position
887   Если (position == last)
888     Выходит из ближайшего цикла или switch — break;
890   Если (can_start(*position, _map, (unsigned char)mask_any) )
892     Если (match_prefix())
893       Возвращает true
895   Если (position == last)
896     Выходит из ближайшего цикла или switch — break;
881 Условие продолжения — (true)
898 Возвращает false
899 Ветка препроцессора — #ifdef BOOST_MSVC
900   Операция — #pragma warning(pop)
```

<a id="sym-1741582"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 905 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_line()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 905–935

```
908 Объявляет — const unsigned char* _map = re.get_map();
909 Если (match_prefix())
910   Возвращает true
911 Цикл с условием — while(position != last)
913   Цикл с условием — while((position != last) && !is_separator(*position))
914     Операция — ++position
915   Если (position == last)
916     Возвращает false
917   Операция — ++position
918   Если (position == last)
920     Если (re.can_be_null() && match_prefix())
921       Возвращает true
922     Возвращает false
925   Если ( can_start(*position, _map, (unsigned char)mask_any) )
927     Если (match_prefix())
928       Возвращает true
930   Если (position == last)
931     Возвращает false
934 Возвращает false
```

<a id="sym-1741583"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 938 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_buf()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 938–943

```
940 Если ((position == base) && ((m_match_flags & match_not_bob) == 0))
941   Возвращает match_prefix()
942 Возвращает false
```

<a id="sym-1741584"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_common.hpp, строка 946 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::find_restart_lit()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_COMMON_HPP
```

AST · строки 946–1005

```
948 Ветка препроцессора — #if 0
949   Если (position == last)
950     Возвращает false
952   Объявляет — unsigned type = (m_match_flags & match_continuous) ? static_cast<unsigned int>(regbase::restart_continue) : static_cast<unsigned int>(re.get_restart_type());
956   Объявляет — const kmp_info<char_type>* info = access::get_kmp(re);
957   Объявляет — int len = info->len;
958   Объявляет — const char_type* x = info->pstr;
959   Объявляет — int j = 0;
960   Цикл с условием — while (position != last)
962     Цикл с условием — while((j > -1) && (x[j] != traits_inst.translate(*position, icase)))
963       Записывает в j значение info->kmp_next[j]
964     Операция — ++position
965     Операция — ++j
966     Если (j >= len)
968       Если (type == regbase::restart_fixed_lit)
970         Вызывает std::advance(position, -j)
971         Записывает в restart значение position
972         Вызывает std::advance(restart, len)
973         Вызывает m_result.set_first(position)
974         Вызывает m_result.set_second(restart)
975         Записывает в position значение restart
976         Возвращает true
978       Иначе
980         Записывает в restart значение position
981         Вызывает std::advance(position, -j)
982         Если (match_prefix())
983           Возвращает true
984         Иначе
986           Цикл — for(int k = 0; (restart != position) && (k < j); ++k, --restart)
988           Если (restart != last)
989             Операция — ++restart
990           Записывает в position значение restart
991           Записывает в j значение 0
996   Если ((m_match_flags & match_partial) && (position == last) && j)
999     Записывает в restart значение position
1000     Вызывает std::advance(position, -j)
1001     Возвращает match_prefix()
1004 Возвращает false
```

<a id="sym-1741585"></a>

## boost::BOOST_REGEX_DETAIL_NS::inplace_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 47 · function

```
void boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(T * p)
```

AST · строки 47–51

```
49 Операция — (void)p
50 Вызывает p->~T()
```

<a id="sym-1741586"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_state::saved_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 62 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_state::saved_state(unsigned i)
```

AST · строки 62–62

```
62 Инициализирует — : state_id(i)
62 Пустое тело функции.
```

<a id="sym-1741587"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_matched_paren::saved_matched_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 70 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_matched_paren::saved_matched_paren(int i,const sub_match<BidiIterator> & s)
```

AST · строки 70–70

```
70 Инициализирует — : saved_state(1), index(i), sub(s)
70 Пустое тело функции.
```

<a id="sym-1741588"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_position::saved_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 78 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_position::saved_position(const re_syntax_base * ps,BidiIterator pos,int i)
```

AST · строки 78–78

```
78 Инициализирует — : saved_state(i), pstate(ps), position(pos)
78 Пустое тело функции.
```

<a id="sym-1741589"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_assertion::saved_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 85 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_assertion::saved_assertion(bool p,const re_syntax_base * ps,BidiIterator pos)
```

AST · строки 85–86

```
86 Инициализирует — : saved_position<BidiIterator>(ps, pos, saved_type_assertion), positive(p)
86 Пустое тело функции.
```

<a id="sym-1741590"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_repeater::saved_repeater

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 93 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_repeater::saved_repeater(int i,repeater_count<BidiIterator> ** s,BidiIterator start,int current_recursion_id)
```

AST · строки 93–94

```
94 Инициализирует — : saved_state(saved_state_repeater_count), count(i, s, start, current_recursion_id)
94 Пустое тело функции.
```

<a id="sym-1741591"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_extra_block::saved_extra_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 100 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_extra_block::saved_extra_block(saved_state * b,saved_state * e)
```

AST · строки 100–101

```
101 Инициализирует — : saved_state(saved_state_extra_block), base(b), end(e)
101 Пустое тело функции.
```

<a id="sym-1741592"></a>

## boost::BOOST_REGEX_DETAIL_NS::save_state_init::save_state_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 107 · function

```
boost::BOOST_REGEX_DETAIL_NS::save_state_init::save_state_init(saved_state ** base,saved_state ** end)
```

AST · строки 107–115

```
108 Инициализирует — : stack(base)
110 Записывает в *base значение static_cast<saved_state*>(get_mem_block())
111 Записывает в *end значение reinterpret_cast<saved_state*>(reinterpret_cast<char*>(*base)+BOOST_REGEX_BLOCKSIZE)
112 Операция — --(*end)
113 Операция — (void) new (*end)saved_state(0)
114 Вызывает BOOST_REGEX_ASSERT(*end > *base)
```

<a id="sym-1741593"></a>

## boost::BOOST_REGEX_DETAIL_NS::save_state_init::~save_state_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 116 · function

```
boost::BOOST_REGEX_DETAIL_NS::save_state_init::~save_state_init()
```

AST · строки 116–120

```
118 Вызывает put_mem_block(*stack)
119 Записывает в *stack значение 0
```

<a id="sym-1741594"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_single_repeat::saved_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 129 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_single_repeat::saved_single_repeat(std::size_t c,const re_repeat * r,BidiIterator lp,int arg_id)
```

AST · строки 129–130

```
130 Инициализирует — : saved_state(arg_id), count(c), rep(r), last_position(lp)
130 Пустое тело функции.
```

<a id="sym-1741595"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_recursion::saved_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 136 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_recursion::saved_recursion(int idx,const re_syntax_base * p,Results * pr,Results * pr2)
```

AST · строки 136–137

```
137 Инициализирует — : saved_state(14), recursion_id(idx), preturn_address(p), internal_results(*pr), prior_results(*pr2)
137 Пустое тело функции.
```

<a id="sym-1741596"></a>

## boost::BOOST_REGEX_DETAIL_NS::saved_change_case::saved_change_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 146 · function

```
boost::BOOST_REGEX_DETAIL_NS::saved_change_case::saved_change_case(bool c)
```

AST · строки 146–146

```
146 Инициализирует — : saved_state(18), icase(c)
146 Пустое тело функции.
```

<a id="sym-1741597"></a>

## boost::BOOST_REGEX_DETAIL_NS::incrementer::incrementer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 151 · function

```
boost::BOOST_REGEX_DETAIL_NS::incrementer::incrementer(unsigned * pu)
```

AST · строки 151–151

```
151 Инициализирует — : m_pu(pu)
151 Операция — ++*m_pu
```

<a id="sym-1741598"></a>

## boost::BOOST_REGEX_DETAIL_NS::incrementer::~incrementer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 152 · function

```
boost::BOOST_REGEX_DETAIL_NS::incrementer::~incrementer()
```

AST · строки 152–152

```
152 Операция — --*m_pu
```

<a id="sym-1741599"></a>

## boost::BOOST_REGEX_DETAIL_NS::incrementer::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 153 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::incrementer::operator >(unsigned i)
```

AST · строки 153–153

```
153 Возвращает *m_pu > i
```

<a id="sym-1741600"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 159 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST с фрагментами · строки 159–226

```
161 Объявляет — static matcher_proc_type const s_match_vtable[34] = { (&perl_matcher<BidiIterator, Allocator, traits>::match_startmark), &perl_matcher<BidiIterator, Allocator, traits>::match_endmark, &perl_matcher<BidiIterator, Allocator, traits>::match_literal, &perl_matcher<BidiIterator, Allocator, traits>::match_start_line, &perl_matcher<BidiIterator, Allocator, traits>::match_end_line, &perl_matcher<BidiIterator, Allocator, traits>::match_wild, &perl_matcher<BidiIterator, Allocator, traits>::match_match, &perl_matcher<BidiIterator, Allocator, traits>::match_word_boundary, &perl_matcher<BidiIterator, Allocator, traits>::match_within_word, &perl_matcher<BidiIterator, Allocator, traits>::match_word_start, &perl_matcher<BidiIterator, Allocator, traits>::match_word_end, &perl_matcher<BidiIterator, Allocator, traits>::match_buffer_start, &perl_matcher<BidiIterator, Allocator, traits>::match_buffer_end, &perl_matcher<BidiIterator, Allocator, traits>::match_backref, &perl_matcher<BidiIterator, Allocator, traits>::match_long_set, &perl_matcher<BidiIterator, Allocator, traits>::match_set, &perl_matcher<BidiIterator, Allocator, traits>::match_jump, &perl_matcher<BidiIterator, Allocator, traits>::match_alt, &perl_matcher<BidiIterator, Allocator, traits>::match_rep, &perl_matcher<BidiIterator, Allocator, traits>::match_combining, &perl_matcher<BidiIterator, Allocator, traits>::match_soft_buffer_end, &perl_matcher<BidiIterator, Allocator, traits>::match_restart_continue, // Although this next line *should* be evaluated at compile time, in practice // some compilers (VC++) emit run-time initialisation which breaks thread // safety, so use a dispatch function instead: //(::boost::is_random_access_iterator<BidiIterator>::value ? &perl_matcher<BidiIterator, Allocator, traits>::match_dot_repeat_fast : &perl_matcher<BidiIterator, Allocator, traits>::match_dot_repeat_slow), &perl_matcher<BidiIterator, Allocator, traits>::match_dot_repeat_dispatch, &perl_matcher<BidiIterator, Allocator, traits>::match_char_repeat, &perl_matcher<BidiIterator, Allocator, traits>::match_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::match_long_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::match_backstep, &perl_matcher<BidiIterator, Allocator, traits>::match_assert_backref, &perl_matcher<BidiIterator, Allocator, traits>::match_toggle_case, &perl_matcher<BidiIterator, Allocator, traits>::match_recursion, &perl_matcher<BidiIterator, Allocator, traits>::match_fail, &perl_matcher<BidiIterator, Allocator, traits>::match_accept, &perl_matcher<BidiIterator, Allocator, traits>::match_commit, &perl_matcher<BidiIterator, Allocator, traits>::match_then, };
202 Объявляет — incrementer inc(&m_recursions);
203 Если (inc > 80)
204   Вызывает raise_error(traits_inst, regex_constants::error_complexity)
205 Вызывает push_recursion_stopper()
206 Тело цикла — do
207   Цикл с условием — while(pstate)
209     Объявляет — matcher_proc_type proc = s_match_vtable[pstate->type];
210     Операция — ++state_count
211     Если (!(this->*proc)())
213       Если (state_count > max_state_count)
214         Вызывает raise_error(traits_inst, regex_constants::error_complexity)
215       Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
216         Записывает в m_has_partial_match значение true
217       Объявляет — bool successful_unwind = unwind(false);
218       Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
219         Записывает в m_has_partial_match значение true
220       Если (!successful_unwind)
221         Возвращает m_recursive_result
206 Условие продолжения — (unwind(true))
225 Возвращает m_recursive_result
```

<a id="sym-1741601"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::extend_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 229 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::extend_stack()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 229–246

```
231 Если (used_block_count)
233   Операция — --used_block_count
234   Объявляет — saved_state* stack_base;
235   Объявляет — saved_state* backup_state;
236   Записывает в stack_base значение static_cast<saved_state*>(get_mem_block())
237   Записывает в backup_state значение reinterpret_cast<saved_state*>(reinterpret_cast<char*>(stack_base)+BOOST_REGEX_BLOCKSIZE)
238   Объявляет — saved_extra_block* block = static_cast<saved_extra_block*>(backup_state);
239   Операция — --block
240   Операция — (void) new (block) saved_extra_block(m_stack_base, m_backup_state)
241   Записывает в m_stack_base значение stack_base
242   Записывает в m_backup_state значение block
244 Иначе
245   Вызывает raise_error(traits_inst, regex_constants::error_stack)
```

<a id="sym-1741602"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_matched_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 249 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_matched_paren(int index,const sub_match<BidiIterator> & sub)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 249–262

```
252 Объявляет — saved_matched_paren<BidiIterator>* pmp = static_cast<saved_matched_paren<BidiIterator>*>(m_backup_state);
253 Операция — --pmp
254 Если (pmp < m_stack_base)
256   Вызывает extend_stack()
257   Записывает в pmp значение static_cast<saved_matched_paren<BidiIterator>*>(m_backup_state)
258   Операция — --pmp
260 Операция — (void) new (pmp)saved_matched_paren<BidiIterator>(index, sub)
261 Записывает в m_backup_state значение pmp
```

<a id="sym-1741603"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_case_change

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 265 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_case_change(bool c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 265–278

```
268 Объявляет — saved_change_case* pmp = static_cast<saved_change_case*>(m_backup_state);
269 Операция — --pmp
270 Если (pmp < m_stack_base)
272   Вызывает extend_stack()
273   Записывает в pmp значение static_cast<saved_change_case*>(m_backup_state)
274   Операция — --pmp
276 Операция — (void) new (pmp)saved_change_case(c)
277 Записывает в m_backup_state значение pmp
```

<a id="sym-1741604"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_stopper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 281 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_stopper()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 281–293

```
283 Объявляет — saved_state* pmp = m_backup_state;
284 Операция — --pmp
285 Если (pmp < m_stack_base)
287   Вызывает extend_stack()
288   Записывает в pmp значение m_backup_state
289   Операция — --pmp
291 Операция — (void) new (pmp)saved_state(saved_type_recurse)
292 Записывает в m_backup_state значение pmp
```

<a id="sym-1741605"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 296 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_assertion(const re_syntax_base * ps,bool positive)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 296–308

```
298 Объявляет — saved_assertion<BidiIterator>* pmp = static_cast<saved_assertion<BidiIterator>*>(m_backup_state);
299 Операция — --pmp
300 Если (pmp < m_stack_base)
302   Вызывает extend_stack()
303   Записывает в pmp значение static_cast<saved_assertion<BidiIterator>*>(m_backup_state)
304   Операция — --pmp
306 Операция — (void) new (pmp)saved_assertion<BidiIterator>(positive, ps, position)
307 Записывает в m_backup_state значение pmp
```

<a id="sym-1741606"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 311 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_alt(const re_syntax_base * ps)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 311–323

```
313 Объявляет — saved_position<BidiIterator>* pmp = static_cast<saved_position<BidiIterator>*>(m_backup_state);
314 Операция — --pmp
315 Если (pmp < m_stack_base)
317   Вызывает extend_stack()
318   Записывает в pmp значение static_cast<saved_position<BidiIterator>*>(m_backup_state)
319   Операция — --pmp
321 Операция — (void) new (pmp)saved_position<BidiIterator>(ps, position, saved_state_alt)
322 Записывает в m_backup_state значение pmp
```

<a id="sym-1741607"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_non_greedy_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 326 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_non_greedy_repeat(const re_syntax_base * ps)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 326–338

```
328 Объявляет — saved_position<BidiIterator>* pmp = static_cast<saved_position<BidiIterator>*>(m_backup_state);
329 Операция — --pmp
330 Если (pmp < m_stack_base)
332   Вызывает extend_stack()
333   Записывает в pmp значение static_cast<saved_position<BidiIterator>*>(m_backup_state)
334   Операция — --pmp
336 Операция — (void) new (pmp)saved_position<BidiIterator>(ps, position, saved_state_non_greedy_long_repeat)
337 Записывает в m_backup_state значение pmp
```

<a id="sym-1741608"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_repeater_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 341 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_repeater_count(int i,repeater_count<BidiIterator> ** s)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 341–353

```
343 Объявляет — saved_repeater<BidiIterator>* pmp = static_cast<saved_repeater<BidiIterator>*>(m_backup_state);
344 Операция — --pmp
345 Если (pmp < m_stack_base)
347   Вызывает extend_stack()
348   Записывает в pmp значение static_cast<saved_repeater<BidiIterator>*>(m_backup_state)
349   Операция — --pmp
351 Операция — (void) new (pmp)saved_repeater<BidiIterator>(i, s, position, this->recursion_stack.empty() ? (INT_MIN + 3) : this->recursion_stack.back().idx)
352 Записывает в m_backup_state значение pmp
```

<a id="sym-1741609"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 356 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_single_repeat(std::size_t c,const re_repeat * r,BidiIterator last_position,int state_id)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 356–368

```
358 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
359 Операция — --pmp
360 Если (pmp < m_stack_base)
362   Вызывает extend_stack()
363   Записывает в pmp значение static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state)
364   Операция — --pmp
366 Операция — (void) new (pmp)saved_single_repeat<BidiIterator>(c, r, last_position, state_id)
367 Записывает в m_backup_state значение pmp
```

<a id="sym-1741610"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 371 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion(int idx,const re_syntax_base * p,results_type * presults,results_type * presults2)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 371–383

```
373 Объявляет — saved_recursion<results_type>* pmp = static_cast<saved_recursion<results_type>*>(m_backup_state);
374 Операция — --pmp
375 Если (pmp < m_stack_base)
377   Вызывает extend_stack()
378   Записывает в pmp значение static_cast<saved_recursion<results_type>*>(m_backup_state)
379   Операция — --pmp
381 Операция — (void) new (pmp)saved_recursion<results_type>(idx, p, presults, presults2)
382 Записывает в m_backup_state значение pmp
```

<a id="sym-1741611"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 386 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 386–393

```
389 Вызывает push_case_change(this->icase)
390 Записывает в this->icase значение static_cast<const re_case*>(pstate)->icase
391 Записывает в pstate значение pstate->next.p
392 Возвращает true
```

<a id="sym-1741612"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 396 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST с фрагментами · строки 396–557

```
398 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
399 Записывает в icase значение static_cast<const re_brace*>(pstate)->icase
400 Выбор ветви — switch(index)
402   Ветка 0
403     Записывает в pstate значение pstate->next.p
404     Выходит из ближайшего цикла или switch — break;
405   Ветка -1
406   Ветка -2
409     Объявляет — const re_syntax_base* next_pstate = static_cast<const re_jump*>(pstate->next.p)->alt.p->next.p;
410     Записывает в pstate значение pstate->next.p->next.p
411     Вызывает push_assertion(next_pstate, index == -1)
412     Выходит из ближайшего цикла или switch — break;
414   Ветка -3
417     Объявляет — bool old_independent = m_independent;
418     Записывает в m_independent значение true
419     Объявляет — const re_syntax_base* next_pstate = static_cast<const re_jump*>(pstate->next.p)->alt.p->next.p;
420     Записывает в pstate значение pstate->next.p->next.p
421     Объявляет — bool r = false;
422     Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
423       Защищённый блок — try
424         Операция — #endif
425         Записывает в r значение match_all_states()
426         Если (!r && !m_independent)
430           Цикл с условием — while(unwind(false))
430             Операция — ;
431           Возвращает false
433         Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
435         Обработчик исключения — catch(...)
437           Записывает в pstate значение next_pstate
441           Цикл с условием — while(unwind(true))
442           Выбрасывает исключение — throw;
445     Записывает в pstate значение next_pstate
446     Записывает в m_independent значение old_independent
447     Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
448       Если (r && (m_match_flags & match_extra))
455         Объявляет — match_results<BidiIterator, Allocator> temp_match(*m_presult);
456         Объявляет — unsigned i;
457         Цикл — for(i = 0; i < temp_match.size(); ++i)
458           Вызывает (*m_presult)[i].get_captures().clear()
460         Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
461           Защищённый блок — try
462             Операция — #endif
463             Записывает в r значение match_all_states()
464             Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
466             Обработчик исключения — catch(...)
468               Записывает в pstate значение next_pstate
472               Цикл с условием — while(unwind(true))
473               Выбрасывает исключение — throw;
477         Цикл — for(i = 0; i < temp_match.size(); ++i)
479           Операция — typedef typename sub_match<BidiIterator>::capture_sequence_type seq;
480           Объявляет — seq& s1 = (*m_presult)[i].get_captures();
481           Объявляет — const seq& s2 = temp_match[i].captures();
482           Вызывает s1.insert( s1.end(), s2.begin(), s2.end())
489     Возвращает r
491   Ветка -4
494     Объявляет — const re_alt* alt = static_cast<const re_alt*>(pstate->next.p);
495     Вызывает BOOST_REGEX_ASSERT(alt->type == syntax_element_alt)
496     Записывает в pstate значение alt->next.p
497     Если (pstate->type == syntax_element_assert_backref)
499       Если (!match_assert_backref())
500         Записывает в pstate значение alt->alt.p
501       Выходит из ближайшего цикла или switch — break;
503     Иначе
506       Вызывает BOOST_REGEX_ASSERT(pstate->type == syntax_element_startmark)
507       Объявляет — bool negated = static_cast<const re_brace*>(pstate)->index == -2;
508       Объявляет — BidiIterator saved_position = position;
509       Объявляет — const re_syntax_base* next_pstate = static_cast<const re_jump*>(pstate->next.p)->alt.p->next.p;
510       Записывает в pstate значение pstate->next.p->next.p
511       Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
512         Защищённый блок — try
513           Операция — #endif
514           Объявляет — bool r = match_all_states();
515           Записывает в position значение saved_position
516           Если (negated)
517             Записывает в r значение !r
518           Если (r)
519             Записывает в pstate значение next_pstate
520           Иначе
521             Записывает в pstate значение alt->alt.p
522           Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
524           Обработчик исключения — catch(...)
526             Записывает в pstate значение next_pstate
530             Цикл с условием — while(unwind(true))
531             Выбрасывает исключение — throw;
534       Выходит из ближайшего цикла или switch — break;
537   Ветка -5
539     Вызывает push_matched_paren(0, (*m_presult)[0])
540     Вызывает m_presult->set_first(position, 0, true)
541     Записывает в pstate значение pstate->next.p
542     Выходит из ближайшего цикла или switch — break;
544   Ветка default
546     Вызывает BOOST_REGEX_ASSERT(index > 0)
547     Если ((m_match_flags & match_nosubs) == 0)
549       Вызывает push_matched_paren(index, (*m_presult)[index])
550       Вызывает m_presult->set_first(position, index)
552     Записывает в pstate значение pstate->next.p
553     Выходит из ближайшего цикла или switch — break;
556 Возвращает true
```

<a id="sym-1741613"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 560 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 560–594

```
562 Объявляет — bool take_first, take_second;
563 Объявляет — const re_alt* jmp = static_cast<const re_alt*>(pstate);
566 Если (position == last)
568   Записывает в take_first значение jmp->can_be_null & mask_take
569   Записывает в take_second значение jmp->can_be_null & mask_skip
571 Иначе
573   Записывает в take_first значение can_start(*position, jmp->_map, (unsigned char)mask_take)
574   Записывает в take_second значение can_start(*position, jmp->_map, (unsigned char)mask_skip)
577 Если (take_first)
581   Если (take_second)
583     Вызывает push_alt(jmp->alt.p)
585   Записывает в pstate значение pstate->next.p
586   Возвращает true
588 Если (take_second)
590   Записывает в pstate значение jmp->alt.p
591   Возвращает true
593 Возвращает false
```

<a id="sym-1741614"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 597 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 597–700

```
599 Ветка препроцессора — #ifdef BOOST_MSVC
600   Операция — #pragma warning(push)
601   Операция — #pragma warning(disable:4127 4244)
603 Ветка препроцессора — #ifdef BOOST_BORLANDC
604   Операция — #pragma option push -w-8008 -w-8066 -w-8004
606 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
609 Объявляет — bool take_first, take_second;
610 Если (position == last)
612   Записывает в take_first значение rep->can_be_null & mask_take
613   Записывает в take_second значение rep->can_be_null & mask_skip
615 Иначе
617   Записывает в take_first значение can_start(*position, rep->_map, (unsigned char)mask_take)
618   Записывает в take_second значение can_start(*position, rep->_map, (unsigned char)mask_skip)
621 Если ((m_backup_state->state_id != saved_state_repeater_count) || (static_cast<saved_repeater<BidiIterator>*>(m_backup_state)->count.get_id() != rep->state_id) || (next_count->get_id() != rep->state_id))
627   Вызывает push_repeater_count(rep->state_id, &next_count)
634 Вызывает next_count->check_null_repeat(position, rep->max)
636 Если (next_count->get_count() < rep->min)
639   Если (take_first)
642     Операция — ++(*next_count)
643     Записывает в pstate значение rep->next.p
644     Возвращает true
646   Возвращает false
649 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
650 Если (greedy)
653   Если ((next_count->get_count() < rep->max) && take_first)
655     Если (take_second)
658       Вызывает push_alt(rep->alt.p)
661     Операция — ++(*next_count)
662     Записывает в pstate значение rep->next.p
663     Возвращает true
665   Иначе
665     Если (take_second)
667       Записывает в pstate значение rep->alt.p
668       Возвращает true
670   Возвращает false
672 Иначе
675   Если (take_second)
677     Если ((next_count->get_count() < rep->max) && take_first)
680       Вызывает push_non_greedy_repeat(rep->next.p)
682     Записывает в pstate значение rep->alt.p
683     Возвращает true
685   Если ((next_count->get_count() < rep->max) && take_first)
688     Операция — ++(*next_count)
689     Записывает в pstate значение rep->next.p
690     Возвращает true
693 Возвращает false
694 Ветка препроцессора — #ifdef BOOST_BORLANDC
695   Операция — #pragma option pop
697 Ветка препроцессора — #ifdef BOOST_MSVC
698   Операция — #pragma warning(pop)
```

<a id="sym-1741615"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 703 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 703–745

```
705 Объявляет — std::size_t count = 0;
706 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
707 Объявляет — re_syntax_base* psingle = rep->next.p;
709 Цикл с условием — while(count < rep->min)
711   Записывает в pstate значение psingle
712   Если (!match_wild())
713     Возвращает false
714   Операция — ++count
716 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
717 Если (greedy)
720   Цикл с условием — while(count < rep->max)
722     Записывает в pstate значение psingle
723     Если (!match_wild())
724       Выходит из ближайшего цикла или switch — break;
725     Операция — ++count
728   Если ((rep->leading) && (count < rep->max))
729     Записывает в restart значение position
731   Если (count - rep->min)
732     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
734   Записывает в pstate значение rep->alt.p
735   Возвращает true
737 Иначе
740   Если (count < rep->max)
741     Вызывает push_single_repeat(count, rep, position, saved_state_rep_slow_dot)
742   Записывает в pstate значение rep->alt.p
743   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
```

<a id="sym-1741616"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 748 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 748–784

```
750 Если (m_match_flags & match_not_dot_null)
751   Возвращает match_dot_repeat_slow()
752 Если ((static_cast<const re_dot*>(pstate->next.p)->mask & match_any_mask) == 0)
753   Возвращает match_dot_repeat_slow()
755 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
756 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
757 Объявляет — std::size_t count = static_cast<std::size_t>((std::min)(static_cast<std::size_t>(::boost::BOOST_REGEX_DETAIL_NS::distance(position, last)), greedy ? rep->max : rep->min));
758 Если (rep->min > count)
760   Записывает в position значение last
761   Возвращает false
763 Вызывает std::advance(position, count)
765 Если (greedy)
767   Если ((rep->leading) && (count < rep->max))
768     Записывает в restart значение position
770   Если (count - rep->min)
771     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
773   Записывает в pstate значение rep->alt.p
774   Возвращает true
776 Иначе
779   Если (count < rep->max)
780     Вызывает push_single_repeat(count, rep, position, saved_state_rep_fast_dot)
781   Записывает в pstate значение rep->alt.p
782   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
```

<a id="sym-1741617"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 787 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 787–859

```
789 Ветка препроцессора — #ifdef BOOST_MSVC
790   Операция — #pragma warning(push)
791   Операция — #pragma warning(disable:4127)
793 Ветка препроцессора — #ifdef BOOST_BORLANDC
794   Операция — #pragma option push -w-8008 -w-8066 -w-8004
796 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
797 Вызывает BOOST_REGEX_ASSERT(1 == static_cast<const re_literal*>(rep->next.p)->length)
798 Объявляет — const char_type what = *reinterpret_cast<const char_type*>(static_cast<const re_literal*>(rep->next.p) + 1);
799 Объявляет — std::size_t count = 0;
803 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
804 Объявляет — std::size_t desired = greedy ? rep->max : rep->min;
805 Если (::boost::is_random_access_iterator<BidiIterator>::value)
807   Объявляет — BidiIterator end = position;
810   Объявляет — std::size_t len = (desired == (std::numeric_limits<std::size_t>::max)()) ? 0u : ::boost::BOOST_REGEX_DETAIL_NS::distance(position, last);
811   Если (desired >= len)
812     Записывает в end значение last
813   Иначе
814     Вызывает std::advance(end, desired)
815   Объявляет — BidiIterator origin(position);
816   Цикл с условием — while((position != end) && (traits_inst.translate(*position, icase) == what))
818     Операция — ++position
820   Записывает в count значение (unsigned)::boost::BOOST_REGEX_DETAIL_NS::distance(origin, position)
822 Иначе
824   Цикл с условием — while((count < desired) && (position != last) && (traits_inst.translate(*position, icase) == what))
826     Операция — ++position
827     Операция — ++count
831 Если (count < rep->min)
832   Возвращает false
834 Если (greedy)
836   Если ((rep->leading) && (count < rep->max))
837     Записывает в restart значение position
839   Если (count - rep->min)
840     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
842   Записывает в pstate значение rep->alt.p
843   Возвращает true
845 Иначе
848   Если (count < rep->max)
849     Вызывает push_single_repeat(count, rep, position, saved_state_rep_char)
850   Записывает в pstate значение rep->alt.p
851   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
853 Ветка препроцессора — #ifdef BOOST_BORLANDC
854   Операция — #pragma option pop
856 Ветка препроцессора — #ifdef BOOST_MSVC
857   Операция — #pragma warning(pop)
```

<a id="sym-1741618"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 862 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 862–933

```
864 Ветка препроцессора — #ifdef BOOST_MSVC
865   Операция — #pragma warning(push)
866   Операция — #pragma warning(disable:4127)
868 Ветка препроцессора — #ifdef BOOST_BORLANDC
869   Операция — #pragma option push -w-8008 -w-8066 -w-8004
871 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
872 Объявляет — const unsigned char* map = static_cast<const re_set*>(rep->next.p)->_map;
873 Объявляет — std::size_t count = 0;
877 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
878 Объявляет — std::size_t desired = greedy ? rep->max : rep->min;
879 Если (::boost::is_random_access_iterator<BidiIterator>::value)
881   Объявляет — BidiIterator end = position;
884   Объявляет — std::size_t len = (desired == (std::numeric_limits<std::size_t>::max)()) ? 0u : ::boost::BOOST_REGEX_DETAIL_NS::distance(position, last);
885   Если (desired >= len)
886     Записывает в end значение last
887   Иначе
888     Вызывает std::advance(end, desired)
889   Объявляет — BidiIterator origin(position);
890   Цикл с условием — while((position != end) && map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
892     Операция — ++position
894   Записывает в count значение (unsigned)::boost::BOOST_REGEX_DETAIL_NS::distance(origin, position)
896 Иначе
898   Цикл с условием — while((count < desired) && (position != last) && map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
900     Операция — ++position
901     Операция — ++count
905 Если (count < rep->min)
906   Возвращает false
908 Если (greedy)
910   Если ((rep->leading) && (count < rep->max))
911     Записывает в restart значение position
913   Если (count - rep->min)
914     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
916   Записывает в pstate значение rep->alt.p
917   Возвращает true
919 Иначе
922   Если (count < rep->max)
923     Вызывает push_single_repeat(count, rep, position, saved_state_rep_short_set)
924   Записывает в pstate значение rep->alt.p
925   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
927 Ветка препроцессора — #ifdef BOOST_BORLANDC
928   Операция — #pragma option pop
930 Ветка препроцессора — #ifdef BOOST_MSVC
931   Операция — #pragma warning(pop)
```

<a id="sym-1741619"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 936 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 936–1008

```
938 Ветка препроцессора — #ifdef BOOST_MSVC
939   Операция — #pragma warning(push)
940   Операция — #pragma warning(disable:4127)
942 Ветка препроцессора — #ifdef BOOST_BORLANDC
943   Операция — #pragma option push -w-8008 -w-8066 -w-8004
945 Операция — typedef typename traits::char_class_type m_type;
946 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
947 Объявляет — const re_set_long<m_type>* set = static_cast<const re_set_long<m_type>*>(pstate->next.p);
948 Объявляет — std::size_t count = 0;
952 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
953 Объявляет — std::size_t desired = greedy ? rep->max : rep->min;
954 Если (::boost::is_random_access_iterator<BidiIterator>::value)
956   Объявляет — BidiIterator end = position;
959   Объявляет — std::size_t len = (desired == (std::numeric_limits<std::size_t>::max)()) ? 0u : ::boost::BOOST_REGEX_DETAIL_NS::distance(position, last);
960   Если (desired >= len)
961     Записывает в end значение last
962   Иначе
963     Вызывает std::advance(end, desired)
964   Объявляет — BidiIterator origin(position);
965   Цикл с условием — while((position != end) && (position != re_is_set_member(position, last, set, re.get_data(), icase)))
967     Операция — ++position
969   Записывает в count значение (unsigned)::boost::BOOST_REGEX_DETAIL_NS::distance(origin, position)
971 Иначе
973   Цикл с условием — while((count < desired) && (position != last) && (position != re_is_set_member(position, last, set, re.get_data(), icase)))
975     Операция — ++position
976     Операция — ++count
980 Если (count < rep->min)
981   Возвращает false
983 Если (greedy)
985   Если ((rep->leading) && (count < rep->max))
986     Записывает в restart значение position
988   Если (count - rep->min)
989     Вызывает push_single_repeat(count, rep, position, saved_state_greedy_single_repeat)
991   Записывает в pstate значение rep->alt.p
992   Возвращает true
994 Иначе
997   Если (count < rep->max)
998     Вызывает push_single_repeat(count, rep, position, saved_state_rep_long_set)
999   Записывает в pstate значение rep->alt.p
1000   Возвращает (position == last) ? (rep->can_be_null & mask_skip) : can_start(*position, rep->_map, mask_skip)
1002 Ветка препроцессора — #ifdef BOOST_BORLANDC
1003   Операция — #pragma option pop
1005 Ветка препроцессора — #ifdef BOOST_MSVC
1006   Операция — #pragma warning(pop)
```

<a id="sym-1741620"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1011 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1011–1050

```
1013 Вызывает BOOST_REGEX_ASSERT(pstate->type == syntax_element_recurse)
1018 Цикл — for(typename std::vector<recursion_info<results_type> >::reverse_iterator i = recursion_stack.rbegin(); i != recursion_stack.rend(); ++i)
1020   Если (i->idx == static_cast<const re_brace*>(static_cast<const re_jump*>(pstate)->alt.p)->index)
1022     Если (i->location_of_start == position)
1023       Возвращает false
1024     Выходит из ближайшего цикла или switch — break;
1030 Вызывает push_recursion_pop()
1034 Если (recursion_stack.capacity() == 0)
1036   Вызывает recursion_stack.reserve(50)
1038 Вызывает recursion_stack.push_back(recursion_info<results_type>())
1039 Записывает в recursion_stack.back().preturn_address значение pstate->next.p
1040 Записывает в recursion_stack.back().results значение *m_presult
1041 Записывает в pstate значение static_cast<const re_jump*>(pstate)->alt.p
1042 Записывает в recursion_stack.back().idx значение static_cast<const re_brace*>(pstate)->index
1043 Записывает в recursion_stack.back().location_of_start значение position
1046 Вызывает push_repeater_count(-(2 + static_cast<const re_brace*>(pstate)->index), &next_count)
1049 Возвращает true
```

<a id="sym-1741621"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1053 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1053–1083

```
1055 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
1056 Записывает в icase значение static_cast<const re_brace*>(pstate)->icase
1057 Если (index > 0)
1059   Если ((m_match_flags & match_nosubs) == 0)
1061     Вызывает m_presult->set_second(position, index)
1063   Если (!recursion_stack.empty())
1065     Если (index == recursion_stack.back().idx)
1067       Записывает в pstate значение recursion_stack.back().preturn_address
1068       Записывает в *m_presult значение recursion_stack.back().results
1069       Вызывает push_recursion(recursion_stack.back().idx, recursion_stack.back().preturn_address, m_presult, &recursion_stack.back().results)
1070       Вызывает recursion_stack.pop_back()
1071       Вызывает push_repeater_count(-(2 + index), &next_count)
1075 Иначе
1075   Если ((index < 0) && (index != -4))
1078     Записывает в pstate значение 0
1079     Возвращает true
1081 Записывает в pstate значение pstate->next.p
1082 Возвращает true
```

<a id="sym-1741622"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1086 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1086–1121

```
1088 Если (!recursion_stack.empty())
1090   Вызывает BOOST_REGEX_ASSERT(0 == recursion_stack.back().idx)
1091   Записывает в pstate значение recursion_stack.back().preturn_address
1092   Вызывает push_recursion(recursion_stack.back().idx, recursion_stack.back().preturn_address, m_presult, &recursion_stack.back().results)
1093   Записывает в *m_presult значение recursion_stack.back().results
1094   Вызывает recursion_stack.pop_back()
1095   Возвращает true
1097 Если ((m_match_flags & match_not_null) && (position == (*m_presult)[0].first))
1098   Возвращает false
1099 Если ((m_match_flags & match_all) && (position != last))
1100   Возвращает false
1101 Если ((m_match_flags & regex_constants::match_not_initial_null) && (position == search_base))
1102   Возвращает false
1103 Вызывает m_presult->set_second(position)
1104 Записывает в pstate значение 0
1105 Записывает в m_has_found_match значение true
1106 Если ((m_match_flags & match_posix) == match_posix)
1108   Вызывает m_result.maybe_assign(*m_presult)
1109   Если ((m_match_flags & match_any) == 0)
1110     Возвращает false
1112 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
1113   Если (match_extra & m_match_flags)
1115     Цикл — for(unsigned i = 0; i < m_presult->size(); ++i)
1116       Если ((*m_presult)[i].matched)
1117         Вызывает ((*m_presult)[i]).get_captures().push_back((*m_presult)[i])
1120 Возвращает true
```

<a id="sym-1741623"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1124 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1124–1160

```
1131 Выбор ветви — switch(static_cast<const re_commit*>(pstate)->action)
1133   Ветка commit_commit
1134     Записывает в restart значение last
1135     Выходит из ближайшего цикла или switch — break;
1136   Ветка commit_skip
1137     Если (base != position)
1139       Записывает в restart значение position
1141       Операция — --restart
1143     Выходит из ближайшего цикла или switch — break;
1144   Ветка commit_prune
1145     Выходит из ближайшего цикла или switch — break;
1148 Объявляет — saved_state* pmp = m_backup_state;
1149 Операция — --pmp
1150 Если (pmp < m_stack_base)
1152   Вызывает extend_stack()
1153   Записывает в pmp значение m_backup_state
1154   Операция — --pmp
1156 Операция — (void) new (pmp)saved_state(16)
1157 Записывает в m_backup_state значение pmp
1158 Записывает в pstate значение pstate->next.p
1159 Возвращает true
```

<a id="sym-1741624"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1163 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1163–1178

```
1166 Объявляет — saved_state* pmp = m_backup_state;
1167 Операция — --pmp
1168 Если (pmp < m_stack_base)
1170   Вызывает extend_stack()
1171   Записывает в pmp значение m_backup_state
1172   Операция — --pmp
1174 Операция — (void) new (pmp)saved_state(17)
1175 Записывает в m_backup_state значение pmp
1176 Записывает в pstate значение pstate->next.p
1177 Возвращает true
```

<a id="sym-1741625"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1181 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren(int index,bool have_match)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1181–1223

```
1183 Цикл с условием — while(pstate)
1185   Если (pstate->type == syntax_element_endmark)
1187     Если (static_cast<const re_brace*>(pstate)->index == index)
1189       Если (have_match)
1190         Возвращает this->match_endmark()
1191       Записывает в pstate значение pstate->next.p
1192       Возвращает true
1194     Иначе
1198       Объявляет — const re_syntax_base* sp = pstate;
1199       Вызывает match_endmark()
1200       Если (!pstate)
1202         Вызывает unwind(true)
1205         Если (!pstate)
1206           Записывает в pstate значение sp->next.p
1209     Переходит к следующей итерации — continue;
1211   Иначе
1211     Если (pstate->type == syntax_element_match)
1212       Возвращает true
1213     Иначе
1213       Если (pstate->type == syntax_element_startmark)
1215         Объявляет — int idx = static_cast<const re_brace*>(pstate)->index;
1216         Записывает в pstate значение pstate->next.p
1217         Вызывает skip_until_paren(idx, false)
1218         Переходит к следующей итерации — continue;
1220   Записывает в pstate значение pstate->next.p
1222 Возвращает true
```

<a id="sym-1741626"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1233 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind(bool have_match)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST с фрагментами · строки 1233–1275

```
1235 Объявляет — static unwind_proc_type const s_unwind_table[19] = { &perl_matcher<BidiIterator, Allocator, traits>::unwind_end, &perl_matcher<BidiIterator, Allocator, traits>::unwind_paren, &perl_matcher<BidiIterator, Allocator, traits>::unwind_recursion_stopper, &perl_matcher<BidiIterator, Allocator, traits>::unwind_assertion, &perl_matcher<BidiIterator, Allocator, traits>::unwind_alt, &perl_matcher<BidiIterator, Allocator, traits>::unwind_repeater_counter, &perl_matcher<BidiIterator, Allocator, traits>::unwind_extra_block, &perl_matcher<BidiIterator, Allocator, traits>::unwind_greedy_single_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_slow_dot_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_fast_dot_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_char_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_short_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_long_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_non_greedy_repeat, &perl_matcher<BidiIterator, Allocator, traits>::unwind_recursion, &perl_matcher<BidiIterator, Allocator, traits>::unwind_recursion_pop, &perl_matcher<BidiIterator, Allocator, traits>::unwind_commit, &perl_matcher<BidiIterator, Allocator, traits>::unwind_then, &perl_matcher<BidiIterator, Allocator, traits>::unwind_case, };
1258 Записывает в m_recursive_result значение have_match
1259 Записывает в m_unwound_lookahead значение false
1260 Записывает в m_unwound_alt значение false
1261 Объявляет — unwind_proc_type unwinder;
1262 Объявляет — bool cont;
1266 Тело цикла — do
1268   Записывает в unwinder значение s_unwind_table[m_backup_state->state_id]
1269   Записывает в cont значение (this->*unwinder)(m_recursive_result)
1266 Условие продолжения — (cont)
1274 Возвращает pstate ? true : false
```

<a id="sym-1741627"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1278 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_end(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1278–1282

```
1280 Записывает в pstate значение 0
1281 Возвращает false
```

<a id="sym-1741628"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1285 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_case(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1285–1292

```
1287 Объявляет — saved_change_case* pmp = static_cast<saved_change_case*>(m_backup_state);
1288 Записывает в icase значение pmp->icase
1289 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1290 Записывает в m_backup_state значение pmp
1291 Возвращает true
```

<a id="sym-1741629"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1295 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_paren(bool have_match)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST с фрагментами · строки 1295–1315

```
1297 Объявляет — saved_matched_paren<BidiIterator>* pmp = static_cast<saved_matched_paren<BidiIterator>*>(m_backup_state);
1299 Если (!have_match)
1301   Вызывает m_presult->set_first(pmp->sub.first, pmp->index, pmp->index == 0)
1302   Вызывает m_presult->set_second(pmp->sub.second, pmp->index, pmp->sub.matched, pmp->index == 0)
1304 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
1308   Объявляет — else if(pmp->sub.matched && (match_extra & m_match_flags))
1309   Вызывает ((*m_presult)[pmp->index]).get_captures().push_back(pmp->sub)
1312 Записывает в m_backup_state значение pmp+1
1313 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp)
1314 Возвращает true
```

<a id="sym-1741630"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_stopper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1318 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_stopper(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1318–1323

```
1320 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(m_backup_state++)
1321 Записывает в pstate значение 0
1322 Возвращает false
```

<a id="sym-1741631"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1326 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_assertion(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1326–1337

```
1328 Объявляет — saved_assertion<BidiIterator>* pmp = static_cast<saved_assertion<BidiIterator>*>(m_backup_state);
1329 Записывает в pstate значение pmp->pstate
1330 Записывает в position значение pmp->position
1331 Объявляет — bool result = (r == pmp->positive);
1332 Записывает в m_recursive_result значение pmp->positive ? r : !r
1333 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1334 Записывает в m_backup_state значение pmp
1335 Записывает в m_unwound_lookahead значение true
1336 Возвращает !result
```

<a id="sym-1741632"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1340 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_alt(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1340–1352

```
1342 Объявляет — saved_position<BidiIterator>* pmp = static_cast<saved_position<BidiIterator>*>(m_backup_state);
1343 Если (!r)
1345   Записывает в pstate значение pmp->pstate
1346   Записывает в position значение pmp->position
1348 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1349 Записывает в m_backup_state значение pmp
1350 Записывает в m_unwound_alt значение !r
1351 Возвращает r
```

<a id="sym-1741633"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_repeater_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1355 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_repeater_counter(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1355–1362

```
1357 Операция — ++used_block_count
1358 Объявляет — saved_repeater<BidiIterator>* pmp = static_cast<saved_repeater<BidiIterator>*>(m_backup_state);
1359 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1360 Записывает в m_backup_state значение pmp
1361 Возвращает true
```

<a id="sym-1741634"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_extra_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1365 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_extra_block(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1365–1374

```
1367 Объявляет — saved_extra_block* pmp = static_cast<saved_extra_block*>(m_backup_state);
1368 Объявляет — void* condemmed = m_stack_base;
1369 Записывает в m_stack_base значение pmp->base
1370 Записывает в m_backup_state значение pmp->end
1371 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp)
1372 Вызывает put_mem_block(condemmed)
1373 Возвращает true
```

<a id="sym-1741635"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::destroy_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1377 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::destroy_single_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1377–1382

```
1379 Объявляет — saved_single_repeat<BidiIterator>* p = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1380 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(p++)
1381 Записывает в m_backup_state значение p
```

<a id="sym-1741636"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_greedy_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1385 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_greedy_single_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1385–1431

```
1387 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1390 Если (r)
1392   Вызывает destroy_single_repeat()
1393   Возвращает true
1396 Объявляет — const re_repeat* rep = pmp->rep;
1397 Объявляет — std::size_t count = pmp->count;
1398 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1399 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1401 Обновляет count операцией -= с rep->min
1403 Если ((m_match_flags & match_partial) && (position == last))
1404   Записывает в m_has_partial_match значение true
1406 Вызывает BOOST_REGEX_ASSERT(count)
1407 Записывает в position значение pmp->last_position
1410 Тело цикла — do
1412   Операция — --position
1413   Операция — --count
1414   Операция — ++state_count
1410 Условие продолжения — (count && !can_start(*position, rep->_map, mask_skip))
1418 Если (count == 0)
1420   Вызывает destroy_single_repeat()
1421   Если (!can_start(*position, rep->_map, mask_skip))
1422     Возвращает true
1424 Иначе
1426   Записывает в pmp->count значение count + rep->min
1427   Записывает в pmp->last_position значение position
1429 Записывает в pstate значение rep->alt.p
1430 Возвращает false
```

<a id="sym-1741637"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_slow_dot_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1434 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_slow_dot_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1434–1495

```
1436 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1439 Если (r)
1441   Вызывает destroy_single_repeat()
1442   Возвращает true
1445 Объявляет — const re_repeat* rep = pmp->rep;
1446 Объявляет — std::size_t count = pmp->count;
1447 Вызывает BOOST_REGEX_ASSERT(rep->type == syntax_element_dot_rep)
1448 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1449 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1450 Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_wild)
1452 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1453 Записывает в pstate значение rep->next.p
1454 Записывает в position значение pmp->last_position
1456 Если (position != last)
1459   Тело цикла — do
1461     Если (!match_wild())
1464       Вызывает destroy_single_repeat()
1465       Возвращает true
1467     Операция — ++count
1468     Операция — ++state_count
1469     Записывает в pstate значение rep->next.p
1459   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1472 Если (position == last)
1475   Вызывает destroy_single_repeat()
1476   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1477     Записывает в m_has_partial_match значение true
1478   Если (0 == (rep->can_be_null & mask_skip))
1479     Возвращает true
1481 Иначе
1481   Если (count == rep->max)
1484     Вызывает destroy_single_repeat()
1485     Если (!can_start(*position, rep->_map, mask_skip))
1486       Возвращает true
1488   Иначе
1490     Записывает в pmp->count значение count
1491     Записывает в pmp->last_position значение position
1493 Записывает в pstate значение rep->alt.p
1494 Возвращает false
```

<a id="sym-1741638"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_fast_dot_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1498 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_fast_dot_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1498–1552

```
1500 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1503 Если (r)
1505   Вызывает destroy_single_repeat()
1506   Возвращает true
1509 Объявляет — const re_repeat* rep = pmp->rep;
1510 Объявляет — std::size_t count = pmp->count;
1512 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1513 Записывает в position значение pmp->last_position
1514 Если (position != last)
1518   Тело цикла — do
1520     Операция — ++position
1521     Операция — ++count
1522     Операция — ++state_count
1518   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1527 Если ((rep->leading) && (count < rep->max))
1528   Записывает в restart значение position
1529 Если (position == last)
1532   Вызывает destroy_single_repeat()
1533   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1534     Записывает в m_has_partial_match значение true
1535   Если (0 == (rep->can_be_null & mask_skip))
1536     Возвращает true
1538 Иначе
1538   Если (count == rep->max)
1541     Вызывает destroy_single_repeat()
1542     Если (!can_start(*position, rep->_map, mask_skip))
1543       Возвращает true
1545   Иначе
1547     Записывает в pmp->count значение count
1548     Записывает в pmp->last_position значение position
1550 Записывает в pstate значение rep->alt.p
1551 Возвращает false
```

<a id="sym-1741639"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_char_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1555 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_char_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1555–1621

```
1557 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1560 Если (r)
1562   Вызывает destroy_single_repeat()
1563   Возвращает true
1566 Объявляет — const re_repeat* rep = pmp->rep;
1567 Объявляет — std::size_t count = pmp->count;
1568 Записывает в pstate значение rep->next.p
1569 Объявляет — const char_type what = *reinterpret_cast<const char_type*>(static_cast<const re_literal*>(pstate) + 1);
1570 Записывает в position значение pmp->last_position
1572 Вызывает BOOST_REGEX_ASSERT(rep->type == syntax_element_char_rep)
1573 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1574 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1575 Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_literal)
1576 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1578 Если (position != last)
1581   Тело цикла — do
1583     Если (traits_inst.translate(*position, icase) != what)
1586       Вызывает destroy_single_repeat()
1587       Возвращает true
1589     Операция — ++count
1590     Операция — ++ position
1591     Операция — ++state_count
1592     Записывает в pstate значение rep->next.p
1581   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1596 Если ((rep->leading) && (count < rep->max))
1597   Записывает в restart значение position
1598 Если (position == last)
1601   Вызывает destroy_single_repeat()
1602   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1603     Записывает в m_has_partial_match значение true
1604   Если (0 == (rep->can_be_null & mask_skip))
1605     Возвращает true
1607 Иначе
1607   Если (count == rep->max)
1610     Вызывает destroy_single_repeat()
1611     Если (!can_start(*position, rep->_map, mask_skip))
1612       Возвращает true
1614   Иначе
1616     Записывает в pmp->count значение count
1617     Записывает в pmp->last_position значение position
1619 Записывает в pstate значение rep->alt.p
1620 Возвращает false
```

<a id="sym-1741640"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_short_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1624 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_short_set_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1624–1690

```
1626 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1629 Если (r)
1631   Вызывает destroy_single_repeat()
1632   Возвращает true
1635 Объявляет — const re_repeat* rep = pmp->rep;
1636 Объявляет — std::size_t count = pmp->count;
1637 Записывает в pstate значение rep->next.p
1638 Объявляет — const unsigned char* map = static_cast<const re_set*>(rep->next.p)->_map;
1639 Записывает в position значение pmp->last_position
1641 Вызывает BOOST_REGEX_ASSERT(rep->type == syntax_element_short_set_rep)
1642 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1643 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1644 Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_set)
1645 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1647 Если (position != last)
1650   Тело цикла — do
1652     Если (!map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
1655       Вызывает destroy_single_repeat()
1656       Возвращает true
1658     Операция — ++count
1659     Операция — ++ position
1660     Операция — ++state_count
1661     Записывает в pstate значение rep->next.p
1650   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1665 Если ((rep->leading) && (count < rep->max))
1666   Записывает в restart значение position
1667 Если (position == last)
1670   Вызывает destroy_single_repeat()
1671   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1672     Записывает в m_has_partial_match значение true
1673   Если (0 == (rep->can_be_null & mask_skip))
1674     Возвращает true
1676 Иначе
1676   Если (count == rep->max)
1679     Вызывает destroy_single_repeat()
1680     Если (!can_start(*position, rep->_map, mask_skip))
1681       Возвращает true
1683   Иначе
1685     Записывает в pmp->count значение count
1686     Записывает в pmp->last_position значение position
1688 Записывает в pstate значение rep->alt.p
1689 Возвращает false
```

<a id="sym-1741641"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_long_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1693 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_long_set_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1693–1760

```
1695 Операция — typedef typename traits::char_class_type m_type;
1696 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1699 Если (r)
1701   Вызывает destroy_single_repeat()
1702   Возвращает true
1705 Объявляет — const re_repeat* rep = pmp->rep;
1706 Объявляет — std::size_t count = pmp->count;
1707 Записывает в pstate значение rep->next.p
1708 Объявляет — const re_set_long<m_type>* set = static_cast<const re_set_long<m_type>*>(pstate);
1709 Записывает в position значение pmp->last_position
1711 Вызывает BOOST_REGEX_ASSERT(rep->type == syntax_element_long_set_rep)
1712 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1713 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1714 Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_long_set)
1715 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1717 Если (position != last)
1720   Тело цикла — do
1722     Если (position == re_is_set_member(position, last, set, re.get_data(), icase))
1725       Вызывает destroy_single_repeat()
1726       Возвращает true
1728     Операция — ++position
1729     Операция — ++count
1730     Операция — ++state_count
1731     Записывает в pstate значение rep->next.p
1720   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1735 Если ((rep->leading) && (count < rep->max))
1736   Записывает в restart значение position
1737 Если (position == last)
1740   Вызывает destroy_single_repeat()
1741   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1742     Записывает в m_has_partial_match значение true
1743   Если (0 == (rep->can_be_null & mask_skip))
1744     Возвращает true
1746 Иначе
1746   Если (count == rep->max)
1749     Вызывает destroy_single_repeat()
1750     Если (!can_start(*position, rep->_map, mask_skip))
1751       Возвращает true
1753   Иначе
1755     Записывает в pmp->count значение count
1756     Записывает в pmp->last_position значение position
1758 Записывает в pstate значение rep->alt.p
1759 Возвращает false
```

<a id="sym-1741642"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_non_greedy_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1763 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_non_greedy_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1763–1775

```
1765 Объявляет — saved_position<BidiIterator>* pmp = static_cast<saved_position<BidiIterator>*>(m_backup_state);
1766 Если (!r)
1768   Записывает в position значение pmp->position
1769   Записывает в pstate значение pmp->pstate
1770   Операция — ++(*next_count)
1772 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1773 Записывает в m_backup_state значение pmp
1774 Возвращает r
```

<a id="sym-1741643"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1778 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1778–1796

```
1783 Объявляет — saved_recursion<results_type>* pmp = static_cast<saved_recursion<results_type>*>(m_backup_state);
1784 Если (!r)
1786   Вызывает recursion_stack.push_back(recursion_info<results_type>())
1787   Записывает в recursion_stack.back().idx значение pmp->recursion_id
1788   Записывает в recursion_stack.back().preturn_address значение pmp->preturn_address
1789   Записывает в recursion_stack.back().results значение pmp->prior_results
1790   Записывает в recursion_stack.back().location_of_start значение position
1791   Записывает в *m_presult значение pmp->internal_results
1793 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1794 Записывает в m_backup_state значение pmp
1795 Возвращает true
```

<a id="sym-1741644"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1799 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_pop(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1799–1813

```
1803 Объявляет — saved_state* pmp = static_cast<saved_state*>(m_backup_state);
1804 Если (!r && !recursion_stack.empty())
1806   Записывает в *m_presult значение recursion_stack.back().results
1807   Записывает в position значение recursion_stack.back().location_of_start
1808   Вызывает recursion_stack.pop_back()
1810 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1811 Записывает в m_backup_state значение pmp
1812 Возвращает true
```

<a id="sym-1741645"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1816 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_pop()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1816–1828

```
1818 Объявляет — saved_state* pmp = static_cast<saved_state*>(m_backup_state);
1819 Операция — --pmp
1820 Если (pmp < m_stack_base)
1822   Вызывает extend_stack()
1823   Записывает в pmp значение static_cast<saved_state*>(m_backup_state)
1824   Операция — --pmp
1826 Операция — (void) new (pmp)saved_state(15)
1827 Записывает в m_backup_state значение pmp
```

<a id="sym-1741646"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1831 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_commit(bool b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1831–1856

```
1833 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(m_backup_state++)
1834 Цикл с условием — while(unwind(b) && !m_unwound_lookahead)
1835 Если (m_unwound_lookahead && pstate)
1841   Записывает в m_unwound_lookahead значение false
1842   Объявляет — saved_state* pmp = m_backup_state;
1843   Операция — --pmp
1844   Если (pmp < m_stack_base)
1846     Вызывает extend_stack()
1847     Записывает в pmp значение m_backup_state
1848     Операция — --pmp
1850   Операция — (void) new (pmp)saved_state(16)
1851   Записывает в m_backup_state значение pmp
1854 Записывает в m_independent значение false
1855 Возвращает false
```

<a id="sym-1741647"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_non_recursive.hpp, строка 1859 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_then(bool b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1859–1870

```
1862 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(m_backup_state++)
1863 Объявляет — bool result = false;
1864 Цикл с условием — while((result = unwind(b)) && !m_unwound_alt)
1867 Если (result && m_unwound_alt)
1868   Вызывает unwind(b)
1869 Возвращает false
```

<a id="sym-1741648"></a>

## boost::BOOST_REGEX_DETAIL_NS::backup_subex::backup_subex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 49 · function

```
boost::BOOST_REGEX_DETAIL_NS::backup_subex::backup_subex(const match_results<BidiIterator,A> & w,int i)
```

AST · строки 49–50

```
50 Инициализирует — : index(i), sub(w[i], false)
50 Пустое тело функции.
```

<a id="sym-1741649"></a>

## boost::BOOST_REGEX_DETAIL_NS::backup_subex::restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 52 · function

```
void boost::BOOST_REGEX_DETAIL_NS::backup_subex::restore(match_results<BidiIterator,A> & w)
```

AST · строки 52–56

```
54 Вызывает w.set_first(sub.first, index, index == 0)
55 Вызывает w.set_second(sub.second, index, sub.matched, index == 0)
```

<a id="sym-1741650"></a>

## boost::BOOST_REGEX_DETAIL_NS::backup_subex::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 57 · function

```
const sub_match<BidiIterator> & boost::BOOST_REGEX_DETAIL_NS::backup_subex::get()
```

Границы Ctags · строки 57–57

```
57 Возвращает sub
```

<a id="sym-1741651"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 61 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_all_states()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST с фрагментами · строки 61–119

```
63 Объявляет — static matcher_proc_type const s_match_vtable[34] = { (&perl_matcher<BidiIterator, Allocator, traits>::match_startmark), &perl_matcher<BidiIterator, Allocator, traits>::match_endmark, &perl_matcher<BidiIterator, Allocator, traits>::match_literal, &perl_matcher<BidiIterator, Allocator, traits>::match_start_line, &perl_matcher<BidiIterator, Allocator, traits>::match_end_line, &perl_matcher<BidiIterator, Allocator, traits>::match_wild, &perl_matcher<BidiIterator, Allocator, traits>::match_match, &perl_matcher<BidiIterator, Allocator, traits>::match_word_boundary, &perl_matcher<BidiIterator, Allocator, traits>::match_within_word, &perl_matcher<BidiIterator, Allocator, traits>::match_word_start, &perl_matcher<BidiIterator, Allocator, traits>::match_word_end, &perl_matcher<BidiIterator, Allocator, traits>::match_buffer_start, &perl_matcher<BidiIterator, Allocator, traits>::match_buffer_end, &perl_matcher<BidiIterator, Allocator, traits>::match_backref, &perl_matcher<BidiIterator, Allocator, traits>::match_long_set, &perl_matcher<BidiIterator, Allocator, traits>::match_set, &perl_matcher<BidiIterator, Allocator, traits>::match_jump, &perl_matcher<BidiIterator, Allocator, traits>::match_alt, &perl_matcher<BidiIterator, Allocator, traits>::match_rep, &perl_matcher<BidiIterator, Allocator, traits>::match_combining, &perl_matcher<BidiIterator, Allocator, traits>::match_soft_buffer_end, &perl_matcher<BidiIterator, Allocator, traits>::match_restart_continue, // Although this next line *should* be evaluated at compile time, in practice // some compilers (VC++) emit run-time initialisation which breaks thread // safety, so use a dispatch function instead: //(::boost::is_random_access_iterator<BidiIterator>::value ? &perl_matcher<BidiIterator, Allocator, traits>::match_dot_repeat_fast : &perl_matcher<BidiIterator, Allocator, traits>::match_dot_repeat_slow), &perl_matcher<BidiIterator, Allocator, traits>::match_dot_repeat_dispatch, &perl_matcher<BidiIterator, Allocator, traits>::match_char_repeat, &perl_matcher<BidiIterator, Allocator, traits>::match_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::match_long_set_repeat, &perl_matcher<BidiIterator, Allocator, traits>::match_backstep, &perl_matcher<BidiIterator, Allocator, traits>::match_assert_backref, &perl_matcher<BidiIterator, Allocator, traits>::match_toggle_case, &perl_matcher<BidiIterator, Allocator, traits>::match_recursion, &perl_matcher<BidiIterator, Allocator, traits>::match_fail, &perl_matcher<BidiIterator, Allocator, traits>::match_accept, &perl_matcher<BidiIterator, Allocator, traits>::match_commit, &perl_matcher<BidiIterator, Allocator, traits>::match_then, };
105 Если (state_count > max_state_count)
106   Вызывает raise_error(traits_inst, regex_constants::error_complexity)
107 Цикл с условием — while(pstate)
109   Объявляет — matcher_proc_type proc = s_match_vtable[pstate->type];
110   Операция — ++state_count
111   Если (!(this->*proc)())
113     Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
114       Записывает в m_has_partial_match значение true
115     Возвращает 0
118 Возвращает true
```

<a id="sym-1741652"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 122 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_startmark()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST с фрагментами · строки 122–263

```
124 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
125 Записывает в icase значение static_cast<const re_brace*>(pstate)->icase
126 Объявляет — bool r = true;
127 Выбор ветви — switch(index)
129   Ветка 0
130     Записывает в pstate значение pstate->next.p
131     Выходит из ближайшего цикла или switch — break;
132   Ветка -1
133   Ветка -2
136     Объявляет — BidiIterator old_position(position);
137     Объявляет — const re_syntax_base* next_pstate = static_cast<const re_jump*>(pstate->next.p)->alt.p->next.p;
138     Записывает в pstate значение pstate->next.p->next.p
139     Записывает в r значение match_all_states()
140     Записывает в pstate значение next_pstate
141     Записывает в position значение old_position
142     Если ((r && (index != -1)) || (!r && (index != -2)))
143       Записывает в r значение false
144     Иначе
145       Записывает в r значение true
146     Если (r && m_have_accept)
147       Записывает в r значение skip_until_paren(INT_MAX)
148     Выходит из ближайшего цикла или switch — break;
150   Ветка -3
153     Объявляет — bool old_independent = m_independent;
154     Записывает в m_independent значение true
155     Объявляет — const re_syntax_base* next_pstate = static_cast<const re_jump*>(pstate->next.p)->alt.p->next.p;
156     Записывает в pstate значение pstate->next.p->next.p
157     Объявляет — bool can_backtrack = m_can_backtrack;
158     Записывает в r значение match_all_states()
159     Если (r)
160       Записывает в m_can_backtrack значение can_backtrack
161     Записывает в pstate значение next_pstate
162     Записывает в m_independent значение old_independent
163     Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
164       Если (r && (m_match_flags & match_extra))
171         Объявляет — unsigned i;
172         Объявляет — match_results<BidiIterator, Allocator> tm(*m_presult);
173         Цикл — for(i = 0; i < tm.size(); ++i)
174           Вызывает (*m_presult)[i].get_captures().clear()
176         Записывает в r значение match_all_states()
178         Цикл — for(i = 0; i < tm.size(); ++i)
180           Операция — typedef typename sub_match<BidiIterator>::capture_sequence_type seq;
181           Объявляет — seq& s1 = (*m_presult)[i].get_captures();
182           Объявляет — const seq& s2 = tm[i].captures();
183           Вызывает s1.insert( s1.end(), s2.begin(), s2.end())
190     Если (r && m_have_accept)
191       Записывает в r значение skip_until_paren(INT_MAX)
192     Выходит из ближайшего цикла или switch — break;
194   Ветка -4
197     Объявляет — const re_alt* alt = static_cast<const re_alt*>(pstate->next.p);
198     Вызывает BOOST_REGEX_ASSERT(alt->type == syntax_element_alt)
199     Записывает в pstate значение alt->next.p
200     Если (pstate->type == syntax_element_assert_backref)
202       Если (!match_assert_backref())
203         Записывает в pstate значение alt->alt.p
204       Выходит из ближайшего цикла или switch — break;
206     Иначе
209       Вызывает BOOST_REGEX_ASSERT(pstate->type == syntax_element_startmark)
210       Объявляет — bool negated = static_cast<const re_brace*>(pstate)->index == -2;
211       Объявляет — BidiIterator saved_position = position;
212       Объявляет — const re_syntax_base* next_pstate = static_cast<const re_jump*>(pstate->next.p)->alt.p->next.p;
213       Записывает в pstate значение pstate->next.p->next.p
214       Объявляет — bool res = match_all_states();
215       Записывает в position значение saved_position
216       Если (negated)
217         Записывает в res значение !res
218       Если (res)
219         Записывает в pstate значение next_pstate
220       Иначе
221         Записывает в pstate значение alt->alt.p
222       Выходит из ближайшего цикла или switch — break;
225   Ветка -5
228     Объявляет — backup_subex<BidiIterator> sub(*m_presult, 0);
229     Вызывает m_presult->set_first(position, 0, true)
230     Записывает в pstate значение pstate->next.p
231     Записывает в r значение match_all_states()
232     Если (r == false)
233       Вызывает sub.restore(*m_presult)
234     Выходит из ближайшего цикла или switch — break;
236   Ветка default
238     Вызывает BOOST_REGEX_ASSERT(index > 0)
239     Если ((m_match_flags & match_nosubs) == 0)
241       Объявляет — backup_subex<BidiIterator> sub(*m_presult, index);
242       Вызывает m_presult->set_first(position, index)
243       Записывает в pstate значение pstate->next.p
244       Записывает в r значение match_all_states()
245       Если (r == false)
246         Вызывает sub.restore(*m_presult)
247       Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
251         Объявляет — else if(sub.get().matched && (match_extra & m_match_flags))
252         Вызывает ((*m_presult)[index]).get_captures().push_back(sub.get())
255     Иначе
257       Записывает в pstate значение pstate->next.p
259     Выходит из ближайшего цикла или switch — break;
262 Возвращает r
```

<a id="sym-1741653"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 266 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_alt()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 266–318

```
268 Объявляет — bool take_first, take_second;
269 Объявляет — const re_alt* jmp = static_cast<const re_alt*>(pstate);
272 Если (position == last)
274   Записывает в take_first значение jmp->can_be_null & mask_take
275   Записывает в take_second значение jmp->can_be_null & mask_skip
277 Иначе
279   Записывает в take_first значение can_start(*position, jmp->_map, (unsigned char)mask_take)
280   Записывает в take_second значение can_start(*position, jmp->_map, (unsigned char)mask_skip)
283 Если (take_first)
287   Если (take_second)
289     Объявляет — BidiIterator oldposition(position);
290     Объявляет — const re_syntax_base* old_pstate = jmp->alt.p;
291     Записывает в pstate значение pstate->next.p
292     Объявляет — bool oldcase = icase;
293     Записывает в m_have_then значение false
294     Если (!match_all_states())
296       Записывает в pstate значение old_pstate
297       Записывает в position значение oldposition
298       Записывает в icase значение oldcase
299       Если (m_have_then)
301         Записывает в m_can_backtrack значение true
302         Записывает в m_have_then значение false
303         Возвращает false
306     Записывает в m_have_then значение false
307     Возвращает m_can_backtrack
309   Записывает в pstate значение pstate->next.p
310   Возвращает true
312 Если (take_second)
314   Записывает в pstate значение jmp->alt.p
315   Возвращает true
317 Возвращает false
```

<a id="sym-1741654"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 321 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_rep()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 321–417

```
323 Ветка препроцессора — #ifdef BOOST_MSVC
324   Операция — #pragma warning(push)
325   Операция — #pragma warning(disable:4127 4244)
327 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
332 Объявляет — repeater_count<BidiIterator> r(rep->state_id, &next_count, position, this->recursion_stack.size() ? this->recursion_stack.back().idx : INT_MIN + 3);
338 Вызывает next_count->check_null_repeat(position, rep->max)
341 Объявляет — bool take_first, take_second;
342 Если (position == last)
344   Записывает в take_first значение rep->can_be_null & mask_take
345   Записывает в take_second значение rep->can_be_null & mask_skip
347 Иначе
349   Записывает в take_first значение can_start(*position, rep->_map, (unsigned char)mask_take)
350   Записывает в take_second значение can_start(*position, rep->_map, (unsigned char)mask_skip)
353 Если (next_count->get_count() < rep->min)
356   Если (take_first)
359     Операция — ++(*next_count)
360     Записывает в pstate значение rep->next.p
361     Возвращает match_all_states()
363   Возвращает false
365 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
366 Если (greedy)
369   Если ((next_count->get_count() < rep->max) && take_first)
372     Объявляет — BidiIterator pos = position;
374     Операция — ++(*next_count)
375     Записывает в pstate значение rep->next.p
376     Если (match_all_states())
377       Возвращает true
378     Если (!m_can_backtrack)
379       Возвращает false
381     Записывает в position значение pos
383   Если (take_second)
385     Записывает в pstate значение rep->alt.p
386     Возвращает true
388   Возвращает false
390 Иначе
393   Если (take_second)
396     Объявляет — BidiIterator pos = position;
397     Записывает в pstate значение rep->alt.p
398     Если (match_all_states())
399       Возвращает true
400     Если (!m_can_backtrack)
401       Возвращает false
403     Записывает в position значение pos
405   Если ((next_count->get_count() < rep->max) && take_first)
408     Операция — ++(*next_count)
409     Записывает в pstate значение rep->next.p
410     Возвращает match_all_states()
413 Возвращает false
414 Ветка препроцессора — #ifdef BOOST_MSVC
415   Операция — #pragma warning(pop)
```

<a id="sym-1741655"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 420 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_slow()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 420–478

```
422 Ветка препроцессора — #ifdef BOOST_MSVC
423   Операция — #pragma warning(push)
424   Операция — #pragma warning(disable:4127)
426 Объявляет — std::size_t count = 0;
427 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
428 Объявляет — re_syntax_base* psingle = rep->next.p;
430 Цикл с условием — while(count < rep->min)
432   Записывает в pstate значение psingle
433   Если (!match_wild())
434     Возвращает false
435   Операция — ++count
437 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
438 Если (greedy)
441   Цикл с условием — while(count < rep->max)
443     Записывает в pstate значение psingle
444     Если (!match_wild())
445       Выходит из ближайшего цикла или switch — break;
446     Операция — ++count
448   Если ((rep->leading) && (count < rep->max))
449     Записывает в restart значение position
450   Записывает в pstate значение rep
451   Возвращает backtrack_till_match(count - rep->min)
453 Иначе
456   Объявляет — BidiIterator save_pos;
457   Тело цикла — do
459     Если ((rep->leading) && (rep->max == UINT_MAX))
460       Записывает в restart значение position
461     Записывает в pstate значение rep->alt.p
462     Записывает в save_pos значение position
463     Операция — ++state_count
464     Если (match_all_states())
465       Возвращает true
466     Если ((count >= rep->max) || !m_can_backtrack)
467       Возвращает false
468     Операция — ++count
469     Записывает в pstate значение psingle
470     Записывает в position значение save_pos
471     Если (!match_wild())
472       Возвращает false
457   Условие продолжения — (true)
475 Ветка препроцессора — #ifdef BOOST_MSVC
476   Операция — #pragma warning(pop)
```

<a id="sym-1741656"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 481 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_dot_repeat_fast()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 481–541

```
483 Ветка препроцессора — #ifdef BOOST_MSVC
484   Операция — #pragma warning(push)
485   Операция — #pragma warning(disable:4127)
487 Если (m_match_flags & match_not_dot_null)
488   Возвращает match_dot_repeat_slow()
489 Если ((static_cast<const re_dot*>(pstate->next.p)->mask & match_any_mask) == 0)
490   Возвращает match_dot_repeat_slow()
494 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
495 Ветка препроцессора — #ifdef BOOST_MSVC
496   Операция — #pragma warning(push)
497   Операция — #pragma warning(disable:4267)
499 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
500 Объявляет — std::size_t count = (std::min)(static_cast<std::size_t>(::boost::BOOST_REGEX_DETAIL_NS::distance(position, last)), greedy ? rep->max : rep->min);
501 Если (rep->min > count)
503   Записывает в position значение last
504   Возвращает false
506 Вызывает std::advance(position, count)
507 Ветка препроцессора — #ifdef BOOST_MSVC
508   Операция — #pragma warning(pop)
510 Если ((rep->leading) && (count < rep->max) && greedy)
511   Записывает в restart значение position
512 Если (greedy)
513   Возвращает backtrack_till_match(count - rep->min)
516 Объявляет — BidiIterator save_pos;
517 Тело цикла — do
519   Цикл с условием — while((position != last) && (count < rep->max) && !can_start(*position, rep->_map, mask_skip))
521     Операция — ++position
522     Операция — ++count
524   Если ((rep->leading) && (rep->max == UINT_MAX))
525     Записывает в restart значение position
526   Записывает в pstate значение rep->alt.p
527   Записывает в save_pos значение position
528   Операция — ++state_count
529   Если (match_all_states())
530     Возвращает true
531   Если ((count >= rep->max) || !m_can_backtrack)
532     Возвращает false
533   Если (save_pos == last)
534     Возвращает false
535   Записывает в position значение ++save_pos
536   Операция — ++count
517 Условие продолжения — (true)
538 Ветка препроцессора — #ifdef BOOST_MSVC
539   Операция — #pragma warning(pop)
```

<a id="sym-1741657"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 544 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_char_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 544–646

```
546 Ветка препроцессора — #ifdef BOOST_MSVC
547   Операция — #pragma warning(push)
548   Операция — #pragma warning(disable:4127)
549   Операция — #pragma warning(disable:4267)
551 Ветка препроцессора — #ifdef BOOST_BORLANDC
552   Операция — #pragma option push -w-8008 -w-8066 -w-8004
554 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
555 Вызывает BOOST_REGEX_ASSERT(1 == static_cast<const re_literal*>(rep->next.p)->length)
556 Объявляет — const char_type what = *reinterpret_cast<const char_type*>(static_cast<const re_literal*>(rep->next.p) + 1);
560 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
561 Объявляет — std::size_t count, desired;
562 Если (::boost::is_random_access_iterator<BidiIterator>::value)
564   Записывает в desired значение (std::min)( (std::size_t)(greedy ? rep->max : rep->min), (std::size_t)::boost::BOOST_REGEX_DETAIL_NS::distance(position, last))
568   Записывает в count значение desired
569   Операция — ++desired
570   Если (icase)
572     Цикл с условием — while(--desired && (traits_inst.translate_nocase(*position) == what))
574       Операция — ++position
577   Иначе
579     Цикл с условием — while(--desired && (traits_inst.translate(*position) == what))
581       Операция — ++position
584   Записывает в count значение count - desired
586 Иначе
588   Записывает в count значение 0
589   Записывает в desired значение greedy ? rep->max : rep->min
590   Цикл с условием — while((count < desired) && (position != last) && (traits_inst.translate(*position, icase) == what))
592     Операция — ++position
593     Операция — ++count
596 Если ((rep->leading) && (count < rep->max) && greedy)
597   Записывает в restart значение position
598 Если (count < rep->min)
599   Возвращает false
601 Если (greedy)
602   Возвращает backtrack_till_match(count - rep->min)
605 Объявляет — BidiIterator save_pos;
606 Тело цикла — do
608   Цикл с условием — while((position != last) && (count < rep->max) && !can_start(*position, rep->_map, mask_skip))
610     Если ((traits_inst.translate(*position, icase) == what))
612       Операция — ++position
613       Операция — ++count
615     Иначе
616       Возвращает false
618   Если ((rep->leading) && (rep->max == UINT_MAX))
619     Записывает в restart значение position
620   Записывает в pstate значение rep->alt.p
621   Записывает в save_pos значение position
622   Операция — ++state_count
623   Если (match_all_states())
624     Возвращает true
625   Если ((count >= rep->max) || !m_can_backtrack)
626     Возвращает false
627   Записывает в position значение save_pos
628   Если (position == last)
629     Возвращает false
630   Если (traits_inst.translate(*position, icase) == what)
632     Операция — ++position
633     Операция — ++count
635   Иначе
637     Возвращает false
606 Условие продолжения — (true)
640 Ветка препроцессора — #ifdef BOOST_BORLANDC
641   Операция — #pragma option pop
643 Ветка препроцессора — #ifdef BOOST_MSVC
644   Операция — #pragma warning(pop)
```

<a id="sym-1741658"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 649 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_set_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 649–741

```
651 Ветка препроцессора — #ifdef BOOST_MSVC
652   Операция — #pragma warning(push)
653   Операция — #pragma warning(disable:4127)
655 Ветка препроцессора — #ifdef BOOST_BORLANDC
656   Операция — #pragma option push -w-8008 -w-8066 -w-8004
658 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
659 Объявляет — const unsigned char* map = static_cast<const re_set*>(rep->next.p)->_map;
660 Объявляет — std::size_t count = 0;
664 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
665 Объявляет — std::size_t desired = greedy ? rep->max : rep->min;
666 Если (::boost::is_random_access_iterator<BidiIterator>::value)
668   Объявляет — BidiIterator end = position;
671   Объявляет — std::size_t len = (desired == (std::numeric_limits<std::size_t>::max)()) ? 0u : ::boost::BOOST_REGEX_DETAIL_NS::distance(position, last);
672   Если (desired >= len)
673     Записывает в end значение last
674   Иначе
675     Вызывает std::advance(end, desired)
676   Объявляет — BidiIterator origin(position);
677   Цикл с условием — while((position != end) && map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
679     Операция — ++position
681   Записывает в count значение (unsigned)::boost::BOOST_REGEX_DETAIL_NS::distance(origin, position)
683 Иначе
685   Цикл с условием — while((count < desired) && (position != last) && map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
687     Операция — ++position
688     Операция — ++count
691 Если ((rep->leading) && (count < rep->max) && greedy)
692   Записывает в restart значение position
693 Если (count < rep->min)
694   Возвращает false
696 Если (greedy)
697   Возвращает backtrack_till_match(count - rep->min)
700 Объявляет — BidiIterator save_pos;
701 Тело цикла — do
703   Цикл с условием — while((position != last) && (count < rep->max) && !can_start(*position, rep->_map, mask_skip))
705     Если (map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
707       Операция — ++position
708       Операция — ++count
710     Иначе
711       Возвращает false
713   Если ((rep->leading) && (rep->max == UINT_MAX))
714     Записывает в restart значение position
715   Записывает в pstate значение rep->alt.p
716   Записывает в save_pos значение position
717   Операция — ++state_count
718   Если (match_all_states())
719     Возвращает true
720   Если ((count >= rep->max) || !m_can_backtrack)
721     Возвращает false
722   Записывает в position значение save_pos
723   Если (position == last)
724     Возвращает false
725   Если (map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
727     Операция — ++position
728     Операция — ++count
730   Иначе
732     Возвращает false
701 Условие продолжения — (true)
735 Ветка препроцессора — #ifdef BOOST_BORLANDC
736   Операция — #pragma option pop
738 Ветка препроцессора — #ifdef BOOST_MSVC
739   Операция — #pragma warning(pop)
```

<a id="sym-1741659"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 744 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_long_set_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 744–837

```
746 Ветка препроцессора — #ifdef BOOST_MSVC
747   Операция — #pragma warning(push)
748   Операция — #pragma warning(disable:4127)
750 Ветка препроцессора — #ifdef BOOST_BORLANDC
751   Операция — #pragma option push -w-8008 -w-8066 -w-8004
753 Операция — typedef typename traits::char_class_type char_class_type;
754 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
755 Объявляет — const re_set_long<char_class_type>* set = static_cast<const re_set_long<char_class_type>*>(pstate->next.p);
756 Объявляет — std::size_t count = 0;
760 Объявляет — bool greedy = (rep->greedy) && (!(m_match_flags & regex_constants::match_any) || m_independent);
761 Объявляет — std::size_t desired = greedy ? rep->max : rep->min;
762 Если (::boost::is_random_access_iterator<BidiIterator>::value)
764   Объявляет — BidiIterator end = position;
767   Объявляет — std::size_t len = (desired == (std::numeric_limits<std::size_t>::max)()) ? 0u : ::boost::BOOST_REGEX_DETAIL_NS::distance(position, last);
768   Если (desired >= len)
769     Записывает в end значение last
770   Иначе
771     Вызывает std::advance(end, desired)
772   Объявляет — BidiIterator origin(position);
773   Цикл с условием — while((position != end) && (position != re_is_set_member(position, last, set, re.get_data(), icase)))
775     Операция — ++position
777   Записывает в count значение (unsigned)::boost::BOOST_REGEX_DETAIL_NS::distance(origin, position)
779 Иначе
781   Цикл с условием — while((count < desired) && (position != last) && (position != re_is_set_member(position, last, set, re.get_data(), icase)))
783     Операция — ++position
784     Операция — ++count
787 Если ((rep->leading) && (count < rep->max) && greedy)
788   Записывает в restart значение position
789 Если (count < rep->min)
790   Возвращает false
792 Если (greedy)
793   Возвращает backtrack_till_match(count - rep->min)
796 Объявляет — BidiIterator save_pos;
797 Тело цикла — do
799   Цикл с условием — while((position != last) && (count < rep->max) && !can_start(*position, rep->_map, mask_skip))
801     Если (position != re_is_set_member(position, last, set, re.get_data(), icase))
803       Операция — ++position
804       Операция — ++count
806     Иначе
807       Возвращает false
809   Если ((rep->leading) && (rep->max == UINT_MAX))
810     Записывает в restart значение position
811   Записывает в pstate значение rep->alt.p
812   Записывает в save_pos значение position
813   Операция — ++state_count
814   Если (match_all_states())
815     Возвращает true
816   Если ((count >= rep->max) || !m_can_backtrack)
817     Возвращает false
818   Записывает в position значение save_pos
819   Если (position == last)
820     Возвращает false
821   Если (position != re_is_set_member(position, last, set, re.get_data(), icase))
823     Операция — ++position
824     Операция — ++count
826   Иначе
828     Возвращает false
797 Условие продолжения — (true)
831 Ветка препроцессора — #ifdef BOOST_BORLANDC
832   Операция — #pragma option pop
834 Ветка препроцессора — #ifdef BOOST_MSVC
835   Операция — #pragma warning(pop)
```

<a id="sym-1741660"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::backtrack_till_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 840 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::backtrack_till_match(std::size_t count)
```

AST · строки 840–890

```
842 Ветка препроцессора — #ifdef BOOST_MSVC
843   Операция — #pragma warning(push)
844   Операция — #pragma warning(disable:4127)
846 Если (!m_can_backtrack)
847   Возвращает false
848 Если ((m_match_flags & match_partial) && (position == last))
849   Записывает в m_has_partial_match значение true
851 Объявляет — const re_repeat* rep = static_cast<const re_repeat*>(pstate);
852 Объявляет — BidiIterator backtrack = position;
853 Если (position == last)
855   Если (rep->can_be_null & mask_skip)
857     Записывает в pstate значение rep->alt.p
858     Если (match_all_states())
859       Возвращает true
861   Если (count)
863     Записывает в position значение --backtrack
864     Операция — --count
866   Иначе
867     Возвращает false
869 Тело цикла — do
871   Цикл с условием — while(count && !can_start(*position, rep->_map, mask_skip))
873     Операция — --position
874     Операция — --count
875     Операция — ++state_count
877   Записывает в pstate значение rep->alt.p
878   Записывает в backtrack значение position
879   Если (match_all_states())
880     Возвращает true
881   Если (count == 0)
882     Возвращает false
883   Записывает в position значение --backtrack
884   Операция — ++state_count
885   Операция — --count
869 Условие продолжения — (true)
887 Ветка препроцессора — #ifdef BOOST_MSVC
888   Операция — #pragma warning(pop)
```

<a id="sym-1741661"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 893 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_recursion()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 893–943

```
895 Вызывает BOOST_REGEX_ASSERT(pstate->type == syntax_element_recurse)
899 Если (recursion_stack.capacity() == 0)
901   Вызывает recursion_stack.reserve(50)
907 Цикл — for(typename std::vector<recursion_info<results_type> >::reverse_iterator i = recursion_stack.rbegin(); i != recursion_stack.rend(); ++i)
909   Если (i->idx == static_cast<const re_brace*>(static_cast<const re_jump*>(pstate)->alt.p)->index)
911     Если (i->location_of_start == position)
912       Возвращает false
913     Выходит из ближайшего цикла или switch — break;
919 Вызывает recursion_stack.push_back(recursion_info<results_type>())
920 Записывает в recursion_stack.back().preturn_address значение pstate->next.p
921 Записывает в recursion_stack.back().results значение *m_presult
922 Записывает в recursion_stack.back().repeater_stack значение next_count
923 Записывает в recursion_stack.back().location_of_start значение position
924 Записывает в pstate значение static_cast<const re_jump*>(pstate)->alt.p
925 Записывает в recursion_stack.back().idx значение static_cast<const re_brace*>(pstate)->index
927 Объявляет — repeater_count<BidiIterator>* saved = next_count;
928 Объявляет — repeater_count<BidiIterator> r(&next_count);
929 Записывает в next_count значение &r
930 Объявляет — bool can_backtrack = m_can_backtrack;
931 Объявляет — bool result = match_all_states();
932 Записывает в m_can_backtrack значение can_backtrack
933 Записывает в next_count значение saved
935 Если (!result)
937   Записывает в next_count значение recursion_stack.back().repeater_stack
938   Записывает в *m_presult значение recursion_stack.back().results
939   Вызывает recursion_stack.pop_back()
940   Возвращает false
942 Возвращает true
```

<a id="sym-1741662"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 946 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_endmark()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 946–983

```
948 Объявляет — int index = static_cast<const re_brace*>(pstate)->index;
949 Записывает в icase значение static_cast<const re_brace*>(pstate)->icase
950 Если (index > 0)
952   Если ((m_match_flags & match_nosubs) == 0)
954     Вызывает m_presult->set_second(position, index)
956   Если (!recursion_stack.empty())
958     Если (index == recursion_stack.back().idx)
960       Объявляет — recursion_info<results_type> saved = recursion_stack.back();
961       Вызывает recursion_stack.pop_back()
962       Записывает в pstate значение saved.preturn_address
963       Объявляет — repeater_count<BidiIterator>* saved_count = next_count;
964       Записывает в next_count значение saved.repeater_stack
965       Записывает в *m_presult значение saved.results
966       Если (!match_all_states())
968         Вызывает recursion_stack.push_back(saved)
969         Записывает в next_count значение saved_count
970         Возвращает false
975 Иначе
975   Если ((index < 0) && (index != -4))
978     Записывает в pstate значение 0
979     Возвращает true
981 Записывает в pstate значение pstate ? pstate->next.p : 0
982 Возвращает true
```

<a id="sym-1741663"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 986 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_match()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 986–1028

```
988 Если (!recursion_stack.empty())
990   Вызывает BOOST_REGEX_ASSERT(0 == recursion_stack.back().idx)
991   Объявляет — const re_syntax_base* saved_state = pstate = recursion_stack.back().preturn_address;
992   Записывает в *m_presult значение recursion_stack.back().results
993   Вызывает recursion_stack.pop_back()
994   Если (!match_all_states())
996     Вызывает recursion_stack.push_back(recursion_info<results_type>())
997     Записывает в recursion_stack.back().preturn_address значение saved_state
998     Записывает в recursion_stack.back().results значение *m_presult
999     Записывает в recursion_stack.back().location_of_start значение position
1000     Возвращает false
1002   Возвращает true
1004 Если ((m_match_flags & match_not_null) && (position == (*m_presult)[0].first))
1005   Возвращает false
1006 Если ((m_match_flags & match_all) && (position != last))
1007   Возвращает false
1008 Если ((m_match_flags & regex_constants::match_not_initial_null) && (position == search_base))
1009   Возвращает false
1010 Вызывает m_presult->set_second(position)
1011 Записывает в pstate значение 0
1012 Записывает в m_has_found_match значение true
1013 Если ((m_match_flags & match_posix) == match_posix)
1015   Вызывает m_result.maybe_assign(*m_presult)
1016   Если ((m_match_flags & match_any) == 0)
1017     Возвращает false
1019 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
1020   Если (match_extra & m_match_flags)
1022     Цикл — for(unsigned i = 0; i < m_presult->size(); ++i)
1023       Если ((*m_presult)[i].matched)
1024         Вызывает ((*m_presult)[i]).get_captures().push_back((*m_presult)[i])
1027 Возвращает true
```

<a id="sym-1741664"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 1031 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_commit()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 1031–1046

```
1033 Записывает в m_can_backtrack значение false
1034 Объявляет — int action = static_cast<const re_commit*>(pstate)->action;
1035 Выбор ветви — switch(action)
1037   Ветка commit_commit
1038     Записывает в restart значение last
1039     Выходит из ближайшего цикла или switch — break;
1040   Ветка commit_skip
1041     Записывает в restart значение position
1042     Выходит из ближайшего цикла или switch — break;
1044 Записывает в pstate значение pstate->next.p
1045 Возвращает true
```

<a id="sym-1741665"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 1049 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_then()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 1049–1057

```
1051 Записывает в pstate значение pstate->next.p
1052 Если (match_all_states())
1053   Возвращает true
1054 Записывает в m_can_backtrack значение false
1055 Записывает в m_have_then значение true
1056 Возвращает false
```

<a id="sym-1741666"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 1060 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::match_toggle_case()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 1060–1069

```
1063 Объявляет — bool oldcase = this->icase;
1064 Записывает в this->icase значение static_cast<const re_case*>(pstate)->icase
1065 Записывает в pstate значение pstate->next.p
1066 Объявляет — bool result = match_all_states();
1067 Записывает в this->icase значение oldcase
1068 Возвращает result
```

<a id="sym-1741667"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/perl_matcher_recursive.hpp, строка 1074 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::skip_until_paren(int index,bool have_match)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V4_PERL_MATCHER_RECURSIVE_HPP
```

AST · строки 1074–1110

```
1076 Цикл с условием — while(pstate)
1078   Если (pstate->type == syntax_element_endmark)
1080     Если (static_cast<const re_brace*>(pstate)->index == index)
1082       Если (have_match)
1083         Возвращает this->match_endmark()
1084       Записывает в pstate значение pstate->next.p
1085       Возвращает true
1087     Иначе
1091       Объявляет — bool r = match_endmark();
1092       Записывает в m_have_accept значение true
1093       Если (!pstate)
1094         Возвращает r
1096     Переходит к следующей итерации — continue;
1098   Иначе
1098     Если (pstate->type == syntax_element_match)
1099       Возвращает true
1100     Иначе
1100       Если (pstate->type == syntax_element_startmark)
1102         Объявляет — int idx = static_cast<const re_brace*>(pstate)->index;
1103         Записывает в pstate значение pstate->next.p
1104         Вызывает skip_until_paren(idx, false)
1105         Переходит к следующей итерации — continue;
1107   Записывает в pstate значение pstate->next.p
1109 Возвращает true
```

<a id="sym-1741668"></a>

## boost::BOOST_REGEX_DETAIL_NS::count_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/primary_transform.hpp, строка 46 · function

```
unsigned boost::BOOST_REGEX_DETAIL_NS::count_chars(const S & s,charT c)
```

AST · строки 46–60

```
54 Объявляет — unsigned int count = 0;
55 Цикл — for(unsigned pos = 0; pos < s.size(); ++pos)
57   Если (s[pos] == c)
57     Операция — ++count
59 Возвращает count
```

<a id="sym-1741669"></a>

## boost::BOOST_REGEX_DETAIL_NS::find_sort_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/primary_transform.hpp, строка 64 · function

```
unsigned boost::BOOST_REGEX_DETAIL_NS::find_sort_syntax(const traits * pt,charT * delim)
```

AST · строки 64–122

```
70 Операция — typedef typename traits::string_type string_type;
71 Операция — typedef typename traits::char_type char_type;
74 Операция — (void)pt
76 Объявляет — char_type a[2] = {'a', '\0', };
77 Объявляет — string_type sa(pt->transform(a, a+1));
78 Если (sa == a)
80   Записывает в *delim значение 0
81   Возвращает sort_C
83 Объявляет — char_type A[2] = { 'A', '\0', };
84 Объявляет — string_type sA(pt->transform(A, A+1));
85 Объявляет — char_type c[2] = { ';', '\0', };
86 Объявляет — string_type sc(pt->transform(c, c+1));
88 Объявляет — int pos = 0;
89 Цикл с условием — while((pos <= static_cast<int>(sa.size())) && (pos <= static_cast<int>(sA.size())) && (sa[pos] == sA[pos]))
89   Операция — ++pos
90 Операция — --pos
91 Если (pos < 0)
93   Записывает в *delim значение 0
94   Возвращает sort_unknown
100 Объявляет — charT maybe_delim = sa[pos];
101 Если ((pos != 0) && (count_chars(sa, maybe_delim) == count_chars(sA, maybe_delim)) && (count_chars(sa, maybe_delim) == count_chars(sc, maybe_delim)))
103   Записывает в *delim значение maybe_delim
104   Возвращает sort_delim
109 Если ((sa.size() == sA.size()) && (sa.size() == sc.size()))
114   Записывает в *delim значение static_cast<charT>(++pos)
115   Возвращает sort_fixed
120 Записывает в *delim значение 0
121 Возвращает sort_unknown
```

<a id="sym-1741670"></a>

## boost::BOOST_REGEX_DETAIL_NS::abstract_protected_call::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/protected_call.hpp, строка 42 · prototype

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::abstract_protected_call::execute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1741671"></a>

## boost::BOOST_REGEX_DETAIL_NS::abstract_protected_call::~abstract_protected_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/protected_call.hpp, строка 44 · function

```
boost::BOOST_REGEX_DETAIL_NS::abstract_protected_call::~abstract_protected_call()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1741672"></a>

## boost::BOOST_REGEX_DETAIL_NS::abstract_protected_call::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/protected_call.hpp, строка 46 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::abstract_protected_call::call() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1741673"></a>

## boost::BOOST_REGEX_DETAIL_NS::concrete_protected_call::concrete_protected_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/protected_call.hpp, строка 55 · function

```
boost::BOOST_REGEX_DETAIL_NS::concrete_protected_call::concrete_protected_call(T * o,proc_type p)
```

AST · строки 55–56

```
56 Инициализирует — : obj(o), proc(p)
56 Пустое тело функции.
```

<a id="sym-1741674"></a>

## boost::BOOST_REGEX_DETAIL_NS::concrete_protected_call::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/protected_call.hpp, строка 58 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::concrete_protected_call::call() const
```

[Разбор связанной реализации](symbols-1742.md#sym-1741675)

<a id="sym-1741675"></a>

## boost::BOOST_REGEX_DETAIL_NS::concrete_protected_call::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/protected_call.hpp, строка 64 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::concrete_protected_call::call() const
```

AST с фрагментами · строки 64–67

```
66 Возвращает (obj->*proc)()
```

<a id="sym-1741676"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 70 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::length(const charT * p)
```

Возвращает результат global_length с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает global_length(p)
```

<a id="sym-1741677"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 74 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::tolower(charT c)
```

AST · строки 74–77

```
76 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_lower(c)
```

<a id="sym-1741678"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 78 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::toupper(charT c)
```

AST · строки 78–81

```
80 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_upper(c)
```

<a id="sym-1741679"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 82 · function

```
int boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::value(const charT c,int radix)
```

AST · строки 82–86

```
84 Объявляет — int result = global_value(c);
85 Возвращает result >= radix ? -1 : result
```

<a id="sym-1741680"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 87 · function

```
int boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::toi(const charT * & p1,const charT * p2,int radix) const
```

AST · строки 87–90

```
89 Возвращает (int)global_toi(p1, p2, radix, *this)
```

<a id="sym-1741681"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::basic_regex_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 102 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::basic_regex_formatter(OutputIterator o,const Results & r,const traits & t)
```

AST · строки 102–103

```
103 Инициализирует — : m_traits(t), m_results(r), m_out(o), m_position(), m_end(), m_flags(), m_state(output_copy), m_restore_state(output_copy), m_have_conditional(false)
103 Пустое тело функции.
```

<a id="sym-1741682"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 104 · prototype

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format(ForwardIter p1,ForwardIter p2,match_flag_type f)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741703) · [вариант 2](symbols-1744.md#sym-1743050)

<a id="sym-1741683"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 105 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format(ForwardIter p1,match_flag_type f)
```

AST · строки 105–108

```
107 Возвращает format(p1, p1 + m_traits.length(p1), f)
```

<a id="sym-1741684"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 121 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put(char_type c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741710) · [вариант 2](symbols-1744.md#sym-1743057)

Употребления имени в той же области · [строка 236](symbols-1742.md#sym-1741704) · [строка 317](symbols-1742.md#sym-1741705) · [строка 425](symbols-1742.md#sym-1741706) · [строка 517](symbols-1742.md#sym-1741707)

<a id="sym-1741685"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 122 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put(const sub_match_type & sub)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741711) · [вариант 2](symbols-1744.md#sym-1743058)

Употребления имени в той же области · [строка 236](symbols-1742.md#sym-1741704) · [строка 317](symbols-1742.md#sym-1741705) · [строка 425](symbols-1742.md#sym-1741706) · [строка 517](symbols-1742.md#sym-1741707)

<a id="sym-1741686"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 123 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_all()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741704) · [вариант 2](symbols-1744.md#sym-1743051)

Употребления имени в той же области · [строка 220](symbols-1742.md#sym-1741703) · [строка 718](symbols-1742.md#sym-1741708) · [строка 759](symbols-1742.md#sym-1741709) · [строка 197](symbols-1744.md#sym-1743050)

<a id="sym-1741687"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_perl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 124 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_perl()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741705) · [вариант 2](symbols-1744.md#sym-1743052)

Употребления имени в той же области · [строка 290](symbols-1742.md#sym-1741704) · [строка 267](symbols-1744.md#sym-1743051)

<a id="sym-1741688"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 125 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_escape()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741707) · [вариант 2](symbols-1744.md#sym-1743054)

Употребления имени в той же области · [строка 242](symbols-1742.md#sym-1741704) · [строка 219](symbols-1744.md#sym-1743051)

<a id="sym-1741689"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_conditional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 126 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_conditional()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741708) · [вариант 2](symbols-1744.md#sym-1743055)

Употребления имени в той же области · [строка 281](symbols-1742.md#sym-1741704) · [строка 258](symbols-1744.md#sym-1743051)

<a id="sym-1741690"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_until_scope_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 127 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_until_scope_end()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741709) · [вариант 2](symbols-1744.md#sym-1743056)

Употребления имени в той же области · [строка 250](symbols-1742.md#sym-1741704) · [строка 728](symbols-1742.md#sym-1741708) · [строка 227](symbols-1744.md#sym-1743051) · [строка 705](symbols-1744.md#sym-1743055)

<a id="sym-1741691"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::handle_perl_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 128 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::handle_perl_verb(bool have_brace)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741706) · [вариант 2](symbols-1744.md#sym-1743053)

<a id="sym-1741692"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 130 · function

```
Results::value_type const & boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub(ForwardIter i,ForwardIter j,const mpl::false_ &)
```

Границы Ctags · строки 130–135

```
132 Объявляет — std::vector<char_type> v(i, j);
133 Возвращает (i != j) ? this->m_results.named_subexpression(&v[0], &v[0] + v.size()) : this->m_results.named_subexpression(static_cast<const char_type*>(0), static_cast<const char_type*>(0))
```

<a id="sym-1741693"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 136 · function

```
Results::value_type const & boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub(ForwardIter i,ForwardIter j,const mpl::true_ &)
```

Возвращает результат this->m_results.named_subexpression с аргументами i, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–139

```
138 Возвращает this->m_results.named_subexpression(i, j)
```

<a id="sym-1741694"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 140 · function

```
Results::value_type const & boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub(ForwardIter i,ForwardIter j)
```

Границы Ctags · строки 140–144

```
142 Операция — typedef typename boost::is_convertible<ForwardIter, const char_type*>::type tag_type;
143 Возвращает get_named_sub(i, j, tag_type())
```

<a id="sym-1741695"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 145 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index(ForwardIter i,ForwardIter j,const mpl::false_ &)
```

AST · строки 145–150

```
147 Объявляет — std::vector<char_type> v(i, j);
148 Возвращает (i != j) ? this->m_results.named_subexpression_index(&v[0], &v[0] + v.size()) : this->m_results.named_subexpression_index(static_cast<const char_type*>(0), static_cast<const char_type*>(0))
```

<a id="sym-1741696"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 151 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index(ForwardIter i,ForwardIter j,const mpl::true_ &)
```

Возвращает результат this->m_results.named_subexpression_index с аргументами i, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает this->m_results.named_subexpression_index(i, j)
```

<a id="sym-1741697"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 155 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index(ForwardIter i,ForwardIter j)
```

AST · строки 155–159

```
157 Операция — typedef typename boost::is_convertible<ForwardIter, const char_type*>::type tag_type;
158 Возвращает get_named_sub_index(i, j, tag_type())
```

<a id="sym-1741698"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 165 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi(ForwardIter & i,ForwardIter j,int base,const boost::mpl::false_ &)
```

AST · строки 165–177

```
167 Если (i != j)
169   Объявляет — std::vector<char_type> v(i, j);
170   Объявляет — const char_type* start = &v[0];
171   Объявляет — const char_type* pos = start;
172   Объявляет — int r = (int)m_traits.toi(pos, &v[0] + v.size(), base);
173   Вызывает std::advance(i, pos - start)
174   Возвращает r
176 Возвращает -1
```

<a id="sym-1741699"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 181 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi(ForwardIter & i,ForwardIter j,int base,const boost::mpl::true_ &)
```

Возвращает результат m_traits.toi с аргументами i, j, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает m_traits.toi(i, j, base)
```

<a id="sym-1741700"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 185 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi(ForwardIter & i,ForwardIter j,int base)
```

AST · строки 185–195

```
187 Ветка препроцессора — #if defined(_MSC_VER) && defined(__INTEL_COMPILER) && ((__INTEL_COMPILER == 9999) || (__INTEL_COMPILER == 1210))
190   Возвращает toi(i, j, base, mpl::false_())
191   Ветка препроцессора — #else
192     Операция — typedef typename boost::is_convertible<ForwardIter, const char_type*&>::type tag_type;
193     Возвращает toi(i, j, base, tag_type())
```

<a id="sym-1741701"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::basic_regex_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 207 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::basic_regex_formatter(const basic_regex_formatter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741702"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 208 · prototype

```
basic_regex_formatter & boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::operator =(const basic_regex_formatter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741703"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 215 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format(ForwardIter p1,ForwardIter p2,match_flag_type f)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 215–222

```
217 Записывает в m_position значение p1
218 Записывает в m_end значение p2
219 Записывает в m_flags значение f
220 Вызывает format_all()
221 Возвращает m_out
```

<a id="sym-1741704"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 225 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_all()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 225–301

```
228 Цикл с условием — while(m_position != m_end)
230   Выбор ветви — switch(*m_position)
232     Ветка '&'
233       Если (m_flags & ::boost::regex_constants::format_sed)
235         Операция — ++m_position
236         Вызывает put(m_results[0])
237         Выходит из ближайшего цикла или switch — break;
239       Вызывает put(*m_position++)
240       Выходит из ближайшего цикла или switch — break;
241     Ветка '\\'
242       Вызывает format_escape()
243       Выходит из ближайшего цикла или switch — break;
244     Ветка '('
245       Если (m_flags & boost::regex_constants::format_all)
247         Операция — ++m_position
248         Объявляет — bool have_conditional = m_have_conditional;
249         Записывает в m_have_conditional значение false
250         Вызывает format_until_scope_end()
251         Записывает в m_have_conditional значение have_conditional
252         Если (m_position == m_end)
253           Завершает вызов без значения
254         Вызывает BOOST_REGEX_ASSERT(*m_position == static_cast<char_type>(')'))
255         Операция — ++m_position
256         Выходит из ближайшего цикла или switch — break;
258       Вызывает put(*m_position)
259       Операция — ++m_position
260       Выходит из ближайшего цикла или switch — break;
261     Ветка ')'
262       Если (m_flags & boost::regex_constants::format_all)
264         Завершает вызов без значения
266       Вызывает put(*m_position)
267       Операция — ++m_position
268       Выходит из ближайшего цикла или switch — break;
269     Ветка ':'
270       Если ((m_flags & boost::regex_constants::format_all) && m_have_conditional)
272         Завершает вызов без значения
274       Вызывает put(*m_position)
275       Операция — ++m_position
276       Выходит из ближайшего цикла или switch — break;
277     Ветка '?'
278       Если (m_flags & boost::regex_constants::format_all)
280         Операция — ++m_position
281         Вызывает format_conditional()
282         Выходит из ближайшего цикла или switch — break;
284       Вызывает put(*m_position)
285       Операция — ++m_position
286       Выходит из ближайшего цикла или switch — break;
287     Ветка '$'
288       Если ((m_flags & format_sed) == 0)
290         Вызывает format_perl()
291         Выходит из ближайшего цикла или switch — break;
294       Операция — BOOST_FALLTHROUGH
295     Ветка default
296       Вызывает put(*m_position)
297       Операция — ++m_position
298       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1741705"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_perl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 304 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_perl()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 304–390

```
310 Вызывает BOOST_REGEX_ASSERT(*m_position == '$')
314 Если (++m_position == m_end)
316   Операция — --m_position
317   Вызывает put(*m_position)
318   Операция — ++m_position
319   Завершает вызов без значения
324 Объявляет — bool have_brace = false;
325 Объявляет — ForwardIter save_position = m_position;
326 Выбор ветви — switch(*m_position)
328   Ветка '&'
329     Операция — ++m_position
330     Вызывает put(this->m_results[0])
331     Выходит из ближайшего цикла или switch — break;
332   Ветка '`'
333     Операция — ++m_position
334     Вызывает put(this->m_results.prefix())
335     Выходит из ближайшего цикла или switch — break;
336   Ветка '\''
337     Операция — ++m_position
338     Вызывает put(this->m_results.suffix())
339     Выходит из ближайшего цикла или switch — break;
340   Ветка '$'
341     Вызывает put(*m_position++)
342     Выходит из ближайшего цикла или switch — break;
343   Ветка '+'
344     Если ((++m_position != m_end) && (*m_position == '{'))
346       Объявляет — ForwardIter base = ++m_position;
347       Цикл с условием — while((m_position != m_end) && (*m_position != '}'))
347         Операция — ++m_position
348       Если (m_position != m_end)
351         Вызывает put(get_named_sub(base, m_position))
352         Операция — ++m_position
353         Выходит из ближайшего цикла или switch — break;
355       Иначе
357         Записывает в m_position значение --base
360     Вызывает put((this->m_results)[this->m_results.size() > 1 ? static_cast<int>(this->m_results.size() - 1) : 1])
361     Выходит из ближайшего цикла или switch — break;
362   Ветка '{'
363     Записывает в have_brace значение true
364     Операция — ++m_position
365     Операция — BOOST_FALLTHROUGH
366   Ветка default
369     Объявляет — std::ptrdiff_t len = ::boost::BOOST_REGEX_DETAIL_NS::distance(m_position, m_end);
371     Объявляет — int v = this->toi(m_position, m_position + len, 10);
372     Если ((v < 0) || (have_brace && ((m_position == m_end) || (*m_position != '}'))))
375       Если (!handle_perl_verb(have_brace))
378         Записывает в m_position значение --save_position
379         Вызывает put(*m_position)
380         Операция — ++m_position
382       Выходит из ближайшего цикла или switch — break;
385     Вызывает put(this->m_results[v])
386     Если (have_brace)
387       Операция — ++m_position
```

<a id="sym-1741706"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::handle_perl_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 393 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::handle_perl_verb(bool have_brace)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 393–509

```
398 Объявляет — static const char_type MATCH[] = { 'M', 'A', 'T', 'C', 'H' };
399 Объявляет — static const char_type PREMATCH[] = { 'P', 'R', 'E', 'M', 'A', 'T', 'C', 'H' };
400 Объявляет — static const char_type POSTMATCH[] = { 'P', 'O', 'S', 'T', 'M', 'A', 'T', 'C', 'H' };
401 Объявляет — static const char_type LAST_PAREN_MATCH[] = { 'L', 'A', 'S', 'T', '_', 'P', 'A', 'R', 'E', 'N', '_', 'M', 'A', 'T', 'C', 'H' };
402 Объявляет — static const char_type LAST_SUBMATCH_RESULT[] = { 'L', 'A', 'S', 'T', '_', 'S', 'U', 'B', 'M', 'A', 'T', 'C', 'H', '_', 'R', 'E', 'S', 'U', 'L', 'T' };
403 Объявляет — static const char_type LAST_SUBMATCH_RESULT_ALT[] = { '^', 'N' };
405 Если (m_position == m_end)
406   Возвращает false
407 Если (have_brace && (*m_position == '^'))
408   Операция — ++m_position
410 Объявляет — std::ptrdiff_t max_len = m_end - m_position;
412 Если ((max_len >= 5) && std::equal(m_position, m_position + 5, MATCH))
414   Обновляет m_position операцией += с 5
415   Если (have_brace)
417     Если ((m_position != m_end) && (*m_position == '}'))
418       Операция — ++m_position
419     Иначе
421       Обновляет m_position операцией -= с 5
422       Возвращает false
425   Вызывает put(this->m_results[0])
426   Возвращает true
428 Если ((max_len >= 8) && std::equal(m_position, m_position + 8, PREMATCH))
430   Обновляет m_position операцией += с 8
431   Если (have_brace)
433     Если ((m_position != m_end) && (*m_position == '}'))
434       Операция — ++m_position
435     Иначе
437       Обновляет m_position операцией -= с 8
438       Возвращает false
441   Вызывает put(this->m_results.prefix())
442   Возвращает true
444 Если ((max_len >= 9) && std::equal(m_position, m_position + 9, POSTMATCH))
446   Обновляет m_position операцией += с 9
447   Если (have_brace)
449     Если ((m_position != m_end) && (*m_position == '}'))
450       Операция — ++m_position
451     Иначе
453       Обновляет m_position операцией -= с 9
454       Возвращает false
457   Вызывает put(this->m_results.suffix())
458   Возвращает true
460 Если ((max_len >= 16) && std::equal(m_position, m_position + 16, LAST_PAREN_MATCH))
462   Обновляет m_position операцией += с 16
463   Если (have_brace)
465     Если ((m_position != m_end) && (*m_position == '}'))
466       Операция — ++m_position
467     Иначе
469       Обновляет m_position операцией -= с 16
470       Возвращает false
473   Вызывает put((this->m_results)[this->m_results.size() > 1 ? static_cast<int>(this->m_results.size() - 1) : 1])
474   Возвращает true
476 Если ((max_len >= 20) && std::equal(m_position, m_position + 20, LAST_SUBMATCH_RESULT))
478   Обновляет m_position операцией += с 20
479   Если (have_brace)
481     Если ((m_position != m_end) && (*m_position == '}'))
482       Операция — ++m_position
483     Иначе
485       Обновляет m_position операцией -= с 20
486       Возвращает false
489   Вызывает put(this->m_results.get_last_closed_paren())
490   Возвращает true
492 Если ((max_len >= 2) && std::equal(m_position, m_position + 2, LAST_SUBMATCH_RESULT_ALT))
494   Обновляет m_position операцией += с 2
495   Если (have_brace)
497     Если ((m_position != m_end) && (*m_position == '}'))
498       Операция — ++m_position
499     Иначе
501       Обновляет m_position операцией -= с 2
502       Возвращает false
505   Вызывает put(this->m_results.get_last_closed_paren())
506   Возвращает true
508 Возвращает false
```

<a id="sym-1741707"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 512 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_escape()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 512–667

```
515 Если (++m_position == m_end)
517   Вызывает put(static_cast<char_type>('\\'))
518   Завершает вызов без значения
521 Выбор ветви — switch(*m_position)
523   Ветка 'a'
524     Вызывает put(static_cast<char_type>('\a'))
525     Операция — ++m_position
526     Выходит из ближайшего цикла или switch — break;
527   Ветка 'f'
528     Вызывает put(static_cast<char_type>('\f'))
529     Операция — ++m_position
530     Выходит из ближайшего цикла или switch — break;
531   Ветка 'n'
532     Вызывает put(static_cast<char_type>('\n'))
533     Операция — ++m_position
534     Выходит из ближайшего цикла или switch — break;
535   Ветка 'r'
536     Вызывает put(static_cast<char_type>('\r'))
537     Операция — ++m_position
538     Выходит из ближайшего цикла или switch — break;
539   Ветка 't'
540     Вызывает put(static_cast<char_type>('\t'))
541     Операция — ++m_position
542     Выходит из ближайшего цикла или switch — break;
543   Ветка 'v'
544     Вызывает put(static_cast<char_type>('\v'))
545     Операция — ++m_position
546     Выходит из ближайшего цикла или switch — break;
547   Ветка 'x'
548     Если (++m_position == m_end)
550       Вызывает put(static_cast<char_type>('x'))
551       Завершает вызов без значения
554     Если (*m_position == static_cast<char_type>('{'))
556       Операция — ++m_position
557       Объявляет — int val = this->toi(m_position, m_end, 16);
558       Если (val < 0)
561         Вызывает put(static_cast<char_type>('x'))
562         Вызывает put(static_cast<char_type>('{'))
563         Завершает вызов без значения
565       Если ((m_position == m_end) || (*m_position != static_cast<char_type>('}')))
567         Операция — --m_position
568         Цикл с условием — while(*m_position != static_cast<char_type>('\\'))
569           Операция — --m_position
570         Операция — ++m_position
571         Вызывает put(*m_position++)
572         Завершает вызов без значения
574       Операция — ++m_position
575       Вызывает put(static_cast<char_type>(val))
576       Завершает вызов без значения
578     Иначе
580       Объявляет — std::ptrdiff_t len = ::boost::BOOST_REGEX_DETAIL_NS::distance(m_position, m_end);
581       Записывает в len значение (std::min)(static_cast<std::ptrdiff_t>(2), len)
582       Объявляет — int val = this->toi(m_position, m_position + len, 16);
583       Если (val < 0)
585         Операция — --m_position
586         Вызывает put(*m_position++)
587         Завершает вызов без значения
589       Вызывает put(static_cast<char_type>(val))
591     Выходит из ближайшего цикла или switch — break;
592   Ветка 'c'
593     Если (++m_position == m_end)
595       Операция — --m_position
596       Вызывает put(*m_position++)
597       Завершает вызов без значения
599     Вызывает put(static_cast<char_type>(*m_position++ % 32))
600     Выходит из ближайшего цикла или switch — break;
601   Ветка 'e'
602     Вызывает put(static_cast<char_type>(27))
603     Операция — ++m_position
604     Выходит из ближайшего цикла или switch — break;
605   Ветка default
607     Если ((m_flags & boost::regex_constants::format_sed) == 0)
609       Объявляет — bool breakout = false;
610       Выбор ветви — switch(*m_position)
612         Ветка 'l'
613           Операция — ++m_position
614           Записывает в m_restore_state значение m_state
615           Записывает в m_state значение output_next_lower
616           Записывает в breakout значение true
617           Выходит из ближайшего цикла или switch — break;
618         Ветка 'L'
619           Операция — ++m_position
620           Записывает в m_state значение output_lower
621           Записывает в breakout значение true
622           Выходит из ближайшего цикла или switch — break;
623         Ветка 'u'
624           Операция — ++m_position
625           Записывает в m_restore_state значение m_state
626           Записывает в m_state значение output_next_upper
627           Записывает в breakout значение true
628           Выходит из ближайшего цикла или switch — break;
629         Ветка 'U'
630           Операция — ++m_position
631           Записывает в m_state значение output_upper
632           Записывает в breakout значение true
633           Выходит из ближайшего цикла или switch — break;
634         Ветка 'E'
635           Операция — ++m_position
636           Записывает в m_state значение output_copy
637           Записывает в breakout значение true
638           Выходит из ближайшего цикла или switch — break;
640       Если (breakout)
641         Выходит из ближайшего цикла или switch — break;
644     Объявляет — std::ptrdiff_t len = ::boost::BOOST_REGEX_DETAIL_NS::distance(m_position, m_end);
645     Записывает в len значение (std::min)(static_cast<std::ptrdiff_t>(1), len)
646     Объявляет — int v = this->toi(m_position, m_position+len, 10);
647     Если ((v > 0) || ((v == 0) && (m_flags & ::boost::regex_constants::format_sed)))
649       Вызывает put(m_results[v])
650       Выходит из ближайшего цикла или switch — break;
652     Иначе
652       Если (v == 0)
655         Операция — --m_position
656         Записывает в len значение ::boost::BOOST_REGEX_DETAIL_NS::distance(m_position, m_end)
657         Записывает в len значение (std::min)(static_cast<std::ptrdiff_t>(4), len)
658         Записывает в v значение this->toi(m_position, m_position + len, 8)
659         Вызывает BOOST_REGEX_ASSERT(v >= 0)
660         Вызывает put(static_cast<char_type>(v))
661         Выходит из ближайшего цикла или switch — break;
664     Вызывает put(*m_position++)
665     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1741708"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_conditional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 670 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_conditional()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 670–752

```
672 Если (m_position == m_end)
675   Вызывает put(static_cast<char_type>('?'))
676   Завершает вызов без значения
678 Объявляет — int v;
679 Если (*m_position == '{')
681   Объявляет — ForwardIter base = m_position;
682   Операция — ++m_position
683   Записывает в v значение this->toi(m_position, m_end, 10)
684   Если (v < 0)
687     Цикл с условием — while((m_position != m_end) && (*m_position != '}'))
688       Операция — ++m_position
689     Записывает в v значение this->get_named_sub_index(base + 1, m_position)
691   Если ((v < 0) || (*m_position != '}'))
693     Записывает в m_position значение base
695     Вызывает put(static_cast<char_type>('?'))
696     Завершает вызов без значения
699   Операция — ++m_position
701 Иначе
703   Объявляет — std::ptrdiff_t len = ::boost::BOOST_REGEX_DETAIL_NS::distance(m_position, m_end);
704   Записывает в len значение (std::min)(static_cast<std::ptrdiff_t>(2), len)
705   Записывает в v значение this->toi(m_position, m_position + len, 10)
707 Если (v < 0)
710   Вызывает put(static_cast<char_type>('?'))
711   Завершает вызов без значения
715 Если (m_results[v].matched)
717   Записывает в m_have_conditional значение true
718   Вызывает format_all()
719   Записывает в m_have_conditional значение false
720   Если ((m_position != m_end) && (*m_position == static_cast<char_type>(':')))
723     Операция — ++m_position
725     Объявляет — output_state saved_state = m_state;
726     Записывает в m_state значение output_none
728     Вызывает format_until_scope_end()
730     Записывает в m_state значение saved_state
733 Иначе
736   Объявляет — output_state saved_state = m_state;
737   Записывает в m_state значение output_none
739   Записывает в m_have_conditional значение true
740   Вызывает format_all()
741   Записывает в m_have_conditional значение false
743   Записывает в m_state значение saved_state
744   Если ((m_position != m_end) && (*m_position == static_cast<char_type>(':')))
747     Операция — ++m_position
749     Вызывает format_until_scope_end()
```

<a id="sym-1741709"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_until_scope_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 755 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_until_scope_end()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 755–764

```
757 Тело цикла — do
759   Вызывает format_all()
760   Если ((m_position == m_end) || (*m_position == static_cast<char_type>(')')))
761     Завершает вызов без значения
762   Вызывает put(*m_position++)
757 Условие продолжения — (m_position != m_end)
```

<a id="sym-1741710"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 767 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put(char_type c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 767–794

```
771 Выбор ветви — switch(this->m_state)
773   Ветка output_none
774     Завершает вызов без значения
775   Ветка output_next_lower
776     Записывает в c значение m_traits.tolower(c)
777     Записывает в this->m_state значение m_restore_state
778     Выходит из ближайшего цикла или switch — break;
779   Ветка output_next_upper
780     Записывает в c значение m_traits.toupper(c)
781     Записывает в this->m_state значение m_restore_state
782     Выходит из ближайшего цикла или switch — break;
783   Ветка output_lower
784     Записывает в c значение m_traits.tolower(c)
785     Выходит из ближайшего цикла или switch — break;
786   Ветка output_upper
787     Записывает в c значение m_traits.toupper(c)
788     Выходит из ближайшего цикла или switch — break;
789   Ветка default
790     Выходит из ближайшего цикла или switch — break;
792 Записывает в *m_out значение c
793 Операция — ++m_out
```

<a id="sym-1741711"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 797 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put(const sub_match_type & sub)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 797–806

```
799 Операция — typedef typename sub_match_type::iterator iterator_type;
800 Объявляет — iterator_type i = sub.first;
801 Цикл с условием — while(i != sub.second)
803   Вызывает put(*i)
804   Операция — ++i
```

<a id="sym-1741712"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::string_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 813 · function

```
boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::string_out_iterator(S & s)
```

AST · строки 813–813

```
813 Инициализирует — : out(&s)
813 Пустое тело функции.
```

<a id="sym-1741713"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 814 · function

```
string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 814–814

```
814 Возвращает *this
```

<a id="sym-1741714"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 815 · function

```
string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 815–815

```
815 Возвращает *this
```

<a id="sym-1741715"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 816 · function

```
string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 816–816

```
816 Возвращает *this
```

<a id="sym-1741716"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 817 · function

```
string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator =(typename S::value_type v)
```

Границы Ctags · строки 817–821

```
819 Вызывает out->append(1, v)
820 Возвращает *this
```

<a id="sym-1741717"></a>

## boost::BOOST_REGEX_DETAIL_NS::regex_format_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 831 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::regex_format_imp(OutputIterator out,const match_results<Iterator,Alloc> & m,ForwardIter p1,ForwardIter p2,match_flag_type flags,const traits & t)
```

AST · строки 831–848

```
838 Если (flags & regex_constants::format_literal)
840   Возвращает BOOST_REGEX_DETAIL_NS::copy(p1, p2, out)
843 Объявляет — BOOST_REGEX_DETAIL_NS::basic_regex_formatter< OutputIterator, match_results<Iterator, Alloc>, traits, ForwardIter> f(out, m, t);
847 Возвращает f.format(p1, p2, flags)
```

<a id="sym-1741718"></a>

## boost::BOOST_REGEX_DETAIL_NS::any_type::any_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 857 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::any_type::any_type(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741719"></a>

## boost::BOOST_REGEX_DETAIL_NS::any_type::any_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 859 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::any_type::any_type(const T &,const U &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741720"></a>

## boost::BOOST_REGEX_DETAIL_NS::any_type::any_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 861 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::any_type::any_type(const T &,const U &,const V &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741721"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 868 · prototype

```
no_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(unary_type,binary_type,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741722"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 870 · prototype

```
unary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(T const &,binary_type,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741723"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 872 · prototype

```
binary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(unary_type,T const &,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741724"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 874 · prototype

```
binary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(T const &,U const &,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741725"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 876 · prototype

```
ternary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(unary_type,binary_type,T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741726"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 878 · prototype

```
ternary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(T const &,binary_type,U const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741727"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 880 · prototype

```
ternary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(unary_type,T const &,U const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741728"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 882 · prototype

```
ternary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(T const &,U const &,V const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741729"></a>

## boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator unary_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 889 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator unary_fun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1741730"></a>

## boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator binary_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 890 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator binary_fun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1741731"></a>

## boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator ternary_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 891 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator ternary_fun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1741732"></a>

## boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::formatter_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 899 · function

```
boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::formatter_wrapper()
```

AST · строки 899–899

```
899 Пустое тело функции.
```

<a id="sym-1741733"></a>

## boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::operator Formatter*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 906 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::operator Formatter*()
```

Реализация для этой записи пока не установлена.

<a id="sym-1741734"></a>

## boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::operator Formatter*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 913 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::operator Formatter*()
```

Реализация для этой записи пока не установлена.

<a id="sym-1741735"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_traits_imp::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 929 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_traits_imp::BOOST_STATIC_CONSTANT(int,value=sizeof (check_is_formatter (f (m),f (m,out),f (m,out,flags))))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1741736"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::format_functor3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 988 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor3::format_functor3(Base b)
```

AST · строки 988–988

```
988 Инициализирует — : func(b)
988 Пустое тело функции.
```

<a id="sym-1741737"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 990 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f)
```

AST · строки 990–993

```
992 Возвращает boost::unwrap_ref(func)(m, i, f)
```

<a id="sym-1741738"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 995 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits &)
```

AST · строки 995–998

```
997 Возвращает (*this)(m, i, f)
```

<a id="sym-1741739"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::format_functor3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1001 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor3::format_functor3(const format_functor3 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741740"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1002 · prototype

```
format_functor3 & boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator =(const format_functor3 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741741"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::format_functor2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1008 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor2::format_functor2(Base b)
```

AST · строки 1008–1008

```
1008 Инициализирует — : func(b)
1008 Пустое тело функции.
```

<a id="sym-1741742"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1010 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type)
```

AST · строки 1010–1013

```
1012 Возвращает boost::unwrap_ref(func)(m, i)
```

<a id="sym-1741743"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1015 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits &)
```

AST · строки 1015–1018

```
1017 Возвращает (*this)(m, i, f)
```

<a id="sym-1741744"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::format_functor2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1021 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor2::format_functor2(const format_functor2 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741745"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1022 · prototype

```
format_functor2 & boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator =(const format_functor2 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741746"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::format_functor1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1028 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor1::format_functor1(Base b)
```

AST · строки 1028–1028

```
1028 Инициализирует — : func(b)
1028 Пустое тело функции.
```

<a id="sym-1741747"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::do_format_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1031 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor1::do_format_string(const S & s,OutputIter i)
```

AST · строки 1031–1034

```
1033 Возвращает BOOST_REGEX_DETAIL_NS::copy(s.begin(), s.end(), i)
```

<a id="sym-1741748"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::do_format_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1036 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor1::do_format_string(const S * s,OutputIter i)
```

AST · строки 1036–1045

```
1038 Цикл с условием — while(s && *s)
1040   Записывает в *i значение *s
1041   Операция — ++i
1042   Операция — ++s
1044 Возвращает i
```

<a id="sym-1741749"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1047 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type)
```

AST · строки 1047–1050

```
1049 Возвращает do_format_string(boost::unwrap_ref(func)(m), i)
```

<a id="sym-1741750"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1052 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits &)
```

AST · строки 1052–1055

```
1054 Возвращает (*this)(m, i, f)
```

<a id="sym-1741751"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::format_functor1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1058 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor1::format_functor1(const format_functor1 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741752"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1059 · prototype

```
format_functor1 & boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator =(const format_functor1 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741753"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::format_functor_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1065 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::format_functor_c_string(const charT * ps)
```

AST · строки 1065–1065

```
1065 Инициализирует — : func(ps)
1065 Пустое тело функции.
```

<a id="sym-1741754"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1068 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits & t=Traits ())
```

AST · строки 1068–1074

```
1071 Объявляет — const charT* end = func;
1072 Цикл с условием — while(*end)
1072   Операция — ++end
1073 Возвращает regex_format_imp(i, m, func, end, f, t)
```

<a id="sym-1741755"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::format_functor_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1077 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::format_functor_c_string(const format_functor_c_string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741756"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1078 · prototype

```
format_functor_c_string & boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::operator =(const format_functor_c_string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741757"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_container::format_functor_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1084 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor_container::format_functor_container(const Container & c)
```

AST · строки 1084–1084

```
1084 Инициализирует — : func(c)
1084 Пустое тело функции.
```

<a id="sym-1741758"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_container::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1087 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor_container::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits & t=Traits ())
```

AST · строки 1087–1091

```
1090 Возвращает BOOST_REGEX_DETAIL_NS::regex_format_imp(i, m, func.begin(), func.end(), f, t)
```

<a id="sym-1741759"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_container::format_functor_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1094 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor_container::format_functor_container(const format_functor_container &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741760"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1095 · prototype

```
format_functor_container & boost::BOOST_REGEX_DETAIL_NS::format_functor_container::operator =(const format_functor_container &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741761"></a>

## boost::regex_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1122 · function

```
OutputIterator boost::regex_format(OutputIterator out,const match_results<Iterator,Allocator> & m,Functor fmt,match_flag_type flags=format_all)
```

Возвращает результат m.format с аргументами out, fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1122–1129

```
1128 Возвращает m.format(out, fmt, flags)
```

<a id="sym-1741762"></a>

## boost::regex_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_format.hpp, строка 1132 · function

```
std::basic_string<typename match_results<Iterator,Allocator>::char_type> boost::regex_format(const match_results<Iterator,Allocator> & m,Functor fmt,match_flag_type flags=format_all)
```

Возвращает результат m.format с аргументами fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1137

```
1136 Возвращает m.format(fmt, flags)
```

<a id="sym-1741763"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_grep.hpp, строка 41 · function

```
unsigned int boost::regex_grep(Predicate foo,BidiIterator first,BidiIterator last,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 41–85

```
47 Если (e.flags() & regex_constants::failbit)
48   Возвращает false
50 Операция — typedef typename match_results<BidiIterator>::allocator_type match_allocator_type;
52 Объявляет — match_results<BidiIterator> m;
53 Объявляет — BOOST_REGEX_DETAIL_NS::perl_matcher<BidiIterator, match_allocator_type, traits> matcher(first, last, m, e, flags, first);
54 Объявляет — unsigned int count = 0;
55 Цикл с условием — while(matcher.find())
57   Операция — ++count
58   Если (0 == foo(m))
59     Возвращает count
60   Если (m[0].second == last)
61     Возвращает count
62   Если (m.length() == 0)
64     Если (m[0].second == last)
65       Возвращает count
68     Объявляет — match_results<BidiIterator, match_allocator_type> m2(m);
69     Вызывает matcher.setf(match_not_null | match_continuous)
70     Если (matcher.find())
72       Операция — ++count
73       Если (0 == foo(m))
74         Возвращает count
76     Иначе
79       Записывает в m значение m2
81     Вызывает matcher.unsetf((match_not_null | match_continuous) & ~flags)
84 Возвращает count
```

<a id="sym-1741764"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_grep.hpp, строка 95 · function

```
unsigned int boost::regex_grep(Predicate foo,const charT * str,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 95–100

```
99 Возвращает regex_grep(foo, str, str + traits::length(str), e, flags)
```

<a id="sym-1741765"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_grep.hpp, строка 103 · function

```
unsigned int boost::regex_grep(Predicate foo,const std::basic_string<charT,ST,SA> & s,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 103–108

```
107 Возвращает regex_grep(foo, s.begin(), s.end(), e, flags)
```

<a id="sym-1741766"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_grep.hpp, строка 110 · function

```
unsigned int boost::regex_grep(bool (* foo)(const cmatch &),const char * str,const regex & e,match_flag_type flags=match_default)
```

AST · строки 110–115

```
114 Возвращает regex_grep(foo, str, str + regex::traits_type::length(str), e, flags)
```

<a id="sym-1741767"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_grep.hpp, строка 117 · function

```
unsigned int boost::regex_grep(bool (* foo)(const wcmatch &),const wchar_t * str,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 117–122

```
121 Возвращает regex_grep(foo, str, str + wregex::traits_type::length(str), e, flags)
```

<a id="sym-1741768"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_grep.hpp, строка 124 · function

```
unsigned int boost::regex_grep(bool (* foo)(const match_results<std::string::const_iterator> &),const std::string & s,const regex & e,match_flag_type flags=match_default)
```

AST · строки 124–129

```
128 Возвращает regex_grep(foo, s.begin(), s.end(), e, flags)
```

<a id="sym-1741769"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_grep.hpp, строка 131 · function

```
unsigned int boost::regex_grep(bool (* foo)(const match_results<std::basic_string<wchar_t>::const_iterator> &),const std::basic_string<wchar_t> & s,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 131–137

```
136 Возвращает regex_grep(foo, s.begin(), s.end(), e, flags)
```

<a id="sym-1741770"></a>

## boost::regex_iterator_implementation::regex_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 51 · function

```
boost::regex_iterator_implementation::regex_iterator_implementation(const regex_type * p,BidirectionalIterator last,match_flag_type f)
```

AST · строки 51–52

```
52 Инициализирует — : base(), end(last), re(*p), flags(f)
52 Пустое тело функции.
```

<a id="sym-1741771"></a>

## boost::regex_iterator_implementation::regex_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 53 · function

```
boost::regex_iterator_implementation::regex_iterator_implementation(const regex_iterator_implementation & other)
```

AST · строки 53–54

```
54 Инициализирует — :what(other.what), base(other.base), end(other.end), re(other.re), flags(other.flags)
54 Пустое тело функции.
```

<a id="sym-1741772"></a>

## boost::regex_iterator_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 55 · function

```
bool boost::regex_iterator_implementation::init(BidirectionalIterator first)
```

AST · строки 55–59

```
57 Записывает в base значение first
58 Возвращает regex_search(first, end, what, re, flags)
```

<a id="sym-1741773"></a>

## boost::regex_iterator_implementation::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 60 · function

```
bool boost::regex_iterator_implementation::compare(const regex_iterator_implementation & that)
```

AST · строки 60–64

```
62 Если (this == &that)
62   Возвращает true
63 Возвращает (&re.get_data() == &that.re.get_data()) && (end == that.end) && (flags == that.flags) && (what[0].first == that.what[0].first) && (what[0].second == that.what[0].second)
```

<a id="sym-1741774"></a>

## boost::regex_iterator_implementation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 65 · function

```
const match_results<BidirectionalIterator> & boost::regex_iterator_implementation::get()
```

Границы Ctags · строки 65–66

```
66 Возвращает what
```

<a id="sym-1741775"></a>

## boost::regex_iterator_implementation::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 67 · function

```
bool boost::regex_iterator_implementation::next()
```

AST · строки 67–81

```
71 Объявляет — BidirectionalIterator next_start = what[0].second;
72 Объявляет — match_flag_type f(flags);
73 Если (!what.length() || (f & regex_constants::match_posix))
74   Обновляет f операцией |= с regex_constants::match_not_initial_null
77 Объявляет — bool result = regex_search(next_start, end, what, re, f, base);
78 Если (result)
79   Вызывает what.set_base(base)
80 Возвращает result
```

<a id="sym-1741776"></a>

## boost::regex_iterator_implementation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 83 · prototype

```
regex_iterator_implementation & boost::regex_iterator_implementation::operator =(const regex_iterator_implementation &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741777"></a>

## boost::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 103 · function

```
boost::regex_iterator::regex_iterator()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1741778"></a>

## boost::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 104 · function

```
boost::regex_iterator::regex_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,match_flag_type m=match_default)
```

AST · строки 104–113

```
107 Инициализирует — : pdata(new impl(&re, b, m))
109 Если (!pdata->init(a))
111   Вызывает pdata.reset()
```

<a id="sym-1741779"></a>

## boost::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 114 · function

```
boost::regex_iterator::regex_iterator(const regex_iterator & that)
```

AST · строки 114–115

```
115 Инициализирует — : pdata(that.pdata)
115 Пустое тело функции.
```

<a id="sym-1741780"></a>

## boost::regex_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 116 · function

```
regex_iterator & boost::regex_iterator::operator =(const regex_iterator & that)
```

Границы Ctags · строки 116–120

```
118 Записывает в pdata значение that.pdata
119 Возвращает *this
```

<a id="sym-1741781"></a>

## boost::regex_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 121 · function

```
bool boost::regex_iterator::operator ==(const regex_iterator & that) const
```

AST · строки 121–126

```
123 Если ((pdata.get() == 0) || (that.pdata.get() == 0))
124   Возвращает pdata.get() == that.pdata.get()
125 Возвращает pdata->compare(*(that.pdata.get()))
```

<a id="sym-1741782"></a>

## boost::regex_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 127 · function

```
bool boost::regex_iterator::operator !=(const regex_iterator & that) const
```

AST · строки 127–128

```
128 Возвращает !(*this == that)
```

<a id="sym-1741783"></a>

## boost::regex_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 129 · function

```
const value_type & boost::regex_iterator::operator *() const
```

Возвращает результат pdata->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–130

```
130 Возвращает pdata->get()
```

<a id="sym-1741784"></a>

## boost::regex_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 131 · function

```
const value_type * boost::regex_iterator::operator ->() const
```

AST · строки 131–132

```
132 Возвращает &(pdata->get())
```

<a id="sym-1741785"></a>

## boost::regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 133 · function

```
regex_iterator & boost::regex_iterator::operator ++()
```

Границы Ctags · строки 133–141

```
135 Вызывает cow()
136 Если (0 == pdata->next())
138   Вызывает pdata.reset()
140 Возвращает *this
```

<a id="sym-1741786"></a>

## boost::regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 142 · function

```
regex_iterator boost::regex_iterator::operator ++(int)
```

AST · строки 142–147

```
144 Объявляет — regex_iterator result(*this);
145 Операция — ++(*this)
146 Возвращает result
```

<a id="sym-1741787"></a>

## boost::regex_iterator::cow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 152 · function

```
void boost::regex_iterator::cow()
```

AST · строки 152–159

```
155 Если (pdata.get() && !pdata.unique())
157   Вызывает pdata.reset(new impl(*(pdata.get())))
```

<a id="sym-1741788"></a>

## boost::make_regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 171 · function

```
regex_iterator<const charT *,charT,traits> boost::make_regex_iterator(const charT * p,const basic_regex<charT,traits> & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 171–174

```
173 Возвращает regex_iterator<const charT*, charT, traits>(p, p+traits::length(p), e, m)
```

<a id="sym-1741789"></a>

## boost::make_regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_iterator.hpp, строка 176 · function

```
regex_iterator<typename std::basic_string<charT,ST,SA>::const_iterator,charT,traits> boost::make_regex_iterator(const std::basic_string<charT,ST,SA> & p,const basic_regex<charT,traits> & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 176–179

```
178 Возвращает regex_iterator<typename std::basic_string<charT, ST, SA>::const_iterator, charT, traits>(p.begin(), p.end(), e, m)
```

<a id="sym-1741790"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 44 · function

```
bool boost::regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 44–51

```
49 Объявляет — BOOST_REGEX_DETAIL_NS::perl_matcher<BidiIterator, Allocator, traits> matcher(first, last, m, e, flags, first);
50 Возвращает matcher.match()
```

<a id="sym-1741791"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 53 · function

```
bool boost::regex_match(iterator first,iterator last,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 53–59

```
57 Объявляет — match_results<iterator> m;
58 Возвращает regex_match(first, last, m, e, flags | regex_constants::match_any)
```

<a id="sym-1741792"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 68 · function

```
bool boost::regex_match(const charT * str,match_results<const charT *,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 68–74

```
73 Возвращает regex_match(str, str + traits::length(str), m, e, flags)
```

<a id="sym-1741793"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 77 · function

```
bool boost::regex_match(const std::basic_string<charT,ST,SA> & s,match_results<typename std::basic_string<charT,ST,SA>::const_iterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 77–83

```
82 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741794"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 85 · function

```
bool boost::regex_match(const charT * str,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 85–91

```
89 Объявляет — match_results<const charT*> m;
90 Возвращает regex_match(str, str + traits::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741795"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 94 · function

```
bool boost::regex_match(const std::basic_string<charT,ST,SA> & s,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 94–101

```
98 Операция — typedef typename std::basic_string<charT, ST, SA>::const_iterator iterator;
99 Объявляет — match_results<iterator> m;
100 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741796"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 103 · function

```
bool boost::regex_match(const char * str,cmatch & m,const regex & e,match_flag_type flags=match_default)
```

AST · строки 103–109

```
108 Возвращает regex_match(str, str + regex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741797"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 110 · function

```
bool boost::regex_match(const char * str,const regex & e,match_flag_type flags=match_default)
```

AST · строки 110–116

```
114 Объявляет — match_results<const char*> m;
115 Возвращает regex_match(str, str + regex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741798"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 118 · function

```
bool boost::regex_match(const char * str,cmatch & m,const basic_regex<char,cpp_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 118–124

```
123 Возвращает regex_match(str, str + regex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741799"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 125 · function

```
bool boost::regex_match(const char * str,const basic_regex<char,cpp_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 125–131

```
129 Объявляет — match_results<const char*> m;
130 Возвращает regex_match(str, str + regex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741800"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 133 · function

```
bool boost::regex_match(const char * str,cmatch & m,const basic_regex<char,c_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 133–139

```
138 Возвращает regex_match(str, str + regex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741801"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 140 · function

```
bool boost::regex_match(const char * str,const basic_regex<char,c_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 140–146

```
144 Объявляет — match_results<const char*> m;
145 Возвращает regex_match(str, str + regex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741802"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 148 · function

```
bool boost::regex_match(const char * str,cmatch & m,const basic_regex<char,w32_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 148–154

```
153 Возвращает regex_match(str, str + regex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741803"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 155 · function

```
bool boost::regex_match(const char * str,const basic_regex<char,w32_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 155–161

```
159 Объявляет — match_results<const char*> m;
160 Возвращает regex_match(str, str + regex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741804"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 164 · function

```
bool boost::regex_match(const wchar_t * str,wcmatch & m,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 164–170

```
169 Возвращает regex_match(str, str + wregex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741805"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 171 · function

```
bool boost::regex_match(const wchar_t * str,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 171–177

```
175 Объявляет — match_results<const wchar_t*> m;
176 Возвращает regex_match(str, str + wregex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741806"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 179 · function

```
bool boost::regex_match(const wchar_t * str,wcmatch & m,const basic_regex<wchar_t,cpp_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 179–185

```
184 Возвращает regex_match(str, str + wregex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741807"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 186 · function

```
bool boost::regex_match(const wchar_t * str,const basic_regex<wchar_t,cpp_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 186–192

```
190 Объявляет — match_results<const wchar_t*> m;
191 Возвращает regex_match(str, str + wregex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741808"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 194 · function

```
bool boost::regex_match(const wchar_t * str,wcmatch & m,const basic_regex<wchar_t,c_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 194–200

```
199 Возвращает regex_match(str, str + wregex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741809"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 201 · function

```
bool boost::regex_match(const wchar_t * str,const basic_regex<wchar_t,c_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 201–207

```
205 Объявляет — match_results<const wchar_t*> m;
206 Возвращает regex_match(str, str + wregex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741810"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 209 · function

```
bool boost::regex_match(const wchar_t * str,wcmatch & m,const basic_regex<wchar_t,w32_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 209–215

```
214 Возвращает regex_match(str, str + wregex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741811"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 216 · function

```
bool boost::regex_match(const wchar_t * str,const basic_regex<wchar_t,w32_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 216–222

```
220 Объявляет — match_results<const wchar_t*> m;
221 Возвращает regex_match(str, str + wregex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741812"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 225 · function

```
bool boost::regex_match(const std::string & s,smatch & m,const regex & e,match_flag_type flags=match_default)
```

AST · строки 225–231

```
230 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741813"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 232 · function

```
bool boost::regex_match(const std::string & s,const regex & e,match_flag_type flags=match_default)
```

AST · строки 232–238

```
236 Объявляет — match_results<std::string::const_iterator> m;
237 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741814"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 240 · function

```
bool boost::regex_match(const std::string & s,smatch & m,const basic_regex<char,cpp_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 240–246

```
245 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741815"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 247 · function

```
bool boost::regex_match(const std::string & s,const basic_regex<char,cpp_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 247–253

```
251 Объявляет — match_results<std::string::const_iterator> m;
252 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741816"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 255 · function

```
bool boost::regex_match(const std::string & s,smatch & m,const basic_regex<char,c_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 255–261

```
260 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741817"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 262 · function

```
bool boost::regex_match(const std::string & s,const basic_regex<char,c_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 262–268

```
266 Объявляет — match_results<std::string::const_iterator> m;
267 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741818"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 270 · function

```
bool boost::regex_match(const std::string & s,smatch & m,const basic_regex<char,w32_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 270–276

```
275 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741819"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 277 · function

```
bool boost::regex_match(const std::string & s,const basic_regex<char,w32_regex_traits<char>> & e,match_flag_type flags=match_default)
```

AST · строки 277–283

```
281 Объявляет — match_results<std::string::const_iterator> m;
282 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741820"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 286 · function

```
bool boost::regex_match(const std::basic_string<wchar_t> & s,match_results<std::basic_string<wchar_t>::const_iterator> & m,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 286–292

```
291 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741821"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 293 · function

```
bool boost::regex_match(const std::basic_string<wchar_t> & s,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 293–299

```
297 Объявляет — match_results<std::basic_string<wchar_t>::const_iterator> m;
298 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741822"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 301 · function

```
bool boost::regex_match(const std::basic_string<wchar_t> & s,match_results<std::basic_string<wchar_t>::const_iterator> & m,const basic_regex<wchar_t,cpp_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 301–307

```
306 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741823"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 308 · function

```
bool boost::regex_match(const std::basic_string<wchar_t> & s,const basic_regex<wchar_t,cpp_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 308–314

```
312 Объявляет — match_results<std::basic_string<wchar_t>::const_iterator> m;
313 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741824"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 316 · function

```
bool boost::regex_match(const std::basic_string<wchar_t> & s,match_results<std::basic_string<wchar_t>::const_iterator> & m,const basic_regex<wchar_t,c_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 316–322

```
321 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741825"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 323 · function

```
bool boost::regex_match(const std::basic_string<wchar_t> & s,const basic_regex<wchar_t,c_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 323–329

```
327 Объявляет — match_results<std::basic_string<wchar_t>::const_iterator> m;
328 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741826"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 331 · function

```
bool boost::regex_match(const std::basic_string<wchar_t> & s,match_results<std::basic_string<wchar_t>::const_iterator> & m,const basic_regex<wchar_t,w32_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 331–337

```
336 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741827"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_match.hpp, строка 338 · function

```
bool boost::regex_match(const std::basic_string<wchar_t> & s,const basic_regex<wchar_t,w32_regex_traits<wchar_t>> & e,match_flag_type flags=match_default)
```

AST · строки 338–344

```
342 Объявляет — match_results<std::basic_string<wchar_t>::const_iterator> m;
343 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741828"></a>

## boost::regex_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_merge.hpp, строка 39 · function

```
OutputIterator boost::regex_merge(OutputIterator out,Iterator first,Iterator last,const basic_regex<charT,traits> & e,const charT * fmt,match_flag_type flags=match_default)
```

Возвращает результат regex_replace с аргументами out, first, last, e, fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–47

```
46 Возвращает regex_replace(out, first, last, e, fmt, flags)
```

<a id="sym-1741829"></a>

## boost::regex_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_merge.hpp, строка 50 · function

```
OutputIterator boost::regex_merge(OutputIterator out,Iterator first,Iterator last,const basic_regex<charT,traits> & e,const std::basic_string<charT> & fmt,match_flag_type flags=match_default)
```

AST · строки 50–58

```
57 Возвращает regex_merge(out, first, last, e, fmt.c_str(), flags)
```

<a id="sym-1741830"></a>

## boost::regex_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_merge.hpp, строка 61 · function

```
std::basic_string<charT> boost::regex_merge(const std::basic_string<charT> & s,const basic_regex<charT,traits> & e,const charT * fmt,match_flag_type flags=match_default)
```

Возвращает результат regex_replace с аргументами s, e, fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–67

```
66 Возвращает regex_replace(s, e, fmt, flags)
```

<a id="sym-1741831"></a>

## boost::regex_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_merge.hpp, строка 70 · function

```
std::basic_string<charT> boost::regex_merge(const std::basic_string<charT> & s,const basic_regex<charT,traits> & e,const std::basic_string<charT> & fmt,match_flag_type flags=match_default)
```

Возвращает результат regex_replace с аргументами s, e, fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–76

```
75 Возвращает regex_replace(s, e, fmt, flags)
```

<a id="sym-1741832"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 118 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741845) · [вариант 2](symbols-1744.md#sym-1743160)

<a id="sym-1741833"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 119 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage(size_type n)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741846) · [вариант 2](symbols-1744.md#sym-1743161)

<a id="sym-1741834"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::~raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 121 · function

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::~raw_storage()
```

AST · строки 121–124

```
123 Вызывает ::operator delete(start)
```

<a id="sym-1741835"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 126 · function

```
void BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::raw_storage::resize(size_type n)
```

AST с фрагментами · строки 126–148

```
128 Объявляет — size_type newsize = start ? last - start : 1024;
129 Цикл с условием — while (newsize < n)
130   Обновляет newsize операцией *= с 2
131 Объявляет — size_type datasize = end - start;
133 Записывает в newsize значение (newsize + padding_mask) & ~(padding_mask)
136 Объявляет — pointer ptr = static_cast<pointer>(::operator new(newsize));
137 Вызывает BOOST_REGEX_NOEH_ASSERT(ptr)
138 Если (start)
139   Вызывает std::memcpy(ptr, start, datasize)
142 Вызывает ::operator delete(start)
145 Записывает в start значение ptr
146 Записывает в end значение ptr + datasize
147 Записывает в last значение ptr + newsize
```

<a id="sym-1741836"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 150 · function

```
void * BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::raw_storage::extend(size_type n)
```

AST · строки 150–157

```
152 Если (size_type(last - end) < n)
153   Вызывает resize(n + (end - start))
154 Объявляет — pointer result = end;
155 Обновляет end операцией += с n
156 Возвращает result
```

<a id="sym-1741837"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 159 · function

```
void * BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::raw_storage::insert(size_type pos,size_type n)
```

AST · строки 159–168

```
161 Вызывает BOOST_REGEX_ASSERT(pos <= size_type(end - start))
162 Если (size_type(last - end) < n)
163   Вызывает resize(n + (end - start))
164 Объявляет — void* result = start + pos;
165 Вызывает std::memmove(start + pos + n, start + pos, (end - start) - pos)
166 Обновляет end операцией += с n
167 Возвращает result
```

<a id="sym-1741838"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 170 · function

```
size_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::raw_storage::size()
```

Возвращает результат size_type с аргументами end - start. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает size_type(end - start)
```

<a id="sym-1741839"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 175 · function

```
size_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::raw_storage::capacity()
```

Возвращает результат size_type с аргументами last - start. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает size_type(last - start)
```

<a id="sym-1741840"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 180 · function

```
void * BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::raw_storage::data() const
```

AST · строки 180–183

```
182 Возвращает start
```

<a id="sym-1741841"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 185 · function

```
size_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::raw_storage::index(void * ptr)
```

AST · строки 185–188

```
187 Возвращает size_type(static_cast<pointer>(ptr) - static_cast<pointer>(data()))
```

<a id="sym-1741842"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 190 · function

```
void BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::raw_storage::clear()
```

Выполняет присваивание end из start. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–193

```
192 Записывает в end значение start
```

<a id="sym-1741843"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::align

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 195 · function

```
void BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::raw_storage::align()
```

AST · строки 195–199

```
198 Записывает в end значение start + (((end - start) + padding_mask) & ~padding_mask)
```

<a id="sym-1741844"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 200 · function

```
void boost::BOOST_REGEX_DETAIL_NS::raw_storage::swap(raw_storage & that)
```

AST · строки 200–205

```
202 Вызывает std::swap(start, that.start)
203 Вызывает std::swap(end, that.end)
204 Вызывает std::swap(last, that.last)
```

<a id="sym-1741845"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 208 · function

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_RAW_BUFFER_HPP
```

AST · строки 208–211

```
210 Записывает в last значение start = end = 0
```

<a id="sym-1741846"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_raw_buffer.hpp, строка 213 · function

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage(size_type n)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_RAW_BUFFER_HPP
```

AST с фрагментами · строки 213–218

```
215 Записывает в start значение end = static_cast<pointer>(::operator new(n))
216 Обновляет BOOST_REGEX_NOEH_ASSERT(start) операцией last = с start + n
```

<a id="sym-1741847"></a>

## boost::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_replace.hpp, строка 39 · function

```
OutputIterator boost::regex_replace(OutputIterator out,BidirectionalIterator first,BidirectionalIterator last,const basic_regex<charT,traits> & e,Formatter fmt,match_flag_type flags=match_default)
```

AST · строки 39–70

```
46 Объявляет — regex_iterator<BidirectionalIterator, charT, traits> i(first, last, e, flags);
47 Объявляет — regex_iterator<BidirectionalIterator, charT, traits> j;
48 Если (i == j)
50   Если (!(flags & regex_constants::format_no_copy))
51     Записывает в out значение BOOST_REGEX_DETAIL_NS::copy(first, last, out)
53 Иначе
55   Объявляет — BidirectionalIterator last_m(first);
56   Цикл с условием — while(i != j)
58     Если (!(flags & regex_constants::format_no_copy))
59       Записывает в out значение BOOST_REGEX_DETAIL_NS::copy(i->prefix().first, i->prefix().second, out)
60     Записывает в out значение i->format(out, fmt, flags, e)
61     Записывает в last_m значение (*i)[0].second
62     Если (flags & regex_constants::format_first_only)
63       Выходит из ближайшего цикла или switch — break;
64     Операция — ++i
66   Если (!(flags & regex_constants::format_no_copy))
67     Записывает в out значение BOOST_REGEX_DETAIL_NS::copy(last_m, last, out)
69 Возвращает out
```

<a id="sym-1741848"></a>

## boost::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_replace.hpp, строка 73 · function

```
std::basic_string<charT> boost::regex_replace(const std::basic_string<charT> & s,const basic_regex<charT,traits> & e,Formatter fmt,match_flag_type flags=match_default)
```

AST · строки 73–82

```
78 Объявляет — std::basic_string<charT> result;
79 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<charT> > i(result);
80 Вызывает regex_replace(i, s.begin(), s.end(), e, fmt, flags)
81 Возвращает result
```

<a id="sym-1741849"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 37 · function

```
bool boost::regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

Возвращает результат regex_search с аргументами first, last, m, e, flags, first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–43

```
42 Возвращает regex_search(first, last, m, e, flags, first)
```

<a id="sym-1741850"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 46 · function

```
bool boost::regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags,BidiIterator base)
```

AST · строки 46–57

```
52 Если (e.flags() & regex_constants::failbit)
53   Возвращает false
55 Объявляет — BOOST_REGEX_DETAIL_NS::perl_matcher<BidiIterator, Allocator, traits> matcher(first, last, m, e, flags, base);
56 Возвращает matcher.find()
```

<a id="sym-1741851"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 67 · function

```
bool boost::regex_search(const charT * str,match_results<const charT *,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 67–73

```
72 Возвращает regex_search(str, str + traits::length(str), m, e, flags)
```

<a id="sym-1741852"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 76 · function

```
bool boost::regex_search(const std::basic_string<charT,ST,SA> & s,match_results<typename std::basic_string<charT,ST,SA>::const_iterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 76–82

```
81 Возвращает regex_search(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741853"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 84 · function

```
bool boost::regex_search(const char * str,cmatch & m,const regex & e,match_flag_type flags=match_default)
```

AST · строки 84–90

```
89 Возвращает regex_search(str, str + regex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741854"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 91 · function

```
bool boost::regex_search(const char * first,const char * last,const regex & e,match_flag_type flags=match_default)
```

AST · строки 91–97

```
95 Объявляет — cmatch m;
96 Возвращает regex_search(first, last, m, e, flags | regex_constants::match_any)
```

<a id="sym-1741855"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 100 · function

```
bool boost::regex_search(const wchar_t * str,wcmatch & m,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 100–106

```
105 Возвращает regex_search(str, str + wregex::traits_type::length(str), m, e, flags)
```

<a id="sym-1741856"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 107 · function

```
bool boost::regex_search(const wchar_t * first,const wchar_t * last,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 107–113

```
111 Объявляет — wcmatch m;
112 Возвращает regex_search(first, last, m, e, flags | regex_constants::match_any)
```

<a id="sym-1741857"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 115 · function

```
bool boost::regex_search(const std::string & s,smatch & m,const regex & e,match_flag_type flags=match_default)
```

AST · строки 115–121

```
120 Возвращает regex_search(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741858"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 123 · function

```
bool boost::regex_search(const std::basic_string<wchar_t> & s,wsmatch & m,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 123–129

```
128 Возвращает regex_search(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1741859"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 135 · function

```
bool boost::regex_search(BidiIterator first,BidiIterator last,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 135–146

```
139 Если (e.flags() & regex_constants::failbit)
140   Возвращает false
142 Объявляет — match_results<BidiIterator> m;
143 Операция — typedef typename match_results<BidiIterator>::allocator_type match_alloc_type;
144 Объявляет — BOOST_REGEX_DETAIL_NS::perl_matcher<BidiIterator, match_alloc_type, traits> matcher(first, last, m, e, flags | regex_constants::match_any, first);
145 Возвращает matcher.find()
```

<a id="sym-1741860"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 151 · function

```
bool boost::regex_search(const charT * str,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 151–156

```
155 Возвращает regex_search(str, str + traits::length(str), e, flags)
```

<a id="sym-1741861"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 159 · function

```
bool boost::regex_search(const std::basic_string<charT,ST,SA> & s,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 159–164

```
163 Возвращает regex_search(s.begin(), s.end(), e, flags)
```

<a id="sym-1741862"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 166 · function

```
bool boost::regex_search(const char * str,const regex & e,match_flag_type flags=match_default)
```

AST · строки 166–172

```
170 Объявляет — cmatch m;
171 Возвращает regex_search(str, str + regex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741863"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 174 · function

```
bool boost::regex_search(const wchar_t * str,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 174–180

```
178 Объявляет — wcmatch m;
179 Возвращает regex_search(str, str + wregex::traits_type::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741864"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 182 · function

```
bool boost::regex_search(const std::string & s,const regex & e,match_flag_type flags=match_default)
```

AST · строки 182–188

```
186 Объявляет — smatch m;
187 Возвращает regex_search(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741865"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_search.hpp, строка 190 · function

```
bool boost::regex_search(const std::basic_string<wchar_t> & s,const wregex & e,match_flag_type flags=match_default)
```

AST · строки 190–196

```
194 Объявляет — wsmatch m;
195 Возвращает regex_search(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1741866"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_split.hpp, строка 47 · function

```
const basic_regex<charT> & boost::BOOST_REGEX_DETAIL_NS::get_default_expression(charT)
```

Границы Ctags · строки 47–52

```
49 Объявляет — static const charT expression_text[4] = { '\\', 's', '+', '\00', };
50 Объявляет — static const basic_regex<charT> e(expression_text);
51 Возвращает e
```

<a id="sym-1741867"></a>

## boost::BOOST_REGEX_DETAIL_NS::split_pred::split_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_split.hpp, строка 64 · function

```
boost::BOOST_REGEX_DETAIL_NS::split_pred::split_pred(iterator_type * a,OutputIterator * b,std::size_t * c)
```

AST · строки 64–65

```
65 Инициализирует — : p_last(a), p_out(b), p_max(c), initial_max(*c)
65 Пустое тело функции.
```

<a id="sym-1741868"></a>

## boost::BOOST_REGEX_DETAIL_NS::split_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_split.hpp, строка 67 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::split_pred::operator ()(const match_results<iterator_type> & what)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741869"></a>

## boost::BOOST_REGEX_DETAIL_NS::split_pred::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_split.hpp, строка 71 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::split_pred::operator () (const match_results<iterator_type> & what)
```

AST · строки 71–100

```
74 Записывает в *p_last значение what[0].second
75 Если (what.size() > 1)
78   Цикл — for(unsigned i = 1; i < what.size(); ++i)
80     Записывает в *(*p_out) значение what.str(i)
81     Операция — ++(*p_out)
82     Если (0 == --*p_max)
82       Возвращает false
84   Возвращает *p_max != 0
86 Иначе
89   Объявляет — const sub_match<iterator_type>& sub = what[-1];
90   Если ((sub.first != sub.second) || (*p_max != initial_max))
92     Записывает в *(*p_out) значение sub.str()
93     Операция — ++(*p_out)
94     Возвращает --*p_max
99 Возвращает true
```

<a id="sym-1741870"></a>

## boost::regex_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_split.hpp, строка 105 · function

```
std::size_t boost::regex_split(OutputIterator out,std::basic_string<charT,Traits1,Alloc1> & s,const basic_regex<charT,Traits2> & e,match_flag_type flags,std::size_t max_split)
```

AST · строки 105–137

```
111 Операция — typedef typename std::basic_string<charT, Traits1, Alloc1>::const_iterator ci_t;
113 Объявляет — ci_t last = s.begin();
114 Объявляет — std::size_t init_size = max_split;
115 Объявляет — BOOST_REGEX_DETAIL_NS::split_pred<OutputIterator, charT, Traits1, Alloc1> pred(&last, &out, &max_split);
116 Объявляет — ci_t i, j;
117 Записывает в i значение s.begin()
118 Записывает в j значение s.end()
119 Вызывает regex_grep(pred, i, j, e, flags)
124 Если (max_split && (last != s.end()) && (e.mark_count() == 0))
126   Записывает в *out значение std::basic_string<charT, Traits1, Alloc1>((ci_t)last, (ci_t)s.end())
127   Операция — ++out
128   Записывает в last значение s.end()
129   Операция — --max_split
133 Вызывает s.erase(0, last - s.begin())
136 Возвращает init_size - max_split
```

<a id="sym-1741871"></a>

## boost::regex_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_split.hpp, строка 140 · function

```
std::size_t boost::regex_split(OutputIterator out,std::basic_string<charT,Traits1,Alloc1> & s,const basic_regex<charT,Traits2> & e,match_flag_type flags=match_default)
```

Возвращает результат regex_split с аргументами out, s, e, flags, UINT_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–146

```
145 Возвращает regex_split(out, s, e, flags, UINT_MAX)
```

<a id="sym-1741872"></a>

## boost::regex_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_split.hpp, строка 149 · function

```
std::size_t boost::regex_split(OutputIterator out,std::basic_string<charT,Traits1,Alloc1> & s)
```

AST · строки 149–153

```
152 Возвращает regex_split(out, s, BOOST_REGEX_DETAIL_NS::get_default_expression(charT(0)), match_default, UINT_MAX)
```

<a id="sym-1741873"></a>

## boost::regex_token_iterator_implementation::regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 69 · function

```
boost::regex_token_iterator_implementation::regex_token_iterator_implementation(const regex_token_iterator_implementation & other)
```

AST · строки 69–70

```
70 Инициализирует — : what(other.what), base(other.base), end(other.end), re(other.re), flags(other.flags), result(other.result), N(other.N), subs(other.subs)
70 Пустое тело функции.
```

<a id="sym-1741874"></a>

## boost::regex_token_iterator_implementation::regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 71 · function

```
boost::regex_token_iterator_implementation::regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,int sub,match_flag_type f)
```

AST · строки 71–72

```
72 Инициализирует — : end(last), re(*p), flags(f), N(0)
72 Вызывает subs.push_back(sub)
```

<a id="sym-1741875"></a>

## boost::regex_token_iterator_implementation::regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 73 · function

```
boost::regex_token_iterator_implementation::regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const std::vector<int> & v,match_flag_type f)
```

AST · строки 73–74

```
74 Инициализирует — : end(last), re(*p), flags(f), N(0), subs(v)
74 Пустое тело функции.
```

<a id="sym-1741876"></a>

## boost::regex_token_iterator_implementation::regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 80 · function

```
boost::regex_token_iterator_implementation::regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const T & submatches,match_flag_type f)
```

AST · строки 80–90

```
81 Инициализирует — : end(last), re(*p), flags(f), N(0)
84 Вызывает BOOST_STATIC_ASSERT(::boost::is_array<T>::value)
85 Объявляет — const std::size_t array_size = sizeof(T) / sizeof(submatches[0]);
86 Цикл — for(std::size_t i = 0; i < array_size; ++i)
88   Вызывает subs.push_back(submatches[i])
```

<a id="sym-1741877"></a>

## boost::regex_token_iterator_implementation::regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 93 · function

```
boost::regex_token_iterator_implementation::regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const int (& submatches)[CN],match_flag_type f)
```

AST · строки 93–100

```
94 Инициализирует — : end(last), re(*p), flags(f), N(0)
96 Цикл — for(std::size_t i = 0; i < CN; ++i)
98   Вызывает subs.push_back(submatches[i])
```

<a id="sym-1741878"></a>

## boost::regex_token_iterator_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 103 · function

```
bool boost::regex_token_iterator_implementation::init(BidirectionalIterator first)
```

AST · строки 103–122

```
105 Записывает в N значение 0
106 Записывает в base значение first
107 Если (regex_search(first, end, what, re, flags, base) == true)
109   Записывает в N значение 0
110   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[(int)subs[N]])
111   Возвращает true
113 Иначе
113   Если ((subs[N] == -1) && (first != end))
115     Записывает в result.first значение first
116     Записывает в result.second значение end
117     Записывает в result.matched значение (first != end)
118     Записывает в N значение -1
119     Возвращает true
121 Возвращает false
```

<a id="sym-1741879"></a>

## boost::regex_token_iterator_implementation::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 123 · function

```
bool boost::regex_token_iterator_implementation::compare(const regex_token_iterator_implementation & that)
```

AST · строки 123–132

```
125 Если (this == &that)
125   Возвращает true
126 Возвращает (&re.get_data() == &that.re.get_data()) && (end == that.end) && (flags == that.flags) && (N == that.N) && (what[0].first == that.what[0].first) && (what[0].second == that.what[0].second)
```

<a id="sym-1741880"></a>

## boost::regex_token_iterator_implementation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 133 · function

```
const value_type & boost::regex_token_iterator_implementation::get()
```

Границы Ctags · строки 133–134

```
134 Возвращает result
```

<a id="sym-1741881"></a>

## boost::regex_token_iterator_implementation::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 135 · function

```
bool boost::regex_token_iterator_implementation::next()
```

AST · строки 135–163

```
137 Если (N == -1)
138   Возвращает false
139 Если (N+1 < (int)subs.size())
141   Операция — ++N
142   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[subs[N]])
143   Возвращает true
147 Объявляет — BidirectionalIterator last_end(what[0].second);
148 Если (regex_search(last_end, end, what, re, ((what[0].first == what[0].second) ? flags | regex_constants::match_not_initial_null : flags), base))
150   Записывает в N значение 0
151   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[subs[N]])
152   Возвращает true
154 Иначе
154   Если ((last_end != end) && (subs[0] == -1))
156     Записывает в N значение -1
157     Записывает в result.first значение last_end
158     Записывает в result.second значение end
159     Записывает в result.matched значение (last_end != end)
160     Возвращает true
162 Возвращает false
```

<a id="sym-1741882"></a>

## boost::regex_token_iterator_implementation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 165 · prototype

```
regex_token_iterator_implementation & boost::regex_token_iterator_implementation::operator =(const regex_token_iterator_implementation &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741883"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 185 · function

```
boost::regex_token_iterator::regex_token_iterator()
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1741884"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 186 · function

```
boost::regex_token_iterator::regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,int submatch=0,match_flag_type m=match_default)
```

AST · строки 186–192

```
188 Инициализирует — : pdata(new impl(&re, b, submatch, m))
190 Если (!pdata->init(a))
191   Вызывает pdata.reset()
```

<a id="sym-1741885"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 193 · function

```
boost::regex_token_iterator::regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const std::vector<int> & submatches,match_flag_type m=match_default)
```

AST · строки 193–199

```
195 Инициализирует — : pdata(new impl(&re, b, submatches, m))
197 Если (!pdata->init(a))
198   Вызывает pdata.reset()
```

<a id="sym-1741886"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 205 · function

```
boost::regex_token_iterator::regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const T & submatches,match_flag_type m=match_default)
```

AST · строки 205–211

```
207 Инициализирует — : pdata(new impl(&re, b, submatches, m))
209 Если (!pdata->init(a))
210   Вызывает pdata.reset()
```

<a id="sym-1741887"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 214 · function

```
boost::regex_token_iterator::regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const int (& submatches)[N],match_flag_type m=match_default)
```

AST · строки 214–220

```
216 Инициализирует — : pdata(new impl(&re, b, submatches, m))
218 Если (!pdata->init(a))
219   Вызывает pdata.reset()
```

<a id="sym-1741888"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 223 · function

```
boost::regex_token_iterator::regex_token_iterator(const regex_token_iterator & that)
```

AST · строки 223–224

```
224 Инициализирует — : pdata(that.pdata)
224 Пустое тело функции.
```

<a id="sym-1741889"></a>

## boost::regex_token_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 225 · function

```
regex_token_iterator & boost::regex_token_iterator::operator =(const regex_token_iterator & that)
```

Границы Ctags · строки 225–229

```
227 Записывает в pdata значение that.pdata
228 Возвращает *this
```

<a id="sym-1741890"></a>

## boost::regex_token_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 230 · function

```
bool boost::regex_token_iterator::operator ==(const regex_token_iterator & that) const
```

AST · строки 230–235

```
232 Если ((pdata.get() == 0) || (that.pdata.get() == 0))
233   Возвращает pdata.get() == that.pdata.get()
234 Возвращает pdata->compare(*(that.pdata.get()))
```

<a id="sym-1741891"></a>

## boost::regex_token_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 236 · function

```
bool boost::regex_token_iterator::operator !=(const regex_token_iterator & that) const
```

AST · строки 236–237

```
237 Возвращает !(*this == that)
```

<a id="sym-1741892"></a>

## boost::regex_token_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 238 · function

```
const value_type & boost::regex_token_iterator::operator *() const
```

Возвращает результат pdata->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 238–239

```
239 Возвращает pdata->get()
```

<a id="sym-1741893"></a>

## boost::regex_token_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 240 · function

```
const value_type * boost::regex_token_iterator::operator ->() const
```

AST · строки 240–241

```
241 Возвращает &(pdata->get())
```

<a id="sym-1741894"></a>

## boost::regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 242 · function

```
regex_token_iterator & boost::regex_token_iterator::operator ++()
```

Границы Ctags · строки 242–250

```
244 Вызывает cow()
245 Если (0 == pdata->next())
247   Вызывает pdata.reset()
249 Возвращает *this
```

<a id="sym-1741895"></a>

## boost::regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 251 · function

```
regex_token_iterator boost::regex_token_iterator::operator ++(int)
```

AST · строки 251–256

```
253 Объявляет — regex_token_iterator result(*this);
254 Операция — ++(*this)
255 Возвращает result
```

<a id="sym-1741896"></a>

## boost::regex_token_iterator::cow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 261 · function

```
void boost::regex_token_iterator::cow()
```

AST · строки 261–268

```
264 Если (pdata.get() && !pdata.unique())
266   Вызывает pdata.reset(new impl(*(pdata.get())))
```

<a id="sym-1741897"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 279 · function

```
regex_token_iterator<const charT *,charT,traits> boost::make_regex_token_iterator(const charT * p,const basic_regex<charT,traits> & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 279–282

```
281 Возвращает regex_token_iterator<const charT*, charT, traits>(p, p+traits::length(p), e, submatch, m)
```

<a id="sym-1741898"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 284 · function

```
regex_token_iterator<typename std::basic_string<charT,ST,SA>::const_iterator,charT,traits> boost::make_regex_token_iterator(const std::basic_string<charT,ST,SA> & p,const basic_regex<charT,traits> & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 284–287

```
286 Возвращает regex_token_iterator<typename std::basic_string<charT, ST, SA>::const_iterator, charT, traits>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1741899"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 289 · function

```
regex_token_iterator<const charT *,charT,traits> boost::make_regex_token_iterator(const charT * p,const basic_regex<charT,traits> & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 289–292

```
291 Возвращает regex_token_iterator<const charT*, charT, traits>(p, p+traits::length(p), e, submatch, m)
```

<a id="sym-1741900"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 294 · function

```
regex_token_iterator<typename std::basic_string<charT,ST,SA>::const_iterator,charT,traits> boost::make_regex_token_iterator(const std::basic_string<charT,ST,SA> & p,const basic_regex<charT,traits> & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 294–297

```
296 Возвращает regex_token_iterator<typename std::basic_string<charT, ST, SA>::const_iterator, charT, traits>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1741901"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 299 · function

```
regex_token_iterator<const charT *,charT,traits> boost::make_regex_token_iterator(const charT * p,const basic_regex<charT,traits> & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 299–302

```
301 Возвращает regex_token_iterator<const charT*, charT, traits>(p, p+traits::length(p), e, submatch, m)
```

<a id="sym-1741902"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_token_iterator.hpp, строка 304 · function

```
regex_token_iterator<typename std::basic_string<charT,ST,SA>::const_iterator,charT,traits> boost::make_regex_token_iterator(const std::basic_string<charT,ST,SA> & p,const basic_regex<charT,traits> & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 304–307

```
306 Возвращает regex_token_iterator<typename std::basic_string<charT, ST, SA>::const_iterator, charT, traits>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1741903"></a>

## boost::regex_traits::regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 75 · function

```
boost::regex_traits::regex_traits()
```

AST · строки 75–75

```
75 Инициализирует — : implementationT()
75 Пустое тело функции.
```

<a id="sym-1741904"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 100 · function

```
std::string boost::BOOST_REGEX_DETAIL_NS::default_wrapper::error_string(::boost::regex_constants::error_type e) const
```

AST · строки 100–103

```
102 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::get_default_error_string(e)
```

<a id="sym-1741905"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 104 · function

```
::boost::regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::syntax_type(char_type c) const
```

AST · строки 104–107

```
106 Возвращает ((c & 0x7f) == c) ? get_default_syntax_type(static_cast<char>(c)) : ::boost::regex_constants::syntax_char
```

<a id="sym-1741906"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 108 · function

```
::boost::regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::escape_syntax_type(char_type c) const
```

AST · строки 108–111

```
110 Возвращает ((c & 0x7f) == c) ? get_default_escape_syntax_type(static_cast<char>(c)) : ::boost::regex_constants::escape_type_identity
```

<a id="sym-1741907"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 112 · function

```
boost::intmax_t boost::BOOST_REGEX_DETAIL_NS::default_wrapper::toi(const char_type * & p1,const char_type * p2,int radix) const
```

AST · строки 112–115

```
114 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_toi(p1, p2, radix, *this)
```

<a id="sym-1741908"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 116 · function

```
char_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::translate(char_type c,bool icase) const
```

AST · строки 116–119

```
118 Возвращает (icase ? this->translate_nocase(c) : this->translate(c))
```

<a id="sym-1741909"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 120 · function

```
char_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::translate(char_type c) const
```

Возвращает результат BaseT::translate с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает BaseT::translate(c)
```

<a id="sym-1741910"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 124 · function

```
char_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::tolower(char_type c) const
```

AST · строки 124–127

```
126 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_lower(c)
```

<a id="sym-1741911"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 128 · function

```
char_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::toupper(char_type c) const
```

AST · строки 128–131

```
130 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_upper(c)
```

<a id="sym-1741912"></a>

## boost::regex_traits_wrapper::regex_traits_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 169 · function

```
boost::regex_traits_wrapper::regex_traits_wrapper()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1741913"></a>

## boost::regex_traits_wrapper::regex_traits_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 171 · prototype

```
boost::regex_traits_wrapper::regex_traits_wrapper(const regex_traits_wrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741914"></a>

## boost::regex_traits_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits.hpp, строка 172 · prototype

```
regex_traits_wrapper & boost::regex_traits_wrapper::operator =(const regex_traits_wrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1741915"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 63 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_extended(charT c)
```

AST · строки 63–67

```
65 Операция — typedef typename make_unsigned<charT>::type unsigned_type;
66 Возвращает (sizeof(charT) > 1) && (static_cast<unsigned_type>(c) >= 256u)
```

<a id="sym-1741916"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 68 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_extended(char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–69

```
69 Возвращает false
```

<a id="sym-1741917"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 71 · function

```
const char * BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::get_default_syntax(regex_constants::syntax_type n)
```

AST · строки 71–139

```
75 Объявляет — const char* messages[] = { "", "(", ")", "$", "^", ".", "*", "+", "?", "[", "]", "|", "\\", "#", "-", "{", "}", "0123456789", "b", "B", "<", ">", "", "", "A`", "z'", "\n", ",", "a", "f", "n", "r", "t", "v", "x", "c", ":", "=", "e", "", "", "", "", "", "", "", "", "E", "Q", "X", "C", "Z", "G", "!", "p", "P", "N", "gk", "K", "R", };
138 Возвращает ((n >= (sizeof(messages) / sizeof(messages[1]))) ? "" : messages[n])
```

<a id="sym-1741918"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 141 · function

```
const char * BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::get_default_error_string(regex_constants::error_type n)
```

AST · строки 141–172

```
143 Объявляет — static const char* const s_default_error_messages[] = { "Success", /* REG_NOERROR 0 error_ok */ "No match", /* REG_NOMATCH 1 error_no_match */ "Invalid regular expression.", /* REG_BADPAT 2 error_bad_pattern */ "Invalid collation character.", /* REG_ECOLLATE 3 error_collate */ "Invalid character class name, collating name, or character range.", /* REG_ECTYPE 4 error_ctype */ "Invalid or unterminated escape sequence.", /* REG_EESCAPE 5 error_escape */ "Invalid back reference: specified capturing group does not exist.", /* REG_ESUBREG 6 error_backref */ "Unmatched [ or [^ in character class declaration.", /* REG_EBRACK 7 error_brack */ "Unmatched marking parenthesis ( or \\(.", /* REG_EPAREN 8 error_paren */ "Unmatched quantified repeat operator { or \\{.", /* REG_EBRACE 9 error_brace */ "Invalid content of repeat range.", /* REG_BADBR 10 error_badbrace */ "Invalid range end in character class", /* REG_ERANGE 11 error_range */ "Out of memory.", /* REG_ESPACE 12 error_space NOT USED */ "Invalid preceding regular expression prior to repetition operator.", /* REG_BADRPT 13 error_badrepeat */ "Premature end of regular expression", /* REG_EEND 14 error_end NOT USED */ "Regular expression is too large.", /* REG_ESIZE 15 error_size NOT USED */ "Unmatched ) or \\)", /* REG_ERPAREN 16 error_right_paren NOT USED */ "Empty regular expression.", /* REG_EMPTY 17 error_empty */ "The complexity of matching the regular expression exceeded predefined bounds.  " "Try refactoring the regular expression to make each choice made by the state machine unambiguous.  " "This exception is thrown to prevent \"eternal\" matches that take an " "indefinite period time to locate.", /* REG_ECOMPLEXITY 18 error_complexity */ "Ran out of stack space trying to match the regular expression.", /* REG_ESTACK 19 error_stack */ "Invalid or unterminated Perl (?...) sequence.", /* REG_E_PERL 20 error_perl */ "Unknown error.", /* REG_E_UNKNOWN 21 error_unknown */ };
171 Возвращает (n > ::boost::regex_constants::error_unknown) ? s_default_error_messages[::boost::regex_constants::error_unknown] : s_default_error_messages[n]
```

<a id="sym-1741919"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 174 · function

```
regex_constants::syntax_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::get_default_syntax_type(char c)
```

AST · строки 174–367

```
180 Объявляет — static regex_constants::syntax_type char_syntax[] = { regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_newline, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /* */ // 32 regex_constants::syntax_not, /*!*/ regex_constants::syntax_char, /*"*/ regex_constants::syntax_hash, /*#*/ regex_constants::syntax_dollar, /*$*/ regex_constants::syntax_char, /*%*/ regex_constants::syntax_char, /*&*/ regex_constants::escape_type_end_buffer, /*'*/ regex_constants::syntax_open_mark, /*(*/ regex_constants::syntax_close_mark, /*)*/ regex_constants::syntax_star, /***/ regex_constants::syntax_plus, /*+*/ regex_constants::syntax_comma, /*,*/ regex_constants::syntax_dash, /*-*/ regex_constants::syntax_dot, /*.*/ regex_constants::syntax_char, /*/*/ regex_constants::syntax_digit, /*0*/ regex_constants::syntax_digit, /*1*/ regex_constants::syntax_digit, /*2*/ regex_constants::syntax_digit, /*3*/ regex_constants::syntax_digit, /*4*/ regex_constants::syntax_digit, /*5*/ regex_constants::syntax_digit, /*6*/ regex_constants::syntax_digit, /*7*/ regex_constants::syntax_digit, /*8*/ regex_constants::syntax_digit, /*9*/ regex_constants::syntax_colon, /*:*/ regex_constants::syntax_char, /*;*/ regex_constants::escape_type_left_word, /*<*/ regex_constants::syntax_equal, /*=*/ regex_constants::escape_type_right_word, /*>*/ regex_constants::syntax_question, /*?*/ regex_constants::syntax_char, /*@*/ regex_constants::syntax_char, /*A*/ regex_constants::syntax_char, /*B*/ regex_constants::syntax_char, /*C*/ regex_constants::syntax_char, /*D*/ regex_constants::syntax_char, /*E*/ regex_constants::syntax_char, /*F*/ regex_constants::syntax_char, /*G*/ regex_constants::syntax_char, /*H*/ regex_constants::syntax_char, /*I*/ regex_constants::syntax_char, /*J*/ regex_constants::syntax_char, /*K*/ regex_constants::syntax_char, /*L*/ regex_constants::syntax_char, /*M*/ regex_constants::syntax_char, /*N*/ regex_constants::syntax_char, /*O*/ regex_constants::syntax_char, /*P*/ regex_constants::syntax_char, /*Q*/ regex_constants::syntax_char, /*R*/ regex_constants::syntax_char, /*S*/ regex_constants::syntax_char, /*T*/ regex_constants::syntax_char, /*U*/ regex_constants::syntax_char, /*V*/ regex_constants::syntax_char, /*W*/ regex_constants::syntax_char, /*X*/ regex_constants::syntax_char, /*Y*/ regex_constants::syntax_char, /*Z*/ regex_constants::syntax_open_set, /*[*/ regex_constants::syntax_escape, /*\*/ regex_constants::syntax_close_set, /*]*/ regex_constants::syntax_caret, /*^*/ regex_constants::syntax_char, /*_*/ regex_constants::syntax_char, /*`*/ regex_constants::syntax_char, /*a*/ regex_constants::syntax_char, /*b*/ regex_constants::syntax_char, /*c*/ regex_constants::syntax_char, /*d*/ regex_constants::syntax_char, /*e*/ regex_constants::syntax_char, /*f*/ regex_constants::syntax_char, /*g*/ regex_constants::syntax_char, /*h*/ regex_constants::syntax_char, /*i*/ regex_constants::syntax_char, /*j*/ regex_constants::syntax_char, /*k*/ regex_constants::syntax_char, /*l*/ regex_constants::syntax_char, /*m*/ regex_constants::syntax_char, /*n*/ regex_constants::syntax_char, /*o*/ regex_constants::syntax_char, /*p*/ regex_constants::syntax_char, /*q*/ regex_constants::syntax_char, /*r*/ regex_constants::syntax_char, /*s*/ regex_constants::syntax_char, /*t*/ regex_constants::syntax_char, /*u*/ regex_constants::syntax_char, /*v*/ regex_constants::syntax_char, /*w*/ regex_constants::syntax_char, /*x*/ regex_constants::syntax_char, /*y*/ regex_constants::syntax_char, /*z*/ regex_constants::syntax_open_brace, /*{*/ regex_constants::syntax_or, /*|*/ regex_constants::syntax_close_brace, /*}*/ regex_constants::syntax_char, /*~*/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ };
366 Возвращает char_syntax[(unsigned char)c]
```

<a id="sym-1741920"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 369 · function

```
regex_constants::escape_syntax_type BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::get_default_escape_syntax_type(char c)
```

AST · строки 369–562

```
375 Объявляет — static regex_constants::escape_syntax_type char_syntax[] = { regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /* */ // 32 regex_constants::escape_type_identity, /*!*/ regex_constants::escape_type_identity, /*"*/ regex_constants::escape_type_identity, /*#*/ regex_constants::escape_type_identity, /*$*/ regex_constants::escape_type_identity, /*%*/ regex_constants::escape_type_identity, /*&*/ regex_constants::escape_type_end_buffer, /*'*/ regex_constants::syntax_open_mark, /*(*/ regex_constants::syntax_close_mark, /*)*/ regex_constants::escape_type_identity, /***/ regex_constants::syntax_plus, /*+*/ regex_constants::escape_type_identity, /*,*/ regex_constants::escape_type_identity, /*-*/ regex_constants::escape_type_identity, /*.*/ regex_constants::escape_type_identity, /*/*/ regex_constants::escape_type_decimal, /*0*/ regex_constants::escape_type_backref, /*1*/ regex_constants::escape_type_backref, /*2*/ regex_constants::escape_type_backref, /*3*/ regex_constants::escape_type_backref, /*4*/ regex_constants::escape_type_backref, /*5*/ regex_constants::escape_type_backref, /*6*/ regex_constants::escape_type_backref, /*7*/ regex_constants::escape_type_backref, /*8*/ regex_constants::escape_type_backref, /*9*/ regex_constants::escape_type_identity, /*:*/ regex_constants::escape_type_identity, /*;*/ regex_constants::escape_type_left_word, /*<*/ regex_constants::escape_type_identity, /*=*/ regex_constants::escape_type_right_word, /*>*/ regex_constants::syntax_question, /*?*/ regex_constants::escape_type_identity, /*@*/ regex_constants::escape_type_start_buffer, /*A*/ regex_constants::escape_type_not_word_assert, /*B*/ regex_constants::escape_type_C, /*C*/ regex_constants::escape_type_not_class, /*D*/ regex_constants::escape_type_E, /*E*/ regex_constants::escape_type_not_class, /*F*/ regex_constants::escape_type_G, /*G*/ regex_constants::escape_type_not_class, /*H*/ regex_constants::escape_type_not_class, /*I*/ regex_constants::escape_type_not_class, /*J*/ regex_constants::escape_type_reset_start_mark, /*K*/ regex_constants::escape_type_not_class, /*L*/ regex_constants::escape_type_not_class, /*M*/ regex_constants::escape_type_named_char, /*N*/ regex_constants::escape_type_not_class, /*O*/ regex_constants::escape_type_not_property, /*P*/ regex_constants::escape_type_Q, /*Q*/ regex_constants::escape_type_line_ending, /*R*/ regex_constants::escape_type_not_class, /*S*/ regex_constants::escape_type_not_class, /*T*/ regex_constants::escape_type_not_class, /*U*/ regex_constants::escape_type_not_class, /*V*/ regex_constants::escape_type_not_class, /*W*/ regex_constants::escape_type_X, /*X*/ regex_constants::escape_type_not_class, /*Y*/ regex_constants::escape_type_Z, /*Z*/ regex_constants::escape_type_identity, /*[*/ regex_constants::escape_type_identity, /*\*/ regex_constants::escape_type_identity, /*]*/ regex_constants::escape_type_identity, /*^*/ regex_constants::escape_type_identity, /*_*/ regex_constants::escape_type_start_buffer, /*`*/ regex_constants::escape_type_control_a, /*a*/ regex_constants::escape_type_word_assert, /*b*/ regex_constants::escape_type_ascii_control, /*c*/ regex_constants::escape_type_class, /*d*/ regex_constants::escape_type_e, /*e*/ regex_constants::escape_type_control_f, /*f*/ regex_constants::escape_type_extended_backref, /*g*/ regex_constants::escape_type_class, /*h*/ regex_constants::escape_type_class, /*i*/ regex_constants::escape_type_class, /*j*/ regex_constants::escape_type_extended_backref, /*k*/ regex_constants::escape_type_class, /*l*/ regex_constants::escape_type_class, /*m*/ regex_constants::escape_type_control_n, /*n*/ regex_constants::escape_type_class, /*o*/ regex_constants::escape_type_property, /*p*/ regex_constants::escape_type_class, /*q*/ regex_constants::escape_type_control_r, /*r*/ regex_constants::escape_type_class, /*s*/ regex_constants::escape_type_control_t, /*t*/ regex_constants::escape_type_class, /*u*/ regex_constants::escape_type_control_v, /*v*/ regex_constants::escape_type_class, /*w*/ regex_constants::escape_type_hex, /*x*/ regex_constants::escape_type_class, /*y*/ regex_constants::escape_type_end_buffer, /*z*/ regex_constants::syntax_open_brace, /*{*/ regex_constants::syntax_or, /*|*/ regex_constants::syntax_close_brace, /*}*/ regex_constants::escape_type_identity, /*~*/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ };
561 Возвращает char_syntax[(unsigned char)c]
```

<a id="sym-1741921"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 565 · function

```
bool BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::is_combining_implementation(boost::uint_least16_t c)
```

AST · строки 565–612

```
567 Объявляет — const boost::uint_least16_t combining_ranges[] = { 0x0300, 0x0361, 0x0483, 0x0486, 0x0903, 0x0903, 0x093E, 0x0940, 0x0949, 0x094C, 0x0982, 0x0983, 0x09BE, 0x09C0, 0x09C7, 0x09CC, 0x09D7, 0x09D7, 0x0A3E, 0x0A40, 0x0A83, 0x0A83, 0x0ABE, 0x0AC0, 0x0AC9, 0x0ACC, 0x0B02, 0x0B03, 0x0B3E, 0x0B3E, 0x0B40, 0x0B40, 0x0B47, 0x0B4C, 0x0B57, 0x0B57, 0x0B83, 0x0B83, 0x0BBE, 0x0BBF, 0x0BC1, 0x0BCC, 0x0BD7, 0x0BD7, 0x0C01, 0x0C03, 0x0C41, 0x0C44, 0x0C82, 0x0C83, 0x0CBE, 0x0CBE, 0x0CC0, 0x0CC4, 0x0CC7, 0x0CCB, 0x0CD5, 0x0CD6, 0x0D02, 0x0D03, 0x0D3E, 0x0D40, 0x0D46, 0x0D4C, 0x0D57, 0x0D57, 0x0F7F, 0x0F7F, 0x20D0, 0x20E1, 0x3099, 0x309A, 0xFE20, 0xFE23, 0xffff, 0xffff, };
606 Объявляет — const boost::uint_least16_t* p = combining_ranges + 1;
607 Цикл с условием — while (*p < c)
607   Обновляет p операцией += с 2
608 Операция — --p
609 Если ((c >= *p) && (c <= *(p + 1)))
610   Возвращает true
611 Возвращает false
```

<a id="sym-1741922"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 615 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(charT c)
```

AST · строки 615–618

```
617 Возвращает (c <= static_cast<charT>(0)) ? false : ((c >= static_cast<charT>((std::numeric_limits<uint_least16_t>::max)())) ? false : is_combining_implementation(static_cast<unsigned short>(c)))
```

<a id="sym-1741923"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 620 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 620–623

```
622 Возвращает false
```

<a id="sym-1741924"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 625 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(signed char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 625–628

```
627 Возвращает false
```

<a id="sym-1741925"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 630 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(unsigned char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 630–633

```
632 Возвращает false
```

<a id="sym-1741926"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 637 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(wchar_t c)
```

AST · строки 637–640

```
639 Возвращает is_combining_implementation(static_cast<unsigned short>(c))
```

<a id="sym-1741927"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 644 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(wchar_t c)
```

AST · строки 644–647

```
646 Возвращает is_combining_implementation(static_cast<unsigned short>(c))
```

<a id="sym-1741928"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 650 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(wchar_t c)
```

AST · строки 650–653

```
652 Возвращает (c >= (std::numeric_limits<uint_least16_t>::max)()) ? false : is_combining_implementation(static_cast<unsigned short>(c))
```

<a id="sym-1741929"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 662 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_separator(charT c)
```

AST · строки 662–671

```
664 Возвращает BOOST_REGEX_MAKE_BOOL( (c == static_cast<charT>('\n')) || (c == static_cast<charT>('\r')) || (c == static_cast<charT>('\f')) || (static_cast<boost::uint16_t>(c) == 0x2028u) || (static_cast<boost::uint16_t>(c) == 0x2029u) || (static_cast<boost::uint16_t>(c) == 0x85u))
```

<a id="sym-1741930"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 673 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_separator(char c)
```

AST · строки 673–676

```
675 Возвращает BOOST_REGEX_MAKE_BOOL((c == '\n') || (c == '\r') || (c == '\f'))
```

<a id="sym-1741931"></a>

## boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 681 · function

```
std::string BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name(const std::string & name)
```

AST · строки 681–751

```
686 Объявляет — static const char* def_coll_names[] = { "NUL", "SOH", "STX", "ETX", "EOT", "ENQ", "ACK", "alert", "backspace", "tab", "newline", "vertical-tab", "form-feed", "carriage-return", "SO", "SI", "DLE", "DC1", "DC2", "DC3", "DC4", "NAK", "SYN", "ETB", "CAN", "EM", "SUB", "ESC", "IS4", "IS3", "IS2", "IS1", "space", "exclamation-mark", "quotation-mark", "number-sign", "dollar-sign", "percent-sign", "ampersand", "apostrophe", "left-parenthesis", "right-parenthesis", "asterisk", "plus-sign", "comma", "hyphen", "period", "slash", "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "colon", "semicolon", "less-than-sign", "equals-sign", "greater-than-sign", "question-mark", "commercial-at", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "left-square-bracket", "backslash", "right-square-bracket", "circumflex", "underscore", "grave-accent", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "left-curly-bracket", "vertical-line", "right-curly-bracket", "tilde", "DEL", "", };
707 Объявляет — static const char* def_multi_coll[] = { "ae", "Ae", "AE", "ch", "Ch", "CH", "ll", "Ll", "LL", "ss", "Ss", "SS", "nj", "Nj", "NJ", "dz", "Dz", "DZ", "lj", "Lj", "LJ", "", };
732 Объявляет — unsigned int i = 0;
733 Цикл с условием — while (*def_coll_names[i])
735   Если (def_coll_names[i] == name)
737     Возвращает std::string(1, char(i))
739   Операция — ++i
741 Записывает в i значение 0
742 Цикл с условием — while (*def_multi_coll[i])
744   Если (def_multi_coll[i] == name)
746     Возвращает def_multi_coll[i]
748   Операция — ++i
750 Возвращает std::string()
```

<a id="sym-1741932"></a>

## boost::BOOST_REGEX_DETAIL_NS::character_pointer_range::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 763 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::character_pointer_range::operator <(const character_pointer_range & r) const
```

Возвращает результат std::lexicographical_compare с аргументами p1, p2, r.p1, r.p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–766

```
765 Возвращает std::lexicographical_compare(p1, p2, r.p1, r.p2)
```

<a id="sym-1741933"></a>

## boost::BOOST_REGEX_DETAIL_NS::character_pointer_range::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 767 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::character_pointer_range::operator ==(const character_pointer_range & r) const
```

AST · строки 767–774

```
773 Возвращает ((p2 - p1) == (r.p2 - r.p1)) && BOOST_REGEX_DETAIL_NS::equal(p1, p2, r.p1)
```

<a id="sym-1741934"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_class_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 777 · function

```
int boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(const charT * p1,const charT * p2)
```

AST · строки 777–829

```
779 Объявляет — static const charT data[73] = { 'a', 'l', 'n', 'u', 'm', 'a', 'l', 'p', 'h', 'a', 'b', 'l', 'a', 'n', 'k', 'c', 'n', 't', 'r', 'l', 'd', 'i', 'g', 'i', 't', 'g', 'r', 'a', 'p', 'h', 'l', 'o', 'w', 'e', 'r', 'p', 'r', 'i', 'n', 't', 'p', 'u', 'n', 'c', 't', 's', 'p', 'a', 'c', 'e', 'u', 'n', 'i', 'c', 'o', 'd', 'e', 'u', 'p', 'p', 'e', 'r', 'v', 'w', 'o', 'r', 'd', 'x', 'd', 'i', 'g', 'i', 't', };
797 Объявляет — static const character_pointer_range<charT> ranges[21] = { {data+0, data+5,}, // alnum {data+5, data+10,}, // alpha {data+10, data+15,}, // blank {data+15, data+20,}, // cntrl {data+20, data+21,}, // d {data+20, data+25,}, // digit {data+25, data+30,}, // graph {data+29, data+30,}, // h {data+30, data+31,}, // l {data+30, data+35,}, // lower {data+35, data+40,}, // print {data+40, data+45,}, // punct {data+45, data+46,}, // s {data+45, data+50,}, // space {data+57, data+58,}, // u {data+50, data+57,}, // unicode {data+57, data+62,}, // upper {data+62, data+63,}, // v {data+63, data+64,}, // w {data+63, data+67,}, // word {data+67, data+73,}, // xdigit };
821 Объявляет — const character_pointer_range<charT>* ranges_begin = ranges;
822 Объявляет — const character_pointer_range<charT>* ranges_end = ranges + (sizeof(ranges)/sizeof(ranges[0]));
824 Объявляет — character_pointer_range<charT> t = { p1, p2, };
825 Объявляет — const character_pointer_range<charT>* p = std::lower_bound(ranges_begin, ranges_end, t);
826 Если ((p != ranges_end) && (t == *p))
827   Возвращает static_cast<int>(p - ranges)
828 Возвращает -1
```

<a id="sym-1741935"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 835 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::global_length(const charT * p)
```

AST · строки 835–844

```
837 Объявляет — std::ptrdiff_t n = 0;
838 Цикл с условием — while(*p)
840   Операция — ++p
841   Операция — ++n
843 Возвращает n
```

<a id="sym-1741936"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 846 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::global_length(const char * p)
```

AST · строки 846–849

```
848 Возвращает (std::strlen)(p)
```

<a id="sym-1741937"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 852 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::global_length(const wchar_t * p)
```

AST · строки 852–855

```
854 Возвращает (std::ptrdiff_t)(std::wcslen)(p)
```

<a id="sym-1741938"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 858 · function

```
charT BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::global_lower(charT c)
```

AST · строки 858–861

```
860 Возвращает c
```

<a id="sym-1741939"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 863 · function

```
charT BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::global_upper(charT c)
```

AST · строки 863–866

```
865 Возвращает c
```

<a id="sym-1741940"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 868 · function

```
char BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::do_global_lower(char c)
```

AST · строки 868–871

```
870 Возвращает static_cast<char>((std::tolower)((unsigned char)c))
```

<a id="sym-1741941"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 873 · function

```
char BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::do_global_upper(char c)
```

AST · строки 873–876

```
875 Возвращает static_cast<char>((std::toupper)((unsigned char)c))
```

<a id="sym-1741942"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 878 · function

```
wchar_t BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::do_global_lower(wchar_t c)
```

AST · строки 878–881

```
880 Возвращает (std::towlower)(c)
```

<a id="sym-1741943"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 883 · function

```
wchar_t BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::do_global_upper(wchar_t c)
```

AST · строки 883–886

```
885 Возвращает (std::towupper)(c)
```

<a id="sym-1741944"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 898 · function

```
char BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::global_lower(char c)
```

Возвращает результат do_global_lower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 898–898

```
898 Возвращает do_global_lower(c)
```

<a id="sym-1741945"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 899 · function

```
char BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::global_upper(char c)
```

Возвращает результат do_global_upper с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 899–899

```
899 Возвращает do_global_upper(c)
```

<a id="sym-1741946"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 901 · function

```
wchar_t BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::global_lower(wchar_t c)
```

Возвращает результат do_global_lower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 901–901

```
901 Возвращает do_global_lower(c)
```

<a id="sym-1741947"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 902 · function

```
wchar_t BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::global_upper(wchar_t c)
```

Возвращает результат do_global_upper с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 902–902

```
902 Возвращает do_global_upper(c)
```

<a id="sym-1741948"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 906 · function

```
int boost::BOOST_REGEX_DETAIL_NS::global_value(charT c)
```

AST · строки 906–922

```
908 Объявляет — static const charT zero = '0';
909 Объявляет — static const charT nine = '9';
910 Объявляет — static const charT a = 'a';
911 Объявляет — static const charT f = 'f';
912 Объявляет — static const charT A = 'A';
913 Объявляет — static const charT F = 'F';
915 Если (c > f)
915   Возвращает -1
916 Если (c >= a)
916   Возвращает 10 + (c - a)
917 Если (c > F)
917   Возвращает -1
918 Если (c >= A)
918   Возвращает 10 + (c - A)
919 Если (c > nine)
919   Возвращает -1
920 Если (c >= zero)
920   Возвращает c - zero
921 Возвращает -1
```

<a id="sym-1741949"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 924 · function

```
boost::intmax_t boost::BOOST_REGEX_DETAIL_NS::global_toi(const charT * & p1,const charT * p2,int radix,const traits & t)
```

AST · строки 924–944

```
926 Операция — (void)t
927 Объявляет — boost::intmax_t limit = (std::numeric_limits<boost::intmax_t>::max)() / radix;
928 Объявляет — boost::intmax_t next_value = t.value(*p1, radix);
929 Если ((p1 == p2) || (next_value < 0) || (next_value >= radix))
930   Возвращает -1
931 Объявляет — boost::intmax_t result = 0;
932 Цикл с условием — while(p1 != p2)
934   Записывает в next_value значение t.value(*p1, radix)
935   Если ((next_value < 0) || (next_value >= radix))
936     Выходит из ближайшего цикла или switch — break;
937   Обновляет result операцией *= с radix
938   Обновляет result операцией += с next_value
939   Операция — ++p1
940   Если (result > limit)
941     Возвращает -1
943 Возвращает result
```

<a id="sym-1741950"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_escape_R_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 947 · function

```
boost::enable_if_c<(sizeof (charT)>1),const charT * >::type boost::BOOST_REGEX_DETAIL_NS::get_escape_R_string()
```

AST · строки 947–966

```
949 Ветка препроцессора — #ifdef BOOST_MSVC
950   Операция — # pragma warning(push)
951   Операция — # pragma warning(disable:4309 4245)
953 Объявляет — static const charT e1[] = { '(', '?', '-', 'x', ':', '(', '?', '>', '\x0D', '\x0A', '?', '|', '[', '\x0A', '\x0B', '\x0C', static_cast<charT>(0x85), static_cast<charT>(0x2028), static_cast<charT>(0x2029), ']', ')', ')', '\0' };
956 Объявляет — static const charT e2[] = { '(', '?', '-', 'x', ':', '(', '?', '>', '\x0D', '\x0A', '?', '|', '[', '\x0A', '\x0B', '\x0C', static_cast<charT>(0x85), ']', ')', ')', '\0' };
959 Объявляет — charT c = static_cast<charT>(0x2029u);
960 Объявляет — bool b = (static_cast<unsigned>(c) == 0x2029u);
962 Возвращает (b ? e1 : e2)
963 Ветка препроцессора — #ifdef BOOST_MSVC
964   Операция — # pragma warning(pop)
```

<a id="sym-1741951"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_escape_R_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_traits_defaults.hpp, строка 969 · function

```
boost::disable_if_c<(sizeof (charT)>1),const charT * >::type boost::BOOST_REGEX_DETAIL_NS::get_escape_R_string()
```

AST · строки 969–981

```
971 Ветка препроцессора — #ifdef BOOST_MSVC
972   Операция — # pragma warning(push)
973   Операция — # pragma warning(disable:4309)
975 Объявляет — static const charT e2[] = { '(', '?', '-', 'x', ':', '(', '?', '>', '\x0D', '\x0A', '?', '|', '[', '\x0A', '\x0B', '\x0C', '\x85', ']', ')', ')', '\0' };
977 Возвращает e2
978 Ветка препроцессора — #ifdef BOOST_MSVC
979   Операция — # pragma warning(pop)
```

<a id="sym-1741952"></a>

## boost::BOOST_REGEX_DETAIL_NS::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_workaround.hpp, строка 60 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::distance(const T & x,const T & y)
```

AST · строки 60–61

```
61 Возвращает y - x
```

<a id="sym-1741953"></a>

## boost::BOOST_REGEX_DETAIL_NS::pointer_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_workaround.hpp, строка 107 · function

```
void boost::BOOST_REGEX_DETAIL_NS::pointer_destroy(T * p)
```

AST · строки 107–108

```
108 Вызывает p->~T()
108 Операция — (void)p
```

<a id="sym-1741954"></a>

## boost::BOOST_REGEX_DETAIL_NS::pointer_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_workaround.hpp, строка 115 · function

```
void boost::BOOST_REGEX_DETAIL_NS::pointer_construct(T * p,const T & t)
```

AST · строки 115–116

```
116 Операция — new (p) T(t)
```

<a id="sym-1741955"></a>

## boost::BOOST_REGEX_DETAIL_NS::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_workaround.hpp, строка 137 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::copy(InputIterator first,InputIterator last,OutputIterator dest)
```

Возвращает результат stdext::unchecked_copy с аргументами first, last, dest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–144

```
143 Возвращает stdext::unchecked_copy(first, last, dest)
```

<a id="sym-1741956"></a>

## boost::BOOST_REGEX_DETAIL_NS::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_workaround.hpp, строка 146 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::equal(InputIterator1 first,InputIterator1 last,InputIterator2 with)
```

Возвращает результат stdext::unchecked_equal с аргументами first, last, with. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–153

```
152 Возвращает stdext::unchecked_equal(first, last, with)
```

<a id="sym-1741957"></a>

## boost::BOOST_REGEX_DETAIL_NS::strcpy_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_workaround.hpp, строка 195 · function

```
std::size_t boost::BOOST_REGEX_DETAIL_NS::strcpy_s(char * strDestination,std::size_t sizeInBytes,const char * strSource)
```

AST · строки 195–206

```
201 Объявляет — std::size_t lenSourceWithNull = std::strlen(strSource) + 1;
202 Если (lenSourceWithNull > sizeInBytes)
203   Возвращает 1
204 Вызывает std::memcpy(strDestination, strSource, lenSourceWithNull)
205 Возвращает 0
```

<a id="sym-1741958"></a>

## boost::BOOST_REGEX_DETAIL_NS::strcat_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_workaround.hpp, строка 207 · function

```
std::size_t boost::BOOST_REGEX_DETAIL_NS::strcat_s(char * strDestination,std::size_t sizeInBytes,const char * strSource)
```

AST · строки 207–219

```
213 Объявляет — std::size_t lenSourceWithNull = std::strlen(strSource) + 1;
214 Объявляет — std::size_t lenDestination = std::strlen(strDestination);
215 Если (lenSourceWithNull + lenDestination > sizeInBytes)
216   Возвращает 1
217 Вызывает std::memcpy(strDestination + lenDestination, strSource, lenSourceWithNull)
218 Возвращает 0
```

<a id="sym-1741959"></a>

## boost::BOOST_REGEX_DETAIL_NS::overflow_error_if_not_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/regex_workaround.hpp, строка 223 · function

```
void boost::BOOST_REGEX_DETAIL_NS::overflow_error_if_not_zero(std::size_t i)
```

AST · строки 223–230

```
225 Если (i)
227   Объявляет — std::overflow_error e("String buffer too small");
228   Вызывает boost::throw_exception(e)
```

<a id="sym-1741960"></a>

## boost::BOOST_REGEX_DETAIL_NS::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/states.hpp, строка 133 · prototype

```
std::ostream & boost::BOOST_REGEX_DETAIL_NS::operator <<(std::ostream &,syntax_element_type)
```

Комментарий исходника

```
dwa 09/26/00 - This is needed to suppress warnings about an ambiguous conversion
```

<a id="sym-1741961"></a>

## boost::BOOST_REGEX_DETAIL_NS::re_is_set_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/states.hpp, строка 299 · prototype

```
iterator BOOST_REGEX_CALL boost::BOOST_REGEX_DETAIL_NS::re_is_set_member(iterator next,iterator last,const re_set_long<char_classT> * set_,const regex_data<charT,traits_type> & e,bool icase)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741451)

<a id="sym-1741962"></a>

## boost::sub_match::sub_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 50 · function

```
boost::sub_match::sub_match()
```

AST · строки 50–50

```
50 Инициализирует — : std::pair<BidiIterator, BidiIterator>(), matched(false)
50 Пустое тело функции.
```

<a id="sym-1741963"></a>

## boost::sub_match::sub_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 51 · function

```
boost::sub_match::sub_match(BidiIterator i)
```

AST · строки 51–51

```
51 Инициализирует — : std::pair<BidiIterator, BidiIterator>(i, i), matched(false)
51 Пустое тело функции.
```

<a id="sym-1741964"></a>

## boost::sub_match::operator std::basic_string<value_type,T,A>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 56 · function

```
boost::sub_match::operator std::basic_string<value_type,T,A>() const
```

Границы Ctags · строки 56–59

```
58 Возвращает matched ? std::basic_string<value_type, T, A>(this->first, this->second) : std::basic_string<value_type, T, A>()
```

<a id="sym-1741965"></a>

## boost::sub_match::operator std::basic_string<value_type>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 61 · function

```
boost::sub_match::operator std::basic_string<value_type>() const
```

Возвращает результат str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–64

```
63 Возвращает str()
```

<a id="sym-1741966"></a>

## boost::sub_match::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 66 · function

```
difference_type BOOST_REGEX_CALL boost::sub_match::length() const
```

AST · строки 66–70

```
68 Объявляет — difference_type n = matched ? ::boost::BOOST_REGEX_DETAIL_NS::distance((BidiIterator)this->first, (BidiIterator)this->second) : 0;
69 Возвращает n
```

<a id="sym-1741967"></a>

## boost::sub_match::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 71 · function

```
std::basic_string<value_type> boost::sub_match::str() const
```

AST · строки 71–86

```
73 Объявляет — std::basic_string<value_type> result;
74 Если (matched)
76   Объявляет — std::size_t len = ::boost::BOOST_REGEX_DETAIL_NS::distance((BidiIterator)this->first, (BidiIterator)this->second);
77   Вызывает result.reserve(len)
78   Объявляет — BidiIterator i = this->first;
79   Цикл с условием — while(i != this->second)
81     Вызывает result.append(1, *i)
82     Операция — ++i
85 Возвращает result
```

<a id="sym-1741968"></a>

## boost::sub_match::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 87 · function

```
int boost::sub_match::compare(const sub_match & s) const
```

AST · строки 87–92

```
89 Если (matched != s.matched)
90   Возвращает static_cast<int>(matched) - static_cast<int>(s.matched)
91 Возвращает str().compare(s.str())
```

<a id="sym-1741969"></a>

## boost::sub_match::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 93 · function

```
int boost::sub_match::compare(const std::basic_string<value_type> & s) const
```

AST · строки 93–96

```
95 Возвращает str().compare(s)
```

<a id="sym-1741970"></a>

## boost::sub_match::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 97 · function

```
int boost::sub_match::compare(const value_type * p) const
```

AST · строки 97–100

```
99 Возвращает str().compare(p)
```

<a id="sym-1741971"></a>

## boost::sub_match::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 102 · function

```
bool boost::sub_match::operator ==(const sub_match & that) const
```

AST · строки 102–103

```
103 Возвращает compare(that) == 0
```

<a id="sym-1741972"></a>

## boost::sub_match::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 104 · function

```
bool BOOST_REGEX_CALL boost::sub_match::operator !=(const sub_match & that) const
```

AST · строки 104–105

```
105 Возвращает compare(that) != 0
```

<a id="sym-1741973"></a>

## boost::sub_match::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 106 · function

```
bool boost::sub_match::operator <(const sub_match & that) const
```

AST · строки 106–107

```
107 Возвращает compare(that) < 0
```

<a id="sym-1741974"></a>

## boost::sub_match::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 108 · function

```
bool boost::sub_match::operator >(const sub_match & that) const
```

AST · строки 108–109

```
109 Возвращает compare(that) > 0
```

<a id="sym-1741975"></a>

## boost::sub_match::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 110 · function

```
bool boost::sub_match::operator <=(const sub_match & that) const
```

AST · строки 110–111

```
111 Возвращает compare(that) <= 0
```

<a id="sym-1741976"></a>

## boost::sub_match::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 112 · function

```
bool boost::sub_match::operator >=(const sub_match & that) const
```

AST · строки 112–113

```
113 Возвращает compare(that) >= 0
```

<a id="sym-1741977"></a>

## boost::sub_match::captures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 118 · function

```
const capture_sequence_type & boost::sub_match::captures() const
```

Границы Ctags · строки 118–123

```
120 Если (!m_captures)
121   Вызывает m_captures.reset(new capture_sequence_type())
122 Возвращает *m_captures
```

<a id="sym-1741978"></a>

## boost::sub_match::get_captures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 127 · function

```
capture_sequence_type & boost::sub_match::get_captures() const
```

Границы Ctags · строки 127–132

```
129 Если (!m_captures)
130   Вызывает m_captures.reset(new capture_sequence_type())
131 Возвращает *m_captures
```

<a id="sym-1741979"></a>

## boost::sub_match::sub_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 139 · function

```
boost::sub_match::sub_match(const sub_match & that,bool deep_copy=true)
```

Границы Ctags · строки 139–153

```
148 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
149   Если (that.m_captures)
150     Если (deep_copy)
151       Вызывает m_captures.reset(new capture_sequence_type(*(that.m_captures)))
```

<a id="sym-1741980"></a>

## boost::sub_match::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 154 · function

```
sub_match & boost::sub_match::operator =(const sub_match & that)
```

Границы Ctags · строки 154–164

```
156 Записывает в this->first значение that.first
157 Записывает в this->second значение that.second
158 Записывает в matched значение that.matched
159 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
160   Если (that.m_captures)
161     Записывает в get_captures() значение *(that.m_captures)
163 Возвращает *this
```

<a id="sym-1741981"></a>

## boost::sub_match::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 168 · function

```
BidiIterator boost::sub_match::begin() const
```

AST · строки 168–168

```
168 Возвращает this->first
```

<a id="sym-1741982"></a>

## boost::sub_match::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 169 · function

```
BidiIterator boost::sub_match::end() const
```

AST · строки 169–169

```
169 Возвращает this->second
```

<a id="sym-1741983"></a>

## boost::sub_match::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 176 · prototype

```
boost::sub_match::operator int() const
```

[Разбор связанной реализации](symbols-1743.md#sym-1742036)

Комментарий исходника

```

the following are deprecated, do not use!!
```

<a id="sym-1741984"></a>

## boost::sub_match::operator unsigned int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 177 · prototype

```
boost::sub_match::operator unsigned int() const
```

[Разбор связанной реализации](symbols-1743.md#sym-1742037)

<a id="sym-1741985"></a>

## boost::sub_match::operator short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 178 · function

```
boost::sub_match::operator short() const
```

Границы Ctags · строки 178–181

```
180 Возвращает (short)(int)(*this)
```

<a id="sym-1741986"></a>

## boost::sub_match::operator unsigned short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 182 · function

```
boost::sub_match::operator unsigned short() const
```

Границы Ctags · строки 182–185

```
184 Возвращает (unsigned short)(unsigned int)(*this)
```

<a id="sym-1741987"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 198 · function

```
bool boost::operator ==(const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 198–200

```
200 Возвращает s.compare(m.str()) == 0
```

<a id="sym-1741988"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 202 · function

```
bool boost::operator !=(const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 202–204

```
204 Возвращает s.compare(m.str()) != 0
```

<a id="sym-1741989"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 206 · function

```
bool boost::operator <(const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 206–208

```
208 Возвращает s.compare(m.str()) < 0
```

<a id="sym-1741990"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 210 · function

```
bool boost::operator <=(const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 210–212

```
212 Возвращает s.compare(m.str()) <= 0
```

<a id="sym-1741991"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 214 · function

```
bool boost::operator >=(const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 214–216

```
216 Возвращает s.compare(m.str()) >= 0
```

<a id="sym-1741992"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 218 · function

```
bool boost::operator >(const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 218–220

```
220 Возвращает s.compare(m.str()) > 0
```

<a id="sym-1741993"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 223 · function

```
bool boost::operator ==(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 223–225

```
225 Возвращает m.str().compare(s) == 0
```

<a id="sym-1741994"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 227 · function

```
bool boost::operator !=(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 227–229

```
229 Возвращает m.str().compare(s) != 0
```

<a id="sym-1741995"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 231 · function

```
bool boost::operator <(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 231–233

```
233 Возвращает m.str().compare(s) < 0
```

<a id="sym-1741996"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 235 · function

```
bool boost::operator >(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 235–237

```
237 Возвращает m.str().compare(s) > 0
```

<a id="sym-1741997"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 239 · function

```
bool boost::operator <=(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 239–241

```
241 Возвращает m.str().compare(s) <= 0
```

<a id="sym-1741998"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 243 · function

```
bool boost::operator >=(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 243–245

```
245 Возвращает m.str().compare(s) >= 0
```

<a id="sym-1741999"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 248 · function

```
bool boost::operator ==(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 248–250

```
250 Возвращает m.str().compare(s) == 0
```

<a id="sym-1742000"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v4/sub_match.hpp, строка 252 · function

```
bool boost::operator !=(const sub_match<RandomAccessIterator> & m,typename BOOST_REGEX_DETAIL_NS::regex_iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 252–254

```
254 Возвращает m.str().compare(s) != 0
```

