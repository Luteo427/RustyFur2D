# Записи 1769001–1770000

[По модулям](README.md) · [Предыдущий том](symbols-1769.md) · [Следующий том](symbols-1771.md)

<a id="sym-1769001"></a>

## boost::wave::util::impl::handle_parens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 231 · function

```
bool boost::wave::util::impl::handle_parens(boost::wave::token_id prev)
```

AST · строки 231–250

```
233 Выбор ветви — switch (prev)
234   Ветка T_LEFTPAREN
235   Ветка T_RIGHTPAREN
236   Ветка T_LEFTBRACKET
237   Ветка T_RIGHTBRACKET
238   Ветка T_LEFTBRACE
239   Ветка T_RIGHTBRACE
240   Ветка T_SEMICOLON
241   Ветка T_COMMA
242   Ветка T_COLON
244     Возвращает false
246   Ветка default
247     Выходит из ближайшего цикла или switch — break;
249 Возвращает true
```

<a id="sym-1769002"></a>

## boost::wave::util::insert_whitespace_detection::insert_whitespace_detection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 257 · function

```
boost::wave::util::insert_whitespace_detection::insert_whitespace_detection(bool insert_whitespace_=true)
```

AST · строки 257–260

```
258 Инициализирует — : insert_whitespace(insert_whitespace_), prev(boost::wave::T_EOF), beforeprev(boost::wave::T_EOF)
260 Пустое тело функции.
```

<a id="sym-1769003"></a>

## boost::wave::util::insert_whitespace_detection::must_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 263 · function

```
bool boost::wave::util::insert_whitespace_detection::must_insert(boost::wave::token_id current,StringT const & value)
```

AST · строки 263–523

```
265 Если (!insert_whitespace)
266   Возвращает false
268 Объявляет — using namespace boost::wave;
269 Выбор ветви — switch (current)
270   Ветка T_NONREPLACABLE_IDENTIFIER
271   Ветка T_IDENTIFIER
272     Возвращает impl::handle_identifier(prev, beforeprev, value)
273   Ветка T_PP_NUMBER
274   Ветка T_INTLIT
275     Возвращает impl::handle_intlit(prev, beforeprev)
276   Ветка T_FLOATLIT
277     Возвращает impl::handle_floatlit(prev, beforeprev)
278   Ветка T_STRINGLIT
279     Если (TOKEN_FROM_ID('L', IdentifierTokenType) == prev)
280       Возвращает true
281     Выходит из ближайшего цикла или switch — break;
282   Ветка T_LEFTBRACE_ALT
283     Возвращает impl::handle_alt_leftbrace(prev, beforeprev)
284   Ветка T_LEFTBRACKET_ALT
285     Возвращает impl::handle_alt_leftbracket(prev, beforeprev)
286   Ветка T_FIXEDPOINTLIT
287     Возвращает impl::handle_fixedpointlit(prev, beforeprev)
288   Ветка T_DOT
289     Возвращает impl::handle_dot(prev, beforeprev)
290   Ветка T_QUESTION_MARK
291     Возвращает impl::handle_questionmark(prev, beforeprev)
292   Ветка T_NEWLINE
293     Возвращает impl::handle_newline(prev, beforeprev)
295   Ветка T_LEFTPAREN
296   Ветка T_RIGHTPAREN
297   Ветка T_LEFTBRACKET
298   Ветка T_RIGHTBRACKET
299   Ветка T_SEMICOLON
300   Ветка T_COMMA
301   Ветка T_COLON
302     Выбор ветви — switch (prev)
303       Ветка T_LEFTPAREN
304       Ветка T_RIGHTPAREN
305       Ветка T_LEFTBRACKET
306       Ветка T_RIGHTBRACKET
307       Ветка T_LEFTBRACE
308       Ветка T_RIGHTBRACE
309         Возвращает false
311       Ветка default
312         Если (IS_CATEGORY(prev, OperatorTokenType))
313           Возвращает false
314         Выходит из ближайшего цикла или switch — break;
316     Выходит из ближайшего цикла или switch — break;
318   Ветка T_LEFTBRACE
319   Ветка T_RIGHTBRACE
320     Выбор ветви — switch (prev)
321       Ветка T_LEFTPAREN
322       Ветка T_RIGHTPAREN
323       Ветка T_LEFTBRACKET
324       Ветка T_RIGHTBRACKET
325       Ветка T_LEFTBRACE
326       Ветка T_RIGHTBRACE
327       Ветка T_SEMICOLON
328       Ветка T_COMMA
329       Ветка T_COLON
330         Возвращает false
332       Ветка T_QUESTION_MARK
333         Если (T_QUESTION_MARK == beforeprev)
334           Возвращает true
335         Если (IS_CATEGORY(prev, OperatorTokenType))
336           Возвращает false
337         Выходит из ближайшего цикла или switch — break;
339       Ветка default
340         Выходит из ближайшего цикла или switch — break;
342     Выходит из ближайшего цикла или switch — break;
344   Ветка T_MINUS
345   Ветка T_MINUSMINUS
346   Ветка T_MINUSASSIGN
347     Если (T_MINUS == prev || T_MINUSMINUS == prev)
348       Возвращает true
349     Если (!impl::handle_parens(prev))
350       Возвращает false
351     Если (T_QUESTION_MARK == prev && T_QUESTION_MARK == beforeprev)
352       Возвращает true
353     Выходит из ближайшего цикла или switch — break;
355   Ветка T_PLUS
356   Ветка T_PLUSPLUS
357   Ветка T_PLUSASSIGN
358     Если (T_PLUS == prev || T_PLUSPLUS == prev)
359       Возвращает true
360     Если (!impl::handle_parens(prev))
361       Возвращает false
362     Если (T_QUESTION_MARK == prev && T_QUESTION_MARK == beforeprev)
363       Возвращает true
364     Выходит из ближайшего цикла или switch — break;
366   Ветка T_DIVIDE
367   Ветка T_DIVIDEASSIGN
368     Если (T_DIVIDE == prev)
369       Возвращает true
370     Если (!impl::handle_parens(prev))
371       Возвращает false
372     Если (T_QUESTION_MARK == prev && T_QUESTION_MARK == beforeprev)
373       Возвращает true
374     Выходит из ближайшего цикла или switch — break;
376   Ветка T_EQUAL
377   Ветка T_ASSIGN
378     Выбор ветви — switch (prev)
379       Ветка T_PLUSASSIGN
380       Ветка T_MINUSASSIGN
381       Ветка T_DIVIDEASSIGN
382       Ветка T_STARASSIGN
383       Ветка T_SHIFTRIGHTASSIGN
384       Ветка T_SHIFTLEFTASSIGN
385       Ветка T_EQUAL
386       Ветка T_NOTEQUAL
387       Ветка T_LESSEQUAL
388       Ветка T_GREATEREQUAL
389       Ветка T_LESS
390       Ветка T_GREATER
391       Ветка T_PLUS
392       Ветка T_MINUS
393       Ветка T_STAR
394       Ветка T_DIVIDE
395       Ветка T_ORASSIGN
396       Ветка T_ANDASSIGN
397       Ветка T_XORASSIGN
398       Ветка T_OR
399       Ветка T_AND
400       Ветка T_XOR
401       Ветка T_OROR
402       Ветка T_ANDAND
403         Возвращает true
405       Ветка T_QUESTION_MARK
406         Если (T_QUESTION_MARK == beforeprev)
407           Возвращает true
408         Выходит из ближайшего цикла или switch — break;
410       Ветка default
411         Если (!impl::handle_parens(prev))
412           Возвращает false
413         Выходит из ближайшего цикла или switch — break;
415     Выходит из ближайшего цикла или switch — break;
417   Ветка T_GREATER
418     Если (T_MINUS == prev || T_GREATER == prev)
419       Возвращает true
420     Если (!impl::handle_parens(prev))
421       Возвращает false
422     Если (T_QUESTION_MARK == prev && T_QUESTION_MARK == beforeprev)
423       Возвращает true
424     Выходит из ближайшего цикла или switch — break;
426   Ветка T_LESS
427     Если (T_LESS == prev)
428       Возвращает true
430   Ветка T_CHARLIT
431   Ветка T_NOT
432   Ветка T_NOTEQUAL
433     Если (!impl::handle_parens(prev))
434       Возвращает false
435     Если (T_QUESTION_MARK == prev && T_QUESTION_MARK == beforeprev)
436       Возвращает true
437     Выходит из ближайшего цикла или switch — break;
439   Ветка T_AND
440   Ветка T_ANDAND
441     Если (!impl::handle_parens(prev))
442       Возвращает false
443     Если (T_AND == prev || T_ANDAND == prev)
444       Возвращает true
445     Выходит из ближайшего цикла или switch — break;
447   Ветка T_OR
448     Если (!impl::handle_parens(prev))
449       Возвращает false
450     Если (T_OR == prev)
451       Возвращает true
452     Выходит из ближайшего цикла или switch — break;
454   Ветка T_XOR
455     Если (!impl::handle_parens(prev))
456       Возвращает false
457     Если (T_XOR == prev)
458       Возвращает true
459     Выходит из ближайшего цикла или switch — break;
461   Ветка T_COMPL_ALT
462   Ветка T_OR_ALT
463   Ветка T_AND_ALT
464   Ветка T_NOT_ALT
465   Ветка T_XOR_ALT
466   Ветка T_ANDASSIGN_ALT
467   Ветка T_ORASSIGN_ALT
468   Ветка T_XORASSIGN_ALT
469   Ветка T_NOTEQUAL_ALT
470     Выбор ветви — switch (prev)
471       Ветка T_LEFTPAREN
472       Ветка T_RIGHTPAREN
473       Ветка T_LEFTBRACKET
474       Ветка T_RIGHTBRACKET
475       Ветка T_LEFTBRACE
476       Ветка T_RIGHTBRACE
477       Ветка T_SEMICOLON
478       Ветка T_COMMA
479       Ветка T_COLON
481         Возвращает false
483       Ветка T_IDENTIFIER
484         Если (T_NONREPLACABLE_IDENTIFIER == prev || IS_CATEGORY(prev, KeywordTokenType))
487           Возвращает true
489         Выходит из ближайшего цикла или switch — break;
491       Ветка default
492         Выходит из ближайшего цикла или switch — break;
494     Выходит из ближайшего цикла или switch — break;
496   Ветка T_STAR
497     Если (T_STAR == prev)
498       Возвращает false
499     Если (T_GREATER== prev && (T_MINUS == beforeprev || T_MINUSMINUS == beforeprev) )
503       Возвращает true
505     Выходит из ближайшего цикла или switch — break;
507   Ветка T_POUND
508     Если (T_POUND == prev)
509       Возвращает true
510     Выходит из ближайшего цикла или switch — break;
512   Ветка default
513     Выходит из ближайшего цикла или switch — break;
522 Возвращает false
```

<a id="sym-1769004"></a>

## boost::wave::util::insert_whitespace_detection::shift_tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 524 · function

```
void boost::wave::util::insert_whitespace_detection::shift_tokens(boost::wave::token_id next_id)
```

AST · строки 524–530

```
526 Если (insert_whitespace)
527   Записывает в beforeprev значение prev
528   Записывает в prev значение next_id
```

<a id="sym-1769005"></a>

## boost::wave::util::interpret_pragma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/interpret_pragma.hpp, строка 56 · function

```
bool boost::wave::util::interpret_pragma(ContextT & ctx,typename ContextT::token_type const & act_token,IteratorT it,IteratorT const & end,ContainerT & pending)
```

AST с фрагментами · строки 56–198

```
59 Операция — typedef typename ContextT::token_type token_type;
60 Операция — typedef typename token_type::string_type string_type;
62 Объявляет — using namespace cpplexer;
63 Если (T_IDENTIFIER == token_id(*it))
65   Если ((*it).get_value() == BOOST_WAVE_PRAGMA_KEYWORD)
79     Объявляет — using namespace boost::spirit::classic;
80     Объявляет — token_type option;
81     Объявляет — ContainerT values;
83     Если (!parse (++it, end, ( ch_p(T_IDENTIFIER) [ spirit_assign_actor(option) ] | pattern_p(KeywordTokenType, TokenTypeMask|PPTokenFlag) [ spirit_assign_actor(option) ] | pattern_p(OperatorTokenType|AltExtTokenType, ExtTokenTypeMask|PPTokenFlag) // and, bit_and etc. [ spirit_assign_actor(option) ] | pattern_p(BoolLiteralTokenType, TokenTypeMask|PPTokenFlag) [ spirit_assign_actor(option) ] ) >> !comment_nest_p( ch_p(T_LEFTPAREN), ch_p(T_RIGHTPAREN) )[spirit_assign_actor(values)], pattern_p(WhiteSpaceTokenType, TokenTypeMask|PPTokenFlag)).hit)
110       Объявляет — typename ContextT::string_type msg( impl::as_string<string_type>(it, end));
112       Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_pragma_option, msg.c_str(), act_token.get_position())
115       Возвращает false
119     Если (values.size() >= 2)
120       Вызывает BOOST_ASSERT(T_LEFTPAREN == values.front() && T_RIGHTPAREN == values.back())
121       Вызывает values.erase(values.begin())
122       Объявляет — typename ContainerT::reverse_iterator rit = values.rbegin();
123       Вызывает values.erase((++rit).base())
127     Если (!ctx.get_hooks().interpret_pragma( ctx.derived(), pending, option, values, act_token))
131       Объявляет — string_type option_str((*it).get_value());
133       Обновляет option_str операцией += с option.get_value()
134       Если (values.size() > 0)
135         Обновляет option_str операцией += с "("
136         Обновляет option_str операцией += с impl::as_string(values)
137         Обновляет option_str операцией += с ")"
139       Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_pragma_option, option_str.c_str(), act_token.get_position())
142       Возвращает false
144     Возвращает true
146   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
147     Объявляет — else if ((*it).get_value() == "once")
149     Возвращает ctx.add_pragma_once_header(act_token, ctx.get_current_filename())
152   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_MESSAGE != 0
153     Объявляет — else if ((*it).get_value() == "message")
155     Объявляет — using namespace boost::spirit::classic;
156     Объявляет — ContainerT values;
158     Если (!parse (++it, end, ( ( ch_p(T_LEFTPAREN) >> lexeme_d[ *(anychar_p[spirit_append_actor(values)] - ch_p(T_RIGHTPAREN)) ] >> ch_p(T_RIGHTPAREN) ) | lexeme_d[ *(anychar_p[spirit_append_actor(values)] - ch_p(T_NEWLINE)) ] ), pattern_p(WhiteSpaceTokenType, TokenTypeMask|PPTokenFlag) ).hit )
173       Объявляет — typename ContextT::string_type msg( impl::as_string<string_type>(it, end));
175       Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_pragma_message, msg.c_str(), act_token.get_position())
178       Возвращает false
182     Если (values.size() > 0)
183       Вызывает BOOST_ASSERT(T_RIGHTPAREN == values.back() || T_NEWLINE == values.back())
184       Объявляет — typename ContainerT::reverse_iterator rit = values.rbegin();
185       Вызывает values.erase((++rit).base())
189     Объявляет — typename ContextT::string_type msg(impl::as_string(values));
190     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, pragma_message_directive, msg.c_str(), act_token.get_position())
193     Возвращает false
197 Возвращает false
```

<a id="sym-1769006"></a>

## boost::wave::util::iteration_context_stack::iteration_context_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/iteration_context.hpp, строка 40 · function

```
boost::wave::util::iteration_context_stack::iteration_context_stack()
```

AST · строки 40–42

```
41 Инициализирует — : max_include_nesting_depth(BOOST_WAVE_MAX_INCLUDE_LEVEL_DEPTH)
42 Пустое тело функции.
```

<a id="sym-1769007"></a>

## boost::wave::util::iteration_context_stack::set_max_include_nesting_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/iteration_context.hpp, строка 44 · function

```
void boost::wave::util::iteration_context_stack::set_max_include_nesting_depth(size_type new_depth)
```

Выполняет присваивание max_include_nesting_depth из new_depth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–45

```
45 Записывает в max_include_nesting_depth значение new_depth
```

<a id="sym-1769008"></a>

## boost::wave::util::iteration_context_stack::get_max_include_nesting_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/iteration_context.hpp, строка 46 · function

```
size_type boost::wave::util::iteration_context_stack::get_max_include_nesting_depth() const
```

AST · строки 46–47

```
47 Возвращает max_include_nesting_depth
```

<a id="sym-1769009"></a>

## boost::wave::util::iteration_context_stack::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/iteration_context.hpp, строка 49 · function

```
base_type::size_type boost::wave::util::iteration_context_stack::size() const
```

Возвращает результат iter_ctx.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает iter_ctx.size()
```

<a id="sym-1769010"></a>

## boost::wave::util::iteration_context_stack::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/iteration_context.hpp, строка 50 · function

```
base_type::value_type & boost::wave::util::iteration_context_stack::top()
```

Возвращает результат iter_ctx.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–50

```
50 Возвращает iter_ctx.top()
```

<a id="sym-1769011"></a>

## boost::wave::util::iteration_context_stack::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/iteration_context.hpp, строка 51 · function

```
void boost::wave::util::iteration_context_stack::pop()
```

Передаёт управление iter_ctx.pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает iter_ctx.pop()
```

<a id="sym-1769012"></a>

## boost::wave::util::iteration_context_stack::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/iteration_context.hpp, строка 54 · function

```
void boost::wave::util::iteration_context_stack::push(Context & ctx,PositionT const & pos,typename base_type::value_type const & val)
```

AST · строки 54–63

```
57 Если (iter_ctx.size() == max_include_nesting_depth)
58   Объявляет — std::string buffer = std::to_string(max_include_nesting_depth);
59   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, include_nesting_too_deep, buffer.c_str(), pos)
62 Вызывает iter_ctx.push(val)
```

<a id="sym-1769013"></a>

## boost::wave::util::macro_definition::macro_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_definition.hpp, строка 57 · function

```
boost::wave::util::macro_definition::macro_definition(TokenT const & token_,bool has_parameters,bool is_predefined_,long uid_)
```

AST · строки 57–67

```
59 Инициализирует — : macroname(token_), uid(uid_), is_functionlike(has_parameters), replaced_parameters(false), is_available_for_replacement(true), is_predefined(is_predefined_) #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0 , has_ellipsis(false) #endif , use_count(0)
66 Пустое тело функции.
```

<a id="sym-1769014"></a>

## boost::wave::util::macro_definition::replace_parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_definition.hpp, строка 77 · function

```
void boost::wave::util::macro_definition::replace_parameters(ContextT const & ctx)
```

AST с фрагментами · строки 77–137

```
79 Объявляет — using namespace boost::wave;
81 Если (!replaced_parameters)
82   Объявляет — typename definition_container_type::iterator end = macrodefinition.end();
83   Объявляет — typename definition_container_type::iterator it = macrodefinition.begin();
85   Цикл — for (/**/; it != end; ++it)
86     Объявляет — token_id id = *it;
88     Если (T_IDENTIFIER == id || IS_CATEGORY(id, KeywordTokenType) || IS_EXTCATEGORY(id, OperatorTokenType|AltExtTokenType) || IS_CATEGORY(id, OperatorTokenType))
94       Объявляет — const_parameter_iterator_t cend = macroparameters.end();
95       Объявляет — const_parameter_iterator_t cit = macroparameters.begin();
96       Цикл — for (typename parameter_container_type::size_type i = 0; cit != cend; ++cit, ++i)
99         Если ((*it).get_value() == (*cit).get_value())
100           Вызывает (*it).set_token_id(token_id(T_PARAMETERBASE+i))
101           Выходит из ближайшего цикла или switch — break;
103         Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
104           Объявляет — else if (need_variadics(ctx.get_language()) && T_ELLIPSIS == token_id(*cit) && "__VA_ARGS__" == (*it).get_value())
109           Вызывает (*it).set_token_id(token_id(T_EXTPARAMETERBASE+i))
110           Выходит из ближайшего цикла или switch — break;
112           Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VA_OPT != 0
113             Объявляет — else if (need_va_opt(ctx.get_language()) && T_ELLIPSIS == token_id(*cit) && "__VA_OPT__" == (*it).get_value())
118             Вызывает (*it).set_token_id(token_id(T_OPTPARAMETERBASE+i))
119             Выходит из ближайшего цикла или switch — break;
127   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
129     Если (macroparameters.size() > 0 && T_ELLIPSIS == token_id(macroparameters.back()))
132       Записывает в has_ellipsis значение true
135   Записывает в replaced_parameters значение true
```

<a id="sym-1769015"></a>

## boost::wave::util::macro_definition::macro_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_definition.hpp, строка 154 · function

```
boost::wave::util::macro_definition::macro_definition()
```

Границы Ctags · строки 154–161

```
161 Пустое тело функции.
```

<a id="sym-1769016"></a>

## boost::wave::util::macro_definition::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_definition.hpp, строка 166 · function

```
void boost::wave::util::macro_definition::serialize(Archive & ar,const unsigned int version)
```

AST · строки 166–180

```
168 Объявляет — using namespace boost::serialization;
169 Операция — ar & make_nvp("name", macroname)
170 Операция — ar & make_nvp("parameters", macroparameters)
171 Операция — ar & make_nvp("definition", macrodefinition)
172 Операция — ar & make_nvp("uid", uid)
173 Операция — ar & make_nvp("is_functionlike", is_functionlike)
174 Операция — ar & make_nvp("has_replaced_parameters", replaced_parameters)
175 Операция — ar & make_nvp("is_available_for_replacement", is_available_for_replacement)
176 Операция — ar & make_nvp("is_predefined", is_predefined)
177 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
178   Операция — ar & make_nvp("has_ellipsis", has_ellipsis)
```

<a id="sym-1769017"></a>

## boost::wave::util::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_definition.hpp, строка 188 · function

```
void boost::wave::util::intrusive_ptr_add_ref(macro_definition<TokenT,ContainerT> * p)
```

AST · строки 188–191

```
190 Операция — ++p->use_count
```

<a id="sym-1769018"></a>

## boost::wave::util::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_definition.hpp, строка 195 · function

```
void boost::wave::util::intrusive_ptr_release(macro_definition<TokenT,ContainerT> * p)
```

AST · строки 195–199

```
197 Если (--p->use_count == 0)
198   Операция — delete p
```

<a id="sym-1769019"></a>

## boost::wave::util::impl::escape_lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 37 · function

```
StringT boost::wave::util::impl::escape_lit(StringT const & value)
```

AST · строки 37–55

```
39 Объявляет — StringT result;
40 Объявляет — typename StringT::size_type pos = 0;
41 Объявляет — typename StringT::size_type pos1 = value.find_first_of ("\"\\?", 0);
42 Если (StringT::npos != pos1)
43   Тело цикла — do
44     Обновляет result операцией += с value.substr(pos, pos1-pos) + StringT("\\") + StringT(1, value[pos1])
47     Записывает в pos1 значение value.find_first_of ("\"\\?", pos = pos1+1)
43   Условие продолжения — (StringT::npos != pos1)
49   Обновляет result операцией += с value.substr(pos)
51 Иначе
52   Записывает в result значение value
54 Возвращает result
```

<a id="sym-1769020"></a>

## boost::wave::util::impl::unescape_lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 60 · function

```
StringT boost::wave::util::impl::unescape_lit(StringT const & value)
```

AST · строки 60–94

```
62 Объявляет — StringT result;
63 Объявляет — typename StringT::size_type pos = 0;
64 Объявляет — typename StringT::size_type pos1 = value.find_first_of ("\\", 0);
65 Если (StringT::npos != pos1)
66   Тело цикла — do
67     Выбор ветви — switch (value[pos1+1])
68       Ветка '\\'
69       Ветка '\"'
70       Ветка '?'
71         Записывает в result значение result + value.substr(pos, pos1-pos)
72         Записывает в pos1 значение value.find_first_of ("\\", (pos = pos1+1)+1)
73         Выходит из ближайшего цикла или switch — break;
75       Ветка 'n'
76         Записывает в result значение result + value.substr(pos, pos1-pos) + "\n"
77         Записывает в pos1 значение value.find_first_of ("\\", pos = pos1+1)
78         Операция — ++pos
79         Выходит из ближайшего цикла или switch — break;
81       Ветка default
82         Записывает в result значение result + value.substr(pos, pos1-pos+1)
83         Записывает в pos1 значение value.find_first_of ("\\", pos = pos1+1)
66   Условие продолжения — (pos1 != StringT::npos)
87   Записывает в result значение result + value.substr(pos)
89 Иначе
91   Записывает в result значение value
93 Возвращает result
```

<a id="sym-1769021"></a>

## boost::wave::util::impl::as_stringlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 99 · function

```
ContainerT::value_type::string_type boost::wave::util::impl::as_stringlit(ContainerT const & token_sequence,PositionT const & pos)
```

AST с фрагментами · строки 99–144

```
101 Объявляет — using namespace boost::wave;
102 Операция — typedef typename ContainerT::value_type::string_type string_type;
104 Объявляет — string_type result("\"");
105 Объявляет — bool was_whitespace = false;
106 Объявляет — typename ContainerT::const_iterator end = token_sequence.end();
107 Цикл — for (typename ContainerT::const_iterator it = token_sequence.begin(); it != end; ++it)
110   Объявляет — token_id id = token_id(*it);
112   Если (IS_CATEGORY(*it, WhiteSpaceTokenType) || T_NEWLINE == id)
113     Если (!was_whitespace)
118       Обновляет result операцией += с " "
119       Записывает в was_whitespace значение true
122   Иначе
122     Если (T_STRINGLIT == id || T_CHARLIT == id)
124       Обновляет result операцией += с impl::escape_lit((*it).get_value())
125       Записывает в was_whitespace значение false
127   Фрагмент с неоднозначным синтаксисом — else
128   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
129     Если (T_PLACEMARKER != id)
129       Операция — 
133   Обновляет result операцией += с (*it).get_value()
134   Записывает в was_whitespace значение false
137 Обновляет result операцией += с "\""
141 Вызывает boost::wave::cpplexer::impl::validate_literal(result, pos.get_line(), pos.get_column(), pos.get_file())
143 Возвращает result
```

<a id="sym-1769022"></a>

## boost::wave::util::impl::as_stringlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 150 · function

```
ContainerT::value_type::string_type boost::wave::util::impl::as_stringlit(std::vector<ContainerT> const & arguments,typename std::vector<ContainerT>::size_type i,PositionT const & pos)
```

AST · строки 150–204

```
153 Объявляет — using namespace boost::wave;
154 Операция — typedef typename ContainerT::value_type::string_type string_type;
156 Вызывает BOOST_ASSERT(i < arguments.size())
158 Объявляет — string_type result("\"");
159 Объявляет — bool was_whitespace = false;
161 Цикл — for (/**/; i < arguments.size(); ++i)
163   Объявляет — typename ContainerT::const_iterator end = arguments[i].end();
164   Цикл — for (typename ContainerT::const_iterator it = arguments[i].begin(); it != end; ++it)
167     Объявляет — token_id id = token_id(*it);
169     Если (IS_CATEGORY(*it, WhiteSpaceTokenType) || T_NEWLINE == id)
170       Если (!was_whitespace)
175         Обновляет result операцией += с " "
176         Записывает в was_whitespace значение true
179     Иначе
179       Если (T_STRINGLIT == id || T_CHARLIT == id)
181         Обновляет result операцией += с impl::escape_lit((*it).get_value())
182         Записывает в was_whitespace значение false
184       Иначе
184         Если (T_PLACEMARKER != id)
186           Обновляет result операцией += с (*it).get_value()
187           Записывает в was_whitespace значение false
192   Если (i < arguments.size()-1)
193     Обновляет result операцией += с ","
194     Записывает в was_whitespace значение false
197 Обновляет result операцией += с "\""
201 Вызывает boost::wave::cpplexer::impl::validate_literal(result, pos.get_line(), pos.get_column(), pos.get_file())
203 Возвращает result
```

<a id="sym-1769023"></a>

## boost::wave::util::impl::as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 210 · function

```
StringT boost::wave::util::impl::as_string(IteratorT it,IteratorT const & end)
```

AST · строки 210–218

```
212 Объявляет — StringT result;
213 Цикл — for (/**/; it != end; ++it)
215   Обновляет result операцией += с (*it).get_value()
217 Возвращает result
```

<a id="sym-1769024"></a>

## boost::wave::util::impl::as_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 223 · function

```
ContainerT::value_type::string_type boost::wave::util::impl::as_string(ContainerT const & token_sequence)
```

AST · строки 223–228

```
225 Операция — typedef typename ContainerT::value_type::string_type string_type;
226 Возвращает as_string<string_type>(token_sequence.begin(), token_sequence.end())
```

<a id="sym-1769025"></a>

## boost::wave::util::impl::replace_ellipsis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 237 · function

```
void boost::wave::util::impl::replace_ellipsis(std::vector<ContainerT> const & arguments,typename ContainerT::size_type index,ContainerT & expanded,PositionT const & pos)
```

AST · строки 237–254

```
241 Объявляет — using namespace cpplexer;
242 Операция — typedef typename ContainerT::value_type token_type;
244 Объявляет — token_type comma(T_COMMA, ",", pos);
245 Цикл — for (/**/; index < arguments.size(); ++index)
246   Объявляет — ContainerT const &arg = arguments[index];
248   Вызывает std::copy(arg.begin(), arg.end(), std::inserter(expanded, expanded.end()))
251   Если (index < arguments.size()-1)
252     Вызывает expanded.push_back(comma)
```

<a id="sym-1769026"></a>

## boost::wave::util::impl::find_va_opt_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 265 · function

```
bool boost::wave::util::impl::find_va_opt_args(MDefIterT & mdit,MDefIterT mdend)
```

AST · строки 265–294

```
269 Если ((std::distance(mdit, mdend) < 3) || (T_LEFTPAREN != next_token<MDefIterT>::peek(mdit, mdend)))
271   Возвращает false
274 Объявляет — MDefIterT mdstart_it = mdit;
275 Операция — ++mdit
276 Объявляет — std::size_t scope = 0;
278 Цикл — for (; (mdit != mdend) && !((scope == 1) && (T_RIGHTPAREN == token_id(*mdit))); ++mdit)
281   Если (T_RIGHTPAREN == token_id(*mdit))
282     Операция — scope--
283   Иначе
283     Если (T_LEFTPAREN == token_id(*mdit))
284       Операция — scope++
287 Если ((mdit == mdend) && ((scope != 1) || (T_RIGHTPAREN != token_id(*mdit))))
289   Записывает в mdit значение mdstart_it
290   Возвращает false
293 Возвращает true
```

<a id="sym-1769027"></a>

## boost::wave::util::impl::skip_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 303 · function

```
boost::wave::token_id boost::wave::util::impl::skip_whitespace(IteratorT & first,IteratorT const & last)
```

AST · строки 303–314

```
305 Объявляет — token_id id = util::impl::next_token<IteratorT>::peek(first, last, false);
306 Если (IS_CATEGORY(id, WhiteSpaceTokenType))
307   Тело цикла — do
308     Операция — ++first
309     Записывает в id значение util::impl::next_token<IteratorT>::peek(first, last, false)
307   Условие продолжения — (IS_CATEGORY(id, WhiteSpaceTokenType))
312 Операция — ++first
313 Возвращает id
```

<a id="sym-1769028"></a>

## boost::wave::util::impl::skip_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 318 · function

```
boost::wave::token_id boost::wave::util::impl::skip_whitespace(IteratorT & first,IteratorT const & last,ContainerT & queue)
```

AST · строки 318–331

```
320 Вызывает queue.push_back (*first)
322 Объявляет — token_id id = util::impl::next_token<IteratorT>::peek(first, last, false);
323 Если (IS_CATEGORY(id, WhiteSpaceTokenType))
324   Тело цикла — do
325     Вызывает queue.push_back(*++first)
326     Записывает в id значение util::impl::next_token<IteratorT>::peek(first, last, false)
324   Условие продолжения — (IS_CATEGORY(id, WhiteSpaceTokenType))
329 Операция — ++first
330 Возвращает id
```

<a id="sym-1769029"></a>

## boost::wave::util::impl::trim_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/macro_helpers.hpp, строка 336 · function

```
StringT boost::wave::util::impl::trim_whitespace(StringT const & s)
```

AST · строки 336–345

```
338 Операция — typedef typename StringT::size_type size_type;
340 Объявляет — size_type first = s.find_first_not_of(" \t\v\f");
341 Если (StringT::npos == first)
342   Возвращает StringT()
343 Объявляет — size_type last = s.find_last_not_of(" \t\v\f");
344 Возвращает s.substr(first, last-first+1)
```

<a id="sym-1769030"></a>

## boost::wave::util::pattern_and::pattern_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/pattern_parser.hpp, строка 38 · function

```
boost::wave::util::pattern_and::pattern_and(CharT pattern_,unsigned long pattern_mask_=0UL)
```

AST · строки 38–42

```
39 Инициализирует — : pattern(pattern_), pattern_mask((0UL != pattern_mask_) ? pattern_mask_ : (unsigned long)pattern_)
42 Пустое тело функции.
```

<a id="sym-1769031"></a>

## boost::wave::util::pattern_and::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/pattern_parser.hpp, строка 45 · function

```
bool boost::wave::util::pattern_and::test(T pattern_) const
```

AST · строки 45–46

```
46 Возвращает ((unsigned long)pattern_ & pattern_mask) == (unsigned long)pattern
```

<a id="sym-1769032"></a>

## boost::wave::util::pattern_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/pattern_parser.hpp, строка 54 · function

```
pattern_and<CharT> boost::wave::util::pattern_p(CharT pattern,unsigned long pattern_mask=0UL)
```

AST · строки 54–55

```
55 Возвращает pattern_and<CharT>(pattern, pattern_mask)
```

<a id="sym-1769033"></a>

## boost::wave::util::symbol_table::symbol_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/symbol_table.hpp, строка 61 · function

```
boost::wave::util::symbol_table::symbol_table(long uid_=0)
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1769034"></a>

## boost::wave::util::symbol_table::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/symbol_table.hpp, строка 68 · function

```
void boost::wave::util::symbol_table::serialize(Archive & ar,const unsigned int version)
```

AST · строки 68–73

```
70 Объявляет — using namespace boost::serialization;
71 Операция — ar & make_nvp("symbol_table", boost::serialization::base_object<base_type>(*this))
```

<a id="sym-1769035"></a>

## boost::wave::util::symbol_table::get_first::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/symbol_table.hpp, строка 89 · function

```
StringT1 const & boost::wave::util::symbol_table::get_first::operator () (std::pair<First,Second> const & p) const
```

Границы Ctags · строки 89–92

```
91 Возвращает p.first
```

<a id="sym-1769036"></a>

## boost::wave::util::symbol_table::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/symbol_table.hpp, строка 104 · function

```
transform_iterator<unary_functor,Iterator> boost::wave::util::symbol_table::make_iterator(Iterator it)
```

AST · строки 104–107

```
106 Возвращает boost::make_transform_iterator<unary_functor>(it)
```

<a id="sym-1769037"></a>

## boost::wave::util::time_conversion::time_conversion_grammar::time_conversion_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/time_conversion_helper.hpp, строка 55 · function

```
boost::wave::util::time_conversion::time_conversion_grammar::time_conversion_grammar()
```

AST · строки 55–61

```
55 Инициализирует — : fYearIsCorrected(false)
57 Объявляет — using namespace std;
58 Вызывает memset (&time_stamp, 0, sizeof(tm))
59 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE_NAME(*this, "time_conversion_grammar", TRACE_CPP_TIME_CONVERSION)
```

<a id="sym-1769038"></a>

## boost::wave::util::time_conversion::time_conversion_grammar::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/time_conversion_helper.hpp, строка 66 · function

```
boost::wave::util::time_conversion::time_conversion_grammar::definition::definition(time_conversion_grammar const & self)
```

AST · строки 66–89

```
68 Объявляет — using boost::spirit::classic::int_p;
69 Объявляет — using boost::spirit::classic::add;
71 Объявляет — char const *m[] = { "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec" };
76 Цикл — for (int i = 0; i < 12; ++i)
77   Вызывает add (month, m[i], i)
79 Обновляет time_rule операцией // expected format is 'Dec 29 2001 11:23:59' = с month[spirit_assign_actor(self.time_stamp.tm_mon)] >> int_p[spirit_assign_actor(self.time_stamp.tm_mday)] >> int_p[spirit_assign_actor(self.time_stamp.tm_year)] >> int_p[spirit_assign_actor(self.time_stamp.tm_hour)] >> ':' >> int_p[spirit_assign_actor(self.time_stamp.tm_min)] >> ':' >> int_p[spirit_assign_actor(self.time_stamp.tm_sec)]
88 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(time_rule, TRACE_CPP_TIME_CONVERSION)
```

<a id="sym-1769039"></a>

## boost::wave::util::time_conversion::time_conversion_grammar::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/time_conversion_helper.hpp, строка 95 · function

```
boost::spirit::classic::rule<ScannerT> const & boost::wave::util::time_conversion::time_conversion_grammar::definition::start() const
```

AST · строки 95–95

```
95 Возвращает time_rule
```

<a id="sym-1769040"></a>

## boost::wave::util::time_conversion::time_conversion_grammar::correct_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/time_conversion_helper.hpp, строка 98 · function

```
void boost::wave::util::time_conversion::time_conversion_grammar::correct_year()
```

AST · строки 98–104

```
100 Если (!fYearIsCorrected)
101   Обновляет time_stamp.tm_year операцией -= с 1900
102   Записывает в fYearIsCorrected значение true
```

<a id="sym-1769041"></a>

## boost::wave::util::time_conversion::time_conversion_helper::time_conversion_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/time_conversion_helper.hpp, строка 116 · function

```
boost::wave::util::time_conversion::time_conversion_helper::time_conversion_helper(char const * act_time)
```

AST · строки 116–128

```
116 Инициализирует — : compile_time(0)
118 Объявляет — using namespace boost::spirit::classic;
120 Объявляет — time_conversion_grammar g;
121 Объявляет — parse_info<> pi = parse (act_time, g, space_p);
123 Если (pi.hit)
124   Вызывает g.correct_year()
125   Записывает в compile_time значение mktime(&g.time_stamp)
127 Вызывает BOOST_ASSERT(0 != compile_time)
```

<a id="sym-1769042"></a>

## boost::wave::util::time_conversion::time_conversion_helper::get_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/time_conversion_helper.hpp, строка 130 · function

```
time_t boost::wave::util::time_conversion::time_conversion_helper::get_time() const
```

AST · строки 130–130

```
130 Возвращает compile_time
```

<a id="sym-1769043"></a>

## boost::wave::impl::make_ref_transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/transform_iterator.hpp, строка 52 · function

```
ref_transform_iterator_generator<AdaptableUnaryFunctionT,IteratorT>::type boost::wave::impl::make_ref_transform_iterator(IteratorT base,AdaptableUnaryFunctionT const & f)
```

AST · строки 52–59

```
55 Операция — typedef typename ref_transform_iterator_generator< AdaptableUnaryFunctionT, IteratorT>::type iterator_type;
58 Возвращает iterator_type(base, f.transform)
```

<a id="sym-1769044"></a>

## boost::wave::impl::get_token_value::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/transform_iterator.hpp, строка 71 · function

```
result_type boost::wave::impl::get_token_value::transform(argument_type node)
```

AST · строки 71–76

```
73 Вызывает BOOST_ASSERT(1 == std::distance(node.value.begin(), node.value.end()))
75 Возвращает *node.value.begin()
```

<a id="sym-1769045"></a>

## boost::wave::util::unput_queue_iterator::unput_queue_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 59 · function

```
boost::wave::util::unput_queue_iterator::unput_queue_iterator(IteratorT const & it,ContainerT & queue)
```

AST · строки 59–61

```
60 Инициализирует — : base_type(it), unput_queue(queue)
61 Пустое тело функции.
```

<a id="sym-1769046"></a>

## boost::wave::util::unput_queue_iterator::get_unput_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 63 · function

```
ContainerT & boost::wave::util::unput_queue_iterator::get_unput_queue()
```

Границы Ctags · строки 63–64

```
64 Возвращает unput_queue
```

<a id="sym-1769047"></a>

## boost::wave::util::unput_queue_iterator::get_unput_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 65 · function

```
ContainerT const & boost::wave::util::unput_queue_iterator::get_unput_queue() const
```

Границы Ctags · строки 65–66

```
66 Возвращает unput_queue
```

<a id="sym-1769048"></a>

## boost::wave::util::unput_queue_iterator::get_base_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 67 · function

```
IteratorT & boost::wave::util::unput_queue_iterator::get_base_iterator()
```

Возвращает результат base_type::base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–68

```
68 Возвращает base_type::base_reference()
```

<a id="sym-1769049"></a>

## boost::wave::util::unput_queue_iterator::get_base_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 69 · function

```
IteratorT const & boost::wave::util::unput_queue_iterator::get_base_iterator() const
```

Возвращает результат base_type::base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–70

```
70 Возвращает base_type::base_reference()
```

<a id="sym-1769050"></a>

## boost::wave::util::unput_queue_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 72 · function

```
unput_queue_iterator & boost::wave::util::unput_queue_iterator::operator =(unput_queue_iterator const & rhs)
```

Границы Ctags · строки 72–79

```
74 Если (this != &rhs)
75   Записывает в unput_queue значение rhs.unput_queue
76   Вызывает base_type::operator=(rhs)
78 Возвращает *this
```

<a id="sym-1769051"></a>

## boost::wave::util::unput_queue_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 81 · function

```
base_type::reference boost::wave::util::unput_queue_iterator::dereference() const
```

AST · строки 81–86

```
83 Если (!unput_queue.empty())
84   Возвращает unput_queue.front()
85 Возвращает *base_type::base_reference()
```

<a id="sym-1769052"></a>

## boost::wave::util::unput_queue_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 88 · function

```
void boost::wave::util::unput_queue_iterator::increment()
```

AST · строки 88–98

```
90 Если (!unput_queue.empty())
92   Вызывает unput_queue.pop_front()
94 Иначе
96   Операция — ++base_type::base_reference()
```

<a id="sym-1769053"></a>

## boost::wave::util::unput_queue_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 104 · function

```
bool boost::wave::util::unput_queue_iterator::equal(boost::iterator_adaptor<OtherDerivedT,OtherIteratorT,V,C,R,D> const & x) const
```

AST · строки 104–118

```
110 Объявляет — OtherDerivedT const &rhs = static_cast<OtherDerivedT const &>(x);
111 Возвращает ((unput_queue.empty() && rhs.unput_queue.empty()) || (&unput_queue == &rhs.unput_queue && unput_queue.begin() == rhs.unput_queue.begin() ) ) && (get_base_iterator() == rhs.get_base_iterator())
```

<a id="sym-1769054"></a>

## boost::wave::util::impl::gen_unput_queue_iterator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 138 · function

```
return_type boost::wave::util::impl::gen_unput_queue_iterator::generate(iterator_type const & it)
```

Возвращает результат return_type с аргументами it, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает return_type(it, last)
```

<a id="sym-1769055"></a>

## boost::wave::util::impl::gen_unput_queue_iterator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 144 · function

```
return_type boost::wave::util::impl::gen_unput_queue_iterator::generate(ContainerT & queue,iterator_type const & it)
```

Возвращает результат return_type с аргументами it, queue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает return_type(it, queue)
```

<a id="sym-1769056"></a>

## boost::wave::util::impl::gen_unput_queue_iterator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 172 · function

```
return_type boost::wave::util::impl::gen_unput_queue_iterator::generate(iterator_type & it)
```

AST · строки 172–175

```
174 Возвращает return_type(it.base(), last)
```

<a id="sym-1769057"></a>

## boost::wave::util::impl::gen_unput_queue_iterator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 178 · function

```
return_type boost::wave::util::impl::gen_unput_queue_iterator::generate(ContainerT & queue,iterator_type & it)
```

AST · строки 178–181

```
180 Возвращает return_type(it.base(), queue)
```

<a id="sym-1769058"></a>

## boost::wave::util::impl::assign_iterator::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 189 · function

```
void boost::wave::util::impl::assign_iterator::do_(IteratorT & dest,IteratorT const & src)
```

Выполняет присваивание dest из src. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в dest значение src
```

<a id="sym-1769059"></a>

## boost::wave::util::impl::next_token::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 204 · function

```
boost::wave::token_id boost::wave::util::impl::next_token::peek(IteratorT it,IteratorT end,bool skip_whitespace=true)
```

AST · строки 204–222

```
206 Объявляет — using namespace boost::wave;
207 Если (skip_whitespace)
208   Цикл — for (++it; it != end; ++it)
209     Если (!IS_CATEGORY(*it, WhiteSpaceTokenType) && T_NEWLINE != token_id(*it))
212       Выходит из ближайшего цикла или switch — break;
216 Иначе
217   Операция — ++it
219 Если (it != end)
220   Возвращает token_id(*it)
221 Возвращает T_EOI
```

<a id="sym-1769060"></a>

## boost::wave::util::impl::next_token::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/unput_queue_iterator.hpp, строка 232 · function

```
boost::wave::token_id boost::wave::util::impl::next_token::peek(iterator_type it,iterator_type end,bool skip_whitespace=true)
```

AST · строки 232–279

```
234 Объявляет — using namespace boost::wave;
236 Объявляет — typename iterator_type::container_type &queue = it.get_unput_queue();
239 Если (0 != queue.size())
240   Объявляет — typename iterator_type::container_type::iterator cit = queue.begin();
241   Объявляет — typename iterator_type::container_type::iterator cend = queue.end();
243   Если (skip_whitespace)
244     Цикл — for (++cit; cit != cend; ++cit)
245       Если (!IS_CATEGORY(*cit, WhiteSpaceTokenType) && T_NEWLINE != token_id(*cit))
248         Выходит из ближайшего цикла или switch — break;
252   Иначе
253     Операция — ++cit
255   Если (cit != cend)
256     Возвращает token_id(*cit)
260 Объявляет — typename iterator_type::iterator_type base_it = it.get_base_iterator();
261 Объявляет — typename iterator_type::iterator_type base_end = end.get_base_iterator();
263 Если (0 == queue.size())
264   Операция — ++base_it
266 Если (skip_whitespace)
267   Цикл — for (/**/; base_it != base_end; ++base_it)
268     Если (!IS_CATEGORY(*base_it, WhiteSpaceTokenType) && T_NEWLINE != token_id(*base_it))
271       Выходит из ближайшего цикла или switch — break;
275 Если (base_it == base_end)
276   Возвращает T_EOI
278 Возвращает token_id(*base_it)
```

<a id="sym-1769061"></a>

## boost::wave::test_configuration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/wave_config_constant.hpp, строка 77 · prototype

```
BOOST_WAVE_DECL bool boost::wave::test_configuration(unsigned int config,char const * pragma_keyword,char const * string_type)
```

Комментарий исходника

```

Call this function to test the configuration of the calling application
against the configuration of the linked library.
```

<a id="sym-1769062"></a>

## boost::wave::context_policies::util::ccomment_has_newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 36 · function

```
bool boost::wave::context_policies::util::ccomment_has_newline(TokenT const & token)
```

AST · строки 36–46

```
38 Объявляет — using namespace boost::wave;
40 Если (T_CCOMMENT == token_id(token) && TokenT::string_type::npos != token.get_value().find_first_of("\n"))
43   Возвращает true
45 Возвращает false
```

<a id="sym-1769063"></a>

## boost::wave::context_policies::util::ccomment_count_newlines

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 52 · function

```
int boost::wave::context_policies::util::ccomment_count_newlines(TokenT const & token)
```

AST · строки 52–66

```
54 Объявляет — using namespace boost::wave;
55 Объявляет — int newlines = 0;
56 Если (T_CCOMMENT == token_id(token))
57   Объявляет — typename TokenT::string_type const& value = token.get_value();
58   Объявляет — typename TokenT::string_type::size_type p = value.find_first_of("\n");
60   Цикл с условием — while (TokenT::string_type::npos != p)
61     Операция — ++newlines
62     Записывает в p значение value.find_first_of("\n", p+1)
65 Возвращает newlines
```

<a id="sym-1769064"></a>

## boost::wave::context_policies::util::rawstring_count_newlines

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 73 · function

```
int boost::wave::context_policies::util::rawstring_count_newlines(TokenT const & token)
```

AST · строки 73–87

```
75 Объявляет — using namespace boost::wave;
76 Объявляет — int newlines = 0;
77 Если (T_RAWSTRINGLIT == token_id(token))
78   Объявляет — typename TokenT::string_type const& value = token.get_value();
79   Объявляет — typename TokenT::string_type::size_type p = value.find_first_of("\n");
81   Цикл с условием — while (TokenT::string_type::npos != p)
82     Операция — ++newlines
83     Записывает в p значение value.find_first_of("\n", p+1)
86 Возвращает newlines
```

<a id="sym-1769065"></a>

## boost::wave::context_policies::eat_whitespace::eat_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 97 · prototype

```
boost::wave::context_policies::eat_whitespace::eat_whitespace()
```

[Разбор связанной реализации](symbols-1770.md#sym-1769069)

<a id="sym-1769066"></a>

## boost::wave::context_policies::eat_whitespace::may_skip_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 100 · prototype

```
bool boost::wave::context_policies::eat_whitespace::may_skip_whitespace(ContextT const & ctx,TokenT & token,bool & skipped_newline)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769070)

<a id="sym-1769067"></a>

## boost::wave::context_policies::eat_whitespace::may_skip_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 103 · prototype

```
bool boost::wave::context_policies::eat_whitespace::may_skip_whitespace(ContextT const & ctx,TokenT & token,bool preserve_comments_,bool preserve_bol_whitespace_,bool & skipped_newline)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769071)

<a id="sym-1769068"></a>

## boost::wave::context_policies::eat_whitespace::skip_cppcomment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 108 · function

```
bool boost::wave::context_policies::eat_whitespace::skip_cppcomment(boost::wave::token_id id)
```

AST · строки 108–111

```
110 Возвращает !preserve_comments && T_CPPCOMMENT == id
```

<a id="sym-1769069"></a>

## boost::wave::context_policies::eat_whitespace::eat_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 123 · function

```
boost::wave::context_policies::eat_whitespace::eat_whitespace()
```

AST · строки 123–127

```
124 Инициализирует — : state(&eat_whitespace::newline), preserve_comments(false), preserve_bol_whitespace(false)
126 Пустое тело функции.
```

<a id="sym-1769070"></a>

## boost::wave::context_policies::eat_whitespace::may_skip_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 132 · function

```
bool boost::wave::context_policies::eat_whitespace::may_skip_whitespace(ContextT const & ctx,TokenT & token,bool & skipped_newline)
```

AST с фрагментами · строки 132–138

```
136 Записывает в preserve_comments значение boost::wave::need_preserve_comments(ctx.get_language())
137 Возвращает (this->*state)(token, skipped_newline)
```

<a id="sym-1769071"></a>

## boost::wave::context_policies::eat_whitespace::may_skip_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 143 · function

```
bool boost::wave::context_policies::eat_whitespace::may_skip_whitespace(ContextT const & ctx,TokenT & token,bool preserve_comments_,bool preserve_bol_whitespace_,bool & skipped_newline)
```

AST с фрагментами · строки 143–151

```
148 Записывает в preserve_comments значение preserve_comments_
149 Записывает в preserve_bol_whitespace значение preserve_bol_whitespace_
150 Возвращает (this->*state)(token, skipped_newline)
```

<a id="sym-1769072"></a>

## boost::wave::context_policies::eat_whitespace::general

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 155 · function

```
bool boost::wave::context_policies::eat_whitespace::general(TokenT & token,bool & skipped_newline)
```

AST · строки 155–179

```
157 Объявляет — using namespace boost::wave;
159 Объявляет — token_id id = token_id(token);
160 Если (T_NEWLINE == id || T_CPPCOMMENT == id)
161   Записывает в state значение &eat_whitespace::newline
163 Иначе
163   Если (T_SPACE == id || T_SPACE2 == id || T_CCOMMENT == id)
164     Записывает в state значение &eat_whitespace::whitespace
166     Если (util::ccomment_has_newline(token))
167       Записывает в skipped_newline значение true
169     Если ((!preserve_comments || T_CCOMMENT != id) && token.get_value().size() > 1)
172       Вызывает token.set_value(" ")
175   Иначе
176     Записывает в state значение &eat_whitespace::general
178 Возвращает false
```

<a id="sym-1769073"></a>

## boost::wave::context_policies::eat_whitespace::newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 183 · function

```
bool boost::wave::context_policies::eat_whitespace::newline(TokenT & token,bool & skipped_newline)
```

AST · строки 183–215

```
185 Объявляет — using namespace boost::wave;
187 Объявляет — token_id id = token_id(token);
188 Если (T_NEWLINE == id || T_CPPCOMMENT == id)
189   Записывает в skipped_newline значение true
190   Записывает в state значение &eat_whitespace::newline_2nd
191   Возвращает T_NEWLINE == id || skip_cppcomment(id)
194 Если (T_SPACE != id && T_SPACE2 != id && T_CCOMMENT != id)
195   Возвращает general(token, skipped_newline)
197 Если (T_CCOMMENT == id)
198   Если (util::ccomment_has_newline(token))
199     Записывает в skipped_newline значение true
200     Записывает в state значение &eat_whitespace::newline_2nd
202   Если (preserve_comments)
203     Записывает в state значение &eat_whitespace::general
204     Возвращает false
206   Возвращает true
209 Если (preserve_bol_whitespace)
210   Записывает в state значение &eat_whitespace::bol_whitespace
211   Возвращает false
214 Возвращает true
```

<a id="sym-1769074"></a>

## boost::wave::context_policies::eat_whitespace::newline_2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 219 · function

```
bool boost::wave::context_policies::eat_whitespace::newline_2nd(TokenT & token,bool & skipped_newline)
```

AST · строки 219–248

```
221 Объявляет — using namespace boost::wave;
223 Объявляет — token_id id = token_id(token);
224 Если (T_SPACE == id || T_SPACE2 == id)
225   Если (preserve_bol_whitespace)
226     Записывает в state значение &eat_whitespace::bol_whitespace
227     Возвращает false
229   Возвращает true
232 Если (T_CCOMMENT == id)
233   Если (util::ccomment_has_newline(token))
234     Записывает в skipped_newline значение true
236   Если (preserve_comments)
237     Записывает в state значение &eat_whitespace::general
238     Возвращает false
240   Возвращает true
243 Если (T_NEWLINE != id && T_CPPCOMMENT != id)
244   Возвращает general(token, skipped_newline)
246 Записывает в skipped_newline значение true
247 Возвращает T_NEWLINE == id || skip_cppcomment(id)
```

<a id="sym-1769075"></a>

## boost::wave::context_policies::eat_whitespace::bol_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 252 · function

```
bool boost::wave::context_policies::eat_whitespace::bol_whitespace(TokenT & token,bool & skipped_newline)
```

AST · строки 252–261

```
254 Объявляет — using namespace boost::wave;
256 Объявляет — token_id id = token_id(token);
257 Если (T_SPACE == id || T_SPACE2 == id)
258   Возвращает !preserve_bol_whitespace
260 Возвращает general(token, skipped_newline)
```

<a id="sym-1769076"></a>

## boost::wave::context_policies::eat_whitespace::whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/whitespace_handling.hpp, строка 265 · function

```
bool boost::wave::context_policies::eat_whitespace::whitespace(TokenT & token,bool & skipped_newline)
```

AST · строки 265–283

```
267 Объявляет — using namespace boost::wave;
269 Объявляет — token_id id = token_id(token);
270 Если (T_SPACE != id && T_SPACE2 != id && T_CCOMMENT != id && T_CPPCOMMENT != id)
273   Возвращает general(token, skipped_newline)
276 Если (T_CCOMMENT == id)
277   Если (util::ccomment_has_newline(token))
278     Записывает в skipped_newline значение true
279   Возвращает !preserve_comments
282 Возвращает T_SPACE == id || T_SPACE2 == id || skip_cppcomment(id)
```

<a id="sym-1769077"></a>

## QueueUserAPC

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/apc.hpp, строка 29 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC QueueUserAPC(PAPCFUNC pfnAPC,boost::winapi::HANDLE_ hThread,boost::winapi::ULONG_PTR_ dwData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769078"></a>

## BOOST_WINAPI_DETAIL_DECLARE_HANDLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/basic_types.hpp, строка 84 · prototype

```
BOOST_WINAPI_DETAIL_DECLARE_HANDLE(HINSTANCE)
```

[Одноимённые определения макроса](macros.md#macro-154)

<a id="sym-1769079"></a>

## BCryptCloseAlgorithmProvider

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/bcrypt.hpp, строка 42 · prototype

```
boost::winapi::NTSTATUS_ BOOST_WINAPI_WINAPI_CC BCryptCloseAlgorithmProvider(boost::winapi::BCRYPT_ALG_HANDLE_ hAlgorithm,boost::winapi::ULONG_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769080"></a>

## BCryptGenRandom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/bcrypt.hpp, строка 48 · prototype

```
boost::winapi::NTSTATUS_ BOOST_WINAPI_WINAPI_CC BCryptGenRandom(boost::winapi::BCRYPT_ALG_HANDLE_ hAlgorithm,boost::winapi::PUCHAR_ pbBuffer,boost::winapi::ULONG_ cbBuffer,boost::winapi::ULONG_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769081"></a>

## BCryptOpenAlgorithmProvider

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/bcrypt.hpp, строка 56 · prototype

```
boost::winapi::NTSTATUS_ BOOST_WINAPI_WINAPI_CC BCryptOpenAlgorithmProvider(boost::winapi::BCRYPT_ALG_HANDLE_ * phAlgorithm,boost::winapi::LPCWSTR_ pszAlgId,boost::winapi::LPCWSTR_ pszImplementation,boost::winapi::DWORD_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769082"></a>

## MultiByteToWideChar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/character_code_conversion.hpp, строка 22 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM int BOOST_WINAPI_WINAPI_CC MultiByteToWideChar(boost::winapi::UINT_ CodePage,boost::winapi::DWORD_ dwFlags,boost::winapi::LPCSTR_ lpMultiByteStr,int cbMultiByte,boost::winapi::LPWSTR_ lpWideCharStr,int cchWideChar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769083"></a>

## WideCharToMultiByte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/character_code_conversion.hpp, строка 31 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM int BOOST_WINAPI_WINAPI_CC WideCharToMultiByte(boost::winapi::UINT_ CodePage,boost::winapi::DWORD_ dwFlags,boost::winapi::LPCWSTR_ lpWideCharStr,int cchWideChar,boost::winapi::LPSTR_ lpMultiByteStr,int cbMultiByte,boost::winapi::LPCSTR_ lpDefaultChar,boost::winapi::LPBOOL_ lpUsedDefaultChar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769084"></a>

## InitializeConditionVariable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 30 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC InitializeConditionVariable(::_RTL_CONDITION_VARIABLE * ConditionVariable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769085"></a>

## WakeConditionVariable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 33 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC WakeConditionVariable(::_RTL_CONDITION_VARIABLE * ConditionVariable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769086"></a>

## WakeAllConditionVariable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 36 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC WakeAllConditionVariable(::_RTL_CONDITION_VARIABLE * ConditionVariable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769087"></a>

## SleepConditionVariableCS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 39 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SleepConditionVariableCS(::_RTL_CONDITION_VARIABLE * ConditionVariable,::_RTL_CRITICAL_SECTION * CriticalSection,boost::winapi::DWORD_ dwMilliseconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769088"></a>

## SleepConditionVariableSRW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 45 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SleepConditionVariableSRW(::_RTL_CONDITION_VARIABLE * ConditionVariable,::_RTL_SRWLOCK * SRWLock,boost::winapi::DWORD_ dwMilliseconds,boost::winapi::ULONG_ Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769089"></a>

## boost::winapi::InitializeConditionVariable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 69 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::InitializeConditionVariable(PCONDITION_VARIABLE_ ConditionVariable)
```

AST · строки 69–72

```
71 Вызывает ::InitializeConditionVariable(reinterpret_cast< ::_RTL_CONDITION_VARIABLE* >(ConditionVariable))
```

<a id="sym-1769090"></a>

## boost::winapi::WakeConditionVariable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 74 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::WakeConditionVariable(PCONDITION_VARIABLE_ ConditionVariable)
```

AST · строки 74–77

```
76 Вызывает ::WakeConditionVariable(reinterpret_cast< ::_RTL_CONDITION_VARIABLE* >(ConditionVariable))
```

<a id="sym-1769091"></a>

## boost::winapi::WakeAllConditionVariable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 79 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::WakeAllConditionVariable(PCONDITION_VARIABLE_ ConditionVariable)
```

AST · строки 79–82

```
81 Вызывает ::WakeAllConditionVariable(reinterpret_cast< ::_RTL_CONDITION_VARIABLE* >(ConditionVariable))
```

<a id="sym-1769092"></a>

## boost::winapi::SleepConditionVariableCS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 84 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::SleepConditionVariableCS(PCONDITION_VARIABLE_ ConditionVariable,_RTL_CRITICAL_SECTION * CriticalSection,DWORD_ dwMilliseconds)
```

AST · строки 84–93

```
89 Возвращает ::SleepConditionVariableCS( reinterpret_cast< ::_RTL_CONDITION_VARIABLE* >(ConditionVariable), reinterpret_cast< ::_RTL_CRITICAL_SECTION* >(CriticalSection), dwMilliseconds)
```

<a id="sym-1769093"></a>

## boost::winapi::SleepConditionVariableSRW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/condition_variable.hpp, строка 95 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::SleepConditionVariableSRW(PCONDITION_VARIABLE_ ConditionVariable,_RTL_SRWLOCK * SRWLock,DWORD_ dwMilliseconds,ULONG_ Flags)
```

AST · строки 95–106

```
101 Возвращает ::SleepConditionVariableSRW( reinterpret_cast< ::_RTL_CONDITION_VARIABLE* >(ConditionVariable), reinterpret_cast< ::_RTL_SRWLOCK* >(SRWLock), dwMilliseconds, Flags)
```

<a id="sym-1769094"></a>

## InitializeCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 63 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC InitializeCriticalSection(boost::winapi::detail::winsdk_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769095"></a>

## EnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 67 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC EnterCriticalSection(boost::winapi::detail::winsdk_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769096"></a>

## LeaveCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 70 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC LeaveCriticalSection(boost::winapi::detail::winsdk_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769097"></a>

## InitializeCriticalSectionAndSpinCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 75 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC InitializeCriticalSectionAndSpinCount(boost::winapi::detail::winsdk_critical_section * lpCriticalSection,boost::winapi::DWORD_ dwSpinCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769098"></a>

## SetCriticalSectionSpinCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 80 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC SetCriticalSectionSpinCount(boost::winapi::detail::winsdk_critical_section * lpCriticalSection,boost::winapi::DWORD_ dwSpinCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769099"></a>

## InitializeCriticalSectionEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 87 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC InitializeCriticalSectionEx(boost::winapi::detail::winsdk_critical_section * lpCriticalSection,boost::winapi::DWORD_ dwSpinCount,boost::winapi::DWORD_ Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769100"></a>

## TryEnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 96 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC TryEnterCriticalSection(boost::winapi::detail::winsdk_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769101"></a>

## DeleteCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 100 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC DeleteCriticalSection(boost::winapi::detail::winsdk_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769102"></a>

## InitializeCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 105 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC InitializeCriticalSection(boost::winapi::detail::winapi_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769103"></a>

## EnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 108 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC EnterCriticalSection(boost::winapi::detail::winapi_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769104"></a>

## LeaveCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 111 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC LeaveCriticalSection(boost::winapi::detail::winapi_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769105"></a>

## InitializeCriticalSectionAndSpinCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 115 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC InitializeCriticalSectionAndSpinCount(boost::winapi::detail::winapi_critical_section * lpCriticalSection,boost::winapi::DWORD_ dwSpinCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769106"></a>

## SetCriticalSectionSpinCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 120 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC SetCriticalSectionSpinCount(boost::winapi::detail::winapi_critical_section * lpCriticalSection,boost::winapi::DWORD_ dwSpinCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769107"></a>

## InitializeCriticalSectionEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 127 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC InitializeCriticalSectionEx(boost::winapi::detail::winapi_critical_section * lpCriticalSection,boost::winapi::DWORD_ dwSpinCount,boost::winapi::DWORD_ Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769108"></a>

## TryEnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 135 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC TryEnterCriticalSection(boost::winapi::detail::winapi_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769109"></a>

## DeleteCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 139 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC DeleteCriticalSection(boost::winapi::detail::winapi_critical_section * lpCriticalSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769110"></a>

## boost::winapi::InitializeCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 180 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::InitializeCriticalSection(CRITICAL_SECTION_ * lpCriticalSection)
```

AST · строки 180–183

```
182 Вызывает ::InitializeCriticalSection(winapi::detail::cast_ptr(lpCriticalSection))
```

<a id="sym-1769111"></a>

## boost::winapi::EnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 186 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::EnterCriticalSection(CRITICAL_SECTION_ * lpCriticalSection)
```

AST · строки 186–189

```
188 Вызывает ::EnterCriticalSection(winapi::detail::cast_ptr(lpCriticalSection))
```

<a id="sym-1769112"></a>

## boost::winapi::LeaveCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 191 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::LeaveCriticalSection(CRITICAL_SECTION_ * lpCriticalSection)
```

AST · строки 191–194

```
193 Вызывает ::LeaveCriticalSection(winapi::detail::cast_ptr(lpCriticalSection))
```

<a id="sym-1769113"></a>

## boost::winapi::InitializeCriticalSectionAndSpinCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 198 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::InitializeCriticalSectionAndSpinCount(CRITICAL_SECTION_ * lpCriticalSection,DWORD_ dwSpinCount)
```

AST · строки 198–201

```
200 Возвращает ::InitializeCriticalSectionAndSpinCount(winapi::detail::cast_ptr(lpCriticalSection), dwSpinCount)
```

<a id="sym-1769114"></a>

## boost::winapi::SetCriticalSectionSpinCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 203 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::SetCriticalSectionSpinCount(CRITICAL_SECTION_ * lpCriticalSection,DWORD_ dwSpinCount)
```

AST · строки 203–206

```
205 Возвращает ::SetCriticalSectionSpinCount(winapi::detail::cast_ptr(lpCriticalSection), dwSpinCount)
```

<a id="sym-1769115"></a>

## boost::winapi::InitializeCriticalSectionEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 216 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::InitializeCriticalSectionEx(CRITICAL_SECTION_ * lpCriticalSection,DWORD_ dwSpinCount,DWORD_ Flags)
```

AST · строки 216–219

```
218 Возвращает ::InitializeCriticalSectionEx(winapi::detail::cast_ptr(lpCriticalSection), dwSpinCount, Flags)
```

<a id="sym-1769116"></a>

## boost::winapi::TryEnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 224 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::TryEnterCriticalSection(CRITICAL_SECTION_ * lpCriticalSection)
```

AST · строки 224–227

```
226 Возвращает ::TryEnterCriticalSection(winapi::detail::cast_ptr(lpCriticalSection))
```

<a id="sym-1769117"></a>

## boost::winapi::DeleteCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/critical_section.hpp, строка 230 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::DeleteCriticalSection(CRITICAL_SECTION_ * lpCriticalSection)
```

AST · строки 230–233

```
232 Вызывает ::DeleteCriticalSection(winapi::detail::cast_ptr(lpCriticalSection))
```

<a id="sym-1769118"></a>

## CryptEnumProvidersA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 32 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CryptEnumProvidersA(boost::winapi::DWORD_ dwIndex,boost::winapi::DWORD_ * pdwReserved,boost::winapi::DWORD_ dwFlags,boost::winapi::DWORD_ * pdwProvType,boost::winapi::LPSTR_ szProvName,boost::winapi::DWORD_ * pcbProvName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769119"></a>

## CryptAcquireContextA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 41 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CryptAcquireContextA(boost::winapi::HCRYPTPROV_ * phProv,boost::winapi::LPCSTR_ pszContainer,boost::winapi::LPCSTR_ pszProvider,boost::winapi::DWORD_ dwProvType,boost::winapi::DWORD_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769120"></a>

## CryptEnumProvidersW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 50 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CryptEnumProvidersW(boost::winapi::DWORD_ dwIndex,boost::winapi::DWORD_ * pdwReserved,boost::winapi::DWORD_ dwFlags,boost::winapi::DWORD_ * pdwProvType,boost::winapi::LPWSTR_ szProvName,boost::winapi::DWORD_ * pcbProvName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769121"></a>

## CryptAcquireContextW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 59 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CryptAcquireContextW(boost::winapi::HCRYPTPROV_ * phProv,boost::winapi::LPCWSTR_ szContainer,boost::winapi::LPCWSTR_ szProvider,boost::winapi::DWORD_ dwProvType,boost::winapi::DWORD_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769122"></a>

## CryptGenRandom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 67 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CryptGenRandom(boost::winapi::HCRYPTPROV_ hProv,boost::winapi::DWORD_ dwLen,boost::winapi::BYTE_ * pbBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769123"></a>

## CryptReleaseContext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 79 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CryptReleaseContext(boost::winapi::HCRYPTPROV_ hProv,boost::winapi::ULONG_PTR_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769124"></a>

## CryptReleaseContext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 84 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CryptReleaseContext(boost::winapi::HCRYPTPROV_ hProv,boost::winapi::DWORD_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769125"></a>

## boost::winapi::crypt_enum_providers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 134 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::crypt_enum_providers(DWORD_ dwIndex,DWORD_ * pdwReserved,DWORD_ dwFlags,DWORD_ * pdwProvType,LPSTR_ szProvName,DWORD_ * pcbProvName)
```

AST · строки 134–143

```
142 Возвращает ::CryptEnumProvidersA(dwIndex, pdwReserved, dwFlags, pdwProvType, szProvName, pcbProvName)
```

<a id="sym-1769126"></a>

## boost::winapi::crypt_acquire_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 145 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::crypt_acquire_context(HCRYPTPROV_ * phProv,LPCSTR_ pszContainer,LPCSTR_ pszProvider,DWORD_ dwProvType,DWORD_ dwFlags)
```

AST · строки 145–153

```
152 Возвращает ::CryptAcquireContextA(phProv, pszContainer, pszProvider, dwProvType, dwFlags)
```

<a id="sym-1769127"></a>

## boost::winapi::crypt_enum_providers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 156 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::crypt_enum_providers(DWORD_ dwIndex,DWORD_ * pdwReserved,DWORD_ dwFlags,DWORD_ * pdwProvType,LPWSTR_ szProvName,DWORD_ * pcbProvName)
```

AST · строки 156–165

```
164 Возвращает ::CryptEnumProvidersW(dwIndex, pdwReserved, dwFlags, pdwProvType, szProvName, pcbProvName)
```

<a id="sym-1769128"></a>

## boost::winapi::crypt_acquire_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 167 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::crypt_acquire_context(HCRYPTPROV_ * phProv,LPCWSTR_ szContainer,LPCWSTR_ szProvider,DWORD_ dwProvType,DWORD_ dwFlags)
```

AST · строки 167–175

```
174 Возвращает ::CryptAcquireContextW(phProv, szContainer, szProvider, dwProvType, dwFlags)
```

<a id="sym-1769129"></a>

## boost::winapi::CryptReleaseContext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/crypt.hpp, строка 180 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::CryptReleaseContext(HCRYPTPROV_ hProv,DWORD_ dwFlags)
```

AST · строки 180–183

```
182 Возвращает ::CryptReleaseContext(hProv, dwFlags)
```

<a id="sym-1769130"></a>

## UnDecorateSymbolName

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dbghelp.hpp, строка 56 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC UnDecorateSymbolName(boost::winapi::LPCSTR_ DecoratedName,boost::winapi::LPSTR_ UnDecoratedName,boost::winapi::DWORD_ UndecoratedLength,boost::winapi::DWORD_ Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769131"></a>

## UnDecorateSymbolNameW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dbghelp.hpp, строка 64 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC UnDecorateSymbolNameW(boost::winapi::LPCWSTR_ DecoratedName,boost::winapi::LPWSTR_ UnDecoratedName,boost::winapi::DWORD_ UndecoratedLength,boost::winapi::DWORD_ Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769132"></a>

## ImagehlpApiVersion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dbghelp.hpp, строка 72 · prototype

```
BOOST_WINAPI_IMPORT API_VERSION * BOOST_WINAPI_WINAPI_CC ImagehlpApiVersion(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769133"></a>

## boost::winapi::ImagehlpApiVersion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dbghelp.hpp, строка 134 · function

```
BOOST_FORCEINLINE LPAPI_VERSION_ boost::winapi::ImagehlpApiVersion()
```

AST · строки 134–137

```
136 Возвращает reinterpret_cast<LPAPI_VERSION_>(::ImagehlpApiVersion())
```

<a id="sym-1769134"></a>

## boost::winapi::undecorate_symbol_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dbghelp.hpp, строка 139 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::undecorate_symbol_name(LPCSTR_ DecoratedName,LPSTR_ UnDecoratedName,DWORD_ UndecoratedLength,DWORD_ Flags)
```

AST · строки 139–150

```
145 Возвращает ::UnDecorateSymbolName( DecoratedName, UnDecoratedName, UndecoratedLength, Flags)
```

<a id="sym-1769135"></a>

## boost::winapi::undecorate_symbol_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dbghelp.hpp, строка 154 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::undecorate_symbol_name(LPCWSTR_ DecoratedName,LPWSTR_ UnDecoratedName,DWORD_ UndecoratedLength,DWORD_ Flags)
```

AST · строки 154–165

```
160 Возвращает ::UnDecorateSymbolNameW( DecoratedName, UnDecoratedName, UndecoratedLength, Flags)
```

<a id="sym-1769136"></a>

## IsDebuggerPresent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/debugapi.hpp, строка 24 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC IsDebuggerPresent(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769137"></a>

## OutputDebugStringA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/debugapi.hpp, строка 28 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC OutputDebugStringA(boost::winapi::LPCSTR_)
```

[Одноимённые определения макроса](macros.md#macro-1621)

<a id="sym-1769138"></a>

## OutputDebugStringW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/debugapi.hpp, строка 31 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC OutputDebugStringW(boost::winapi::LPCWSTR_)
```

[Одноимённые определения макроса](macros.md#macro-1622)

<a id="sym-1769139"></a>

## boost::winapi::output_debug_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/debugapi.hpp, строка 46 · function

```
BOOST_FORCEINLINE void boost::winapi::output_debug_string(char const * s)
```

AST · строки 46–49

```
48 Вызывает ::OutputDebugStringA(s)
```

<a id="sym-1769140"></a>

## boost::winapi::output_debug_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/debugapi.hpp, строка 51 · function

```
BOOST_FORCEINLINE void boost::winapi::output_debug_string(wchar_t const * s)
```

AST · строки 51–54

```
53 Вызывает ::OutputDebugStringW(s)
```

<a id="sym-1769141"></a>

## boost::winapi::detail::cast_ptr::cast_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/detail/cast_ptr.hpp, строка 29 · function

```
BOOST_FORCEINLINE boost::winapi::detail::cast_ptr::cast_ptr(const void * p)
```

AST · строки 29–29

```
29 Инициализирует — : m_p(p)
29 Пустое тело функции.
```

<a id="sym-1769142"></a>

## boost::winapi::detail::cast_ptr::operator T*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/detail/cast_ptr.hpp, строка 31 · function

```
BOOST_FORCEINLINE boost::winapi::detail::cast_ptr::operator T*() const
```

AST · строки 31–31

```
31 Возвращает (T*)m_p
```

<a id="sym-1769143"></a>

## CreateDirectoryA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 24 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CreateDirectoryA(boost::winapi::LPCSTR_,::_SECURITY_ATTRIBUTES *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769144"></a>

## GetTempPathA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 27 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetTempPathA(boost::winapi::DWORD_ length,boost::winapi::LPSTR_ buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769145"></a>

## RemoveDirectoryA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 30 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC RemoveDirectoryA(boost::winapi::LPCSTR_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769146"></a>

## CreateDirectoryW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 33 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CreateDirectoryW(boost::winapi::LPCWSTR_,::_SECURITY_ATTRIBUTES *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769147"></a>

## GetTempPathW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 36 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetTempPathW(boost::winapi::DWORD_ length,boost::winapi::LPWSTR_ buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769148"></a>

## RemoveDirectoryW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 39 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC RemoveDirectoryW(boost::winapi::LPCWSTR_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769149"></a>

## boost::winapi::CreateDirectoryA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 58 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::CreateDirectoryA(LPCSTR_ pPathName,PSECURITY_ATTRIBUTES_ pSecurityAttributes)
```

AST · строки 58–61

```
60 Возвращает ::CreateDirectoryA(pPathName, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(pSecurityAttributes))
```

<a id="sym-1769150"></a>

## boost::winapi::CreateDirectoryW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 64 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::CreateDirectoryW(LPCWSTR_ pPathName,PSECURITY_ATTRIBUTES_ pSecurityAttributes)
```

AST · строки 64–67

```
66 Возвращает ::CreateDirectoryW(pPathName, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(pSecurityAttributes))
```

<a id="sym-1769151"></a>

## boost::winapi::create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 70 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::create_directory(LPCSTR_ pPathName,PSECURITY_ATTRIBUTES_ pSecurityAttributes)
```

AST · строки 70–73

```
72 Возвращает ::CreateDirectoryA(pPathName, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(pSecurityAttributes))
```

<a id="sym-1769152"></a>

## boost::winapi::get_temp_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 75 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::get_temp_path(DWORD_ length,LPSTR_ buffer)
```

AST · строки 75–78

```
77 Возвращает ::GetTempPathA(length, buffer)
```

<a id="sym-1769153"></a>

## boost::winapi::remove_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 80 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::remove_directory(LPCSTR_ pPathName)
```

AST · строки 80–83

```
82 Возвращает ::RemoveDirectoryA(pPathName)
```

<a id="sym-1769154"></a>

## boost::winapi::create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 86 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::create_directory(LPCWSTR_ pPathName,PSECURITY_ATTRIBUTES_ pSecurityAttributes)
```

AST · строки 86–89

```
88 Возвращает ::CreateDirectoryW(pPathName, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(pSecurityAttributes))
```

<a id="sym-1769155"></a>

## boost::winapi::get_temp_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 91 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::get_temp_path(DWORD_ length,LPWSTR_ buffer)
```

AST · строки 91–94

```
93 Возвращает ::GetTempPathW(length, buffer)
```

<a id="sym-1769156"></a>

## boost::winapi::remove_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/directory_management.hpp, строка 96 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::remove_directory(LPCWSTR_ pPathName)
```

AST · строки 96–99

```
98 Возвращает ::RemoveDirectoryW(pPathName)
```

<a id="sym-1769157"></a>

## LoadLibraryA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 29 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HMODULE_ BOOST_WINAPI_WINAPI_CC LoadLibraryA(boost::winapi::LPCSTR_ lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769158"></a>

## LoadLibraryExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 32 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HMODULE_ BOOST_WINAPI_WINAPI_CC LoadLibraryExA(boost::winapi::LPCSTR_ lpFileName,boost::winapi::HANDLE_ hFile,boost::winapi::DWORD_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769159"></a>

## GetModuleHandleA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 39 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HMODULE_ BOOST_WINAPI_WINAPI_CC GetModuleHandleA(boost::winapi::LPCSTR_ lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769160"></a>

## GetModuleFileNameA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 42 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetModuleFileNameA(boost::winapi::HMODULE_ hModule,boost::winapi::LPSTR_ lpFilename,boost::winapi::DWORD_ nSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769161"></a>

## LoadLibraryW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 50 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HMODULE_ BOOST_WINAPI_WINAPI_CC LoadLibraryW(boost::winapi::LPCWSTR_ lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769162"></a>

## LoadLibraryExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 53 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HMODULE_ BOOST_WINAPI_WINAPI_CC LoadLibraryExW(boost::winapi::LPCWSTR_ lpFileName,boost::winapi::HANDLE_ hFile,boost::winapi::DWORD_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769163"></a>

## GetModuleHandleW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 60 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HMODULE_ BOOST_WINAPI_WINAPI_CC GetModuleHandleW(boost::winapi::LPCWSTR_ lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769164"></a>

## GetModuleFileNameW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 63 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetModuleFileNameW(boost::winapi::HMODULE_ hModule,boost::winapi::LPWSTR_ lpFilename,boost::winapi::DWORD_ nSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769165"></a>

## VirtualQuery

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 73 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::SIZE_T_ BOOST_WINAPI_WINAPI_CC VirtualQuery(boost::winapi::LPCVOID_ lpAddress,::_MEMORY_BASIC_INFORMATION * lpBuffer,boost::winapi::SIZE_T_ dwLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769166"></a>

## VirtualQuery

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 80 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC VirtualQuery(boost::winapi::LPCVOID_ lpAddress,::_MEMORY_BASIC_INFORMATION * lpBuffer,boost::winapi::DWORD_ dwLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769167"></a>

## boost::winapi::VirtualQuery

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 124 · function

```
BOOST_FORCEINLINE SIZE_T_ boost::winapi::VirtualQuery(LPCVOID_ lpAddress,MEMORY_BASIC_INFORMATION_ * lpBuffer,SIZE_T_ dwLength)
```

AST · строки 124–127

```
126 Возвращает ::VirtualQuery(lpAddress, reinterpret_cast< ::_MEMORY_BASIC_INFORMATION* >(lpBuffer), dwLength)
```

<a id="sym-1769168"></a>

## boost::winapi::load_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 130 · function

```
BOOST_FORCEINLINE HMODULE_ boost::winapi::load_library(LPCSTR_ lpFileName)
```

AST · строки 130–133

```
132 Возвращает ::LoadLibraryA(lpFileName)
```

<a id="sym-1769169"></a>

## boost::winapi::load_library_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 135 · function

```
BOOST_FORCEINLINE HMODULE_ boost::winapi::load_library_ex(LPCSTR_ lpFileName,HANDLE_ hFile,DWORD_ dwFlags)
```

AST · строки 135–138

```
137 Возвращает ::LoadLibraryExA(lpFileName, hFile, dwFlags)
```

<a id="sym-1769170"></a>

## boost::winapi::get_module_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 140 · function

```
BOOST_FORCEINLINE HMODULE_ boost::winapi::get_module_handle(LPCSTR_ lpFileName)
```

AST · строки 140–143

```
142 Возвращает ::GetModuleHandleA(lpFileName)
```

<a id="sym-1769171"></a>

## boost::winapi::get_module_file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 145 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::get_module_file_name(HMODULE_ hModule,LPSTR_ lpFilename,DWORD_ nSize)
```

AST · строки 145–148

```
147 Возвращает ::GetModuleFileNameA(hModule, lpFilename, nSize)
```

<a id="sym-1769172"></a>

## boost::winapi::load_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 151 · function

```
BOOST_FORCEINLINE HMODULE_ boost::winapi::load_library(LPCWSTR_ lpFileName)
```

AST · строки 151–154

```
153 Возвращает ::LoadLibraryW(lpFileName)
```

<a id="sym-1769173"></a>

## boost::winapi::load_library_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 156 · function

```
BOOST_FORCEINLINE HMODULE_ boost::winapi::load_library_ex(LPCWSTR_ lpFileName,HANDLE_ hFile,DWORD_ dwFlags)
```

AST · строки 156–159

```
158 Возвращает ::LoadLibraryExW(lpFileName, hFile, dwFlags)
```

<a id="sym-1769174"></a>

## boost::winapi::get_module_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 161 · function

```
BOOST_FORCEINLINE HMODULE_ boost::winapi::get_module_handle(LPCWSTR_ lpFileName)
```

AST · строки 161–164

```
163 Возвращает ::GetModuleHandleW(lpFileName)
```

<a id="sym-1769175"></a>

## boost::winapi::get_module_file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 166 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::get_module_file_name(HMODULE_ hModule,LPWSTR_ lpFilename,DWORD_ nSize)
```

AST · строки 166–169

```
168 Возвращает ::GetModuleFileNameW(hModule, lpFilename, nSize)
```

<a id="sym-1769176"></a>

## FreeLibrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/dll.hpp, строка 185 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FreeLibrary(boost::winapi::HMODULE_ hModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769177"></a>

## GetEnvironmentStrings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 35 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::LPSTR_ BOOST_WINAPI_WINAPI_CC GetEnvironmentStrings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1769178"></a>

## FreeEnvironmentStringsA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 36 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FreeEnvironmentStringsA(boost::winapi::LPSTR_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769179"></a>

## GetEnvironmentVariableA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 38 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetEnvironmentVariableA(boost::winapi::LPCSTR_ lpName,boost::winapi::LPSTR_ lpBuffer,boost::winapi::DWORD_ nSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769180"></a>

## SetEnvironmentVariableA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 44 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetEnvironmentVariableA(boost::winapi::LPCSTR_ lpName,boost::winapi::LPCSTR_ lpValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769181"></a>

## GetEnvironmentStringsW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 50 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::LPWSTR_ BOOST_WINAPI_WINAPI_CC GetEnvironmentStringsW()
```

Реализация для этой записи пока не установлена.

<a id="sym-1769182"></a>

## FreeEnvironmentStringsW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 51 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FreeEnvironmentStringsW(boost::winapi::LPWSTR_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769183"></a>

## GetEnvironmentVariableW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 53 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetEnvironmentVariableW(boost::winapi::LPCWSTR_ lpName,boost::winapi::LPWSTR_ lpBuffer,boost::winapi::DWORD_ nSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769184"></a>

## SetEnvironmentVariableW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 59 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetEnvironmentVariableW(boost::winapi::LPCWSTR_ lpName,boost::winapi::LPCWSTR_ lpValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769185"></a>

## boost::winapi::get_environment_strings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 82 · prototype

```
Char * boost::winapi::get_environment_strings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1769186"></a>

## boost::winapi::get_environment_strings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 87 · function

```
BOOST_FORCEINLINE char * boost::winapi::get_environment_strings()
```

Возвращает результат GetEnvironmentStrings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GetEnvironmentStrings()
```

<a id="sym-1769187"></a>

## boost::winapi::free_environment_strings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 92 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::free_environment_strings(LPSTR_ p)
```

Возвращает результат FreeEnvironmentStringsA с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FreeEnvironmentStringsA(p)
```

<a id="sym-1769188"></a>

## boost::winapi::get_environment_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 97 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::get_environment_variable(LPCSTR_ name,LPSTR_ buffer,DWORD_ size)
```

Возвращает результат GetEnvironmentVariableA с аргументами name, buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает GetEnvironmentVariableA(name, buffer, size)
```

<a id="sym-1769189"></a>

## boost::winapi::set_environment_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 102 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::set_environment_variable(LPCSTR_ name,LPCSTR_ value)
```

Возвращает результат SetEnvironmentVariableA с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает SetEnvironmentVariableA(name, value)
```

<a id="sym-1769190"></a>

## boost::winapi::get_environment_strings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 110 · function

```
BOOST_FORCEINLINE wchar_t * boost::winapi::get_environment_strings()
```

Возвращает результат GetEnvironmentStringsW без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает GetEnvironmentStringsW()
```

<a id="sym-1769191"></a>

## boost::winapi::free_environment_strings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 115 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::free_environment_strings(LPWSTR_ p)
```

Возвращает результат FreeEnvironmentStringsW с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FreeEnvironmentStringsW(p)
```

<a id="sym-1769192"></a>

## boost::winapi::get_environment_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 120 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::get_environment_variable(LPCWSTR_ name,LPWSTR_ buffer,DWORD_ size)
```

Возвращает результат GetEnvironmentVariableW с аргументами name, buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает GetEnvironmentVariableW(name, buffer, size)
```

<a id="sym-1769193"></a>

## boost::winapi::set_environment_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/environment.hpp, строка 125 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::set_environment_variable(LPCWSTR_ name,LPCWSTR_ value)
```

Возвращает результат SetEnvironmentVariableW с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает SetEnvironmentVariableW(name, value)
```

<a id="sym-1769194"></a>

## FormatMessageA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/error_handling.hpp, строка 26 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC FormatMessageA(boost::winapi::DWORD_ dwFlags,boost::winapi::LPCVOID_ lpSource,boost::winapi::DWORD_ dwMessageId,boost::winapi::DWORD_ dwLanguageId,boost::winapi::LPSTR_ lpBuffer,boost::winapi::DWORD_ nSize,va_list * Arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769195"></a>

## FormatMessageW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/error_handling.hpp, строка 37 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC FormatMessageW(boost::winapi::DWORD_ dwFlags,boost::winapi::LPCVOID_ lpSource,boost::winapi::DWORD_ dwMessageId,boost::winapi::DWORD_ dwLanguageId,boost::winapi::LPWSTR_ lpBuffer,boost::winapi::DWORD_ nSize,va_list * Arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769196"></a>

## SetErrorMode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/error_handling.hpp, строка 48 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::UINT_ BOOST_WINAPI_WINAPI_CC SetErrorMode(boost::winapi::UINT_ uMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769197"></a>

## boost::winapi::MAKELANGID_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/error_handling.hpp, строка 74 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR WORD_ boost::winapi::MAKELANGID_(WORD_ p,WORD_ s)
```

Границы Ctags · строки 74–77

```
76 Возвращает static_cast< WORD_ >(MAKELANGID(p, s))
```

<a id="sym-1769198"></a>

## boost::winapi::format_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/error_handling.hpp, строка 126 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::format_message(DWORD_ dwFlags,LPCVOID_ lpSource,DWORD_ dwMessageId,DWORD_ dwLanguageId,LPSTR_ lpBuffer,DWORD_ nSize,va_list * Arguments)
```

AST · строки 126–136

```
135 Возвращает ::FormatMessageA(dwFlags, lpSource, dwMessageId, dwLanguageId, lpBuffer, nSize, Arguments)
```

<a id="sym-1769199"></a>

## boost::winapi::format_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/error_handling.hpp, строка 139 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::format_message(DWORD_ dwFlags,LPCVOID_ lpSource,DWORD_ dwMessageId,DWORD_ dwLanguageId,LPWSTR_ lpBuffer,DWORD_ nSize,va_list * Arguments)
```

AST · строки 139–149

```
148 Возвращает ::FormatMessageW(dwFlags, lpSource, dwMessageId, dwLanguageId, lpBuffer, nSize, Arguments)
```

<a id="sym-1769200"></a>

## CreateEventA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 23 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateEventA(::_SECURITY_ATTRIBUTES * lpEventAttributes,boost::winapi::BOOL_ bManualReset,boost::winapi::BOOL_ bInitialState,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769201"></a>

## CreateEventW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 31 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateEventW(::_SECURITY_ATTRIBUTES * lpEventAttributes,boost::winapi::BOOL_ bManualReset,boost::winapi::BOOL_ bInitialState,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769202"></a>

## CreateEventExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 44 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateEventExA(::_SECURITY_ATTRIBUTES * lpEventAttributes,boost::winapi::LPCSTR_ lpName,boost::winapi::DWORD_ dwFlags,boost::winapi::DWORD_ dwDesiredAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769203"></a>

## OpenEventA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 52 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenEventA(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769204"></a>

## CreateEventExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 60 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateEventExW(::_SECURITY_ATTRIBUTES * lpEventAttributes,boost::winapi::LPCWSTR_ lpName,boost::winapi::DWORD_ dwFlags,boost::winapi::DWORD_ dwDesiredAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769205"></a>

## OpenEventW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 68 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenEventW(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769206"></a>

## SetEvent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 76 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetEvent(boost::winapi::HANDLE_ hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769207"></a>

## ResetEvent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 79 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ResetEvent(boost::winapi::HANDLE_ hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769208"></a>

## boost::winapi::CreateEventA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 126 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateEventA(SECURITY_ATTRIBUTES_ * lpEventAttributes,BOOL_ bManualReset,BOOL_ bInitialState,LPCSTR_ lpName)
```

AST · строки 126–134

```
128 Ветка препроцессора — #if !BOOST_WINAPI_PARTITION_APP_SYSTEM && BOOST_USE_WINAPI_VERSION >= BOOST_WINAPI_VERSION_WIN6
129   Объявляет — const DWORD_ flags = (bManualReset ? create_event_manual_reset : 0u) | (bInitialState ? create_event_initial_set : 0u);
130   Возвращает ::CreateEventExA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpEventAttributes), lpName, flags, event_all_access)
131   Ветка препроцессора — #else
132     Возвращает ::CreateEventA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpEventAttributes), bManualReset, bInitialState, lpName)
```

<a id="sym-1769209"></a>

## boost::winapi::CreateEventExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 137 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateEventExA(SECURITY_ATTRIBUTES_ * lpEventAttributes,LPCSTR_ lpName,DWORD_ dwFlags,DWORD_ dwDesiredAccess)
```

AST · строки 137–140

```
139 Возвращает ::CreateEventExA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpEventAttributes), lpName, dwFlags, dwDesiredAccess)
```

<a id="sym-1769210"></a>

## boost::winapi::CreateEventW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 144 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateEventW(SECURITY_ATTRIBUTES_ * lpEventAttributes,BOOL_ bManualReset,BOOL_ bInitialState,LPCWSTR_ lpName)
```

AST · строки 144–152

```
146 Ветка препроцессора — #if !BOOST_WINAPI_PARTITION_APP_SYSTEM && BOOST_USE_WINAPI_VERSION >= BOOST_WINAPI_VERSION_WIN6
147   Объявляет — const DWORD_ flags = (bManualReset ? create_event_manual_reset : 0u) | (bInitialState ? create_event_initial_set : 0u);
148   Возвращает ::CreateEventExW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpEventAttributes), lpName, flags, event_all_access)
149   Ветка препроцессора — #else
150     Возвращает ::CreateEventW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpEventAttributes), bManualReset, bInitialState, lpName)
```

<a id="sym-1769211"></a>

## boost::winapi::CreateEventExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 155 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateEventExW(SECURITY_ATTRIBUTES_ * lpEventAttributes,LPCWSTR_ lpName,DWORD_ dwFlags,DWORD_ dwDesiredAccess)
```

AST · строки 155–158

```
157 Возвращает ::CreateEventExW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpEventAttributes), lpName, dwFlags, dwDesiredAccess)
```

<a id="sym-1769212"></a>

## boost::winapi::create_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 162 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_event(SECURITY_ATTRIBUTES_ * lpEventAttributes,BOOL_ bManualReset,BOOL_ bInitialState,LPCSTR_ lpName)
```

Возвращает результат winapi::CreateEventA с аргументами lpEventAttributes, bManualReset, bInitialState, lpName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает winapi::CreateEventA(lpEventAttributes, bManualReset, bInitialState, lpName)
```

<a id="sym-1769213"></a>

## boost::winapi::open_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 167 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_event(DWORD_ dwDesiredAccess,BOOL_ bInheritHandle,LPCSTR_ lpName)
```

AST · строки 167–170

```
169 Возвращает ::OpenEventA(dwDesiredAccess, bInheritHandle, lpName)
```

<a id="sym-1769214"></a>

## boost::winapi::create_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 173 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_event(SECURITY_ATTRIBUTES_ * lpEventAttributes,BOOL_ bManualReset,BOOL_ bInitialState,LPCWSTR_ lpName)
```

Возвращает результат winapi::CreateEventW с аргументами lpEventAttributes, bManualReset, bInitialState, lpName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает winapi::CreateEventW(lpEventAttributes, bManualReset, bInitialState, lpName)
```

<a id="sym-1769215"></a>

## boost::winapi::open_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 178 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_event(DWORD_ dwDesiredAccess,BOOL_ bInheritHandle,LPCWSTR_ lpName)
```

AST · строки 178–181

```
180 Возвращает ::OpenEventW(dwDesiredAccess, bInheritHandle, lpName)
```

<a id="sym-1769216"></a>

## boost::winapi::create_anonymous_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/event.hpp, строка 183 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_anonymous_event(SECURITY_ATTRIBUTES_ * lpEventAttributes,BOOL_ bManualReset,BOOL_ bInitialState)
```

Возвращает результат winapi::CreateEventW с аргументами lpEventAttributes, bManualReset, bInitialState, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает winapi::CreateEventW(lpEventAttributes, bManualReset, bInitialState, 0)
```

<a id="sym-1769217"></a>

## AreFileApisANSI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 52 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC AreFileApisANSI(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769218"></a>

## CreateFileA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 55 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateFileA(boost::winapi::LPCSTR_ lpFileName,boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::DWORD_ dwShareMode,::_SECURITY_ATTRIBUTES * lpSecurityAttributes,boost::winapi::DWORD_ dwCreationDisposition,boost::winapi::DWORD_ dwFlagsAndAttributes,boost::winapi::HANDLE_ hTemplateFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769219"></a>

## FindFirstFileA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 66 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC FindFirstFileA(boost::winapi::LPCSTR_ lpFileName,::_WIN32_FIND_DATAA * lpFindFileData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769220"></a>

## FindNextFileA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 69 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FindNextFileA(boost::winapi::HANDLE_ hFindFile,::_WIN32_FIND_DATAA * lpFindFileData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769221"></a>

## CreateFileW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 73 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateFileW(boost::winapi::LPCWSTR_ lpFileName,boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::DWORD_ dwShareMode,::_SECURITY_ATTRIBUTES * lpSecurityAttributes,boost::winapi::DWORD_ dwCreationDisposition,boost::winapi::DWORD_ dwFlagsAndAttributes,boost::winapi::HANDLE_ hTemplateFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769222"></a>

## FindFirstFileW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 84 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC FindFirstFileW(boost::winapi::LPCWSTR_ lpFileName,::_WIN32_FIND_DATAW * lpFindFileData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769223"></a>

## FindNextFileW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 87 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FindNextFileW(boost::winapi::HANDLE_ hFindFile,::_WIN32_FIND_DATAW * lpFindFileData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769224"></a>

## GetFileInformationByHandle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 91 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC GetFileInformationByHandle(boost::winapi::HANDLE_ hFile,::_BY_HANDLE_FILE_INFORMATION * lpFileInformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769225"></a>

## LockFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 96 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC LockFile(boost::winapi::HANDLE_ hFile,boost::winapi::DWORD_ dwFileOffsetLow,boost::winapi::DWORD_ dwFileOffsetHigh,boost::winapi::DWORD_ nNumberOfBytesToLockLow,boost::winapi::DWORD_ nNumberOfBytesToLockHigh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769226"></a>

## LockFileEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 104 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC LockFileEx(boost::winapi::HANDLE_ hFile,boost::winapi::DWORD_ dwFlags,boost::winapi::DWORD_ dwReserved,boost::winapi::DWORD_ nNumberOfBytesToLockLow,boost::winapi::DWORD_ nNumberOfBytesToLockHigh,::_OVERLAPPED * lpOverlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769227"></a>

## SetFileValidData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 114 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetFileValidData(boost::winapi::HANDLE_ hFile,boost::winapi::LONGLONG_ ValidDataLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769228"></a>

## UnlockFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 120 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC UnlockFile(boost::winapi::HANDLE_ hFile,boost::winapi::DWORD_ dwFileOffsetLow,boost::winapi::DWORD_ dwFileOffsetHigh,boost::winapi::DWORD_ nNumberOfBytesToUnlockLow,boost::winapi::DWORD_ nNumberOfBytesToUnlockHigh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769229"></a>

## UnlockFileEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 128 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC UnlockFileEx(boost::winapi::HANDLE_ hFile,boost::winapi::DWORD_ dwReserved,boost::winapi::DWORD_ nNumberOfBytesToUnlockLow,boost::winapi::DWORD_ nNumberOfBytesToUnlockHigh,::_OVERLAPPED * lpOverlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769230"></a>

## DeleteFileA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 139 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC DeleteFileA(boost::winapi::LPCSTR_ lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769231"></a>

## MoveFileExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 142 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC MoveFileExA(boost::winapi::LPCSTR_ lpExistingFileName,boost::winapi::LPCSTR_ lpNewFileName,boost::winapi::DWORD_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769232"></a>

## DeleteFileW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 149 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC DeleteFileW(boost::winapi::LPCWSTR_ lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769233"></a>

## FindClose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 152 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FindClose(boost::winapi::HANDLE_ hFindFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769234"></a>

## MoveFileExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 155 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC MoveFileExW(boost::winapi::LPCWSTR_ lpExistingFileName,boost::winapi::LPCWSTR_ lpNewFileName,boost::winapi::DWORD_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769235"></a>

## ReadFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 161 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ReadFile(boost::winapi::HANDLE_ hFile,boost::winapi::LPVOID_ lpBuffer,boost::winapi::DWORD_ nNumberOfBytesToRead,boost::winapi::LPDWORD_ lpNumberOfBytesRead,::_OVERLAPPED * lpOverlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769236"></a>

## SetEndOfFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 169 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetEndOfFile(boost::winapi::HANDLE_ hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769237"></a>

## WriteFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 172 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC WriteFile(boost::winapi::HANDLE_ hFile,boost::winapi::LPCVOID_ lpBuffer,boost::winapi::DWORD_ nNumberOfBytesToWrite,boost::winapi::LPDWORD_ lpNumberOfBytesWritten,::_OVERLAPPED * lpOverlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769238"></a>

## GetFileAttributesA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 183 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetFileAttributesA(boost::winapi::LPCSTR_ lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769239"></a>

## GetFileAttributesW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 187 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetFileAttributesW(boost::winapi::LPCWSTR_ lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769240"></a>

## GetFileSizeEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 190 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC GetFileSizeEx(boost::winapi::HANDLE_ hFile,::_LARGE_INTEGER * lpFileSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769241"></a>

## SetFilePointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 193 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC SetFilePointer(boost::winapi::HANDLE_ hFile,boost::winapi::LONG_ lpDistanceToMove,boost::winapi::PLONG_ lpDistanceToMoveHigh,boost::winapi::DWORD_ dwMoveMethod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769242"></a>

## boost::winapi::CreateFileA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 311 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateFileA(LPCSTR_ lpFileName,DWORD_ dwDesiredAccess,DWORD_ dwShareMode,SECURITY_ATTRIBUTES_ * lpSecurityAttributes,DWORD_ dwCreationDisposition,DWORD_ dwFlagsAndAttributes,HANDLE_ hTemplateFile)
```

AST · строки 311–328

```
320 Возвращает ::CreateFileA( lpFileName, dwDesiredAccess, dwShareMode, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSecurityAttributes), dwCreationDisposition, dwFlagsAndAttributes, hTemplateFile)
```

<a id="sym-1769243"></a>

## boost::winapi::create_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 330 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_file(LPCSTR_ lpFileName,DWORD_ dwDesiredAccess,DWORD_ dwShareMode,SECURITY_ATTRIBUTES_ * lpSecurityAttributes,DWORD_ dwCreationDisposition,DWORD_ dwFlagsAndAttributes,HANDLE_ hTemplateFile)
```

AST · строки 330–347

```
339 Возвращает ::CreateFileA( lpFileName, dwDesiredAccess, dwShareMode, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSecurityAttributes), dwCreationDisposition, dwFlagsAndAttributes, hTemplateFile)
```

<a id="sym-1769244"></a>

## boost::winapi::FindFirstFileA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 367 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::FindFirstFileA(LPCSTR_ lpFileName,WIN32_FIND_DATAA_ * lpFindFileData)
```

AST · строки 367–370

```
369 Возвращает ::FindFirstFileA(lpFileName, reinterpret_cast< ::_WIN32_FIND_DATAA* >(lpFindFileData))
```

<a id="sym-1769245"></a>

## boost::winapi::find_first_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 372 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::find_first_file(LPCSTR_ lpFileName,WIN32_FIND_DATAA_ * lpFindFileData)
```

AST · строки 372–375

```
374 Возвращает ::FindFirstFileA(lpFileName, reinterpret_cast< ::_WIN32_FIND_DATAA* >(lpFindFileData))
```

<a id="sym-1769246"></a>

## boost::winapi::FindNextFileA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 377 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::FindNextFileA(HANDLE_ hFindFile,WIN32_FIND_DATAA_ * lpFindFileData)
```

AST · строки 377–380

```
379 Возвращает ::FindNextFileA(hFindFile, reinterpret_cast< ::_WIN32_FIND_DATAA* >(lpFindFileData))
```

<a id="sym-1769247"></a>

## boost::winapi::find_next_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 382 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::find_next_file(HANDLE_ hFindFile,WIN32_FIND_DATAA_ * lpFindFileData)
```

AST · строки 382–385

```
384 Возвращает ::FindNextFileA(hFindFile, reinterpret_cast< ::_WIN32_FIND_DATAA* >(lpFindFileData))
```

<a id="sym-1769248"></a>

## boost::winapi::CreateFileW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 389 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateFileW(LPCWSTR_ lpFileName,DWORD_ dwDesiredAccess,DWORD_ dwShareMode,SECURITY_ATTRIBUTES_ * lpSecurityAttributes,DWORD_ dwCreationDisposition,DWORD_ dwFlagsAndAttributes,HANDLE_ hTemplateFile)
```

AST · строки 389–406

```
398 Возвращает ::CreateFileW( lpFileName, dwDesiredAccess, dwShareMode, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSecurityAttributes), dwCreationDisposition, dwFlagsAndAttributes, hTemplateFile)
```

<a id="sym-1769249"></a>

## boost::winapi::create_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 408 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_file(LPCWSTR_ lpFileName,DWORD_ dwDesiredAccess,DWORD_ dwShareMode,SECURITY_ATTRIBUTES_ * lpSecurityAttributes,DWORD_ dwCreationDisposition,DWORD_ dwFlagsAndAttributes,HANDLE_ hTemplateFile)
```

AST · строки 408–425

```
417 Возвращает ::CreateFileW( lpFileName, dwDesiredAccess, dwShareMode, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSecurityAttributes), dwCreationDisposition, dwFlagsAndAttributes, hTemplateFile)
```

<a id="sym-1769250"></a>

## boost::winapi::FindFirstFileW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 458 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::FindFirstFileW(LPCWSTR_ lpFileName,WIN32_FIND_DATAW_ * lpFindFileData)
```

AST · строки 458–461

```
460 Возвращает ::FindFirstFileW(lpFileName, reinterpret_cast< ::_WIN32_FIND_DATAW* >(lpFindFileData))
```

<a id="sym-1769251"></a>

## boost::winapi::find_first_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 463 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::find_first_file(LPCWSTR_ lpFileName,WIN32_FIND_DATAW_ * lpFindFileData)
```

AST · строки 463–466

```
465 Возвращает ::FindFirstFileW(lpFileName, reinterpret_cast< ::_WIN32_FIND_DATAW* >(lpFindFileData))
```

<a id="sym-1769252"></a>

## boost::winapi::FindNextFileW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 468 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::FindNextFileW(HANDLE_ hFindFile,WIN32_FIND_DATAW_ * lpFindFileData)
```

AST · строки 468–471

```
470 Возвращает ::FindNextFileW(hFindFile, reinterpret_cast< ::_WIN32_FIND_DATAW* >(lpFindFileData))
```

<a id="sym-1769253"></a>

## boost::winapi::find_next_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 473 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::find_next_file(HANDLE_ hFindFile,WIN32_FIND_DATAW_ * lpFindFileData)
```

AST · строки 473–476

```
475 Возвращает ::FindNextFileW(hFindFile, reinterpret_cast< ::_WIN32_FIND_DATAW* >(lpFindFileData))
```

<a id="sym-1769254"></a>

## boost::winapi::GetFileInformationByHandle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 478 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::GetFileInformationByHandle(HANDLE_ h,BY_HANDLE_FILE_INFORMATION_ * info)
```

AST · строки 478–481

```
480 Возвращает ::GetFileInformationByHandle(h, reinterpret_cast< ::_BY_HANDLE_FILE_INFORMATION* >(info))
```

<a id="sym-1769255"></a>

## boost::winapi::LockFileEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 485 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::LockFileEx(HANDLE_ hFile,DWORD_ dwFlags,DWORD_ dwReserved,DWORD_ nNumberOfBytesToLockLow,DWORD_ nNumberOfBytesToLockHigh,OVERLAPPED_ * lpOverlapped)
```

AST · строки 485–494

```
493 Возвращает ::LockFileEx(hFile, dwFlags, dwReserved, nNumberOfBytesToLockLow, nNumberOfBytesToLockHigh, reinterpret_cast< ::_OVERLAPPED* >(lpOverlapped))
```

<a id="sym-1769256"></a>

## boost::winapi::UnlockFileEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 502 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::UnlockFileEx(HANDLE_ hFile,DWORD_ dwReserved,DWORD_ nNumberOfBytesToUnlockLow,DWORD_ nNumberOfBytesToUnlockHigh,OVERLAPPED_ * lpOverlapped)
```

AST · строки 502–510

```
509 Возвращает ::UnlockFileEx(hFile, dwReserved, nNumberOfBytesToUnlockLow, nNumberOfBytesToUnlockHigh, reinterpret_cast< ::_OVERLAPPED* >(lpOverlapped))
```

<a id="sym-1769257"></a>

## boost::winapi::delete_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 517 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::delete_file(LPCSTR_ lpFileName)
```

AST · строки 517–520

```
519 Возвращает ::DeleteFileA(lpFileName)
```

<a id="sym-1769258"></a>

## boost::winapi::move_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 524 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::move_file(LPCSTR_ lpExistingFileName,LPCSTR_ lpNewFileName,DWORD_ dwFlags)
```

AST · строки 524–527

```
526 Возвращает ::MoveFileExA(lpExistingFileName, lpNewFileName, dwFlags)
```

<a id="sym-1769259"></a>

## boost::winapi::delete_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 532 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::delete_file(LPCWSTR_ lpFileName)
```

AST · строки 532–535

```
534 Возвращает ::DeleteFileW(lpFileName)
```

<a id="sym-1769260"></a>

## boost::winapi::move_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 540 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::move_file(LPCWSTR_ lpExistingFileName,LPCWSTR_ lpNewFileName,DWORD_ dwFlags)
```

AST · строки 540–543

```
542 Возвращает ::MoveFileExW(lpExistingFileName, lpNewFileName, dwFlags)
```

<a id="sym-1769261"></a>

## boost::winapi::ReadFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 545 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::ReadFile(HANDLE_ hFile,LPVOID_ lpBuffer,DWORD_ nNumberOfBytesToWrite,LPDWORD_ lpNumberOfBytesWritten,OVERLAPPED_ * lpOverlapped)
```

AST · строки 545–553

```
552 Возвращает ::ReadFile(hFile, lpBuffer, nNumberOfBytesToWrite, lpNumberOfBytesWritten, reinterpret_cast< ::_OVERLAPPED* >(lpOverlapped))
```

<a id="sym-1769262"></a>

## boost::winapi::WriteFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 557 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::WriteFile(HANDLE_ hFile,LPCVOID_ lpBuffer,DWORD_ nNumberOfBytesToWrite,LPDWORD_ lpNumberOfBytesWritten,OVERLAPPED_ * lpOverlapped)
```

AST · строки 557–565

```
564 Возвращает ::WriteFile(hFile, lpBuffer, nNumberOfBytesToWrite, lpNumberOfBytesWritten, reinterpret_cast< ::_OVERLAPPED* >(lpOverlapped))
```

<a id="sym-1769263"></a>

## boost::winapi::get_file_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 572 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::get_file_attributes(LPCSTR_ lpFileName)
```

AST · строки 572–575

```
574 Возвращает ::GetFileAttributesA(lpFileName)
```

<a id="sym-1769264"></a>

## boost::winapi::get_file_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 579 · function

```
BOOST_FORCEINLINE DWORD_ boost::winapi::get_file_attributes(LPCWSTR_ lpFileName)
```

AST · строки 579–582

```
581 Возвращает ::GetFileAttributesW(lpFileName)
```

<a id="sym-1769265"></a>

## boost::winapi::GetFileSizeEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_management.hpp, строка 584 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::GetFileSizeEx(HANDLE_ hFile,LARGE_INTEGER_ * lpFileSize)
```

AST · строки 584–587

```
586 Возвращает ::GetFileSizeEx(hFile, reinterpret_cast< ::_LARGE_INTEGER* >(lpFileSize))
```

<a id="sym-1769266"></a>

## CreateFileMappingA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 38 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateFileMappingA(boost::winapi::HANDLE_ hFile,::_SECURITY_ATTRIBUTES * lpFileMappingAttributes,boost::winapi::DWORD_ flProtect,boost::winapi::DWORD_ dwMaximumSizeHigh,boost::winapi::DWORD_ dwMaximumSizeLow,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769267"></a>

## OpenFileMappingA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 47 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenFileMappingA(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769268"></a>

## CreateFileMappingW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 56 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateFileMappingW(boost::winapi::HANDLE_ hFile,::_SECURITY_ATTRIBUTES * lpFileMappingAttributes,boost::winapi::DWORD_ flProtect,boost::winapi::DWORD_ dwMaximumSizeHigh,boost::winapi::DWORD_ dwMaximumSizeLow,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769269"></a>

## MapViewOfFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 65 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::LPVOID_ BOOST_WINAPI_WINAPI_CC MapViewOfFile(boost::winapi::HANDLE_ hFileMappingObject,boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::DWORD_ dwFileOffsetHigh,boost::winapi::DWORD_ dwFileOffsetLow,boost::winapi::SIZE_T_ dwNumberOfBytesToMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769270"></a>

## MapViewOfFileEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 73 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::LPVOID_ BOOST_WINAPI_WINAPI_CC MapViewOfFileEx(boost::winapi::HANDLE_ hFileMappingObject,boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::DWORD_ dwFileOffsetHigh,boost::winapi::DWORD_ dwFileOffsetLow,boost::winapi::SIZE_T_ dwNumberOfBytesToMap,boost::winapi::LPVOID_ lpBaseAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769271"></a>

## OpenFileMappingW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 82 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenFileMappingW(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769272"></a>

## FlushViewOfFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 90 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FlushViewOfFile(boost::winapi::LPCVOID_ lpBaseAddress,boost::winapi::SIZE_T_ dwNumberOfBytesToFlush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769273"></a>

## UnmapViewOfFile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 95 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC UnmapViewOfFile(boost::winapi::LPCVOID_ lpBaseAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769274"></a>

## boost::winapi::CreateFileMappingA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 164 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateFileMappingA(HANDLE_ hFile,SECURITY_ATTRIBUTES_ * lpFileMappingAttributes,DWORD_ flProtect,DWORD_ dwMaximumSizeHigh,DWORD_ dwMaximumSizeLow,LPCSTR_ lpName)
```

AST · строки 164–179

```
172 Возвращает ::CreateFileMappingA( hFile, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpFileMappingAttributes), flProtect, dwMaximumSizeHigh, dwMaximumSizeLow, lpName)
```

<a id="sym-1769275"></a>

## boost::winapi::create_file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 181 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_file_mapping(HANDLE_ hFile,SECURITY_ATTRIBUTES_ * lpFileMappingAttributes,DWORD_ flProtect,DWORD_ dwMaximumSizeHigh,DWORD_ dwMaximumSizeLow,LPCSTR_ lpName)
```

AST · строки 181–196

```
189 Возвращает ::CreateFileMappingA( hFile, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpFileMappingAttributes), flProtect, dwMaximumSizeHigh, dwMaximumSizeLow, lpName)
```

<a id="sym-1769276"></a>

## boost::winapi::open_file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 200 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_file_mapping(DWORD_ dwDesiredAccess,BOOL_ bInheritHandle,LPCSTR_ lpName)
```

AST · строки 200–203

```
202 Возвращает ::OpenFileMappingA(dwDesiredAccess, bInheritHandle, lpName)
```

<a id="sym-1769277"></a>

## boost::winapi::CreateFileMappingW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 208 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateFileMappingW(HANDLE_ hFile,SECURITY_ATTRIBUTES_ * lpFileMappingAttributes,DWORD_ flProtect,DWORD_ dwMaximumSizeHigh,DWORD_ dwMaximumSizeLow,LPCWSTR_ lpName)
```

AST · строки 208–223

```
216 Возвращает ::CreateFileMappingW( hFile, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpFileMappingAttributes), flProtect, dwMaximumSizeHigh, dwMaximumSizeLow, lpName)
```

<a id="sym-1769278"></a>

## boost::winapi::create_file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 225 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_file_mapping(HANDLE_ hFile,SECURITY_ATTRIBUTES_ * lpFileMappingAttributes,DWORD_ flProtect,DWORD_ dwMaximumSizeHigh,DWORD_ dwMaximumSizeLow,LPCWSTR_ lpName)
```

AST · строки 225–240

```
233 Возвращает ::CreateFileMappingW( hFile, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpFileMappingAttributes), flProtect, dwMaximumSizeHigh, dwMaximumSizeLow, lpName)
```

<a id="sym-1769279"></a>

## boost::winapi::open_file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/file_mapping.hpp, строка 246 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_file_mapping(DWORD_ dwDesiredAccess,BOOL_ bInheritHandle,LPCWSTR_ lpName)
```

AST · строки 246–249

```
248 Возвращает ::OpenFileMappingW(dwDesiredAccess, bInheritHandle, lpName)
```

<a id="sym-1769280"></a>

## GetCurrentProcess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_current_process.hpp, строка 22 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC GetCurrentProcess(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769281"></a>

## GetCurrentProcessId

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_current_process_id.hpp, строка 21 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetCurrentProcessId(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769282"></a>

## GetCurrentThread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_current_thread.hpp, строка 22 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC GetCurrentThread(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769283"></a>

## GetCurrentThreadId

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_current_thread_id.hpp, строка 22 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetCurrentThreadId(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769284"></a>

## GetLastError

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_last_error.hpp, строка 21 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetLastError(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769285"></a>

## GetProcAddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_proc_address.hpp, строка 37 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::FARPROC_ BOOST_WINAPI_WINAPI_CC GetProcAddress(boost::winapi::HMODULE_ hModule,boost::winapi::LPCSTR_ lpProcName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769286"></a>

## boost::winapi::get_proc_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_proc_address.hpp, строка 66 · function

```
BOOST_FORCEINLINE FARPROC_ boost::winapi::get_proc_address(HMODULE_ hModule,LPCSTR_ lpProcName)
```

AST · строки 66–73

```
68 Ветка препроцессора — #if !defined(UNDER_CE)
69   Возвращает ::GetProcAddress(hModule, lpProcName)
70   Ветка препроцессора — #else
71     Возвращает ::GetProcAddressA(hModule, lpProcName)
```

<a id="sym-1769287"></a>

## boost::winapi::get_proc_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_proc_address.hpp, строка 76 · function

```
BOOST_FORCEINLINE FuncPtr boost::winapi::get_proc_address(HMODULE_ hModule,LPCSTR_ lpProcName)
```

AST · строки 76–86

```
78 Ветка препроцессора — #if defined(BOOST_GCC) && BOOST_GCC >= 80000
79   Операция — #pragma GCC diagnostic push
80   Операция — #pragma GCC diagnostic ignored "-Wcast-function-type"
82 Возвращает reinterpret_cast< FuncPtr >(boost::winapi::get_proc_address(hModule, lpProcName))
83 Ветка препроцессора — #if defined(BOOST_GCC) && BOOST_GCC >= 80000
84   Операция — #pragma GCC diagnostic pop
```

<a id="sym-1769288"></a>

## GetProcessTimes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_process_times.hpp, строка 29 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC GetProcessTimes(boost::winapi::HANDLE_ hProcess,::_FILETIME * lpCreationTime,::_FILETIME * lpExitTime,::_FILETIME * lpKernelTime,::_FILETIME * lpUserTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769289"></a>

## boost::winapi::GetProcessTimes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_process_times.hpp, строка 41 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::GetProcessTimes(HANDLE_ hProcess,LPFILETIME_ lpCreationTime,LPFILETIME_ lpExitTime,LPFILETIME_ lpKernelTime,LPFILETIME_ lpUserTime)
```

AST · строки 41–54

```
48 Возвращает ::GetProcessTimes( hProcess, reinterpret_cast< ::_FILETIME* >(lpCreationTime), reinterpret_cast< ::_FILETIME* >(lpExitTime), reinterpret_cast< ::_FILETIME* >(lpKernelTime), reinterpret_cast< ::_FILETIME* >(lpUserTime))
```

<a id="sym-1769290"></a>

## GetSystemDirectoryA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_system_directory.hpp, строка 25 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::UINT_ BOOST_WINAPI_WINAPI_CC GetSystemDirectoryA(boost::winapi::LPSTR_ lpBuffer,boost::winapi::UINT_ uSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769291"></a>

## GetSystemDirectoryW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_system_directory.hpp, строка 31 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::UINT_ BOOST_WINAPI_WINAPI_CC GetSystemDirectoryW(boost::winapi::LPWSTR_ lpBuffer,boost::winapi::UINT_ uSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769292"></a>

## boost::winapi::get_system_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_system_directory.hpp, строка 46 · function

```
BOOST_FORCEINLINE UINT_ boost::winapi::get_system_directory(LPSTR_ lpBuffer,UINT_ uSize)
```

AST · строки 46–49

```
48 Возвращает ::GetSystemDirectoryA(lpBuffer, uSize)
```

<a id="sym-1769293"></a>

## boost::winapi::get_system_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_system_directory.hpp, строка 52 · function

```
BOOST_FORCEINLINE UINT_ boost::winapi::get_system_directory(LPWSTR_ lpBuffer,UINT_ uSize)
```

AST · строки 52–55

```
54 Возвращает ::GetSystemDirectoryW(lpBuffer, uSize)
```

<a id="sym-1769294"></a>

## GetThreadTimes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_thread_times.hpp, строка 26 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC GetThreadTimes(boost::winapi::HANDLE_ hThread,::_FILETIME * lpCreationTime,::_FILETIME * lpExitTime,::_FILETIME * lpKernelTime,::_FILETIME * lpUserTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769295"></a>

## boost::winapi::GetThreadTimes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/get_thread_times.hpp, строка 38 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::GetThreadTimes(HANDLE_ hThread,LPFILETIME_ lpCreationTime,LPFILETIME_ lpExitTime,LPFILETIME_ lpKernelTime,LPFILETIME_ lpUserTime)
```

AST · строки 38–51

```
45 Возвращает ::GetThreadTimes( hThread, reinterpret_cast< ::_FILETIME* >(lpCreationTime), reinterpret_cast< ::_FILETIME* >(lpExitTime), reinterpret_cast< ::_FILETIME* >(lpKernelTime), reinterpret_cast< ::_FILETIME* >(lpUserTime))
```

<a id="sym-1769296"></a>

## GetHandleInformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/handle_info.hpp, строка 25 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC GetHandleInformation(boost::winapi::HANDLE_ hObject,boost::winapi::LPDWORD_ lpdwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769297"></a>

## SetHandleInformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/handle_info.hpp, строка 30 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetHandleInformation(boost::winapi::HANDLE_ hObject,boost::winapi::DWORD_ dwMask,boost::winapi::DWORD_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769298"></a>

## CloseHandle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/handles.hpp, строка 22 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CloseHandle(boost::winapi::HANDLE_ handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769299"></a>

## DuplicateHandle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/handles.hpp, строка 25 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC DuplicateHandle(boost::winapi::HANDLE_ hSourceProcessHandle,boost::winapi::HANDLE_ hSourceHandle,boost::winapi::HANDLE_ hTargetProcessHandle,boost::winapi::HANDLE_ * lpTargetHandle,boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::DWORD_ dwOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769300"></a>

## CompareObjectHandles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/handles.hpp, строка 36 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CompareObjectHandles(boost::winapi::HANDLE_ hFirstObjectHandle,boost::winapi::HANDLE_ hSecondObjectHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769301"></a>

## GetProcessHeaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/heap_memory.hpp, строка 25 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetProcessHeaps(boost::winapi::DWORD_ NumberOfHeaps,boost::winapi::PHANDLE_ ProcessHeaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769302"></a>

## GetProcessHeap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/heap_memory.hpp, строка 29 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC GetProcessHeap(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769303"></a>

## HeapAlloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/heap_memory.hpp, строка 32 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::LPVOID_ BOOST_WINAPI_WINAPI_CC HeapAlloc(boost::winapi::HANDLE_ hHeap,boost::winapi::DWORD_ dwFlags,boost::winapi::SIZE_T_ dwBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769304"></a>

## HeapFree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/heap_memory.hpp, строка 38 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC HeapFree(boost::winapi::HANDLE_ hHeap,boost::winapi::DWORD_ dwFlags,boost::winapi::LPVOID_ lpMem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769305"></a>

## HeapReAlloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/heap_memory.hpp, строка 44 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::LPVOID_ BOOST_WINAPI_WINAPI_CC HeapReAlloc(boost::winapi::HANDLE_ hHeap,boost::winapi::DWORD_ dwFlags,boost::winapi::LPVOID_ lpMem,boost::winapi::SIZE_T_ dwBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769306"></a>

## HeapCreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/heap_memory.hpp, строка 52 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC HeapCreate(boost::winapi::DWORD_ flOptions,boost::winapi::SIZE_T_ dwInitialSize,boost::winapi::SIZE_T_ dwMaximumSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769307"></a>

## HeapDestroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/heap_memory.hpp, строка 58 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC HeapDestroy(boost::winapi::HANDLE_ hHeap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769308"></a>

## InitOnceInitialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/init_once.hpp, строка 38 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC InitOnceInitialize(::_RTL_RUN_ONCE * InitOnce)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769309"></a>

## InitOnceExecuteOnce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/init_once.hpp, строка 41 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC InitOnceExecuteOnce(::_RTL_RUN_ONCE * InitOnce,::PINIT_ONCE_FN InitFn,boost::winapi::PVOID_ Parameter,boost::winapi::LPVOID_ * Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769310"></a>

## InitOnceBeginInitialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/init_once.hpp, строка 48 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC InitOnceBeginInitialize(::_RTL_RUN_ONCE * lpInitOnce,boost::winapi::DWORD_ dwFlags,boost::winapi::PBOOL_ fPending,boost::winapi::LPVOID_ * lpContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769311"></a>

## InitOnceComplete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/init_once.hpp, строка 55 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC InitOnceComplete(::_RTL_RUN_ONCE * lpInitOnce,boost::winapi::DWORD_ dwFlags,boost::winapi::LPVOID_ lpContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769312"></a>

## boost::winapi::InitOnceInitialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/init_once.hpp, строка 73 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::InitOnceInitialize(PINIT_ONCE_ lpInitOnce)
```

AST · строки 73–76

```
75 Вызывает ::InitOnceInitialize(reinterpret_cast< ::_RTL_RUN_ONCE* >(lpInitOnce))
```

<a id="sym-1769313"></a>

## boost::winapi::InitOnceExecuteOnce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/init_once.hpp, строка 78 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::InitOnceExecuteOnce(PINIT_ONCE_ lpInitOnce,PINIT_ONCE_FN_ InitFn,PVOID_ Parameter,LPVOID_ * Context)
```

AST · строки 78–81

```
80 Возвращает ::InitOnceExecuteOnce(reinterpret_cast< ::_RTL_RUN_ONCE* >(lpInitOnce), reinterpret_cast< ::PINIT_ONCE_FN >(InitFn), Parameter, Context)
```

<a id="sym-1769314"></a>

## boost::winapi::InitOnceBeginInitialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/init_once.hpp, строка 83 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::InitOnceBeginInitialize(PINIT_ONCE_ lpInitOnce,DWORD_ dwFlags,PBOOL_ fPending,LPVOID_ * lpContext)
```

AST · строки 83–86

```
85 Возвращает ::InitOnceBeginInitialize(reinterpret_cast< ::_RTL_RUN_ONCE* >(lpInitOnce), dwFlags, fPending, lpContext)
```

<a id="sym-1769315"></a>

## boost::winapi::InitOnceComplete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/init_once.hpp, строка 88 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::InitOnceComplete(PINIT_ONCE_ lpInitOnce,DWORD_ dwFlags,LPVOID_ lpContext)
```

AST · строки 88–91

```
90 Возвращает ::InitOnceComplete(reinterpret_cast< ::_RTL_RUN_ONCE* >(lpInitOnce), dwFlags, lpContext)
```

<a id="sym-1769316"></a>

## CreateJobObjectA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 27 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateJobObjectA(::_SECURITY_ATTRIBUTES * lpJobAttributes,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769317"></a>

## CreateJobObjectW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 34 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateJobObjectW(::_SECURITY_ATTRIBUTES * lpJobAttributes,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769318"></a>

## AssignProcessToJobObject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 38 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC AssignProcessToJobObject(boost::winapi::HANDLE_ hJob,boost::winapi::HANDLE_ hProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769319"></a>

## IsProcessInJob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 43 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC IsProcessInJob(boost::winapi::HANDLE_ ProcessHandle,boost::winapi::HANDLE_ JobHandle,boost::winapi::PBOOL_ Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769320"></a>

## TerminateJobObject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 49 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC TerminateJobObject(boost::winapi::HANDLE_ hJob,boost::winapi::UINT_ uExitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769321"></a>

## OpenJobObjectA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 61 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenJobObjectA(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandles,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769322"></a>

## OpenJobObjectW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 69 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenJobObjectW(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandles,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769323"></a>

## boost::winapi::CreateJobObjectA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 99 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateJobObjectA(LPSECURITY_ATTRIBUTES_ lpJobAttributes,LPCSTR_ lpName)
```

AST · строки 99–102

```
101 Возвращает ::CreateJobObjectA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpJobAttributes), lpName)
```

<a id="sym-1769324"></a>

## boost::winapi::create_job_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 104 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_job_object(LPSECURITY_ATTRIBUTES_ lpJobAttributes,LPCSTR_ lpName)
```

AST · строки 104–107

```
106 Возвращает ::CreateJobObjectA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpJobAttributes), lpName)
```

<a id="sym-1769325"></a>

## boost::winapi::open_job_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 111 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_job_object(DWORD_ dwDesiredAccess,BOOL_ bInheritHandles,LPCSTR_ lpName)
```

AST · строки 111–114

```
113 Возвращает ::OpenJobObjectA(dwDesiredAccess, bInheritHandles, lpName)
```

<a id="sym-1769326"></a>

## boost::winapi::CreateJobObjectW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 120 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateJobObjectW(LPSECURITY_ATTRIBUTES_ lpJobAttributes,LPCWSTR_ lpName)
```

AST · строки 120–123

```
122 Возвращает ::CreateJobObjectW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpJobAttributes), lpName)
```

<a id="sym-1769327"></a>

## boost::winapi::create_job_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 125 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_job_object(LPSECURITY_ATTRIBUTES_ lpJobAttributes,LPCWSTR_ lpName)
```

AST · строки 125–128

```
127 Возвращает ::CreateJobObjectW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpJobAttributes), lpName)
```

<a id="sym-1769328"></a>

## boost::winapi::open_job_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/jobs.hpp, строка 130 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_job_object(DWORD_ dwDesiredAccess,BOOL_ bInheritHandles,LPCWSTR_ lpName)
```

AST · строки 130–133

```
132 Возвращает ::OpenJobObjectW(dwDesiredAccess, bInheritHandles, lpName)
```

<a id="sym-1769329"></a>

## LocalAlloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/local_memory.hpp, строка 31 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HLOCAL_ BOOST_WINAPI_WINAPI_CC LocalAlloc(boost::winapi::UINT_ uFlags,boost::winapi::UINT_ uBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769330"></a>

## LocalReAlloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/local_memory.hpp, строка 36 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HLOCAL_ BOOST_WINAPI_WINAPI_CC LocalReAlloc(boost::winapi::HLOCAL_ hMem,boost::winapi::UINT_ uBytes,boost::winapi::UINT_ uFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769331"></a>

## LocalFree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/local_memory.hpp, строка 53 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HLOCAL_ BOOST_WINAPI_WINAPI_CC LocalFree(boost::winapi::HLOCAL_ hMem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769332"></a>

## CreateMutexA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 23 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateMutexA(::_SECURITY_ATTRIBUTES * lpMutexAttributes,boost::winapi::BOOL_ bInitialOwner,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769333"></a>

## CreateMutexW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 30 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateMutexW(::_SECURITY_ATTRIBUTES * lpMutexAttributes,boost::winapi::BOOL_ bInitialOwner,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769334"></a>

## CreateMutexExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 42 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateMutexExA(::_SECURITY_ATTRIBUTES * lpMutexAttributes,boost::winapi::LPCSTR_ lpName,boost::winapi::DWORD_ dwFlags,boost::winapi::DWORD_ dwDesiredAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769335"></a>

## OpenMutexA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 50 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenMutexA(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769336"></a>

## CreateMutexExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 58 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateMutexExW(::_SECURITY_ATTRIBUTES * lpMutexAttributes,boost::winapi::LPCWSTR_ lpName,boost::winapi::DWORD_ dwFlags,boost::winapi::DWORD_ dwDesiredAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769337"></a>

## OpenMutexW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 66 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenMutexW(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769338"></a>

## ReleaseMutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 72 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ReleaseMutex(boost::winapi::HANDLE_ hMutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769339"></a>

## boost::winapi::CreateMutexA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 110 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateMutexA(SECURITY_ATTRIBUTES_ * lpMutexAttributes,BOOL_ bInitialOwner,LPCSTR_ lpName)
```

AST · строки 110–118

```
112 Ветка препроцессора — #if !BOOST_WINAPI_PARTITION_APP_SYSTEM && BOOST_USE_WINAPI_VERSION >= BOOST_WINAPI_VERSION_WIN6
113   Объявляет — const DWORD_ flags = bInitialOwner ? create_mutex_initial_owner : 0u;
114   Возвращает ::CreateMutexExA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpMutexAttributes), lpName, flags, mutex_all_access)
115   Ветка препроцессора — #else
116     Возвращает ::CreateMutexA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpMutexAttributes), bInitialOwner, lpName)
```

<a id="sym-1769340"></a>

## boost::winapi::CreateMutexExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 121 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateMutexExA(SECURITY_ATTRIBUTES_ * lpMutexAttributes,LPCSTR_ lpName,DWORD_ dwFlags,DWORD_ dwDesiredAccess)
```

AST · строки 121–128

```
127 Возвращает ::CreateMutexExA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpMutexAttributes), lpName, dwFlags, dwDesiredAccess)
```

<a id="sym-1769341"></a>

## boost::winapi::CreateMutexW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 132 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateMutexW(SECURITY_ATTRIBUTES_ * lpMutexAttributes,BOOL_ bInitialOwner,LPCWSTR_ lpName)
```

AST · строки 132–140

```
134 Ветка препроцессора — #if !BOOST_WINAPI_PARTITION_APP_SYSTEM && BOOST_USE_WINAPI_VERSION >= BOOST_WINAPI_VERSION_WIN6
135   Объявляет — const DWORD_ flags = bInitialOwner ? create_mutex_initial_owner : 0u;
136   Возвращает ::CreateMutexExW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpMutexAttributes), lpName, flags, mutex_all_access)
137   Ветка препроцессора — #else
138     Возвращает ::CreateMutexW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpMutexAttributes), bInitialOwner, lpName)
```

<a id="sym-1769342"></a>

## boost::winapi::CreateMutexExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 143 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateMutexExW(SECURITY_ATTRIBUTES_ * lpMutexAttributes,LPCWSTR_ lpName,DWORD_ dwFlags,DWORD_ dwDesiredAccess)
```

AST · строки 143–150

```
149 Возвращает ::CreateMutexExW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpMutexAttributes), lpName, dwFlags, dwDesiredAccess)
```

<a id="sym-1769343"></a>

## boost::winapi::create_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 154 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_mutex(SECURITY_ATTRIBUTES_ * lpAttributes,BOOL_ bInitialOwner,LPCSTR_ lpName)
```

Возвращает результат winapi::CreateMutexA с аргументами lpAttributes, bInitialOwner, lpName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает winapi::CreateMutexA(lpAttributes, bInitialOwner, lpName)
```

<a id="sym-1769344"></a>

## boost::winapi::open_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 159 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_mutex(DWORD_ dwDesiredAccess,BOOL_ bInheritHandle,LPCSTR_ lpName)
```

AST · строки 159–162

```
161 Возвращает ::OpenMutexA(dwDesiredAccess, bInheritHandle, lpName)
```

<a id="sym-1769345"></a>

## boost::winapi::create_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 165 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_mutex(SECURITY_ATTRIBUTES_ * lpAttributes,BOOL_ bInitialOwner,LPCWSTR_ lpName)
```

Возвращает результат winapi::CreateMutexW с аргументами lpAttributes, bInitialOwner, lpName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает winapi::CreateMutexW(lpAttributes, bInitialOwner, lpName)
```

<a id="sym-1769346"></a>

## boost::winapi::open_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 170 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_mutex(DWORD_ dwDesiredAccess,BOOL_ bInheritHandle,LPCWSTR_ lpName)
```

AST · строки 170–173

```
172 Возвращает ::OpenMutexW(dwDesiredAccess, bInheritHandle, lpName)
```

<a id="sym-1769347"></a>

## boost::winapi::create_anonymous_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/mutex.hpp, строка 175 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_anonymous_mutex(SECURITY_ATTRIBUTES_ * lpAttributes,BOOL_ bInitialOwner)
```

Возвращает результат winapi::CreateMutexW с аргументами lpAttributes, bInitialOwner, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает winapi::CreateMutexW(lpAttributes, bInitialOwner, 0)
```

<a id="sym-1769348"></a>

## CreateNamedPipeA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 26 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateNamedPipeA(boost::winapi::LPCSTR_ lpName,boost::winapi::DWORD_ dwOpenMode,boost::winapi::DWORD_ dwPipeMode,boost::winapi::DWORD_ nMaxInstances,boost::winapi::DWORD_ nOutBufferSize,boost::winapi::DWORD_ nInBufferSize,boost::winapi::DWORD_ nDefaultTimeOut,_SECURITY_ATTRIBUTES * lpSecurityAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769349"></a>

## ImpersonateNamedPipeClient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 41 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ImpersonateNamedPipeClient(boost::winapi::HANDLE_ hNamedPipe)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769350"></a>

## CreatePipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 44 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CreatePipe(boost::winapi::PHANDLE_ hReadPipe,boost::winapi::PHANDLE_ hWritePipe,_SECURITY_ATTRIBUTES * lpPipeAttributes,boost::winapi::DWORD_ nSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769351"></a>

## ConnectNamedPipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 50 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ConnectNamedPipe(boost::winapi::HANDLE_ hNamedPipe,_OVERLAPPED * lpOverlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769352"></a>

## DisconnectNamedPipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 54 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC DisconnectNamedPipe(boost::winapi::HANDLE_ hNamedPipe)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769353"></a>

## SetNamedPipeHandleState

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 57 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetNamedPipeHandleState(boost::winapi::HANDLE_ hNamedPipe,boost::winapi::LPDWORD_ lpMode,boost::winapi::LPDWORD_ lpMaxCollectionCount,boost::winapi::LPDWORD_ lpCollectDataTimeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769354"></a>

## PeekNamedPipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 63 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC PeekNamedPipe(boost::winapi::HANDLE_ hNamedPipe,boost::winapi::LPVOID_ lpBuffer,boost::winapi::DWORD_ nBufferSize,boost::winapi::LPDWORD_ lpBytesRead,boost::winapi::LPDWORD_ lpTotalBytesAvail,boost::winapi::LPDWORD_ lpBytesLeftThisMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769355"></a>

## TransactNamedPipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 71 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC TransactNamedPipe(boost::winapi::HANDLE_ hNamedPipe,boost::winapi::LPVOID_ lpInBuffer,boost::winapi::DWORD_ nInBufferSize,boost::winapi::LPVOID_ lpOutBuffer,boost::winapi::DWORD_ nOutBufferSize,boost::winapi::LPDWORD_ lpBytesRead,_OVERLAPPED * lpOverlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769356"></a>

## WaitNamedPipeA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 81 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC WaitNamedPipeA(boost::winapi::LPCSTR_ lpNamedPipeName,boost::winapi::DWORD_ nTimeOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769357"></a>

## CreateNamedPipeW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 86 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateNamedPipeW(boost::winapi::LPCWSTR_ lpName,boost::winapi::DWORD_ dwOpenMode,boost::winapi::DWORD_ dwPipeMode,boost::winapi::DWORD_ nMaxInstances,boost::winapi::DWORD_ nOutBufferSize,boost::winapi::DWORD_ nInBufferSize,boost::winapi::DWORD_ nDefaultTimeOut,_SECURITY_ATTRIBUTES * lpSecurityAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769358"></a>

## WaitNamedPipeW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 96 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC WaitNamedPipeW(boost::winapi::LPCWSTR_ lpNamedPipeName,boost::winapi::DWORD_ nTimeOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769359"></a>

## GetNamedPipeClientComputerNameA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 102 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC GetNamedPipeClientComputerNameA(boost::winapi::HANDLE_ Pipe,boost::winapi::LPSTR_ ClientComputerName,boost::winapi::ULONG_ ClientComputerNameLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769360"></a>

## GetNamedPipeClientComputerNameW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 108 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC GetNamedPipeClientComputerNameW(boost::winapi::HANDLE_ Pipe,boost::winapi::LPWSTR_ ClientComputerName,boost::winapi::ULONG_ ClientComputerNameLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769361"></a>

## boost::winapi::CreatePipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 185 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::CreatePipe(PHANDLE_ hReadPipe,PHANDLE_ hWritePipe,LPSECURITY_ATTRIBUTES_ lpPipeAttributes,DWORD_ nSize)
```

AST · строки 185–188

```
187 Возвращает ::CreatePipe(hReadPipe, hWritePipe, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpPipeAttributes), nSize)
```

<a id="sym-1769362"></a>

## boost::winapi::ConnectNamedPipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 190 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::ConnectNamedPipe(HANDLE_ hNamedPipe,LPOVERLAPPED_ lpOverlapped)
```

AST · строки 190–193

```
192 Возвращает ::ConnectNamedPipe(hNamedPipe, reinterpret_cast< ::_OVERLAPPED* >(lpOverlapped))
```

<a id="sym-1769363"></a>

## boost::winapi::TransactNamedPipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 195 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::TransactNamedPipe(HANDLE_ hNamedPipe,LPVOID_ lpInBuffer,DWORD_ nInBufferSize,LPVOID_ lpOutBuffer,DWORD_ nOutBufferSize,LPDWORD_ lpBytesRead,LPOVERLAPPED_ lpOverlapped)
```

AST · строки 195–198

```
197 Возвращает ::TransactNamedPipe(hNamedPipe, lpInBuffer, nInBufferSize, lpOutBuffer, nOutBufferSize, lpBytesRead, reinterpret_cast< ::_OVERLAPPED* >(lpOverlapped))
```

<a id="sym-1769364"></a>

## boost::winapi::CreateNamedPipeA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 202 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateNamedPipeA(LPCSTR_ lpName,DWORD_ dwOpenMode,DWORD_ dwPipeMode,DWORD_ nMaxInstances,DWORD_ nOutBufferSize,DWORD_ nInBufferSize,DWORD_ nDefaultTimeOut,LPSECURITY_ATTRIBUTES_ lpSecurityAttributes)
```

AST · строки 202–221

```
212 Возвращает ::CreateNamedPipeA( lpName, dwOpenMode, dwPipeMode, nMaxInstances, nOutBufferSize, nInBufferSize, nDefaultTimeOut, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSecurityAttributes))
```

<a id="sym-1769365"></a>

## boost::winapi::create_named_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 223 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_named_pipe(LPCSTR_ lpName,DWORD_ dwOpenMode,DWORD_ dwPipeMode,DWORD_ nMaxInstances,DWORD_ nOutBufferSize,DWORD_ nInBufferSize,DWORD_ nDefaultTimeOut,LPSECURITY_ATTRIBUTES_ lpSecurityAttributes)
```

AST · строки 223–242

```
233 Возвращает ::CreateNamedPipeA( lpName, dwOpenMode, dwPipeMode, nMaxInstances, nOutBufferSize, nInBufferSize, nDefaultTimeOut, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSecurityAttributes))
```

<a id="sym-1769366"></a>

## boost::winapi::CreateNamedPipeW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 245 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateNamedPipeW(LPCWSTR_ lpName,DWORD_ dwOpenMode,DWORD_ dwPipeMode,DWORD_ nMaxInstances,DWORD_ nOutBufferSize,DWORD_ nInBufferSize,DWORD_ nDefaultTimeOut,LPSECURITY_ATTRIBUTES_ lpSecurityAttributes)
```

AST · строки 245–264

```
255 Возвращает ::CreateNamedPipeW( lpName, dwOpenMode, dwPipeMode, nMaxInstances, nOutBufferSize, nInBufferSize, nDefaultTimeOut, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSecurityAttributes))
```

<a id="sym-1769367"></a>

## boost::winapi::create_named_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 266 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_named_pipe(LPCWSTR_ lpName,DWORD_ dwOpenMode,DWORD_ dwPipeMode,DWORD_ nMaxInstances,DWORD_ nOutBufferSize,DWORD_ nInBufferSize,DWORD_ nDefaultTimeOut,LPSECURITY_ATTRIBUTES_ lpSecurityAttributes)
```

AST · строки 266–285

```
276 Возвращает ::CreateNamedPipeW( lpName, dwOpenMode, dwPipeMode, nMaxInstances, nOutBufferSize, nInBufferSize, nDefaultTimeOut, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSecurityAttributes))
```

<a id="sym-1769368"></a>

## boost::winapi::wait_named_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 288 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::wait_named_pipe(LPCSTR_ lpNamedPipeName,DWORD_ nTimeOut)
```

AST · строки 288–291

```
290 Возвращает ::WaitNamedPipeA(lpNamedPipeName, nTimeOut)
```

<a id="sym-1769369"></a>

## boost::winapi::wait_named_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 294 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::wait_named_pipe(LPCWSTR_ lpNamedPipeName,DWORD_ nTimeOut)
```

AST · строки 294–297

```
296 Возвращает ::WaitNamedPipeW(lpNamedPipeName, nTimeOut)
```

<a id="sym-1769370"></a>

## boost::winapi::get_named_pipe_client_computer_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 302 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::get_named_pipe_client_computer_name(HANDLE_ Pipe,LPSTR_ ClientComputerName,ULONG_ ClientComputerNameLength)
```

AST · строки 302–305

```
304 Возвращает ::GetNamedPipeClientComputerNameA(Pipe, ClientComputerName, ClientComputerNameLength)
```

<a id="sym-1769371"></a>

## boost::winapi::get_named_pipe_client_computer_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/pipes.hpp, строка 308 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::get_named_pipe_client_computer_name(HANDLE_ Pipe,LPWSTR_ ClientComputerName,ULONG_ ClientComputerNameLength)
```

AST · строки 308–311

```
310 Возвращает ::GetNamedPipeClientComputerNameW(Pipe, ClientComputerName, ClientComputerNameLength)
```

<a id="sym-1769372"></a>

## GetPriorityClass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/priority_class.hpp, строка 26 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetPriorityClass(boost::winapi::HANDLE_ hProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769373"></a>

## SetPriorityClass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/priority_class.hpp, строка 29 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetPriorityClass(boost::winapi::HANDLE_ hProcess,boost::winapi::DWORD_ dwPriorityClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769374"></a>

## ExitProcess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 54 · prototype

```
BOOST_WINAPI_IMPORT BOOST_NORETURN boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC ExitProcess(boost::winapi::UINT_ uExitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769375"></a>

## GetExitCodeProcess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 57 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC GetExitCodeProcess(boost::winapi::HANDLE_ hProcess,boost::winapi::LPDWORD_ lpExitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769376"></a>

## CreateProcessA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 62 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CreateProcessA(boost::winapi::LPCSTR_ lpApplicationName,boost::winapi::LPSTR_ lpCommandLine,::_SECURITY_ATTRIBUTES * lpProcessAttributes,::_SECURITY_ATTRIBUTES * lpThreadAttributes,boost::winapi::INT_ bInheritHandles,boost::winapi::DWORD_ dwCreationFlags,boost::winapi::LPVOID_ lpEnvironment,boost::winapi::LPCSTR_ lpCurrentDirectory,::_STARTUPINFOA * lpStartupInfo,::_PROCESS_INFORMATION * lpProcessInformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769377"></a>

## CreateProcessW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 76 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CreateProcessW(boost::winapi::LPCWSTR_ lpApplicationName,boost::winapi::LPCWSTR_ lpCommandLine,::_SECURITY_ATTRIBUTES * lpProcessAttributes,::_SECURITY_ATTRIBUTES * lpThreadAttributes,boost::winapi::INT_ bInheritHandles,boost::winapi::DWORD_ dwCreationFlags,boost::winapi::LPVOID_ lpEnvironment,boost::winapi::LPWSTR_ lpCurrentDirectory,::_STARTUPINFOW * lpStartupInfo,::_PROCESS_INFORMATION * lpProcessInformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769378"></a>

## CreateProcessW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 88 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CreateProcessW(boost::winapi::LPCWSTR_ lpApplicationName,boost::winapi::LPWSTR_ lpCommandLine,::_SECURITY_ATTRIBUTES * lpProcessAttributes,::_SECURITY_ATTRIBUTES * lpThreadAttributes,boost::winapi::INT_ bInheritHandles,boost::winapi::DWORD_ dwCreationFlags,boost::winapi::LPVOID_ lpEnvironment,boost::winapi::LPCWSTR_ lpCurrentDirectory,::_STARTUPINFOW * lpStartupInfo,::_PROCESS_INFORMATION * lpProcessInformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769379"></a>

## OpenProcess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 106 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenProcess(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::DWORD_ dwProcessId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769380"></a>

## TerminateProcess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 112 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC TerminateProcess(boost::winapi::HANDLE_ hProcess,boost::winapi::DWORD_ uExitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769381"></a>

## TerminateProcess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 116 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC TerminateProcess(boost::winapi::HANDLE_ hProcess,boost::winapi::UINT_ uExitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769382"></a>

## boost::winapi::exit_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 398 · function

```
BOOST_FORCEINLINE BOOST_NORETURN boost::winapi::VOID_ boost::winapi::exit_process(boost::winapi::UINT_ uExitCode)
```

Границы Ctags · строки 398–407

```
401 Ветка препроцессора — #if !defined(_WIN32_WCE)
402   Вызывает ExitProcess(uExitCode)
403   Ветка препроцессора — #else
405     Вызывает TerminateProcess(GetCurrentProcess(), (uExitCode))
```

<a id="sym-1769383"></a>

## boost::winapi::CreateProcessA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 410 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::CreateProcessA(LPCSTR_ lpApplicationName,LPSTR_ lpCommandLine,LPSECURITY_ATTRIBUTES_ lpProcessAttributes,LPSECURITY_ATTRIBUTES_ lpThreadAttributes,INT_ bInheritHandles,DWORD_ dwCreationFlags,LPVOID_ lpEnvironment,LPCSTR_ lpCurrentDirectory,LPSTARTUPINFOA_ lpStartupInfo,LPPROCESS_INFORMATION_ lpProcessInformation)
```

AST · строки 410–433

```
422 Возвращает ::CreateProcessA( lpApplicationName, lpCommandLine, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpProcessAttributes), reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpThreadAttributes), bInheritHandles, dwCreationFlags, lpEnvironment, lpCurrentDirectory, reinterpret_cast< ::_STARTUPINFOA* >(lpStartupInfo), reinterpret_cast< ::_PROCESS_INFORMATION* >(lpProcessInformation))
```

<a id="sym-1769384"></a>

## boost::winapi::create_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 435 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::create_process(LPCSTR_ lpApplicationName,LPSTR_ lpCommandLine,LPSECURITY_ATTRIBUTES_ lpProcessAttributes,LPSECURITY_ATTRIBUTES_ lpThreadAttributes,INT_ bInheritHandles,DWORD_ dwCreationFlags,LPVOID_ lpEnvironment,LPCSTR_ lpCurrentDirectory,LPSTARTUPINFOA_ lpStartupInfo,LPPROCESS_INFORMATION_ lpProcessInformation)
```

AST · строки 435–458

```
447 Возвращает ::CreateProcessA( lpApplicationName, lpCommandLine, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpProcessAttributes), reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpThreadAttributes), bInheritHandles, dwCreationFlags, lpEnvironment, lpCurrentDirectory, reinterpret_cast< ::_STARTUPINFOA* >(lpStartupInfo), reinterpret_cast< ::_PROCESS_INFORMATION* >(lpProcessInformation))
```

<a id="sym-1769385"></a>

## boost::winapi::CreateProcessW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 461 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::CreateProcessW(LPCWSTR_ lpApplicationName,LPWSTR_ lpCommandLine,LPSECURITY_ATTRIBUTES_ lpProcessAttributes,LPSECURITY_ATTRIBUTES_ lpThreadAttributes,INT_ bInheritHandles,DWORD_ dwCreationFlags,LPVOID_ lpEnvironment,LPCWSTR_ lpCurrentDirectory,LPSTARTUPINFOW_ lpStartupInfo,LPPROCESS_INFORMATION_ lpProcessInformation)
```

AST с фрагментами · строки 461–488

```
473 Возвращает ::CreateProcessW( lpApplicationName, lpCommandLine, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpProcessAttributes), reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpThreadAttributes), bInheritHandles, dwCreationFlags, lpEnvironment, #if defined(_WIN32_WCE)
482 Операция — const_cast<LPWSTR_>(lpCurrentDirectory), #else lpCurrentDirectory, #endif reinterpret_cast< ::_STARTUPINFOW* >(lpStartupInfo), reinterpret_cast< ::_PROCESS_INFORMATION* >(lpProcessInformation)
```

<a id="sym-1769386"></a>

## boost::winapi::create_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/process.hpp, строка 490 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::create_process(LPCWSTR_ lpApplicationName,LPWSTR_ lpCommandLine,LPSECURITY_ATTRIBUTES_ lpProcessAttributes,LPSECURITY_ATTRIBUTES_ lpThreadAttributes,INT_ bInheritHandles,DWORD_ dwCreationFlags,LPVOID_ lpEnvironment,LPCWSTR_ lpCurrentDirectory,LPSTARTUPINFOW_ lpStartupInfo,LPPROCESS_INFORMATION_ lpProcessInformation)
```

AST с фрагментами · строки 490–517

```
502 Возвращает ::CreateProcessW( lpApplicationName, lpCommandLine, reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpProcessAttributes), reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpThreadAttributes), bInheritHandles, dwCreationFlags, lpEnvironment, #if defined(_WIN32_WCE)
511 Операция — const_cast<LPWSTR_>(lpCurrentDirectory), #else lpCurrentDirectory, #endif reinterpret_cast< ::_STARTUPINFOW* >(lpStartupInfo), reinterpret_cast< ::_PROCESS_INFORMATION* >(lpProcessInformation)
```

<a id="sym-1769387"></a>

## InitializeSecurityDescriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/security.hpp, строка 33 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC InitializeSecurityDescriptor(PSECURITY_DESCRIPTOR pSecurityDescriptor,boost::winapi::DWORD_ dwRevision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769388"></a>

## SetSecurityDescriptorDacl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/security.hpp, строка 37 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetSecurityDescriptorDacl(PSECURITY_DESCRIPTOR pSecurityDescriptor,boost::winapi::BOOL_ bDaclPresent,::_ACL * pDacl,boost::winapi::BOOL_ bDaclDefaulted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769389"></a>

## boost::winapi::InitializeSecurityDescriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/security.hpp, строка 73 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::InitializeSecurityDescriptor(PSECURITY_DESCRIPTOR_ pSecurityDescriptor,DWORD_ dwRevision)
```

AST · строки 73–76

```
75 Возвращает ::InitializeSecurityDescriptor(reinterpret_cast< ::PSECURITY_DESCRIPTOR >(pSecurityDescriptor), dwRevision)
```

<a id="sym-1769390"></a>

## boost::winapi::SetSecurityDescriptorDacl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/security.hpp, строка 78 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::SetSecurityDescriptorDacl(PSECURITY_DESCRIPTOR_ pSecurityDescriptor,BOOL_ bDaclPresent,PACL_ pDacl,BOOL_ bDaclDefaulted)
```

AST · строки 78–81

```
80 Возвращает ::SetSecurityDescriptorDacl(reinterpret_cast< ::PSECURITY_DESCRIPTOR >(pSecurityDescriptor), bDaclPresent, reinterpret_cast< ::_ACL* >(pDacl), bDaclDefaulted)
```

<a id="sym-1769391"></a>

## CreateSemaphoreA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 26 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateSemaphoreA(::_SECURITY_ATTRIBUTES * lpSemaphoreAttributes,boost::winapi::LONG_ lInitialCount,boost::winapi::LONG_ lMaximumCount,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769392"></a>

## CreateSemaphoreExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 34 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateSemaphoreExA(::_SECURITY_ATTRIBUTES * lpSemaphoreAttributes,boost::winapi::LONG_ lInitialCount,boost::winapi::LONG_ lMaximumCount,boost::winapi::LPCSTR_ lpName,boost::winapi::DWORD_ dwFlags,boost::winapi::DWORD_ dwDesiredAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769393"></a>

## CreateSemaphoreW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 46 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateSemaphoreW(::_SECURITY_ATTRIBUTES * lpSemaphoreAttributes,boost::winapi::LONG_ lInitialCount,boost::winapi::LONG_ lMaximumCount,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769394"></a>

## CreateSemaphoreExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 54 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateSemaphoreExW(::_SECURITY_ATTRIBUTES * lpSemaphoreAttributes,boost::winapi::LONG_ lInitialCount,boost::winapi::LONG_ lMaximumCount,boost::winapi::LPCWSTR_ lpName,boost::winapi::DWORD_ dwFlags,boost::winapi::DWORD_ dwDesiredAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769395"></a>

## ReleaseSemaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 64 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ReleaseSemaphore(boost::winapi::HANDLE_ hSemaphore,boost::winapi::LONG_ lReleaseCount,boost::winapi::LPLONG_ lpPreviousCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769396"></a>

## OpenSemaphoreA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 75 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenSemaphoreA(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769397"></a>

## OpenSemaphoreW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 82 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenSemaphoreW(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCWSTR_ lpName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769398"></a>

## boost::winapi::CreateSemaphoreA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 120 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateSemaphoreA(SECURITY_ATTRIBUTES_ * lpSemaphoreAttributes,LONG_ lInitialCount,LONG_ lMaximumCount,LPCSTR_ lpName)
```

AST · строки 120–123

```
122 Возвращает ::CreateSemaphoreA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSemaphoreAttributes), lInitialCount, lMaximumCount, lpName)
```

<a id="sym-1769399"></a>

## boost::winapi::CreateSemaphoreExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 126 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateSemaphoreExA(SECURITY_ATTRIBUTES_ * lpSemaphoreAttributes,LONG_ lInitialCount,LONG_ lMaximumCount,LPCSTR_ lpName,DWORD_ dwFlags,DWORD_ dwDesiredAccess)
```

AST · строки 126–129

```
128 Возвращает ::CreateSemaphoreExA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSemaphoreAttributes), lInitialCount, lMaximumCount, lpName, dwFlags, dwDesiredAccess)
```

<a id="sym-1769400"></a>

## boost::winapi::CreateSemaphoreW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 133 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateSemaphoreW(SECURITY_ATTRIBUTES_ * lpSemaphoreAttributes,LONG_ lInitialCount,LONG_ lMaximumCount,LPCWSTR_ lpName)
```

AST · строки 133–136

```
135 Возвращает ::CreateSemaphoreW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSemaphoreAttributes), lInitialCount, lMaximumCount, lpName)
```

<a id="sym-1769401"></a>

## boost::winapi::CreateSemaphoreExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 139 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateSemaphoreExW(SECURITY_ATTRIBUTES_ * lpSemaphoreAttributes,LONG_ lInitialCount,LONG_ lMaximumCount,LPCWSTR_ lpName,DWORD_ dwFlags,DWORD_ dwDesiredAccess)
```

AST · строки 139–142

```
141 Возвращает ::CreateSemaphoreExW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpSemaphoreAttributes), lInitialCount, lMaximumCount, lpName, dwFlags, dwDesiredAccess)
```

<a id="sym-1769402"></a>

## boost::winapi::create_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 146 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_semaphore(SECURITY_ATTRIBUTES_ * lpSemaphoreAttributes,LONG_ lInitialCount,LONG_ lMaximumCount,LPCSTR_ lpName)
```

Возвращает результат winapi::CreateSemaphoreA с аргументами lpSemaphoreAttributes, lInitialCount, lMaximumCount, lpName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает winapi::CreateSemaphoreA(lpSemaphoreAttributes, lInitialCount, lMaximumCount, lpName)
```

<a id="sym-1769403"></a>

## boost::winapi::create_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 152 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_semaphore(SECURITY_ATTRIBUTES_ * lpSemaphoreAttributes,LONG_ lInitialCount,LONG_ lMaximumCount,LPCWSTR_ lpName)
```

Возвращает результат winapi::CreateSemaphoreW с аргументами lpSemaphoreAttributes, lInitialCount, lMaximumCount, lpName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает winapi::CreateSemaphoreW(lpSemaphoreAttributes, lInitialCount, lMaximumCount, lpName)
```

<a id="sym-1769404"></a>

## boost::winapi::create_anonymous_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 157 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_anonymous_semaphore(SECURITY_ATTRIBUTES_ * lpSemaphoreAttributes,LONG_ lInitialCount,LONG_ lMaximumCount)
```

Возвращает результат winapi::CreateSemaphoreW с аргументами lpSemaphoreAttributes, lInitialCount, lMaximumCount, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает winapi::CreateSemaphoreW(lpSemaphoreAttributes, lInitialCount, lMaximumCount, 0)
```

<a id="sym-1769405"></a>

## boost::winapi::open_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 169 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_semaphore(DWORD_ dwDesiredAccess,BOOL_ bInheritHandle,LPCSTR_ lpName)
```

AST · строки 169–172

```
171 Возвращает ::OpenSemaphoreA(dwDesiredAccess, bInheritHandle, lpName)
```

<a id="sym-1769406"></a>

## boost::winapi::open_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/semaphore.hpp, строка 177 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::open_semaphore(DWORD_ dwDesiredAccess,BOOL_ bInheritHandle,LPCWSTR_ lpName)
```

AST · строки 177–180

```
179 Возвращает ::OpenSemaphoreW(dwDesiredAccess, bInheritHandle, lpName)
```

<a id="sym-1769407"></a>

## BOOST_WINAPI_DETAIL_DECLARE_HANDLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/shell.hpp, строка 28 · prototype

```
BOOST_WINAPI_DETAIL_DECLARE_HANDLE(HICON)
```

[Одноимённые определения макроса](macros.md#macro-154)

<a id="sym-1769408"></a>

## SHGetFileInfoA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/shell.hpp, строка 36 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_PTR_ BOOST_WINAPI_WINAPI_CC SHGetFileInfoA(boost::winapi::LPCSTR_ pszPath,boost::winapi::DWORD_ dwFileAttributes,::_SHFILEINFOA * psfinsigned,boost::winapi::UINT_ cbFileInfons,boost::winapi::UINT_ uFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769409"></a>

## SHGetFileInfoW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/shell.hpp, строка 44 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_PTR_ BOOST_WINAPI_WINAPI_CC SHGetFileInfoW(boost::winapi::LPCWSTR_ pszPath,boost::winapi::DWORD_ dwFileAttributes,::_SHFILEINFOW * psfinsigned,boost::winapi::UINT_ cbFileInfons,boost::winapi::UINT_ uFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769410"></a>

## boost::winapi::SHGetFileInfoA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/shell.hpp, строка 127 · function

```
BOOST_FORCEINLINE DWORD_PTR_ boost::winapi::SHGetFileInfoA(LPCSTR_ pszPath,DWORD_ dwFileAttributes,SHFILEINFOA_ * psfinsigned,UINT_ cbFileInfons,UINT_ uFlags)
```

AST · строки 127–130

```
129 Возвращает ::SHGetFileInfoA(pszPath, dwFileAttributes, reinterpret_cast< ::_SHFILEINFOA* >(psfinsigned), cbFileInfons, uFlags)
```

<a id="sym-1769411"></a>

## boost::winapi::sh_get_file_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/shell.hpp, строка 132 · function

```
BOOST_FORCEINLINE DWORD_PTR_ boost::winapi::sh_get_file_info(LPCSTR_ pszPath,DWORD_ dwFileAttributes,SHFILEINFOA_ * psfinsigned,UINT_ cbFileInfons,UINT_ uFlags)
```

AST · строки 132–135

```
134 Возвращает ::SHGetFileInfoA(pszPath, dwFileAttributes, reinterpret_cast< ::_SHFILEINFOA* >(psfinsigned), cbFileInfons, uFlags)
```

<a id="sym-1769412"></a>

## boost::winapi::SHGetFileInfoW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/shell.hpp, строка 139 · function

```
BOOST_FORCEINLINE DWORD_PTR_ boost::winapi::SHGetFileInfoW(LPCWSTR_ pszPath,DWORD_ dwFileAttributes,SHFILEINFOW_ * psfinsigned,UINT_ cbFileInfons,UINT_ uFlags)
```

AST · строки 139–142

```
141 Возвращает ::SHGetFileInfoW(pszPath, dwFileAttributes, reinterpret_cast< ::_SHFILEINFOW* >(psfinsigned), cbFileInfons, uFlags)
```

<a id="sym-1769413"></a>

## boost::winapi::sh_get_file_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/shell.hpp, строка 144 · function

```
BOOST_FORCEINLINE DWORD_PTR_ boost::winapi::sh_get_file_info(LPCWSTR_ pszPath,DWORD_ dwFileAttributes,SHFILEINFOW_ * psfinsigned,UINT_ cbFileInfons,UINT_ uFlags)
```

AST · строки 144–147

```
146 Возвращает ::SHGetFileInfoW(pszPath, dwFileAttributes, reinterpret_cast< ::_SHFILEINFOW* >(psfinsigned), cbFileInfons, uFlags)
```

<a id="sym-1769414"></a>

## BOOST_WINAPI_DETAIL_DECLARE_HANDLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/show_window.hpp, строка 23 · prototype

```
BOOST_WINAPI_DETAIL_DECLARE_HANDLE(HWND)
```

[Одноимённые определения макроса](macros.md#macro-154)

<a id="sym-1769415"></a>

## ShowWindow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/show_window.hpp, строка 25 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ShowWindow(HWND hWnd,int nCmdShow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769416"></a>

## ShowWindowAsync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/show_window.hpp, строка 29 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ShowWindowAsync(HWND hWnd,int nCmdShow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769417"></a>

## InitializeSRWLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 35 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC InitializeSRWLock(::_RTL_SRWLOCK * SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769418"></a>

## ReleaseSRWLockExclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 38 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC ReleaseSRWLockExclusive(::_RTL_SRWLOCK * SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769419"></a>

## ReleaseSRWLockShared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 41 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC ReleaseSRWLockShared(::_RTL_SRWLOCK * SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769420"></a>

## AcquireSRWLockExclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 44 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC AcquireSRWLockExclusive(::_RTL_SRWLOCK * SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769421"></a>

## AcquireSRWLockShared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 47 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC AcquireSRWLockShared(::_RTL_SRWLOCK * SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769422"></a>

## TryAcquireSRWLockExclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 51 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOLEAN_ BOOST_WINAPI_WINAPI_CC TryAcquireSRWLockExclusive(::_RTL_SRWLOCK * SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769423"></a>

## TryAcquireSRWLockShared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 54 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOLEAN_ BOOST_WINAPI_WINAPI_CC TryAcquireSRWLockShared(::_RTL_SRWLOCK * SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769424"></a>

## boost::winapi::InitializeSRWLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 72 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::InitializeSRWLock(PSRWLOCK_ SRWLock)
```

AST · строки 72–75

```
74 Вызывает ::InitializeSRWLock(reinterpret_cast< ::_RTL_SRWLOCK* >(SRWLock))
```

<a id="sym-1769425"></a>

## boost::winapi::ReleaseSRWLockExclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 77 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::ReleaseSRWLockExclusive(PSRWLOCK_ SRWLock)
```

AST · строки 77–80

```
79 Вызывает ::ReleaseSRWLockExclusive(reinterpret_cast< ::_RTL_SRWLOCK* >(SRWLock))
```

<a id="sym-1769426"></a>

## boost::winapi::ReleaseSRWLockShared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 82 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::ReleaseSRWLockShared(PSRWLOCK_ SRWLock)
```

AST · строки 82–85

```
84 Вызывает ::ReleaseSRWLockShared(reinterpret_cast< ::_RTL_SRWLOCK* >(SRWLock))
```

<a id="sym-1769427"></a>

## boost::winapi::AcquireSRWLockExclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 87 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::AcquireSRWLockExclusive(PSRWLOCK_ SRWLock)
```

AST · строки 87–90

```
89 Вызывает ::AcquireSRWLockExclusive(reinterpret_cast< ::_RTL_SRWLOCK* >(SRWLock))
```

<a id="sym-1769428"></a>

## boost::winapi::AcquireSRWLockShared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 92 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::AcquireSRWLockShared(PSRWLOCK_ SRWLock)
```

AST · строки 92–95

```
94 Вызывает ::AcquireSRWLockShared(reinterpret_cast< ::_RTL_SRWLOCK* >(SRWLock))
```

<a id="sym-1769429"></a>

## boost::winapi::TryAcquireSRWLockExclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 98 · function

```
BOOST_FORCEINLINE BOOLEAN_ boost::winapi::TryAcquireSRWLockExclusive(PSRWLOCK_ SRWLock)
```

AST · строки 98–101

```
100 Возвращает ::TryAcquireSRWLockExclusive(reinterpret_cast< ::_RTL_SRWLOCK* >(SRWLock))
```

<a id="sym-1769430"></a>

## boost::winapi::TryAcquireSRWLockShared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/srw_lock.hpp, строка 103 · function

```
BOOST_FORCEINLINE BOOLEAN_ boost::winapi::TryAcquireSRWLockShared(PSRWLOCK_ SRWLock)
```

AST · строки 103–106

```
105 Возвращает ::TryAcquireSRWLockShared(reinterpret_cast< ::_RTL_SRWLOCK* >(SRWLock))
```

<a id="sym-1769431"></a>

## RtlCaptureStackBackTrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/stack_backtrace.hpp, строка 33 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::WORD_ BOOST_WINAPI_NTAPI_CC RtlCaptureStackBackTrace(boost::winapi::DWORD_ FramesToSkip,boost::winapi::DWORD_ FramesToCapture,boost::winapi::PVOID_ * BackTrace,boost::winapi::PDWORD_ BackTraceHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769432"></a>

## GetSystemInfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/system.hpp, строка 26 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC GetSystemInfo(::_SYSTEM_INFO * lpSystemInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769433"></a>

## GetNativeSystemInfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/system.hpp, строка 32 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC GetNativeSystemInfo(::_SYSTEM_INFO * lpSystemInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769434"></a>

## boost::winapi::GetSystemInfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/system.hpp, строка 61 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::GetSystemInfo(LPSYSTEM_INFO_ lpSystemInfo)
```

AST · строки 61–64

```
63 Вызывает ::GetSystemInfo(reinterpret_cast< ::_SYSTEM_INFO* >(lpSystemInfo))
```

<a id="sym-1769435"></a>

## boost::winapi::GetNativeSystemInfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/system.hpp, строка 69 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::GetNativeSystemInfo(LPSYSTEM_INFO_ lpSystemInfo)
```

AST · строки 69–72

```
71 Вызывает ::GetNativeSystemInfo(reinterpret_cast< ::_SYSTEM_INFO* >(lpSystemInfo))
```

<a id="sym-1769436"></a>

## SleepEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/thread.hpp, строка 27 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC SleepEx(boost::winapi::DWORD_ dwMilliseconds,boost::winapi::BOOL_ bAlertable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769437"></a>

## Sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/thread.hpp, строка 30 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC Sleep(boost::winapi::DWORD_ dwMilliseconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769438"></a>

## SwitchToThread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/thread.hpp, строка 31 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SwitchToThread(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769439"></a>

## RegisterWaitForSingleObject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/thread_pool.hpp, строка 30 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC RegisterWaitForSingleObject(boost::winapi::PHANDLE_ phNewWaitObject,boost::winapi::HANDLE_ hObject,WAITORTIMERCALLBACK Callback,boost::winapi::PVOID_ Context,boost::winapi::ULONG_ dwMilliseconds,boost::winapi::ULONG_ dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769440"></a>

## UnregisterWait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/thread_pool.hpp, строка 46 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC UnregisterWait(boost::winapi::HANDLE_ WaitHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769441"></a>

## UnregisterWaitEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/thread_pool.hpp, строка 51 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC UnregisterWaitEx(boost::winapi::HANDLE_ WaitHandle,boost::winapi::HANDLE_ CompletionEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769442"></a>

## boost::winapi::wt_set_max_threadpool_threads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/thread_pool.hpp, строка 108 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR ULONG_ boost::winapi::wt_set_max_threadpool_threads(ULONG_ flags,ULONG_ limit)
```

Границы Ctags · строки 108–113

```
112 Возвращает flags | (limit << 16)
```

<a id="sym-1769443"></a>

## GetSystemTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 26 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC GetSystemTime(::_SYSTEMTIME * lpSystemTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769444"></a>

## GetSystemTimeAsFileTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 30 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC GetSystemTimeAsFileTime(::_FILETIME * lpSystemTimeAsFileTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769445"></a>

## SystemTimeToFileTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 34 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SystemTimeToFileTime(const::_SYSTEMTIME * lpSystemTime,::_FILETIME * lpFileTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769446"></a>

## FileTimeToSystemTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 39 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FileTimeToSystemTime(const::_FILETIME * lpFileTime,::_SYSTEMTIME * lpSystemTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769447"></a>

## FileTimeToLocalFileTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 46 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FileTimeToLocalFileTime(const::_FILETIME * lpFileTime,::_FILETIME * lpLocalFileTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769448"></a>

## LocalFileTimeToFileTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 51 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC LocalFileTimeToFileTime(const::_FILETIME * lpLocalFileTime,::_FILETIME * lpFileTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769449"></a>

## GetTickCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 59 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetTickCount(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769450"></a>

## GetTickCount64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 64 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::ULONGLONG_ BOOST_WINAPI_WINAPI_CC GetTickCount64(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769451"></a>

## boost::winapi::GetSystemTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 96 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::GetSystemTime(LPSYSTEMTIME_ lpSystemTime)
```

AST · строки 96–99

```
98 Вызывает ::GetSystemTime(reinterpret_cast< ::_SYSTEMTIME* >(lpSystemTime))
```

<a id="sym-1769452"></a>

## boost::winapi::SystemTimeToFileTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 101 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::SystemTimeToFileTime(const SYSTEMTIME_ * lpSystemTime,FILETIME_ * lpFileTime)
```

AST · строки 101–104

```
103 Возвращает ::SystemTimeToFileTime(reinterpret_cast< const ::_SYSTEMTIME* >(lpSystemTime), reinterpret_cast< ::_FILETIME* >(lpFileTime))
```

<a id="sym-1769453"></a>

## boost::winapi::FileTimeToSystemTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 106 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::FileTimeToSystemTime(const FILETIME_ * lpFileTime,SYSTEMTIME_ * lpSystemTime)
```

AST · строки 106–109

```
108 Возвращает ::FileTimeToSystemTime(reinterpret_cast< const ::_FILETIME* >(lpFileTime), reinterpret_cast< ::_SYSTEMTIME* >(lpSystemTime))
```

<a id="sym-1769454"></a>

## boost::winapi::FileTimeToLocalFileTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 112 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::FileTimeToLocalFileTime(const FILETIME_ * lpFileTime,FILETIME_ * lpLocalFileTime)
```

AST · строки 112–115

```
114 Возвращает ::FileTimeToLocalFileTime(reinterpret_cast< const ::_FILETIME* >(lpFileTime), reinterpret_cast< ::_FILETIME* >(lpLocalFileTime))
```

<a id="sym-1769455"></a>

## boost::winapi::LocalFileTimeToFileTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 117 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::LocalFileTimeToFileTime(const FILETIME_ * lpLocalFileTime,FILETIME_ * lpFileTime)
```

AST · строки 117–120

```
119 Возвращает ::LocalFileTimeToFileTime(reinterpret_cast< const ::_FILETIME* >(lpLocalFileTime), reinterpret_cast< ::_FILETIME* >(lpFileTime))
```

<a id="sym-1769456"></a>

## boost::winapi::GetSystemTimeAsFileTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 124 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::GetSystemTimeAsFileTime(LPFILETIME_ lpSystemTimeAsFileTime)
```

AST · строки 124–127

```
126 Вызывает ::GetSystemTimeAsFileTime(reinterpret_cast< ::_FILETIME* >(lpSystemTimeAsFileTime))
```

<a id="sym-1769457"></a>

## boost::winapi::GetSystemTimeAsFileTime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/time.hpp, строка 130 · function

```
BOOST_FORCEINLINE VOID_ boost::winapi::GetSystemTimeAsFileTime(FILETIME_ * lpFileTime)
```

AST · строки 130–135

```
132 Объявляет — boost::winapi::SYSTEMTIME_ st;
133 Вызывает boost::winapi::GetSystemTime(&st)
134 Вызывает boost::winapi::SystemTimeToFileTime(&st, lpFileTime)
```

<a id="sym-1769458"></a>

## QueryPerformanceCounter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/timers.hpp, строка 22 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC QueryPerformanceCounter(::_LARGE_INTEGER * lpPerformanceCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769459"></a>

## QueryPerformanceFrequency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/timers.hpp, строка 25 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC QueryPerformanceFrequency(::_LARGE_INTEGER * lpFrequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769460"></a>

## boost::winapi::QueryPerformanceCounter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/timers.hpp, строка 33 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::QueryPerformanceCounter(LARGE_INTEGER_ * lpPerformanceCount)
```

AST · строки 33–36

```
35 Возвращает ::QueryPerformanceCounter(reinterpret_cast< ::_LARGE_INTEGER* >(lpPerformanceCount))
```

<a id="sym-1769461"></a>

## boost::winapi::QueryPerformanceFrequency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/timers.hpp, строка 38 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::QueryPerformanceFrequency(LARGE_INTEGER_ * lpFrequency)
```

AST · строки 38–41

```
40 Возвращает ::QueryPerformanceFrequency(reinterpret_cast< ::_LARGE_INTEGER* >(lpFrequency))
```

<a id="sym-1769462"></a>

## TlsAlloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/tls.hpp, строка 26 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC TlsAlloc(BOOST_WINAPI_DETAIL_VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769463"></a>

## TlsFree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/tls.hpp, строка 29 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC TlsFree(boost::winapi::DWORD_ dwTlsIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769464"></a>

## TlsGetValue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/tls.hpp, строка 33 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::LPVOID_ BOOST_WINAPI_WINAPI_CC TlsGetValue(boost::winapi::DWORD_ dwTlsIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769465"></a>

## TlsSetValue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/tls.hpp, строка 36 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC TlsSetValue(boost::winapi::DWORD_ dwTlsIndex,boost::winapi::LPVOID_ lpTlsValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769466"></a>

## WaitForSingleObjectEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/wait.hpp, строка 26 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC WaitForSingleObjectEx(boost::winapi::HANDLE_ hHandle,boost::winapi::DWORD_ dwMilliseconds,boost::winapi::BOOL_ bAlertable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769467"></a>

## SignalObjectAndWait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/wait.hpp, строка 35 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC SignalObjectAndWait(boost::winapi::HANDLE_ hObjectToSignal,boost::winapi::HANDLE_ hObjectToWaitOn,boost::winapi::DWORD_ dwMilliseconds,boost::winapi::BOOL_ bAlertable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769468"></a>

## WaitForSingleObject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/wait.hpp, строка 45 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC WaitForSingleObject(boost::winapi::HANDLE_ hHandle,boost::winapi::DWORD_ dwMilliseconds)
```

[Одноимённые определения макроса](macros.md#macro-2037)

<a id="sym-1769469"></a>

## WaitForMultipleObjects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/wait.hpp, строка 50 · prototype

```
BOOST_WINAPI_IMPORT_EXCEPT_WM boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC WaitForMultipleObjects(boost::winapi::DWORD_ nCount,boost::winapi::HANDLE_ const * lpHandles,boost::winapi::BOOL_ bWaitAll,boost::winapi::DWORD_ dwMilliseconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769470"></a>

## WaitForMultipleObjectsEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/wait.hpp, строка 57 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC WaitForMultipleObjectsEx(boost::winapi::DWORD_ nCount,boost::winapi::HANDLE_ const * lpHandles,boost::winapi::BOOL_ bWaitAll,boost::winapi::DWORD_ dwMilliseconds,boost::winapi::BOOL_ bAlertable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769471"></a>

## WaitOnAddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/wait_on_address.hpp, строка 27 · prototype

```
boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC WaitOnAddress(volatile boost::winapi::VOID_ * addr,boost::winapi::PVOID_ compare_addr,boost::winapi::SIZE_T_ size,boost::winapi::DWORD_ timeout_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769472"></a>

## WakeByAddressSingle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/wait_on_address.hpp, строка 34 · prototype

```
boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC WakeByAddressSingle(boost::winapi::PVOID_ addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769473"></a>

## WakeByAddressAll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/wait_on_address.hpp, строка 37 · prototype

```
boost::winapi::VOID_ BOOST_WINAPI_WINAPI_CC WakeByAddressAll(boost::winapi::PVOID_ addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769474"></a>

## CreateWaitableTimerA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 31 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateWaitableTimerA(::_SECURITY_ATTRIBUTES * lpTimerAttributes,boost::winapi::BOOL_ bManualReset,boost::winapi::LPCSTR_ lpTimerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769475"></a>

## OpenWaitableTimerA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 37 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenWaitableTimerA(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCSTR_ lpTimerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769476"></a>

## CreateWaitableTimerW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 44 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateWaitableTimerW(::_SECURITY_ATTRIBUTES * lpTimerAttributes,boost::winapi::BOOL_ bManualReset,boost::winapi::LPCWSTR_ lpTimerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769477"></a>

## OpenWaitableTimerW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 50 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenWaitableTimerW(boost::winapi::DWORD_ dwDesiredAccess,boost::winapi::BOOL_ bInheritHandle,boost::winapi::LPCWSTR_ lpTimerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769478"></a>

## SetWaitableTimer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 56 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC SetWaitableTimer(boost::winapi::HANDLE_ hTimer,const::_LARGE_INTEGER * lpDueTime,boost::winapi::LONG_ lPeriod,PTIMERAPCROUTINE pfnCompletionRoutine,boost::winapi::LPVOID_ lpArgToCompletionRoutine,boost::winapi::BOOL_ fResume)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769479"></a>

## CancelWaitableTimer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 65 · prototype

```
BOOST_WINAPI_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CancelWaitableTimer(boost::winapi::HANDLE_ hTimer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769480"></a>

## boost::winapi::CreateWaitableTimerA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 100 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateWaitableTimerA(PSECURITY_ATTRIBUTES_ lpTimerAttributes,BOOL_ bManualReset,LPCSTR_ lpTimerName)
```

AST · строки 100–103

```
102 Возвращает ::CreateWaitableTimerA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpTimerAttributes), bManualReset, lpTimerName)
```

<a id="sym-1769481"></a>

## boost::winapi::CreateWaitableTimerW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 106 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::CreateWaitableTimerW(PSECURITY_ATTRIBUTES_ lpTimerAttributes,BOOL_ bManualReset,LPCWSTR_ lpTimerName)
```

AST · строки 106–109

```
108 Возвращает ::CreateWaitableTimerW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpTimerAttributes), bManualReset, lpTimerName)
```

<a id="sym-1769482"></a>

## boost::winapi::SetWaitableTimer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 111 · function

```
BOOST_FORCEINLINE BOOL_ boost::winapi::SetWaitableTimer(HANDLE_ hTimer,const LARGE_INTEGER_ * lpDueTime,LONG_ lPeriod,PTIMERAPCROUTINE_ pfnCompletionRoutine,LPVOID_ lpArgToCompletionRoutine,BOOL_ fResume)
```

AST · строки 111–120

```
119 Возвращает ::SetWaitableTimer(hTimer, reinterpret_cast< const ::_LARGE_INTEGER* >(lpDueTime), lPeriod, pfnCompletionRoutine, lpArgToCompletionRoutine, fResume)
```

<a id="sym-1769483"></a>

## boost::winapi::create_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 123 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_waitable_timer(PSECURITY_ATTRIBUTES_ lpTimerAttributes,BOOL_ bManualReset,LPCSTR_ lpTimerName)
```

AST · строки 123–126

```
125 Возвращает ::CreateWaitableTimerA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpTimerAttributes), bManualReset, lpTimerName)
```

<a id="sym-1769484"></a>

## boost::winapi::create_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 129 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_waitable_timer(PSECURITY_ATTRIBUTES_ lpTimerAttributes,BOOL_ bManualReset,LPCWSTR_ lpTimerName)
```

AST · строки 129–132

```
131 Возвращает ::CreateWaitableTimerW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpTimerAttributes), bManualReset, lpTimerName)
```

<a id="sym-1769485"></a>

## boost::winapi::create_anonymous_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/winapi/waitable_timer.hpp, строка 134 · function

```
BOOST_FORCEINLINE HANDLE_ boost::winapi::create_anonymous_waitable_timer(PSECURITY_ATTRIBUTES_ lpTimerAttributes,BOOL_ bManualReset)
```

AST · строки 134–141

```
136 Ветка препроцессора — #ifdef BOOST_NO_ANSI_APIS
137   Возвращает ::CreateWaitableTimerW(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpTimerAttributes), bManualReset, 0)
138   Ветка препроцессора — #else
139     Возвращает ::CreateWaitableTimerA(reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpTimerAttributes), bManualReset, 0)
```

<a id="sym-1769486"></a>

## boost::xpressive::detail::throw_on_stack_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 42 · function

```
void boost::xpressive::detail::throw_on_stack_error(bool stack_error)
```

Передаёт управление BOOST_XPR_ENSURE_ с аргументами !stack_error, regex_constants::error_stack, "Regex stack space exhausted". Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает BOOST_XPR_ENSURE_(!stack_error, regex_constants::error_stack, "Regex stack space exhausted")
```

<a id="sym-1769487"></a>

## boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 72 · prototype

```
boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT(regex_constants::syntax_option_type,ECMAScript=regex_constants::ECMAScript)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769488"></a>

## boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 73 · prototype

```
boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT(regex_constants::syntax_option_type,icase=regex_constants::icase_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769489"></a>

## boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 74 · prototype

```
boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT(regex_constants::syntax_option_type,nosubs=regex_constants::nosubs)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769490"></a>

## boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 75 · prototype

```
boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT(regex_constants::syntax_option_type,optimize=regex_constants::optimize)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769491"></a>

## boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 76 · prototype

```
boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT(regex_constants::syntax_option_type,collate=regex_constants::collate)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769492"></a>

## boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 77 · prototype

```
boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT(regex_constants::syntax_option_type,single_line=regex_constants::single_line)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769493"></a>

## boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 78 · prototype

```
boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT(regex_constants::syntax_option_type,not_dot_null=regex_constants::not_dot_null)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769494"></a>

## boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 79 · prototype

```
boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT(regex_constants::syntax_option_type,not_dot_newline=regex_constants::not_dot_newline)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769495"></a>

## boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 80 · prototype

```
boost::xpressive::basic_regex::BOOST_STATIC_CONSTANT(regex_constants::syntax_option_type,ignore_white_space=regex_constants::ignore_white_space)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769496"></a>

## boost::xpressive::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 84 · function

```
boost::xpressive::basic_regex::basic_regex()
```

AST · строки 84–87

```
85 Инициализирует — : base_type()
86 Пустое тело функции.
```

<a id="sym-1769497"></a>

## boost::xpressive::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 92 · function

```
boost::xpressive::basic_regex::basic_regex(basic_regex<BidiIter> const & that)
```

AST · строки 92–95

```
93 Инициализирует — : base_type(that)
94 Пустое тело функции.
```

<a id="sym-1769498"></a>

## boost::xpressive::basic_regex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 101 · function

```
basic_regex<BidiIter> & boost::xpressive::basic_regex::operator =(basic_regex<BidiIter> const & that)
```

Границы Ctags · строки 101–105

```
103 Записывает в proto::value(*this) значение proto::value(that)
104 Возвращает *this
```

<a id="sym-1769499"></a>

## boost::xpressive::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 114 · function

```
boost::xpressive::basic_regex::basic_regex(Expr const & expr)
```

AST · строки 114–119

```
115 Инициализирует — : base_type()
117 Вызывает BOOST_XPRESSIVE_CHECK_REGEX(Expr, char_type)
118 Вызывает this->compile_(expr, is_valid_regex<Expr, char_type>())
```

<a id="sym-1769500"></a>

## boost::xpressive::basic_regex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 130 · function

```
basic_regex<BidiIter> & boost::xpressive::basic_regex::operator =(Expr const & expr)
```

Границы Ctags · строки 130–135

```
132 Вызывает BOOST_XPRESSIVE_CHECK_REGEX(Expr, char_type)
133 Вызывает this->compile_(expr, is_valid_regex<Expr, char_type>())
134 Возвращает *this
```

<a id="sym-1769501"></a>

## boost::xpressive::basic_regex::mark_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 139 · function

```
std::size_t boost::xpressive::basic_regex::mark_count() const
```

AST · строки 139–142

```
141 Возвращает proto::value(*this) ? proto::value(*this)->mark_count_ : 0
```

<a id="sym-1769502"></a>

## boost::xpressive::basic_regex::regex_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 146 · function

```
regex_id_type boost::xpressive::basic_regex::regex_id() const
```

AST · строки 146–149

```
148 Возвращает proto::value(*this) ? proto::value(*this)->xpr_.get() : 0
```

<a id="sym-1769503"></a>

## boost::xpressive::basic_regex::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 161 · function

```
void boost::xpressive::basic_regex::swap(basic_regex<BidiIter> & that)
```

AST · строки 161–164

```
163 Вызывает proto::value(*this).swap(proto::value(that))
```

<a id="sym-1769504"></a>

## boost::xpressive::basic_regex::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 183 · function

```
basic_regex<BidiIter> boost::xpressive::basic_regex::compile(InputIter begin,InputIter end,flag_type flags=regex_constants::ECMAScript)
```

AST · строки 183–186

```
185 Возвращает regex_compiler<BidiIter>().compile(begin, end, flags)
```

<a id="sym-1769505"></a>

## boost::xpressive::basic_regex::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 191 · function

```
basic_regex<BidiIter> boost::xpressive::basic_regex::compile(InputRange const & pat,flag_type flags=regex_constants::ECMAScript)
```

AST · строки 191–194

```
193 Возвращает regex_compiler<BidiIter>().compile(pat, flags)
```

<a id="sym-1769506"></a>

## boost::xpressive::basic_regex::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 198 · function

```
basic_regex<BidiIter> boost::xpressive::basic_regex::compile(char_type const * begin,flag_type flags=regex_constants::ECMAScript)
```

AST · строки 198–201

```
200 Возвращает regex_compiler<BidiIter>().compile(begin, flags)
```

<a id="sym-1769507"></a>

## boost::xpressive::basic_regex::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 205 · function

```
basic_regex<BidiIter> boost::xpressive::basic_regex::compile(char_type const * begin,std::size_t len,flag_type flags)
```

AST · строки 205–208

```
207 Возвращает regex_compiler<BidiIter>().compile(begin, len, flags)
```

<a id="sym-1769508"></a>

## boost::xpressive::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 222 · prototype

```
boost::xpressive::basic_regex::basic_regex(char_type const *)
```

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1769509"></a>

## boost::xpressive::basic_regex::basic_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 224 · prototype

```
boost::xpressive::basic_regex::basic_regex(string_type const &)
```

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1769510"></a>

## boost::xpressive::basic_regex::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 227 · function

```
bool boost::xpressive::basic_regex::match_(detail::match_state<BidiIter> & state) const
```

AST · строки 227–245

```
229 Ветка препроцессора — #if BOOST_XPRESSIVE_HAS_MS_STACK_GUARD
230   Объявляет — bool success = false, stack_error = false;
231   Операция — __try { success = proto::value(*this)->xpr_->match(state); } __except(_exception_code() == 0xC00000FDUL) { stack_error = true; _resetstkoflw(); }
240   Вызывает detail::throw_on_stack_error(stack_error)
241   Возвращает success
242   Ветка препроцессора — #else
243     Возвращает proto::value(*this)->xpr_->match(state)
```

<a id="sym-1769511"></a>

## boost::xpressive::basic_regex::compile_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 250 · function

```
void boost::xpressive::basic_regex::compile_(Expr const & expr,mpl::true_)
```

AST · строки 250–253

```
252 Вызывает detail::static_compile(expr, proto::value(*this).get())
```

<a id="sym-1769512"></a>

## boost::xpressive::basic_regex::compile_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 258 · function

```
void boost::xpressive::basic_regex::compile_(Expr const &,mpl::false_)
```

AST · строки 258–260

```
259 Пустое тело функции.
```

<a id="sym-1769513"></a>

## boost::xpressive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/basic_regex.hpp, строка 288 · function

```
void boost::xpressive::swap(basic_regex<BidiIter> & left,basic_regex<BidiIter> & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает left.swap(right)
```

<a id="sym-1769514"></a>

## boost::xpressive::detail::core_access::get_hidden_mark_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 34 · function

```
std::size_t boost::xpressive::detail::core_access::get_hidden_mark_count(basic_regex<BidiIter> const & rex)
```

AST · строки 34–37

```
36 Возвращает proto::value(rex)->hidden_mark_count_
```

<a id="sym-1769515"></a>

## boost::xpressive::detail::core_access::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 39 · function

```
bool boost::xpressive::detail::core_access::match(basic_regex<BidiIter> const & rex,match_state<BidiIter> & state)
```

Возвращает результат rex.match_ с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает rex.match_(state)
```

<a id="sym-1769516"></a>

## boost::xpressive::detail::core_access::get_regex_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 45 · function

```
shared_ptr<detail::regex_impl<BidiIter>> const & boost::xpressive::detail::core_access::get_regex_impl(basic_regex<BidiIter> const & rex)
```

AST · строки 45–48

```
47 Возвращает proto::value(rex).get()
```

<a id="sym-1769517"></a>

## boost::xpressive::detail::core_access::init_sub_match_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 50 · function

```
void boost::xpressive::detail::core_access::init_sub_match_vector(sub_match_vector<BidiIter> & subs_vect,sub_match_impl<BidiIter> * subs_ptr,std::size_t size)
```

Передаёт управление subs_vect.init_ с аргументами subs_ptr, size. Сам вызов записан как отдельная инструкция.

AST · строки 50–58

```
57 Вызывает subs_vect.init_(subs_ptr, size)
```

<a id="sym-1769518"></a>

## boost::xpressive::detail::core_access::init_sub_match_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 60 · function

```
void boost::xpressive::detail::core_access::init_sub_match_vector(sub_match_vector<BidiIter> & subs_vect,sub_match_impl<BidiIter> * subs_ptr,std::size_t size,sub_match_vector<BidiIter> const & that)
```

Передаёт управление subs_vect.init_ с аргументами subs_ptr, size, that. Сам вызов записан как отдельная инструкция.

AST · строки 60–69

```
68 Вызывает subs_vect.init_(subs_ptr, size, that)
```

<a id="sym-1769519"></a>

## boost::xpressive::detail::core_access::init_match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 71 · function

```
void boost::xpressive::detail::core_access::init_match_results(match_results<BidiIter> & what,regex_id_type regex_id,intrusive_ptr<traits<char_type> const> const & tr,sub_match_impl<BidiIter> * sub_matches,std::size_t size,std::vector<named_mark<char_type>> const & named_marks)
```

Передаёт управление what.init_ с аргументами regex_id, tr, sub_matches, size, named_marks. Сам вызов записан как отдельная инструкция.

AST · строки 71–82

```
81 Вызывает what.init_(regex_id, tr, sub_matches, size, named_marks)
```

<a id="sym-1769520"></a>

## boost::xpressive::detail::core_access::get_sub_match_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 84 · function

```
sub_match_vector<BidiIter> & boost::xpressive::detail::core_access::get_sub_match_vector(match_results<BidiIter> & what)
```

Границы Ctags · строки 84–87

```
86 Возвращает what.sub_matches_
```

<a id="sym-1769521"></a>

## boost::xpressive::detail::core_access::get_sub_matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 89 · function

```
sub_match_impl<BidiIter> * boost::xpressive::detail::core_access::get_sub_matches(sub_match_vector<BidiIter> & subs)
```

AST · строки 89–92

```
91 Возвращает subs.sub_matches_
```

<a id="sym-1769522"></a>

## boost::xpressive::detail::core_access::get_extras

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 94 · function

```
results_extras<BidiIter> & boost::xpressive::detail::core_access::get_extras(match_results<BidiIter> & what)
```

Возвращает результат what.get_extras_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–97

```
96 Возвращает what.get_extras_()
```

<a id="sym-1769523"></a>

## boost::xpressive::detail::core_access::get_nested_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 99 · function

```
nested_results<BidiIter> & boost::xpressive::detail::core_access::get_nested_results(match_results<BidiIter> & what)
```

Границы Ctags · строки 99–102

```
101 Возвращает what.nested_results_
```

<a id="sym-1769524"></a>

## boost::xpressive::detail::core_access::get_action_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 104 · function

```
action_args_type & boost::xpressive::detail::core_access::get_action_args(match_results<BidiIter> & what)
```

Границы Ctags · строки 104–107

```
106 Возвращает what.args_
```

<a id="sym-1769525"></a>

## boost::xpressive::detail::core_access::set_prefix_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 109 · function

```
void boost::xpressive::detail::core_access::set_prefix_suffix(match_results<BidiIter> & what,BidiIter begin,BidiIter end)
```

Передаёт управление what.set_prefix_suffix_ с аргументами begin, end. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает what.set_prefix_suffix_(begin, end)
```

<a id="sym-1769526"></a>

## boost::xpressive::detail::core_access::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 114 · function

```
void boost::xpressive::detail::core_access::reset(match_results<BidiIter> & what)
```

Передаёт управление what.reset_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает what.reset_()
```

<a id="sym-1769527"></a>

## boost::xpressive::detail::core_access::set_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 119 · function

```
void boost::xpressive::detail::core_access::set_base(match_results<BidiIter> & what,BidiIter base)
```

Передаёт управление what.set_base_ с аргументами base. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает what.set_base_(base)
```

<a id="sym-1769528"></a>

## boost::xpressive::detail::core_access::get_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/access.hpp, строка 124 · function

```
BidiIter boost::xpressive::detail::core_access::get_base(match_results<BidiIter> & what)
```

AST · строки 124–127

```
126 Возвращает *what.base_
```

<a id="sym-1769529"></a>

## boost::xpressive::detail::actionable::~actionable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/action.hpp, строка 27 · function

```
boost::xpressive::detail::actionable::~actionable()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1769530"></a>

## boost::xpressive::detail::actionable::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/action.hpp, строка 28 · function

```
void boost::xpressive::detail::actionable::execute(action_args_type *) const
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1769531"></a>

## boost::xpressive::detail::actionable::actionable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/action.hpp, строка 30 · function

```
boost::xpressive::detail::actionable::actionable()
```

AST · строки 30–32

```
31 Инициализирует — : next(0)
32 Пустое тело функции.
```

<a id="sym-1769532"></a>

## boost::xpressive::detail::xpression_adaptor::xpression_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/adaptor.hpp, строка 39 · function

```
boost::xpressive::detail::xpression_adaptor::xpression_adaptor(Xpr const & xpr)
```

Границы Ctags · строки 39–47

```
46 Пустое тело функции.
```

<a id="sym-1769533"></a>

## boost::xpressive::detail::xpression_adaptor::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/adaptor.hpp, строка 49 · function

```
bool boost::xpressive::detail::xpression_adaptor::match(match_state<iterator_type> & state) const
```

AST · строки 49–53

```
51 Операция — typedef typename boost::unwrap_reference<Xpr const>::type xpr_type;
52 Возвращает implicit_cast<xpr_type &>(this->xpr_).match(state)
```

<a id="sym-1769534"></a>

## boost::xpressive::detail::xpression_adaptor::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/adaptor.hpp, строка 55 · function

```
void boost::xpressive::detail::xpression_adaptor::link(xpression_linker<char_type> & linker) const
```

Передаёт управление this->xpr_.link с аргументами linker. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает this->xpr_.link(linker)
```

<a id="sym-1769535"></a>

## boost::xpressive::detail::xpression_adaptor::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/adaptor.hpp, строка 60 · function

```
void boost::xpressive::detail::xpression_adaptor::peek(xpression_peeker<char_type> & peeker) const
```

Передаёт управление this->xpr_.peek с аргументами peeker. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает this->xpr_.peek(peeker)
```

<a id="sym-1769536"></a>

## boost::xpressive::detail::xpression_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/adaptor.hpp, строка 66 · prototype

```
xpression_adaptor & boost::xpressive::detail::xpression_adaptor::operator =(xpression_adaptor const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769537"></a>

## boost::xpressive::detail::make_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/adaptor.hpp, строка 73 · function

```
intrusive_ptr<Base const> boost::xpressive::detail::make_adaptor(Xpr const & xpr)
```

AST · строки 73–76

```
75 Возвращает intrusive_ptr<Base const>(new xpression_adaptor<Xpr, Base>(xpr))
```

<a id="sym-1769538"></a>

## boost::xpressive::detail::boyer_moore_finder::boyer_moore_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 34 · function

```
boost::xpressive::detail::boyer_moore_finder::boyer_moore_finder(char_type const * begin,char_type const * end,Traits const & tr,bool icase)
```

AST · строки 34–37

```
35 Инициализирует — : bm_(begin, end, tr, icase)
36 Пустое тело функции.
```

<a id="sym-1769539"></a>

## boost::xpressive::detail::boyer_moore_finder::ok_for_partial_matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 39 · function

```
bool boost::xpressive::detail::boyer_moore_finder::ok_for_partial_matches() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–42

```
41 Возвращает false
```

<a id="sym-1769540"></a>

## boost::xpressive::detail::boyer_moore_finder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 44 · function

```
bool boost::xpressive::detail::boyer_moore_finder::operator ()(match_state<BidiIter> & state) const
```

AST · строки 44–49

```
46 Объявляет — Traits const &tr = traits_cast<Traits>(state);
47 Записывает в state.cur_ значение this->bm_.find(state.cur_, state.end_, tr)
48 Возвращает state.cur_ != state.end_
```

<a id="sym-1769541"></a>

## boost::xpressive::detail::boyer_moore_finder::boyer_moore_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 52 · prototype

```
boost::xpressive::detail::boyer_moore_finder::boyer_moore_finder(boyer_moore_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769542"></a>

## boost::xpressive::detail::boyer_moore_finder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 53 · prototype

```
boyer_moore_finder & boost::xpressive::detail::boyer_moore_finder::operator =(boyer_moore_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769543"></a>

## boost::xpressive::detail::hash_peek_finder::hash_peek_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 67 · function

```
boost::xpressive::detail::hash_peek_finder::hash_peek_finder(hash_peek_bitset<char_type> const & bset)
```

AST · строки 67–70

```
68 Инициализирует — : bset_(bset)
69 Пустое тело функции.
```

<a id="sym-1769544"></a>

## boost::xpressive::detail::hash_peek_finder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 72 · function

```
bool boost::xpressive::detail::hash_peek_finder::operator ()(match_state<BidiIter> & state) const
```

AST · строки 72–79

```
74 Объявляет — Traits const &tr = traits_cast<Traits>(state);
75 Записывает в state.cur_ значение (this->bset_.icase() ? this->find_(state.cur_, state.end_, tr, mpl::true_()) : this->find_(state.cur_, state.end_, tr, mpl::false_()))
78 Возвращает state.cur_ != state.end_
```

<a id="sym-1769545"></a>

## boost::xpressive::detail::hash_peek_finder::hash_peek_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 82 · prototype

```
boost::xpressive::detail::hash_peek_finder::hash_peek_finder(hash_peek_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769546"></a>

## boost::xpressive::detail::hash_peek_finder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 83 · prototype

```
hash_peek_finder & boost::xpressive::detail::hash_peek_finder::operator =(hash_peek_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769547"></a>

## boost::xpressive::detail::hash_peek_finder::find_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 86 · function

```
BidiIter boost::xpressive::detail::hash_peek_finder::find_(BidiIter begin,BidiIter end,Traits const & tr,ICase) const
```

AST · строки 86–91

```
88 Цикл — for(; begin != end && !this->bset_.test(*begin, tr, ICase()); ++begin)
89   Операция — ;
90 Возвращает begin
```

<a id="sym-1769548"></a>

## boost::xpressive::detail::line_start_finder::line_start_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 107 · function

```
boost::xpressive::detail::line_start_finder::line_start_finder(Traits const & tr)
```

AST · строки 107–110

```
108 Инициализирует — : newline_(lookup_classname(tr, "newline"))
109 Пустое тело функции.
```

<a id="sym-1769549"></a>

## boost::xpressive::detail::line_start_finder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 112 · function

```
bool boost::xpressive::detail::line_start_finder::operator ()(match_state<BidiIter> & state) const
```

AST · строки 112–134

```
114 Если (state.bos() && state.flags_.match_bol_)
116   Возвращает true
119 Объявляет — Traits const &tr = traits_cast<Traits>(state);
120 Объявляет — BidiIter cur = state.cur_;
121 Объявляет — BidiIter const end = state.end_;
122 Вызывает std::advance(cur, static_cast<diff_type>(-!state.bos()))
124 Цикл — for(; cur != end; ++cur)
126   Если (tr.isctype(*cur, this->newline_))
128     Записывает в state.cur_ значение ++cur
129     Возвращает true
133 Возвращает false
```

<a id="sym-1769550"></a>

## boost::xpressive::detail::line_start_finder::line_start_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 137 · prototype

```
boost::xpressive::detail::line_start_finder::line_start_finder(line_start_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769551"></a>

## boost::xpressive::detail::line_start_finder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 138 · prototype

```
line_start_finder & boost::xpressive::detail::line_start_finder::operator =(line_start_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769552"></a>

## boost::xpressive::detail::line_start_finder::line_start_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 154 · function

```
boost::xpressive::detail::line_start_finder::line_start_finder(Traits const & tr)
```

AST · строки 154–161

```
156 Объявляет — char_class_type newline = lookup_classname(tr, "newline");
157 Цикл — for(int j = 0; j < 256; ++j)
159   Записывает в this->bits_[j] значение tr.isctype(static_cast<char_type>(static_cast<unsigned char>(j)), newline)
```

<a id="sym-1769553"></a>

## boost::xpressive::detail::line_start_finder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 163 · function

```
bool boost::xpressive::detail::line_start_finder::operator ()(match_state<BidiIter> & state) const
```

AST · строки 163–184

```
165 Если (state.bos() && state.flags_.match_bol_)
167   Возвращает true
170 Объявляет — BidiIter cur = state.cur_;
171 Объявляет — BidiIter const end = state.end_;
172 Вызывает std::advance(cur, static_cast<diff_type>(-!state.bos()))
174 Цикл — for(; cur != end; ++cur)
176   Если (this->bits_[static_cast<unsigned char>(*cur)])
178     Записывает в state.cur_ значение ++cur
179     Возвращает true
183 Возвращает false
```

<a id="sym-1769554"></a>

## boost::xpressive::detail::line_start_finder::line_start_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 187 · prototype

```
boost::xpressive::detail::line_start_finder::line_start_finder(line_start_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769555"></a>

## boost::xpressive::detail::line_start_finder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 188 · prototype

```
line_start_finder & boost::xpressive::detail::line_start_finder::operator =(line_start_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769556"></a>

## boost::xpressive::detail::leading_simple_repeat_finder::leading_simple_repeat_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 200 · function

```
boost::xpressive::detail::leading_simple_repeat_finder::leading_simple_repeat_finder()
```

AST · строки 200–202

```
201 Инициализирует — : finder<BidiIter>()
202 Пустое тело функции.
```

<a id="sym-1769557"></a>

## boost::xpressive::detail::leading_simple_repeat_finder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 204 · function

```
bool boost::xpressive::detail::leading_simple_repeat_finder::operator ()(match_state<BidiIter> & state) const
```

AST · строки 204–208

```
206 Записывает в state.cur_ значение state.next_search_
207 Возвращает true
```

<a id="sym-1769558"></a>

## boost::xpressive::detail::leading_simple_repeat_finder::leading_simple_repeat_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 211 · prototype

```
boost::xpressive::detail::leading_simple_repeat_finder::leading_simple_repeat_finder(leading_simple_repeat_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769559"></a>

## boost::xpressive::detail::leading_simple_repeat_finder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/finder.hpp, строка 212 · prototype

```
leading_simple_repeat_finder & boost::xpressive::detail::leading_simple_repeat_finder::operator =(leading_simple_repeat_finder const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769560"></a>

## boost::xpressive::detail::push_context_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/flow_control.hpp, строка 28 · function

```
bool boost::xpressive::detail::push_context_match(regex_impl<BidiIter> const & impl,match_state<BidiIter> & state,matchable<BidiIter> const & next)
```

AST · строки 28–50

```
38 Если (state.is_active_regex(impl) && state.cur_ == state.sub_match(0).begin_)
40   Возвращает next.match(state)
44 Объявляет — match_context<BidiIter> context = state.push_context(impl, next, context);
45 Вызывает detail::ignore_unused(context)
49 Возвращает state.pop_context(impl, impl.xpr_->match(state))
```

<a id="sym-1769561"></a>

## boost::xpressive::detail::pop_context_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/flow_control.hpp, строка 56 · function

```
bool boost::xpressive::detail::pop_context_match(match_state<BidiIter> & state)
```

AST · строки 56–69

```
60 Операция — match_context<BidiIter> &context(*state.context_.prev_context_)
61 Вызывает state.swap_context(context)
64 Объявляет — bool success = context.next_ptr_->match(state);
67 Вызывает state.swap_context(context)
68 Возвращает success
```

<a id="sym-1769562"></a>

## boost::xpressive::detail::ignore_unused_icase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/icase.hpp, строка 34 · function

```
void boost::xpressive::detail::ignore_unused_icase()
```

Передаёт управление detail::ignore_unused с аргументами icase. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает detail::ignore_unused(icase)
```

<a id="sym-1769563"></a>

## boost::xpressive::detail::icase_modifier::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 63 · function

```
apply<Visitor>::type boost::xpressive::detail::icase_modifier::call(Visitor & visitor)
```

AST с фрагментами · строки 63–66

```
65 Возвращает typename apply<Visitor>::type(visitor.traits(), visitor.self())
```

<a id="sym-1769564"></a>

## boost::xpressive::detail::locale_modifier::locale_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 106 · function

```
boost::xpressive::detail::locale_modifier::locale_modifier(Locale const & loc)
```

AST · строки 106–109

```
107 Инициализирует — : loc_(loc)
108 Пустое тело функции.
```

<a id="sym-1769565"></a>

## boost::xpressive::detail::locale_modifier::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 123 · function

```
apply<Visitor>::type boost::xpressive::detail::locale_modifier::call(Visitor & visitor) const
```

AST с фрагментами · строки 123–126

```
125 Возвращает typename apply<Visitor>::type(this->loc_, visitor.self())
```

<a id="sym-1769566"></a>

## boost::xpressive::detail::locale_modifier::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 128 · function

```
Locale boost::xpressive::detail::locale_modifier::getloc() const
```

AST · строки 128–131

```
130 Возвращает this->loc_
```

<a id="sym-1769567"></a>

## boost::xpressive::detail::xpression_linker::xpression_linker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 144 · function

```
boost::xpressive::detail::xpression_linker::xpression_linker(Traits const & tr)
```

AST · строки 144–150

```
145 Инициализирует — : back_stack_() , traits_(&tr) , traits_type_(&typeid(Traits)) , has_backrefs_(false)
149 Пустое тело функции.
```

<a id="sym-1769568"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 153 · function

```
void boost::xpressive::detail::xpression_linker::accept(Matcher const &,void const *)
```

AST · строки 153–156

```
154 Пустое тело функции.
```

<a id="sym-1769569"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 159 · function

```
void boost::xpressive::detail::xpression_linker::accept(mark_matcher<Traits,ICase> const &,void const *)
```

Выполняет присваивание this->has_backrefs_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в this->has_backrefs_ значение true
```

<a id="sym-1769570"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 165 · function

```
void boost::xpressive::detail::xpression_linker::accept(action_matcher<Action> const &,void const *)
```

Выполняет присваивание this->has_backrefs_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в this->has_backrefs_ значение true
```

<a id="sym-1769571"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 171 · function

```
void boost::xpressive::detail::xpression_linker::accept(predicate_matcher<Predicate> const &,void const *)
```

Выполняет присваивание this->has_backrefs_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в this->has_backrefs_ значение true
```

<a id="sym-1769572"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 176 · function

```
void boost::xpressive::detail::xpression_linker::accept(repeat_begin_matcher const &,void const * next)
```

Передаёт управление this->back_stack_.push с аргументами next. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает this->back_stack_.push(next)
```

<a id="sym-1769573"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 182 · function

```
void boost::xpressive::detail::xpression_linker::accept(repeat_end_matcher<Greedy> const & matcher,void const *)
```

AST · строки 182–186

```
184 Записывает в matcher.back_ значение this->back_stack_.top()
185 Вызывает this->back_stack_.pop()
```

<a id="sym-1769574"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 189 · function

```
void boost::xpressive::detail::xpression_linker::accept(alternate_matcher<Alternates,Traits> const & matcher,void const * next)
```

AST · строки 189–193

```
191 Объявляет — xpression_peeker<Char> peeker(matcher.bset_, this->get_traits<Traits>());
192 Вызывает this->alt_link(matcher.alternates_, next, &peeker)
```

<a id="sym-1769575"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 195 · function

```
void boost::xpressive::detail::xpression_linker::accept(alternate_end_matcher const & matcher,void const *)
```

AST · строки 195–199

```
197 Записывает в matcher.back_ значение this->back_stack_.top()
198 Вызывает this->back_stack_.pop()
```

<a id="sym-1769576"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 202 · function

```
void boost::xpressive::detail::xpression_linker::accept(optional_matcher<Xpr,Greedy> const & matcher,void const * next)
```

AST · строки 202–206

```
204 Вызывает this->back_stack_.push(next)
205 Вызывает matcher.xpr_.link(*this)
```

<a id="sym-1769577"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 209 · function

```
void boost::xpressive::detail::xpression_linker::accept(optional_mark_matcher<Xpr,Greedy> const & matcher,void const * next)
```

AST · строки 209–213

```
211 Вызывает this->back_stack_.push(next)
212 Вызывает matcher.xpr_.link(*this)
```

<a id="sym-1769578"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 216 · function

```
void boost::xpressive::detail::xpression_linker::accept(keeper_matcher<Xpr> const & matcher,void const *)
```

Передаёт управление matcher.xpr_.link с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает matcher.xpr_.link(*this)
```

<a id="sym-1769579"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 222 · function

```
void boost::xpressive::detail::xpression_linker::accept(lookahead_matcher<Xpr> const & matcher,void const *)
```

Передаёт управление matcher.xpr_.link с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает matcher.xpr_.link(*this)
```

<a id="sym-1769580"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 228 · function

```
void boost::xpressive::detail::xpression_linker::accept(lookbehind_matcher<Xpr> const & matcher,void const *)
```

Передаёт управление matcher.xpr_.link с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает matcher.xpr_.link(*this)
```

<a id="sym-1769581"></a>

## boost::xpressive::detail::xpression_linker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 234 · function

```
void boost::xpressive::detail::xpression_linker::accept(simple_repeat_matcher<Xpr,Greedy> const & matcher,void const *)
```

Передаёт управление matcher.xpr_.link с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает matcher.xpr_.link(*this)
```

<a id="sym-1769582"></a>

## boost::xpressive::detail::xpression_linker::has_backrefs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 240 · function

```
bool boost::xpressive::detail::xpression_linker::has_backrefs() const
```

AST · строки 240–243

```
242 Возвращает this->has_backrefs_
```

<a id="sym-1769583"></a>

## boost::xpressive::detail::xpression_linker::alt_branch_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 247 · function

```
void boost::xpressive::detail::xpression_linker::alt_branch_link(Xpr const & xpr,void const * next,xpression_peeker<Char> * peeker)
```

AST · строки 247–252

```
249 Вызывает this->back_stack_.push(next)
250 Вызывает xpr.link(*this)
251 Вызывает xpr.peek(*peeker)
```

<a id="sym-1769584"></a>

## boost::xpressive::detail::xpression_linker::alt_link_pred::alt_link_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 265 · function

```
boost::xpressive::detail::xpression_linker::alt_link_pred::alt_link_pred(xpression_linker<Char> * linker,xpression_peeker<Char> * peeker,void const * next)
```

AST · строки 265–275

```
271 Инициализирует — : linker_(linker) , peeker_(peeker) , next_(next)
274 Пустое тело функции.
```

<a id="sym-1769585"></a>

## boost::xpressive::detail::xpression_linker::alt_link_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 278 · function

```
void boost::xpressive::detail::xpression_linker::alt_link_pred::operator ()(Xpr const & xpr) const
```

Передаёт управление this->linker_->alt_branch_link с аргументами xpr, this->next_, this->peeker_. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает this->linker_->alt_branch_link(xpr, this->next_, this->peeker_)
```

<a id="sym-1769586"></a>

## boost::xpressive::detail::xpression_linker::alt_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 285 · function

```
void boost::xpressive::detail::xpression_linker::alt_link(alternates_vector<BidiIter> const & alternates,void const * next,xpression_peeker<Char> * peeker)
```

AST · строки 285–293

```
292 Вызывает std::for_each(alternates.begin(), alternates.end(), alt_link_pred(this, peeker, next))
```

<a id="sym-1769587"></a>

## boost::xpressive::detail::xpression_linker::alt_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 296 · function

```
void boost::xpressive::detail::xpression_linker::alt_link(fusion::sequence_base<Alternates> const & alternates,void const * next,xpression_peeker<Char> * peeker)
```

AST · строки 296–308

```
303 Ветка препроцессора — #if BOOST_VERSION >= 103500
304   Вызывает fusion::for_each(alternates.derived(), alt_link_pred(this, peeker, next))
305   Ветка препроцессора — #else
306     Вызывает fusion::for_each(alternates.cast(), alt_link_pred(this, peeker, next))
```

<a id="sym-1769588"></a>

## boost::xpressive::detail::xpression_linker::get_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/linker.hpp, строка 311 · function

```
Traits const & boost::xpressive::detail::xpression_linker::get_traits() const
```

Границы Ctags · строки 311–315

```
313 Вызывает BOOST_ASSERT(*this->traits_type_ == typeid(Traits))
314 Возвращает *static_cast<Traits const *>(this->traits_)
```

<a id="sym-1769589"></a>

## boost::xpressive::detail::list::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 43 · function

```
boost::xpressive::detail::list::node::node(T const & value)
```

AST · строки 43–45

```
44 Инициализирует — : _value(value)
45 Пустое тело функции.
```

<a id="sym-1769590"></a>

## boost::xpressive::detail::list::list_iterator::list_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 56 · function

```
boost::xpressive::detail::list::list_iterator::list_iterator(list_iterator<> const & it)
```

AST · строки 56–56

```
56 Инициализирует — : _node(it._node)
56 Пустое тело функции.
```

<a id="sym-1769591"></a>

## boost::xpressive::detail::list::list_iterator::list_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 57 · function

```
boost::xpressive::detail::list::list_iterator::list_iterator(node_base * n=0)
```

AST · строки 57–57

```
57 Инициализирует — : _node(n)
57 Пустое тело функции.
```

<a id="sym-1769592"></a>

## boost::xpressive::detail::list::list_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 61 · function

```
Ref boost::xpressive::detail::list::list_iterator::dereference() const
```

AST · строки 61–61

```
61 Возвращает static_cast<node *>(_node)->_value
```

<a id="sym-1769593"></a>

## boost::xpressive::detail::list::list_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 62 · function

```
void boost::xpressive::detail::list::list_iterator::increment()
```

Выполняет присваивание _node из _node->_next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в _node значение _node->_next
```

<a id="sym-1769594"></a>

## boost::xpressive::detail::list::list_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 63 · function

```
void boost::xpressive::detail::list::list_iterator::decrement()
```

Выполняет присваивание _node из _node->_prev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в _node значение _node->_prev
```

<a id="sym-1769595"></a>

## boost::xpressive::detail::list::list_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 64 · function

```
bool boost::xpressive::detail::list::list_iterator::equal(list_iterator const & it) const
```

Результат определяет оператор == для левого операнда _node и правого операнда it._node.

AST · строки 64–64

```
64 Возвращает _node == it._node
```

<a id="sym-1769596"></a>

## boost::xpressive::detail::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 77 · function

```
boost::xpressive::detail::list::list()
```

AST · строки 77–80

```
79 Записывает в _sentry._next значение _sentry._prev = &_sentry
```

<a id="sym-1769597"></a>

## boost::xpressive::detail::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 82 · function

```
boost::xpressive::detail::list::list(list const & that)
```

AST · строки 82–88

```
84 Записывает в _sentry._next значение _sentry._prev = &_sentry
85 Объявляет — const_iterator it = that.begin(), e = that.end();
86 Цикл — for( ; it != e; ++it)
87   Вызывает push_back(*it)
```

<a id="sym-1769598"></a>

## boost::xpressive::detail::list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 90 · function

```
list & boost::xpressive::detail::list::operator =(list const & that)
```

Границы Ctags · строки 90–94

```
92 Вызывает list(that).swap(*this)
93 Возвращает *this
```

<a id="sym-1769599"></a>

## boost::xpressive::detail::list::~list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 96 · function

```
boost::xpressive::detail::list::~list()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает clear()
```

<a id="sym-1769600"></a>

## boost::xpressive::detail::list::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 101 · function

```
void boost::xpressive::detail::list::clear()
```

AST · строки 101–105

```
103 Цикл с условием — while(!empty())
104   Вызывает pop_front()
```

<a id="sym-1769601"></a>

## boost::xpressive::detail::list::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 107 · function

```
void boost::xpressive::detail::list::swap(list & that)
```

AST · строки 107–113

```
109 Объявляет — list temp;
110 Вызывает temp.splice(temp.begin(), that)
111 Вызывает that.splice(that.begin(), *this)
112 Вызывает splice(begin(), temp)
```

<a id="sym-1769602"></a>

## boost::xpressive::detail::list::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 115 · function

```
void boost::xpressive::detail::list::push_front(T const & t)
```

AST · строки 115–124

```
117 Объявляет — node *new_node = new node(t);
119 Записывает в new_node->_next значение _sentry._next
120 Записывает в new_node->_prev значение &_sentry
122 Записывает в _sentry._next->_prev значение new_node
123 Записывает в _sentry._next значение new_node
```

<a id="sym-1769603"></a>

## boost::xpressive::detail::list::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 126 · function

```
void boost::xpressive::detail::list::push_back(T const & t)
```

AST · строки 126–135

```
128 Объявляет — node *new_node = new node(t);
130 Записывает в new_node->_next значение &_sentry
131 Записывает в new_node->_prev значение _sentry._prev
133 Записывает в _sentry._prev->_next значение new_node
134 Записывает в _sentry._prev значение new_node
```

<a id="sym-1769604"></a>

## boost::xpressive::detail::list::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 137 · function

```
void boost::xpressive::detail::list::pop_front()
```

AST · строки 137–144

```
139 Вызывает BOOST_ASSERT(!empty())
140 Объявляет — node *old_node = static_cast<node *>(_sentry._next);
141 Записывает в _sentry._next значение old_node->_next
142 Записывает в _sentry._next->_prev значение &_sentry
143 Операция — delete old_node
```

<a id="sym-1769605"></a>

## boost::xpressive::detail::list::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 146 · function

```
void boost::xpressive::detail::list::pop_back()
```

AST · строки 146–153

```
148 Вызывает BOOST_ASSERT(!empty())
149 Объявляет — node *old_node = static_cast<node *>(_sentry._prev);
150 Записывает в _sentry._prev значение old_node->_prev
151 Записывает в _sentry._prev->_next значение &_sentry
152 Операция — delete old_node
```

<a id="sym-1769606"></a>

## boost::xpressive::detail::list::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 155 · function

```
bool boost::xpressive::detail::list::empty() const
```

AST · строки 155–158

```
157 Возвращает _sentry._next == &_sentry
```

<a id="sym-1769607"></a>

## boost::xpressive::detail::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 160 · function

```
void boost::xpressive::detail::list::splice(iterator it,list & x)
```

AST · строки 160–172

```
162 Если (x.empty())
163   Завершает вызов без значения
165 Записывает в x._sentry._prev->_next значение it._node
166 Записывает в x._sentry._next->_prev значение it._node->_prev
168 Записывает в it._node->_prev->_next значение x._sentry._next
169 Записывает в it._node->_prev значение x._sentry._prev
171 Записывает в x._sentry._prev значение x._sentry._next = &x._sentry
```

<a id="sym-1769608"></a>

## boost::xpressive::detail::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 174 · function

```
void boost::xpressive::detail::list::splice(iterator it,list &,iterator xit)
```

AST · строки 174–183

```
176 Записывает в xit._node->_prev->_next значение xit._node->_next
177 Записывает в xit._node->_next->_prev значение xit._node->_prev
179 Записывает в xit._node->_next значение it._node
180 Записывает в xit._node->_prev значение it._node->_prev
182 Записывает в it._node->_prev значение it._node->_prev->_next = xit._node
```

<a id="sym-1769609"></a>

## boost::xpressive::detail::list::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 185 · function

```
reference boost::xpressive::detail::list::front()
```

AST · строки 185–189

```
187 Вызывает BOOST_ASSERT(!empty())
188 Возвращает static_cast<node *>(_sentry._next)->_value
```

<a id="sym-1769610"></a>

## boost::xpressive::detail::list::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 191 · function

```
const_reference boost::xpressive::detail::list::front() const
```

AST · строки 191–195

```
193 Вызывает BOOST_ASSERT(!empty())
194 Возвращает static_cast<node *>(_sentry._next)->_value
```

<a id="sym-1769611"></a>

## boost::xpressive::detail::list::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 197 · function

```
reference boost::xpressive::detail::list::back()
```

AST · строки 197–201

```
199 Вызывает BOOST_ASSERT(!empty())
200 Возвращает static_cast<node *>(_sentry._prev)->_value
```

<a id="sym-1769612"></a>

## boost::xpressive::detail::list::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 203 · function

```
const_reference boost::xpressive::detail::list::back() const
```

AST · строки 203–207

```
205 Вызывает BOOST_ASSERT(!empty())
206 Возвращает static_cast<node *>(_sentry._prev)->_value
```

<a id="sym-1769613"></a>

## boost::xpressive::detail::list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 209 · function

```
iterator boost::xpressive::detail::list::begin()
```

Возвращает результат iterator с аргументами _sentry._next. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает iterator(_sentry._next)
```

<a id="sym-1769614"></a>

## boost::xpressive::detail::list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 214 · function

```
const_iterator boost::xpressive::detail::list::begin() const
```

Возвращает результат const_iterator с аргументами _sentry._next. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает const_iterator(_sentry._next)
```

<a id="sym-1769615"></a>

## boost::xpressive::detail::list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 219 · function

```
iterator boost::xpressive::detail::list::end()
```

Возвращает результат iterator с аргументами &_sentry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает iterator(&_sentry)
```

<a id="sym-1769616"></a>

## boost::xpressive::detail::list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 224 · function

```
const_iterator boost::xpressive::detail::list::end() const
```

AST · строки 224–227

```
226 Возвращает const_iterator(const_cast<node_base *>(&_sentry))
```

<a id="sym-1769617"></a>

## boost::xpressive::detail::list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 229 · function

```
size_type boost::xpressive::detail::list::size() const
```

AST · строки 229–232

```
231 Возвращает static_cast<size_type>(std::distance(begin(), end()))
```

<a id="sym-1769618"></a>

## boost::xpressive::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/list.hpp, строка 236 · function

```
void boost::xpressive::detail::swap(list<T> & lhs,list<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает lhs.swap(rhs)
```

<a id="sym-1769619"></a>

## boost::xpressive::detail::mem_ptr_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 96 · function

```
result_type boost::xpressive::detail::mem_ptr_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 96–105

```
98 Возвращает fusion::invoke<function_type>( proto::value(proto::child_c<0>(proto::right(expr))) , evaluated_args( fusion::push_front(fusion::pop_front(proto::right(expr)), boost::ref(proto::left(expr))) , proto::eval_fun<Context>(ctx) ) )
```

<a id="sym-1769620"></a>

## boost::xpressive::detail::mem_ptr_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 126 · function

```
result_type boost::xpressive::detail::mem_ptr_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 126–131

```
128 Возвращает proto::value(proto::right(expr))( proto::eval(proto::left(expr), ctx) )
```

<a id="sym-1769621"></a>

## boost::xpressive::detail::action_context::action_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 146 · function

```
boost::xpressive::detail::action_context::action_context(action_args_type * action_args)
```

AST · строки 146–148

```
147 Инициализирует — : action_args_(action_args)
148 Пустое тело функции.
```

<a id="sym-1769622"></a>

## boost::xpressive::detail::action_context::args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 150 · function

```
action_args_type const & boost::xpressive::detail::action_context::args() const
```

Границы Ctags · строки 150–153

```
152 Возвращает *this->action_args_
```

<a id="sym-1769623"></a>

## boost::xpressive::detail::action_context::eval_terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 165 · function

```
result_type boost::xpressive::detail::action_context::eval_terminal::operator ()(Expr & expr,action_context const &) const
```

AST · строки 165–168

```
167 Возвращает proto::value(expr).get()
```

<a id="sym-1769624"></a>

## boost::xpressive::detail::action_context::eval_terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 175 · function

```
result_type boost::xpressive::detail::action_context::eval_terminal::operator ()(Expr & expr,action_context const &) const
```

Возвращает результат proto::value с аргументами expr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает proto::value(expr)
```

<a id="sym-1769625"></a>

## boost::xpressive::detail::action_context::eval_terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 185 · function

```
result_type boost::xpressive::detail::action_context::eval_terminal::operator ()(Expr & expr,action_context const & ctx) const
```

AST · строки 185–198

```
187 Объявляет — action_args_type::const_iterator where_ = ctx.args().find(&typeid(proto::value(expr)));
188 Если (where_ == ctx.args().end())
190   Вызывает BOOST_THROW_EXCEPTION( regex_error( regex_constants::error_badarg , "An argument to an action was unspecified" ) )
197 Возвращает proto::value(expr).cast(where_->second)
```

<a id="sym-1769626"></a>

## boost::xpressive::detail::action_context::eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 228 · function

```
result_type boost::xpressive::detail::action_context::eval::operator ()(Expr const & expr,action_context const & ctx) const
```

AST · строки 228–233

```
230 Возвращает proto::value(proto::left(proto::child(expr))).t_ ? *proto::value(proto::left(proto::child(expr))).t_ : proto::eval(proto::right(proto::child(expr)), ctx)
```

<a id="sym-1769627"></a>

## boost::xpressive::detail::action::action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 254 · function

```
boost::xpressive::detail::action::action(Actor const & actor)
```

AST · строки 254–258

```
255 Инициализирует — : actionable() , actor_(actor)
257 Пустое тело функции.
```

<a id="sym-1769628"></a>

## boost::xpressive::detail::action::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 260 · function

```
void boost::xpressive::detail::action::execute(action_args_type * action_args) const
```

AST · строки 260–264

```
262 Объявляет — action_context const ctx(action_args);
263 Вызывает proto::eval(this->actor_, ctx)
```

<a id="sym-1769629"></a>

## boost::xpressive::detail::subreg_transform::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 284 · function

```
result_type boost::xpressive::detail::subreg_transform::impl::operator ()(typename impl::expr_param,typename impl::state_param state,typename impl::data_param data) const
```

Возвращает результат result_type::make с аргументами state.sub_matches_[ data ]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–291

```
290 Возвращает result_type::make(state.sub_matches_[ data ])
```

<a id="sym-1769630"></a>

## boost::xpressive::detail::mark_transform::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 308 · function

```
result_type boost::xpressive::detail::mark_transform::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param) const
```

AST · строки 308–315

```
314 Возвращает result_type::make(state.sub_matches_[ proto::value(expr).mark_number_ ])
```

<a id="sym-1769631"></a>

## boost::xpressive::detail::opt::opt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 328 · function

```
boost::xpressive::detail::opt::opt(T const * t)
```

AST · строки 328–330

```
329 Инициализирует — : t_(t)
330 Пустое тело функции.
```

<a id="sym-1769632"></a>

## boost::xpressive::detail::opt::operator reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 332 · function

```
boost::xpressive::detail::opt::operator reference() const
```

Границы Ctags · строки 332–336

```
334 Вызывает BOOST_XPR_ENSURE_(0 != this->t_, regex_constants::error_badattr, "Use of uninitialized regex attribute")
335 Возвращает *this->t_
```

<a id="sym-1769633"></a>

## boost::xpressive::detail::attr_transform::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 359 · function

```
result_type boost::xpressive::detail::attr_transform::impl::operator ()(typename impl::expr_param,typename impl::state_param state,typename impl::data_param) const
```

AST с фрагментами · строки 359–368

```
365 Объявляет — int slot = typename expr_type::proto_child0::nbr_type();
366 Объявляет — attr_type const *attr = static_cast<attr_type const *>(state.attr_context_.attr_slots_[slot-1]);
367 Возвращает result_type::make(opt<attr_type>(attr))
```

<a id="sym-1769634"></a>

## boost::xpressive::detail::attr_with_default_transform::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 388 · function

```
result_type boost::xpressive::detail::attr_with_default_transform::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST с фрагментами · строки 388–398

```
394 Объявляет — result_type that = { typename Grammar::template impl<Expr, State, Data>()(expr, state, data) };
397 Возвращает that
```

<a id="sym-1769635"></a>

## boost::xpressive::detail::by_ref_transform::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 418 · function

```
result_type boost::xpressive::detail::by_ref_transform::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param) const
```

AST · строки 418–425

```
424 Возвращает result_type::make(proto::value(expr))
```

<a id="sym-1769636"></a>

## boost::xpressive::detail::action_matcher::action_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 456 · function

```
boost::xpressive::detail::action_matcher::action_matcher(Actor const & actor,int sub)
```

AST · строки 456–460

```
457 Инициализирует — : sub_(sub) , actor_(actor)
459 Пустое тело функции.
```

<a id="sym-1769637"></a>

## boost::xpressive::detail::action_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/action_matcher.hpp, строка 463 · function

```
bool boost::xpressive::detail::action_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 463–492

```
466 Операция — typedef typename boost::result_of<BindActionArgs( Actor const & , match_state<BidiIter> & , int const & )>::type action_type;
474 Объявляет — action<action_type> actor(BindActionArgs()(this->actor_, state, this->sub_));
477 Объявляет — actionable const **action_list_tail = state.action_list_tail_;
478 Записывает в *state.action_list_tail_ значение &actor
479 Записывает в state.action_list_tail_ значение &actor.next
482 Если (next.match(state))
484   Возвращает true
487 Вызывает BOOST_ASSERT(0 == actor.next)
489 Записывает в *action_list_tail значение 0
490 Записывает в state.action_list_tail_ значение action_list_tail
491 Возвращает false
```

<a id="sym-1769638"></a>

## boost::xpressive::detail::alternate_end_matcher::alternate_end_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_end_matcher.hpp, строка 33 · function

```
boost::xpressive::detail::alternate_end_matcher::alternate_end_matcher()
```

AST · строки 33–36

```
34 Инициализирует — : back_(0)
35 Пустое тело функции.
```

<a id="sym-1769639"></a>

## boost::xpressive::detail::alternate_end_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_end_matcher.hpp, строка 39 · function

```
bool boost::xpressive::detail::alternate_end_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

Возвращает результат next.pop_match с аргументами state, this->back_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает next.pop_match(state, this->back_)
```

<a id="sym-1769640"></a>

## boost::xpressive::detail::alt_match_pred::alt_match_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_matcher.hpp, строка 43 · function

```
boost::xpressive::detail::alt_match_pred::alt_match_pred(match_state<BidiIter> & state)
```

AST · строки 43–46

```
44 Инициализирует — : state_(&state)
45 Пустое тело функции.
```

<a id="sym-1769641"></a>

## boost::xpressive::detail::alt_match_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_matcher.hpp, строка 49 · function

```
bool boost::xpressive::detail::alt_match_pred::operator ()(Xpr const & xpr) const
```

AST с фрагментами · строки 49–52

```
51 Возвращает xpr.BOOST_NESTED_TEMPLATE
51 Вызывает push_match<Next>(*this->state_)
```

<a id="sym-1769642"></a>

## boost::xpressive::detail::alt_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_matcher.hpp, строка 62 · function

```
bool boost::xpressive::detail::alt_match(alternates_vector<BidiIter> const & alts,match_state<BidiIter> & state,Next const &)
```

AST · строки 62–68

```
67 Возвращает detail::any(alts.begin(), alts.end(), alt_match_pred<BidiIter, Next>(state))
```

<a id="sym-1769643"></a>

## boost::xpressive::detail::alt_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_matcher.hpp, строка 71 · function

```
bool boost::xpressive::detail::alt_match(alternates_list<Head,Tail> const & alts,match_state<BidiIter> & state,Next const &)
```

AST · строки 71–77

```
76 Возвращает fusion::any(alts, alt_match_pred<BidiIter, Next>(state))
```

<a id="sym-1769644"></a>

## boost::xpressive::detail::alternate_matcher::alternate_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_matcher.hpp, строка 95 · function

```
boost::xpressive::detail::alternate_matcher::alternate_matcher(Alternates const & alternates=Alternates ())
```

AST · строки 95–99

```
96 Инициализирует — : alternates_(alternates) , bset_()
98 Пустое тело функции.
```

<a id="sym-1769645"></a>

## boost::xpressive::detail::alternate_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_matcher.hpp, строка 102 · function

```
bool boost::xpressive::detail::alternate_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 102–110

```
104 Если (!state.eos() && !this->can_match_(*state.cur_, traits_cast<Traits>(state)))
106   Возвращает false
109 Возвращает detail::alt_match(this->alternates_, state, next)
```

<a id="sym-1769646"></a>

## boost::xpressive::detail::alternate_matcher::get_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_matcher.hpp, строка 112 · function

```
detail::width boost::xpressive::detail::alternate_matcher::get_width() const
```

AST с фрагментами · строки 112–119

```
117 Вызывает BOOST_MPL_ASSERT_RELATION(unknown_width::value, !=, Alternates::width)
118 Возвращает Alternates::width
```

<a id="sym-1769647"></a>

## boost::xpressive::detail::alternate_matcher::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_matcher.hpp, строка 122 · prototype

```
alternate_matcher & boost::xpressive::detail::alternate_matcher::operator =(alternate_matcher const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769648"></a>

## boost::xpressive::detail::alternate_matcher::can_match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/alternate_matcher.hpp, строка 124 · function

```
bool boost::xpressive::detail::alternate_matcher::can_match_(char_type ch,Traits const & tr) const
```

Возвращает результат this->bset_.test с аргументами ch, tr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает this->bset_.test(ch, tr)
```

<a id="sym-1769649"></a>

## boost::xpressive::detail::any_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/any_matcher.hpp, строка 31 · function

```
BOOST_XPR_QUANT_STYLE (quant_fixed_width,1,true)bool boost::xpressive::detail::any_matcher::match(match_state<BidiIter> & state,Next const & next)
```

AST · строки 31–46

```
33 Если (state.eos())
35   Возвращает false
38 Операция — ++state.cur_
39 Если (next.match(state))
41   Возвращает true
44 Операция — --state.cur_
45 Возвращает false
```

<a id="sym-1769650"></a>

## boost::xpressive::detail::assert_bol_matcher::assert_bol_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_bol_matcher.hpp, строка 34 · function

```
boost::xpressive::detail::assert_bol_matcher::assert_bol_matcher(Traits const & tr)
```

AST · строки 34–37

```
35 Инициализирует — : assert_line_base<Traits>(tr)
36 Пустое тело функции.
```

<a id="sym-1769651"></a>

## boost::xpressive::detail::assert_bol_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_bol_matcher.hpp, строка 40 · function

```
bool boost::xpressive::detail::assert_bol_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 40–66

```
42 Если (state.bos())
44   Если (!state.flags_.match_bol_)
46     Возвращает false
49 Иначе
51   Объявляет — char_type ch = *boost::prior(state.cur_);
54   Если (!traits_cast<Traits>(state).isctype(ch, this->newline_))
56     Возвращает false
59   Иначе
59     Если (ch == this->cr_ && !state.eos() && *state.cur_ == this->nl_)
61       Возвращает false
65 Возвращает next.match(state)
```

<a id="sym-1769652"></a>

## boost::xpressive::detail::assert_bos_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_bos_matcher.hpp, строка 31 · function

```
BOOST_XPR_QUANT_STYLE (quant_none,0,true)bool boost::xpressive::detail::assert_bos_matcher::match(match_state<BidiIter> & state,Next const & next)
```

AST · строки 31–34

```
33 Возвращает state.bos() && next.match(state)
```

<a id="sym-1769653"></a>

## boost::xpressive::detail::assert_eol_matcher::assert_eol_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_eol_matcher.hpp, строка 34 · function

```
boost::xpressive::detail::assert_eol_matcher::assert_eol_matcher(Traits const & tr)
```

AST · строки 34–37

```
35 Инициализирует — : assert_line_base<Traits>(tr)
36 Пустое тело функции.
```

<a id="sym-1769654"></a>

## boost::xpressive::detail::assert_eol_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_eol_matcher.hpp, строка 40 · function

```
bool boost::xpressive::detail::assert_eol_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 40–66

```
42 Если (state.eos())
44   Если (!state.flags_.match_eol_)
46     Возвращает false
49 Иначе
51   Объявляет — char_type ch = *state.cur_;
54   Если (!traits_cast<Traits>(state).isctype(ch, this->newline_))
56     Возвращает false
59   Иначе
59     Если (ch == this->nl_ && (!state.bos() || state.flags_.match_prev_avail_) && *boost::prior(state.cur_) == this->cr_)
61       Возвращает false
65 Возвращает next.match(state)
```

<a id="sym-1769655"></a>

## boost::xpressive::detail::assert_eos_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_eos_matcher.hpp, строка 31 · function

```
BOOST_XPR_QUANT_STYLE (quant_none,0,true)bool boost::xpressive::detail::assert_eos_matcher::match(match_state<BidiIter> & state,Next const & next)
```

AST · строки 31–34

```
33 Возвращает state.eos() && next.match(state)
```

<a id="sym-1769656"></a>

## boost::xpressive::detail::assert_line_base::assert_line_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_line_base.hpp, строка 34 · function

```
boost::xpressive::detail::assert_line_base::assert_line_base(Traits const & tr)
```

AST · строки 34–39

```
35 Инициализирует — : newline_(lookup_classname(tr, "newline")) , nl_(tr.widen('\n')) , cr_(tr.widen('\r'))
38 Пустое тело функции.
```

<a id="sym-1769657"></a>

## boost::xpressive::detail::word_boundary::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_word_matcher.hpp, строка 32 · function

```
bool boost::xpressive::detail::word_boundary::eval(bool prevword,bool thisword,match_state<BidiIter> & state)
```

AST · строки 32–40

```
34 Если ((state.flags_.match_not_bow_ && state.bos()) || (state.flags_.match_not_eow_ && state.eos()))
36   Возвращает !IsBoundary::value
39 Возвращает IsBoundary::value == (prevword != thisword)
```

<a id="sym-1769658"></a>

## boost::xpressive::detail::word_begin::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_word_matcher.hpp, строка 49 · function

```
bool boost::xpressive::detail::word_begin::eval(bool prevword,bool thisword,match_state<BidiIter> & state)
```

AST · строки 49–57

```
51 Если (state.flags_.match_not_bow_ && state.bos())
53   Возвращает false
56 Возвращает !prevword && thisword
```

<a id="sym-1769659"></a>

## boost::xpressive::detail::word_end::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_word_matcher.hpp, строка 66 · function

```
bool boost::xpressive::detail::word_end::eval(bool prevword,bool thisword,match_state<BidiIter> & state)
```

AST · строки 66–74

```
68 Если (state.flags_.match_not_eow_ && state.eos())
70   Возвращает false
73 Возвращает prevword && !thisword
```

<a id="sym-1769660"></a>

## boost::xpressive::detail::assert_word_matcher::assert_word_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_word_matcher.hpp, строка 87 · function

```
boost::xpressive::detail::assert_word_matcher::assert_word_matcher(Traits const & tr)
```

AST · строки 87–91

```
88 Инициализирует — : word_(lookup_classname(tr, "w"))
90 Вызывает BOOST_ASSERT(0 != this->word_)
```

<a id="sym-1769661"></a>

## boost::xpressive::detail::assert_word_matcher::assert_word_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_word_matcher.hpp, строка 93 · function

```
boost::xpressive::detail::assert_word_matcher::assert_word_matcher(char_class_type word)
```

AST · строки 93–95

```
94 Инициализирует — : word_(word)
95 Пустое тело функции.
```

<a id="sym-1769662"></a>

## boost::xpressive::detail::assert_word_matcher::is_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_word_matcher.hpp, строка 97 · function

```
bool boost::xpressive::detail::assert_word_matcher::is_word(Traits const & tr,char_type ch) const
```

AST · строки 97–101

```
99 Вызывает detail::ignore_unused(tr)
100 Возвращает tr.isctype(tr.translate(ch), this->word_)
```

<a id="sym-1769663"></a>

## boost::xpressive::detail::assert_word_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_word_matcher.hpp, строка 104 · function

```
bool boost::xpressive::detail::assert_word_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 104–112

```
106 Объявляет — BidiIter cur = state.cur_;
107 Объявляет — bool const thisword = !state.eos() && this->is_word(traits_cast<Traits>(state), *cur);
108 Объявляет — bool const prevword = (!state.bos() || state.flags_.match_prev_avail_) && this->is_word(traits_cast<Traits>(state), *--cur);
111 Возвращает Cond::eval(prevword, thisword, state) && next.match(state)
```

<a id="sym-1769664"></a>

## boost::xpressive::detail::assert_word_matcher::word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/assert_word_matcher.hpp, строка 114 · function

```
char_class_type boost::xpressive::detail::assert_word_matcher::word() const
```

AST · строки 114–117

```
116 Возвращает this->word_
```

<a id="sym-1769665"></a>

## boost::xpressive::detail::attr_begin_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_begin_matcher.hpp, строка 31 · function

```
bool boost::xpressive::detail::attr_begin_matcher::match(match_state<BidiIter> & state,Next const & next)
```

AST · строки 31–45

```
33 Объявляет — void const *attr_slots[Nbr::value] = {};
34 Объявляет — attr_context old_attr_context = state.attr_context_;
35 Записывает в state.attr_context_.attr_slots_ значение attr_slots
36 Записывает в state.attr_context_.prev_attr_context_ значение &old_attr_context
38 Если (next.match(state))
40   Возвращает true
43 Записывает в state.attr_context_ значение old_attr_context
44 Возвращает false
```

<a id="sym-1769666"></a>

## boost::xpressive::detail::attr_end_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_end_matcher.hpp, строка 30 · function

```
bool boost::xpressive::detail::attr_end_matcher::match(match_state<BidiIter> & state,Next const & next)
```

AST · строки 30–42

```
32 Объявляет — attr_context old_attr_context = state.attr_context_;
33 Записывает в state.attr_context_ значение *old_attr_context.prev_attr_context_
35 Если (next.match(state))
37   Возвращает true
40 Записывает в state.attr_context_ значение old_attr_context
41 Возвращает false
```

<a id="sym-1769667"></a>

## boost::xpressive::detail::char_translate::char_translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_matcher.hpp, строка 36 · function

```
boost::xpressive::detail::char_translate::char_translate(Traits const & tr)
```

AST · строки 36–38

```
37 Инициализирует — : traits_(tr)
38 Пустое тело функции.
```

<a id="sym-1769668"></a>

## boost::xpressive::detail::char_translate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_matcher.hpp, строка 40 · function

```
char_type boost::xpressive::detail::char_translate::operator ()(char_type ch1) const
```

Возвращает результат this->traits_.translate с аргументами ch1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает this->traits_.translate(ch1)
```

<a id="sym-1769669"></a>

## boost::xpressive::detail::char_translate::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_matcher.hpp, строка 45 · prototype

```
char_translate & boost::xpressive::detail::char_translate::operator =(char_translate const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769670"></a>

## boost::xpressive::detail::char_translate::char_translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_matcher.hpp, строка 57 · function

```
boost::xpressive::detail::char_translate::char_translate(Traits const & tr)
```

AST · строки 57–59

```
58 Инициализирует — : traits_(tr)
59 Пустое тело функции.
```

<a id="sym-1769671"></a>

## boost::xpressive::detail::char_translate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_matcher.hpp, строка 61 · function

```
char_type boost::xpressive::detail::char_translate::operator ()(char_type ch1) const
```

Возвращает результат this->traits_.translate_nocase с аргументами ch1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает this->traits_.translate_nocase(ch1)
```

<a id="sym-1769672"></a>

## boost::xpressive::detail::char_translate::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_matcher.hpp, строка 66 · prototype

```
char_translate & boost::xpressive::detail::char_translate::operator =(char_translate const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769673"></a>

## boost::xpressive::detail::attr_matcher::attr_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_matcher.hpp, строка 78 · function

```
boost::xpressive::detail::attr_matcher::attr_matcher(int slot,Matcher const & matcher,Traits const & tr)
```

AST · строки 78–83

```
79 Инициализирует — : slot_(slot-1)
81 Объявляет — char_translate<Traits, ICase::value> trans(tr);
82 Вызывает this->sym_.load(matcher, trans)
```

<a id="sym-1769674"></a>

## boost::xpressive::detail::attr_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/attr_matcher.hpp, строка 86 · function

```
bool boost::xpressive::detail::attr_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 86–103

```
88 Объявляет — BidiIter tmp = state.cur_;
89 Объявляет — char_translate<Traits, ICase::value> trans(traits_cast<Traits>(state));
90 Объявляет — result_type const &result = this->sym_(state.cur_, state.end_, trans);
91 Если (result)
93   Объявляет — void const *old_slot = state.attr_context_.attr_slots_[this->slot_];
94   Записывает в state.attr_context_.attr_slots_[this->slot_] значение &*result
95   Если (next.match(state))
97     Возвращает true
99   Записывает в state.attr_context_.attr_slots_[this->slot_] значение old_slot
101 Записывает в state.cur_ значение tmp
102 Возвращает false
```

<a id="sym-1769675"></a>

## boost::xpressive::detail::charset_matcher::charset_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/charset_matcher.hpp, строка 34 · function

```
boost::xpressive::detail::charset_matcher::charset_matcher(CharSet const & charset=CharSet ())
```

AST · строки 34–37

```
35 Инициализирует — : charset_(charset)
36 Пустое тело функции.
```

<a id="sym-1769676"></a>

## boost::xpressive::detail::charset_matcher::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/charset_matcher.hpp, строка 39 · function

```
void boost::xpressive::detail::charset_matcher::inverse()
```

Передаёт управление this->charset_.inverse без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает this->charset_.inverse()
```

<a id="sym-1769677"></a>

## boost::xpressive::detail::charset_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/charset_matcher.hpp, строка 45 · function

```
bool boost::xpressive::detail::charset_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 45–60

```
47 Если (state.eos() || !this->charset_.test(*state.cur_, traits_cast<Traits>(state), icase_type()))
49   Возвращает false
52 Операция — ++state.cur_
53 Если (next.match(state))
55   Возвращает true
58 Операция — --state.cur_
59 Возвращает false
```

<a id="sym-1769678"></a>

## boost::xpressive::detail::end_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/end_matcher.hpp, строка 33 · function

```
bool boost::xpressive::detail::end_matcher::match(match_state<BidiIter> & state,Next const &)
```

AST · строки 33–74

```
35 Объявляет — BidiIter const tmp = state.cur_;
36 Объявляет — sub_match_impl<BidiIter> &s0 = state.sub_match(0);
37 Вызывает BOOST_ASSERT(!s0.matched)
42 Если (0 != state.context_.prev_context_)
44   Если (!pop_context_match(state))
46     Возвращает false
50   Записывает в s0.first значение s0.begin_
51   Записывает в s0.second значение tmp
52   Записывает в s0.matched значение true
54   Возвращает true
56 Иначе
56   Если ((state.flags_.match_all_ && !state.eos()) || (state.flags_.match_not_null_ && state.cur_ == s0.begin_))
59     Возвращает false
63 Записывает в s0.first значение s0.begin_
64 Записывает в s0.second значение tmp
65 Записывает в s0.matched значение true
68 Цикл — for(actionable const *actor = state.action_list_.next; 0 != actor; actor = actor->next)
70   Вызывает actor->execute(state.action_args_)
73 Возвращает true
```

<a id="sym-1769679"></a>

## boost::xpressive::detail::independent_end_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/end_matcher.hpp, строка 84 · function

```
bool boost::xpressive::detail::independent_end_matcher::match(match_state<BidiIter> & state,Next const &) const
```

AST · строки 84–93

```
87 Цикл — for(actionable const *actor = state.action_list_.next; 0 != actor; actor = actor->next)
89   Вызывает actor->execute(state.action_args_)
92 Возвращает true
```

<a id="sym-1769680"></a>

## boost::xpressive::detail::epsilon_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/epsilon_matcher.hpp, строка 31 · function

```
BOOST_XPR_QUANT_STYLE (quant_none,0,true)bool boost::xpressive::detail::epsilon_matcher::match(match_state<BidiIter> & state,Next const & next)
```

Возвращает результат next.match с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает next.match(state)
```

<a id="sym-1769681"></a>

## boost::xpressive::detail::keeper_matcher::keeper_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/keeper_matcher.hpp, строка 31 · function

```
boost::xpressive::detail::keeper_matcher::keeper_matcher(Xpr const & xpr,bool pure=Xpr::pure)
```

AST · строки 31–35

```
32 Инициализирует — : xpr_(xpr) , pure_(pure)
34 Пустое тело функции.
```

<a id="sym-1769682"></a>

## boost::xpressive::detail::keeper_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/keeper_matcher.hpp, строка 38 · function

```
bool boost::xpressive::detail::keeper_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 38–43

```
40 Возвращает Xpr::pure || this->pure_ ? this->match_(state, next, mpl::true_()) : this->match_(state, next, mpl::false_())
```

<a id="sym-1769683"></a>

## boost::xpressive::detail::keeper_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/keeper_matcher.hpp, строка 46 · function

```
bool boost::xpressive::detail::keeper_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::true_) const
```

AST · строки 46–62

```
48 Объявляет — BidiIter const tmp = state.cur_;
51 Если (!this->xpr_.match(state))
53   Возвращает false
55 Иначе
55   Если (next.match(state))
57     Возвращает true
60 Записывает в state.cur_ значение tmp
61 Возвращает false
```

<a id="sym-1769684"></a>

## boost::xpressive::detail::keeper_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/keeper_matcher.hpp, строка 65 · function

```
bool boost::xpressive::detail::keeper_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::false_) const
```

AST · строки 65–88

```
67 Объявляет — BidiIter const tmp = state.cur_;
70 Объявляет — memento<BidiIter> mem = save_sub_matches(state);
72 Если (!this->xpr_.match(state))
74   Вызывает restore_action_queue(mem, state)
75   Вызывает reclaim_sub_matches(mem, state, false)
76   Возвращает false
78 Вызывает restore_action_queue(mem, state)
79 Если (next.match(state))
81   Вызывает reclaim_sub_matches(mem, state, true)
82   Возвращает true
85 Вызывает restore_sub_matches(mem, state)
86 Записывает в state.cur_ значение tmp
87 Возвращает false
```

<a id="sym-1769685"></a>

## boost::xpressive::detail::literal_matcher::literal_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/literal_matcher.hpp, строка 36 · function

```
boost::xpressive::detail::literal_matcher::literal_matcher(char_type ch)
```

AST · строки 36–38

```
37 Инициализирует — : ch_(ch)
38 Пустое тело функции.
```

<a id="sym-1769686"></a>

## boost::xpressive::detail::literal_matcher::literal_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/literal_matcher.hpp, строка 40 · function

```
boost::xpressive::detail::literal_matcher::literal_matcher(char_type ch,Traits const & tr)
```

AST · строки 40–42

```
41 Инициализирует — : ch_(detail::translate(ch, tr, icase_type()))
42 Пустое тело функции.
```

<a id="sym-1769687"></a>

## boost::xpressive::detail::literal_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/literal_matcher.hpp, строка 45 · function

```
bool boost::xpressive::detail::literal_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 45–61

```
47 Если (state.eos() || Not::value == (detail::translate(*state.cur_, traits_cast<Traits>(state), icase_type()) == this->ch_))
50   Возвращает false
53 Операция — ++state.cur_
54 Если (next.match(state))
56   Возвращает true
59 Операция — --state.cur_
60 Возвращает false
```

<a id="sym-1769688"></a>

## boost::xpressive::detail::logical_newline_matcher::logical_newline_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/logical_newline_matcher.hpp, строка 33 · function

```
boost::xpressive::detail::logical_newline_matcher::logical_newline_matcher(Traits const & tr)
```

AST · строки 33–38

```
34 Инициализирует — : newline_(lookup_classname(tr, "newline")) , nl_(tr.widen('\n')) , cr_(tr.widen('\r'))
37 Пустое тело функции.
```

<a id="sym-1769689"></a>

## boost::xpressive::detail::logical_newline_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/logical_newline_matcher.hpp, строка 41 · function

```
bool boost::xpressive::detail::logical_newline_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 41–69

```
43 Если (state.eos())
45   Возвращает false
48 Объявляет — char_type ch = *state.cur_;
49 Если (traits_cast<Traits>(state).isctype(ch, this->newline_))
51   Операция — ++state.cur_
52   Если (this->cr_ == ch && !state.eos() && this->nl_ == *state.cur_)
54     Операция — ++state.cur_
55     Если (next.match(state))
57       Возвращает true
59     Операция — --state.cur_
61   Иначе
61     Если (next.match(state))
63       Возвращает true
66   Операция — --state.cur_
68 Возвращает false
```

<a id="sym-1769690"></a>

## boost::xpressive::detail::logical_newline_matcher::newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/logical_newline_matcher.hpp, строка 71 · function

```
char_class_type boost::xpressive::detail::logical_newline_matcher::newline() const
```

AST · строки 71–74

```
73 Возвращает this->newline_
```

<a id="sym-1769691"></a>

## boost::xpressive::detail::lookahead_matcher::lookahead_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookahead_matcher.hpp, строка 35 · function

```
boost::xpressive::detail::lookahead_matcher::lookahead_matcher(Xpr const & xpr,bool no,bool pure=Xpr::pure)
```

AST · строки 35–40

```
36 Инициализирует — : xpr_(xpr) , not_(no) , pure_(pure)
39 Пустое тело функции.
```

<a id="sym-1769692"></a>

## boost::xpressive::detail::lookahead_matcher::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookahead_matcher.hpp, строка 42 · function

```
void boost::xpressive::detail::lookahead_matcher::inverse()
```

AST · строки 42–45

```
44 Записывает в this->not_ значение !this->not_
```

<a id="sym-1769693"></a>

## boost::xpressive::detail::lookahead_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookahead_matcher.hpp, строка 48 · function

```
bool boost::xpressive::detail::lookahead_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 48–53

```
50 Возвращает Xpr::pure || this->pure_ ? this->match_(state, next, mpl::true_()) : this->match_(state, next, mpl::false_())
```

<a id="sym-1769694"></a>

## boost::xpressive::detail::lookahead_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookahead_matcher.hpp, строка 56 · function

```
bool boost::xpressive::detail::lookahead_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::true_) const
```

AST · строки 56–91

```
58 Объявляет — BidiIter const tmp = state.cur_;
60 Если (this->not_)
63   Объявляет — save_restore<bool> partial_match(state.found_partial_match_);
64   Вызывает detail::ignore_unused(partial_match)
66   Если (this->xpr_.match(state))
68     Записывает в state.cur_ значение tmp
69     Возвращает false
71   Иначе
71     Если (next.match(state))
73       Возвращает true
76 Иначе
78   Если (!this->xpr_.match(state))
80     Возвращает false
82   Записывает в state.cur_ значение tmp
83   Если (next.match(state))
85     Возвращает true
89 Вызывает BOOST_ASSERT(state.cur_ == tmp)
90 Возвращает false
```

<a id="sym-1769695"></a>

## boost::xpressive::detail::lookahead_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookahead_matcher.hpp, строка 94 · function

```
bool boost::xpressive::detail::lookahead_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::false_) const
```

AST · строки 94–142

```
96 Объявляет — BidiIter const tmp = state.cur_;
99 Объявляет — memento<BidiIter> mem = save_sub_matches(state);
101 Если (this->not_)
104   Объявляет — save_restore<bool> partial_match(state.found_partial_match_);
105   Вызывает detail::ignore_unused(partial_match)
107   Если (this->xpr_.match(state))
109     Вызывает restore_action_queue(mem, state)
110     Вызывает restore_sub_matches(mem, state)
111     Записывает в state.cur_ значение tmp
112     Возвращает false
114   Вызывает restore_action_queue(mem, state)
115   Если (next.match(state))
117     Вызывает reclaim_sub_matches(mem, state, true)
118     Возвращает true
120   Вызывает reclaim_sub_matches(mem, state, false)
122 Иначе
124   Если (!this->xpr_.match(state))
126     Вызывает restore_action_queue(mem, state)
127     Вызывает reclaim_sub_matches(mem, state, false)
128     Возвращает false
130   Записывает в state.cur_ значение tmp
131   Вызывает restore_action_queue(mem, state)
132   Если (next.match(state))
134     Вызывает reclaim_sub_matches(mem, state, true)
135     Возвращает true
137   Вызывает restore_sub_matches(mem, state)
140 Вызывает BOOST_ASSERT(state.cur_ == tmp)
141 Возвращает false
```

<a id="sym-1769696"></a>

## boost::xpressive::detail::lookbehind_matcher::lookbehind_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookbehind_matcher.hpp, строка 36 · function

```
boost::xpressive::detail::lookbehind_matcher::lookbehind_matcher(Xpr const & xpr,std::size_t wid,bool no,bool pure=Xpr::pure)
```

AST · строки 36–44

```
37 Инициализирует — : xpr_(xpr) , not_(no) , pure_(pure) , width_(wid)
42 Вызывает BOOST_XPR_ENSURE_(!is_unknown(this->width_), regex_constants::error_badlookbehind, "Variable-width look-behind assertions are not supported")
```

<a id="sym-1769697"></a>

## boost::xpressive::detail::lookbehind_matcher::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookbehind_matcher.hpp, строка 46 · function

```
void boost::xpressive::detail::lookbehind_matcher::inverse()
```

AST · строки 46–49

```
48 Записывает в this->not_ значение !this->not_
```

<a id="sym-1769698"></a>

## boost::xpressive::detail::lookbehind_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookbehind_matcher.hpp, строка 52 · function

```
bool boost::xpressive::detail::lookbehind_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 52–57

```
54 Возвращает Xpr::pure || this->pure_ ? this->match_(state, next, mpl::true_()) : this->match_(state, next, mpl::false_())
```

<a id="sym-1769699"></a>

## boost::xpressive::detail::lookbehind_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookbehind_matcher.hpp, строка 60 · function

```
bool boost::xpressive::detail::lookbehind_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::true_) const
```

AST · строки 60–99

```
62 Операция — typedef typename iterator_difference<BidiIter>::type difference_type;
63 Объявляет — BidiIter const tmp = state.cur_;
64 Если (!detail::advance_to(state.cur_, -static_cast<difference_type>(this->width_), state.begin_))
66   Записывает в state.cur_ значение tmp
67   Возвращает this->not_ ? next.match(state) : false
70 Если (this->not_)
72   Если (this->xpr_.match(state))
74     Вызывает BOOST_ASSERT(state.cur_ == tmp)
75     Возвращает false
77   Записывает в state.cur_ значение tmp
78   Если (next.match(state))
80     Возвращает true
83 Иначе
85   Если (!this->xpr_.match(state))
87     Записывает в state.cur_ значение tmp
88     Возвращает false
90   Вызывает BOOST_ASSERT(state.cur_ == tmp)
91   Если (next.match(state))
93     Возвращает true
97 Вызывает BOOST_ASSERT(state.cur_ == tmp)
98 Возвращает false
```

<a id="sym-1769700"></a>

## boost::xpressive::detail::lookbehind_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/lookbehind_matcher.hpp, строка 102 · function

```
bool boost::xpressive::detail::lookbehind_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::false_) const
```

AST · строки 102–158

```
104 Операция — typedef typename iterator_difference<BidiIter>::type difference_type;
105 Объявляет — BidiIter const tmp = state.cur_;
106 Если (!detail::advance_to(state.cur_, -static_cast<difference_type>(this->width_), state.begin_))
108   Записывает в state.cur_ значение tmp
109   Возвращает this->not_ ? next.match(state) : false
113 Объявляет — memento<BidiIter> mem = save_sub_matches(state);
115 Если (this->not_)
118   Объявляет — save_restore<bool> partial_match(state.found_partial_match_);
119   Вызывает detail::ignore_unused(partial_match)
121   Если (this->xpr_.match(state))
123     Вызывает restore_action_queue(mem, state)
124     Вызывает restore_sub_matches(mem, state)
125     Вызывает BOOST_ASSERT(state.cur_ == tmp)
126     Возвращает false
128   Записывает в state.cur_ значение tmp
129   Вызывает restore_action_queue(mem, state)
130   Если (next.match(state))
132     Вызывает reclaim_sub_matches(mem, state, true)
133     Возвращает true
135   Вызывает reclaim_sub_matches(mem, state, false)
137 Иначе
139   Если (!this->xpr_.match(state))
141     Записывает в state.cur_ значение tmp
142     Вызывает restore_action_queue(mem, state)
143     Вызывает reclaim_sub_matches(mem, state, false)
144     Возвращает false
146   Вызывает BOOST_ASSERT(state.cur_ == tmp)
147   Вызывает restore_action_queue(mem, state)
148   Если (next.match(state))
150     Вызывает reclaim_sub_matches(mem, state, true)
151     Возвращает true
153   Вызывает restore_sub_matches(mem, state)
156 Вызывает BOOST_ASSERT(state.cur_ == tmp)
157 Возвращает false
```

<a id="sym-1769701"></a>

## boost::xpressive::detail::mark_begin_matcher::mark_begin_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/mark_begin_matcher.hpp, строка 31 · function

```
boost::xpressive::detail::mark_begin_matcher::mark_begin_matcher(int mark_number)
```

AST · строки 31–34

```
32 Инициализирует — : mark_number_(mark_number)
33 Пустое тело функции.
```

<a id="sym-1769702"></a>

## boost::xpressive::detail::mark_begin_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/mark_begin_matcher.hpp, строка 37 · function

```
bool boost::xpressive::detail::mark_begin_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 37–51

```
39 Объявляет — sub_match_impl<BidiIter> &br = state.sub_match(this->mark_number_);
41 Объявляет — BidiIter old_begin = br.begin_;
42 Записывает в br.begin_ значение state.cur_
44 Если (next.match(state))
46   Возвращает true
49 Записывает в br.begin_ значение old_begin
50 Возвращает false
```

<a id="sym-1769703"></a>

## boost::xpressive::detail::mark_end_matcher::mark_end_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/mark_end_matcher.hpp, строка 31 · function

```
boost::xpressive::detail::mark_end_matcher::mark_end_matcher(int mark_number)
```

AST · строки 31–34

```
32 Инициализирует — : mark_number_(mark_number)
33 Пустое тело функции.
```

<a id="sym-1769704"></a>

## boost::xpressive::detail::mark_end_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/mark_end_matcher.hpp, строка 37 · function

```
bool boost::xpressive::detail::mark_end_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 37–59

```
39 Объявляет — sub_match_impl<BidiIter> &br = state.sub_match(this->mark_number_);
41 Объявляет — BidiIter old_first = br.first;
42 Объявляет — BidiIter old_second = br.second;
43 Объявляет — bool old_matched = br.matched;
45 Записывает в br.first значение br.begin_
46 Записывает в br.second значение state.cur_
47 Записывает в br.matched значение true
49 Если (next.match(state))
51   Возвращает true
54 Записывает в br.first значение old_first
55 Записывает в br.second значение old_second
56 Записывает в br.matched значение old_matched
58 Возвращает false
```

<a id="sym-1769705"></a>

## boost::xpressive::detail::mark_matcher::mark_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/mark_matcher.hpp, строка 38 · function

```
boost::xpressive::detail::mark_matcher::mark_matcher(int mark_number,Traits const &)
```

AST · строки 38–41

```
39 Инициализирует — : mark_number_(mark_number)
40 Пустое тело функции.
```

<a id="sym-1769706"></a>

## boost::xpressive::detail::mark_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/mark_matcher.hpp, строка 44 · function

```
bool boost::xpressive::detail::mark_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 44–73

```
46 Вызывает BOOST_ASSERT(this->mark_number_ < static_cast<int>(state.mark_count_))
47 Объявляет — sub_match_impl<BidiIter> const &br = state.sub_match(this->mark_number_);
49 Если (!br.matched)
51   Возвращает false
54 Объявляет — BidiIter const tmp = state.cur_;
55 Цикл — for(BidiIter begin = br.first, end = br.second; begin != end; ++begin, ++state.cur_)
57   Если (state.eos() || detail::translate(*state.cur_, traits_cast<Traits>(state), icase_type()) != detail::translate(*begin, traits_cast<Traits>(state), icase_type()))
61     Записывает в state.cur_ значение tmp
62     Возвращает false
66 Если (next.match(state))
68   Возвращает true
71 Записывает в state.cur_ значение tmp
72 Возвращает false
```

<a id="sym-1769707"></a>

## boost::xpressive::detail::optional_matcher::optional_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 32 · function

```
boost::xpressive::detail::optional_matcher::optional_matcher(Xpr const & xpr)
```

AST · строки 32–35

```
33 Инициализирует — : xpr_(xpr)
34 Пустое тело функции.
```

<a id="sym-1769708"></a>

## boost::xpressive::detail::optional_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 38 · function

```
bool boost::xpressive::detail::optional_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 38–41

```
40 Возвращает this->match_(state, next, Greedy())
```

<a id="sym-1769709"></a>

## boost::xpressive::detail::optional_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 45 · function

```
bool boost::xpressive::detail::optional_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::true_) const
```

AST с фрагментами · строки 45–49

```
47 Возвращает this->xpr_.BOOST_NESTED_TEMPLATE
47 Операция — push_match<Next>(state) || next.match(state)
```

<a id="sym-1769710"></a>

## boost::xpressive::detail::optional_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 52 · function

```
bool boost::xpressive::detail::optional_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::false_) const
```

AST с фрагментами · строки 52–56

```
54 Возвращает next.match(state) || this->xpr_.BOOST_NESTED_TEMPLATE
55 Вызывает push_match<Next>(state)
```

<a id="sym-1769711"></a>

## boost::xpressive::detail::optional_matcher::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 58 · prototype

```
optional_matcher & boost::xpressive::detail::optional_matcher::operator =(optional_matcher const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769712"></a>

## boost::xpressive::detail::match_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 64 · function

```
bool boost::xpressive::detail::match_next(match_state<BidiIter> & state,Next const & next,int mark_number)
```

AST · строки 64–78

```
66 Объявляет — sub_match_impl<BidiIter> &br = state.sub_match(mark_number);
68 Объявляет — bool old_matched = br.matched;
69 Записывает в br.matched значение false
71 Если (next.match(state))
73   Возвращает true
76 Записывает в br.matched значение old_matched
77 Возвращает false
```

<a id="sym-1769713"></a>

## boost::xpressive::detail::optional_mark_matcher::optional_mark_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 89 · function

```
boost::xpressive::detail::optional_mark_matcher::optional_mark_matcher(Xpr const & xpr,int mark_number)
```

AST · строки 89–93

```
90 Инициализирует — : xpr_(xpr) , mark_number_(mark_number)
92 Пустое тело функции.
```

<a id="sym-1769714"></a>

## boost::xpressive::detail::optional_mark_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 96 · function

```
bool boost::xpressive::detail::optional_mark_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 96–99

```
98 Возвращает this->match_(state, next, Greedy())
```

<a id="sym-1769715"></a>

## boost::xpressive::detail::optional_mark_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 103 · function

```
bool boost::xpressive::detail::optional_mark_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::true_) const
```

AST с фрагментами · строки 103–107

```
105 Возвращает this->xpr_.BOOST_NESTED_TEMPLATE
105 Операция — push_match<Next>(state) || match_next(state, next, this->mark_number_)
```

<a id="sym-1769716"></a>

## boost::xpressive::detail::optional_mark_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 110 · function

```
bool boost::xpressive::detail::optional_mark_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::false_) const
```

AST с фрагментами · строки 110–114

```
112 Возвращает match_next(state, next, this->mark_number_) || this->xpr_.BOOST_NESTED_TEMPLATE
113 Вызывает push_match<Next>(state)
```

<a id="sym-1769717"></a>

## boost::xpressive::detail::optional_mark_matcher::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/optional_matcher.hpp, строка 116 · prototype

```
optional_mark_matcher & boost::xpressive::detail::optional_mark_matcher::operator =(optional_mark_matcher const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769718"></a>

## boost::xpressive::detail::posix_charset_matcher::posix_charset_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/posix_charset_matcher.hpp, строка 36 · function

```
boost::xpressive::detail::posix_charset_matcher::posix_charset_matcher(char_class_type m,bool no)
```

AST · строки 36–41

```
37 Инициализирует — : not_(no) , mask_(m)
40 Вызывает BOOST_ASSERT(0 != this->mask_)
```

<a id="sym-1769719"></a>

## boost::xpressive::detail::posix_charset_matcher::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/posix_charset_matcher.hpp, строка 43 · function

```
void boost::xpressive::detail::posix_charset_matcher::inverse()
```

AST · строки 43–46

```
45 Записывает в this->not_ значение !this->not_
```

<a id="sym-1769720"></a>

## boost::xpressive::detail::posix_charset_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/posix_charset_matcher.hpp, строка 49 · function

```
bool boost::xpressive::detail::posix_charset_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 49–65

```
51 Если (state.eos() || this->not_ == traits_cast<Traits>(state).isctype( *state.cur_, this->mask_))
54   Возвращает false
57 Операция — ++state.cur_
58 Если (next.match(state))
60   Возвращает true
63 Операция — --state.cur_
64 Возвращает false
```

<a id="sym-1769721"></a>

## boost::xpressive::detail::predicate_context::predicate_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 32 · function

```
boost::xpressive::detail::predicate_context::predicate_context(int sub,sub_match_impl<BidiIter> const * sub_matches,action_args_type * action_args)
```

AST · строки 32–36

```
33 Инициализирует — : sub_(sub) , sub_matches_(sub_matches) , action_args_(action_args)
36 Пустое тело функции.
```

<a id="sym-1769722"></a>

## boost::xpressive::detail::predicate_context::args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 38 · function

```
action_args_type const & boost::xpressive::detail::predicate_context::args() const
```

Границы Ctags · строки 38–41

```
40 Возвращает *this->action_args_
```

<a id="sym-1769723"></a>

## boost::xpressive::detail::predicate_context::eval_terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 53 · function

```
result_type boost::xpressive::detail::predicate_context::eval_terminal::operator ()(Expr & expr,predicate_context const &) const
```

AST · строки 53–56

```
55 Возвращает proto::value(expr).get()
```

<a id="sym-1769724"></a>

## boost::xpressive::detail::predicate_context::eval_terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 63 · function

```
result_type boost::xpressive::detail::predicate_context::eval_terminal::operator ()(Expr &,predicate_context const & ctx) const
```

Возвращает результат индексирования ctx.sub_matches_ значением ctx.sub_. Проверка допустимости индекса внутри оператора [] зависит от типа ctx.sub_matches_.

AST · строки 63–66

```
65 Возвращает ctx.sub_matches_[ctx.sub_]
```

<a id="sym-1769725"></a>

## boost::xpressive::detail::predicate_context::eval_terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 73 · function

```
result_type boost::xpressive::detail::predicate_context::eval_terminal::operator ()(Expr & expr,predicate_context const & ctx) const
```

AST · строки 73–76

```
75 Возвращает ctx.sub_matches_[proto::value(expr).mark_number_]
```

<a id="sym-1769726"></a>

## boost::xpressive::detail::predicate_context::eval_terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 83 · function

```
result_type boost::xpressive::detail::predicate_context::eval_terminal::operator ()(Expr & expr,predicate_context const & ctx) const
```

AST · строки 83–96

```
85 Объявляет — action_args_type::const_iterator where_ = ctx.args().find(&typeid(proto::value(expr)));
86 Если (where_ == ctx.args().end())
88   Вызывает BOOST_THROW_EXCEPTION( regex_error( regex_constants::error_badarg , "An argument to an action was unspecified" ) )
95 Возвращает proto::value(expr).cast(where_->second)
```

<a id="sym-1769727"></a>

## boost::xpressive::detail::predicate_matcher::predicate_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 142 · function

```
boost::xpressive::detail::predicate_matcher::predicate_matcher(Predicate const & pred,int sub)
```

AST · строки 142–146

```
143 Инициализирует — : sub_(sub) , predicate_(pred)
145 Пустое тело функции.
```

<a id="sym-1769728"></a>

## boost::xpressive::detail::predicate_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 149 · function

```
bool boost::xpressive::detail::predicate_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 149–154

```
153 Возвращает this->match_(state, next, proto::matches<Predicate, AssertionFunctor>())
```

<a id="sym-1769729"></a>

## boost::xpressive::detail::predicate_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 158 · function

```
bool boost::xpressive::detail::predicate_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::true_) const
```

AST · строки 158–162

```
160 Объявляет — sub_match<BidiIter> const &sub = state.sub_match(this->sub_);
161 Возвращает proto::value(proto::child_c<1>(this->predicate_))(sub) && next.match(state)
```

<a id="sym-1769730"></a>

## boost::xpressive::detail::predicate_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/predicate_matcher.hpp, строка 165 · function

```
bool boost::xpressive::detail::predicate_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::false_) const
```

AST · строки 165–169

```
167 Объявляет — predicate_context<BidiIter> ctx(this->sub_, state.sub_matches_, state.action_args_);
168 Возвращает proto::eval(proto::child_c<1>(this->predicate_), ctx) && next.match(state)
```

<a id="sym-1769731"></a>

## boost::xpressive::detail::range_matcher::range_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/range_matcher.hpp, строка 39 · function

```
boost::xpressive::detail::range_matcher::range_matcher(char_type ch_min,char_type ch_max,bool no,Traits const &)
```

AST · строки 39–44

```
40 Инициализирует — : ch_min_(ch_min) , ch_max_(ch_max) , not_(no)
43 Пустое тело функции.
```

<a id="sym-1769732"></a>

## boost::xpressive::detail::range_matcher::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/range_matcher.hpp, строка 46 · function

```
void boost::xpressive::detail::range_matcher::inverse()
```

AST · строки 46–49

```
48 Записывает в this->not_ значение !this->not_
```

<a id="sym-1769733"></a>

## boost::xpressive::detail::range_matcher::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/range_matcher.hpp, строка 51 · function

```
bool boost::xpressive::detail::range_matcher::in_range(Traits const & tr,char_type ch,mpl::false_) const
```

Возвращает результат tr.in_range с аргументами this->ch_min_, this->ch_max_, ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает tr.in_range(this->ch_min_, this->ch_max_, ch)
```

<a id="sym-1769734"></a>

## boost::xpressive::detail::range_matcher::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/range_matcher.hpp, строка 56 · function

```
bool boost::xpressive::detail::range_matcher::in_range(Traits const & tr,char_type ch,mpl::true_) const
```

Возвращает результат tr.in_range_nocase с аргументами this->ch_min_, this->ch_max_, ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает tr.in_range_nocase(this->ch_min_, this->ch_max_, ch)
```

<a id="sym-1769735"></a>

## boost::xpressive::detail::range_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/range_matcher.hpp, строка 62 · function

```
bool boost::xpressive::detail::range_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 62–78

```
64 Если (state.eos() || this->not_ == this->in_range(traits_cast<Traits>(state), *state.cur_, icase_type()))
67   Возвращает false
70 Операция — ++state.cur_
71 Если (next.match(state))
73   Возвращает true
76 Операция — --state.cur_
77 Возвращает false
```

<a id="sym-1769736"></a>

## boost::xpressive::detail::regex_byref_matcher::regex_byref_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/regex_byref_matcher.hpp, строка 44 · function

```
boost::xpressive::detail::regex_byref_matcher::regex_byref_matcher(shared_ptr<regex_impl<BidiIter>> const & impl)
```

AST · строки 44–49

```
45 Инициализирует — : wimpl_(impl) , pimpl_(impl.get())
48 Вызывает BOOST_ASSERT(this->pimpl_)
```

<a id="sym-1769737"></a>

## boost::xpressive::detail::regex_byref_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/regex_byref_matcher.hpp, строка 52 · function

```
bool boost::xpressive::detail::regex_byref_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 52–58

```
54 Вызывает BOOST_ASSERT(this->pimpl_ == this->wimpl_.lock().get())
55 Вызывает BOOST_XPR_ENSURE_(this->pimpl_->xpr_, regex_constants::error_badref, "bad regex reference")
57 Возвращает push_context_match(*this->pimpl_, state, this->wrap_(next, is_static_xpression<Next>()))
```

<a id="sym-1769738"></a>

## boost::xpressive::detail::regex_byref_matcher::wrap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/regex_byref_matcher.hpp, строка 62 · function

```
xpression_adaptor<reference_wrapper<Next const>,matchable<BidiIter>> boost::xpressive::detail::regex_byref_matcher::wrap_(Next const & next,mpl::true_)
```

AST · строки 62–66

```
65 Возвращает xpression_adaptor<reference_wrapper<Next const>, matchable<BidiIter> >(boost::cref(next))
```

<a id="sym-1769739"></a>

## boost::xpressive::detail::regex_byref_matcher::wrap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/regex_byref_matcher.hpp, строка 69 · function

```
Next const & boost::xpressive::detail::regex_byref_matcher::wrap_(Next const & next,mpl::false_)
```

Границы Ctags · строки 69–72

```
71 Возвращает next
```

<a id="sym-1769740"></a>

## boost::xpressive::detail::regex_matcher::regex_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/regex_matcher.hpp, строка 37 · function

```
boost::xpressive::detail::regex_matcher::regex_matcher(shared_ptr<regex_impl<BidiIter>> const & impl)
```

AST · строки 37–46

```
38 Инициализирует — : impl_()
40 Записывает в this->impl_.xpr_ значение impl->xpr_
41 Записывает в this->impl_.traits_ значение impl->traits_
42 Записывает в this->impl_.mark_count_ значение impl->mark_count_
43 Записывает в this->impl_.hidden_mark_count_ значение impl->hidden_mark_count_
45 Вызывает BOOST_XPR_ENSURE_(this->impl_.xpr_, regex_constants::error_badref, "bad regex reference")
```

<a id="sym-1769741"></a>

## boost::xpressive::detail::regex_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/regex_matcher.hpp, строка 49 · function

```
bool boost::xpressive::detail::regex_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 49–58

```
53 Вызывает BOOST_MPL_ASSERT((is_static_xpression<Next>))
56 Объявляет — xpression_adaptor<reference_wrapper<Next const>, matchable<BidiIter> > adaptor(boost::cref(next));
57 Возвращает push_context_match(this->impl_, state, adaptor)
```

<a id="sym-1769742"></a>

## boost::xpressive::detail::repeat_begin_matcher::repeat_begin_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/repeat_begin_matcher.hpp, строка 37 · function

```
boost::xpressive::detail::repeat_begin_matcher::repeat_begin_matcher(int mark_number)
```

AST · строки 37–40

```
38 Инициализирует — : mark_number_(mark_number)
39 Пустое тело функции.
```

<a id="sym-1769743"></a>

## boost::xpressive::detail::repeat_begin_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/repeat_begin_matcher.hpp, строка 43 · function

```
bool boost::xpressive::detail::repeat_begin_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST с фрагментами · строки 43–64

```
45 Объявляет — sub_match_impl<BidiIter> &br = state.sub_match(this->mark_number_);
47 Объявляет — unsigned int old_repeat_count = br.repeat_count_;
48 Объявляет — bool old_zero_width = br.zero_width_;
50 Записывает в br.repeat_count_ значение 1
51 Записывает в br.zero_width_ значение false
55 Если (next.BOOST_NESTED_TEMPLATE push_match<Next>(state))
57   Возвращает true
60 Записывает в br.repeat_count_ значение old_repeat_count
61 Записывает в br.zero_width_ значение old_zero_width
63 Возвращает false
```

<a id="sym-1769744"></a>

## boost::xpressive::detail::repeat_end_matcher::repeat_end_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/repeat_end_matcher.hpp, строка 36 · function

```
boost::xpressive::detail::repeat_end_matcher::repeat_end_matcher(int mark_nbr,unsigned int min,unsigned int max)
```

AST · строки 36–42

```
37 Инициализирует — : mark_number_(mark_nbr) , min_(min) , max_(max) , back_(0)
41 Пустое тело функции.
```

<a id="sym-1769745"></a>

## boost::xpressive::detail::repeat_end_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/repeat_end_matcher.hpp, строка 45 · function

```
bool boost::xpressive::detail::repeat_end_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 45–65

```
48 Объявляет — sub_match_impl<BidiIter> &br = state.sub_match(this->mark_number_);
50 Если (br.zero_width_ && br.begin_ == state.cur_)
52   Возвращает next.skip_match(state)
55 Объявляет — bool old_zero_width = br.zero_width_;
56 Записывает в br.zero_width_ значение (br.begin_ == state.cur_)
58 Если (this->match_(state, next, greedy_type()))
60   Возвращает true
63 Записывает в br.zero_width_ значение old_zero_width
64 Возвращает false
```

<a id="sym-1769746"></a>

## boost::xpressive::detail::repeat_end_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/repeat_end_matcher.hpp, строка 69 · function

```
bool boost::xpressive::detail::repeat_end_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::true_) const
```

AST · строки 69–89

```
71 Объявляет — sub_match_impl<BidiIter> &br = state.sub_match(this->mark_number_);
73 Если (this->max_ > br.repeat_count_)
75   Операция — ++br.repeat_count_
77   Если (next.top_match(state, this->back_))
79     Возвращает true
81   Иначе
81     Если (--br.repeat_count_ < this->min_)
83       Возвращает false
88 Возвращает next.skip_match(state)
```

<a id="sym-1769747"></a>

## boost::xpressive::detail::repeat_end_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/repeat_end_matcher.hpp, строка 93 · function

```
bool boost::xpressive::detail::repeat_end_matcher::match_(match_state<BidiIter> & state,Next const & next,mpl::false_) const
```

AST · строки 93–116

```
95 Объявляет — sub_match_impl<BidiIter> &br = state.sub_match(this->mark_number_);
97 Если (this->min_ <= br.repeat_count_)
99   Если (next.skip_match(state))
101     Возвращает true
105 Если (this->max_ > br.repeat_count_)
107   Операция — ++br.repeat_count_
108   Если (next.top_match(state, this->back_))
110     Возвращает true
112   Операция — --br.repeat_count_
115 Возвращает false
```

<a id="sym-1769748"></a>

## boost::xpressive::detail::set_matcher::set_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/set_matcher.hpp, строка 42 · function

```
boost::xpressive::detail::set_matcher::set_matcher()
```

AST · строки 42–47

```
43 Инициализирует — : set_() , not_(false) , icase_(false)
46 Пустое тело функции.
```

<a id="sym-1769749"></a>

## boost::xpressive::detail::set_matcher::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/set_matcher.hpp, строка 49 · function

```
void boost::xpressive::detail::set_matcher::inverse()
```

AST · строки 49–52

```
51 Записывает в this->not_ значение !this->not_
```

<a id="sym-1769750"></a>

## boost::xpressive::detail::set_matcher::nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/set_matcher.hpp, строка 54 · function

```
void boost::xpressive::detail::set_matcher::nocase(Traits const & tr)
```

AST · строки 54–62

```
56 Записывает в this->icase_ значение true
58 Цикл — for(int i = 0; i < Size::value; ++i)
60   Записывает в this->set_[i] значение tr.translate_nocase(this->set_[i])
```

<a id="sym-1769751"></a>

## boost::xpressive::detail::set_matcher::in_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/set_matcher.hpp, строка 64 · function

```
bool boost::xpressive::detail::set_matcher::in_set(Traits const & tr,char_type ch) const
```

AST · строки 64–69

```
66 Объявляет — char_type const *begin = &this->set_[0], *end = begin + Size::value;
67 Записывает в ch значение this->icase_ ? tr.translate_nocase(ch) : tr.translate(ch)
68 Возвращает end != std::find(begin, end, ch)
```

<a id="sym-1769752"></a>

## boost::xpressive::detail::set_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/set_matcher.hpp, строка 72 · function

```
bool boost::xpressive::detail::set_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 72–85

```
74 Если (state.eos() || this->not_ == this->in_set(traits_cast<Traits>(state), *state.cur_))
76   Возвращает false
79 Если (++state.cur_, next.match(state))
81   Возвращает true
84 Возвращает --state.cur_, false
```

<a id="sym-1769753"></a>

## boost::xpressive::detail::simple_repeat_matcher::simple_repeat_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/simple_repeat_matcher.hpp, строка 71 · function

```
boost::xpressive::detail::simple_repeat_matcher::simple_repeat_matcher(Xpr const & xpr,unsigned int min,unsigned int max,std::size_t width)
```

AST · строки 71–83

```
72 Инициализирует — : xpr_(xpr) , min_(min) , max_(max) , width_(width) , leading_(false)
79 Вызывает BOOST_ASSERT(min <= max)
80 Вызывает BOOST_ASSERT(0 != max)
81 Вызывает BOOST_ASSERT(0 != width && unknown_width() != width)
82 Вызывает BOOST_ASSERT(Xpr::width == unknown_width() || Xpr::width == width)
```

<a id="sym-1769754"></a>

## boost::xpressive::detail::simple_repeat_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/simple_repeat_matcher.hpp, строка 86 · function

```
bool boost::xpressive::detail::simple_repeat_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 86–91

```
88 Операция — typedef mpl::bool_<is_random<BidiIter>::value> is_rand;
89 Операция — typedef typename simple_repeat_traits<Xpr, greedy_type, is_rand>::tag_type tag_type;
90 Возвращает this->match_(state, next, tag_type())
```

<a id="sym-1769755"></a>

## boost::xpressive::detail::simple_repeat_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/simple_repeat_matcher.hpp, строка 95 · function

```
bool boost::xpressive::detail::simple_repeat_matcher::match_(match_state<BidiIter> & state,Next const & next,greedy_slow_tag) const
```

AST · строки 95–136

```
97 Объявляет — int const diff = -static_cast<int>(Xpr::width == unknown_width::value ? this->width_ : Xpr::width);
98 Объявляет — unsigned int matches = 0;
99 Объявляет — BidiIter const tmp = state.cur_;
102 Цикл с условием — while(matches < this->max_ && this->xpr_.match(state))
104   Операция — ++matches
110 Если (this->leading_)
112   Записывает в state.next_search_ значение (matches && matches < this->max_) ? state.cur_ : (tmp == state.end_) ? tmp : boost::next(tmp)
117 Если (this->min_ > matches)
119   Записывает в state.cur_ значение tmp
120   Возвращает false
124 Цикл — for(; ; --matches, std::advance(state.cur_, diff))
126   Если (next.match(state))
128     Возвращает true
130   Иначе
130     Если (this->min_ == matches)
132       Записывает в state.cur_ значение tmp
133       Возвращает false
```

<a id="sym-1769756"></a>

## boost::xpressive::detail::simple_repeat_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/simple_repeat_matcher.hpp, строка 140 · function

```
bool boost::xpressive::detail::simple_repeat_matcher::match_(match_state<BidiIter> & state,Next const & next,non_greedy_tag) const
```

AST · строки 140–166

```
142 Вызывает BOOST_ASSERT(!this->leading_)
143 Объявляет — BidiIter const tmp = state.cur_;
144 Объявляет — unsigned int matches = 0;
146 Цикл — for(; matches < this->min_; ++matches)
148   Если (!this->xpr_.match(state))
150     Записывает в state.cur_ значение tmp
151     Возвращает false
155 Тело цикла — do
157   Если (next.match(state))
159     Возвращает true
155 Условие продолжения — (matches++ < this->max_ && this->xpr_.match(state))
164 Записывает в state.cur_ значение tmp
165 Возвращает false
```

<a id="sym-1769757"></a>

## boost::xpressive::detail::simple_repeat_matcher::match_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/simple_repeat_matcher.hpp, строка 170 · function

```
bool boost::xpressive::detail::simple_repeat_matcher::match_(match_state<BidiIter> & state,Next const & next,greedy_fast_tag) const
```

AST · строки 170–207

```
172 Объявляет — BidiIter const tmp = state.cur_;
173 Объявляет — std::size_t const diff_to_end = static_cast<std::size_t>(state.end_ - tmp);
176 Если (this->min_ > diff_to_end)
178   Если (this->leading_)
180     Записывает в state.next_search_ значение (tmp == state.end_) ? tmp : boost::next(tmp)
182   Возвращает false
185 Объявляет — BidiIter const min_iter = tmp + this->min_;
186 Обновляет state.cur_ операцией += с (std::min)((std::size_t)this->max_, diff_to_end)
188 Если (this->leading_)
190   Записывает в state.next_search_ значение (diff_to_end && diff_to_end < this->max_) ? state.cur_ : (tmp == state.end_) ? tmp : boost::next(tmp)
195 Цикл — for(;; --state.cur_)
197   Если (next.match(state))
199     Возвращает true
201   Иначе
201     Если (min_iter == state.cur_)
203       Записывает в state.cur_ значение tmp
204       Возвращает false
```

<a id="sym-1769758"></a>

## boost::xpressive::detail::simple_repeat_matcher::get_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/simple_repeat_matcher.hpp, строка 209 · function

```
detail::width boost::xpressive::detail::simple_repeat_matcher::get_width() const
```

AST · строки 209–216

```
211 Если (this->min_ != this->max_)
213   Возвращает unknown_width::value
215 Возвращает this->min_ * this->width_
```

<a id="sym-1769759"></a>

## boost::xpressive::detail::simple_repeat_matcher::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/simple_repeat_matcher.hpp, строка 219 · prototype

```
simple_repeat_matcher & boost::xpressive::detail::simple_repeat_matcher::operator =(simple_repeat_matcher const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769760"></a>

## boost::xpressive::detail::string_matcher::string_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/string_matcher.hpp, строка 39 · function

```
boost::xpressive::detail::string_matcher::string_matcher(string_type const & str,Traits const & tr)
```

AST · строки 39–50

```
40 Инициализирует — : str_(str) , end_()
43 Объявляет — typename range_iterator<string_type>::type cur = boost::begin(this->str_);
44 Объявляет — typename range_iterator<string_type>::type end = boost::end(this->str_);
45 Цикл — for(; cur != end; ++cur)
47   Записывает в *cur значение detail::translate(*cur, tr, icase_type())
49 Записывает в this->end_ значение detail::data_end(str_)
```

<a id="sym-1769761"></a>

## boost::xpressive::detail::string_matcher::string_matcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/string_matcher.hpp, строка 52 · function

```
boost::xpressive::detail::string_matcher::string_matcher(string_matcher<Traits,ICase> const & that)
```

AST · строки 52–56

```
53 Инициализирует — : str_(that.str_) , end_(detail::data_end(str_))
55 Пустое тело функции.
```

<a id="sym-1769762"></a>

## boost::xpressive::detail::string_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/string_matcher.hpp, строка 59 · function

```
bool boost::xpressive::detail::string_matcher::match(match_state<BidiIter> & state,Next const & next) const
```

AST · строки 59–80

```
61 Объявляет — BidiIter const tmp = state.cur_;
62 Объявляет — char_type const *begin = detail::data_begin(this->str_);
63 Цикл — for(; begin != this->end_; ++begin, ++state.cur_)
65   Если (state.eos() || (detail::translate(*state.cur_, traits_cast<Traits>(state), icase_type()) != *begin))
68     Записывает в state.cur_ значение tmp
69     Возвращает false
73 Если (next.match(state))
75   Возвращает true
78 Записывает в state.cur_ значение tmp
79 Возвращает false
```

<a id="sym-1769763"></a>

## boost::xpressive::detail::string_matcher::get_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/string_matcher.hpp, строка 82 · function

```
detail::width boost::xpressive::detail::string_matcher::get_width() const
```

Возвращает результат boost::size с аргументами this->str_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает boost::size(this->str_)
```

<a id="sym-1769764"></a>

## boost::xpressive::detail::true_matcher::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/matcher/true_matcher.hpp, строка 30 · function

```
bool boost::xpressive::detail::true_matcher::match(match_state<BidiIter> &,Next const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-1769765"></a>

## boost::xpressive::detail::optimize_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/optimize.hpp, строка 28 · function

```
intrusive_ptr<finder<BidiIter>> boost::xpressive::detail::optimize_regex(xpression_peeker<typename iterator_value<BidiIter>::type> const & peeker,Traits const & tr,mpl::false_)
```

AST · строки 28–58

```
35 Если (peeker.line_start())
37   Возвращает intrusive_ptr<finder<BidiIter> > ( new line_start_finder<BidiIter, Traits>(tr) )
42 Иначе
42   Если (peeker.leading_simple_repeat())
44     Возвращает intrusive_ptr<finder<BidiIter> > ( new leading_simple_repeat_finder<BidiIter>() )
49   Иначе
49     Если (256 != peeker.bitset().count())
51       Возвращает intrusive_ptr<finder<BidiIter> > ( new hash_peek_finder<BidiIter, Traits>(peeker.bitset()) )
57 Возвращает intrusive_ptr<finder<BidiIter> >()
```

<a id="sym-1769766"></a>

## boost::xpressive::detail::optimize_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/optimize.hpp, строка 64 · function

```
intrusive_ptr<finder<BidiIter>> boost::xpressive::detail::optimize_regex(xpression_peeker<typename iterator_value<BidiIter>::type> const & peeker,Traits const & tr,mpl::true_)
```

AST · строки 64–85

```
71 Операция — typedef typename iterator_value<BidiIter>::type char_type;
74 Объявляет — peeker_string<char_type> const &str = peeker.get_string();
75 Если (str.begin_ != str.end_)
77   Вызывает BOOST_ASSERT(1 == peeker.bitset().count())
78   Возвращает intrusive_ptr<finder<BidiIter> > ( new boyer_moore_finder<BidiIter, Traits>(str.begin_, str.end_, tr, str.icase_) )
84 Возвращает optimize_regex<BidiIter>(peeker, tr, mpl::false_())
```

<a id="sym-1769767"></a>

## boost::xpressive::detail::common_compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/optimize.hpp, строка 91 · function

```
void boost::xpressive::detail::common_compile(intrusive_ptr<matchable_ex<BidiIter> const> const & regex,regex_impl<BidiIter> & impl,Traits const & tr)
```

AST · строки 91–112

```
98 Операция — typedef typename iterator_value<BidiIter>::type char_type;
101 Объявляет — xpression_linker<char_type> linker(tr);
102 Вызывает regex->link(linker)
105 Объявляет — hash_peek_bitset<char_type> bset;
106 Объявляет — xpression_peeker<char_type> peeker(bset, tr, linker.has_backrefs());
107 Вызывает regex->peek(peeker)
110 Записывает в impl.finder_ значение optimize_regex<BidiIter>(peeker, tr, is_random<BidiIter>())
111 Записывает в impl.xpr_ значение regex
```

<a id="sym-1769768"></a>

## boost::xpressive::detail::char_sink::char_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 52 · function

```
boost::xpressive::detail::char_sink::char_sink(hash_peek_bitset<char_type> & bset,Traits const & tr)
```

AST · строки 52–55

```
53 Инициализирует — : bset_(bset) , traits_(tr)
55 Пустое тело функции.
```

<a id="sym-1769769"></a>

## boost::xpressive::detail::char_sink::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 57 · function

```
void boost::xpressive::detail::char_sink::operator ()(char_type ch) const
```

Передаёт управление this->bset_.set_char с аргументами ch, ICase, this->traits_. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает this->bset_.set_char(ch, ICase, this->traits_)
```

<a id="sym-1769770"></a>

## boost::xpressive::detail::char_sink::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 65 · prototype

```
char_sink & boost::xpressive::detail::char_sink::operator =(char_sink const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769771"></a>

## boost::xpressive::detail::xpression_peeker::xpression_peeker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 75 · function

```
boost::xpressive::detail::xpression_peeker::xpression_peeker(hash_peek_bitset<Char> & bset,Traits const & tr,bool has_backrefs=false)
```

AST · строки 75–85

```
76 Инициализирует — : bset_(bset) , str_() , line_start_(false) , traits_(0) , traits_type_(0) , leading_simple_repeat_(0) , has_backrefs_(has_backrefs)
84 Вызывает this->set_traits(tr)
```

<a id="sym-1769772"></a>

## boost::xpressive::detail::xpression_peeker::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 89 · function

```
peeker_string<Char> const & boost::xpressive::detail::xpression_peeker::get_string() const
```

Границы Ctags · строки 89–92

```
91 Возвращает this->str_
```

<a id="sym-1769773"></a>

## boost::xpressive::detail::xpression_peeker::line_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 94 · function

```
bool boost::xpressive::detail::xpression_peeker::line_start() const
```

AST · строки 94–97

```
96 Возвращает this->line_start_
```

<a id="sym-1769774"></a>

## boost::xpressive::detail::xpression_peeker::leading_simple_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 99 · function

```
bool boost::xpressive::detail::xpression_peeker::leading_simple_repeat() const
```

Результат определяет оператор < для левого операнда 0 и правого операнда this->leading_simple_repeat_.

AST · строки 99–102

```
101 Возвращает 0 < this->leading_simple_repeat_
```

<a id="sym-1769775"></a>

## boost::xpressive::detail::xpression_peeker::bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 104 · function

```
hash_peek_bitset<Char> const & boost::xpressive::detail::xpression_peeker::bitset() const
```

Границы Ctags · строки 104–107

```
106 Возвращает this->bset_
```

<a id="sym-1769776"></a>

## boost::xpressive::detail::xpression_peeker::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 111 · function

```
void boost::xpressive::detail::xpression_peeker::fail()
```

Передаёт управление this->bset_.set_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает this->bset_.set_all()
```

<a id="sym-1769777"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 117 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(Matcher const &)
```

AST · строки 117–121

```
119 Вызывает this->fail()
120 Возвращает mpl::false_()
```

<a id="sym-1769778"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 123 · function

```
mpl::true_ boost::xpressive::detail::xpression_peeker::accept(mark_begin_matcher const &)
```

AST · строки 123–130

```
125 Если (this->has_backrefs_)
127   Операция — --this->leading_simple_repeat_
129 Возвращает mpl::true_()
```

<a id="sym-1769779"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 132 · function

```
mpl::true_ boost::xpressive::detail::xpression_peeker::accept(repeat_begin_matcher const &)
```

AST · строки 132–136

```
134 Операция — --this->leading_simple_repeat_
135 Возвращает mpl::true_()
```

<a id="sym-1769780"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 139 · function

```
mpl::true_ boost::xpressive::detail::xpression_peeker::accept(assert_bol_matcher<Traits> const &)
```

AST · строки 139–143

```
141 Записывает в this->line_start_ значение true
142 Возвращает mpl::true_()
```

<a id="sym-1769781"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 146 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(literal_matcher<Traits,ICase,mpl::false_> const & xpr)
```

AST · строки 146–150

```
148 Вызывает this->bset_.set_char(xpr.ch_, ICase(), this->get_traits_<Traits>())
149 Возвращает mpl::false_()
```

<a id="sym-1769782"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 153 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(string_matcher<Traits,ICase> const & xpr)
```

AST · строки 153–160

```
155 Вызывает this->bset_.set_char(xpr.str_[0], ICase(), this->get_traits_<Traits>())
156 Записывает в this->str_.begin_ значение detail::data_begin(xpr.str_)
157 Записывает в this->str_.end_ значение detail::data_end(xpr.str_)
158 Записывает в this->str_.icase_ значение ICase::value
159 Возвращает mpl::false_()
```

<a id="sym-1769783"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 163 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(alternate_matcher<Alternates,Traits> const & xpr)
```

AST · строки 163–168

```
165 Вызывает BOOST_ASSERT(0 != xpr.bset_.count())
166 Вызывает this->bset_.set_bitset(xpr.bset_)
167 Возвращает mpl::false_()
```

<a id="sym-1769784"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 171 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(attr_matcher<Matcher,Traits,ICase> const & xpr)
```

AST · строки 171–175

```
173 Вызывает xpr.sym_.peek(char_sink<Traits, ICase::value>(this->bset_, this->get_traits_<Traits>()))
174 Возвращает mpl::false_()
```

<a id="sym-1769785"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 178 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(optional_matcher<Xpr,Greedy> const &)
```

AST · строки 178–182

```
180 Вызывает this->fail()
181 Возвращает mpl::false_()
```

<a id="sym-1769786"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 185 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(optional_mark_matcher<Xpr,Greedy> const &)
```

AST · строки 185–189

```
187 Вызывает this->fail()
188 Возвращает mpl::false_()
```

<a id="sym-1769787"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 206 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(posix_charset_matcher<Traits> const & xpr)
```

AST · строки 206–210

```
208 Вызывает this->bset_.set_class(xpr.mask_, xpr.not_, this->get_traits_<Traits>())
209 Возвращает mpl::false_()
```

<a id="sym-1769788"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 214 · function

```
enable_if<is_narrow_char<typename Traits::char_type>,mpl::false_>::type boost::xpressive::detail::xpression_peeker::accept(charset_matcher<Traits,ICase,basic_chset<Char>> const & xpr)
```

Границы Ctags · строки 214–219

```
216 Вызывает BOOST_ASSERT(0 != xpr.charset_.base().count())
217 Вызывает this->bset_.set_charset(xpr.charset_, ICase())
218 Возвращает mpl::false_()
```

<a id="sym-1769789"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 222 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(range_matcher<Traits,ICase> const & xpr)
```

AST · строки 222–226

```
224 Вызывает this->bset_.set_range(xpr.ch_min_, xpr.ch_max_, xpr.not_, ICase(), this->get_traits_<Traits>())
225 Возвращает mpl::false_()
```

<a id="sym-1769790"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 229 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(simple_repeat_matcher<Xpr,Greedy> const & xpr)
```

AST · строки 229–238

```
231 Если (Greedy() && 1U == xpr.width_)
233   Операция — ++this->leading_simple_repeat_
234   Записывает в xpr.leading_ значение this->leading_simple_repeat()
236 Операция — 0 != xpr.min_ ? xpr.xpr_.peek(*this) : this->fail()
237 Возвращает mpl::false_()
```

<a id="sym-1769791"></a>

## boost::xpressive::detail::xpression_peeker::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 241 · function

```
mpl::false_ boost::xpressive::detail::xpression_peeker::accept(keeper_matcher<Xpr> const & xpr)
```

AST · строки 241–245

```
243 Вызывает xpr.xpr_.peek(*this)
244 Возвращает mpl::false_()
```

<a id="sym-1769792"></a>

## boost::xpressive::detail::xpression_peeker::set_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 248 · function

```
void boost::xpressive::detail::xpression_peeker::set_traits(Traits const & tr)
```

AST · строки 248–259

```
250 Если (0 == this->traits_)
252   Записывает в this->traits_ значение &tr
253   Записывает в this->traits_type_ значение &typeid(Traits)
255 Иначе
255   Если (*this->traits_type_ != typeid(Traits) || this->get_traits_<Traits>() != tr)
257     Вызывает this->fail()
```

<a id="sym-1769793"></a>

## boost::xpressive::detail::xpression_peeker::xpression_peeker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 262 · prototype

```
boost::xpressive::detail::xpression_peeker::xpression_peeker(xpression_peeker const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769794"></a>

## boost::xpressive::detail::xpression_peeker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 263 · prototype

```
xpression_peeker & boost::xpressive::detail::xpression_peeker::operator =(xpression_peeker const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769795"></a>

## boost::xpressive::detail::xpression_peeker::get_traits_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/peeker.hpp, строка 266 · function

```
Traits const & boost::xpressive::detail::xpression_peeker::get_traits_() const
```

Границы Ctags · строки 266–270

```
268 Вызывает BOOST_ASSERT(!!(*this->traits_type_ == typeid(Traits)))
269 Возвращает *static_cast<Traits const *>(this->traits_)
```

<a id="sym-1769796"></a>

## boost::xpressive::detail::quant_style::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/quant_style.hpp, строка 53 · prototype

```
boost::xpressive::detail::quant_style::BOOST_STATIC_CONSTANT(int,quant=QuantStyle)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
Which quantification strategy to use?
```

<a id="sym-1769797"></a>

## boost::xpressive::detail::quant_style::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/quant_style.hpp, строка 56 · prototype

```
boost::xpressive::detail::quant_style::BOOST_STATIC_CONSTANT(std::size_t,width=Width)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
how many characters this matcher consumes
```

<a id="sym-1769798"></a>

## boost::xpressive::detail::quant_style::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/quant_style.hpp, строка 59 · prototype

```
boost::xpressive::detail::quant_style::BOOST_STATIC_CONSTANT(bool,pure=Pure)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
whether this matcher has observable side-effects
```

<a id="sym-1769799"></a>

## boost::xpressive::detail::quant_style::get_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/quant_style.hpp, строка 61 · function

```
detail::width boost::xpressive::detail::quant_style::get_width()
```

AST · строки 61–64

```
63 Возвращает width
```

<a id="sym-1769800"></a>

## boost::xpressive::detail::finder::~finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 33 · function

```
boost::xpressive::detail::finder::~finder()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1769801"></a>

## boost::xpressive::detail::finder::ok_for_partial_matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 34 · function

```
bool boost::xpressive::detail::finder::ok_for_partial_matches() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1769802"></a>

## boost::xpressive::detail::finder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 35 · prototype

```
bool boost::xpressive::detail::finder::operator ()(match_state<BidiIter> & state) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1769803"></a>

## boost::xpressive::detail::traits::~traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 44 · function

```
boost::xpressive::detail::traits::~traits()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1769804"></a>

## boost::xpressive::detail::traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 45 · prototype

```
Char boost::xpressive::detail::traits::tolower(Char ch) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1769805"></a>

## boost::xpressive::detail::traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 46 · prototype

```
Char boost::xpressive::detail::traits::toupper(Char ch) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1769806"></a>

## boost::xpressive::detail::traits::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 47 · prototype

```
bool boost::xpressive::detail::traits::in_range(Char from,Char to,Char ch) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1769807"></a>

## boost::xpressive::detail::traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 48 · prototype

```
int boost::xpressive::detail::traits::value(Char ch,int radix) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1769808"></a>

## boost::xpressive::detail::named_mark::named_mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 58 · function

```
boost::xpressive::detail::named_mark::named_mark(string_type name,std::size_t mark_nbr)
```

AST · строки 58–61

```
59 Инициализирует — : name_(name) , mark_nbr_(mark_nbr)
61 Пустое тело функции.
```

<a id="sym-1769809"></a>

## boost::xpressive::detail::traits_holder::traits_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 75 · function

```
boost::xpressive::detail::traits_holder::traits_holder(Traits const & tr)
```

AST · строки 75–78

```
76 Инициализирует — : traits_(tr)
77 Пустое тело функции.
```

<a id="sym-1769810"></a>

## boost::xpressive::detail::traits_holder::traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 80 · function

```
Traits const & boost::xpressive::detail::traits_holder::traits() const
```

Границы Ctags · строки 80–83

```
82 Возвращает this->traits_
```

<a id="sym-1769811"></a>

## boost::xpressive::detail::traits_holder::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 85 · function

```
char_type boost::xpressive::detail::traits_holder::tolower(char_type ch) const
```

AST с фрагментами · строки 85–88

```
87 Возвращает this->tolower_(ch, typename Traits::version_tag())
```

<a id="sym-1769812"></a>

## boost::xpressive::detail::traits_holder::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 90 · function

```
char_type boost::xpressive::detail::traits_holder::toupper(char_type ch) const
```

AST с фрагментами · строки 90–93

```
92 Возвращает this->toupper_(ch, typename Traits::version_tag())
```

<a id="sym-1769813"></a>

## boost::xpressive::detail::traits_holder::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 95 · function

```
int boost::xpressive::detail::traits_holder::value(char_type ch,int radix) const
```

Возвращает результат this->traits_.value с аргументами ch, radix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает this->traits_.value(ch, radix)
```

<a id="sym-1769814"></a>

## boost::xpressive::detail::traits_holder::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 100 · function

```
bool boost::xpressive::detail::traits_holder::in_range(char_type from,char_type to,char_type ch) const
```

Возвращает результат this->traits_.in_range с аргументами from, to, ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает this->traits_.in_range(from, to, ch)
```

<a id="sym-1769815"></a>

## boost::xpressive::detail::traits_holder::tolower_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 106 · function

```
char_type boost::xpressive::detail::traits_holder::tolower_(char_type ch,regex_traits_version_1_tag) const
```

AST · строки 106–109

```
108 Возвращает ch
```

<a id="sym-1769816"></a>

## boost::xpressive::detail::traits_holder::toupper_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 111 · function

```
char_type boost::xpressive::detail::traits_holder::toupper_(char_type ch,regex_traits_version_1_tag) const
```

AST · строки 111–114

```
113 Возвращает ch
```

<a id="sym-1769817"></a>

## boost::xpressive::detail::traits_holder::tolower_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 116 · function

```
char_type boost::xpressive::detail::traits_holder::tolower_(char_type ch,regex_traits_version_2_tag) const
```

Возвращает результат this->traits_.tolower с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает this->traits_.tolower(ch)
```

<a id="sym-1769818"></a>

## boost::xpressive::detail::traits_holder::toupper_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 121 · function

```
char_type boost::xpressive::detail::traits_holder::toupper_(char_type ch,regex_traits_version_2_tag) const
```

Возвращает результат this->traits_.toupper с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает this->traits_.toupper(ch)
```

<a id="sym-1769819"></a>

## boost::xpressive::detail::regex_impl::regex_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 138 · function

```
boost::xpressive::detail::regex_impl::regex_impl()
```

AST · строки 138–150

```
139 Инициализирует — : enable_reference_tracking<regex_impl<BidiIter> >() , xpr_() , traits_() , finder_() , named_marks_() , mark_count_(0) , hidden_mark_count_(0)
147 Ветка препроцессора — #ifdef BOOST_XPRESSIVE_DEBUG_CYCLE_TEST
148   Операция — ++instances
```

<a id="sym-1769820"></a>

## boost::xpressive::detail::regex_impl::regex_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 152 · function

```
boost::xpressive::detail::regex_impl::regex_impl(regex_impl<BidiIter> const & that)
```

AST · строки 152–164

```
153 Инициализирует — : enable_reference_tracking<regex_impl<BidiIter> >(that) , xpr_(that.xpr_) , traits_(that.traits_) , finder_(that.finder_) , named_marks_(that.named_marks_) , mark_count_(that.mark_count_) , hidden_mark_count_(that.hidden_mark_count_)
161 Ветка препроцессора — #ifdef BOOST_XPRESSIVE_DEBUG_CYCLE_TEST
162   Операция — ++instances
```

<a id="sym-1769821"></a>

## boost::xpressive::detail::regex_impl::~regex_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 166 · function

```
boost::xpressive::detail::regex_impl::~regex_impl()
```

AST · строки 166–171

```
168 Ветка препроцессора — #ifdef BOOST_XPRESSIVE_DEBUG_CYCLE_TEST
169   Операция — --instances
```

<a id="sym-1769822"></a>

## boost::xpressive::detail::regex_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 173 · function

```
void boost::xpressive::detail::regex_impl::swap(regex_impl<BidiIter> & that)
```

AST · строки 173–182

```
175 Вызывает enable_reference_tracking<regex_impl<BidiIter> >::swap(that)
176 Вызывает this->xpr_.swap(that.xpr_)
177 Вызывает this->traits_.swap(that.traits_)
178 Вызывает this->finder_.swap(that.finder_)
179 Вызывает this->named_marks_.swap(that.named_marks_)
180 Вызывает std::swap(this->mark_count_, that.mark_count_)
181 Вызывает std::swap(this->hidden_mark_count_, that.hidden_mark_count_)
```

<a id="sym-1769823"></a>

## boost::xpressive::detail::regex_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 196 · prototype

```
regex_impl & boost::xpressive::detail::regex_impl::operator =(regex_impl const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1769824"></a>

## boost::xpressive::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/regex_impl.hpp, строка 200 · function

```
void boost::xpressive::detail::swap(regex_impl<BidiIter> & left,regex_impl<BidiIter> & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает left.swap(right)
```

<a id="sym-1769825"></a>

## boost::xpressive::detail::results_cache::append_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/results_cache.hpp, строка 71 · function

```
match_results<BidiIter> & boost::xpressive::detail::results_cache::append_new(nested_results<BidiIter> & out)
```

Границы Ctags · строки 71–83

```
73 Если (this->cache_.empty())
75   Вызывает out.push_back(match_results<BidiIter>())
77 Иначе
79   Вызывает BOOST_ASSERT(access::get_nested_results(this->cache_.back()).empty())
80   Вызывает out.splice(out.end(), this->cache_, --this->cache_.end())
82 Возвращает out.back()
```

<a id="sym-1769826"></a>

## boost::xpressive::detail::results_cache::reclaim_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/results_cache.hpp, строка 86 · function

```
void boost::xpressive::detail::results_cache::reclaim_last(nested_results<BidiIter> & out)
```

AST · строки 86–97

```
88 Вызывает BOOST_ASSERT(!out.empty())
90 Объявляет — nested_results<BidiIter> &nested = access::get_nested_results(out.back());
91 Если (!nested.empty())
93   Вызывает this->reclaim_all(nested)
96 Вызывает this->cache_.splice(this->cache_.end(), out, --out.end())
```

<a id="sym-1769827"></a>

## boost::xpressive::detail::results_cache::reclaim_last_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/results_cache.hpp, строка 100 · function

```
void boost::xpressive::detail::results_cache::reclaim_last_n(nested_results<BidiIter> & out,std::size_t count)
```

AST · строки 100–106

```
102 Цикл — for(; 0 != count; --count)
104   Вызывает this->reclaim_last(out)
```

<a id="sym-1769828"></a>

## boost::xpressive::detail::results_cache::reclaim_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/results_cache.hpp, строка 108 · function

```
void boost::xpressive::detail::results_cache::reclaim_all(nested_results<BidiIter> & out)
```

AST · строки 108–125

```
110 Операция — typedef typename nested_results<BidiIter>::iterator iter_type;
113 Цикл — for(iter_type begin = out.begin(); begin != out.end(); ++begin)
115   Объявляет — nested_results<BidiIter> &nested = access::get_nested_results(*begin);
117   Если (!nested.empty())
119     Вызывает this->reclaim_all(nested)
124 Вызывает this->cache_.splice(this->cache_.end(), out)
```

<a id="sym-1769829"></a>

## boost::xpressive::detail::match_context::match_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 36 · function

```
boost::xpressive::detail::match_context::match_context()
```

AST · строки 36–42

```
37 Инициализирует — : results_ptr_(0) , prev_context_(0) , next_ptr_(0) , traits_(0)
41 Пустое тело функции.
```

<a id="sym-1769830"></a>

## boost::xpressive::detail::match_flags::match_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 84 · function

```
boost::xpressive::detail::match_flags::match_flags(regex_constants::match_flag_type flags)
```

AST · строки 84–95

```
85 Инициализирует — : match_all_(false) , match_prev_avail_(0 != (flags & regex_constants::match_prev_avail)) , match_bol_(match_prev_avail_ || 0 == (flags & regex_constants::match_not_bol)) , match_eol_(0 == (flags & regex_constants::match_not_eol)) , match_not_bow_(!match_prev_avail_ && 0 != (flags & regex_constants::match_not_bow)) , match_not_eow_(0 != (flags & regex_constants::match_not_eow)) , match_not_null_(0 != (flags & regex_constants::match_not_null)) , match_continuous_(0 != (flags & regex_constants::match_continuous)) , match_partial_(0 != (flags & regex_constants::match_partial))
94 Пустое тело функции.
```

<a id="sym-1769831"></a>

## boost::xpressive::detail::match_state::match_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 134 · function

```
boost::xpressive::detail::match_state::match_state(BidiIter begin,BidiIter end,match_results & what,regex_impl const & impl,regex_constants::match_flag_type flags)
```

AST · строки 134–165

```
142 Инициализирует — : cur_(begin) , sub_matches_(0) , mark_count_(0) , begin_(begin) , end_(end) , flags_(flags) , found_partial_match_(false) , context_() // zero-initializes the fields of context_ , extras_(&core_access<BidiIter>::get_extras(what)) , action_list_() , action_list_tail_(&action_list_.next) , action_args_(&core_access<BidiIter>::get_action_args(what)) , attr_context_() // zero-initializes the fields of attr_context_ , next_search_(begin)
158 Вызывает this->extras_->sub_match_stack_.unwind()
161 Вызывает this->init_(impl, what)
164 Вызывает this->extras_->results_cache_.reclaim_all(access::get_nested_results(what))
```

<a id="sym-1769832"></a>

## boost::xpressive::detail::match_state::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 169 · function

```
void boost::xpressive::detail::match_state::reset(match_results & what,regex_impl const & impl)
```

AST · строки 169–181

```
171 Записывает в this->extras_ значение &core_access<BidiIter>::get_extras(what)
172 Записывает в this->action_list_.next значение 0
173 Записывает в this->action_list_tail_ значение &action_list_.next
174 Записывает в this->action_args_ значение &core_access<BidiIter>::get_action_args(what)
175 Записывает в this->attr_context_ значение attr_context()
176 Записывает в this->context_.prev_context_ значение 0
177 Записывает в this->found_partial_match_ значение false
178 Вызывает this->extras_->sub_match_stack_.unwind()
179 Вызывает this->init_(impl, what)
180 Вызывает this->extras_->results_cache_.reclaim_all(access::get_nested_results(what))
```

<a id="sym-1769833"></a>

## boost::xpressive::detail::match_state::push_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 186 · function

```
match_context boost::xpressive::detail::match_state::push_context(regex_impl const & impl,matchable const & next,match_context & prev)
```

AST · строки 186–206

```
189 Объявляет — match_context context = this->context_;
192 Объявляет — nested_results<BidiIter> &nested = access::get_nested_results(*context.results_ptr_);
193 Объявляет — match_results &what = this->extras_->results_cache_.append_new(nested);
196 Вызывает this->init_(impl, what)
199 Записывает в this->context_.prev_context_ значение &prev
200 Записывает в this->context_.next_ptr_ значение &next
203 Записывает в this->sub_matches_[0].begin_ значение this->cur_
205 Возвращает context
```

<a id="sym-1769834"></a>

## boost::xpressive::detail::match_state::pop_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 211 · function

```
bool boost::xpressive::detail::match_state::pop_context(regex_impl const & impl,bool success)
```

AST · строки 211–230

```
213 Объявляет — match_context &context = *this->context_.prev_context_;
214 Если (!success)
216   Объявляет — match_results &what = *context.results_ptr_;
217   Вызывает this->uninit_(impl, what)
220   Объявляет — nested_results<BidiIter> &nested = access::get_nested_results(what);
221   Вызывает this->extras_->results_cache_.reclaim_last(nested)
225 Записывает в this->context_ значение context
226 Объявляет — match_results &results = *this->context_.results_ptr_;
227 Записывает в this->sub_matches_ значение access::get_sub_matches(access::get_sub_match_vector(results))
228 Записывает в this->mark_count_ значение results.size()
229 Возвращает success
```

<a id="sym-1769835"></a>

## boost::xpressive::detail::match_state::swap_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 234 · function

```
void boost::xpressive::detail::match_state::swap_context(match_context & context)
```

AST · строки 234–240

```
236 Вызывает std::swap(this->context_, context)
237 Объявляет — match_results &results = *this->context_.results_ptr_;
238 Записывает в this->sub_matches_ значение access::get_sub_matches(access::get_sub_match_vector(results))
239 Записывает в this->mark_count_ значение results.size()
```

<a id="sym-1769836"></a>

## boost::xpressive::detail::match_state::bos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 243 · function

```
bool boost::xpressive::detail::match_state::bos() const
```

Результат определяет оператор == для левого операнда this->cur_ и правого операнда this->begin_.

AST · строки 243–246

```
245 Возвращает this->cur_ == this->begin_
```

<a id="sym-1769837"></a>

## boost::xpressive::detail::match_state::eos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 249 · function

```
bool boost::xpressive::detail::match_state::eos()
```

AST · строки 249–252

```
251 Возвращает this->cur_ == this->end_ && this->found_partial_match()
```

<a id="sym-1769838"></a>

## boost::xpressive::detail::match_state::is_active_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 255 · function

```
bool boost::xpressive::detail::match_state::is_active_regex(regex_impl const & impl) const
```

AST · строки 255–258

```
257 Возвращает impl.xpr_.get() == this->context_.results_ptr_->regex_id()
```

<a id="sym-1769839"></a>

## boost::xpressive::detail::match_state::sub_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 261 · function

```
sub_match_impl & boost::xpressive::detail::match_state::sub_match(int n)
```

Возвращает результат индексирования this->sub_matches_ значением n. Проверка допустимости индекса внутри оператора [] зависит от типа this->sub_matches_.

Границы Ctags · строки 261–264

```
263 Возвращает this->sub_matches_[n]
```

<a id="sym-1769840"></a>

## boost::xpressive::detail::match_state::set_partial_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 267 · function

```
void boost::xpressive::detail::match_state::set_partial_match()
```

AST · строки 267–273

```
269 Объявляет — sub_match_impl &sub0 = this->sub_match(0);
270 Записывает в sub0.first значение sub0.begin_
271 Записывает в sub0.second значение this->end_
272 Записывает в sub0.matched значение false
```

<a id="sym-1769841"></a>

## boost::xpressive::detail::match_state::get_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 276 · function

```
Traits const & boost::xpressive::detail::match_state::get_traits() const
```

Границы Ctags · строки 276–279

```
278 Возвращает static_cast<traits_holder<Traits> const *>(this->context_.traits_)->traits()
```

<a id="sym-1769842"></a>

## boost::xpressive::detail::match_state::init_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 283 · function

```
void boost::xpressive::detail::match_state::init_(regex_impl const & impl,match_results & what)
```

AST · строки 283–297

```
285 Объявляет — regex_id_type const id = impl.xpr_.get();
286 Объявляет — std::size_t const total_mark_count = impl.mark_count_ + impl.hidden_mark_count_ + 1;
289 Записывает в this->context_.results_ptr_ значение &what
290 Записывает в this->context_.traits_ значение impl.traits_.get()
291 Записывает в this->mark_count_ значение impl.mark_count_ + 1
292 Записывает в this->sub_matches_ значение this->extras_->sub_match_stack_.push_sequence(total_mark_count, sub_match_impl(begin_), detail::fill)
293 Обновляет this->sub_matches_ операцией += с impl.hidden_mark_count_
296 Вызывает access::init_match_results(what, id, impl.traits_, this->sub_matches_, this->mark_count_, impl.named_marks_)
```

<a id="sym-1769843"></a>

## boost::xpressive::detail::match_state::uninit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 299 · function

```
void boost::xpressive::detail::match_state::uninit_(regex_impl const & impl,match_results &)
```

Передаёт управление extras_->sub_match_stack_.unwind_to с аргументами this->sub_matches_ - impl.hidden_mark_count_. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает extras_->sub_match_stack_.unwind_to(this->sub_matches_ - impl.hidden_mark_count_)
```

<a id="sym-1769844"></a>

## boost::xpressive::detail::match_state::found_partial_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 304 · function

```
bool boost::xpressive::detail::match_state::found_partial_match()
```

AST · строки 304–308

```
306 Записывает в this->found_partial_match_ значение true
307 Возвращает true
```

<a id="sym-1769845"></a>

## boost::xpressive::detail::save_sub_matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 328 · function

```
memento<BidiIter> boost::xpressive::detail::save_sub_matches(match_state<BidiIter> & state)
```

AST · строки 328–342

```
330 Объявляет — memento<BidiIter> mem = { state.extras_->sub_match_stack_.push_sequence(state.mark_count_, sub_match_impl<BidiIter>(state.begin_)) , state.context_.results_ptr_->nested_results().size() , state.action_list_.next , state.action_list_tail_ , state.attr_context_ };
338 Записывает в state.action_list_.next значение 0
339 Записывает в state.action_list_tail_ значение &state.action_list_.next
340 Вызывает std::copy(state.sub_matches_, state.sub_matches_ + state.mark_count_, mem.old_sub_matches_)
341 Возвращает mem
```

<a id="sym-1769846"></a>

## boost::xpressive::detail::restore_action_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 348 · function

```
void boost::xpressive::detail::restore_action_queue(memento<BidiIter> const & mem,match_state<BidiIter> & state)
```

AST · строки 348–353

```
350 Записывает в state.action_list_.next значение mem.action_list_head_
351 Записывает в state.action_list_tail_ значение mem.action_list_tail_
352 Записывает в *state.action_list_tail_ значение 0
```

<a id="sym-1769847"></a>

## boost::xpressive::detail::restore_sub_matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 359 · function

```
void boost::xpressive::detail::restore_sub_matches(memento<BidiIter> const & mem,match_state<BidiIter> & state)
```

AST · строки 359–368

```
361 Операция — typedef core_access<BidiIter> access;
362 Объявляет — nested_results<BidiIter> &nested = access::get_nested_results(*state.context_.results_ptr_);
363 Объявляет — std::size_t count = nested.size() - mem.nested_results_count_;
364 Вызывает state.extras_->results_cache_.reclaim_last_n(nested, count)
365 Вызывает std::copy(mem.old_sub_matches_, mem.old_sub_matches_ + state.mark_count_, state.sub_matches_)
366 Вызывает state.extras_->sub_match_stack_.unwind_to(mem.old_sub_matches_)
367 Записывает в state.attr_context_ значение mem.attr_context_
```

<a id="sym-1769848"></a>

## boost::xpressive::detail::reclaim_sub_matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 374 · function

```
void boost::xpressive::detail::reclaim_sub_matches(memento<BidiIter> const & mem,match_state<BidiIter> & state,bool success)
```

AST · строки 374–388

```
376 Объявляет — std::size_t count = state.context_.results_ptr_->nested_results().size() - mem.nested_results_count_;
377 Если (count == 0)
379   Вызывает state.extras_->sub_match_stack_.unwind_to(mem.old_sub_matches_)
384 Если (!success)
386   Записывает в state.attr_context_ значение mem.attr_context_
```

<a id="sym-1769849"></a>

## boost::xpressive::detail::traits_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/state.hpp, строка 394 · function

```
Traits const & boost::xpressive::detail::traits_cast(match_state<BidiIter> const & state)
```

Границы Ctags · строки 394–397

```
396 Возвращает state.template get_traits<Traits>()
```

<a id="sym-1769850"></a>

## boost::xpressive::detail::sub_match_impl::sub_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_impl.hpp, строка 36 · function

```
boost::xpressive::detail::sub_match_impl::sub_match_impl(BidiIter const & begin)
```

AST · строки 36–42

```
37 Инициализирует — : sub_match<BidiIter>(begin, begin) , repeat_count_(0) , begin_(begin) , zero_width_(false)
41 Пустое тело функции.
```

<a id="sym-1769851"></a>

## boost::xpressive::detail::sub_match_iterator::sub_match_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 47 · function

```
boost::xpressive::detail::sub_match_iterator::sub_match_iterator(MainIter baseiter)
```

AST · строки 47–50

```
48 Инициализирует — : base_t(baseiter)
49 Пустое тело функции.
```

<a id="sym-1769852"></a>

## boost::xpressive::detail::sub_match_vector::sub_match_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 98 · function

```
boost::xpressive::detail::sub_match_vector::sub_match_vector()
```

AST · строки 98–102

```
99 Инициализирует — : size_(0) , sub_matches_(0)
101 Пустое тело функции.
```

<a id="sym-1769853"></a>

## boost::xpressive::detail::sub_match_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 104 · function

```
const_reference boost::xpressive::detail::sub_match_vector::operator [](size_type index) const
```

AST · строки 104–110

```
106 Объявляет — static value_type const s_null;
107 Возвращает (index >= this->size_) ? s_null : *static_cast<value_type const *>(&this->sub_matches_[ index ])
```

<a id="sym-1769854"></a>

## boost::xpressive::detail::sub_match_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 112 · function

```
size_type boost::xpressive::detail::sub_match_vector::size() const
```

AST · строки 112–115

```
114 Возвращает this->size_
```

<a id="sym-1769855"></a>

## boost::xpressive::detail::sub_match_vector::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 117 · function

```
bool boost::xpressive::detail::sub_match_vector::empty() const
```

AST · строки 117–120

```
119 Возвращает 0 == this->size()
```

<a id="sym-1769856"></a>

## boost::xpressive::detail::sub_match_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 122 · function

```
const_iterator boost::xpressive::detail::sub_match_vector::begin() const
```

Возвращает результат const_iterator с аргументами this->sub_matches_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает const_iterator(this->sub_matches_)
```

<a id="sym-1769857"></a>

## boost::xpressive::detail::sub_match_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 127 · function

```
const_iterator boost::xpressive::detail::sub_match_vector::end() const
```

Возвращает результат const_iterator с аргументами this->sub_matches_ + this->size_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает const_iterator(this->sub_matches_ + this->size_)
```

<a id="sym-1769858"></a>

## boost::xpressive::detail::sub_match_vector::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 132 · function

```
boost::xpressive::detail::sub_match_vector::operator bool_type() const
```

Границы Ctags · строки 132–135

```
134 Возвращает (!this->empty() && (*this)[0].matched) ? &dummy::i_ : 0
```

<a id="sym-1769859"></a>

## boost::xpressive::detail::sub_match_vector::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 137 · function

```
bool boost::xpressive::detail::sub_match_vector::operator !() const
```

AST · строки 137–140

```
139 Возвращает this->empty() || !(*this)[0].matched
```

<a id="sym-1769860"></a>

## boost::xpressive::detail::sub_match_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 142 · function

```
void boost::xpressive::detail::sub_match_vector::swap(sub_match_vector<BidiIter> & that)
```

AST · строки 142–146

```
144 Вызывает std::swap(this->size_, that.size_)
145 Вызывает std::swap(this->sub_matches_, that.sub_matches_)
```

<a id="sym-1769861"></a>

## boost::xpressive::detail::sub_match_vector::init_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 151 · function

```
void boost::xpressive::detail::sub_match_vector::init_(sub_match_impl<BidiIter> * sub_matches,size_type size)
```

AST · строки 151–155

```
153 Записывает в this->size_ значение size
154 Записывает в this->sub_matches_ значение sub_matches
```

<a id="sym-1769862"></a>

## boost::xpressive::detail::sub_match_vector::init_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/core/sub_match_vector.hpp, строка 157 · function

```
void boost::xpressive::detail::sub_match_vector::init_(sub_match_impl<BidiIter> * sub_matches,size_type size,sub_match_vector<BidiIter> const & that)
```

AST · строки 157–163

```
159 Вызывает BOOST_ASSERT(size == that.size_)
160 Записывает в this->size_ значение size
161 Записывает в this->sub_matches_ значение sub_matches
162 Вызывает std::copy(that.sub_matches_, that.sub_matches_ + that.size_, this->sub_matches_)
```

<a id="sym-1769863"></a>

## boost::xpressive::detail::make_dynamic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 201 · prototype

```
sequence<BidiIter> boost::xpressive::detail::make_dynamic(Matcher const & matcher)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769897)

<a id="sym-1769864"></a>

## boost::xpressive::detail::bind_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 239 · prototype

```
void boost::xpressive::detail::bind_args(let_<Args> const &,match_results<BidiIter> &)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770475)

<a id="sym-1769865"></a>

## boost::xpressive::detail::traits_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 316 · prototype

```
Traits const & boost::xpressive::detail::traits_cast(match_state<BidiIter> const & state)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769849)

<a id="sym-1769866"></a>

## boost::xpressive::detail::set_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 328 · prototype

```
void boost::xpressive::detail::set_char(compound_charset<Traits> & chset,Char ch,Traits const & tr,bool icase)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770214)

<a id="sym-1769867"></a>

## boost::xpressive::detail::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 331 · prototype

```
void boost::xpressive::detail::set_range(compound_charset<Traits> & chset,Char from,Char to,Traits const & tr,bool icase)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770215)

<a id="sym-1769868"></a>

## boost::xpressive::detail::set_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 334 · prototype

```
void boost::xpressive::detail::set_class(compound_charset<Traits> & chset,typename Traits::char_class_type char_class,bool no,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770216)

<a id="sym-1769869"></a>

## boost::xpressive::detail::set_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 337 · prototype

```
void boost::xpressive::detail::set_char(basic_chset<Char> & chset,Char ch,Traits const & tr,bool icase)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770199)

<a id="sym-1769870"></a>

## boost::xpressive::detail::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 340 · prototype

```
void boost::xpressive::detail::set_range(basic_chset<Char> & chset,Char from,Char to,Traits const & tr,bool icase)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770200)

<a id="sym-1769871"></a>

## boost::xpressive::detail::set_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 343 · prototype

```
void boost::xpressive::detail::set_class(basic_chset<Char> & chset,typename Traits::char_class_type char_class,bool no,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770201)

<a id="sym-1769872"></a>

## boost::xpressive::detail::make_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 347 · prototype

```
static_xpression<Matcher> const boost::xpressive::detail::make_static(Matcher const & matcher)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770004)

<a id="sym-1769873"></a>

## boost::xpressive::detail::make_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 351 · prototype

```
static_xpression<Matcher,Next> const boost::xpressive::detail::make_static(Matcher const & matcher,Next const & next)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770005)

<a id="sym-1769874"></a>

## boost::xpressive::detail::get_mark_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 353 · prototype

```
int boost::xpressive::detail::get_mark_number(basic_mark_tag const &)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770011)

<a id="sym-1769875"></a>

## boost::xpressive::detail::static_compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 356 · prototype

```
void boost::xpressive::detail::static_compile(Xpr const & xpr,shared_ptr<regex_impl<BidiIter>> const & impl)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769979)

<a id="sym-1769876"></a>

## boost::xpressive::detail::make_simple_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 361 · prototype

```
void boost::xpressive::detail::make_simple_repeat(quant_spec const & spec,sequence<BidiIter> & seq,Xpr const & xpr)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769904)

<a id="sym-1769877"></a>

## boost::xpressive::detail::make_simple_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 364 · prototype

```
void boost::xpressive::detail::make_simple_repeat(quant_spec const & spec,sequence<BidiIter> & seq)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769905)

<a id="sym-1769878"></a>

## boost::xpressive::detail::make_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 367 · prototype

```
void boost::xpressive::detail::make_repeat(quant_spec const & spec,sequence<BidiIter> & seq,int mark_nbr)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769909)

<a id="sym-1769879"></a>

## boost::xpressive::detail::make_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 370 · prototype

```
void boost::xpressive::detail::make_repeat(quant_spec const & spec,sequence<BidiIter> & seq)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769908)

<a id="sym-1769880"></a>

## boost::xpressive::detail::make_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 373 · prototype

```
void boost::xpressive::detail::make_optional(quant_spec const & spec,sequence<BidiIter> & seq)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769906)

<a id="sym-1769881"></a>

## boost::xpressive::detail::make_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 376 · prototype

```
void boost::xpressive::detail::make_optional(quant_spec const & spec,sequence<BidiIter> & seq,int mark_nbr)
```

[Разбор связанной реализации](symbols-1770.md#sym-1769907)

<a id="sym-1769882"></a>

## boost::xpressive::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/detail_fwd.hpp, строка 482 · prototype

```
Traits::char_class_type boost::xpressive::lookup_classname(Traits const & traits,char const (& cname)[N],bool icase=false)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770668)

<a id="sym-1769883"></a>

## boost::xpressive::detail::invalid_xpression::invalid_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 39 · function

```
boost::xpressive::detail::invalid_xpression::invalid_xpression()
```

AST · строки 39–43

```
40 Инициализирует — : matchable_ex<BidiIter>()
42 Вызывает intrusive_ptr_add_ref(this)
```

<a id="sym-1769884"></a>

## boost::xpressive::detail::invalid_xpression::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 45 · function

```
bool boost::xpressive::detail::invalid_xpression::match(match_state<BidiIter> &) const
```

AST · строки 45–49

```
47 Вызывает BOOST_ASSERT(false)
48 Возвращает false
```

<a id="sym-1769885"></a>

## boost::xpressive::detail::get_invalid_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 55 · function

```
shared_matchable<BidiIter> const & boost::xpressive::detail::get_invalid_xpression()
```

Границы Ctags · строки 55–61

```
57 Объявляет — static invalid_xpression<BidiIter> const invalid_xpr;
58 Объявляет — static intrusive_ptr<matchable_ex<BidiIter> const> const invalid_ptr(&invalid_xpr);
59 Объявляет — static shared_matchable<BidiIter> const invalid_matchable(invalid_ptr);
60 Возвращает invalid_matchable
```

<a id="sym-1769886"></a>

## boost::xpressive::detail::dynamic_xpression::dynamic_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 72 · function

```
boost::xpressive::detail::dynamic_xpression::dynamic_xpression(Matcher const & matcher=Matcher ())
```

AST · строки 72–76

```
73 Инициализирует — : Matcher(matcher) , next_(get_invalid_xpression<BidiIter>())
75 Пустое тело функции.
```

<a id="sym-1769887"></a>

## boost::xpressive::detail::dynamic_xpression::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 78 · function

```
bool boost::xpressive::detail::dynamic_xpression::match(match_state<BidiIter> & state) const
```

AST · строки 78–81

```
80 Возвращает this->Matcher::match(state, *this->next_.matchable())
```

<a id="sym-1769888"></a>

## boost::xpressive::detail::dynamic_xpression::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 83 · function

```
void boost::xpressive::detail::dynamic_xpression::link(xpression_linker<char_type> & linker) const
```

AST · строки 83–87

```
85 Вызывает linker.accept(*static_cast<Matcher const *>(this), this->next_.matchable().get())
86 Вызывает this->next_.link(linker)
```

<a id="sym-1769889"></a>

## boost::xpressive::detail::dynamic_xpression::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 89 · function

```
void boost::xpressive::detail::dynamic_xpression::peek(xpression_peeker<char_type> & peeker) const
```

AST · строки 89–92

```
91 Вызывает this->peek_next_(peeker.accept(*static_cast<Matcher const *>(this)), peeker)
```

<a id="sym-1769890"></a>

## boost::xpressive::detail::dynamic_xpression::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 94 · function

```
void boost::xpressive::detail::dynamic_xpression::repeat(quant_spec const & spec,sequence<BidiIter> & seq) const
```

AST · строки 94–97

```
96 Вызывает this->repeat_(spec, seq, quant_type<Matcher>(), is_same<Matcher, mark_begin_matcher>())
```

<a id="sym-1769891"></a>

## boost::xpressive::detail::dynamic_xpression::peek_next_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 102 · function

```
void boost::xpressive::detail::dynamic_xpression::peek_next_(mpl::true_,xpression_peeker<char_type> & peeker) const
```

Передаёт управление this->next_.peek с аргументами peeker. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает this->next_.peek(peeker)
```

<a id="sym-1769892"></a>

## boost::xpressive::detail::dynamic_xpression::peek_next_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 107 · function

```
void boost::xpressive::detail::dynamic_xpression::peek_next_(mpl::false_,xpression_peeker<char_type> &) const
```

AST · строки 107–110

```
108 Пустое тело функции.
```

<a id="sym-1769893"></a>

## boost::xpressive::detail::dynamic_xpression::repeat_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 112 · function

```
void boost::xpressive::detail::dynamic_xpression::repeat_(quant_spec const & spec,sequence<BidiIter> & seq,mpl::int_<quant_none>,mpl::false_) const
```

AST · строки 112–124

```
114 Если (quant_none == seq.quant())
116   Вызывает BOOST_THROW_EXCEPTION( regex_error(regex_constants::error_badrepeat, "expression cannot be quantified") )
120 Иначе
122   Вызывает this->repeat_(spec, seq, mpl::int_<quant_variable_width>(), mpl::false_())
```

<a id="sym-1769894"></a>

## boost::xpressive::detail::dynamic_xpression::repeat_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 126 · function

```
void boost::xpressive::detail::dynamic_xpression::repeat_(quant_spec const & spec,sequence<BidiIter> & seq,mpl::int_<quant_fixed_width>,mpl::false_) const
```

AST · строки 126–136

```
128 Если (this->next_ == get_invalid_xpression<BidiIter>())
130   Вызывает make_simple_repeat(spec, seq, matcher_wrapper<Matcher>(*this))
132 Иначе
134   Вызывает this->repeat_(spec, seq, mpl::int_<quant_variable_width>(), mpl::false_())
```

<a id="sym-1769895"></a>

## boost::xpressive::detail::dynamic_xpression::repeat_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 138 · function

```
void boost::xpressive::detail::dynamic_xpression::repeat_(quant_spec const & spec,sequence<BidiIter> & seq,mpl::int_<quant_variable_width>,mpl::false_) const
```

AST · строки 138–148

```
140 Если (!is_unknown(seq.width()) && seq.pure())
142   Вызывает make_simple_repeat(spec, seq)
144 Иначе
146   Вызывает make_repeat(spec, seq)
```

<a id="sym-1769896"></a>

## boost::xpressive::detail::dynamic_xpression::repeat_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 150 · function

```
void boost::xpressive::detail::dynamic_xpression::repeat_(quant_spec const & spec,sequence<BidiIter> & seq,mpl::int_<quant_fixed_width>,mpl::true_) const
```

Передаёт управление make_repeat с аргументами spec, seq, this->mark_number_. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает make_repeat(spec, seq, this->mark_number_)
```

<a id="sym-1769897"></a>

## boost::xpressive::detail::make_dynamic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 161 · function

```
sequence<BidiIter> boost::xpressive::detail::make_dynamic(Matcher const & matcher)
```

AST · строки 161–166

```
163 Операция — typedef dynamic_xpression<Matcher, BidiIter> xpression_type;
164 Объявляет — intrusive_ptr<xpression_type> xpr(new xpression_type(matcher));
165 Возвращает sequence<BidiIter>(xpr)
```

<a id="sym-1769898"></a>

## boost::xpressive::detail::alternates_vector::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 174 · prototype

```
boost::xpressive::detail::alternates_vector::BOOST_STATIC_CONSTANT(std::size_t,width=unknown_width::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769899"></a>

## boost::xpressive::detail::alternates_vector::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 175 · prototype

```
boost::xpressive::detail::alternates_vector::BOOST_STATIC_CONSTANT(bool,pure=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769900"></a>

## boost::xpressive::detail::matcher_wrapper::matcher_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 184 · function

```
boost::xpressive::detail::matcher_wrapper::matcher_wrapper(Matcher const & matcher=Matcher ())
```

AST · строки 184–187

```
185 Инициализирует — : Matcher(matcher)
186 Пустое тело функции.
```

<a id="sym-1769901"></a>

## boost::xpressive::detail::matcher_wrapper::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 190 · function

```
bool boost::xpressive::detail::matcher_wrapper::match(match_state<BidiIter> & state) const
```

AST · строки 190–193

```
192 Возвращает this->Matcher::match(state, matcher_wrapper<true_matcher>())
```

<a id="sym-1769902"></a>

## boost::xpressive::detail::matcher_wrapper::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 196 · function

```
void boost::xpressive::detail::matcher_wrapper::link(xpression_linker<Char> & linker) const
```

AST · строки 196–199

```
198 Вызывает linker.accept(*static_cast<Matcher const *>(this), 0)
```

<a id="sym-1769903"></a>

## boost::xpressive::detail::matcher_wrapper::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 202 · function

```
void boost::xpressive::detail::matcher_wrapper::peek(xpression_peeker<Char> & peeker) const
```

AST · строки 202–205

```
204 Вызывает peeker.accept(*static_cast<Matcher const *>(this))
```

<a id="sym-1769904"></a>

## boost::xpressive::detail::make_simple_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 212 · function

```
void boost::xpressive::detail::make_simple_repeat(quant_spec const & spec,sequence<BidiIter> & seq,Xpr const & xpr)
```

AST · строки 212–224

```
214 Если (spec.greedy_)
216   Объявляет — simple_repeat_matcher<Xpr, mpl::true_> quant(xpr, spec.min_, spec.max_, seq.width().value());
217   Записывает в seq значение make_dynamic<BidiIter>(quant)
219 Иначе
221   Объявляет — simple_repeat_matcher<Xpr, mpl::false_> quant(xpr, spec.min_, spec.max_, seq.width().value());
222   Записывает в seq значение make_dynamic<BidiIter>(quant)
```

<a id="sym-1769905"></a>

## boost::xpressive::detail::make_simple_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 230 · function

```
void boost::xpressive::detail::make_simple_repeat(quant_spec const & spec,sequence<BidiIter> & seq)
```

AST · строки 230–234

```
232 Обновляет seq операцией += с make_dynamic<BidiIter>(true_matcher())
233 Вызывает make_simple_repeat(spec, seq, seq.xpr())
```

<a id="sym-1769906"></a>

## boost::xpressive::detail::make_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 240 · function

```
void boost::xpressive::detail::make_optional(quant_spec const & spec,sequence<BidiIter> & seq)
```

AST · строки 240–254

```
242 Операция — typedef shared_matchable<BidiIter> xpr_type;
243 Обновляет seq операцией += с make_dynamic<BidiIter>(alternate_end_matcher())
244 Если (spec.greedy_)
246   Объявляет — optional_matcher<xpr_type, mpl::true_> opt(seq.xpr());
247   Записывает в seq значение make_dynamic<BidiIter>(opt)
249 Иначе
251   Объявляет — optional_matcher<xpr_type, mpl::false_> opt(seq.xpr());
252   Записывает в seq значение make_dynamic<BidiIter>(opt)
```

<a id="sym-1769907"></a>

## boost::xpressive::detail::make_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 260 · function

```
void boost::xpressive::detail::make_optional(quant_spec const & spec,sequence<BidiIter> & seq,int mark_nbr)
```

AST · строки 260–274

```
262 Операция — typedef shared_matchable<BidiIter> xpr_type;
263 Обновляет seq операцией += с make_dynamic<BidiIter>(alternate_end_matcher())
264 Если (spec.greedy_)
266   Объявляет — optional_mark_matcher<xpr_type, mpl::true_> opt(seq.xpr(), mark_nbr);
267   Записывает в seq значение make_dynamic<BidiIter>(opt)
269 Иначе
271   Объявляет — optional_mark_matcher<xpr_type, mpl::false_> opt(seq.xpr(), mark_nbr);
272   Записывает в seq значение make_dynamic<BidiIter>(opt)
```

<a id="sym-1769908"></a>

## boost::xpressive::detail::make_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 280 · function

```
void boost::xpressive::detail::make_repeat(quant_spec const & spec,sequence<BidiIter> & seq)
```

AST · строки 280–298

```
283 Если (1 < spec.max_)
286   Объявляет — int mark_nbr = -static_cast<int>(++*spec.hidden_mark_count_);
287   Записывает в seq значение make_dynamic<BidiIter>(mark_begin_matcher(mark_nbr)) + seq + make_dynamic<BidiIter>(mark_end_matcher(mark_nbr))
289   Вызывает make_repeat(spec, seq, mark_nbr)
290   Завершает вызов без значения
294 Если (0 == spec.min_)
296   Вызывает make_optional(spec, seq)
```

<a id="sym-1769909"></a>

## boost::xpressive::detail::make_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/dynamic.hpp, строка 304 · function

```
void boost::xpressive::detail::make_repeat(quant_spec const & spec,sequence<BidiIter> & seq,int mark_nbr)
```

AST · строки 304–333

```
306 Вызывает BOOST_ASSERT(spec.max_)
309 Если (1 < spec.max_)
312   Объявляет — unsigned int min = spec.min_ ? spec.min_ : 1U;
313   Объявляет — repeat_begin_matcher repeat_begin(mark_nbr);
314   Если (spec.greedy_)
316     Объявляет — repeat_end_matcher<mpl::true_> repeat_end(mark_nbr, min, spec.max_);
317     Записывает в seq значение make_dynamic<BidiIter>(repeat_begin) + seq + make_dynamic<BidiIter>(repeat_end)
320   Иначе
322     Объявляет — repeat_end_matcher<mpl::false_> repeat_end(mark_nbr, min, spec.max_);
323     Записывает в seq значение make_dynamic<BidiIter>(repeat_begin) + seq + make_dynamic<BidiIter>(repeat_end)
329 Если (0 == spec.min_)
331   Вызывает make_optional(spec, seq, mark_nbr)
```

<a id="sym-1769910"></a>

## boost::xpressive::detail::matchable::~matchable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 47 · function

```
boost::xpressive::detail::matchable::~matchable()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1769911"></a>

## boost::xpressive::detail::matchable::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 48 · prototype

```
bool boost::xpressive::detail::matchable::match(match_state<BidiIter> & state) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1769912"></a>

## boost::xpressive::detail::matchable_ex::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 61 · function

```
void boost::xpressive::detail::matchable_ex::link(xpression_linker<char_type> &) const
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1769913"></a>

## boost::xpressive::detail::matchable_ex::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 65 · function

```
void boost::xpressive::detail::matchable_ex::peek(xpression_peeker<char_type> & peeker) const
```

Передаёт управление peeker.fail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает peeker.fail()
```

<a id="sym-1769914"></a>

## boost::xpressive::detail::matchable_ex::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 70 · function

```
void boost::xpressive::detail::matchable_ex::repeat(quant_spec const &,sequence<BidiIter> &) const
```

AST · строки 70–75

```
72 Вызывает BOOST_THROW_EXCEPTION( regex_error(regex_constants::error_badrepeat, "expression cannot be quantified") )
```

<a id="sym-1769915"></a>

## boost::xpressive::detail::matchable_ex::push_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 89 · function

```
bool boost::xpressive::detail::matchable_ex::push_match(match_state<BidiIter> & state) const
```

AST · строки 89–93

```
91 Вызывает BOOST_MPL_ASSERT((is_same<Top, matchable_ex<BidiIter> >))
92 Возвращает this->match(state)
```

<a id="sym-1769916"></a>

## boost::xpressive::detail::matchable_ex::top_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 95 · function

```
bool boost::xpressive::detail::matchable_ex::top_match(match_state<BidiIter> & state,void const * top)
```

AST · строки 95–98

```
97 Возвращает static_cast<matchable_ex<BidiIter> const *>(top)->match(state)
```

<a id="sym-1769917"></a>

## boost::xpressive::detail::matchable_ex::pop_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 100 · function

```
bool boost::xpressive::detail::matchable_ex::pop_match(match_state<BidiIter> & state,void const * top)
```

AST · строки 100–103

```
102 Возвращает static_cast<matchable_ex<BidiIter> const *>(top)->match(state)
```

<a id="sym-1769918"></a>

## boost::xpressive::detail::matchable_ex::skip_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 105 · function

```
bool boost::xpressive::detail::matchable_ex::skip_match(match_state<BidiIter> & state) const
```

Возвращает результат this->match с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает this->match(state)
```

<a id="sym-1769919"></a>

## boost::xpressive::detail::shared_matchable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 120 · prototype

```
boost::xpressive::detail::shared_matchable::BOOST_STATIC_CONSTANT(std::size_t,width=unknown_width::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769920"></a>

## boost::xpressive::detail::shared_matchable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 121 · prototype

```
boost::xpressive::detail::shared_matchable::BOOST_STATIC_CONSTANT(bool,pure=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769921"></a>

## boost::xpressive::detail::shared_matchable::shared_matchable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 123 · function

```
boost::xpressive::detail::shared_matchable::shared_matchable(matchable_ptr const & xpr=matchable_ptr ())
```

AST · строки 123–126

```
124 Инициализирует — : xpr_(xpr)
125 Пустое тело функции.
```

<a id="sym-1769922"></a>

## boost::xpressive::detail::shared_matchable::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 128 · function

```
bool boost::xpressive::detail::shared_matchable::operator !() const
```

Возвращает результат применения оператора ! к this->xpr_.

AST · строки 128–131

```
130 Возвращает !this->xpr_
```

<a id="sym-1769923"></a>

## boost::xpressive::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 133 · function

```
bool boost::xpressive::detail::operator ==(shared_matchable<BidiIter> const & left,shared_matchable<BidiIter> const & right)
```

Результат определяет оператор == для левого операнда left.xpr_ и правого операнда right.xpr_.

AST · строки 133–136

```
135 Возвращает left.xpr_ == right.xpr_
```

<a id="sym-1769924"></a>

## boost::xpressive::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 138 · function

```
bool boost::xpressive::detail::operator !=(shared_matchable<BidiIter> const & left,shared_matchable<BidiIter> const & right)
```

Результат определяет оператор != для левого операнда left.xpr_ и правого операнда right.xpr_.

AST · строки 138–141

```
140 Возвращает left.xpr_ != right.xpr_
```

<a id="sym-1769925"></a>

## boost::xpressive::detail::shared_matchable::matchable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 143 · function

```
matchable_ptr const & boost::xpressive::detail::shared_matchable::matchable() const
```

Границы Ctags · строки 143–146

```
145 Возвращает this->xpr_
```

<a id="sym-1769926"></a>

## boost::xpressive::detail::shared_matchable::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 148 · function

```
bool boost::xpressive::detail::shared_matchable::match(match_state<BidiIter> & state) const
```

Возвращает результат this->xpr_->match с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает this->xpr_->match(state)
```

<a id="sym-1769927"></a>

## boost::xpressive::detail::shared_matchable::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 153 · function

```
void boost::xpressive::detail::shared_matchable::link(xpression_linker<char_type> & linker) const
```

Передаёт управление this->xpr_->link с аргументами linker. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает this->xpr_->link(linker)
```

<a id="sym-1769928"></a>

## boost::xpressive::detail::shared_matchable::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 158 · function

```
void boost::xpressive::detail::shared_matchable::peek(xpression_peeker<char_type> & peeker) const
```

Передаёт управление this->xpr_->peek с аргументами peeker. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает this->xpr_->peek(peeker)
```

<a id="sym-1769929"></a>

## boost::xpressive::detail::shared_matchable::push_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/matchable.hpp, строка 165 · function

```
bool boost::xpressive::detail::shared_matchable::push_match(match_state<BidiIter> & state) const
```

AST · строки 165–169

```
167 Вызывает BOOST_MPL_ASSERT((is_same<Top, matchable_ex<BidiIter> >))
168 Возвращает this->match(state)
```

<a id="sym-1769930"></a>

## boost::xpressive::detail::char_overflow_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parse_charset.hpp, строка 54 · function

```
void boost::xpressive::detail::char_overflow_handler::operator ()(numeric::range_check_result result) const
```

AST · строки 54–65

```
56 Если (numeric::cInRange != result)
58   Вызывает BOOST_THROW_EXCEPTION( regex_error( regex_constants::error_escape , "character escape too large to fit in target character type" ) )
```

<a id="sym-1769931"></a>

## boost::xpressive::detail::parse_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parse_charset.hpp, строка 73 · function

```
escape_value<typename iterator_value<FwdIter>::type,typename CompilerTraits::regex_traits::char_class_type> boost::xpressive::detail::parse_escape(FwdIter & begin,FwdIter end,CompilerTraits & tr)
```

AST с фрагментами · строки 73–185

```
75 Объявляет — using namespace regex_constants;
76 Операция — typedef typename iterator_value<FwdIter>::type char_type;
77 Операция — typedef typename CompilerTraits::regex_traits regex_traits;
78 Операция — typedef typename regex_traits::char_class_type char_class_type;
81 Операция — typedef typename boost::uint_t<CHAR_BIT * sizeof(char_type)>::least uchar_t;
82 Вызывает BOOST_MPL_ASSERT_RELATION(sizeof(uchar_t), ==, sizeof(char_type))
83 Операция — typedef numeric::conversion_traits<uchar_t, int> converstion_traits;
85 Вызывает BOOST_XPR_ENSURE_(begin != end, error_escape, "unexpected end of pattern found")
86 Объявляет — numeric::converter<int, uchar_t, converstion_traits, char_overflow_handler> converter;
87 Объявляет — escape_value<char_type,char_class_type> esc = { 0, 0, 0, escape_char };
88 Объявляет — bool const icase = (0 != (regex_constants::icase_ & tr.flags()));
89 Объявляет — regex_traits const &rxtraits = tr.traits();
90 Объявляет — FwdIter tmp;
92 Записывает в esc.class_ значение rxtraits.lookup_classname(begin, begin + 1, icase)
93 Если (0 != esc.class_)
95   Записывает в esc.type_ значение escape_class
96   Возвращает esc
99 Если (-1 != rxtraits.value(*begin, 8))
101   Записывает в esc.ch_ значение converter(toi(begin, end, rxtraits, 8, 0777))
102   Возвращает esc
105 Выбор ветви — switch(*begin)
108   Ветка BOOST_XPR_CHAR_(char_type, 'a')
109     Записывает в esc.ch_ значение BOOST_XPR_CHAR_(char_type, '\a')
110     Операция — ++begin
111     Выходит из ближайшего цикла или switch — break;
113   Ветка BOOST_XPR_CHAR_(char_type, 'e')
114     Записывает в esc.ch_ значение converter(27)
115     Операция — ++begin
116     Выходит из ближайшего цикла или switch — break;
118   Ветка BOOST_XPR_CHAR_(char_type, 'c')
119     Вызывает BOOST_XPR_ENSURE_(++begin != end, error_escape, "unexpected end of pattern found")
120     Вызывает BOOST_XPR_ENSURE_ ( rxtraits.in_range(BOOST_XPR_CHAR_(char_type, 'a'), BOOST_XPR_CHAR_(char_type, 'z'), *begin) || rxtraits.in_range(BOOST_XPR_CHAR_(char_type, 'A'), BOOST_XPR_CHAR_(char_type, 'Z'), *begin) , error_escape , "invalid escape control letter; must be one of a-z or A-Z" )
128     Записывает в esc.ch_ значение converter(*begin % 32)
129     Операция — ++begin
130     Выходит из ближайшего цикла или switch — break;
132   Ветка BOOST_XPR_CHAR_(char_type, 'f')
133     Записывает в esc.ch_ значение BOOST_XPR_CHAR_(char_type, '\f')
134     Операция — ++begin
135     Выходит из ближайшего цикла или switch — break;
137   Ветка BOOST_XPR_CHAR_(char_type, 'n')
138     Записывает в esc.ch_ значение BOOST_XPR_CHAR_(char_type, '\n')
139     Операция — ++begin
140     Выходит из ближайшего цикла или switch — break;
142   Ветка BOOST_XPR_CHAR_(char_type, 'r')
143     Записывает в esc.ch_ значение BOOST_XPR_CHAR_(char_type, '\r')
144     Операция — ++begin
145     Выходит из ближайшего цикла или switch — break;
147   Ветка BOOST_XPR_CHAR_(char_type, 't')
148     Записывает в esc.ch_ значение BOOST_XPR_CHAR_(char_type, '\t')
149     Операция — ++begin
150     Выходит из ближайшего цикла или switch — break;
152   Ветка BOOST_XPR_CHAR_(char_type, 'v')
153     Записывает в esc.ch_ значение BOOST_XPR_CHAR_(char_type, '\v')
154     Операция — ++begin
155     Выходит из ближайшего цикла или switch — break;
157   Ветка BOOST_XPR_CHAR_(char_type, 'x')
158     Вызывает BOOST_XPR_ENSURE_(++begin != end, error_escape, "unexpected end of pattern found")
159     Записывает в tmp значение begin
160     Записывает в esc.ch_ значение converter(toi(begin, end, rxtraits, 16, 0xff))
161     Вызывает BOOST_XPR_ENSURE_(2 == std::distance(tmp, begin), error_escape, "invalid hex escape : " "must be \\x HexDigit HexDigit")
163     Выходит из ближайшего цикла или switch — break;
165   Ветка BOOST_XPR_CHAR_(char_type, 'u')
166     Вызывает BOOST_XPR_ENSURE_(++begin != end, error_escape, "unexpected end of pattern found")
167     Записывает в tmp значение begin
168     Записывает в esc.ch_ значение converter(toi(begin, end, rxtraits, 16, 0xffff))
169     Вызывает BOOST_XPR_ENSURE_(4 == std::distance(tmp, begin), error_escape, "invalid Unicode escape : " "must be \\u HexDigit HexDigit HexDigit HexDigit")
171     Выходит из ближайшего цикла или switch — break;
173   Ветка BOOST_XPR_CHAR_(char_type, '\\')
178   Ветка default
179     Записывает в esc.ch_ значение *begin
180     Операция — ++begin
181     Выходит из ближайшего цикла или switch — break;
184 Возвращает esc
```

<a id="sym-1769932"></a>

## boost::xpressive::detail::parse_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parse_charset.hpp, строка 191 · function

```
void boost::xpressive::detail::parse_charset(FwdIter & begin,FwdIter end,compound_charset<RegexTraits> & chset,CompilerTraits & tr)
```

AST · строки 191–364

```
199 Объявляет — using namespace regex_constants;
200 Операция — typedef typename RegexTraits::char_type char_type;
201 Операция — typedef typename RegexTraits::char_class_type char_class_type;
202 Вызывает BOOST_XPR_ENSURE_(begin != end, error_brack, "unexpected end of pattern found")
203 Объявляет — RegexTraits const &rxtraits = tr.traits();
204 Объявляет — bool const icase = (0 != (regex_constants::icase_ & tr.flags()));
205 Объявляет — FwdIter iprev = FwdIter();
206 Объявляет — escape_value<char_type, char_class_type> esc = {0, 0, 0, escape_char};
207 Объявляет — bool invert = false;
210 Если (begin != end && token_charset_invert == tr.get_charset_token(iprev = begin, end))
212   Записывает в begin значение iprev
213   Записывает в invert значение true
217 Если (begin != end && token_charset_end == tr.get_charset_token(iprev = begin, end))
219   Цикл — for(; begin != iprev; ++begin)
221     Вызывает chset.set_char(*begin, rxtraits, icase)
225 Объявляет — compiler_token_type tok;
226 Объявляет — char_type ch_prev = char_type(), ch_next = char_type();
227 Объявляет — bool have_prev = false;
229 Вызывает BOOST_XPR_ENSURE_(begin != end, error_brack, "unexpected end of pattern found")
232 Записывает в iprev значение begin
233 Записывает в tok значение tr.get_charset_token(begin, end)
234 Тело цикла — do
236   Вызывает BOOST_XPR_ENSURE_(begin != end, error_brack, "unexpected end of pattern found")
238   Если (token_charset_hyphen == tok && have_prev)
241     Объявляет — FwdIter iprev2 = begin;
242     Записывает в have_prev значение false
245     Выбор ветви — switch(tr.get_charset_token(begin, end))
247       Ветка token_charset_hyphen
248       Ветка token_charset_invert
249         Записывает в begin значение iprev2
250         Операция — BOOST_FALLTHROUGH
251       Ветка token_literal
252         Записывает в ch_next значение *begin++
253         Вызывает BOOST_XPR_ENSURE_(ch_prev <= ch_next, error_range, "invalid charset range")
254         Вызывает chset.set_range(ch_prev, ch_next, rxtraits, icase)
255         Переходит к следующей итерации — continue;
256       Ветка token_charset_backspace
257         Записывает в ch_next значение char_type(8)
258         Вызывает BOOST_XPR_ENSURE_(ch_prev <= ch_next, error_range, "invalid charset range")
259         Вызывает chset.set_range(ch_prev, ch_next, rxtraits, icase)
260         Переходит к следующей итерации — continue;
261       Ветка token_escape
262         Записывает в esc значение parse_escape(begin, end, tr)
263         Если (escape_char == esc.type_)
265           Вызывает BOOST_XPR_ENSURE_(ch_prev <= esc.ch_, error_range, "invalid charset range")
266           Вызывает chset.set_range(ch_prev, esc.ch_, rxtraits, icase)
267           Переходит к следующей итерации — continue;
269         Операция — BOOST_FALLTHROUGH
270       Ветка token_charset_end
271       Ветка default
272         Записывает в begin значение iprev
273         Вызывает chset.set_char(ch_prev, rxtraits, icase)
274         Вызывает chset.set_char(*begin++, rxtraits, icase)
275         Переходит к следующей итерации — continue;
279   Если (have_prev)
281     Вызывает chset.set_char(ch_prev, rxtraits, icase)
282     Записывает в have_prev значение false
285   Выбор ветви — switch(tok)
287     Ветка token_charset_hyphen
288     Ветка token_charset_invert
289     Ветка token_charset_end
290     Ветка token_posix_charset_end
291       Записывает в begin значение iprev
292       Записывает в ch_prev значение *begin++
293       Записывает в have_prev значение true
294       Переходит к следующей итерации — continue;
296     Ветка token_charset_backspace
297       Записывает в ch_prev значение char_type(8)
298       Записывает в have_prev значение true
299       Переходит к следующей итерации — continue;
301     Ветка token_posix_charset_begin
303       Объявляет — FwdIter tmp = begin, start = begin;
304       Объявляет — bool invert = (token_charset_invert == tr.get_charset_token(tmp, end));
305       Если (invert)
307         Записывает в begin значение start = tmp
309       Цикл с условием — while(token_literal == (tok = tr.get_charset_token(begin, end)))
311         Записывает в tmp значение ++begin
312         Вызывает BOOST_XPR_ENSURE_(begin != end, error_brack, "unexpected end of pattern found")
314       Если (token_posix_charset_end == tok)
316         Объявляет — char_class_type chclass = rxtraits.lookup_classname(start, tmp, icase);
317         Вызывает BOOST_XPR_ENSURE_(0 != chclass, error_ctype, "unknown class name")
318         Вызывает chset.set_class(chclass, invert)
319         Переходит к следующей итерации — continue;
321       Записывает в begin значение iprev
322       Записывает в ch_prev значение *begin++
323       Записывает в have_prev значение true
325       Переходит к следующей итерации — continue;
327     Ветка token_escape
328       Записывает в esc значение parse_escape(begin, end, tr)
329       Если (escape_char == esc.type_)
331         Записывает в ch_prev значение esc.ch_
332         Записывает в have_prev значение true
334       Иначе
334         Если (escape_class == esc.type_)
336           Объявляет — char_class_type upper_ = lookup_classname(rxtraits, "upper");
337           Вызывает BOOST_ASSERT(0 != upper_)
338           Вызывает chset.set_class(esc.class_, rxtraits.isctype(*begin++, upper_))
340         Иначе
342           Вызывает BOOST_ASSERT(false)
344       Переходит к следующей итерации — continue;
346     Ветка default
347       Записывает в ch_prev значение *begin++
348       Записывает в have_prev значение true
349       Переходит к следующей итерации — continue;
234 Условие продолжения — (BOOST_XPR_ENSURE_((iprev = begin) != end, error_brack, "unexpected end of pattern found"), token_charset_end != (tok = tr.get_charset_token(begin, end)))
355 Если (have_prev)
357   Вызывает chset.set_char(ch_prev, rxtraits, icase)
360 Если (invert)
362   Вызывает chset.inverse()
```

<a id="sym-1769933"></a>

## boost::xpressive::detail::make_char_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 52 · function

```
sequence<BidiIter> boost::xpressive::detail::make_char_xpression(Char ch,regex_constants::syntax_option_type flags,Traits const & tr)
```

AST · строки 52–69

```
59 Если (0 != (regex_constants::icase_ & flags))
61   Объявляет — literal_matcher<Traits, mpl::true_, mpl::false_> matcher(ch, tr);
62   Возвращает make_dynamic<BidiIter>(matcher)
64 Иначе
66   Объявляет — literal_matcher<Traits, mpl::false_, mpl::false_> matcher(ch, tr);
67   Возвращает make_dynamic<BidiIter>(matcher)
```

<a id="sym-1769934"></a>

## boost::xpressive::detail::make_any_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 75 · function

```
sequence<BidiIter> boost::xpressive::detail::make_any_xpression(regex_constants::syntax_option_type flags,Traits const & tr)
```

AST · строки 75–106

```
81 Объявляет — using namespace regex_constants;
82 Операция — typedef typename iterator_value<BidiIter>::type char_type;
83 Операция — typedef detail::set_matcher<Traits, mpl::int_<2> > set_matcher;
84 Операция — typedef literal_matcher<Traits, mpl::false_, mpl::true_> literal_matcher;
86 Объявляет — char_type const newline = tr.widen('\n');
87 Объявляет — set_matcher s;
88 Записывает в s.set_[0] значение newline
89 Записывает в s.set_[1] значение 0
90 Вызывает s.inverse()
92 Выбор ветви — switch(((int)not_dot_newline | not_dot_null) & flags)
94   Ветка not_dot_null
95     Возвращает make_dynamic<BidiIter>(literal_matcher(char_type(0), tr))
97   Ветка not_dot_newline
98     Возвращает make_dynamic<BidiIter>(literal_matcher(newline, tr))
100   Ветка (int)not_dot_newline | not_dot_null
101     Возвращает make_dynamic<BidiIter>(s)
103   Ветка default
104     Возвращает make_dynamic<BidiIter>(any_matcher())
```

<a id="sym-1769935"></a>

## boost::xpressive::detail::make_literal_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 112 · function

```
sequence<BidiIter> boost::xpressive::detail::make_literal_xpression(typename Traits::string_type const & literal,regex_constants::syntax_option_type flags,Traits const & tr)
```

AST · строки 112–135

```
119 Вызывает BOOST_ASSERT(0 != literal.size())
120 Если (1 == literal.size())
122   Возвращает make_char_xpression<BidiIter>(literal[0], flags, tr)
125 Если (0 != (regex_constants::icase_ & flags))
127   Объявляет — string_matcher<Traits, mpl::true_> matcher(literal, tr);
128   Возвращает make_dynamic<BidiIter>(matcher)
130 Иначе
132   Объявляет — string_matcher<Traits, mpl::false_> matcher(literal, tr);
133   Возвращает make_dynamic<BidiIter>(matcher)
```

<a id="sym-1769936"></a>

## boost::xpressive::detail::make_backref_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 141 · function

```
sequence<BidiIter> boost::xpressive::detail::make_backref_xpression(int mark_nbr,regex_constants::syntax_option_type flags,Traits const & tr)
```

AST · строки 141–162

```
148 Если (0 != (regex_constants::icase_ & flags))
150   Возвращает make_dynamic<BidiIter> ( mark_matcher<Traits, mpl::true_>(mark_nbr, tr) )
155 Иначе
157   Возвращает make_dynamic<BidiIter> ( mark_matcher<Traits, mpl::false_>(mark_nbr, tr) )
```

<a id="sym-1769937"></a>

## boost::xpressive::detail::merge_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 168 · function

```
void boost::xpressive::detail::merge_charset(basic_chset<Char> & basic,compound_charset<Traits> const & compound,Traits const & tr)
```

AST · строки 168–207

```
175 Вызывает detail::ignore_unused(tr)
176 Если (0 != compound.posix_yes())
178   Объявляет — typename Traits::char_class_type mask = compound.posix_yes();
179   Цикл — for(int i = 0; i <= static_cast<int>(UCHAR_MAX); ++i)
181     Если (tr.isctype((Char)i, mask))
183       Вызывает basic.set((Char)i)
188 Если (!compound.posix_no().empty())
190   Цикл — for(std::size_t j = 0; j < compound.posix_no().size(); ++j)
192     Объявляет — typename Traits::char_class_type mask = compound.posix_no()[j];
193     Цикл — for(int i = 0; i <= static_cast<int>(UCHAR_MAX); ++i)
195       Если (!tr.isctype((Char)i, mask))
197         Вызывает basic.set((Char)i)
203 Если (compound.is_inverted())
205   Вызывает basic.inverse()
```

<a id="sym-1769938"></a>

## boost::xpressive::detail::make_charset_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 213 · function

```
sequence<BidiIter> boost::xpressive::detail::make_charset_xpression(compound_charset<Traits> & chset,Traits const & tr,regex_constants::syntax_option_type flags)
```

AST · строки 213–265

```
220 Операция — typedef typename Traits::char_type char_type;
221 Объявляет — bool const icase = (0 != (regex_constants::icase_ & flags));
222 Объявляет — bool const optimize = is_narrow_char<char_type>::value && 0 != (regex_constants::optimize & flags);
225 Если (optimize)
227   Операция — typedef basic_chset<char_type> charset_type;
228   Объявляет — charset_type charset(chset.base());
229   Если (icase)
231     Объявляет — charset_matcher<Traits, mpl::true_, charset_type> matcher(charset);
232     Вызывает merge_charset(matcher.charset_, chset, tr)
233     Возвращает make_dynamic<BidiIter>(matcher)
235   Иначе
237     Объявляет — charset_matcher<Traits, mpl::false_, charset_type> matcher(charset);
238     Вызывает merge_charset(matcher.charset_, chset, tr)
239     Возвращает make_dynamic<BidiIter>(matcher)
244 Иначе
244   Если (chset.base().empty() && chset.posix_no().empty())
246     Вызывает BOOST_ASSERT(0 != chset.posix_yes())
247     Объявляет — posix_charset_matcher<Traits> matcher(chset.posix_yes(), chset.is_inverted());
248     Возвращает make_dynamic<BidiIter>(matcher)
252   Иначе
254     Если (icase)
256       Объявляет — charset_matcher<Traits, mpl::true_> matcher(chset);
257       Возвращает make_dynamic<BidiIter>(matcher)
259     Иначе
261       Объявляет — charset_matcher<Traits, mpl::false_> matcher(chset);
262       Возвращает make_dynamic<BidiIter>(matcher)
```

<a id="sym-1769939"></a>

## boost::xpressive::detail::make_posix_charset_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 271 · function

```
sequence<BidiIter> boost::xpressive::detail::make_posix_charset_xpression(typename Traits::char_class_type m,bool no,regex_constants::syntax_option_type,Traits const &)
```

AST · строки 271–281

```
279 Объявляет — posix_charset_matcher<Traits> charset(m, no);
280 Возвращает make_dynamic<BidiIter>(charset)
```

<a id="sym-1769940"></a>

## boost::xpressive::detail::make_assert_begin_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 287 · function

```
sequence<BidiIter> boost::xpressive::detail::make_assert_begin_line(regex_constants::syntax_option_type flags,Traits const & tr)
```

AST · строки 287–302

```
293 Если (0 != (regex_constants::single_line & flags))
295   Возвращает detail::make_dynamic<BidiIter>(detail::assert_bos_matcher())
297 Иначе
299   Объявляет — detail::assert_bol_matcher<Traits> matcher(tr);
300   Возвращает detail::make_dynamic<BidiIter>(matcher)
```

<a id="sym-1769941"></a>

## boost::xpressive::detail::make_assert_end_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 308 · function

```
sequence<BidiIter> boost::xpressive::detail::make_assert_end_line(regex_constants::syntax_option_type flags,Traits const & tr)
```

AST · строки 308–323

```
314 Если (0 != (regex_constants::single_line & flags))
316   Возвращает detail::make_dynamic<BidiIter>(detail::assert_eos_matcher())
318 Иначе
320   Объявляет — detail::assert_eol_matcher<Traits> matcher(tr);
321   Возвращает detail::make_dynamic<BidiIter>(matcher)
```

<a id="sym-1769942"></a>

## boost::xpressive::detail::make_assert_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 329 · function

```
sequence<BidiIter> boost::xpressive::detail::make_assert_word(Cond,Traits const & tr)
```

AST · строки 329–335

```
331 Возвращает detail::make_dynamic<BidiIter> ( detail::assert_word_matcher<Cond, Traits>(tr) )
```

<a id="sym-1769943"></a>

## boost::xpressive::detail::make_independent_end_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser.hpp, строка 341 · function

```
sequence<BidiIter> boost::xpressive::detail::make_independent_end_xpression(bool pure)
```

AST · строки 341–351

```
343 Если (pure)
345   Возвращает detail::make_dynamic<BidiIter>(detail::true_matcher())
347 Иначе
349   Возвращает detail::make_dynamic<BidiIter>(detail::independent_end_matcher())
```

<a id="sym-1769944"></a>

## boost::xpressive::compiler_traits::compiler_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 46 · function

```
boost::xpressive::compiler_traits::compiler_traits(RegexTraits const & traits=RegexTraits ())
```

AST · строки 46–52

```
47 Инициализирует — : traits_(traits) , flags_(regex_constants::ECMAScript) , space_(lookup_classname(traits_, "space")) , alnum_(lookup_classname(traits_, "alnum"))
51 Пустое тело функции.
```

<a id="sym-1769945"></a>

## boost::xpressive::compiler_traits::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 56 · function

```
regex_constants::syntax_option_type boost::xpressive::compiler_traits::flags() const
```

AST · строки 56–59

```
58 Возвращает this->flags_
```

<a id="sym-1769946"></a>

## boost::xpressive::compiler_traits::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 63 · function

```
void boost::xpressive::compiler_traits::flags(regex_constants::syntax_option_type flags)
```

Выполняет присваивание this->flags_ из flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в this->flags_ значение flags
```

<a id="sym-1769947"></a>

## boost::xpressive::compiler_traits::traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 70 · function

```
regex_traits & boost::xpressive::compiler_traits::traits()
```

Границы Ctags · строки 70–73

```
72 Возвращает this->traits_
```

<a id="sym-1769948"></a>

## boost::xpressive::compiler_traits::traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 75 · function

```
regex_traits const & boost::xpressive::compiler_traits::traits() const
```

Границы Ctags · строки 75–78

```
77 Возвращает this->traits_
```

<a id="sym-1769949"></a>

## boost::xpressive::compiler_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 82 · function

```
locale_type boost::xpressive::compiler_traits::imbue(locale_type const & loc)
```

AST · строки 82–88

```
84 Объявляет — locale_type oldloc = this->traits().imbue(loc);
85 Записывает в this->space_ значение lookup_classname(this->traits(), "space")
86 Записывает в this->alnum_ значение lookup_classname(this->traits(), "alnum")
87 Возвращает oldloc
```

<a id="sym-1769950"></a>

## boost::xpressive::compiler_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 92 · function

```
locale_type boost::xpressive::compiler_traits::getloc() const
```

AST · строки 92–95

```
94 Возвращает this->traits().getloc()
```

<a id="sym-1769951"></a>

## boost::xpressive::compiler_traits::get_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 101 · function

```
regex_constants::compiler_token_type boost::xpressive::compiler_traits::get_token(FwdIter & begin,FwdIter end)
```

AST · строки 101–130

```
103 Объявляет — using namespace regex_constants;
104 Если (this->eat_ws_(begin, end) == end)
106   Возвращает regex_constants::token_end_of_pattern
109 Выбор ветви — switch(*begin)
111   Ветка BOOST_XPR_CHAR_(char_type, '\\')
111     Возвращает this->get_escape_token(++begin, end)
112   Ветка BOOST_XPR_CHAR_(char_type, '.')
112     Операция — ++begin
112     Возвращает token_any
113   Ветка BOOST_XPR_CHAR_(char_type, '^')
113     Операция — ++begin
113     Возвращает token_assert_begin_line
114   Ветка BOOST_XPR_CHAR_(char_type, '$')
114     Операция — ++begin
114     Возвращает token_assert_end_line
115   Ветка BOOST_XPR_CHAR_(char_type, '(')
115     Операция — ++begin
115     Возвращает token_group_begin
116   Ветка BOOST_XPR_CHAR_(char_type, ')')
116     Операция — ++begin
116     Возвращает token_group_end
117   Ветка BOOST_XPR_CHAR_(char_type, '|')
117     Операция — ++begin
117     Возвращает token_alternate
118   Ветка BOOST_XPR_CHAR_(char_type, '[')
118     Операция — ++begin
118     Возвращает token_charset_begin
120   Ветка BOOST_XPR_CHAR_(char_type, '*')
121   Ветка BOOST_XPR_CHAR_(char_type, '+')
122   Ветка BOOST_XPR_CHAR_(char_type, '?')
123     Возвращает token_invalid_quantifier
125   Ветка BOOST_XPR_CHAR_(char_type, ']')
126   Ветка BOOST_XPR_CHAR_(char_type, '{')
127   Ветка default
128     Возвращает token_literal
```

<a id="sym-1769952"></a>

## boost::xpressive::compiler_traits::get_quant_spec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 135 · function

```
bool boost::xpressive::compiler_traits::get_quant_spec(FwdIter & begin,FwdIter end,detail::quant_spec & spec)
```

AST · строки 135–213

```
137 Объявляет — using namespace regex_constants;
138 Объявляет — FwdIter old_begin;
140 Если (this->eat_ws_(begin, end) == end)
142   Возвращает false
145 Выбор ветви — switch(*begin)
147   Ветка BOOST_XPR_CHAR_(char_type, '*')
148     Записывает в spec.min_ значение 0
149     Записывает в spec.max_ значение (std::numeric_limits<unsigned int>::max)()
150     Выходит из ближайшего цикла или switch — break;
152   Ветка BOOST_XPR_CHAR_(char_type, '+')
153     Записывает в spec.min_ значение 1
154     Записывает в spec.max_ значение (std::numeric_limits<unsigned int>::max)()
155     Выходит из ближайшего цикла или switch — break;
157   Ветка BOOST_XPR_CHAR_(char_type, '?')
158     Записывает в spec.min_ значение 0
159     Записывает в spec.max_ значение 1
160     Выходит из ближайшего цикла или switch — break;
162   Ветка BOOST_XPR_CHAR_(char_type, '{')
163     Записывает в old_begin значение this->eat_ws_(++begin, end)
164     Записывает в spec.min_ значение spec.max_ = detail::toi(begin, end, this->traits())
165     Вызывает BOOST_XPR_ENSURE_ ( begin != old_begin && begin != end, error_brace, "invalid quantifier" )
170     Если (*begin == BOOST_XPR_CHAR_(char_type, ','))
172       Записывает в old_begin значение this->eat_ws_(++begin, end)
173       Записывает в spec.max_ значение detail::toi(begin, end, this->traits())
174       Вызывает BOOST_XPR_ENSURE_ ( begin != end && BOOST_XPR_CHAR_(char_type, '}') == *begin , error_brace, "invalid quantifier" )
180       Если (begin == old_begin)
182         Записывает в spec.max_ значение (std::numeric_limits<unsigned int>::max)()
184       Иначе
186         Вызывает BOOST_XPR_ENSURE_ ( spec.min_ <= spec.max_, error_badbrace, "invalid quantification range" )
192     Иначе
194       Вызывает BOOST_XPR_ENSURE_ ( BOOST_XPR_CHAR_(char_type, '}') == *begin, error_brace, "invalid quantifier" )
199     Выходит из ближайшего цикла или switch — break;
201   Ветка default
202     Возвращает false
205 Записывает в spec.greedy_ значение true
206 Если (this->eat_ws_(++begin, end) != end && BOOST_XPR_CHAR_(char_type, '?') == *begin)
208   Операция — ++begin
209   Записывает в spec.greedy_ значение false
212 Возвращает true
```

<a id="sym-1769953"></a>

## boost::xpressive::compiler_traits::get_group_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 218 · function

```
regex_constants::compiler_token_type boost::xpressive::compiler_traits::get_group_type(FwdIter & begin,FwdIter end,string_type & name)
```

AST · строки 218–285

```
220 Объявляет — using namespace regex_constants;
221 Если (this->eat_ws_(begin, end) != end && BOOST_XPR_CHAR_(char_type, '?') == *begin)
223   Вызывает this->eat_ws_(++begin, end)
224   Вызывает BOOST_XPR_ENSURE_(begin != end, error_paren, "incomplete extension")
226   Выбор ветви — switch(*begin)
228     Ветка BOOST_XPR_CHAR_(char_type, ':')
228       Операция — ++begin
228       Возвращает token_no_mark
229     Ветка BOOST_XPR_CHAR_(char_type, '>')
229       Операция — ++begin
229       Возвращает token_independent_sub_expression
230     Ветка BOOST_XPR_CHAR_(char_type, '#')
230       Операция — ++begin
230       Возвращает token_comment
231     Ветка BOOST_XPR_CHAR_(char_type, '=')
231       Операция — ++begin
231       Возвращает token_positive_lookahead
232     Ветка BOOST_XPR_CHAR_(char_type, '!')
232       Операция — ++begin
232       Возвращает token_negative_lookahead
233     Ветка BOOST_XPR_CHAR_(char_type, 'R')
233       Операция — ++begin
233       Возвращает token_recurse
234     Ветка BOOST_XPR_CHAR_(char_type, '$')
235       Вызывает this->get_name_(++begin, end, name)
236       Вызывает BOOST_XPR_ENSURE_(begin != end, error_paren, "incomplete extension")
237       Если (BOOST_XPR_CHAR_(char_type, '=') == *begin)
239         Операция — ++begin
240         Возвращает token_rule_assign
242       Возвращает token_rule_ref
244     Ветка BOOST_XPR_CHAR_(char_type, '<')
245       Вызывает this->eat_ws_(++begin, end)
246       Вызывает BOOST_XPR_ENSURE_(begin != end, error_paren, "incomplete extension")
247       Выбор ветви — switch(*begin)
249         Ветка BOOST_XPR_CHAR_(char_type, '=')
249           Операция — ++begin
249           Возвращает token_positive_lookbehind
250         Ветка BOOST_XPR_CHAR_(char_type, '!')
250           Операция — ++begin
250           Возвращает token_negative_lookbehind
251         Ветка default
252           Вызывает BOOST_THROW_EXCEPTION(regex_error(error_badbrace, "unrecognized extension"))
255     Ветка BOOST_XPR_CHAR_(char_type, 'P')
256       Вызывает this->eat_ws_(++begin, end)
257       Вызывает BOOST_XPR_ENSURE_(begin != end, error_paren, "incomplete extension")
258       Выбор ветви — switch(*begin)
260         Ветка BOOST_XPR_CHAR_(char_type, '<')
261           Вызывает this->get_name_(++begin, end, name)
262           Вызывает BOOST_XPR_ENSURE_(begin != end && BOOST_XPR_CHAR_(char_type, '>') == *begin++, error_paren, "incomplete extension")
263           Возвращает token_named_mark
264         Ветка BOOST_XPR_CHAR_(char_type, '=')
265           Вызывает this->get_name_(++begin, end, name)
266           Вызывает BOOST_XPR_ENSURE_(begin != end, error_paren, "incomplete extension")
267           Возвращает token_named_mark_ref
268         Ветка default
269           Вызывает BOOST_THROW_EXCEPTION(regex_error(error_badbrace, "unrecognized extension"))
272     Ветка BOOST_XPR_CHAR_(char_type, 'i')
273     Ветка BOOST_XPR_CHAR_(char_type, 'm')
274     Ветка BOOST_XPR_CHAR_(char_type, 's')
275     Ветка BOOST_XPR_CHAR_(char_type, 'x')
276     Ветка BOOST_XPR_CHAR_(char_type, '-')
277       Возвращает this->parse_mods_(begin, end)
279     Ветка default
280       Вызывает BOOST_THROW_EXCEPTION(regex_error(error_badbrace, "unrecognized extension"))
284 Возвращает token_literal
```

<a id="sym-1769954"></a>

## boost::xpressive::compiler_traits::get_charset_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 291 · function

```
regex_constants::compiler_token_type boost::xpressive::compiler_traits::get_charset_token(FwdIter & begin,FwdIter end)
```

AST · строки 291–348

```
293 Объявляет — using namespace regex_constants;
294 Вызывает BOOST_ASSERT(begin != end)
295 Выбор ветви — switch(*begin)
297   Ветка BOOST_XPR_CHAR_(char_type, '^')
297     Операция — ++begin
297     Возвращает token_charset_invert
298   Ветка BOOST_XPR_CHAR_(char_type, '-')
298     Операция — ++begin
298     Возвращает token_charset_hyphen
299   Ветка BOOST_XPR_CHAR_(char_type, ']')
299     Операция — ++begin
299     Возвращает token_charset_end
300   Ветка BOOST_XPR_CHAR_(char_type, '[')
302     Объявляет — FwdIter next = begin;
302     Операция — ++next
303     Если (next != end)
305       Вызывает BOOST_XPR_ENSURE_( *next != BOOST_XPR_CHAR_(char_type, '=') , error_collate , "equivalence classes are not yet supported" )
311       Вызывает BOOST_XPR_ENSURE_( *next != BOOST_XPR_CHAR_(char_type, '.') , error_collate , "collation sequences are not yet supported" )
317       Если (*next == BOOST_XPR_CHAR_(char_type, ':'))
319         Записывает в begin значение ++next
320         Возвращает token_posix_charset_begin
324     Выходит из ближайшего цикла или switch — break;
325   Ветка BOOST_XPR_CHAR_(char_type, ':')
327     Объявляет — FwdIter next = begin;
327     Операция — ++next
328     Если (next != end && *next == BOOST_XPR_CHAR_(char_type, ']'))
330       Записывает в begin значение ++next
331       Возвращает token_posix_charset_end
334     Выходит из ближайшего цикла или switch — break;
335   Ветка BOOST_XPR_CHAR_(char_type, '\\')
336     Если (++begin != end)
338       Выбор ветви — switch(*begin)
340         Ветка BOOST_XPR_CHAR_(char_type, 'b')
340           Операция — ++begin
340           Возвращает token_charset_backspace
341         Ветка default
341           Операция — ;
344     Возвращает token_escape
345   Ветка default
345     Операция — ;
347 Возвращает token_literal
```

<a id="sym-1769955"></a>

## boost::xpressive::compiler_traits::get_escape_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 353 · function

```
regex_constants::compiler_token_type boost::xpressive::compiler_traits::get_escape_token(FwdIter & begin,FwdIter end)
```

AST · строки 353–381

```
355 Объявляет — using namespace regex_constants;
356 Если (begin != end)
358   Выбор ветви — switch(*begin)
367     Ветка BOOST_XPR_CHAR_(char_type, 'A')
367       Операция — ++begin
367       Возвращает token_assert_begin_sequence
368     Ветка BOOST_XPR_CHAR_(char_type, 'b')
368       Операция — ++begin
368       Возвращает token_assert_word_boundary
369     Ветка BOOST_XPR_CHAR_(char_type, 'B')
369       Операция — ++begin
369       Возвращает token_assert_not_word_boundary
370     Ветка BOOST_XPR_CHAR_(char_type, 'E')
370       Операция — ++begin
370       Возвращает token_quote_meta_end
371     Ветка BOOST_XPR_CHAR_(char_type, 'Q')
371       Операция — ++begin
371       Возвращает token_quote_meta_begin
372     Ветка BOOST_XPR_CHAR_(char_type, 'Z')
372       Операция — ++begin
372       Возвращает token_assert_end_sequence
374     Ветка BOOST_XPR_CHAR_(char_type, '<')
374       Операция — ++begin
374       Возвращает token_assert_word_begin
375     Ветка BOOST_XPR_CHAR_(char_type, '>')
375       Операция — ++begin
375       Возвращает token_assert_word_end
376     Ветка default
376       Операция — ;
380 Возвращает token_escape
```

<a id="sym-1769956"></a>

## boost::xpressive::compiler_traits::parse_mods_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 388 · function

```
regex_constants::compiler_token_type boost::xpressive::compiler_traits::parse_mods_(FwdIter & begin,FwdIter end)
```

AST · строки 388–407

```
390 Объявляет — using namespace regex_constants;
391 Объявляет — bool set = true;
392 Тело цикла — do
392   Выбор ветви — switch(*begin)
394     Ветка BOOST_XPR_CHAR_(char_type, 'i')
394       Вызывает this->flag_(set, icase_)
394       Выходит из ближайшего цикла или switch — break;
395     Ветка BOOST_XPR_CHAR_(char_type, 'm')
395       Вызывает this->flag_(!set, single_line)
395       Выходит из ближайшего цикла или switch — break;
396     Ветка BOOST_XPR_CHAR_(char_type, 's')
396       Вызывает this->flag_(!set, not_dot_newline)
396       Выходит из ближайшего цикла или switch — break;
397     Ветка BOOST_XPR_CHAR_(char_type, 'x')
397       Вызывает this->flag_(set, ignore_white_space)
397       Выходит из ближайшего цикла или switch — break;
398     Ветка BOOST_XPR_CHAR_(char_type, ':')
398       Операция — ++begin
398       Операция — BOOST_FALLTHROUGH
399     Ветка BOOST_XPR_CHAR_(char_type, ')')
399       Возвращает token_no_mark
400     Ветка BOOST_XPR_CHAR_(char_type, '-')
400       Если (false == (set = !set))
400         Выходит из ближайшего цикла или switch — break;
400       Операция — BOOST_FALLTHROUGH
401     Ветка default
401       Вызывает BOOST_THROW_EXCEPTION(regex_error(error_paren, "unknown pattern modifier"))
392 Условие продолжения — (BOOST_XPR_ENSURE_(++begin != end, error_paren, "incomplete extension"))
406 Возвращает token_no_mark
```

<a id="sym-1769957"></a>

## boost::xpressive::compiler_traits::flag_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 411 · function

```
void boost::xpressive::compiler_traits::flag_(bool set,regex_constants::syntax_option_type flag)
```

AST · строки 411–414

```
413 Записывает в this->flags_ значение set ? (this->flags_ | flag) : (this->flags_ & ~flag)
```

<a id="sym-1769958"></a>

## boost::xpressive::compiler_traits::is_space_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 418 · function

```
bool boost::xpressive::compiler_traits::is_space_(char_type ch) const
```

AST · строки 418–421

```
420 Возвращает 0 != this->space_ && this->traits().isctype(ch, this->space_)
```

<a id="sym-1769959"></a>

## boost::xpressive::compiler_traits::is_alnum_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 425 · function

```
bool boost::xpressive::compiler_traits::is_alnum_(char_type ch) const
```

AST · строки 425–428

```
427 Возвращает 0 != this->alnum_ && this->traits().isctype(ch, this->alnum_)
```

<a id="sym-1769960"></a>

## boost::xpressive::compiler_traits::get_name_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 433 · function

```
void boost::xpressive::compiler_traits::get_name_(FwdIter & begin,FwdIter end,string_type & name)
```

AST · строки 433–442

```
435 Вызывает this->eat_ws_(begin, end)
436 Цикл — for(name.clear(); begin != end && this->is_alnum_(*begin); ++begin)
438   Вызывает name.push_back(*begin)
440 Вызывает this->eat_ws_(begin, end)
441 Вызывает BOOST_XPR_ENSURE_(!name.empty(), regex_constants::error_paren, "incomplete extension")
```

<a id="sym-1769961"></a>

## boost::xpressive::compiler_traits::eat_ws_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/parser_traits.hpp, строка 447 · function

```
FwdIter & boost::xpressive::compiler_traits::eat_ws_(FwdIter & begin,FwdIter end)
```

Границы Ctags · строки 447–465

```
449 Если (0 != (regex_constants::ignore_white_space & this->flags()))
451   Цикл с условием — while(end != begin && (BOOST_XPR_CHAR_(char_type, '#') == *begin || this->is_space_(*begin)))
453     Если (BOOST_XPR_CHAR_(char_type, '#') == *begin++)
455       Цикл с условием — while(end != begin && BOOST_XPR_CHAR_(char_type, '\n') != *begin++)
457     Иначе
459       Цикл — for(; end != begin && this->is_space_(*begin); ++begin)
464 Возвращает begin
```

<a id="sym-1769962"></a>

## boost::xpressive::detail::sequence::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 29 · function

```
boost::xpressive::detail::sequence::sequence()
```

AST · строки 29–38

```
30 Инициализирует — : pure_(true) , width_(0) , quant_(quant_none) , head_() , tail_(0) , alt_end_xpr_() , alternates_(0)
37 Пустое тело функции.
```

<a id="sym-1769963"></a>

## boost::xpressive::detail::sequence::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 41 · function

```
boost::xpressive::detail::sequence::sequence(intrusive_ptr<dynamic_xpression<Matcher,BidiIter>> const & xpr)
```

AST · строки 41–50

```
42 Инициализирует — : pure_(Matcher::pure) , width_(xpr->Matcher::get_width()) , quant_(static_cast<quant_enum>(Matcher::quant)) , head_(xpr) , tail_(&xpr->next_) , alt_end_xpr_() , alternates_(0)
49 Пустое тело функции.
```

<a id="sym-1769964"></a>

## boost::xpressive::detail::sequence::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 53 · function

```
boost::xpressive::detail::sequence::sequence(intrusive_ptr<dynamic_xpression<alternate_matcher<alternates_vector<BidiIter>,Traits>,BidiIter>> const & xpr)
```

AST · строки 53–62

```
54 Инициализирует — : pure_(true) , width_(0) , quant_(quant_none) , head_(xpr) , tail_(&xpr->next_) , alt_end_xpr_() , alternates_(&xpr->alternates_)
61 Пустое тело функции.
```

<a id="sym-1769965"></a>

## boost::xpressive::detail::sequence::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 64 · function

```
bool boost::xpressive::detail::sequence::empty() const
```

Возвращает результат применения оператора ! к this->head_.

AST · строки 64–67

```
66 Возвращает !this->head_
```

<a id="sym-1769966"></a>

## boost::xpressive::detail::sequence::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 69 · function

```
sequence<BidiIter> & boost::xpressive::detail::sequence::operator +=(sequence<BidiIter> const & that)
```

Границы Ctags · строки 69–85

```
71 Если (this->empty())
73   Записывает в *this значение that
75 Иначе
75   Если (!that.empty())
77     Записывает в *this->tail_ значение that.head_
78     Записывает в this->tail_ значение that.tail_
80     Обновляет this->width_ операцией += с that.width_
81     Записывает в this->pure_ значение this->pure_ && that.pure_
82     Вызывает this->set_quant_()
84 Возвращает *this
```

<a id="sym-1769967"></a>

## boost::xpressive::detail::sequence::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 87 · function

```
sequence<BidiIter> & boost::xpressive::detail::sequence::operator |=(sequence<BidiIter> that)
```

Границы Ctags · строки 87–115

```
89 Вызывает BOOST_ASSERT(!this->empty())
90 Вызывает BOOST_ASSERT(0 != this->alternates_)
93 Если (this->alternates_->empty())
95   Записывает в this->width_ значение that.width_
96   Записывает в this->pure_ значение that.pure_
98 Иначе
100   Обновляет this->width_ операцией |= с that.width_
101   Записывает в this->pure_ значение this->pure_ && that.pure_
105 Если (!this->alt_end_xpr_)
107   Записывает в this->alt_end_xpr_ значение new alt_end_xpr_type
111 Обновляет that операцией += с sequence(this->alt_end_xpr_)
112 Вызывает this->alternates_->push_back(that.head_)
113 Вызывает this->set_quant_()
114 Возвращает *this
```

<a id="sym-1769968"></a>

## boost::xpressive::detail::sequence::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 117 · function

```
void boost::xpressive::detail::sequence::repeat(quant_spec const & spec)
```

AST · строки 117–120

```
119 Вызывает this->xpr().matchable()->repeat(spec, *this)
```

<a id="sym-1769969"></a>

## boost::xpressive::detail::sequence::xpr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 122 · function

```
shared_matchable<BidiIter> const & boost::xpressive::detail::sequence::xpr() const
```

Границы Ctags · строки 122–125

```
124 Возвращает this->head_
```

<a id="sym-1769970"></a>

## boost::xpressive::detail::sequence::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 127 · function

```
detail::width boost::xpressive::detail::sequence::width() const
```

AST · строки 127–130

```
129 Возвращает this->width_
```

<a id="sym-1769971"></a>

## boost::xpressive::detail::sequence::pure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 132 · function

```
bool boost::xpressive::detail::sequence::pure() const
```

AST · строки 132–135

```
134 Возвращает this->pure_
```

<a id="sym-1769972"></a>

## boost::xpressive::detail::sequence::quant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 137 · function

```
quant_enum boost::xpressive::detail::sequence::quant() const
```

AST · строки 137–140

```
139 Возвращает this->quant_
```

<a id="sym-1769973"></a>

## boost::xpressive::detail::sequence::set_quant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 145 · function

```
void boost::xpressive::detail::sequence::set_quant_()
```

AST · строки 145–150

```
147 Записывает в this->quant_ значение (!is_unknown(this->width_) && this->pure_) ? (!this->width_ ? quant_none : quant_fixed_width) : quant_variable_width
```

<a id="sym-1769974"></a>

## boost::xpressive::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 162 · function

```
sequence<BidiIter> boost::xpressive::detail::operator +(sequence<BidiIter> left,sequence<BidiIter> const & right)
```

AST · строки 162–165

```
164 Возвращает left += right
```

<a id="sym-1769975"></a>

## boost::xpressive::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/dynamic/sequence.hpp, строка 168 · function

```
sequence<BidiIter> boost::xpressive::detail::operator |(sequence<BidiIter> left,sequence<BidiIter> const & right)
```

AST · строки 168–171

```
170 Возвращает left |= right
```

<a id="sym-1769976"></a>

## boost::xpressive::detail::static_compile_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/compile.hpp, строка 35 · function

```
void boost::xpressive::detail::static_compile_impl2(Xpr const & xpr,shared_ptr<regex_impl<BidiIter>> const & impl,Traits const & tr)
```

AST с фрагментами · строки 35–57

```
37 Операция — typedef typename iterator_value<BidiIter>::type char_type;
38 Вызывает impl->tracking_clear()
39 Записывает в impl->traits_ значение new traits_holder<Traits>(tr)
42 Операция — typedef xpression_visitor<BidiIter, mpl::false_, Traits> visitor_type;
43 Объявляет — visitor_type visitor(tr, impl);
44 Объявляет — intrusive_ptr<matchable_ex<BidiIter> const> adxpr = make_adaptor<matchable_ex<BidiIter> >( typename Grammar<char_type>::template impl<Xpr const &, end_xpression, visitor_type &>()( xpr , end_xpression() , visitor ) );
53 Вызывает common_compile(adxpr, *impl, visitor.traits())
56 Вызывает impl->tracking_update()
```

<a id="sym-1769977"></a>

## boost::xpressive::detail::static_compile_impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/compile.hpp, строка 73 · function

```
disable_if<proto::matches<Xpr,XpressiveLocaleModifier>>::type boost::xpressive::detail::static_compile_impl1(Xpr const & xpr,shared_ptr<regex_impl<BidiIter>> const & impl)
```

AST · строки 73–80

```
76 Операция — typedef typename iterator_value<BidiIter>::type char_type;
77 Операция — typedef typename default_regex_traits<char_type>::type traits_type;
78 Объявляет — traits_type tr;
79 Вызывает static_compile_impl2(xpr, impl, tr)
```

<a id="sym-1769978"></a>

## boost::xpressive::detail::static_compile_impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/compile.hpp, строка 86 · function

```
enable_if<proto::matches<Xpr,XpressiveLocaleModifier>>::type boost::xpressive::detail::static_compile_impl1(Xpr const & xpr,shared_ptr<regex_impl<BidiIter>> const & impl)
```

AST · строки 86–92

```
89 Операция — typedef typename proto::result_of::value<typename proto::result_of::left<Xpr>::type>::type::locale_type locale_type;
90 Операция — typedef typename regex_traits_type<locale_type, BidiIter>::type traits_type;
91 Вызывает static_compile_impl2(proto::right(xpr), impl, traits_type(proto::value(proto::left(xpr)).getloc()))
```

<a id="sym-1769979"></a>

## boost::xpressive::detail::static_compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/compile.hpp, строка 97 · function

```
void boost::xpressive::detail::static_compile(Xpr const & xpr,shared_ptr<regex_impl<BidiIter>> const & impl)
```

Передаёт управление static_compile_impl1 с аргументами xpr, impl. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает static_compile_impl1(xpr, impl)
```

<a id="sym-1769980"></a>

## boost::xpressive::detail::modifier_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/modifier.hpp, строка 45 · function

```
apply<Expr>::type const boost::xpressive::detail::modifier_op::operator ()(Expr const & expr) const
```

AST · строки 45–49

```
47 Объявляет — typename apply<Expr>::type that = {{this->mod_}, proto::as_child(expr)};
48 Возвращает that
```

<a id="sym-1769981"></a>

## boost::xpressive::detail::modifier_op::operator opt_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/modifier.hpp, строка 51 · function

```
boost::xpressive::detail::modifier_op::operator opt_type() const
```

Границы Ctags · строки 51–54

```
53 Возвращает this->opt_
```

<a id="sym-1769982"></a>

## boost::xpressive::detail::mark_placeholder::BOOST_XPR_QUANT_STYLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/placeholders.hpp, строка 32 · prototype

```
boost::xpressive::detail::mark_placeholder::BOOST_XPR_QUANT_STYLE(quant_variable_width,unknown_width::value,true)
```

[Одноимённые определения макроса](macros.md#macro-155)

<a id="sym-1769983"></a>

## boost::xpressive::detail::attribute_placeholder::nbr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/placeholders.hpp, строка 111 · function

```
Nbr boost::xpressive::detail::attribute_placeholder::nbr()
```

Возвращает результат Nbr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает Nbr()
```

<a id="sym-1769984"></a>

## boost::xpressive::detail::stacked_xpression::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 45 · function

```
bool boost::xpressive::detail::stacked_xpression::match(match_state<BidiIter> & state) const
```

AST с фрагментами · строки 45–49

```
47 Возвращает static_cast<Next const *>(this)-> BOOST_NESTED_TEMPLATE
48 Вызывает push_match<Top>(state)
```

<a id="sym-1769985"></a>

## boost::xpressive::detail::stacked_xpression::top_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 55 · function

```
bool boost::xpressive::detail::stacked_xpression::top_match(match_state<BidiIter> & state,void const * top)
```

AST с фрагментами · строки 55–59

```
57 Возвращает static_cast<Top const *>(top)-> BOOST_NESTED_TEMPLATE
58 Вызывает push_match<Top>(state)
```

<a id="sym-1769986"></a>

## boost::xpressive::detail::stacked_xpression::pop_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 65 · function

```
bool boost::xpressive::detail::stacked_xpression::pop_match(match_state<BidiIter> & state,void const * top)
```

AST · строки 65–68

```
67 Возвращает static_cast<Top const *>(top)->match(state)
```

<a id="sym-1769987"></a>

## boost::xpressive::detail::stacked_xpression::skip_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 74 · function

```
bool boost::xpressive::detail::stacked_xpression::skip_match(match_state<BidiIter> & state) const
```

AST · строки 74–80

```
79 Возвращает Top::skip_impl(*static_cast<Next const *>(this), state)
```

<a id="sym-1769988"></a>

## boost::xpressive::detail::stacked_xpression::skip_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 87 · function

```
bool boost::xpressive::detail::stacked_xpression::skip_impl(That const & that,match_state<BidiIter> & state)
```

AST с фрагментами · строки 87–90

```
89 Возвращает that.BOOST_NESTED_TEMPLATE
89 Вызывает push_match<Top>(state)
```

<a id="sym-1769989"></a>

## boost::xpressive::detail::stacked_xpression_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 97 · function

```
stacked_xpression<Top,Next> const & boost::xpressive::detail::stacked_xpression_cast(Next const & next)
```

Границы Ctags с фрагментами · строки 97–105

```
103 Вызывает BOOST_MPL_ASSERT_RELATION(sizeof(stacked_xpression<Top, Next>), ==, sizeof(Next))
104 Возвращает *static_cast<stacked_xpression<Top, Next> const *>(&next)
```

<a id="sym-1769990"></a>

## boost::xpressive::detail::static_xpression::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 116 · prototype

```
boost::xpressive::detail::static_xpression::BOOST_STATIC_CONSTANT(bool,pure=Matcher::pure && Next::pure)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769991"></a>

## boost::xpressive::detail::static_xpression::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 117 · prototype

```
boost::xpressive::detail::static_xpression::BOOST_STATIC_CONSTANT(std::size_t,width=Matcher::width!=unknown_width::value && Next::width!=unknown_width::value?Matcher::width+Next::width:unknown_width::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1769992"></a>

## boost::xpressive::detail::static_xpression::static_xpression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 125 · function

```
boost::xpressive::detail::static_xpression::static_xpression(Matcher const & matcher=Matcher (),Next const & next=Next ())
```

AST · строки 125–129

```
126 Инициализирует — : Matcher(matcher) , next_(next)
128 Пустое тело функции.
```

<a id="sym-1769993"></a>

## boost::xpressive::detail::static_xpression::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 134 · function

```
bool boost::xpressive::detail::static_xpression::match(match_state<BidiIter> & state) const
```

Возвращает результат this->Matcher::match с аргументами state, this->next_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает this->Matcher::match(state, this->next_)
```

<a id="sym-1769994"></a>

## boost::xpressive::detail::static_xpression::push_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 143 · function

```
bool boost::xpressive::detail::static_xpression::push_match(match_state<BidiIter> & state) const
```

AST · строки 143–146

```
145 Возвращает this->Matcher::match(state, stacked_xpression_cast<Top>(this->next_))
```

<a id="sym-1769995"></a>

## boost::xpressive::detail::static_xpression::skip_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 151 · function

```
bool boost::xpressive::detail::static_xpression::skip_impl(That const & that,match_state<BidiIter> & state)
```

Возвращает результат that.match с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает that.match(state)
```

<a id="sym-1769996"></a>

## boost::xpressive::detail::static_xpression::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 158 · function

```
void boost::xpressive::detail::static_xpression::link(xpression_linker<Char> & linker) const
```

AST · строки 158–162

```
160 Вызывает linker.accept(*static_cast<Matcher const *>(this), &this->next_)
161 Вызывает this->next_.link(linker)
```

<a id="sym-1769997"></a>

## boost::xpressive::detail::static_xpression::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 166 · function

```
void boost::xpressive::detail::static_xpression::peek(xpression_peeker<Char> & peeker) const
```

AST · строки 166–169

```
168 Вызывает this->peek_next_(peeker.accept(*static_cast<Matcher const *>(this)), peeker)
```

<a id="sym-1769998"></a>

## boost::xpressive::detail::static_xpression::get_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 172 · function

```
detail::width boost::xpressive::detail::static_xpression::get_width() const
```

AST · строки 172–175

```
174 Возвращает this->get_width_(mpl::size_t<width>())
```

<a id="sym-1769999"></a>

## boost::xpressive::detail::static_xpression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 179 · prototype

```
static_xpression & boost::xpressive::detail::static_xpression::operator =(static_xpression const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770000"></a>

## boost::xpressive::detail::static_xpression::peek_next_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 182 · function

```
void boost::xpressive::detail::static_xpression::peek_next_(mpl::true_,xpression_peeker<Char> & peeker) const
```

Передаёт управление this->next_.peek с аргументами peeker. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает this->next_.peek(peeker)
```

