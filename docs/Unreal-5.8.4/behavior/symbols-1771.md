# Записи 1770001–1771000

[По модулям](README.md) · [Предыдущий том](symbols-1770.md) · [Следующий том](symbols-1772.md)

<a id="sym-1770001"></a>

## boost::xpressive::detail::static_xpression::peek_next_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 188 · function

```
void boost::xpressive::detail::static_xpression::peek_next_(mpl::false_,xpression_peeker<Char> &) const
```

AST · строки 188–191

```
189 Пустое тело функции.
```

<a id="sym-1770002"></a>

## boost::xpressive::detail::static_xpression::get_width_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 194 · function

```
detail::width boost::xpressive::detail::static_xpression::get_width_(mpl::size_t<Width>) const
```

AST · строки 194–197

```
196 Возвращает Width
```

<a id="sym-1770003"></a>

## boost::xpressive::detail::static_xpression::get_width_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 199 · function

```
detail::width boost::xpressive::detail::static_xpression::get_width_(unknown_width) const
```

AST · строки 199–204

```
203 Возвращает this->Matcher::get_width() + this->next_.get_width()
```

<a id="sym-1770004"></a>

## boost::xpressive::detail::make_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 212 · function

```
static_xpression<Matcher> const boost::xpressive::detail::make_static(Matcher const & matcher)
```

AST · строки 212–215

```
214 Возвращает static_xpression<Matcher>(matcher)
```

<a id="sym-1770005"></a>

## boost::xpressive::detail::make_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 219 · function

```
static_xpression<Matcher,Next> const boost::xpressive::detail::make_static(Matcher const & matcher,Next const & next)
```

AST · строки 219–222

```
221 Возвращает static_xpression<Matcher, Next>(matcher, next)
```

<a id="sym-1770006"></a>

## boost::xpressive::detail::no_next::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 229 · prototype

```
boost::xpressive::detail::no_next::BOOST_STATIC_CONSTANT(std::size_t,width=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770007"></a>

## boost::xpressive::detail::no_next::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 230 · prototype

```
boost::xpressive::detail::no_next::BOOST_STATIC_CONSTANT(bool,pure=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770008"></a>

## boost::xpressive::detail::no_next::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 233 · function

```
void boost::xpressive::detail::no_next::link(xpression_linker<Char> &) const
```

AST · строки 233–235

```
234 Пустое тело функции.
```

<a id="sym-1770009"></a>

## boost::xpressive::detail::no_next::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 238 · function

```
void boost::xpressive::detail::no_next::peek(xpression_peeker<Char> & peeker) const
```

Передаёт управление peeker.fail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает peeker.fail()
```

<a id="sym-1770010"></a>

## boost::xpressive::detail::no_next::get_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 243 · function

```
detail::width boost::xpressive::detail::no_next::get_width() const
```

AST · строки 243–246

```
245 Возвращает 0
```

<a id="sym-1770011"></a>

## boost::xpressive::detail::get_mark_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/static.hpp, строка 252 · function

```
int boost::xpressive::detail::get_mark_number(basic_mark_tag const & mark)
```

AST · строки 252–255

```
254 Возвращает proto::value(mark).mark_number_
```

<a id="sym-1770012"></a>

## boost::xpressive::detail::read_attr::nbr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_action.hpp, строка 45 · function

```
Nbr boost::xpressive::detail::read_attr::nbr()
```

Возвращает результат Nbr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Nbr()
```

<a id="sym-1770013"></a>

## boost::xpressive::grammar_detail::as_read_attr::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_action.hpp, строка 101 · function

```
result_type boost::xpressive::grammar_detail::as_read_attr::impl::operator ()(proto::ignore,proto::ignore,proto::ignore) const
```

AST · строки 101–105

```
103 Объявляет — result_type that = {{}};
104 Возвращает that
```

<a id="sym-1770014"></a>

## boost::xpressive::grammar_detail::as_attr_matcher::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_action.hpp, строка 184 · function

```
result_type boost::xpressive::grammar_detail::as_attr_matcher::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST · строки 184–195

```
190 Возвращает result_type( proto::value(proto::left(expr)).nbr() , proto::value(proto::right(expr)) , data.traits() )
```

<a id="sym-1770015"></a>

## boost::xpressive::grammar_detail::add_attrs::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_action.hpp, строка 225 · function

```
result_type boost::xpressive::grammar_detail::add_attrs::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param) const
```

AST · строки 225–235

```
231 Объявляет — begin_type begin;
232 Объявляет — detail::attr_end_matcher end;
233 Объявляет — result_type that = {{begin}, {expr, {end}}};
234 Возвращает that
```

<a id="sym-1770016"></a>

## boost::xpressive::grammar_detail::as_action::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_action.hpp, строка 292 · function

```
result_type boost::xpressive::grammar_detail::as_action::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST · строки 292–316

```
298 Объявляет — int dummy = 0;
299 Объявляет — marked_expr_type marked_expr = InsertMark::impl<expr_type, State, Data>()(proto::left(expr), state, data);
302 Объявляет — no_attr_type that = { marked_expr , { matcher_type( DeepCopy::impl<action_type, expr_type, int>()( proto::right(expr) , proto::left(expr) , dummy ) , proto::value(proto::left(marked_expr)).mark_number_ ) } };
315 Возвращает InsertAttrs::impl<no_attr_type, State, Data>()(that, state, data)
```

<a id="sym-1770017"></a>

## boost::xpressive::detail::alternates_list::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_alternate.hpp, строка 37 · prototype

```
boost::xpressive::detail::alternates_list::BOOST_STATIC_CONSTANT(std::size_t,width=Head::width==Tail::width?Head::width:detail::unknown_width::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770018"></a>

## boost::xpressive::detail::alternates_list::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_alternate.hpp, строка 38 · prototype

```
boost::xpressive::detail::alternates_list::BOOST_STATIC_CONSTANT(bool,pure=Head::pure && Tail::pure)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770019"></a>

## boost::xpressive::detail::alternates_list::alternates_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_alternate.hpp, строка 40 · function

```
boost::xpressive::detail::alternates_list::alternates_list(Head const & head,Tail const & tail)
```

AST · строки 40–43

```
41 Инициализирует — : fusion::cons<Head, Tail>(head, tail)
42 Пустое тело функции.
```

<a id="sym-1770020"></a>

## boost::xpressive::detail::alternates_list::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_alternate.hpp, строка 50 · prototype

```
boost::xpressive::detail::alternates_list::BOOST_STATIC_CONSTANT(std::size_t,width=Head::width)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770021"></a>

## boost::xpressive::detail::alternates_list::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_alternate.hpp, строка 51 · prototype

```
boost::xpressive::detail::alternates_list::BOOST_STATIC_CONSTANT(bool,pure=Head::pure)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770022"></a>

## boost::xpressive::detail::alternates_list::alternates_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_alternate.hpp, строка 53 · function

```
boost::xpressive::detail::alternates_list::alternates_list(Head const & head,fusion::nil const & tail)
```

AST · строки 53–56

```
54 Инициализирует — : fusion::cons<Head, fusion::nil>(head, tail)
55 Пустое тело функции.
```

<a id="sym-1770023"></a>

## boost::xpressive::grammar_detail::in_alternate_list::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_alternate.hpp, строка 81 · function

```
result_type boost::xpressive::grammar_detail::in_alternate_list::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST с фрагментами · строки 81–95

```
87 Возвращает result_type( typename Grammar::template impl<Expr, detail::alternate_end_xpression, Data>()( expr , detail::alternate_end_xpression() , data ) , state )
```

<a id="sym-1770024"></a>

## boost::xpressive::grammar_detail::as_alternate_matcher::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_alternate.hpp, строка 115 · function

```
result_type boost::xpressive::grammar_detail::as_alternate_matcher::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST с фрагментами · строки 115–124

```
121 Возвращает result_type( typename Grammar::template impl<Expr, State, Data>()(expr, state, data) )
```

<a id="sym-1770025"></a>

## boost::xpressive::grammar_detail::as_lookahead::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_independent.hpp, строка 118 · function

```
result_type boost::xpressive::grammar_detail::as_lookahead::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST с фрагментами · строки 118–133

```
124 Объявляет — int i = 0;
125 Возвращает result_type( typename Grammar::template impl<arg_type, end_xpr_type, Data>()( proto::child(expr) , IndependentEndXpression::impl<arg_type, int, int>()(proto::child(expr), i, i) , data ) , false )
```

<a id="sym-1770026"></a>

## boost::xpressive::grammar_detail::as_lookbehind::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_independent.hpp, строка 157 · function

```
result_type boost::xpressive::grammar_detail::as_lookbehind::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST с фрагментами · строки 157–171

```
163 Объявляет — int i = 0;
164 Объявляет — xpr_type expr2 = typename Grammar::template impl<arg_type, end_xpr_type, Data>()( proto::child(expr) , IndependentEndXpression::impl<arg_type, int, int>()(proto::child(expr), i, i) , data );
169 Объявляет — std::size_t width = expr2.get_width().value();
170 Возвращает result_type(expr2, width, false)
```

<a id="sym-1770027"></a>

## boost::xpressive::grammar_detail::as_keeper::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_independent.hpp, строка 195 · function

```
result_type boost::xpressive::grammar_detail::as_keeper::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST с фрагментами · строки 195–209

```
201 Объявляет — int i = 0;
202 Возвращает result_type( typename Grammar::template impl<arg_type, end_xpr_type, Data>()( proto::child(expr) , IndependentEndXpression::impl<arg_type, int, int>()(proto::child(expr), i, i) , data ) )
```

<a id="sym-1770028"></a>

## boost::xpressive::grammar_detail::inverter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_inverse.hpp, строка 33 · function

```
T boost::xpressive::grammar_detail::inverter::call(T t)
```

AST · строки 33–37

```
35 Вызывает t.inverse()
36 Возвращает t
```

<a id="sym-1770029"></a>

## boost::xpressive::grammar_detail::inverter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_inverse.hpp, строка 44 · function

```
type boost::xpressive::grammar_detail::inverter::call(detail::literal_matcher<Traits,ICase,Not> t)
```

Возвращает результат type с аргументами t.ch_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает type(t.ch_)
```

<a id="sym-1770030"></a>

## boost::xpressive::grammar_detail::inverter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_inverse.hpp, строка 55 · function

```
type boost::xpressive::grammar_detail::inverter::call(detail::logical_newline_matcher<Traits> t)
```

AST · строки 55–58

```
57 Возвращает type(t.newline(), true)
```

<a id="sym-1770031"></a>

## boost::xpressive::grammar_detail::inverter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_inverse.hpp, строка 65 · function

```
type boost::xpressive::grammar_detail::inverter::call(detail::assert_word_matcher<detail::word_boundary<mpl::true_>,Traits> t)
```

AST · строки 65–68

```
67 Возвращает type(t.word())
```

<a id="sym-1770032"></a>

## boost::xpressive::grammar_detail::as_inverse::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_inverse.hpp, строка 82 · function

```
inverter<Matcher>::type boost::xpressive::grammar_detail::as_inverse::operator ()(Matcher const & matcher) const
```

AST · строки 82–85

```
84 Возвращает inverter<Matcher>::call(matcher)
```

<a id="sym-1770033"></a>

## boost::xpressive::grammar_detail::as_marker::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_marker.hpp, строка 41 · function

```
result_type boost::xpressive::grammar_detail::as_marker::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param) const
```

AST · строки 41–53

```
47 Объявляет — int mark_nbr = detail::get_mark_number(proto::left(expr));
48 Объявляет — detail::mark_begin_matcher begin(mark_nbr);
49 Объявляет — detail::mark_end_matcher end(mark_nbr);
51 Объявляет — result_type that = {{begin}, {proto::right(expr), {end}}};
52 Возвращает that
```

<a id="sym-1770034"></a>

## boost::xpressive::grammar_detail::as_matcher::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_matcher.hpp, строка 35 · function

```
result_type boost::xpressive::grammar_detail::as_matcher::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST · строки 35–42

```
41 Возвращает data.call(proto::value(expr))
```

<a id="sym-1770035"></a>

## boost::xpressive::grammar_detail::as_modifier::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_modifier.hpp, строка 63 · function

```
result_type boost::xpressive::grammar_detail::as_modifier::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST с фрагментами · строки 63–75

```
69 Объявляет — visitor_type new_visitor(proto::value(proto::left(expr)).call(data));
70 Возвращает typename Grammar::template impl<expr_type, State, visitor_type &>()( proto::right(expr) , state , new_visitor )
```

<a id="sym-1770036"></a>

## boost::xpressive::grammar_detail::as_simple_quantifier::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_quantifier.hpp, строка 88 · function

```
result_type boost::xpressive::grammar_detail::as_simple_quantifier::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST с фрагментами · строки 88–109

```
94 Объявляет — xpr_type xpr = typename Grammar::template impl<arg_type, detail::true_xpression, Data>()( proto::child(expr) , detail::true_xpression() , data );
100 Операция — typedef typename impl::expr expr_type;
101 Объявляет — matcher_type matcher( xpr , (uint_t)min_type<typename expr_type::proto_tag>::value , (uint_t)max_type<typename expr_type::proto_tag>::value , xpr.get_width().value() );
108 Возвращает result_type::make(matcher)
```

<a id="sym-1770037"></a>

## boost::xpressive::grammar_detail::add_hidden_mark::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_quantifier.hpp, строка 131 · function

```
result_type boost::xpressive::grammar_detail::add_hidden_mark::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST · строки 131–144

```
138 Объявляет — int mark_nbr = data.get_hidden_mark();
139 Объявляет — detail::mark_begin_matcher begin(mark_nbr);
140 Объявляет — detail::mark_end_matcher end(mark_nbr);
142 Объявляет — result_type that = {{begin}, {expr, {end}}};
143 Возвращает that
```

<a id="sym-1770038"></a>

## boost::xpressive::grammar_detail::as_default_quantifier_impl::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_quantifier.hpp, строка 183 · function

```
result_type boost::xpressive::grammar_detail::as_default_quantifier_impl::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST · строки 183–206

```
190 Объявляет — marked_sub_type marked_sub = InsertMark::impl<xpr_type, State, Data>()(proto::child(expr), state, data);
194 Объявляет — int mark_number = proto::value(proto::left(marked_sub)).mark_number_;
195 Вызывает BOOST_ASSERT(0 != mark_number)
197 Операция — typedef typename impl::expr expr_type;
198 Объявляет — uint_t min_ = (uint_t)min_type<typename expr_type::proto_tag>();
199 Объявляет — uint_t max_ = (uint_t)max_type<typename expr_type::proto_tag>();
201 Объявляет — detail::repeat_begin_matcher begin(mark_number);
202 Объявляет — detail::repeat_end_matcher<Greedy> end(mark_number, min_, max_);
204 Объявляет — result_type that = {{begin}, {marked_sub, {end}}};
205 Возвращает that
```

<a id="sym-1770039"></a>

## boost::xpressive::grammar_detail::as_default_optional::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_quantifier.hpp, строка 235 · function

```
result_type boost::xpressive::grammar_detail::as_default_optional::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST с фрагментами · строки 235–244

```
241 Возвращает result_type( typename Grammar::template impl<Expr, end_xpr, Data>()(expr, end_xpr(), data) )
```

<a id="sym-1770040"></a>

## boost::xpressive::grammar_detail::as_mark_optional::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_quantifier.hpp, строка 267 · function

```
result_type boost::xpressive::grammar_detail::as_mark_optional::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST с фрагментами · строки 267–279

```
273 Объявляет — int mark_number = proto::value(proto::left(expr)).mark_number_;
275 Возвращает result_type( typename Grammar::template impl<Expr, end_xpr, Data>()(expr, end_xpr(), data) , mark_number )
```

<a id="sym-1770041"></a>

## boost::xpressive::grammar_detail::make_optional_::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_quantifier.hpp, строка 318 · function

```
result_type boost::xpressive::grammar_detail::make_optional_::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param) const
```

AST · строки 318–326

```
324 Объявляет — result_type that = {expr};
325 Возвращает that
```

<a id="sym-1770042"></a>

## boost::xpressive::grammar_detail::as_default_quantifier::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_quantifier.hpp, строка 365 · function

```
result_type boost::xpressive::grammar_detail::as_default_quantifier::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST с фрагментами · строки 365–372

```
371 Возвращает typename other::template impl<Expr, State, Data>()(expr, state, data)
```

<a id="sym-1770043"></a>

## boost::xpressive::grammar_detail::in_sequence::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_sequence.hpp, строка 36 · function

```
result_type boost::xpressive::grammar_detail::in_sequence::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST с фрагментами · строки 36–46

```
42 Возвращает result_type( typename Grammar::template impl<Expr, State, Data>()(expr, state, data) , state )
```

<a id="sym-1770044"></a>

## boost::xpressive::grammar_detail::fill_list_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 60 · function

```
void boost::xpressive::grammar_detail::fill_list_set(Char * &,detail::set_initializer_type,Traits const &)
```

AST · строки 60–61

```
61 Пустое тело функции.
```

<a id="sym-1770045"></a>

## boost::xpressive::grammar_detail::fill_list_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 64 · function

```
void boost::xpressive::grammar_detail::fill_list_set(Char * & buffer,Expr const & expr,Traits const & traits)
```

AST · строки 64–68

```
66 Вызывает fill_list_set(buffer, proto::left(expr), traits)
67 Записывает в *buffer++ значение traits.translate(detail::char_cast<Char>(proto::value(proto::right(expr)), traits))
```

<a id="sym-1770046"></a>

## boost::xpressive::grammar_detail::as_list_set_matcher::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 86 · function

```
result_type boost::xpressive::grammar_detail::as_list_set_matcher::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST · строки 86–97

```
92 Объявляет — result_type set;
93 Операция — typedef typename impl::data data_type;
94 Объявляет — typename data_type::char_type *buffer = set.set_;
95 Вызывает fill_list_set(buffer, expr, data.traits())
96 Возвращает set
```

<a id="sym-1770047"></a>

## boost::xpressive::grammar_detail::merge_charset::merge_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 111 · function

```
boost::xpressive::grammar_detail::merge_charset::merge_charset(CharSet & charset,Data & data)
```

AST · строки 111–114

```
112 Инициализирует — : charset_(charset) , visitor_(data)
114 Пустое тело функции.
```

<a id="sym-1770048"></a>

## boost::xpressive::grammar_detail::merge_charset::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 117 · function

```
void boost::xpressive::grammar_detail::merge_charset::operator ()(Expr const & expr) const
```

AST с фрагментами · строки 117–120

```
119 Вызывает this->call_(expr, typename Expr::proto_tag())
```

<a id="sym-1770049"></a>

## boost::xpressive::grammar_detail::merge_charset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 123 · prototype

```
merge_charset & boost::xpressive::grammar_detail::merge_charset::operator =(merge_charset const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770050"></a>

## boost::xpressive::grammar_detail::merge_charset::call_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 126 · function

```
void boost::xpressive::grammar_detail::merge_charset::call_(Expr const & expr,Tag) const
```

AST с фрагментами · строки 126–135

```
128 Вызывает this->set_( typename Grammar::template impl<Expr const &, detail::end_xpression, Data &>()( expr , detail::end_xpression() , this->visitor_ ) )
```

<a id="sym-1770051"></a>

## boost::xpressive::grammar_detail::merge_charset::call_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 138 · function

```
void boost::xpressive::grammar_detail::merge_charset::call_(Expr const & expr,tag::bitwise_or) const
```

AST · строки 138–142

```
140 Вызывает (*this)(proto::left(expr))
141 Вызывает (*this)(proto::right(expr))
```

<a id="sym-1770052"></a>

## boost::xpressive::grammar_detail::merge_charset::set_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 145 · function

```
void boost::xpressive::grammar_detail::merge_charset::set_(detail::literal_matcher<traits_type,icase_type,Not> const & ch) const
```

AST · строки 145–150

```
148 Вызывает BOOST_MPL_ASSERT_NOT((Not))
149 Вызывает set_char(this->charset_.charset_, ch.ch_, this->visitor_.traits(), icase_type())
```

<a id="sym-1770053"></a>

## boost::xpressive::grammar_detail::merge_charset::set_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 152 · function

```
void boost::xpressive::grammar_detail::merge_charset::set_(detail::range_matcher<traits_type,icase_type> const & rg) const
```

AST · строки 152–157

```
155 Вызывает BOOST_ASSERT(!rg.not_)
156 Вызывает set_range(this->charset_.charset_, rg.ch_min_, rg.ch_max_, this->visitor_.traits(), icase_type())
```

<a id="sym-1770054"></a>

## boost::xpressive::grammar_detail::merge_charset::set_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 160 · function

```
void boost::xpressive::grammar_detail::merge_charset::set_(detail::set_matcher<traits_type,Size> const & set_) const
```

AST · строки 160–168

```
163 Вызывает BOOST_ASSERT(!set_.not_)
164 Цикл — for(int i = 0; i < Size::value; ++i)
166   Вызывает set_char(this->charset_.charset_, set_.set_[i], this->visitor_.traits(), icase_type())
```

<a id="sym-1770055"></a>

## boost::xpressive::grammar_detail::merge_charset::set_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 170 · function

```
void boost::xpressive::grammar_detail::merge_charset::set_(detail::posix_charset_matcher<traits_type> const & posix) const
```

AST · строки 170–173

```
172 Вызывает set_class(this->charset_.charset_, posix.mask_, posix.not_, this->visitor_.traits())
```

<a id="sym-1770056"></a>

## boost::xpressive::grammar_detail::as_set_matcher::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transforms/as_set.hpp, строка 208 · function

```
result_type boost::xpressive::grammar_detail::as_set_matcher::impl::operator ()(typename impl::expr_param expr,typename impl::state_param,typename impl::data_param data) const
```

AST · строки 208–218

```
214 Объявляет — result_type matcher;
215 Объявляет — merge_charset<Grammar, result_type, typename impl::data> merge(matcher, data);
216 Вызывает merge(expr)
217 Возвращает matcher
```

<a id="sym-1770057"></a>

## boost::xpressive::detail::default_transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 52 · function

```
type boost::xpressive::detail::default_transmogrify::call(Matcher2 const & m,Visitor & visitor)
```

AST · строки 52–55

```
54 Возвращает default_transmogrify::call_(m, visitor, is_char_literal<Matcher2, char_type>())
```

<a id="sym-1770058"></a>

## boost::xpressive::detail::default_transmogrify::call_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 58 · function

```
type boost::xpressive::detail::default_transmogrify::call_(Matcher2 const & m,Visitor & visitor,mpl::true_)
```

AST · строки 58–62

```
60 Объявляет — char_type ch = char_cast<char_type>(m, visitor.traits());
61 Возвращает type(ch, visitor.traits())
```

<a id="sym-1770059"></a>

## boost::xpressive::detail::default_transmogrify::call_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 65 · function

```
type boost::xpressive::detail::default_transmogrify::call_(Matcher2 const & m,Visitor & visitor,mpl::false_)
```

AST · строки 65–69

```
67 Объявляет — string_type str = string_cast<string_type>(m, visitor.traits());
68 Возвращает type(str, visitor.traits())
```

<a id="sym-1770060"></a>

## boost::xpressive::detail::default_transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 78 · function

```
Matcher2 const & boost::xpressive::detail::default_transmogrify::call(Matcher2 const & m,dont_care)
```

Границы Ctags · строки 78–81

```
80 Возвращает m
```

<a id="sym-1770061"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 95 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2,Visitor & visitor)
```

AST · строки 95–98

```
97 Возвращает type(visitor.traits())
```

<a id="sym-1770062"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 107 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2,Visitor & visitor)
```

AST · строки 107–110

```
109 Возвращает type(visitor.traits())
```

<a id="sym-1770063"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 119 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2,Visitor & visitor)
```

AST · строки 119–122

```
121 Возвращает type(visitor.traits())
```

<a id="sym-1770064"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 134 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2 const & m,Visitor & visitor)
```

AST · строки 134–137

```
136 Возвращает type(m.ch_min_, m.ch_max_, m.not_, visitor.traits())
```

<a id="sym-1770065"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 146 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2 const & m,Visitor & visitor)
```

AST · строки 146–149

```
148 Возвращает type(m.mark_number_, visitor.traits())
```

<a id="sym-1770066"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 158 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2 const & m,Visitor & visitor)
```

AST · строки 158–162

```
160 Объявляет — char const *name_end = m.name_ + std::strlen(m.name_);
161 Возвращает type(visitor.traits().lookup_classname(m.name_, name_end, ICase::value), m.not_)
```

<a id="sym-1770067"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 171 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2 m,Visitor & visitor)
```

AST · строки 171–175

```
173 Вызывает m.nocase(visitor.traits())
174 Возвращает m
```

<a id="sym-1770068"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 184 · function

```
type boost::xpressive::detail::transmogrify::call(dont_care,Visitor & visitor)
```

AST · строки 184–187

```
186 Возвращает type(visitor.traits())
```

<a id="sym-1770069"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 196 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2 const & m,dont_care)
```

AST · строки 196–199

```
198 Возвращает type(detail::core_access<BidiIter>::get_regex_impl(m.get()))
```

<a id="sym-1770070"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 208 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2 const & m,dont_care)
```

AST · строки 208–211

```
210 Возвращает type(detail::core_access<BidiIter>::get_regex_impl(m.get()))
```

<a id="sym-1770071"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 220 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2 const & m,dont_care)
```

AST · строки 220–223

```
222 Возвращает type(m.get())
```

<a id="sym-1770072"></a>

## boost::xpressive::detail::transmogrify::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/transmogrify.hpp, строка 232 · function

```
type boost::xpressive::detail::transmogrify::call(Matcher2,Visitor & visitor)
```

AST · строки 232–235

```
234 Возвращает type(visitor.self())
```

<a id="sym-1770073"></a>

## boost::xpressive::detail::xpression_visitor_base::xpression_visitor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 30 · function

```
boost::xpressive::detail::xpression_visitor_base::xpression_visitor_base(shared_ptr<regex_impl<BidiIter>> const & self)
```

AST · строки 30–33

```
31 Инициализирует — : self_(self)
32 Пустое тело функции.
```

<a id="sym-1770074"></a>

## boost::xpressive::detail::xpression_visitor_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 35 · function

```
void boost::xpressive::detail::xpression_visitor_base::swap(xpression_visitor_base<BidiIter> & that)
```

Передаёт управление this->self_.swap с аргументами that.self_. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает this->self_.swap(that.self_)
```

<a id="sym-1770075"></a>

## boost::xpressive::detail::xpression_visitor_base::get_hidden_mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 40 · function

```
int boost::xpressive::detail::xpression_visitor_base::get_hidden_mark()
```

AST · строки 40–43

```
42 Возвращает -(int)(++this->self_->hidden_mark_count_)
```

<a id="sym-1770076"></a>

## boost::xpressive::detail::xpression_visitor_base::mark_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 45 · function

```
void boost::xpressive::detail::xpression_visitor_base::mark_number(int mark_nbr)
```

AST · строки 45–52

```
47 Если (0 < mark_nbr)
49   Записывает в this->self_->mark_count_ значение (std::max)(this->self_->mark_count_, (std::size_t)mark_nbr)
```

<a id="sym-1770077"></a>

## boost::xpressive::detail::xpression_visitor_base::self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 54 · function

```
shared_ptr<regex_impl<BidiIter>> & boost::xpressive::detail::xpression_visitor_base::self()
```

Границы Ctags · строки 54–57

```
56 Возвращает this->self_
```

<a id="sym-1770078"></a>

## boost::xpressive::detail::xpression_visitor_base::visit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 62 · function

```
void boost::xpressive::detail::xpression_visitor_base::visit_(Matcher const &)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1770079"></a>

## boost::xpressive::detail::xpression_visitor_base::visit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 66 · function

```
void boost::xpressive::detail::xpression_visitor_base::visit_(reference_wrapper<basic_regex<BidiIter>> const & rex)
```

AST · строки 66–70

```
69 Вызывает this->self_->track_reference(*detail::core_access<BidiIter>::get_regex_impl(rex.get()))
```

<a id="sym-1770080"></a>

## boost::xpressive::detail::xpression_visitor_base::visit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 72 · function

```
void boost::xpressive::detail::xpression_visitor_base::visit_(reference_wrapper<basic_regex<BidiIter> const> const & rex)
```

AST · строки 72–76

```
75 Вызывает this->self_->track_reference(*detail::core_access<BidiIter>::get_regex_impl(rex.get()))
```

<a id="sym-1770081"></a>

## boost::xpressive::detail::xpression_visitor_base::visit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 78 · function

```
void boost::xpressive::detail::xpression_visitor_base::visit_(tracking_ptr<regex_impl<BidiIter>> const & rex)
```

AST · строки 78–82

```
81 Вызывает this->self_->track_reference(*rex.get())
```

<a id="sym-1770082"></a>

## boost::xpressive::detail::xpression_visitor_base::visit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 84 · function

```
void boost::xpressive::detail::xpression_visitor_base::visit_(mark_placeholder const & backref)
```

Передаёт управление this->mark_number с аргументами backref.mark_number_. Сам вызов записан как отдельная инструкция.

AST · строки 84–88

```
87 Вызывает this->mark_number(backref.mark_number_)
```

<a id="sym-1770083"></a>

## boost::xpressive::detail::xpression_visitor_base::visit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 90 · function

```
void boost::xpressive::detail::xpression_visitor_base::visit_(mark_begin_matcher const & mark_begin)
```

Передаёт управление this->mark_number с аргументами mark_begin.mark_number_. Сам вызов записан как отдельная инструкция.

AST · строки 90–94

```
93 Вызывает this->mark_number(mark_begin.mark_number_)
```

<a id="sym-1770084"></a>

## boost::xpressive::detail::xpression_visitor::xpression_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 111 · function

```
boost::xpressive::detail::xpression_visitor::xpression_visitor(Traits const & tr,shared_ptr<regex_impl<BidiIter>> const & self)
```

AST · строки 111–115

```
112 Инициализирует — : xpression_visitor_base<BidiIter>(self) , traits_(tr)
114 Пустое тело функции.
```

<a id="sym-1770085"></a>

## boost::xpressive::detail::xpression_visitor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 125 · function

```
apply<Matcher>::type boost::xpressive::detail::xpression_visitor::call(Matcher const & matcher)
```

AST · строки 125–129

```
127 Вызывает this->visit_(matcher)
128 Возвращает transmogrify<BidiIter, ICase, Traits, Matcher>::call(matcher, *this)
```

<a id="sym-1770086"></a>

## boost::xpressive::detail::xpression_visitor::traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/static/visitor.hpp, строка 131 · function

```
Traits const & boost::xpressive::detail::xpression_visitor::traits() const
```

Границы Ctags · строки 131–134

```
133 Возвращает this->traits_
```

<a id="sym-1770087"></a>

## boost::xpressive::detail::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 35 · function

```
bool boost::xpressive::detail::any(InIter begin,InIter end,Pred pred)
```

AST · строки 35–38

```
37 Возвращает end != std::find_if(begin, end, pred)
```

<a id="sym-1770088"></a>

## boost::xpressive::detail::find_nth_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 44 · function

```
FwdIter boost::xpressive::detail::find_nth_if(FwdIter begin,FwdIter end,Diff count,Pred pred)
```

AST · строки 44–55

```
46 Цикл — for(; begin != end; ++begin)
48   Если (pred(*begin) && 0 == count--)
50     Возвращает begin
54 Возвращает end
```

<a id="sym-1770089"></a>

## boost::xpressive::detail::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 61 · function

```
int boost::xpressive::detail::toi(InIter & begin,InIter end,Traits const & tr,int radix=10,int max=INT_MAX)
```

AST · строки 61–71

```
63 Вызывает detail::ignore_unused(tr)
64 Объявляет — int i = 0, c = 0;
65 Цикл — for(; begin != end && -1 != (c = tr.value(*begin, radix)); ++begin)
67   Если (max < ((i *= radix) += c))
68     Возвращает i / radix
70 Возвращает i
```

<a id="sym-1770090"></a>

## boost::xpressive::detail::advance_to_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 77 · function

```
bool boost::xpressive::detail::advance_to_impl(BidiIter & iter,Diff diff,BidiIter end,std::bidirectional_iterator_tag)
```

AST · строки 77–84

```
79 Цикл — for(; 0 < diff && iter != end; --diff)
80   Операция — ++iter
81 Цикл — for(; 0 > diff && iter != end; ++diff)
82   Операция — --iter
83 Возвращает 0 == diff
```

<a id="sym-1770091"></a>

## boost::xpressive::detail::advance_to_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 87 · function

```
bool boost::xpressive::detail::advance_to_impl(RandIter & iter,Diff diff,RandIter end,std::random_access_iterator_tag)
```

AST · строки 87–101

```
89 Если (0 < diff)
91   Если ((end - iter) < diff)
92     Возвращает false
94 Иначе
94   Если (0 > diff)
96     Если ((iter - end) < -diff)
97       Возвращает false
99 Обновляет iter операцией += с diff
100 Возвращает true
```

<a id="sym-1770092"></a>

## boost::xpressive::detail::advance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 104 · function

```
bool boost::xpressive::detail::advance_to(Iter & iter,Diff diff,Iter end)
```

AST с фрагментами · строки 104–107

```
106 Возвращает detail::advance_to_impl(iter, diff, end, typename iterator_category<Iter>::type())
```

<a id="sym-1770093"></a>

## boost::xpressive::detail::is_null_terminated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 122 · function

```
std::ptrdiff_t boost::xpressive::detail::is_null_terminated(T const &)
```

AST · строки 122–122

```
122 Возвращает 0
```

<a id="sym-1770094"></a>

## boost::xpressive::detail::is_null_terminated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 124 · function

```
std::ptrdiff_t boost::xpressive::detail::is_null_terminated(char const *)
```

AST · строки 124–124

```
124 Возвращает 1
```

<a id="sym-1770095"></a>

## boost::xpressive::detail::is_null_terminated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 126 · function

```
std::ptrdiff_t boost::xpressive::detail::is_null_terminated(wchar_t const *)
```

AST · строки 126–126

```
126 Возвращает 1
```

<a id="sym-1770096"></a>

## boost::xpressive::detail::data_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 134 · function

```
range_data<Cont>::type const * boost::xpressive::detail::data_begin(Cont const & cont)
```

AST · строки 134–137

```
136 Возвращает &*boost::begin(cont)
```

<a id="sym-1770097"></a>

## boost::xpressive::detail::data_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 140 · function

```
range_data<Cont>::type const * boost::xpressive::detail::data_end(Cont const & cont)
```

AST · строки 140–143

```
142 Возвращает &*boost::begin(cont) + boost::size(cont) - is_null_terminated(cont)
```

<a id="sym-1770098"></a>

## boost::xpressive::detail::data_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 146 · function

```
Char const * boost::xpressive::detail::data_begin(std::basic_string<Char,Traits,Alloc> const & str)
```

Возвращает результат str.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает str.data()
```

<a id="sym-1770099"></a>

## boost::xpressive::detail::data_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 152 · function

```
Char const * boost::xpressive::detail::data_end(std::basic_string<Char,Traits,Alloc> const & str)
```

AST · строки 152–155

```
154 Возвращает str.data() + str.size()
```

<a id="sym-1770100"></a>

## boost::xpressive::detail::data_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 158 · function

```
Char const * boost::xpressive::detail::data_begin(Char const * const & sz)
```

AST · строки 158–161

```
160 Возвращает sz
```

<a id="sym-1770101"></a>

## boost::xpressive::detail::data_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/algorithm.hpp, строка 164 · function

```
Char const * boost::xpressive::detail::data_end(Char const * const & sz)
```

AST · строки 164–170

```
166 Объявляет — Char const *tmp = sz;
167 Цикл — for(; *tmp; ++tmp)
168   Операция — ;
169 Возвращает tmp
```

<a id="sym-1770102"></a>

## boost::fusion::detail::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/any.hpp, строка 40 · function

```
bool boost::fusion::detail::any(First const &,Last const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-1770103"></a>

## boost::fusion::detail::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/any.hpp, строка 47 · function

```
bool boost::fusion::detail::any(First const & first,Last const & last,F const & f,mpl::false_)
```

AST с фрагментами · строки 47–53

```
49 Если (f(*first))
50   Возвращает true
51 Возвращает detail::any(fusion::next(first), last, f , meta::equal_to<BOOST_DEDUCED_TYPENAME meta::next<First>::type, Last>())
```

<a id="sym-1770104"></a>

## boost::fusion::function::any::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/any.hpp, строка 77 · function

```
bool boost::fusion::function::any::operator ()(Sequence const & seq,F const & f) const
```

AST с фрагментами · строки 77–86

```
79 Возвращает detail::any( fusion::begin(seq) , fusion::end(seq) , f , meta::equal_to< BOOST_DEDUCED_TYPENAME meta::begin<Sequence>::type , BOOST_DEDUCED_TYPENAME meta::end<Sequence>::type>())
```

<a id="sym-1770105"></a>

## boost::fusion::function::any::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/any.hpp, строка 90 · function

```
bool boost::fusion::function::any::operator ()(Sequence & seq,F const & f) const
```

AST с фрагментами · строки 90–99

```
92 Возвращает detail::any( fusion::begin(seq) , fusion::end(seq) , f , meta::equal_to< BOOST_DEDUCED_TYPENAME meta::begin<Sequence>::type , BOOST_DEDUCED_TYPENAME meta::end<Sequence>::type>())
```

<a id="sym-1770106"></a>

## boost::xpressive::detail::boyer_moore::boyer_moore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/boyer_moore.hpp, строка 48 · function

```
boost::xpressive::detail::boyer_moore::boyer_moore(char_type const * begin,char_type const * end,Traits const & tr,bool icase)
```

AST · строки 48–65

```
49 Инициализирует — : begin_(begin) , last_(begin) , fold_() , find_fun_( icase ? (case_fold() ? &boyer_moore::find_nocase_fold_ : &boyer_moore::find_nocase_) : &boyer_moore::find_ )
58 Объявляет — std::ptrdiff_t const uchar_max = UCHAR_MAX;
59 Объявляет — std::ptrdiff_t diff = std::distance(begin, end);
60 Записывает в this->length_ значение static_cast<unsigned char>((std::min)(diff, uchar_max))
61 Вызывает std::fill_n(static_cast<unsigned char *>(this->offsets_), uchar_max + 1, this->length_)
62 Операция — --this->length_
64 Операция — icase ? this->init_(tr, case_fold()) : this->init_(tr, mpl::false_())
```

<a id="sym-1770107"></a>

## boost::xpressive::detail::boyer_moore::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/boyer_moore.hpp, строка 67 · function

```
BidiIter boost::xpressive::detail::boyer_moore::find(BidiIter begin,BidiIter end,Traits const & tr) const
```

AST с фрагментами · строки 67–70

```
69 Возвращает (this->*this->find_fun_)(begin, end, tr)
```

<a id="sym-1770108"></a>

## boost::xpressive::detail::boyer_moore::init_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/boyer_moore.hpp, строка 74 · function

```
void boost::xpressive::detail::boyer_moore::init_(Traits const & tr,mpl::false_)
```

AST · строки 74–80

```
76 Цикл — for(unsigned char offset = this->length_; offset; --offset, ++this->last_)
78   Записывает в this->offsets_[tr.hash(*this->last_)] значение offset
```

<a id="sym-1770109"></a>

## boost::xpressive::detail::boyer_moore::init_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/boyer_moore.hpp, строка 82 · function

```
void boost::xpressive::detail::boyer_moore::init_(Traits const & tr,mpl::true_)
```

AST · строки 82–95

```
84 Вызывает this->fold_.reserve(this->length_ + 1)
85 Цикл — for(unsigned char offset = this->length_; offset; --offset, ++this->last_)
87   Вызывает this->fold_.push_back(tr.fold_case(*this->last_))
88   Цикл — for(typename string_type::const_iterator beg = this->fold_.back().begin(), end = this->fold_.back().end(); beg != end; ++beg)
91     Записывает в this->offsets_[tr.hash(*beg)] значение offset
94 Вызывает this->fold_.push_back(tr.fold_case(*this->last_))
```

<a id="sym-1770110"></a>

## boost::xpressive::detail::boyer_moore::find_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/boyer_moore.hpp, строка 98 · function

```
BidiIter boost::xpressive::detail::boyer_moore::find_(BidiIter begin,BidiIter end,Traits const & tr) const
```

AST · строки 98–123

```
100 Операция — typedef typename boost::iterator_difference<BidiIter>::type diff_type;
101 Объявляет — diff_type const endpos = std::distance(begin, end);
102 Объявляет — diff_type offset = static_cast<diff_type>(this->length_);
104 Цикл — for(diff_type curpos = offset; curpos < endpos; curpos += offset)
106   Вызывает std::advance(begin, offset)
108   Объявляет — char_type const *pat_tmp = this->last_;
109   Объявляет — BidiIter str_tmp = begin;
111   Цикл — for(; tr.translate(*str_tmp) == *pat_tmp; --pat_tmp, --str_tmp)
113     Если (pat_tmp == this->begin_)
115       Возвращает str_tmp
119   Записывает в offset значение this->offsets_[tr.hash(tr.translate(*begin))]
122 Возвращает end
```

<a id="sym-1770111"></a>

## boost::xpressive::detail::boyer_moore::find_nocase_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/boyer_moore.hpp, строка 126 · function

```
BidiIter boost::xpressive::detail::boyer_moore::find_nocase_(BidiIter begin,BidiIter end,Traits const & tr) const
```

AST · строки 126–151

```
128 Операция — typedef typename boost::iterator_difference<BidiIter>::type diff_type;
129 Объявляет — diff_type const endpos = std::distance(begin, end);
130 Объявляет — diff_type offset = static_cast<diff_type>(this->length_);
132 Цикл — for(diff_type curpos = offset; curpos < endpos; curpos += offset)
134   Вызывает std::advance(begin, offset)
136   Объявляет — char_type const *pat_tmp = this->last_;
137   Объявляет — BidiIter str_tmp = begin;
139   Цикл — for(; tr.translate_nocase(*str_tmp) == *pat_tmp; --pat_tmp, --str_tmp)
141     Если (pat_tmp == this->begin_)
143       Возвращает str_tmp
147   Записывает в offset значение this->offsets_[tr.hash(tr.translate_nocase(*begin))]
150 Возвращает end
```

<a id="sym-1770112"></a>

## boost::xpressive::detail::boyer_moore::find_nocase_fold_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/boyer_moore.hpp, строка 154 · function

```
BidiIter boost::xpressive::detail::boyer_moore::find_nocase_fold_(BidiIter begin,BidiIter end,Traits const & tr) const
```

AST · строки 154–180

```
156 Операция — typedef typename boost::iterator_difference<BidiIter>::type diff_type;
157 Объявляет — diff_type const endpos = std::distance(begin, end);
158 Объявляет — diff_type offset = static_cast<diff_type>(this->length_);
160 Цикл — for(diff_type curpos = offset; curpos < endpos; curpos += offset)
162   Вызывает std::advance(begin, offset)
164   Объявляет — string_type const *pat_tmp = &this->fold_.back();
165   Объявляет — BidiIter str_tmp = begin;
167   Цикл — for(; pat_tmp->end() != std::find(pat_tmp->begin(), pat_tmp->end(), *str_tmp); --pat_tmp, --str_tmp)
170     Если (pat_tmp == &this->fold_.front())
172       Возвращает str_tmp
176   Записывает в offset значение this->offsets_[tr.hash(*begin)]
179 Возвращает end
```

<a id="sym-1770113"></a>

## boost::xpressive::detail::boyer_moore::BidiIter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/boyer_moore.hpp, строка 187 · prototype

```
boost::xpressive::detail::boyer_moore::BidiIter(boyer_moore::* const find_fun_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770114"></a>

## boost::xpressive::detail::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 29 · prototype

```
boost::xpressive::detail::basic_chset::basic_chset()
```

[Разбор связанной реализации](symbols-1771.md#sym-1770158)

<a id="sym-1770115"></a>

## boost::xpressive::detail::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 30 · prototype

```
boost::xpressive::detail::basic_chset::basic_chset(basic_chset const & arg)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770159)

<a id="sym-1770116"></a>

## boost::xpressive::detail::basic_chset::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 32 · prototype

```
bool boost::xpressive::detail::basic_chset::empty() const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770160)

<a id="sym-1770117"></a>

## boost::xpressive::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 33 · prototype

```
void boost::xpressive::detail::basic_chset::set(Char from,Char to)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770163)

<a id="sym-1770118"></a>

## boost::xpressive::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 35 · prototype

```
void boost::xpressive::detail::basic_chset::set(Char from,Char to,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770164)

<a id="sym-1770119"></a>

## boost::xpressive::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 36 · prototype

```
void boost::xpressive::detail::basic_chset::set(Char c)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770165)

<a id="sym-1770120"></a>

## boost::xpressive::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 38 · prototype

```
void boost::xpressive::detail::basic_chset::set(Char c,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770166)

<a id="sym-1770121"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 40 · prototype

```
void boost::xpressive::detail::basic_chset::clear(Char from,Char to)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770169)

<a id="sym-1770122"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 42 · prototype

```
void boost::xpressive::detail::basic_chset::clear(Char from,Char to,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770170)

<a id="sym-1770123"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 43 · prototype

```
void boost::xpressive::detail::basic_chset::clear(Char c)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770167)

<a id="sym-1770124"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 45 · prototype

```
void boost::xpressive::detail::basic_chset::clear(Char c,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770168)

<a id="sym-1770125"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 46 · prototype

```
void boost::xpressive::detail::basic_chset::clear()
```

[Разбор связанной реализации](symbols-1771.md#sym-1770171)

<a id="sym-1770126"></a>

## boost::xpressive::detail::basic_chset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 49 · prototype

```
bool boost::xpressive::detail::basic_chset::test(Char v,Traits const & tr,mpl::false_) const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770161)

<a id="sym-1770127"></a>

## boost::xpressive::detail::basic_chset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 51 · prototype

```
bool boost::xpressive::detail::basic_chset::test(Char v,Traits const & tr,mpl::true_) const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770162)

<a id="sym-1770128"></a>

## boost::xpressive::detail::basic_chset::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 53 · prototype

```
void boost::xpressive::detail::basic_chset::inverse()
```

[Разбор связанной реализации](symbols-1771.md#sym-1770172)

<a id="sym-1770129"></a>

## boost::xpressive::detail::basic_chset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 54 · prototype

```
void boost::xpressive::detail::basic_chset::swap(basic_chset & x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-1771.md#sym-1770172)

<a id="sym-1770130"></a>

## boost::xpressive::detail::basic_chset::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 56 · prototype

```
basic_chset & boost::xpressive::detail::basic_chset::operator |=(basic_chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770131"></a>

## boost::xpressive::detail::basic_chset::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 57 · prototype

```
basic_chset & boost::xpressive::detail::basic_chset::operator &=(basic_chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770132"></a>

## boost::xpressive::detail::basic_chset::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 58 · prototype

```
basic_chset & boost::xpressive::detail::basic_chset::operator -=(basic_chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770133"></a>

## boost::xpressive::detail::basic_chset::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 59 · prototype

```
basic_chset & boost::xpressive::detail::basic_chset::operator ^=(basic_chset const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770134"></a>

## boost::xpressive::detail::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 75 · prototype

```
boost::xpressive::detail::basic_chset_8bit::basic_chset_8bit()
```

[Разбор связанной реализации](symbols-1771.md#sym-1770178)

<a id="sym-1770135"></a>

## boost::xpressive::detail::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 76 · prototype

```
boost::xpressive::detail::basic_chset_8bit::basic_chset_8bit(basic_chset_8bit const & arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770136"></a>

## boost::xpressive::detail::basic_chset_8bit::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 78 · prototype

```
bool boost::xpressive::detail::basic_chset_8bit::empty() const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770180)

<a id="sym-1770137"></a>

## boost::xpressive::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 80 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::set(Char from,Char to)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770183)

<a id="sym-1770138"></a>

## boost::xpressive::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 82 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::set(Char from,Char to,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770184)

<a id="sym-1770139"></a>

## boost::xpressive::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 83 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::set(Char c)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770185)

<a id="sym-1770140"></a>

## boost::xpressive::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 85 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::set(Char c,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770186)

<a id="sym-1770141"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 87 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::clear(Char from,Char to)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770187)

<a id="sym-1770142"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 89 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::clear(Char from,Char to,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770188)

<a id="sym-1770143"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 90 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::clear(Char c)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770189)

<a id="sym-1770144"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 92 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::clear(Char c,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770190)

<a id="sym-1770145"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 93 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::clear()
```

[Разбор связанной реализации](symbols-1771.md#sym-1770191)

<a id="sym-1770146"></a>

## boost::xpressive::detail::basic_chset_8bit::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 96 · prototype

```
bool boost::xpressive::detail::basic_chset_8bit::test(Char v,Traits const & tr,mpl::false_) const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770181)

<a id="sym-1770147"></a>

## boost::xpressive::detail::basic_chset_8bit::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 98 · prototype

```
bool boost::xpressive::detail::basic_chset_8bit::test(Char v,Traits const & tr,mpl::true_) const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770182)

<a id="sym-1770148"></a>

## boost::xpressive::detail::basic_chset_8bit::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 100 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::inverse()
```

[Разбор связанной реализации](symbols-1771.md#sym-1770192)

<a id="sym-1770149"></a>

## boost::xpressive::detail::basic_chset_8bit::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 101 · prototype

```
void boost::xpressive::detail::basic_chset_8bit::swap(basic_chset_8bit & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770150"></a>

## boost::xpressive::detail::basic_chset_8bit::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 103 · prototype

```
basic_chset_8bit & boost::xpressive::detail::basic_chset_8bit::operator |=(basic_chset_8bit const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770151"></a>

## boost::xpressive::detail::basic_chset_8bit::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 104 · prototype

```
basic_chset_8bit & boost::xpressive::detail::basic_chset_8bit::operator &=(basic_chset_8bit const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770152"></a>

## boost::xpressive::detail::basic_chset_8bit::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 105 · prototype

```
basic_chset_8bit & boost::xpressive::detail::basic_chset_8bit::operator -=(basic_chset_8bit const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770153"></a>

## boost::xpressive::detail::basic_chset_8bit::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 106 · prototype

```
basic_chset_8bit & boost::xpressive::detail::basic_chset_8bit::operator ^=(basic_chset_8bit const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770154"></a>

## boost::xpressive::detail::basic_chset_8bit::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 108 · prototype

```
std::bitset<256> const & boost::xpressive::detail::basic_chset_8bit::base() const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770198)

<a id="sym-1770155"></a>

## boost::xpressive::detail::set_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 162 · prototype

```
void boost::xpressive::detail::set_char(basic_chset<Char> & chset,Char ch,Traits const & tr,bool icase)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770199)

Комментарий исходника

```

helpers
```

<a id="sym-1770156"></a>

## boost::xpressive::detail::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 165 · prototype

```
void boost::xpressive::detail::set_range(basic_chset<Char> & chset,Char from,Char to,Traits const & tr,bool icase)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770200)

<a id="sym-1770157"></a>

## boost::xpressive::detail::set_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.hpp, строка 168 · prototype

```
void boost::xpressive::detail::set_class(basic_chset<Char> & chset,typename Traits::char_class_type char_class,bool no,Traits const & tr)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770201)

<a id="sym-1770158"></a>

## boost::xpressive::detail::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 27 · function

```
boost::xpressive::detail::basic_chset::basic_chset()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1770159"></a>

## boost::xpressive::detail::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 33 · function

```
boost::xpressive::detail::basic_chset::basic_chset(basic_chset const & arg)
```

AST · строки 33–36

```
34 Инициализирует — : rr_(arg.rr_)
35 Пустое тело функции.
```

<a id="sym-1770160"></a>

## boost::xpressive::detail::basic_chset::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 40 · function

```
bool boost::xpressive::detail::basic_chset::empty() const
```

Возвращает результат this->rr_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает this->rr_.empty()
```

<a id="sym-1770161"></a>

## boost::xpressive::detail::basic_chset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 48 · function

```
bool boost::xpressive::detail::basic_chset::test(Char v,Traits const &,mpl::false_) const
```

Возвращает результат this->rr_.test с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает this->rr_.test(v)
```

<a id="sym-1770162"></a>

## boost::xpressive::detail::basic_chset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 56 · function

```
bool boost::xpressive::detail::basic_chset::test(Char v,Traits const & tr,mpl::true_) const
```

Возвращает результат this->rr_.test с аргументами v, tr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает this->rr_.test(v, tr)
```

<a id="sym-1770163"></a>

## boost::xpressive::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 63 · function

```
void boost::xpressive::detail::basic_chset::set(Char from,Char to)
```

AST · строки 63–66

```
65 Вызывает this->rr_.set(range<Char>(from, to))
```

<a id="sym-1770164"></a>

## boost::xpressive::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 71 · function

```
void boost::xpressive::detail::basic_chset::set(Char from,Char to,Traits const &)
```

AST · строки 71–74

```
73 Вызывает this->rr_.set(range<Char>(from, to))
```

<a id="sym-1770165"></a>

## boost::xpressive::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 78 · function

```
void boost::xpressive::detail::basic_chset::set(Char c)
```

AST · строки 78–81

```
80 Вызывает this->rr_.set(range<Char>(c, c))
```

<a id="sym-1770166"></a>

## boost::xpressive::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 86 · function

```
void boost::xpressive::detail::basic_chset::set(Char c,Traits const &)
```

AST · строки 86–89

```
88 Вызывает this->rr_.set(range<Char>(c, c))
```

<a id="sym-1770167"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 93 · function

```
void boost::xpressive::detail::basic_chset::clear(Char c)
```

AST · строки 93–96

```
95 Вызывает this->rr_.clear(range<Char>(c, c))
```

<a id="sym-1770168"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 101 · function

```
void boost::xpressive::detail::basic_chset::clear(Char c,Traits const &)
```

AST · строки 101–104

```
103 Вызывает this->rr_.clear(range<Char>(c, c))
```

<a id="sym-1770169"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 108 · function

```
void boost::xpressive::detail::basic_chset::clear(Char from,Char to)
```

AST · строки 108–111

```
110 Вызывает this->rr_.clear(range<Char>(from, to))
```

<a id="sym-1770170"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 116 · function

```
void boost::xpressive::detail::basic_chset::clear(Char from,Char to,Traits const &)
```

AST · строки 116–119

```
118 Вызывает this->rr_.clear(range<Char>(from, to))
```

<a id="sym-1770171"></a>

## boost::xpressive::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 123 · function

```
void boost::xpressive::detail::basic_chset::clear()
```

Передаёт управление this->rr_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает this->rr_.clear()
```

<a id="sym-1770172"></a>

## boost::xpressive::detail::basic_chset::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 130 · function

```
void boost::xpressive::detail::basic_chset::inverse()
```

AST · строки 130–137

```
133 Объявляет — basic_chset<Char> inv;
134 Вызывает inv.set((std::numeric_limits<Char>::min)(), (std::numeric_limits<Char>::max)())
135 Обновляет inv операцией -= с *this
136 Вызывает this->swap(inv)
```

<a id="sym-1770173"></a>

## boost::xpressive::detail::basic_chset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 141 · function

```
void boost::xpressive::detail::basic_chset::swap(basic_chset<Char> & that)
```

Передаёт управление this->rr_.swap с аргументами that.rr_. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает this->rr_.swap(that.rr_)
```

<a id="sym-1770174"></a>

## boost::xpressive::detail::basic_chset::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 149 · function

```
basic_chset<Char> & boost::xpressive::detail::basic_chset::operator |=(basic_chset<Char> const & that)
```

AST · строки 149–157

```
151 Операция — typedef typename range_run<Char>::const_iterator const_iterator;
152 Цикл — for(const_iterator iter = that.rr_.begin(); iter != that.rr_.end(); ++iter)
154   Вызывает this->rr_.set(*iter)
156 Возвращает *this
```

<a id="sym-1770175"></a>

## boost::xpressive::detail::basic_chset::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 162 · function

```
basic_chset<Char> & boost::xpressive::detail::basic_chset::operator &=(basic_chset<Char> const & that)
```

AST · строки 162–169

```
164 Объявляет — basic_chset<Char> inv;
165 Вызывает inv.set((std::numeric_limits<Char>::min)(), (std::numeric_limits<Char>::max)())
166 Обновляет inv операцией -= с that
167 Обновляет *this операцией -= с inv
168 Возвращает *this
```

<a id="sym-1770176"></a>

## boost::xpressive::detail::basic_chset::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 174 · function

```
basic_chset<Char> & boost::xpressive::detail::basic_chset::operator -=(basic_chset<Char> const & that)
```

AST · строки 174–182

```
176 Операция — typedef typename range_run<Char>::const_iterator const_iterator;
177 Цикл — for(const_iterator iter = that.rr_.begin(); iter != that.rr_.end(); ++iter)
179   Вызывает this->rr_.clear(*iter)
181 Возвращает *this
```

<a id="sym-1770177"></a>

## boost::xpressive::detail::basic_chset::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 187 · function

```
basic_chset<Char> & boost::xpressive::detail::basic_chset::operator ^=(basic_chset<Char> const & that)
```

AST · строки 187–194

```
189 Объявляет — basic_chset bma = that;
190 Обновляет bma операцией -= с *this
191 Обновляет *this операцией -= с that
192 Обновляет *this операцией |= с bma
193 Возвращает *this
```

<a id="sym-1770178"></a>

## boost::xpressive::detail::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 204 · function

```
boost::xpressive::detail::basic_chset_8bit::basic_chset_8bit()
```

AST · строки 204–206

```
205 Пустое тело функции.
```

<a id="sym-1770179"></a>

## boost::xpressive::detail::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 210 · function

```
boost::xpressive::detail::basic_chset_8bit::basic_chset_8bit(basic_chset_8bit<Char> const & arg)
```

AST · строки 210–213

```
211 Инициализирует — : bset_(arg.bset_)
212 Пустое тело функции.
```

<a id="sym-1770180"></a>

## boost::xpressive::detail::basic_chset_8bit::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 217 · function

```
bool boost::xpressive::detail::basic_chset_8bit::empty() const
```

AST · строки 217–220

```
219 Возвращает !this->bset_.any()
```

<a id="sym-1770181"></a>

## boost::xpressive::detail::basic_chset_8bit::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 225 · function

```
bool boost::xpressive::detail::basic_chset_8bit::test(Char v,Traits const &,mpl::false_) const
```

AST · строки 225–228

```
227 Возвращает this->bset_.test((unsigned char)v)
```

<a id="sym-1770182"></a>

## boost::xpressive::detail::basic_chset_8bit::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 233 · function

```
bool boost::xpressive::detail::basic_chset_8bit::test(Char v,Traits const & tr,mpl::true_) const
```

AST · строки 233–236

```
235 Возвращает this->bset_.test((unsigned char)tr.translate_nocase(v))
```

<a id="sym-1770183"></a>

## boost::xpressive::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 240 · function

```
void boost::xpressive::detail::basic_chset_8bit::set(Char from,Char to)
```

AST · строки 240–246

```
242 Цикл — for(int i = from; i <= to; ++i)
244   Вызывает this->bset_.set((unsigned char)i)
```

<a id="sym-1770184"></a>

## boost::xpressive::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 251 · function

```
void boost::xpressive::detail::basic_chset_8bit::set(Char from,Char to,Traits const & tr)
```

AST · строки 251–257

```
253 Цикл — for(int i = from; i <= to; ++i)
255   Вызывает this->bset_.set((unsigned char)tr.translate_nocase((Char)i))
```

<a id="sym-1770185"></a>

## boost::xpressive::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 261 · function

```
void boost::xpressive::detail::basic_chset_8bit::set(Char c)
```

AST · строки 261–264

```
263 Вызывает this->bset_.set((unsigned char)c)
```

<a id="sym-1770186"></a>

## boost::xpressive::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 269 · function

```
void boost::xpressive::detail::basic_chset_8bit::set(Char c,Traits const & tr)
```

AST · строки 269–272

```
271 Вызывает this->bset_.set((unsigned char)tr.translate_nocase(c))
```

<a id="sym-1770187"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 276 · function

```
void boost::xpressive::detail::basic_chset_8bit::clear(Char from,Char to)
```

AST · строки 276–282

```
278 Цикл — for(int i = from; i <= to; ++i)
280   Вызывает this->bset_.reset((unsigned char)i)
```

<a id="sym-1770188"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 287 · function

```
void boost::xpressive::detail::basic_chset_8bit::clear(Char from,Char to,Traits const & tr)
```

AST · строки 287–293

```
289 Цикл — for(int i = from; i <= to; ++i)
291   Вызывает this->bset_.reset((unsigned char)tr.translate_nocase((Char)i))
```

<a id="sym-1770189"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 297 · function

```
void boost::xpressive::detail::basic_chset_8bit::clear(Char c)
```

AST · строки 297–300

```
299 Вызывает this->bset_.reset((unsigned char)c)
```

<a id="sym-1770190"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 305 · function

```
void boost::xpressive::detail::basic_chset_8bit::clear(Char c,Traits const & tr)
```

AST · строки 305–308

```
307 Вызывает this->bset_.reset((unsigned char)tr.tranlsate_nocase(c))
```

<a id="sym-1770191"></a>

## boost::xpressive::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 312 · function

```
void boost::xpressive::detail::basic_chset_8bit::clear()
```

Передаёт управление this->bset_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает this->bset_.reset()
```

<a id="sym-1770192"></a>

## boost::xpressive::detail::basic_chset_8bit::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 319 · function

```
void boost::xpressive::detail::basic_chset_8bit::inverse()
```

Передаёт управление this->bset_.flip без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает this->bset_.flip()
```

<a id="sym-1770193"></a>

## boost::xpressive::detail::basic_chset_8bit::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 326 · function

```
void boost::xpressive::detail::basic_chset_8bit::swap(basic_chset_8bit<Char> & that)
```

Передаёт управление std::swap с аргументами this->bset_, that.bset_. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает std::swap(this->bset_, that.bset_)
```

<a id="sym-1770194"></a>

## boost::xpressive::detail::basic_chset_8bit::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 334 · function

```
basic_chset_8bit<Char> & boost::xpressive::detail::basic_chset_8bit::operator |=(basic_chset_8bit<Char> const & that)
```

AST · строки 334–338

```
336 Обновляет this->bset_ операцией |= с that.bset_
337 Возвращает *this
```

<a id="sym-1770195"></a>

## boost::xpressive::detail::basic_chset_8bit::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 343 · function

```
basic_chset_8bit<Char> & boost::xpressive::detail::basic_chset_8bit::operator &=(basic_chset_8bit<Char> const & that)
```

AST · строки 343–347

```
345 Обновляет this->bset_ операцией &= с that.bset_
346 Возвращает *this
```

<a id="sym-1770196"></a>

## boost::xpressive::detail::basic_chset_8bit::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 352 · function

```
basic_chset_8bit<Char> & boost::xpressive::detail::basic_chset_8bit::operator -=(basic_chset_8bit<Char> const & that)
```

AST · строки 352–356

```
354 Обновляет this->bset_ операцией &= с ~that.bset_
355 Возвращает *this
```

<a id="sym-1770197"></a>

## boost::xpressive::detail::basic_chset_8bit::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 361 · function

```
basic_chset_8bit<Char> & boost::xpressive::detail::basic_chset_8bit::operator ^=(basic_chset_8bit<Char> const & that)
```

AST · строки 361–365

```
363 Обновляет this->bset_ операцией ^= с that.bset_
364 Возвращает *this
```

<a id="sym-1770198"></a>

## boost::xpressive::detail::basic_chset_8bit::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 369 · function

```
std::bitset<256> const & boost::xpressive::detail::basic_chset_8bit::base() const
```

AST · строки 369–372

```
371 Возвращает this->bset_
```

<a id="sym-1770199"></a>

## boost::xpressive::detail::set_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 380 · function

```
void boost::xpressive::detail::set_char(basic_chset<Char> & chset,Char ch,Traits const & tr,bool icase)
```

AST · строки 380–383

```
382 Операция — icase ? chset.set(ch, tr) : chset.set(ch)
```

<a id="sym-1770200"></a>

## boost::xpressive::detail::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 386 · function

```
void boost::xpressive::detail::set_range(basic_chset<Char> & chset,Char from,Char to,Traits const & tr,bool icase)
```

AST · строки 386–389

```
388 Операция — icase ? chset.set(from, to, tr) : chset.set(from, to)
```

<a id="sym-1770201"></a>

## boost::xpressive::detail::set_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/basic_chset.ipp, строка 392 · function

```
void boost::xpressive::detail::set_class(basic_chset<Char> & chset,typename Traits::char_class_type char_class,bool no,Traits const & tr)
```

AST с фрагментами · строки 392–404

```
394 Вызывает BOOST_MPL_ASSERT_RELATION(1, ==, sizeof(Char))
395 Цикл — for(std::size_t i = 0; i <= UCHAR_MAX; ++i)
397   Операция — typedef typename std::char_traits<Char>::int_type int_type;
398   Объявляет — Char ch = std::char_traits<Char>::to_char_type(static_cast<int_type>(i));
399   Если (no != tr.isctype(ch, char_class))
401     Вызывает chset.set(ch)
```

<a id="sym-1770202"></a>

## boost::xpressive::detail::compound_charset::compound_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 37 · function

```
boost::xpressive::detail::compound_charset::compound_charset()
```

AST · строки 37–44

```
38 Инициализирует — : base_type() , complement_(false) , has_posix_(false) , posix_yes_() , posix_no_()
43 Пустое тело функции.
```

<a id="sym-1770203"></a>

## boost::xpressive::detail::compound_charset::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 48 · function

```
basic_chset<char_type> const & boost::xpressive::detail::compound_charset::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 48–51

```
50 Возвращает *this
```

<a id="sym-1770204"></a>

## boost::xpressive::detail::compound_charset::is_inverted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 53 · function

```
bool boost::xpressive::detail::compound_charset::is_inverted() const
```

AST · строки 53–56

```
55 Возвращает this->complement_
```

<a id="sym-1770205"></a>

## boost::xpressive::detail::compound_charset::posix_yes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 58 · function

```
char_class_type boost::xpressive::detail::compound_charset::posix_yes() const
```

AST · строки 58–61

```
60 Возвращает this->posix_yes_
```

<a id="sym-1770206"></a>

## boost::xpressive::detail::compound_charset::posix_no

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 63 · function

```
std::vector<char_class_type> const & boost::xpressive::detail::compound_charset::posix_no() const
```

Границы Ctags · строки 63–66

```
65 Возвращает this->posix_no_
```

<a id="sym-1770207"></a>

## boost::xpressive::detail::compound_charset::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 70 · function

```
void boost::xpressive::detail::compound_charset::inverse()
```

AST · строки 70–73

```
72 Записывает в this->complement_ значение !this->complement_
```

<a id="sym-1770208"></a>

## boost::xpressive::detail::compound_charset::set_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 77 · function

```
void boost::xpressive::detail::compound_charset::set_char(char_type ch,Traits const & tr,bool icase)
```

AST · строки 77–80

```
79 Операция — icase ? this->base_type::set(ch, tr) : this->base_type::set(ch)
```

<a id="sym-1770209"></a>

## boost::xpressive::detail::compound_charset::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 82 · function

```
void boost::xpressive::detail::compound_charset::set_range(char_type from,char_type to,Traits const & tr,bool icase)
```

AST · строки 82–85

```
84 Операция — icase ? this->base_type::set(from, to, tr) : this->base_type::set(from, to)
```

<a id="sym-1770210"></a>

## boost::xpressive::detail::compound_charset::set_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 87 · function

```
void boost::xpressive::detail::compound_charset::set_class(char_class_type const & m,bool no)
```

AST · строки 87–99

```
89 Записывает в this->has_posix_ значение true
91 Если (no)
93   Вызывает this->posix_no_.push_back(m)
95 Иначе
97   Обновляет this->posix_yes_ операцией |= с m
```

<a id="sym-1770211"></a>

## boost::xpressive::detail::compound_charset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 104 · function

```
bool boost::xpressive::detail::compound_charset::test(char_type ch,Traits const & tr,ICase) const
```

AST · строки 104–109

```
106 Возвращает this->complement_ != (this->base_type::test(ch, tr, ICase()) || (this->has_posix_ && this->test_posix(ch, tr)))
```

<a id="sym-1770212"></a>

## boost::xpressive::detail::compound_charset::not_posix_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 120 · function

```
bool boost::xpressive::detail::compound_charset::not_posix_pred::operator ()(typename call_traits<char_class_type>::param_type m) const
```

AST · строки 120–123

```
122 Возвращает !this->traits_ptr_->isctype(this->ch_, m)
```

<a id="sym-1770213"></a>

## boost::xpressive::detail::compound_charset::test_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 128 · function

```
bool boost::xpressive::detail::compound_charset::test_posix(char_type ch,Traits const & tr) const
```

AST · строки 128–133

```
130 Объявляет — not_posix_pred const pred = {ch, &tr};
131 Возвращает tr.isctype(ch, this->posix_yes_) || any(this->posix_no_.begin(), this->posix_no_.end(), pred)
```

<a id="sym-1770214"></a>

## boost::xpressive::detail::set_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 145 · function

```
void boost::xpressive::detail::set_char(compound_charset<Traits> & chset,Char ch,Traits const & tr,bool icase)
```

Передаёт управление chset.set_char с аргументами ch, tr, icase. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает chset.set_char(ch, tr, icase)
```

<a id="sym-1770215"></a>

## boost::xpressive::detail::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 151 · function

```
void boost::xpressive::detail::set_range(compound_charset<Traits> & chset,Char from,Char to,Traits const & tr,bool icase)
```

Передаёт управление chset.set_range с аргументами from, to, tr, icase. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает chset.set_range(from, to, tr, icase)
```

<a id="sym-1770216"></a>

## boost::xpressive::detail::set_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/chset.hpp, строка 157 · function

```
void boost::xpressive::detail::set_class(compound_charset<Traits> & chset,typename Traits::char_class_type char_class,bool no,Traits const &)
```

Передаёт управление chset.set_class с аргументами char_class, no. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает chset.set_class(char_class, no)
```

<a id="sym-1770217"></a>

## boost::xpressive::detail::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 33 · prototype

```
boost::xpressive::detail::range::range(Char first,Char last)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770234)

<a id="sym-1770218"></a>

## boost::xpressive::detail::range::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 35 · prototype

```
bool boost::xpressive::detail::range::is_valid() const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770235)

<a id="sym-1770219"></a>

## boost::xpressive::detail::range::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 36 · prototype

```
bool boost::xpressive::detail::range::includes(Char v) const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770237)

<a id="sym-1770220"></a>

## boost::xpressive::detail::range::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 37 · prototype

```
bool boost::xpressive::detail::range::includes(range const & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1770221"></a>

## boost::xpressive::detail::range::overlaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 38 · prototype

```
bool boost::xpressive::detail::range::overlaps(range const & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1770222"></a>

## boost::xpressive::detail::range::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 39 · prototype

```
void boost::xpressive::detail::range::merge(range const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770223"></a>

## boost::xpressive::detail::range_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 49 · function

```
bool boost::xpressive::detail::range_compare::operator ()(range<Char> const & x,range<Char> const & y) const
```

Результат определяет оператор < для левого операнда x.first_ и правого операнда y.first_.

AST · строки 49–52

```
51 Возвращает x.first_ < y.first_
```

<a id="sym-1770224"></a>

## boost::xpressive::detail::range_run::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 81 · prototype

```
void boost::xpressive::detail::range_run::swap(range_run & rr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770225"></a>

## boost::xpressive::detail::range_run::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 82 · prototype

```
bool boost::xpressive::detail::range_run::empty() const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770240)

<a id="sym-1770226"></a>

## boost::xpressive::detail::range_run::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 83 · prototype

```
bool boost::xpressive::detail::range_run::test(Char v) const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770241)

<a id="sym-1770227"></a>

## boost::xpressive::detail::range_run::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 85 · prototype

```
bool boost::xpressive::detail::range_run::test(Char v,Traits const & tr) const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770242)

<a id="sym-1770228"></a>

## boost::xpressive::detail::range_run::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 86 · prototype

```
void boost::xpressive::detail::range_run::set(range_type const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770229"></a>

## boost::xpressive::detail::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 87 · prototype

```
void boost::xpressive::detail::range_run::clear(range_type const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770230"></a>

## boost::xpressive::detail::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 88 · prototype

```
void boost::xpressive::detail::range_run::clear()
```

[Разбор связанной реализации](symbols-1771.md#sym-1770247)

<a id="sym-1770231"></a>

## boost::xpressive::detail::range_run::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 90 · prototype

```
const_iterator boost::xpressive::detail::range_run::begin() const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770248)

<a id="sym-1770232"></a>

## boost::xpressive::detail::range_run::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 91 · prototype

```
const_iterator boost::xpressive::detail::range_run::end() const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770249)

<a id="sym-1770233"></a>

## boost::xpressive::detail::range_run::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.hpp, строка 94 · prototype

```
void boost::xpressive::detail::range_run::merge(iterator iter,range_type const & r)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 159](symbols-1771.md#sym-1770245)

<a id="sym-1770234"></a>

## boost::xpressive::detail::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 28 · function

```
boost::xpressive::detail::range::range(Char first,Char last)
```

AST · строки 28–32

```
29 Инициализирует — : first_(first) , last_(last)
31 Пустое тело функции.
```

<a id="sym-1770235"></a>

## boost::xpressive::detail::range::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 36 · function

```
bool boost::xpressive::detail::range::is_valid() const
```

Результат определяет оператор <= для левого операнда this->first_ и правого операнда this->last_.

AST · строки 36–39

```
38 Возвращает this->first_ <= this->last_
```

<a id="sym-1770236"></a>

## boost::xpressive::detail::range::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 43 · function

```
bool boost::xpressive::detail::range::includes(range<Char> const & r) const
```

AST · строки 43–46

```
45 Возвращает (this->first_ <= r.first_) && (this->last_ >= r.last_)
```

<a id="sym-1770237"></a>

## boost::xpressive::detail::range::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 50 · function

```
bool boost::xpressive::detail::range::includes(Char v) const
```

AST · строки 50–53

```
52 Возвращает (this->first_ <= v) && (this->last_ >= v)
```

<a id="sym-1770238"></a>

## boost::xpressive::detail::range::overlaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 57 · function

```
bool boost::xpressive::detail::range::overlaps(range<Char> const & r) const
```

AST · строки 57–63

```
59 Объявляет — Char decr_first = (std::min)(this->first_, Char(this->first_-1));
60 Объявляет — Char incr_last = (std::max)(this->last_, Char(this->last_+1));
62 Возвращает (decr_first <= r.last_) && (incr_last >= r.first_)
```

<a id="sym-1770239"></a>

## boost::xpressive::detail::range::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 67 · function

```
void boost::xpressive::detail::range::merge(range<Char> const & r)
```

AST · строки 67–71

```
69 Записывает в this->first_ значение (std::min)(this->first_, r.first_)
70 Записывает в this->last_ значение (std::max)(this->last_, r.last_)
```

<a id="sym-1770240"></a>

## boost::xpressive::detail::range_run::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 79 · function

```
bool boost::xpressive::detail::range_run::empty() const
```

Возвращает результат this->run_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает this->run_.empty()
```

<a id="sym-1770241"></a>

## boost::xpressive::detail::range_run::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 85 · function

```
bool boost::xpressive::detail::range_run::test(Char v) const
```

AST · строки 85–101

```
87 Если (this->run_.empty())
89   Возвращает false
92 Объявляет — const_iterator iter = std::lower_bound( this->run_.begin() , this->run_.end() , range<Char>(v, v) , range_compare<Char>() );
99 Возвращает (iter != this->run_.end() && iter->includes(v)) || (iter != this->run_.begin() && (--iter)->includes(v))
```

<a id="sym-1770242"></a>

## boost::xpressive::detail::range_run::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 105 · function

```
bool boost::xpressive::detail::range_run::test(Char v,Traits const & tr) const
```

AST · строки 105–118

```
107 Объявляет — const_iterator begin = this->run_.begin();
108 Объявляет — const_iterator end = this->run_.end();
110 Цикл — for(; begin != end; ++begin)
112   Если (tr.in_range_nocase(begin->first_, begin->last_, v))
114     Возвращает true
117 Возвращает false
```

<a id="sym-1770243"></a>

## boost::xpressive::detail::range_run::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 122 · function

```
void boost::xpressive::detail::range_run::swap(range_run<Char> & rr)
```

Передаёт управление this->run_.swap с аргументами rr.run_. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает this->run_.swap(rr.run_)
```

<a id="sym-1770244"></a>

## boost::xpressive::detail::range_run::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 129 · function

```
void boost::xpressive::detail::range_run::merge(iterator iter,range<Char> const & r)
```

AST · строки 129–141

```
131 Вызывает BOOST_ASSERT(iter != this->run_.end())
132 Вызывает iter->merge(r)
134 Объявляет — iterator i = iter;
135 Цикл с условием — while(++i != this->run_.end() && iter->overlaps(*i))
137   Вызывает iter->merge(*i)
140 Вызывает this->run_.erase(++iter, i)
```

<a id="sym-1770245"></a>

## boost::xpressive::detail::range_run::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 145 · function

```
void boost::xpressive::detail::range_run::set(range<Char> const & r)
```

AST · строки 145–174

```
147 Вызывает BOOST_ASSERT(r.is_valid())
148 Если (!this->run_.empty())
150   Объявляет — iterator iter = std::lower_bound(this->run_.begin(), this->run_.end(), r, range_compare<Char>());
152   Если ((iter != this->run_.end() && iter->includes(r)) || (iter != this->run_.begin() && (iter - 1)->includes(r)))
155     Завершает вызов без значения
157   Иначе
157     Если (iter != this->run_.begin() && (iter - 1)->overlaps(r))
159       Вызывает this->merge(--iter, r)
161     Иначе
161       Если (iter != this->run_.end() && iter->overlaps(r))
163         Вызывает this->merge(iter, r)
165       Иначе
167         Вызывает this->run_.insert(iter, r)
170 Иначе
172   Вызывает this->run_.push_back(r)
```

<a id="sym-1770246"></a>

## boost::xpressive::detail::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 178 · function

```
void boost::xpressive::detail::range_run::clear(range<Char> const & r)
```

AST · строки 178–210

```
180 Вызывает BOOST_ASSERT(r.is_valid())
181 Если (!this->run_.empty())
183   Объявляет — iterator iter = std::lower_bound(this->run_.begin(), this->run_.end(), r, range_compare<Char>());
184   Объявляет — iterator left_iter;
186   Если ((iter != this->run_.begin()) && (left_iter = (iter - 1))->includes(r.first_))
189     Если (left_iter->last_ > r.last_)
191       Объявляет — Char save_last = left_iter->last_;
192       Записывает в left_iter->last_ значение r.first_-1
193       Вызывает this->run_.insert(iter, range<Char>(r.last_+1, save_last))
194       Завершает вызов без значения
196     Иначе
198       Записывает в left_iter->last_ значение r.first_-1
202   Объявляет — iterator i = iter;
203   Цикл — for(; i != this->run_.end() && r.includes(*i); ++i)
204   Если (i != this->run_.end() && i->includes(r.last_))
206     Записывает в i->first_ значение r.last_+1
208   Вызывает this->run_.erase(iter, i)
```

<a id="sym-1770247"></a>

## boost::xpressive::detail::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 214 · function

```
void boost::xpressive::detail::range_run::clear()
```

Передаёт управление this->run_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает this->run_.clear()
```

<a id="sym-1770248"></a>

## boost::xpressive::detail::range_run::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 221 · function

```
range_run<Char>::const_iterator boost::xpressive::detail::range_run::begin() const
```

Возвращает результат this->run_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает this->run_.begin()
```

<a id="sym-1770249"></a>

## boost::xpressive::detail::range_run::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/chset/range_run.ipp, строка 228 · function

```
range_run<Char>::const_iterator boost::xpressive::detail::range_run::end() const
```

Возвращает результат this->run_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает this->run_.end()
```

<a id="sym-1770250"></a>

## boost::fusion::cons_detail::deref_traits_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 73 · function

```
type boost::fusion::cons_detail::deref_traits_impl::call(Iterator const & i)
```

Возвращает результат detail::ref с аргументами i.cons.car. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает detail::ref(i.cons.car)
```

<a id="sym-1770251"></a>

## boost::fusion::cons_detail::next_traits_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 94 · function

```
type boost::fusion::cons_detail::next_traits_impl::call(Iterator const & i)
```

AST · строки 94–97

```
96 Возвращает type(detail::ref(i.cons.cdr))
```

<a id="sym-1770252"></a>

## boost::fusion::cons_detail::begin_traits_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 113 · function

```
type boost::fusion::cons_detail::begin_traits_impl::call(Cons & t)
```

Возвращает результат type с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает type(t)
```

<a id="sym-1770253"></a>

## boost::fusion::cons_detail::end_traits_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 127 · function

```
type boost::fusion::cons_detail::end_traits_impl::call(Cons & t)
```

AST · строки 127–130

```
129 Операция — FUSION_RETURN_DEFAULT_CONSTRUCTED
```

<a id="sym-1770254"></a>

## boost::fusion::cons_iterator::cons_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 195 · function

```
boost::fusion::cons_iterator::cons_iterator(cons_type & cons_)
```

AST · строки 195–196

```
196 Инициализирует — : cons(cons_)
196 Пустое тело функции.
```

<a id="sym-1770255"></a>

## boost::fusion::cons_iterator::cons_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 206 · function

```
boost::fusion::cons_iterator::cons_iterator()
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-1770256"></a>

## boost::fusion::cons_iterator::cons_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 207 · function

```
boost::fusion::cons_iterator::cons_iterator(nil const &)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1770257"></a>

## boost::fusion::cons_iterator::cons_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 215 · function

```
boost::fusion::cons_iterator::cons_iterator()
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1770258"></a>

## boost::fusion::cons_iterator::cons_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 216 · function

```
boost::fusion::cons_iterator::cons_iterator(nil const &)
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1770259"></a>

## boost::fusion::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 233 · function

```
boost::fusion::cons::cons()
```

AST · строки 233–234

```
234 Инициализирует — : car(), cdr()
234 Пустое тело функции.
```

<a id="sym-1770260"></a>

## boost::fusion::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 236 · function

```
boost::fusion::cons::cons(typename call_traits<Car>::param_type car_,typename call_traits<Cdr>::param_type cdr_=Cdr ())
```

AST · строки 236–239

```
239 Инициализирует — : car(car_), cdr(cdr_)
239 Пустое тело функции.
```

<a id="sym-1770261"></a>

## boost::fusion::make_cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 247 · function

```
cons<Car> boost::fusion::make_cons(Car const & car)
```

AST · строки 247–250

```
249 Возвращает cons<Car>(car)
```

<a id="sym-1770262"></a>

## boost::fusion::make_cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/cons.hpp, строка 254 · function

```
cons<Car,Cdr> boost::fusion::make_cons(Car const & car,Cdr const & cdr)
```

AST · строки 254–257

```
256 Возвращает cons<Car, Cdr>(car, cdr)
```

<a id="sym-1770263"></a>

## boost::xpressive::detail::counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/counted_base.hpp, строка 24 · function

```
long boost::xpressive::detail::counted_base::use_count() const
```

AST · строки 24–27

```
26 Возвращает this->count_
```

<a id="sym-1770264"></a>

## boost::xpressive::detail::counted_base::counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/counted_base.hpp, строка 30 · function

```
boost::xpressive::detail::counted_base::counted_base()
```

AST · строки 30–33

```
31 Инициализирует — : count_(0)
32 Пустое тело функции.
```

<a id="sym-1770265"></a>

## boost::xpressive::detail::counted_base::counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/counted_base.hpp, строка 35 · function

```
boost::xpressive::detail::counted_base::counted_base(counted_base<Derived> const &)
```

AST · строки 35–38

```
36 Инициализирует — : count_(0)
37 Пустое тело функции.
```

<a id="sym-1770266"></a>

## boost::xpressive::detail::counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/counted_base.hpp, строка 40 · function

```
counted_base & boost::xpressive::detail::counted_base::operator =(counted_base<Derived> const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 40–43

```
42 Возвращает *this
```

<a id="sym-1770267"></a>

## boost::xpressive::detail::counted_base_access::add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/counted_base.hpp, строка 55 · function

```
void boost::xpressive::detail::counted_base_access::add_ref(counted_base<Derived> const * that)
```

AST · строки 55–58

```
57 Операция — ++that->count_
```

<a id="sym-1770268"></a>

## boost::xpressive::detail::counted_base_access::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/counted_base.hpp, строка 60 · function

```
void boost::xpressive::detail::counted_base_access::release(counted_base<Derived> const * that)
```

AST · строки 60–67

```
62 Вызывает BOOST_ASSERT(0 < that->count_)
63 Если (0 == --that->count_)
65   Вызывает boost::checked_delete(static_cast<Derived const *>(that))
```

<a id="sym-1770269"></a>

## boost::xpressive::detail::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/counted_base.hpp, строка 71 · function

```
void boost::xpressive::detail::intrusive_ptr_add_ref(counted_base<Derived> const * that)
```

AST · строки 71–74

```
73 Вызывает counted_base_access<Derived>::add_ref(that)
```

<a id="sym-1770270"></a>

## boost::xpressive::detail::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/counted_base.hpp, строка 77 · function

```
void boost::xpressive::detail::intrusive_ptr_release(counted_base<Derived> const * that)
```

AST · строки 77–80

```
79 Вызывает counted_base_access<Derived>::release(that)
```

<a id="sym-1770271"></a>

## boost::xpressive::detail::dont_care::dont_care

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/dont_care.hpp, строка 17 · function

```
boost::xpressive::detail::dont_care::dont_care()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1770272"></a>

## boost::xpressive::detail::dont_care::dont_care

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/dont_care.hpp, строка 20 · function

```
boost::xpressive::detail::dont_care::dont_care(T const &)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1770273"></a>

## boost::xpressive::detail::hash_peek_bitset::hash_peek_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 35 · function

```
boost::xpressive::detail::hash_peek_bitset::hash_peek_bitset()
```

AST · строки 35–39

```
36 Инициализирует — : icase_(false) , bset_()
38 Пустое тело функции.
```

<a id="sym-1770274"></a>

## boost::xpressive::detail::hash_peek_bitset::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 41 · function

```
std::size_t boost::xpressive::detail::hash_peek_bitset::count() const
```

Возвращает результат this->bset_.count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает this->bset_.count()
```

<a id="sym-1770275"></a>

## boost::xpressive::detail::hash_peek_bitset::set_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 46 · function

```
void boost::xpressive::detail::hash_peek_bitset::set_all()
```

AST · строки 46–50

```
48 Записывает в this->icase_ значение false
49 Вызывает this->bset_.set()
```

<a id="sym-1770276"></a>

## boost::xpressive::detail::hash_peek_bitset::set_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 53 · function

```
void boost::xpressive::detail::hash_peek_bitset::set_char(char_type ch,bool icase,Traits const & tr)
```

AST · строки 53–60

```
55 Если (this->test_icase_(icase))
57   Записывает в ch значение icase ? tr.translate_nocase(ch) : tr.translate(ch)
58   Вызывает this->bset_.set(tr.hash(ch))
```

<a id="sym-1770277"></a>

## boost::xpressive::detail::hash_peek_bitset::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 63 · function

```
void boost::xpressive::detail::hash_peek_bitset::set_range(char_type from,char_type to,bool no,bool icase,Traits const & tr)
```

AST · строки 63–82

```
65 Объявляет — int_type ifrom = std::char_traits<char_type>::to_int_type(from);
66 Объявляет — int_type ito = std::char_traits<char_type>::to_int_type(to);
67 Вызывает BOOST_ASSERT(ifrom <= ito)
69 Если (no || 256 < (ito - ifrom))
71   Вызывает this->set_all()
73 Иначе
73   Если (this->test_icase_(icase))
75     Цикл — for(int_type i = ifrom; i <= ito; ++i)
77       Объявляет — char_type ch = std::char_traits<char_type>::to_char_type(i);
78       Записывает в ch значение icase ? tr.translate_nocase(ch) : tr.translate(ch)
79       Вызывает this->bset_.set(tr.hash(ch))
```

<a id="sym-1770278"></a>

## boost::xpressive::detail::hash_peek_bitset::set_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 85 · function

```
void boost::xpressive::detail::hash_peek_bitset::set_class(typename Traits::char_class_type char_class,bool no,Traits const & tr)
```

AST · строки 85–103

```
87 Если (1 != sizeof(char_type))
90   Вызывает this->set_all()
92 Иначе
94   Цикл — for(std::size_t i = 0; i <= UCHAR_MAX; ++i)
96     Объявляет — char_type ch = std::char_traits<char_type>::to_char_type(static_cast<int_type>(i));
97     Если (no != tr.isctype(ch, char_class))
99       Вызывает this->bset_.set(i)
```

<a id="sym-1770279"></a>

## boost::xpressive::detail::hash_peek_bitset::set_bitset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 105 · function

```
void boost::xpressive::detail::hash_peek_bitset::set_bitset(hash_peek_bitset<Char> const & that)
```

AST · строки 105–111

```
107 Если (this->test_icase_(that.icase()))
109   Обновляет this->bset_ операцией |= с that.bset_
```

<a id="sym-1770280"></a>

## boost::xpressive::detail::hash_peek_bitset::set_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 113 · function

```
void boost::xpressive::detail::hash_peek_bitset::set_charset(basic_chset_8bit<Char> const & that,bool icase)
```

AST · строки 113–119

```
115 Если (this->test_icase_(icase))
117   Обновляет this->bset_ операцией |= с that.base()
```

<a id="sym-1770281"></a>

## boost::xpressive::detail::hash_peek_bitset::icase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 121 · function

```
bool boost::xpressive::detail::hash_peek_bitset::icase() const
```

AST · строки 121–124

```
123 Возвращает this->icase_
```

<a id="sym-1770282"></a>

## boost::xpressive::detail::hash_peek_bitset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 127 · function

```
bool boost::xpressive::detail::hash_peek_bitset::test(char_type ch,Traits const & tr) const
```

AST · строки 127–131

```
129 Записывает в ch значение this->icase_ ? tr.translate_nocase(ch) : tr.translate(ch)
130 Возвращает this->bset_.test(tr.hash(ch))
```

<a id="sym-1770283"></a>

## boost::xpressive::detail::hash_peek_bitset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 134 · function

```
bool boost::xpressive::detail::hash_peek_bitset::test(char_type ch,Traits const & tr,mpl::false_) const
```

AST · строки 134–138

```
136 Вызывает BOOST_ASSERT(!this->icase_)
137 Возвращает this->bset_.test(tr.hash(tr.translate(ch)))
```

<a id="sym-1770284"></a>

## boost::xpressive::detail::hash_peek_bitset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 141 · function

```
bool boost::xpressive::detail::hash_peek_bitset::test(char_type ch,Traits const & tr,mpl::true_) const
```

AST · строки 141–145

```
143 Вызывает BOOST_ASSERT(this->icase_)
144 Возвращает this->bset_.test(tr.hash(tr.translate_nocase(ch)))
```

<a id="sym-1770285"></a>

## boost::xpressive::detail::hash_peek_bitset::test_icase_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/hash_peek_bitset.hpp, строка 150 · function

```
bool boost::xpressive::detail::hash_peek_bitset::test_icase_(bool icase)
```

AST · строки 150–166

```
152 Объявляет — std::size_t count = this->bset_.count();
154 Если (256 == count)
156   Возвращает false
158 Иначе
158   Если (0 != count && this->icase_ != icase)
160     Вызывает this->set_all()
161     Возвращает false
164 Записывает в this->icase_ значение icase
165 Возвращает true
```

<a id="sym-1770286"></a>

## boost::xpressive::detail::char_literal::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/literals.hpp, строка 32 · prototype

```
boost::xpressive::detail::char_literal::BOOST_STATIC_CONSTANT(boost::intmax_t,value=Ch)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770287"></a>

## boost::xpressive::detail::string_literal::pick

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/literals.hpp, строка 46 · function

```
BOOST_CONSTEXPR char const * boost::xpressive::detail::string_literal::pick(char const * cstr,wchar_t const *)
```

AST · строки 46–49

```
48 Возвращает cstr
```

<a id="sym-1770288"></a>

## boost::xpressive::detail::string_literal::pick

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/literals.hpp, строка 51 · function

```
BOOST_CONSTEXPR char boost::xpressive::detail::string_literal::pick(char ch,wchar_t)
```

AST · строки 51–54

```
53 Возвращает ch
```

<a id="sym-1770289"></a>

## boost::xpressive::detail::string_literal::pick

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/literals.hpp, строка 60 · function

```
BOOST_CONSTEXPR wchar_t const * boost::xpressive::detail::string_literal::pick(char const *,wchar_t const * cstr)
```

AST · строки 60–63

```
62 Возвращает cstr
```

<a id="sym-1770290"></a>

## boost::xpressive::detail::string_literal::pick

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/literals.hpp, строка 65 · function

```
BOOST_CONSTEXPR wchar_t boost::xpressive::detail::string_literal::pick(char,wchar_t ch)
```

AST · строки 65–68

```
67 Возвращает ch
```

<a id="sym-1770291"></a>

## boost::xpressive::detail::save_restore::save_restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/save_restore.hpp, строка 25 · function

```
boost::xpressive::detail::save_restore::save_restore(T & t)
```

AST · строки 25–29

```
26 Инициализирует — : ref(t) , val(t)
28 Пустое тело функции.
```

<a id="sym-1770292"></a>

## boost::xpressive::detail::save_restore::save_restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/save_restore.hpp, строка 31 · function

```
boost::xpressive::detail::save_restore::save_restore(T & t,T const & n)
```

AST · строки 31–36

```
32 Инициализирует — : ref(t) , val(t)
35 Записывает в this->ref значение n
```

<a id="sym-1770293"></a>

## boost::xpressive::detail::save_restore::~save_restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/save_restore.hpp, строка 38 · function

```
boost::xpressive::detail::save_restore::~save_restore()
```

Выполняет присваивание this->ref из this->val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в this->ref значение this->val
```

<a id="sym-1770294"></a>

## boost::xpressive::detail::save_restore::restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/save_restore.hpp, строка 43 · function

```
void boost::xpressive::detail::save_restore::restore()
```

Выполняет присваивание this->ref из this->val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в this->ref значение this->val
```

<a id="sym-1770295"></a>

## boost::xpressive::detail::sequence_stack::allocate_guard_t::~allocate_guard_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 42 · function

```
boost::xpressive::detail::sequence_stack::allocate_guard_t::~allocate_guard_t()
```

AST · строки 42–46

```
44 Если (!this->dismissed)
45   Вызывает sequence_stack::deallocate(this->p, this->i)
```

<a id="sym-1770296"></a>

## boost::xpressive::detail::sequence_stack::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 49 · function

```
T * boost::xpressive::detail::sequence_stack::allocate(std::size_t size,T const & t)
```

AST · строки 49–58

```
51 Объявляет — allocate_guard_t guard = {0, (T *)::operator new(size * sizeof(T)), false};
53 Цикл — for(; guard.i < size; ++guard.i)
54   Операция — ::new((void *)(guard.p + guard.i)) T(t)
55 Записывает в guard.dismissed значение true
57 Возвращает guard.p
```

<a id="sym-1770297"></a>

## boost::xpressive::detail::sequence_stack::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 60 · function

```
void boost::xpressive::detail::sequence_stack::deallocate(T * p,std::size_t i)
```

AST · строки 60–65

```
62 Цикл с условием — while(i-- > 0)
63   Вызывает (p+i)->~T()
64 Вызывает ::operator delete(p)
```

<a id="sym-1770298"></a>

## boost::xpressive::detail::sequence_stack::chunk::chunk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 69 · function

```
boost::xpressive::detail::sequence_stack::chunk::chunk(std::size_t size,T const & t,std::size_t count,chunk * back,chunk * next)
```

AST · строки 69–80

```
70 Инициализирует — : begin_(allocate(size, t)) , curr_(begin_ + count) , end_(begin_ + size) , back_(back) , next_(next)
76 Если (this->back_)
77   Записывает в this->back_->next_ значение this
78 Если (this->next_)
79   Записывает в this->next_->back_ значение this
```

<a id="sym-1770299"></a>

## boost::xpressive::detail::sequence_stack::chunk::~chunk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 82 · function

```
boost::xpressive::detail::sequence_stack::chunk::~chunk()
```

AST · строки 82–85

```
84 Вызывает deallocate(this->begin_, this->size())
```

<a id="sym-1770300"></a>

## boost::xpressive::detail::sequence_stack::chunk::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 87 · function

```
std::size_t boost::xpressive::detail::sequence_stack::chunk::size() const
```

AST · строки 87–90

```
89 Возвращает static_cast<std::size_t>(this->end_ - this->begin_)
```

<a id="sym-1770301"></a>

## boost::xpressive::detail::sequence_stack::chunk::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 96 · prototype

```
chunk & boost::xpressive::detail::sequence_stack::chunk::operator =(chunk const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770302"></a>

## boost::xpressive::detail::sequence_stack::grow_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 106 · function

```
T * boost::xpressive::detail::sequence_stack::grow_(std::size_t count,T const & t)
```

AST · строки 106–147

```
108 Если (this->current_chunk_)
112   Записывает в this->current_chunk_->curr_ значение this->curr_
115   Если (this->current_chunk_->next_ && count <= this->current_chunk_->next_->size())
117     Записывает в this->current_chunk_ значение this->current_chunk_->next_
118     Записывает в this->curr_ значение this->current_chunk_->curr_ = this->current_chunk_->begin_ + count
119     Записывает в this->end_ значение this->current_chunk_->end_
120     Записывает в this->begin_ значение this->current_chunk_->begin_
121     Вызывает std::fill_n(this->begin_, count, t)
122     Возвращает this->begin_
126   Объявляет — std::size_t new_size = (std::max)( count , static_cast<std::size_t>(static_cast<double>(this->current_chunk_->size()) * 1.5) );
132   Записывает в this->current_chunk_ значение new chunk(new_size, t, count, this->current_chunk_, this->current_chunk_->next_)
134 Иначе
137   Объявляет — std::size_t new_size = (std::max)(count, static_cast<std::size_t>(256U));
140   Записывает в this->current_chunk_ значение new chunk(new_size, t, count, 0, 0)
143 Записывает в this->begin_ значение this->current_chunk_->begin_
144 Записывает в this->curr_ значение this->current_chunk_->curr_
145 Записывает в this->end_ значение this->current_chunk_->end_
146 Возвращает this->begin_
```

<a id="sym-1770303"></a>

## boost::xpressive::detail::sequence_stack::unwind_chunk_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 149 · function

```
void boost::xpressive::detail::sequence_stack::unwind_chunk_()
```

AST · строки 149–160

```
152 Записывает в this->current_chunk_->curr_ значение this->begin_
154 Записывает в this->current_chunk_ значение this->current_chunk_->back_
157 Записывает в this->begin_ значение this->current_chunk_->begin_
158 Записывает в this->curr_ значение this->current_chunk_->curr_
159 Записывает в this->end_ значение this->current_chunk_->end_
```

<a id="sym-1770304"></a>

## boost::xpressive::detail::sequence_stack::in_current_chunk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 162 · function

```
bool boost::xpressive::detail::sequence_stack::in_current_chunk(T * ptr) const
```

AST · строки 162–165

```
164 Возвращает !std::less<void*>()(ptr, this->begin_) && std::less<void*>()(ptr, this->end_)
```

<a id="sym-1770305"></a>

## boost::xpressive::detail::sequence_stack::sequence_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 168 · function

```
boost::xpressive::detail::sequence_stack::sequence_stack()
```

AST · строки 168–174

```
169 Инициализирует — : current_chunk_(0) , begin_(0) , curr_(0) , end_(0)
173 Пустое тело функции.
```

<a id="sym-1770306"></a>

## boost::xpressive::detail::sequence_stack::~sequence_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 176 · function

```
boost::xpressive::detail::sequence_stack::~sequence_stack()
```

Передаёт управление this->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает this->clear()
```

<a id="sym-1770307"></a>

## boost::xpressive::detail::sequence_stack::unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 182 · function

```
void boost::xpressive::detail::sequence_stack::unwind()
```

AST · строки 182–195

```
184 Если (this->current_chunk_)
186   Цикл с условием — while(this->current_chunk_->back_)
188     Записывает в this->current_chunk_->curr_ значение this->current_chunk_->begin_
189     Записывает в this->current_chunk_ значение this->current_chunk_->back_
192   Записывает в this->begin_ значение this->curr_ = this->current_chunk_->curr_ = this->current_chunk_->begin_
193   Записывает в this->end_ значение this->current_chunk_->end_
```

<a id="sym-1770308"></a>

## boost::xpressive::detail::sequence_stack::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 197 · function

```
void boost::xpressive::detail::sequence_stack::clear()
```

AST · строки 197–210

```
200 Вызывает this->unwind()
203 Цикл — for(chunk *next; this->current_chunk_; this->current_chunk_ = next)
205   Записывает в next значение this->current_chunk_->next_
206   Операция — delete this->current_chunk_
209 Записывает в this->begin_ значение this->curr_ = this->end_ = 0
```

<a id="sym-1770309"></a>

## boost::xpressive::detail::sequence_stack::push_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 212 · function

```
T * boost::xpressive::detail::sequence_stack::push_sequence(std::size_t count,T const & t)
```

AST · строки 212–229

```
215 Объявляет — std::size_t size_left = static_cast< std::size_t >(this->end_ - this->curr_);
216 Если (size_left < count)
219   Возвращает this->grow_(count, t)
223 Объявляет — T *ptr = this->curr_;
226 Обновляет this->curr_ операцией += с count
228 Возвращает ptr
```

<a id="sym-1770310"></a>

## boost::xpressive::detail::sequence_stack::push_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 231 · function

```
T * boost::xpressive::detail::sequence_stack::push_sequence(std::size_t count,T const & t,fill_t)
```

AST · строки 231–236

```
233 Объявляет — T *ptr = this->push_sequence(count, t);
234 Вызывает std::fill_n(ptr, count, t)
235 Возвращает ptr
```

<a id="sym-1770311"></a>

## boost::xpressive::detail::sequence_stack::unwind_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 238 · function

```
void boost::xpressive::detail::sequence_stack::unwind_to(T * ptr)
```

AST · строки 238–246

```
240 Цикл с условием — while(!this->in_current_chunk(ptr))
243   Вызывает this->unwind_chunk_()
245 Записывает в this->current_chunk_->curr_ значение this->curr_ = ptr
```

<a id="sym-1770312"></a>

## boost::xpressive::detail::sequence_stack::conserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/sequence_stack.hpp, строка 249 · function

```
void boost::xpressive::detail::sequence_stack::conserve()
```

AST · строки 249–259

```
251 Если (this->current_chunk_)
253   Цикл — for(chunk *next; this->current_chunk_->next_; this->current_chunk_->next_ = next)
255     Записывает в next значение this->current_chunk_->next_->next_
256     Операция — delete this->current_chunk_->next_
```

<a id="sym-1770313"></a>

## boost::xpressive::detail::symbols::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 50 · function

```
void boost::xpressive::detail::symbols::load(Map const & map,Trans trans)
```

AST · строки 50–62

```
52 Объявляет — iterator begin = boost::begin(map);
53 Объявляет — iterator end = boost::end(map);
54 Объявляет — node* root_p = this->root.get();
55 Цикл — for(; begin != end; ++begin)
57   Объявляет — key_iterator kbegin = boost::begin(begin->first);
58   Объявляет — key_iterator kend = boost::end(begin->first);
59   Записывает в root_p значение this->insert(root_p, kbegin, kend, &begin->second, trans)
61 Вызывает this->root.reset(root_p)
```

<a id="sym-1770314"></a>

## boost::xpressive::detail::symbols::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 65 · function

```
result_type boost::xpressive::detail::symbols::operator ()(BidiIter & begin,BidiIter end,Trans trans) const
```

AST · строки 65–68

```
67 Возвращает this->search(begin, end, trans, this->root.get())
```

<a id="sym-1770315"></a>

## boost::xpressive::detail::symbols::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 71 · function

```
void boost::xpressive::detail::symbols::peek(Sink const & sink) const
```

AST · строки 71–74

```
73 Вызывает this->peek_(this->root.get(), sink)
```

<a id="sym-1770316"></a>

## boost::xpressive::detail::symbols::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 84 · function

```
boost::xpressive::detail::symbols::node::node(char_type c)
```

AST · строки 84–92

```
85 Инициализирует — : ch(c) , lo(0) , eq(0) , hi(0) #ifdef BOOST_DISABLE_THREADS , tau(0)
92 Пустое тело функции.
```

<a id="sym-1770317"></a>

## boost::xpressive::detail::symbols::node::~node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 94 · function

```
boost::xpressive::detail::symbols::node::~node()
```

AST · строки 94–100

```
96 Операция — delete lo
97 Если (ch)
98   Операция — delete eq
99 Операция — delete hi
```

<a id="sym-1770318"></a>

## boost::xpressive::detail::symbols::node::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 102 · function

```
void boost::xpressive::detail::symbols::node::swap(node & that)
```

AST · строки 102–111

```
104 Вызывает std::swap(ch, that.ch)
105 Вызывает std::swap(lo, that.lo)
106 Вызывает std::swap(eq, that.eq)
107 Вызывает std::swap(hi, that.hi)
108 Ветка препроцессора — #ifdef BOOST_DISABLE_THREADS
109   Вызывает std::swap(tau, that.tau)
```

<a id="sym-1770319"></a>

## boost::xpressive::detail::symbols::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 130 · function

```
node * boost::xpressive::detail::symbols::insert(node * p,key_iterator & begin,key_iterator end,result_type r,Trans trans) const
```

AST · строки 130–165

```
132 Объявляет — char_type c1 = 0;
134 Если (begin != end)
136   Записывает в c1 значение trans(*begin)
139 Если (!p)
141   Записывает в p значение new node(c1)
144 Если (c1 < p->ch)
146   Записывает в p->lo значение this->insert(p->lo, begin, end, r, trans)
148 Иначе
148   Если (c1 == p->ch)
150     Если (0 == c1)
152       Записывает в p->result значение r
154     Иначе
156       Записывает в p->eq значение this->insert(p->eq, ++begin, end, r, trans)
159   Иначе
161     Записывает в p->hi значение this->insert(p->hi, begin, end, r, trans)
164 Возвращает p
```

<a id="sym-1770320"></a>

## boost::xpressive::detail::symbols::cond_rotation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 172 · function

```
bool boost::xpressive::detail::symbols::cond_rotation(bool left,node * const i,node * const j) const
```

AST · строки 172–199

```
175 Если (i == j)
176   Возвращает false
178 Объявляет — node* const k = (left ? i->hi : i->lo);
179 Объявляет — long psi = 2*i->tau - j->tau - (k ? k->tau : 0);
180 Если (psi <= 0)
181   Возвращает false
184 Обновляет j->tau операцией += с -i->tau + (k ? k->tau : 0)
185 Обновляет i->tau операцией += с j->tau - (k ? k->tau : 0)
187 Если (left)
189   Записывает в j->lo значение k
190   Записывает в i->hi значение i
192 Иначе
194   Записывает в j->hi значение k
195   Записывает в i->lo значение i
197 Вызывает (*i).swap(*j)
198 Возвращает true
```

<a id="sym-1770321"></a>

## boost::xpressive::detail::symbols::search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 206 · function

```
result_type boost::xpressive::detail::symbols::search(BidiIter & begin,BidiIter end,Trans trans,node * p) const
```

AST · строки 206–266

```
208 Объявляет — result_type r = 0;
209 Ветка препроцессора — #ifdef BOOST_DISABLE_THREADS
210   Объявляет — node* p2 = p;
211   Объявляет — bool left = false;
213 Объявляет — char_type c1 = (begin != end ? trans(*begin) : 0);
214 Цикл с условием — while(p)
216   Ветка препроцессора — #ifdef BOOST_DISABLE_THREADS
217     Операция — ++p->tau
219   Если (c1 == p->ch)
222     Ветка препроцессора — #ifdef BOOST_DISABLE_THREADS
223       Если (this->cond_rotation(left, p, p2))
224         Записывает в p значение p2
226     Если (0 == p->ch)
229       Записывает в r значение p->result
231     Если (begin == end)
232       Выходит из ближайшего цикла или switch — break;
233     Операция — ++begin
234     Записывает в p значение p->eq
236     Записывает в r значение search(begin,end,trans,p)
237     Если (0 == r)
240       Записывает в r значение search(end,end,trans,p)
241       Если (0 == r)
243         Операция — --begin
246     Выходит из ближайшего цикла или switch — break;
248   Иначе
248     Если (c1 < p->ch)
250       Ветка препроцессора — #ifdef BOOST_DISABLE_THREADS
251         Записывает в left значение true
252         Записывает в p2 значение p
254       Записывает в p значение p->lo
256     Иначе
258       Ветка препроцессора — #ifdef BOOST_DISABLE_THREADS
259         Записывает в left значение false
260         Записывает в p2 значение p
262       Записывает в p значение p->hi
265 Возвращает r
```

<a id="sym-1770322"></a>

## boost::xpressive::detail::symbols::peek_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/symbols.hpp, строка 269 · function

```
void boost::xpressive::detail::symbols::peek_(node const * const & p,Sink const & sink) const
```

AST · строки 269–277

```
271 Если (p)
273   Вызывает sink(p->ch)
274   Вызывает this->peek_(p->lo, sink)
275   Вызывает this->peek_(p->hi, sink)
```

<a id="sym-1770323"></a>

## boost::xpressive::detail::weak_iterator::weak_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 58 · function

```
boost::xpressive::detail::weak_iterator::weak_iterator()
```

AST · строки 58–63

```
59 Инициализирует — : cur_() , iter_() , set_(0)
62 Пустое тело функции.
```

<a id="sym-1770324"></a>

## boost::xpressive::detail::weak_iterator::weak_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 65 · function

```
boost::xpressive::detail::weak_iterator::weak_iterator(base_iterator iter,set_type * set)
```

AST · строки 65–71

```
66 Инициализирует — : cur_() , iter_(iter) , set_(set)
70 Вызывает this->satisfy_()
```

<a id="sym-1770325"></a>

## boost::xpressive::detail::weak_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 76 · function

```
shared_ptr<Derived> const & boost::xpressive::detail::weak_iterator::dereference() const
```

Границы Ctags · строки 76–79

```
78 Возвращает this->cur_
```

<a id="sym-1770326"></a>

## boost::xpressive::detail::weak_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 81 · function

```
void boost::xpressive::detail::weak_iterator::increment()
```

AST · строки 81–85

```
83 Операция — ++this->iter_
84 Вызывает this->satisfy_()
```

<a id="sym-1770327"></a>

## boost::xpressive::detail::weak_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 87 · function

```
bool boost::xpressive::detail::weak_iterator::equal(weak_iterator<Derived> const & that) const
```

Результат определяет оператор == для левого операнда this->iter_ и правого операнда that.iter_.

AST · строки 87–90

```
89 Возвращает this->iter_ == that.iter_
```

<a id="sym-1770328"></a>

## boost::xpressive::detail::weak_iterator::satisfy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 92 · function

```
void boost::xpressive::detail::weak_iterator::satisfy_()
```

AST · строки 92–103

```
94 Цикл с условием — while(this->iter_ != this->set_->end())
96   Записывает в this->cur_ значение this->iter_->lock()
97   Если (this->cur_)
98     Завершает вызов без значения
99   Объявляет — base_iterator tmp = this->iter_++;
100   Вызывает this->set_->erase(tmp)
102 Вызывает this->cur_.reset()
```

<a id="sym-1770329"></a>

## boost::xpressive::detail::filter_self::filter_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 119 · function

```
boost::xpressive::detail::filter_self::filter_self(enable_reference_tracking<Derived> * self)
```

AST · строки 119–122

```
120 Инициализирует — : self_(self)
121 Пустое тело функции.
```

<a id="sym-1770330"></a>

## boost::xpressive::detail::filter_self::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 124 · function

```
bool boost::xpressive::detail::filter_self::operator ()(shared_ptr<Derived> const & that) const
```

AST · строки 124–127

```
126 Возвращает this->self_ != that.get()
```

<a id="sym-1770331"></a>

## boost::xpressive::detail::adl_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 136 · function

```
void boost::xpressive::detail::adl_swap(T & t1,T & t2)
```

Передаёт управление swap с аргументами t1, t2. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает swap(t1, t2)
```

<a id="sym-1770332"></a>

## boost::xpressive::detail::enable_reference_tracking::tracking_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 152 · function

```
void boost::xpressive::detail::enable_reference_tracking::tracking_copy(Derived const & that)
```

AST · строки 152–159

```
154 Если (&this->derived_() != &that)
156   Вызывает this->raw_copy_(that)
157   Вызывает this->tracking_update()
```

<a id="sym-1770333"></a>

## boost::xpressive::detail::enable_reference_tracking::tracking_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 161 · function

```
void boost::xpressive::detail::enable_reference_tracking::tracking_clear()
```

AST · строки 161–164

```
163 Вызывает this->raw_copy_(Derived())
```

<a id="sym-1770334"></a>

## boost::xpressive::detail::enable_reference_tracking::tracking_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 168 · function

```
void boost::xpressive::detail::enable_reference_tracking::tracking_update()
```

AST · строки 168–174

```
171 Вызывает this->update_references_()
173 Вызывает this->update_dependents_()
```

<a id="sym-1770335"></a>

## boost::xpressive::detail::enable_reference_tracking::track_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 176 · function

```
void boost::xpressive::detail::enable_reference_tracking::track_reference(enable_reference_tracking<Derived> & that)
```

AST · строки 176–185

```
180 Вызывает that.purge_stale_deps_()
182 Вызывает this->refs_.insert(that.self_)
184 Вызывает this->refs_.insert(that.refs_.begin(), that.refs_.end())
```

<a id="sym-1770336"></a>

## boost::xpressive::detail::enable_reference_tracking::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 187 · function

```
long boost::xpressive::detail::enable_reference_tracking::use_count() const
```

AST · строки 187–190

```
189 Возвращает this->cnt_
```

<a id="sym-1770337"></a>

## boost::xpressive::detail::enable_reference_tracking::add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 192 · function

```
void boost::xpressive::detail::enable_reference_tracking::add_ref()
```

AST · строки 192–195

```
194 Операция — ++this->cnt_
```

<a id="sym-1770338"></a>

## boost::xpressive::detail::enable_reference_tracking::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 197 · function

```
void boost::xpressive::detail::enable_reference_tracking::release()
```

AST · строки 197–205

```
199 Вызывает BOOST_ASSERT(0 < this->cnt_)
200 Если (0 == --this->cnt_)
202   Вызывает this->refs_.clear()
203   Вызывает this->self_.reset()
```

<a id="sym-1770339"></a>

## boost::xpressive::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 209 · function

```
std::ostream & boost::xpressive::detail::operator <<(std::ostream & sout,enable_reference_tracking<Derived> const & that)
```

Границы Ctags · строки 209–213

```
211 Вызывает that.dump_(sout)
212 Возвращает sout
```

<a id="sym-1770340"></a>

## boost::xpressive::detail::enable_reference_tracking::enable_reference_tracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 219 · function

```
boost::xpressive::detail::enable_reference_tracking::enable_reference_tracking()
```

AST · строки 219–225

```
220 Инициализирует — : refs_() , deps_() , self_() , cnt_(0)
224 Пустое тело функции.
```

<a id="sym-1770341"></a>

## boost::xpressive::detail::enable_reference_tracking::enable_reference_tracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 227 · function

```
boost::xpressive::detail::enable_reference_tracking::enable_reference_tracking(enable_reference_tracking<Derived> const & that)
```

AST с фрагментами · строки 227–234

```
228 Инициализирует — : refs_() , deps_() , self_() , cnt_(0)
233 Вызывает this->operator =(that)
```

<a id="sym-1770342"></a>

## boost::xpressive::detail::enable_reference_tracking::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 236 · function

```
enable_reference_tracking<Derived> & boost::xpressive::detail::enable_reference_tracking::operator =(enable_reference_tracking<Derived> const & that)
```

Границы Ctags · строки 236–240

```
238 Вызывает references_type(that.refs_).swap(this->refs_)
239 Возвращает *this
```

<a id="sym-1770343"></a>

## boost::xpressive::detail::enable_reference_tracking::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 242 · function

```
void boost::xpressive::detail::enable_reference_tracking::swap(enable_reference_tracking<Derived> & that)
```

Передаёт управление this->refs_.swap с аргументами that.refs_. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает this->refs_.swap(that.refs_)
```

<a id="sym-1770344"></a>

## boost::xpressive::detail::enable_reference_tracking::derived_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 250 · function

```
Derived & boost::xpressive::detail::enable_reference_tracking::derived_()
```

Границы Ctags · строки 250–253

```
252 Возвращает *static_cast<Derived *>(this)
```

<a id="sym-1770345"></a>

## boost::xpressive::detail::enable_reference_tracking::raw_copy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 255 · function

```
void boost::xpressive::detail::enable_reference_tracking::raw_copy_(Derived that)
```

AST · строки 255–258

```
257 Вызывает detail::adl_swap(this->derived_(), that)
```

<a id="sym-1770346"></a>

## boost::xpressive::detail::enable_reference_tracking::has_deps_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 260 · function

```
bool boost::xpressive::detail::enable_reference_tracking::has_deps_() const
```

AST · строки 260–263

```
262 Возвращает !this->deps_.empty()
```

<a id="sym-1770347"></a>

## boost::xpressive::detail::enable_reference_tracking::update_references_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 265 · function

```
void boost::xpressive::detail::enable_reference_tracking::update_references_()
```

AST · строки 265–274

```
267 Объявляет — typename references_type::iterator cur = this->refs_.begin();
268 Объявляет — typename references_type::iterator end = this->refs_.end();
269 Цикл — for(; cur != end; ++cur)
272   Вызывает (*cur)->track_dependency_(*this)
```

<a id="sym-1770348"></a>

## boost::xpressive::detail::enable_reference_tracking::update_dependents_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 276 · function

```
void boost::xpressive::detail::enable_reference_tracking::update_dependents_()
```

AST · строки 276–288

```
281 Объявляет — weak_iterator<Derived> cur(this->deps_.begin(), &this->deps_);
282 Объявляет — weak_iterator<Derived> end(this->deps_.end(), &this->deps_);
284 Цикл — for(; cur != end; ++cur)
286   Вызывает (*cur)->track_reference(*this)
```

<a id="sym-1770349"></a>

## boost::xpressive::detail::enable_reference_tracking::track_dependency_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 290 · function

```
void boost::xpressive::detail::enable_reference_tracking::track_dependency_(enable_reference_tracking<Derived> & dep)
```

AST · строки 290–307

```
292 Если (this == &dep)
293   Завершает вызов без значения
296 Вызывает this->deps_.insert(dep.self_)
298 Объявляет — filter_self<Derived> not_self(this);
299 Объявляет — weak_iterator<Derived> begin(dep.deps_.begin(), &dep.deps_);
300 Объявляет — weak_iterator<Derived> end(dep.deps_.end(), &dep.deps_);
303 Вызывает this->deps_.insert( make_filter_iterator(not_self, begin, end) , make_filter_iterator(not_self, end, end) )
```

<a id="sym-1770350"></a>

## boost::xpressive::detail::enable_reference_tracking::purge_stale_deps_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 309 · function

```
void boost::xpressive::detail::enable_reference_tracking::purge_stale_deps_()
```

AST · строки 309–316

```
311 Объявляет — weak_iterator<Derived> cur(this->deps_.begin(), &this->deps_);
312 Объявляет — weak_iterator<Derived> end(this->deps_.end(), &this->deps_);
314 Цикл — for(; cur != end; ++cur)
315   Операция — ;
```

<a id="sym-1770351"></a>

## boost::xpressive::detail::enable_reference_tracking::dump_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 320 · prototype

```
void boost::xpressive::detail::enable_reference_tracking::dump_(std::ostream & sout) const
```

[Разбор связанной реализации](symbols-1771.md#sym-1770354)

<a id="sym-1770352"></a>

## boost::xpressive::detail::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 331 · function

```
void boost::xpressive::detail::intrusive_ptr_add_ref(enable_reference_tracking<Derived> * p)
```

Передаёт управление p->add_ref без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает p->add_ref()
```

<a id="sym-1770353"></a>

## boost::xpressive::detail::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 337 · function

```
void boost::xpressive::detail::intrusive_ptr_release(enable_reference_tracking<Derived> * p)
```

Передаёт управление p->release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает p->release()
```

<a id="sym-1770354"></a>

## boost::xpressive::detail::enable_reference_tracking::dump_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 348 · function

```
void boost::xpressive::detail::enable_reference_tracking::dump_(std::ostream & sout) const
```

AST · строки 348–371

```
350 Объявляет — shared_ptr<Derived> this_ = this->self_;
351 Операция — sout << "0x" << (void*)this << " cnt=" << this_.use_count()-1 << " refs={"
352 Объявляет — typename references_type::const_iterator cur1 = this->refs_.begin();
353 Объявляет — typename references_type::const_iterator end1 = this->refs_.end();
354 Цикл — for(; cur1 != end1; ++cur1)
356   Операция — sout << "0x" << (void*)&**cur1 << ','
358 Операция — sout << "} deps={"
359 Объявляет — typename dependents_type::const_iterator cur2 = this->deps_.begin();
360 Объявляет — typename dependents_type::const_iterator end2 = this->deps_.end();
361 Цикл — for(; cur2 != end2; ++cur2)
364   Объявляет — shared_ptr<Derived> dep = cur2->lock();
365   Если (dep.get())
367     Операция — sout << "0x" << (void*)&*dep << ','
370 Операция — sout << '}'
```

<a id="sym-1770355"></a>

## boost::xpressive::detail::tracking_ptr::tracking_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 386 · function

```
boost::xpressive::detail::tracking_ptr::tracking_ptr()
```

AST · строки 386–389

```
387 Инициализирует — : impl_()
388 Пустое тело функции.
```

<a id="sym-1770356"></a>

## boost::xpressive::detail::tracking_ptr::tracking_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 391 · function

```
boost::xpressive::detail::tracking_ptr::tracking_ptr(tracking_ptr<element_type> const & that)
```

AST с фрагментами · строки 391–395

```
392 Инициализирует — : impl_()
394 Вызывает this->operator =(that)
```

<a id="sym-1770357"></a>

## boost::xpressive::detail::tracking_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 397 · function

```
tracking_ptr<element_type> & boost::xpressive::detail::tracking_ptr::operator =(tracking_ptr<element_type> const & that)
```

Границы Ctags · строки 397–421

```
401 Если (this != &that)
403   Если (that)
405     Если (that.has_deps_() || this->has_deps_())
407       Вызывает this->fork_()
408       Вызывает this->impl_->tracking_copy(*that)
410     Иначе
412       Записывает в this->impl_ значение that.impl_
415   Иначе
415     Если (*this)
417       Вызывает this->impl_->tracking_clear()
420 Возвращает *this
```

<a id="sym-1770358"></a>

## boost::xpressive::detail::tracking_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 424 · function

```
void boost::xpressive::detail::tracking_ptr::swap(tracking_ptr<element_type> & that)
```

Передаёт управление this->impl_.swap с аргументами that.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 424–427

```
426 Вызывает this->impl_.swap(that.impl_)
```

<a id="sym-1770359"></a>

## boost::xpressive::detail::tracking_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 430 · function

```
shared_ptr<element_type> const & boost::xpressive::detail::tracking_ptr::get() const
```

Границы Ctags · строки 430–437

```
432 Если (intrusive_ptr<element_type> impl = this->fork_())
434   Вызывает this->impl_->tracking_copy(*impl)
436 Возвращает this->impl_->self_
```

<a id="sym-1770360"></a>

## boost::xpressive::detail::tracking_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 442 · function

```
boost::xpressive::detail::tracking_ptr::operator bool() const
```

Границы Ctags · строки 442–445

```
444 Возвращает this->impl_
```

<a id="sym-1770361"></a>

## boost::xpressive::detail::tracking_ptr::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 451 · function

```
boost::xpressive::detail::tracking_ptr::operator unspecified_bool_type() const
```

Границы Ctags · строки 451–454

```
453 Возвращает this->impl_ ? &tracking_ptr::impl_ : 0
```

<a id="sym-1770362"></a>

## boost::xpressive::detail::tracking_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 458 · function

```
bool boost::xpressive::detail::tracking_ptr::operator !() const
```

Возвращает результат применения оператора ! к this->impl_.

AST · строки 458–461

```
460 Возвращает !this->impl_
```

<a id="sym-1770363"></a>

## boost::xpressive::detail::tracking_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 464 · function

```
element_type const * boost::xpressive::detail::tracking_ptr::operator ->() const
```

Возвращает результат get_pointer с аргументами this->impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает get_pointer(this->impl_)
```

<a id="sym-1770364"></a>

## boost::xpressive::detail::tracking_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 470 · function

```
element_type const & boost::xpressive::detail::tracking_ptr::operator *() const
```

Границы Ctags · строки 470–473

```
472 Возвращает *this->impl_
```

<a id="sym-1770365"></a>

## boost::xpressive::detail::tracking_ptr::fork_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 478 · function

```
intrusive_ptr<element_type> boost::xpressive::detail::tracking_ptr::fork_() const
```

AST · строки 478–489

```
480 Объявляет — intrusive_ptr<element_type> impl;
481 Если (!this->impl_ || 1 != this->impl_->use_count())
483   Записывает в impl значение this->impl_
484   Вызывает BOOST_ASSERT(!this->has_deps_())
485   Объявляет — shared_ptr<element_type> simpl(new element_type);
486   Записывает в this->impl_ значение get_pointer(simpl->self_ = simpl)
488 Возвращает impl
```

<a id="sym-1770366"></a>

## boost::xpressive::detail::tracking_ptr::has_deps_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/tracking_ptr.hpp, строка 492 · function

```
bool boost::xpressive::detail::tracking_ptr::has_deps_() const
```

AST · строки 492–495

```
494 Возвращает this->impl_ && this->impl_->has_deps_()
```

<a id="sym-1770367"></a>

## boost::xpressive::detail::char_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 34 · function

```
ToChar boost::xpressive::detail::char_cast(FromChar from,Traits const &,typename enable_if<is_same<ToChar,FromChar>>::type * =0)
```

AST · строки 34–37

```
36 Возвращает from
```

<a id="sym-1770368"></a>

## boost::xpressive::detail::char_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 41 · function

```
ToChar boost::xpressive::detail::char_cast(FromChar from,Traits const & tr,typename disable_if<is_same<ToChar,FromChar>>::type * =0)
```

AST · строки 41–45

```
43 Вызывает BOOST_MPL_ASSERT((is_same<FromChar, char>))
44 Возвращает tr.widen(from)
```

<a id="sym-1770369"></a>

## boost::xpressive::detail::widen_fun::widen_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 54 · function

```
boost::xpressive::detail::widen_fun::widen_fun(Traits const & tr)
```

AST · строки 54–56

```
55 Инициализирует — : traits_(tr)
56 Пустое тело функции.
```

<a id="sym-1770370"></a>

## boost::xpressive::detail::widen_fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 58 · function

```
result_type boost::xpressive::detail::widen_fun::operator ()(char ch) const
```

Возвращает результат this->traits_.widen с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает this->traits_.widen(ch)
```

<a id="sym-1770371"></a>

## boost::xpressive::detail::string_cast_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 80 · function

```
result_type boost::xpressive::detail::string_cast_::operator ()(From const & from,Traits const & tr) const
```

AST · строки 80–88

```
82 Объявляет — widen_fun<Traits> widen(tr);
83 Объявляет — To to( boost::make_transform_iterator(detail::data_begin(from), widen) , boost::make_transform_iterator(detail::data_end(from), widen) );
87 Возвращает to
```

<a id="sym-1770372"></a>

## boost::xpressive::detail::string_cast_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 96 · function

```
result_type boost::xpressive::detail::string_cast_::operator ()(From const & from,Traits const &) const
```

AST · строки 96–100

```
98 Объявляет — To to(detail::data_begin(from), detail::data_end(from));
99 Возвращает to
```

<a id="sym-1770373"></a>

## boost::xpressive::detail::string_cast_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 108 · function

```
result_type boost::xpressive::detail::string_cast_::operator ()(From const & from,Traits const &) const
```

AST · строки 108–111

```
110 Возвращает from
```

<a id="sym-1770374"></a>

## boost::xpressive::detail::string_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 119 · function

```
string_cast_<To,From>::result_type boost::xpressive::detail::string_cast(From const & from,Traits const & tr)
```

AST · строки 119–122

```
121 Возвращает string_cast_<To, From>()(from, tr)
```

<a id="sym-1770375"></a>

## boost::xpressive::detail::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 128 · function

```
Char boost::xpressive::detail::translate(Char ch,Traits const & tr,mpl::false_)
```

Возвращает результат tr.translate с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает tr.translate(ch)
```

<a id="sym-1770376"></a>

## boost::xpressive::detail::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/traits_utils.hpp, строка 134 · function

```
Char boost::xpressive::detail::translate(Char ch,Traits const & tr,mpl::true_)
```

Возвращает результат tr.translate_nocase с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает tr.translate_nocase(ch)
```

<a id="sym-1770377"></a>

## boost::xpressive::detail::is_unknown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 24 · prototype

```
bool boost::xpressive::detail::is_unknown(width const & that)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770383)

<a id="sym-1770378"></a>

## boost::xpressive::detail::width::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 30 · function

```
boost::xpressive::detail::width::width(std::size_t val=0)
```

AST · строки 30–33

```
31 Инициализирует — : value_(val)
32 Пустое тело функции.
```

<a id="sym-1770379"></a>

## boost::xpressive::detail::width::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 35 · function

```
bool boost::xpressive::detail::width::operator !() const
```

Возвращает результат применения оператора ! к this->value_.

AST · строки 35–38

```
37 Возвращает !this->value_
```

<a id="sym-1770380"></a>

## boost::xpressive::detail::width::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 40 · function

```
width & boost::xpressive::detail::width::operator +=(width const & that)
```

Границы Ctags · строки 40–47

```
42 Записывает в this->value_ значение !is_unknown(*this) && !is_unknown(that) ? this->value_ + that.value_ : unknown_width()
46 Возвращает *this
```

<a id="sym-1770381"></a>

## boost::xpressive::detail::width::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 49 · function

```
width & boost::xpressive::detail::width::operator |=(width const & that)
```

Границы Ctags · строки 49–56

```
51 Записывает в this->value_ значение this->value_ == that.value_ ? this->value_ : unknown_width()
55 Возвращает *this
```

<a id="sym-1770382"></a>

## boost::xpressive::detail::width::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 58 · function

```
std::size_t boost::xpressive::detail::width::value() const
```

AST · строки 58–61

```
60 Возвращает this->value_
```

<a id="sym-1770383"></a>

## boost::xpressive::detail::is_unknown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 67 · function

```
bool boost::xpressive::detail::is_unknown(width const & that)
```

AST · строки 67–70

```
69 Возвращает unknown_width::value == that.value()
```

<a id="sym-1770384"></a>

## boost::xpressive::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 72 · function

```
bool boost::xpressive::detail::operator ==(width const & left,width const & right)
```

AST · строки 72–75

```
74 Возвращает left.value() == right.value()
```

<a id="sym-1770385"></a>

## boost::xpressive::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 77 · function

```
bool boost::xpressive::detail::operator !=(width const & left,width const & right)
```

AST · строки 77–80

```
79 Возвращает left.value() != right.value()
```

<a id="sym-1770386"></a>

## boost::xpressive::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 82 · function

```
width boost::xpressive::detail::operator +(width left,width const & right)
```

AST · строки 82–85

```
84 Возвращает left += right
```

<a id="sym-1770387"></a>

## boost::xpressive::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/detail/utility/width.hpp, строка 87 · function

```
width boost::xpressive::detail::operator |(width left,width const & right)
```

AST · строки 87–90

```
89 Возвращает left |= right
```

<a id="sym-1770388"></a>

## boost::xpressive::detail::type_info_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 75 · function

```
bool boost::xpressive::detail::type_info_less::operator ()(std::type_info const * left,std::type_info const * right) const
```

AST · строки 75–78

```
77 Возвращает 0 != left->before(*right)
```

<a id="sym-1770389"></a>

## boost::xpressive::detail::char_overflow_handler_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 105 · function

```
void boost::xpressive::detail::char_overflow_handler_::operator ()(numeric::range_check_result result) const
```

AST · строки 105–116

```
107 Если (numeric::cInRange != result)
109   Вызывает BOOST_THROW_EXCEPTION( regex_error( regex_constants::error_escape , "character escape too large to fit in target character type" ) )
```

<a id="sym-1770390"></a>

## boost::xpressive::detail::case_converting_iterator::case_converting_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 137 · function

```
boost::xpressive::detail::case_converting_iterator::case_converting_iterator(OutputIterator const & out,traits<Char> const * tr)
```

AST · строки 137–142

```
138 Инициализирует — : out_(out) , traits_(tr) , next_(op_none) , rest_(op_none)
142 Пустое тело функции.
```

<a id="sym-1770391"></a>

## boost::xpressive::detail::case_converting_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 144 · function

```
OutputIterator boost::xpressive::detail::case_converting_iterator::base() const
```

AST · строки 144–147

```
146 Возвращает this->out_
```

<a id="sym-1770392"></a>

## boost::xpressive::detail::case_converting_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 149 · function

```
case_converting_iterator & boost::xpressive::detail::case_converting_iterator::operator ++()
```

Границы Ctags · строки 149–154

```
151 Операция — ++this->out_
152 Записывает в this->next_ значение op_none
153 Возвращает *this
```

<a id="sym-1770393"></a>

## boost::xpressive::detail::case_converting_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 156 · function

```
case_converting_iterator boost::xpressive::detail::case_converting_iterator::operator ++(int)
```

AST · строки 156–161

```
158 Объявляет — case_converting_iterator tmp(*this);
159 Операция — ++*this
160 Возвращает tmp
```

<a id="sym-1770394"></a>

## boost::xpressive::detail::case_converting_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 163 · function

```
case_converting_iterator & boost::xpressive::detail::case_converting_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 163–166

```
165 Возвращает *this
```

<a id="sym-1770395"></a>

## boost::xpressive::detail::set_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 168 · function

```
bool boost::xpressive::detail::set_transform(case_converting_iterator & iter,transform_op trans,transform_scope scope)
```

AST · строки 168–176

```
170 Вызывает BOOST_ASSERT(scope == scope_next || scope == scope_rest)
171 Если (scope == scope_next)
172   Записывает в iter.next_ значение trans
173 Иначе
174   Записывает в iter.rest_ значение trans
175 Возвращает true
```

<a id="sym-1770396"></a>

## boost::xpressive::detail::case_converting_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 178 · function

```
case_converting_iterator & boost::xpressive::detail::case_converting_iterator::operator =(Char ch)
```

Границы Ctags · строки 178–195

```
180 Выбор ветви — switch(this->next_ ? this->next_ : this->rest_)
182   Ветка op_lower
183     Записывает в ch значение this->traits_->tolower(ch)
184     Выходит из ближайшего цикла или switch — break;
186   Ветка op_upper
187     Записывает в ch значение this->traits_->toupper(ch)
188     Выходит из ближайшего цикла или switch — break;
190   Ветка default
190     Операция — ;
193 Записывает в *this->out_ значение ch
194 Возвращает *this
```

<a id="sym-1770397"></a>

## boost::xpressive::detail::set_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 204 · function

```
bool boost::xpressive::detail::set_transform(Iterator &,transform_op,transform_scope)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–207

```
206 Возвращает false
```

<a id="sym-1770398"></a>

## boost::xpressive::detail::noop_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 221 · function

```
noop_output_iterator & boost::xpressive::detail::noop_output_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 221–224

```
223 Возвращает *this
```

<a id="sym-1770399"></a>

## boost::xpressive::detail::noop_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 226 · function

```
noop_output_iterator & boost::xpressive::detail::noop_output_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 226–229

```
228 Возвращает *this
```

<a id="sym-1770400"></a>

## boost::xpressive::detail::noop_output_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 231 · function

```
noop_output_iterator & boost::xpressive::detail::noop_output_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 231–234

```
233 Возвращает *this
```

<a id="sym-1770401"></a>

## boost::xpressive::detail::noop_output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 236 · function

```
noop_output_iterator & boost::xpressive::detail::noop_output_iterator::operator =(Char const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 236–239

```
238 Возвращает *this
```

<a id="sym-1770402"></a>

## boost::xpressive::detail::any_type::any_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 242 · prototype

```
boost::xpressive::detail::any_type::any_type(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770403"></a>

## boost::xpressive::detail::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 248 · prototype

```
no_type boost::xpressive::detail::check_is_formatter(unary_type,binary_type,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770404"></a>

## boost::xpressive::detail::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 251 · prototype

```
unary_type boost::xpressive::detail::check_is_formatter(T const &,binary_type,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770405"></a>

## boost::xpressive::detail::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 254 · prototype

```
binary_type boost::xpressive::detail::check_is_formatter(unary_type,T const &,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770406"></a>

## boost::xpressive::detail::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 257 · prototype

```
binary_type boost::xpressive::detail::check_is_formatter(T const &,U const &,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770407"></a>

## boost::xpressive::detail::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 260 · prototype

```
ternary_type boost::xpressive::detail::check_is_formatter(unary_type,binary_type,T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770408"></a>

## boost::xpressive::detail::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 263 · prototype

```
ternary_type boost::xpressive::detail::check_is_formatter(T const &,binary_type,U const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770409"></a>

## boost::xpressive::detail::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 266 · prototype

```
ternary_type boost::xpressive::detail::check_is_formatter(unary_type,T const &,U const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770410"></a>

## boost::xpressive::detail::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 269 · prototype

```
ternary_type boost::xpressive::detail::check_is_formatter(T const &,U const &,V const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770411"></a>

## boost::xpressive::detail::unary_binary_ternary::operator unary_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 276 · prototype

```
boost::xpressive::detail::unary_binary_ternary::operator unary_fun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1770412"></a>

## boost::xpressive::detail::unary_binary_ternary::operator binary_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 277 · prototype

```
boost::xpressive::detail::unary_binary_ternary::operator binary_fun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1770413"></a>

## boost::xpressive::detail::unary_binary_ternary::operator ternary_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 278 · prototype

```
boost::xpressive::detail::unary_binary_ternary::operator ternary_fun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1770414"></a>

## boost::xpressive::detail::formatter_wrapper::formatter_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 286 · prototype

```
boost::xpressive::detail::formatter_wrapper::formatter_wrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1770415"></a>

## boost::xpressive::detail::formatter_wrapper::operator Formatter*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 293 · prototype

```
boost::xpressive::detail::formatter_wrapper::operator Formatter*()
```

Реализация для этой записи пока не установлена.

<a id="sym-1770416"></a>

## boost::xpressive::detail::formatter_wrapper::operator Formatter*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 300 · prototype

```
boost::xpressive::detail::formatter_wrapper::operator Formatter*()
```

Реализация для этой записи пока не установлена.

<a id="sym-1770417"></a>

## boost::xpressive::detail::formatter_arity::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 309 · prototype

```
boost::xpressive::detail::formatter_arity::BOOST_STATIC_CONSTANT(std::size_t,value=sizeof (check_is_formatter (formatter (what),formatter (what,out),formatter (what,out,regex_constants::format_default)))-1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770418"></a>

## boost::xpressive::detail::as_callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 341 · function

```
mpl::if_<is_function<T>,T *,T const &>::type boost::xpressive::detail::as_callable(T const & t)
```

AST · строки 341–344

```
343 Возвращает t
```

<a id="sym-1770419"></a>

## boost::xpressive::match_results::match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 387 · function

```
boost::xpressive::match_results::match_results()
```

AST · строки 387–399

```
388 Инициализирует — : regex_id_(0) , sub_matches_() , base_() , prefix_() , suffix_() , nested_results_() , extras_ptr_() , traits_() , args_() , named_marks_()
398 Пустое тело функции.
```

<a id="sym-1770420"></a>

## boost::xpressive::match_results::match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 411 · function

```
boost::xpressive::match_results::match_results(match_results<BidiIter> const & that)
```

AST · строки 411–437

```
412 Инициализирует — : regex_id_(that.regex_id_) , sub_matches_() , base_() , prefix_() , suffix_() , nested_results_() , extras_ptr_() , traits_() , args_(that.args_) , named_marks_(that.named_marks_)
423 Если (that)
425   Объявляет — extras_type &extras = this->get_extras_();
426   Объявляет — std::size_t size = that.sub_matches_.size();
427   Объявляет — detail::sub_match_impl<BidiIter> *sub_matches = extras.sub_match_stack_.push_sequence(size, detail::sub_match_impl<BidiIter>(*that.base_), detail::fill);
428   Вызывает detail::core_access<BidiIter>::init_sub_match_vector(this->sub_matches_, sub_matches, size, that.sub_matches_)
430   Записывает в this->base_ значение that.base_
431   Записывает в this->prefix_ значение that.prefix_
432   Записывает в this->suffix_ значение that.suffix_
434   Записывает в this->nested_results_ значение that.nested_results_
435   Записывает в this->traits_ значение that.traits_
```

<a id="sym-1770421"></a>

## boost::xpressive::match_results::~match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 439 · function

```
boost::xpressive::match_results::~match_results()
```

AST · строки 439–441

```
440 Пустое тело функции.
```

<a id="sym-1770422"></a>

## boost::xpressive::match_results::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 453 · function

```
match_results<BidiIter> & boost::xpressive::match_results::operator =(match_results<BidiIter> const & that)
```

Границы Ctags · строки 453–457

```
455 Вызывает match_results<BidiIter>(that).swap(*this)
456 Возвращает *this
```

<a id="sym-1770423"></a>

## boost::xpressive::match_results::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 462 · function

```
size_type boost::xpressive::match_results::size() const
```

Возвращает результат this->sub_matches_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает this->sub_matches_.size()
```

<a id="sym-1770424"></a>

## boost::xpressive::match_results::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 469 · function

```
bool boost::xpressive::match_results::empty() const
```

AST · строки 469–472

```
471 Возвращает 0 == this->size()
```

<a id="sym-1770425"></a>

## boost::xpressive::match_results::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 476 · function

```
difference_type boost::xpressive::match_results::length(size_type sub=0) const
```

AST · строки 476–479

```
478 Возвращает this->sub_matches_[ sub ].length()
```

<a id="sym-1770426"></a>

## boost::xpressive::match_results::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 484 · function

```
difference_type boost::xpressive::match_results::position(size_type sub=0) const
```

AST · строки 484–487

```
486 Возвращает this->sub_matches_[ sub ].matched ? std::distance(*this->base_, this->sub_matches_[ sub ].first) : -1
```

<a id="sym-1770427"></a>

## boost::xpressive::match_results::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 491 · function

```
string_type boost::xpressive::match_results::str(size_type sub=0) const
```

AST · строки 491–494

```
493 Возвращает this->sub_matches_[ sub ].str()
```

<a id="sym-1770428"></a>

## boost::xpressive::match_results::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 502 · function

```
const_reference boost::xpressive::match_results::operator [](Sub const & sub) const
```

Возвращает результат this->at_ с аргументами sub. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает this->at_(sub)
```

<a id="sym-1770429"></a>

## boost::xpressive::match_results::prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 511 · function

```
const_reference boost::xpressive::match_results::prefix() const
```

AST · строки 511–514

```
513 Возвращает this->prefix_ ? *this->prefix_ : this->sub_matches_[this->sub_matches_.size()]
```

<a id="sym-1770430"></a>

## boost::xpressive::match_results::suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 520 · function

```
const_reference boost::xpressive::match_results::suffix() const
```

AST · строки 520–523

```
522 Возвращает this->suffix_ ? *this->suffix_ : this->sub_matches_[this->sub_matches_.size()]
```

<a id="sym-1770431"></a>

## boost::xpressive::match_results::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 528 · function

```
const_iterator boost::xpressive::match_results::begin() const
```

Возвращает результат this->sub_matches_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает this->sub_matches_.begin()
```

<a id="sym-1770432"></a>

## boost::xpressive::match_results::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 536 · function

```
const_iterator boost::xpressive::match_results::end() const
```

Возвращает результат this->sub_matches_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает this->sub_matches_.end()
```

<a id="sym-1770433"></a>

## boost::xpressive::match_results::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 543 · function

```
boost::xpressive::match_results::operator bool_type() const
```

Границы Ctags · строки 543–546

```
545 Возвращает (!this->empty() && this->sub_matches_[ 0 ].matched) ? &dummy::i_ : 0
```

<a id="sym-1770434"></a>

## boost::xpressive::match_results::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 550 · function

```
bool boost::xpressive::match_results::operator !() const
```

AST · строки 550–553

```
552 Возвращает this->empty() || !this->sub_matches_[ 0 ].matched
```

<a id="sym-1770435"></a>

## boost::xpressive::match_results::regex_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 557 · function

```
regex_id_type boost::xpressive::match_results::regex_id() const
```

AST · строки 557–560

```
559 Возвращает this->regex_id_
```

<a id="sym-1770436"></a>

## boost::xpressive::match_results::nested_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 564 · function

```
nested_results_type const & boost::xpressive::match_results::nested_results() const
```

Границы Ctags · строки 564–567

```
566 Возвращает this->nested_results_
```

<a id="sym-1770437"></a>

## boost::xpressive::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 586 · function

```
OutputIterator boost::xpressive::match_results::format(OutputIterator out,Format const & fmt,regex_constants::match_flag_type flags=regex_constants::format_default,typename disable_if<detail::is_char_ptr<Format>>::type * =0) const
```

AST · строки 586–604

```
595 Операция — typedef typename detail::formatter_arity< Format , match_results<BidiIter> , OutputIterator >::type arity;
603 Возвращает this->format_(out, fmt, flags, arity())
```

<a id="sym-1770438"></a>

## boost::xpressive::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 609 · function

```
OutputIterator boost::xpressive::match_results::format(OutputIterator out,char_type const * fmt,regex_constants::match_flag_type flags=regex_constants::format_default) const
```

AST · строки 609–617

```
616 Возвращает this->format_(out, boost::as_literal(fmt), flags, mpl::size_t<0>())
```

<a id="sym-1770439"></a>

## boost::xpressive::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 637 · function

```
string_type boost::xpressive::match_results::format(Format const & fmt,regex_constants::match_flag_type flags=regex_constants::format_default,typename disable_if<detail::is_char_ptr<Format>>::type * =0) const
```

AST · строки 637–647

```
644 Объявляет — string_type result;
645 Вызывает this->format(std::back_inserter(result), fmt, flags)
646 Возвращает result
```

<a id="sym-1770440"></a>

## boost::xpressive::match_results::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 651 · function

```
string_type boost::xpressive::match_results::format(char_type const * fmt,regex_constants::match_flag_type flags=regex_constants::format_default) const
```

AST · строки 651–660

```
657 Объявляет — string_type result;
658 Вызывает this->format(std::back_inserter(result), fmt, flags)
659 Возвращает result
```

<a id="sym-1770441"></a>

## boost::xpressive::match_results::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 667 · function

```
void boost::xpressive::match_results::swap(match_results<BidiIter> & that)
```

AST · строки 667–679

```
669 Объявляет — using std::swap;
670 Вызывает swap(this->regex_id_, that.regex_id_)
671 Вызывает this->sub_matches_.swap(that.sub_matches_)
672 Вызывает this->base_.swap(that.base_)
673 Вызывает this->prefix_.swap(that.prefix_)
674 Вызывает this->suffix_.swap(that.suffix_)
675 Вызывает this->nested_results_.swap(that.nested_results_)
676 Вызывает this->extras_ptr_.swap(that.extras_ptr_)
677 Вызывает this->traits_.swap(that.traits_)
678 Вызывает this->args_.swap(that.args_)
```

<a id="sym-1770442"></a>

## boost::xpressive::match_results::let

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 684 · function

```
match_results<BidiIter> & boost::xpressive::match_results::let(Arg const & arg)
```

Границы Ctags · строки 684–694

```
686 Операция — typedef typename proto::result_of::left<Arg>::type left_type;
687 Операция — typedef typename proto::result_of::right<Arg>::type right_type;
688 Операция — typedef typename proto::result_of::value<left_type>::type arg_left_type;
689 Операция — typedef typename proto::result_of::value<right_type>::type arg_right_type;
690 Вызывает BOOST_MPL_ASSERT((proto::matches<Arg, detail::ActionArgBinding>))
691 Вызывает BOOST_MPL_ASSERT((is_same<typename arg_left_type::type, arg_right_type>))
692 Записывает в this->args_[&typeid(proto::value(proto::left(arg)))] значение &proto::value(proto::right(arg))
693 Возвращает *this
```

<a id="sym-1770443"></a>

## boost::xpressive::match_results::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 698 · function

```
match_results<BidiIter> const & boost::xpressive::match_results::operator ()(regex_id_type regex_id,size_type index=0) const
```

Границы Ctags · строки 698–710

```
701 Объявляет — static match_results<BidiIter> const s_null;
703 Объявляет — regex_id_filter_predicate<BidiIter> pred(regex_id);
704 Объявляет — typename nested_results_type::const_iterator begin = this->nested_results_.begin() , end = this->nested_results_.end() , cur = detail::find_nth_if(begin, end, index, pred);
709 Возвращает (cur == end) ? s_null : *cur
```

<a id="sym-1770444"></a>

## boost::xpressive::match_results::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 714 · function

```
match_results<BidiIter> const & boost::xpressive::match_results::operator ()(basic_regex<BidiIter> const & rex,std::size_t index=0) const
```

Границы Ctags · строки 714–717

```
716 Возвращает (*this)(rex.regex_id(), index)
```

<a id="sym-1770445"></a>

## boost::xpressive::match_results::init_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 726 · function

```
void boost::xpressive::match_results::init_(regex_id_type regex_id,intrusive_ptr<detail::traits<char_type> const> const & tr,detail::sub_match_impl<BidiIter> * sub_matches,size_type size,std::vector<detail::named_mark<char_type>> const & named_marks)
```

AST · строки 726–739

```
735 Записывает в this->traits_ значение tr
736 Записывает в this->regex_id_ значение regex_id
737 Записывает в this->named_marks_ значение named_marks
738 Вызывает detail::core_access<BidiIter>::init_sub_match_vector(this->sub_matches_, sub_matches, size)
```

<a id="sym-1770446"></a>

## boost::xpressive::match_results::get_extras_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 743 · function

```
extras_type & boost::xpressive::match_results::get_extras_()
```

Границы Ctags · строки 743–751

```
745 Если (!this->extras_ptr_)
747   Записывает в this->extras_ptr_ значение new extras_type
750 Возвращает *this->extras_ptr_
```

<a id="sym-1770447"></a>

## boost::xpressive::match_results::set_prefix_suffix_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 755 · function

```
void boost::xpressive::match_results::set_prefix_suffix_(BidiIter begin,BidiIter end)
```

AST · строки 755–767

```
757 Записывает в this->base_ значение begin
758 Записывает в this->prefix_ значение sub_match<BidiIter>(begin, this->sub_matches_[ 0 ].first, begin != this->sub_matches_[ 0 ].first)
759 Записывает в this->suffix_ значение sub_match<BidiIter>(this->sub_matches_[ 0 ].second, end, this->sub_matches_[ 0 ].second != end)
761 Объявляет — typename nested_results_type::iterator ibegin = this->nested_results_.begin();
762 Объявляет — typename nested_results_type::iterator iend = this->nested_results_.end();
763 Цикл — for( ; ibegin != iend; ++ibegin )
765   Вызывает ibegin->set_prefix_suffix_(begin, end)
```

<a id="sym-1770448"></a>

## boost::xpressive::match_results::reset_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 771 · function

```
void boost::xpressive::match_results::reset_()
```

AST · строки 771–774

```
773 Вызывает detail::core_access<BidiIter>::init_sub_match_vector(this->sub_matches_, 0, 0)
```

<a id="sym-1770449"></a>

## boost::xpressive::match_results::set_base_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 778 · function

```
void boost::xpressive::match_results::set_base_(BidiIter base)
```

AST · строки 778–788

```
780 Записывает в this->base_ значение base
782 Объявляет — typename nested_results_type::iterator ibegin = this->nested_results_.begin();
783 Объявляет — typename nested_results_type::iterator iend = this->nested_results_.end();
784 Цикл — for( ; ibegin != iend; ++ibegin )
786   Вызывает ibegin->set_base_(base)
```

<a id="sym-1770450"></a>

## boost::xpressive::match_results::at_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 792 · function

```
const_reference boost::xpressive::match_results::at_(size_type sub) const
```

AST · строки 792–795

```
794 Возвращает this->sub_matches_[ sub ]
```

<a id="sym-1770451"></a>

## boost::xpressive::match_results::at_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 799 · function

```
const_reference boost::xpressive::match_results::at_(detail::basic_mark_tag const & mark) const
```

AST · строки 799–802

```
801 Возвращает this->sub_matches_[ detail::get_mark_number(mark) ]
```

<a id="sym-1770452"></a>

## boost::xpressive::match_results::at_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 806 · function

```
const_reference boost::xpressive::match_results::at_(char_type const * name) const
```

AST · строки 806–821

```
808 Цикл — for(std::size_t i = 0; i < this->named_marks_.size(); ++i)
810   Если (this->named_marks_[i].name_ == name)
812     Возвращает this->sub_matches_[ this->named_marks_[i].mark_nbr_ ]
815 Вызывает BOOST_THROW_EXCEPTION( regex_error(regex_constants::error_badmark, "invalid named back-reference") )
820 Возвращает this->sub_matches_[this->sub_matches_.size()]
```

<a id="sym-1770453"></a>

## boost::xpressive::match_results::at_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 825 · function

```
const_reference boost::xpressive::match_results::at_(string_type const & name) const
```

AST · строки 825–828

```
827 Возвращает (*this)[name.c_str()]
```

<a id="sym-1770454"></a>

## boost::xpressive::match_results::format2_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 833 · function

```
OutputIterator boost::xpressive::match_results::format2_(OutputIterator out,ForwardRange const & result) const
```

AST · строки 833–836

```
835 Возвращает std::copy(boost::begin(result), boost::end(result), out)
```

<a id="sym-1770455"></a>

## boost::xpressive::match_results::format2_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 841 · function

```
OutputIterator boost::xpressive::match_results::format2_(OutputIterator out,Char const * const & result) const
```

AST · строки 841–850

```
843 Объявляет — Char const *tmp = result;
844 Вызывает BOOST_ASSERT(0 != tmp)
845 Цикл — for(; 0 != *tmp; ++tmp, ++out)
847   Записывает в *out значение *tmp
849 Возвращает out
```

<a id="sym-1770456"></a>

## boost::xpressive::match_results::format_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 855 · function

```
OutputIterator boost::xpressive::match_results::format_(OutputIterator out,ForwardRange const & format,regex_constants::match_flag_type flags,mpl::size_t<0>) const
```

AST · строки 855–884

```
863 Операция — typedef typename range_const_iterator<ForwardRange>::type iterator;
864 Объявляет — iterator cur = boost::begin(format), end = boost::end(format);
866 Если (0 != (regex_constants::format_literal & flags))
868   Возвращает std::copy(cur, end, out)
870 Иначе
870   Если (0 != (regex_constants::format_perl & flags))
872     Возвращает this->format_perl_(cur, end, out)
874   Иначе
874     Если (0 != (regex_constants::format_sed & flags))
876       Возвращает this->format_sed_(cur, end, out)
878     Иначе
878       Если (0 != (regex_constants::format_all & flags))
880         Возвращает this->format_all_(cur, end, out)
883 Возвращает this->format_ecma_262_(cur, end, out)
```

<a id="sym-1770457"></a>

## boost::xpressive::match_results::format_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 889 · function

```
OutputIterator boost::xpressive::match_results::format_(OutputIterator out,Callable1 const & format,regex_constants::match_flag_type,mpl::size_t<1>) const
```

AST с фрагментами · строки 889–902

```
897 Ветка препроцессора — #if BOOST_WORKAROUND(__GNUC__, == 4) && (__GNUC_MINOR__ == 0)
898   Возвращает this->format2_(out, detail::as_callable(format)(*this))
899   Ветка препроцессора — #else
900     Возвращает this->format2_(out, format(*this))
```

<a id="sym-1770458"></a>

## boost::xpressive::match_results::format_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 907 · function

```
OutputIterator boost::xpressive::match_results::format_(OutputIterator out,Callable2 const & format,regex_constants::match_flag_type,mpl::size_t<2>) const
```

AST с фрагментами · строки 907–920

```
915 Ветка препроцессора — #if BOOST_WORKAROUND(__GNUC__, == 4) && (__GNUC_MINOR__ == 0)
916   Возвращает detail::as_callable(format)(*this, out)
917   Ветка препроцессора — #else
918     Возвращает format(*this, out)
```

<a id="sym-1770459"></a>

## boost::xpressive::match_results::format_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 925 · function

```
OutputIterator boost::xpressive::match_results::format_(OutputIterator out,Callable3 const & format,regex_constants::match_flag_type flags,mpl::size_t<3>) const
```

AST с фрагментами · строки 925–938

```
933 Ветка препроцессора — #if BOOST_WORKAROUND(__GNUC__, == 4) && (__GNUC_MINOR__ == 0)
934   Возвращает detail::as_callable(format)(*this, out, flags)
935   Ветка препроцессора — #else
936     Возвращает format(*this, out, flags)
```

<a id="sym-1770460"></a>

## boost::xpressive::match_results::format_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 943 · function

```
OutputIterator boost::xpressive::match_results::format_(OutputIterator out,Expr const & format,regex_constants::match_flag_type,mpl::size_t<4>) const
```

AST · строки 943–955

```
953 Операция — typedef typename mpl::if_c<true, detail::ReplaceAlgo, OutputIterator>::type ReplaceAlgo;
954 Возвращает this->format2_(out, ReplaceAlgo()(format, 0, *this))
```

<a id="sym-1770461"></a>

## boost::xpressive::match_results::format_ecma_262_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 960 · function

```
OutputIterator boost::xpressive::match_results::format_ecma_262_(ForwardIterator cur,ForwardIterator end,OutputIterator out) const
```

AST · строки 960–977

```
962 Цикл с условием — while(cur != end)
964   Выбор ветви — switch(*cur)
966     Ветка BOOST_XPR_CHAR_(char_type, '$')
967       Записывает в out значение this->format_backref_(++cur, end, out)
968       Выходит из ближайшего цикла или switch — break;
970     Ветка default
971       Записывает в *out++ значение *cur++
972       Выходит из ближайшего цикла или switch — break;
976 Возвращает out
```

<a id="sym-1770462"></a>

## boost::xpressive::match_results::format_sed_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 982 · function

```
OutputIterator boost::xpressive::match_results::format_sed_(ForwardIterator cur,ForwardIterator end,OutputIterator out) const
```

AST · строки 982–1004

```
984 Цикл с условием — while(cur != end)
986   Выбор ветви — switch(*cur)
988     Ветка BOOST_XPR_CHAR_(char_type, '&')
989       Операция — ++cur
990       Записывает в out значение std::copy(this->sub_matches_[ 0 ].first, this->sub_matches_[ 0 ].second, out)
991       Выходит из ближайшего цикла или switch — break;
993     Ветка BOOST_XPR_CHAR_(char_type, '\\')
994       Записывает в out значение this->format_escape_(++cur, end, out)
995       Выходит из ближайшего цикла или switch — break;
997     Ветка default
998       Записывает в *out++ значение *cur++
999       Выходит из ближайшего цикла или switch — break;
1003 Возвращает out
```

<a id="sym-1770463"></a>

## boost::xpressive::match_results::format_perl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 1009 · function

```
OutputIterator boost::xpressive::match_results::format_perl_(ForwardIterator cur,ForwardIterator end,OutputIterator out) const
```

AST · строки 1009–1039

```
1011 Объявляет — detail::case_converting_iterator<OutputIterator, char_type> iout(out, this->traits_.get());
1013 Цикл с условием — while(cur != end)
1015   Выбор ветви — switch(*cur)
1017     Ветка BOOST_XPR_CHAR_(char_type, '$')
1018       Записывает в iout значение this->format_backref_(++cur, end, iout)
1019       Выходит из ближайшего цикла или switch — break;
1021     Ветка BOOST_XPR_CHAR_(char_type, '\\')
1022       Если (++cur != end && BOOST_XPR_CHAR_(char_type, 'g') == *cur)
1024         Записывает в iout значение this->format_named_backref_(++cur, end, iout)
1026       Иначе
1028         Записывает в iout значение this->format_escape_(cur, end, iout)
1030       Выходит из ближайшего цикла или switch — break;
1032     Ветка default
1033       Записывает в *iout++ значение *cur++
1034       Выходит из ближайшего цикла или switch — break;
1038 Возвращает iout.base()
```

<a id="sym-1770464"></a>

## boost::xpressive::match_results::format_all_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 1044 · function

```
OutputIterator boost::xpressive::match_results::format_all_(ForwardIterator cur,ForwardIterator end,OutputIterator out) const
```

AST · строки 1044–1051

```
1046 Объявляет — detail::case_converting_iterator<OutputIterator, char_type> iout(out, this->traits_.get());
1047 Записывает в iout значение this->format_all_impl_(cur, end, iout)
1048 Вызывает BOOST_XPR_ENSURE_(cur == end , regex_constants::error_paren, "unbalanced parentheses in format string")
1050 Возвращает iout.base()
```

<a id="sym-1770465"></a>

## boost::xpressive::match_results::format_all_impl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 1056 · function

```
OutputIterator boost::xpressive::match_results::format_all_impl_(ForwardIterator & cur,ForwardIterator end,OutputIterator out,bool metacolon=false) const
```

AST · строки 1056–1123

```
1058 Объявляет — int max = 0, sub = 0;
1059 Объявляет — detail::noop_output_iterator<char_type> noop;
1061 Цикл с условием — while(cur != end)
1063   Выбор ветви — switch(*cur)
1065     Ветка BOOST_XPR_CHAR_(char_type, '$')
1066       Записывает в out значение this->format_backref_(++cur, end, out)
1067       Выходит из ближайшего цикла или switch — break;
1069     Ветка BOOST_XPR_CHAR_(char_type, '\\')
1070       Если (++cur != end && BOOST_XPR_CHAR_(char_type, 'g') == *cur)
1072         Записывает в out значение this->format_named_backref_(++cur, end, out)
1074       Иначе
1076         Записывает в out значение this->format_escape_(cur, end, out)
1078       Выходит из ближайшего цикла или switch — break;
1080     Ветка BOOST_XPR_CHAR_(char_type, '(')
1081       Записывает в out значение this->format_all_impl_(++cur, end, out)
1082       Вызывает BOOST_XPR_ENSURE_(BOOST_XPR_CHAR_(char_type, ')') == *(cur-1) , regex_constants::error_paren, "unbalanced parentheses in format string")
1084       Выходит из ближайшего цикла или switch — break;
1086     Ветка BOOST_XPR_CHAR_(char_type, '?')
1087       Вызывает BOOST_XPR_ENSURE_(++cur != end , regex_constants::error_subreg, "malformed conditional in format string")
1089       Записывает в max значение static_cast<int>(this->size() - 1)
1090       Записывает в sub значение detail::toi(cur, end, *this->traits_, 10, max)
1091       Вызывает BOOST_XPR_ENSURE_(0 != sub, regex_constants::error_subreg, "invalid back-reference")
1092       Если (this->sub_matches_[ sub ].matched)
1094         Записывает в out значение this->format_all_impl_(cur, end, out, true)
1095         Если (BOOST_XPR_CHAR_(char_type, ':') == *(cur-1))
1096           Вызывает this->format_all_impl_(cur, end, noop)
1098       Иначе
1100         Вызывает this->format_all_impl_(cur, end, noop, true)
1101         Если (BOOST_XPR_CHAR_(char_type, ':') == *(cur-1))
1102           Записывает в out значение this->format_all_impl_(cur, end, out)
1104       Возвращает out
1106     Ветка BOOST_XPR_CHAR_(char_type, ':')
1107       Если (metacolon)
1109         Операция — BOOST_FALLTHROUGH
1110         Ветка BOOST_XPR_CHAR_(char_type, ')')
1111           Операция — ++cur
1112           Возвращает out
1114       Операция — BOOST_FALLTHROUGH
1116     Ветка default
1117       Записывает в *out++ значение *cur++
1118       Выходит из ближайшего цикла или switch — break;
1122 Возвращает out
```

<a id="sym-1770466"></a>

## boost::xpressive::match_results::format_backref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 1128 · function

```
OutputIterator boost::xpressive::match_results::format_backref_(ForwardIterator & cur,ForwardIterator end,OutputIterator out) const
```

AST · строки 1128–1173

```
1135 Если (cur == end)
1137   Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, '$')
1139 Иначе
1139   Если (BOOST_XPR_CHAR_(char_type, '$') == *cur)
1141     Записывает в *out++ значение *cur++
1143   Иначе
1143     Если (BOOST_XPR_CHAR_(char_type, '&') == *cur)
1145       Операция — ++cur
1146       Записывает в out значение std::copy(this->sub_matches_[ 0 ].first, this->sub_matches_[ 0 ].second, out)
1148     Иначе
1148       Если (BOOST_XPR_CHAR_(char_type, '`') == *cur)
1150         Операция — ++cur
1151         Записывает в out значение std::copy(this->prefix().first, this->prefix().second, out)
1153       Иначе
1153         Если (BOOST_XPR_CHAR_(char_type, '\'') == *cur)
1155           Операция — ++cur
1156           Записывает в out значение std::copy(this->suffix().first, this->suffix().second, out)
1158         Иначе
1158           Если (-1 != this->traits_->value(*cur, 10))
1160             Объявляет — int max = static_cast<int>(this->size() - 1);
1161             Объявляет — int sub = detail::toi(cur, end, *this->traits_, 10, max);
1162             Вызывает BOOST_XPR_ENSURE_(0 != sub, regex_constants::error_subreg, "invalid back-reference")
1163             Если (this->sub_matches_[ sub ].matched)
1164               Записывает в out значение std::copy(this->sub_matches_[ sub ].first, this->sub_matches_[ sub ].second, out)
1166           Иначе
1168             Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, '$')
1169             Записывает в *out++ значение *cur++
1172 Возвращает out
```

<a id="sym-1770467"></a>

## boost::xpressive::match_results::format_escape_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 1178 · function

```
OutputIterator boost::xpressive::match_results::format_escape_(ForwardIterator & cur,ForwardIterator end,OutputIterator out) const
```

AST с фрагментами · строки 1178–1314

```
1185 Объявляет — using namespace regex_constants;
1186 Объявляет — ForwardIterator tmp;
1188 Операция — typedef typename boost::uint_t<CHAR_BIT * sizeof(char_type)>::least uchar_t;
1189 Вызывает BOOST_MPL_ASSERT_RELATION(sizeof(uchar_t), ==, sizeof(char_type))
1190 Операция — typedef numeric::conversion_traits<uchar_t, int> converstion_traits;
1191 Объявляет — numeric::converter<int, uchar_t, converstion_traits, detail::char_overflow_handler_> converter;
1193 Если (cur == end)
1195   Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, '\\')
1196   Возвращает out
1199 Объявляет — char_type ch = *cur++;
1200 Выбор ветви — switch(ch)
1202   Ветка BOOST_XPR_CHAR_(char_type, 'a')
1203     Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, '\a')
1204     Выходит из ближайшего цикла или switch — break;
1206   Ветка BOOST_XPR_CHAR_(char_type, 'e')
1207     Записывает в *out++ значение converter(27)
1208     Выходит из ближайшего цикла или switch — break;
1210   Ветка BOOST_XPR_CHAR_(char_type, 'f')
1211     Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, '\f')
1212     Выходит из ближайшего цикла или switch — break;
1214   Ветка BOOST_XPR_CHAR_(char_type, 'n')
1215     Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, '\n')
1216     Выходит из ближайшего цикла или switch — break;
1218   Ветка BOOST_XPR_CHAR_(char_type, 'r')
1219     Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, '\r')
1220     Выходит из ближайшего цикла или switch — break;
1222   Ветка BOOST_XPR_CHAR_(char_type, 't')
1223     Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, '\t')
1224     Выходит из ближайшего цикла или switch — break;
1226   Ветка BOOST_XPR_CHAR_(char_type, 'v')
1227     Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, '\v')
1228     Выходит из ближайшего цикла или switch — break;
1230   Ветка BOOST_XPR_CHAR_(char_type, 'x')
1231     Вызывает BOOST_XPR_ENSURE_(cur != end, error_escape, "unexpected end of format found")
1232     Если (BOOST_XPR_CHAR_(char_type, '{') == *cur)
1234       Вызывает BOOST_XPR_ENSURE_(++cur != end, error_escape, "unexpected end of format found")
1235       Записывает в tmp значение cur
1236       Записывает в *out++ значение converter(detail::toi(cur, end, *this->traits_, 16, 0xffff))
1237       Вызывает BOOST_XPR_ENSURE_(4 == std::distance(tmp, cur) && cur != end && BOOST_XPR_CHAR_(char_type, '}') == *cur++ , error_escape, "invalid hex escape : must be \\x { HexDigit HexDigit HexDigit HexDigit }")
1240     Иначе
1242       Записывает в tmp значение cur
1243       Записывает в *out++ значение converter(detail::toi(cur, end, *this->traits_, 16, 0xff))
1244       Вызывает BOOST_XPR_ENSURE_(2 == std::distance(tmp, cur), error_escape , "invalid hex escape : must be \\x HexDigit HexDigit")
1247     Выходит из ближайшего цикла или switch — break;
1249   Ветка BOOST_XPR_CHAR_(char_type, 'c')
1250     Вызывает BOOST_XPR_ENSURE_(cur != end, error_escape, "unexpected end of format found")
1251     Вызывает BOOST_XPR_ENSURE_ ( this->traits_->in_range(BOOST_XPR_CHAR_(char_type, 'a'), BOOST_XPR_CHAR_(char_type, 'z'), *cur) || this->traits_->in_range(BOOST_XPR_CHAR_(char_type, 'A'), BOOST_XPR_CHAR_(char_type, 'Z'), *cur) , error_escape , "invalid escape control letter; must be one of a-z or A-Z" )
1259     Записывает в *out++ значение converter(*cur % 32)
1260     Операция — ++cur
1261     Выходит из ближайшего цикла или switch — break;
1263   Ветка BOOST_XPR_CHAR_(char_type, 'l')
1264     Если (!set_transform(out, detail::op_lower, detail::scope_next))
1266       Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, 'l')
1268     Выходит из ближайшего цикла или switch — break;
1270   Ветка BOOST_XPR_CHAR_(char_type, 'L')
1271     Если (!set_transform(out, detail::op_lower, detail::scope_rest))
1273       Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, 'L')
1275     Выходит из ближайшего цикла или switch — break;
1277   Ветка BOOST_XPR_CHAR_(char_type, 'u')
1278     Если (!set_transform(out, detail::op_upper, detail::scope_next))
1280       Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, 'u')
1282     Выходит из ближайшего цикла или switch — break;
1284   Ветка BOOST_XPR_CHAR_(char_type, 'U')
1285     Если (!set_transform(out, detail::op_upper, detail::scope_rest))
1287       Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, 'U')
1289     Выходит из ближайшего цикла или switch — break;
1291   Ветка BOOST_XPR_CHAR_(char_type, 'E')
1292     Если (!set_transform(out, detail::op_none, detail::scope_rest))
1294       Записывает в *out++ значение BOOST_XPR_CHAR_(char_type, 'E')
1296     Выходит из ближайшего цикла или switch — break;
1298   Ветка default
1300     Если (0 < this->traits_->value(ch, 10))
1302       Объявляет — int sub = this->traits_->value(ch, 10);
1303       Если (this->sub_matches_[ sub ].matched)
1304         Записывает в out значение std::copy(this->sub_matches_[ sub ].first, this->sub_matches_[ sub ].second, out)
1306     Иначе
1308       Записывает в *out++ значение ch
1310     Выходит из ближайшего цикла или switch — break;
1313 Возвращает out
```

<a id="sym-1770468"></a>

## boost::xpressive::match_results::format_named_backref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 1319 · function

```
OutputIterator boost::xpressive::match_results::format_named_backref_(ForwardIterator & cur,ForwardIterator end,OutputIterator out) const
```

AST · строки 1319–1348

```
1326 Объявляет — using namespace regex_constants;
1327 Вызывает BOOST_XPR_ENSURE_(cur != end && BOOST_XPR_CHAR_(char_type, '<') == *cur++ , error_badmark, "invalid named back-reference")
1329 Объявляет — ForwardIterator begin = cur;
1330 Цикл — for(; cur != end && BOOST_XPR_CHAR_(char_type, '>') != *cur; ++cur)
1332 Вызывает BOOST_XPR_ENSURE_(cur != begin && cur != end && BOOST_XPR_CHAR_(char_type, '>') == *cur , error_badmark, "invalid named back-reference")
1335 Объявляет — string_type name(begin, cur++);
1336 Цикл — for(std::size_t i = 0; i < this->named_marks_.size(); ++i)
1338   Если (this->named_marks_[i].name_ == name)
1340     Объявляет — std::size_t sub = this->named_marks_[i].mark_nbr_;
1341     Возвращает std::copy(this->sub_matches_[ sub ].first, this->sub_matches_[ sub ].second, out)
1345 Вызывает BOOST_THROW_EXCEPTION(regex_error(error_badmark, "invalid named back-reference"))
1347 Возвращает out
```

<a id="sym-1770469"></a>

## boost::xpressive::regex_id_filter_predicate::regex_id_filter_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 1371 · function

```
boost::xpressive::regex_id_filter_predicate::regex_id_filter_predicate(regex_id_type regex_id)
```

AST · строки 1371–1374

```
1372 Инициализирует — : regex_id_(regex_id)
1373 Пустое тело функции.
```

<a id="sym-1770470"></a>

## boost::xpressive::regex_id_filter_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/match_results.hpp, строка 1376 · function

```
bool boost::xpressive::regex_id_filter_predicate::operator ()(match_results<BidiIter> const & res) const
```

AST · строки 1376–1379

```
1378 Возвращает this->regex_id_ == res.regex_id()
```

<a id="sym-1770471"></a>

## boost::xpressive::detail::action_arg::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 73 · function

```
reference boost::xpressive::detail::action_arg::cast(void * pv) const
```

AST · строки 73–76

```
75 Возвращает *static_cast<typename remove_reference<T>::type *>(pv)
```

<a id="sym-1770472"></a>

## boost::xpressive::detail::value_wrapper::value_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 83 · function

```
boost::xpressive::detail::value_wrapper::value_wrapper()
```

AST · строки 83–85

```
84 Инициализирует — : value()
85 Пустое тело функции.
```

<a id="sym-1770473"></a>

## boost::xpressive::detail::value_wrapper::value_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 87 · function

```
boost::xpressive::detail::value_wrapper::value_wrapper(T const & t)
```

AST · строки 87–89

```
88 Инициализирует — : value(t)
89 Пустое тело функции.
```

<a id="sym-1770474"></a>

## boost::xpressive::detail::BindArg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 110 · function

```
Expr const & boost::xpressive::detail::BindArg::operator ()(MatchResults & what,Expr const & expr) const
```

Границы Ctags · строки 110–114

```
112 Вызывает what.let(expr)
113 Возвращает expr
```

<a id="sym-1770475"></a>

## boost::xpressive::detail::bind_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 145 · function

```
void boost::xpressive::detail::bind_args(let_<Args> const & args,match_results<BidiIter> & what)
```

AST · строки 145–148

```
147 Вызывает BindArgs()(args, 0, what)
```

<a id="sym-1770476"></a>

## boost::xpressive::op::at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 185 · function

```
Cont::reference boost::xpressive::op::at::operator ()(Cont & c,Idx idx BOOST_PROTO_DISABLE_IF_IS_CONST (Cont)) const
```

Возвращает результат индексирования c значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа c.

AST · строки 185–188

```
187 Возвращает c[idx]
```

<a id="sym-1770477"></a>

## boost::xpressive::op::at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 193 · function

```
Cont::const_reference boost::xpressive::op::at::operator ()(Cont const & c,Idx idx) const
```

Возвращает результат индексирования c значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа c.

AST · строки 193–196

```
195 Возвращает c[idx]
```

<a id="sym-1770478"></a>

## boost::xpressive::op::push::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 210 · function

```
void boost::xpressive::op::push::operator ()(Sequence & seq,Value const & val) const
```

Передаёт управление seq.push с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает seq.push(val)
```

<a id="sym-1770479"></a>

## boost::xpressive::op::push_back::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 227 · function

```
void boost::xpressive::op::push_back::operator ()(Sequence & seq,Value const & val) const
```

Передаёт управление seq.push_back с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает seq.push_back(val)
```

<a id="sym-1770480"></a>

## boost::xpressive::op::push_front::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 244 · function

```
void boost::xpressive::op::push_front::operator ()(Sequence & seq,Value const & val) const
```

Передаёт управление seq.push_front с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает seq.push_front(val)
```

<a id="sym-1770481"></a>

## boost::xpressive::op::pop::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 260 · function

```
void boost::xpressive::op::pop::operator ()(Sequence & seq) const
```

Передаёт управление seq.pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает seq.pop()
```

<a id="sym-1770482"></a>

## boost::xpressive::op::pop_back::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 276 · function

```
void boost::xpressive::op::pop_back::operator ()(Sequence & seq) const
```

Передаёт управление seq.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает seq.pop_back()
```

<a id="sym-1770483"></a>

## boost::xpressive::op::pop_front::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 292 · function

```
void boost::xpressive::op::pop_front::operator ()(Sequence & seq) const
```

Передаёт управление seq.pop_front без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает seq.pop_front()
```

<a id="sym-1770484"></a>

## boost::xpressive::op::front::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 321 · function

```
result<front (Sequence &)>::type boost::xpressive::op::front::operator ()(Sequence & seq) const
```

Возвращает результат seq.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает seq.front()
```

<a id="sym-1770485"></a>

## boost::xpressive::op::back::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 350 · function

```
result<back (Sequence &)>::type boost::xpressive::op::back::operator ()(Sequence & seq) const
```

Возвращает результат seq.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает seq.back()
```

<a id="sym-1770486"></a>

## boost::xpressive::op::top::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 379 · function

```
result<top (Sequence &)>::type boost::xpressive::op::top::operator ()(Sequence & seq) const
```

Возвращает результат seq.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает seq.top()
```

<a id="sym-1770487"></a>

## boost::xpressive::op::first::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 401 · function

```
Pair::first_type boost::xpressive::op::first::operator ()(Pair const & p) const
```

AST · строки 401–404

```
403 Возвращает p.first
```

<a id="sym-1770488"></a>

## boost::xpressive::op::second::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 423 · function

```
Pair::second_type boost::xpressive::op::second::operator ()(Pair const & p) const
```

AST · строки 423–426

```
425 Возвращает p.second
```

<a id="sym-1770489"></a>

## boost::xpressive::op::matched::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 439 · function

```
bool boost::xpressive::op::matched::operator ()(Sub const & sub) const
```

AST · строки 439–442

```
441 Возвращает sub.matched
```

<a id="sym-1770490"></a>

## boost::xpressive::op::length::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 461 · function

```
Sub::difference_type boost::xpressive::op::length::operator ()(Sub const & sub) const
```

Возвращает результат sub.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает sub.length()
```

<a id="sym-1770491"></a>

## boost::xpressive::op::str::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 484 · function

```
Sub::string_type boost::xpressive::op::str::operator ()(Sub const & sub) const
```

Возвращает результат sub.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает sub.str()
```

<a id="sym-1770492"></a>

## boost::xpressive::op::insert::detail::result_detail::check_insert_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 519 · prototype

```
yes_type boost::xpressive::op::insert::detail::result_detail::check_insert_return(typename cont_type::iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770493"></a>

## boost::xpressive::op::insert::detail::result_detail::check_insert_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 520 · prototype

```
no_type boost::xpressive::op::insert::detail::result_detail::check_insert_return(std::pair<typename cont_type::iterator,bool>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770494"></a>

## boost::xpressive::op::insert::detail::result_detail::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 521 · prototype

```
boost::xpressive::op::insert::detail::result_detail::BOOST_STATIC_CONSTANT(bool,is_iterator=(sizeof (yes_type)==sizeof (check_insert_return (scont_.insert (svalue_)))))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770495"></a>

## boost::xpressive::op::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 606 · function

```
result<insert (Cont &,A0 const &)>::type boost::xpressive::op::insert::operator ()(Cont & cont,A0 const & a0) const
```

Возвращает результат cont.insert с аргументами a0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает cont.insert(a0)
```

<a id="sym-1770496"></a>

## boost::xpressive::op::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 615 · function

```
result<insert (Cont &,A0 const &,A1 const &)>::type boost::xpressive::op::insert::operator ()(Cont & cont,A0 const & a0,A1 const & a1) const
```

Возвращает результат cont.insert с аргументами a0, a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает cont.insert(a0, a1)
```

<a id="sym-1770497"></a>

## boost::xpressive::op::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 624 · function

```
result<insert (Cont &,A0 const &,A1 const &,A2 const &)>::type boost::xpressive::op::insert::operator ()(Cont & cont,A0 const & a0,A1 const & a1,A2 const & a2) const
```

Возвращает результат cont.insert с аргументами a0, a1, a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает cont.insert(a0, a1, a2)
```

<a id="sym-1770498"></a>

## boost::xpressive::op::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 640 · function

```
result<insert (Cont &,A0 const &,A1 const &,A2 const &,A3 const &)>::type boost::xpressive::op::insert::operator ()(Cont & cont,A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

Возвращает результат cont.insert с аргументами a0, a1, a2, a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–643

```
642 Возвращает cont.insert(a0, a1, a2, a3)
```

<a id="sym-1770499"></a>

## boost::xpressive::op::make_pair::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 667 · function

```
std::pair<First,Second> boost::xpressive::op::make_pair::operator ()(First const & first,Second const & second) const
```

Возвращает результат std::make_pair с аргументами first, second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает std::make_pair(first, second)
```

<a id="sym-1770500"></a>

## boost::xpressive::op::as::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 684 · function

```
T boost::xpressive::op::as::operator ()(Value const & val) const
```

AST · строки 684–687

```
686 Возвращает boost::lexical_cast<T>(val)
```

<a id="sym-1770501"></a>

## boost::xpressive::op::as::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 691 · function

```
T boost::xpressive::op::as::operator ()(csub_match const & val) const
```

AST · строки 691–696

```
693 Возвращает val.matched ? boost::lexical_cast<T>(boost::make_iterator_range(val.first, val.second)) : boost::lexical_cast<T>("")
```

<a id="sym-1770502"></a>

## boost::xpressive::op::as::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 700 · function

```
T boost::xpressive::op::as::operator ()(wcsub_match const & val) const
```

AST · строки 700–705

```
702 Возвращает val.matched ? boost::lexical_cast<T>(boost::make_iterator_range(val.first, val.second)) : boost::lexical_cast<T>("")
```

<a id="sym-1770503"></a>

## boost::xpressive::op::as::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 710 · function

```
T boost::xpressive::op::as::operator ()(sub_match<BidiIter> const & val) const
```

AST · строки 710–721

```
714 Операция — typedef typename iterator_value<BidiIter>::type char_type;
715 Вызывает BOOST_MPL_ASSERT_MSG( (xpressive::detail::is_char<char_type>::value) , CAN_ONLY_CONVERT_FROM_CHARACTER_SEQUENCES , (char_type) )
720 Возвращает this->impl(val, xpressive::detail::is_string_iterator<BidiIter>())
```

<a id="sym-1770504"></a>

## boost::xpressive::op::as::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 726 · function

```
T boost::xpressive::op::as::impl(sub_match<RandIter> const & val,mpl::true_) const
```

AST · строки 726–731

```
728 Возвращает val.matched ? boost::lexical_cast<T>(boost::make_iterator_range(&*val.first, &*val.first + (val.second - val.first))) : boost::lexical_cast<T>("")
```

<a id="sym-1770505"></a>

## boost::xpressive::op::as::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 735 · function

```
T boost::xpressive::op::as::impl(sub_match<BidiIter> const & val,mpl::false_) const
```

AST · строки 735–738

```
737 Возвращает boost::lexical_cast<T>(val.str())
```

<a id="sym-1770506"></a>

## boost::xpressive::op::static_cast_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 752 · function

```
T boost::xpressive::op::static_cast_::operator ()(Value const & val) const
```

AST · строки 752–755

```
754 Возвращает static_cast<T>(val)
```

<a id="sym-1770507"></a>

## boost::xpressive::op::dynamic_cast_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 769 · function

```
T boost::xpressive::op::dynamic_cast_::operator ()(Value const & val) const
```

AST · строки 769–772

```
771 Возвращает dynamic_cast<T>(val)
```

<a id="sym-1770508"></a>

## boost::xpressive::op::const_cast_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 787 · function

```
T boost::xpressive::op::const_cast_::operator ()(Value const & val) const
```

AST · строки 787–790

```
789 Возвращает const_cast<T>(val)
```

<a id="sym-1770509"></a>

## boost::xpressive::op::construct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 802 · function

```
T boost::xpressive::op::construct::operator ()() const
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–805

```
804 Возвращает T()
```

<a id="sym-1770510"></a>

## boost::xpressive::op::construct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 809 · function

```
T boost::xpressive::op::construct::operator ()(A0 const & a0) const
```

Возвращает результат T с аргументами a0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–812

```
811 Возвращает T(a0)
```

<a id="sym-1770511"></a>

## boost::xpressive::op::construct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 816 · function

```
T boost::xpressive::op::construct::operator ()(A0 const & a0,A1 const & a1) const
```

Возвращает результат T с аргументами a0, a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–819

```
818 Возвращает T(a0, a1)
```

<a id="sym-1770512"></a>

## boost::xpressive::op::construct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 826 · function

```
T boost::xpressive::op::construct::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

Возвращает результат T с аргументами a0, a1, a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает T(a0, a1, a2)
```

<a id="sym-1770513"></a>

## boost::xpressive::op::throw_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 841 · function

```
void boost::xpressive::op::throw_::operator ()() const
```

AST · строки 841–844

```
843 Вызывает BOOST_THROW_EXCEPTION(Except())
```

<a id="sym-1770514"></a>

## boost::xpressive::op::throw_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 848 · function

```
void boost::xpressive::op::throw_::operator ()(A0 const & a0) const
```

AST · строки 848–851

```
850 Вызывает BOOST_THROW_EXCEPTION(Except(a0))
```

<a id="sym-1770515"></a>

## boost::xpressive::op::throw_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 855 · function

```
void boost::xpressive::op::throw_::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 855–858

```
857 Вызывает BOOST_THROW_EXCEPTION(Except(a0, a1))
```

<a id="sym-1770516"></a>

## boost::xpressive::op::throw_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 868 · function

```
void boost::xpressive::op::throw_::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 868–871

```
870 Вызывает BOOST_THROW_EXCEPTION(Except(a0, a1, a2))
```

<a id="sym-1770517"></a>

## boost::xpressive::op::unwrap_reference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 896 · function

```
T & boost::xpressive::op::unwrap_reference::operator ()(boost::reference_wrapper<T> r) const
```

Границы Ctags · строки 896–899

```
898 Возвращает static_cast<T &>(r)
```

<a id="sym-1770518"></a>

## boost::xpressive::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1036 · function

```
boost::xpressive::value::value()
```

AST · строки 1036–1038

```
1037 Инициализирует — : base_type()
1038 Пустое тело функции.
```

<a id="sym-1770519"></a>

## boost::xpressive::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1042 · function

```
boost::xpressive::value::value(T const & t)
```

AST · строки 1042–1044

```
1043 Инициализирует — : base_type(base_type::proto_base_expr::make(t))
1044 Пустое тело функции.
```

<a id="sym-1770520"></a>

## boost::xpressive::value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1049 · function

```
T & boost::xpressive::value::get()
```

Возвращает результат proto::value с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1049–1052

```
1051 Возвращает proto::value(*this)
```

<a id="sym-1770521"></a>

## boost::xpressive::value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1055 · function

```
T const & boost::xpressive::value::get() const
```

Возвращает результат proto::value с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1055–1058

```
1057 Возвращает proto::value(*this)
```

<a id="sym-1770522"></a>

## boost::xpressive::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1089 · function

```
boost::xpressive::reference::reference(T & t)
```

AST · строки 1089–1091

```
1090 Инициализирует — : base_type(base_type::proto_base_expr::make(boost::ref(t)))
1091 Пустое тело функции.
```

<a id="sym-1770523"></a>

## boost::xpressive::reference::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1096 · function

```
T & boost::xpressive::reference::get() const
```

Границы Ctags · строки 1096–1099

```
1098 Возвращает proto::value(*this).get()
```

<a id="sym-1770524"></a>

## boost::xpressive::local::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1135 · function

```
boost::xpressive::local::local()
```

AST · строки 1135–1138

```
1136 Инициализирует — : detail::value_wrapper<T>() , base_type(base_type::make(boost::ref(detail::value_wrapper<T>::value)))
1138 Пустое тело функции.
```

<a id="sym-1770525"></a>

## boost::xpressive::local::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1142 · function

```
boost::xpressive::local::local(T const & t)
```

AST · строки 1142–1145

```
1143 Инициализирует — : detail::value_wrapper<T>(t) , base_type(base_type::make(boost::ref(detail::value_wrapper<T>::value)))
1145 Пустое тело функции.
```

<a id="sym-1770526"></a>

## boost::xpressive::local::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1150 · function

```
T & boost::xpressive::local::get()
```

Возвращает результат proto::value с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1150–1153

```
1152 Возвращает proto::value(*this)
```

<a id="sym-1770527"></a>

## boost::xpressive::local::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1156 · function

```
T const & boost::xpressive::local::get() const
```

Возвращает результат proto::value с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1156–1159

```
1158 Возвращает proto::value(*this)
```

<a id="sym-1770528"></a>

## boost::xpressive::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1168 · function

```
detail::make_function::impl<op::as<T> const,A const &>::result_type const boost::xpressive::as(A const & a)
```

AST · строки 1168–1171

```
1170 Возвращает detail::make_function::impl<op::as<T> const, A const &>()((op::as<T>()), a)
```

<a id="sym-1770529"></a>

## boost::xpressive::static_cast_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1179 · function

```
detail::make_function::impl<op::static_cast_<T> const,A const &>::result_type const boost::xpressive::static_cast_(A const & a)
```

AST · строки 1179–1182

```
1181 Возвращает detail::make_function::impl<op::static_cast_<T> const, A const &>()((op::static_cast_<T>()), a)
```

<a id="sym-1770530"></a>

## boost::xpressive::dynamic_cast_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1190 · function

```
detail::make_function::impl<op::dynamic_cast_<T> const,A const &>::result_type const boost::xpressive::dynamic_cast_(A const & a)
```

AST · строки 1190–1193

```
1192 Возвращает detail::make_function::impl<op::dynamic_cast_<T> const, A const &>()((op::dynamic_cast_<T>()), a)
```

<a id="sym-1770531"></a>

## boost::xpressive::const_cast_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1201 · function

```
detail::make_function::impl<op::const_cast_<T> const,A const &>::result_type const boost::xpressive::const_cast_(A const & a)
```

AST · строки 1201–1204

```
1203 Возвращает detail::make_function::impl<op::const_cast_<T> const, A const &>()((op::const_cast_<T>()), a)
```

<a id="sym-1770532"></a>

## boost::xpressive::val

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1209 · function

```
value<T> const boost::xpressive::val(T const & t)
```

AST · строки 1209–1212

```
1211 Возвращает value<T>(t)
```

<a id="sym-1770533"></a>

## boost::xpressive::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1217 · function

```
reference<T> const boost::xpressive::ref(T & t)
```

AST · строки 1217–1220

```
1219 Возвращает reference<T>(t)
```

<a id="sym-1770534"></a>

## boost::xpressive::cref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1226 · function

```
reference<T const> const boost::xpressive::cref(T const & t)
```

AST · строки 1226–1229

```
1228 Возвращает reference<T const>(t)
```

<a id="sym-1770535"></a>

## boost::xpressive::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1287 · prototype

```
detail::unspecified boost::xpressive::check(T const & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770536"></a>

## boost::xpressive::let

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1353 · prototype

```
detail::unspecified boost::xpressive::let(ArgBindings const &...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770537"></a>

## boost::xpressive::placeholder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1452 · prototype

```
detail::unspecified boost::xpressive::placeholder::operator =(T & t) const
```

Комментарий исходника

```
\param t The object to associate with this placeholder
\return An object of unspecified type that records the association of \c t
with \c *this.
```

<a id="sym-1770538"></a>

## boost::xpressive::placeholder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1454 · prototype

```
detail::unspecified boost::xpressive::placeholder::operator =(T const & t) const
```

Комментарий исходника

```
\overload
```

<a id="sym-1770539"></a>

## boost::xpressive::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1477 · prototype

```
detail::unspecified boost::xpressive::construct(Args const &...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770540"></a>

## boost::xpressive::detail::ignore_unused_regex_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1515 · function

```
void boost::xpressive::detail::ignore_unused_regex_actions()
```

AST · строки 1515–1537

```
1517 Вызывает detail::ignore_unused(xpressive::at)
1518 Вызывает detail::ignore_unused(xpressive::push)
1519 Вызывает detail::ignore_unused(xpressive::push_back)
1520 Вызывает detail::ignore_unused(xpressive::push_front)
1521 Вызывает detail::ignore_unused(xpressive::pop)
1522 Вызывает detail::ignore_unused(xpressive::pop_back)
1523 Вызывает detail::ignore_unused(xpressive::pop_front)
1524 Вызывает detail::ignore_unused(xpressive::top)
1525 Вызывает detail::ignore_unused(xpressive::back)
1526 Вызывает detail::ignore_unused(xpressive::front)
1527 Вызывает detail::ignore_unused(xpressive::first)
1528 Вызывает detail::ignore_unused(xpressive::second)
1529 Вызывает detail::ignore_unused(xpressive::matched)
1530 Вызывает detail::ignore_unused(xpressive::length)
1531 Вызывает detail::ignore_unused(xpressive::str)
1532 Вызывает detail::ignore_unused(xpressive::insert)
1533 Вызывает detail::ignore_unused(xpressive::make_pair)
1534 Вызывает detail::ignore_unused(xpressive::unwrap_reference)
1535 Вызывает detail::ignore_unused(xpressive::check)
1536 Вызывает detail::ignore_unused(xpressive::let)
```

<a id="sym-1770541"></a>

## boost::xpressive::detail::mark_nbr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_actions.hpp, строка 1544 · function

```
int boost::xpressive::detail::mark_nbr::operator ()(mark_placeholder m) const
```

AST · строки 1544–1547

```
1546 Возвращает m.mark_number_
```

<a id="sym-1770542"></a>

## boost::xpressive::detail::regex_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 48 · function

```
bool boost::xpressive::detail::regex_match_impl(BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)begin,BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)end,match_results<BidiIter> & what,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 48–81

```
57 Операция — typedef detail::core_access<BidiIter> access;
58 Вызывает BOOST_ASSERT(0 != re.regex_id())
62 Объявляет — detail::match_state<BidiIter> state(begin, end, what, *access::get_regex_impl(re), flags);
63 Записывает в state.flags_.match_all_ значение true
64 Записывает в state.sub_match(0).begin_ значение begin
66 Если (access::match(re, state))
68   Вызывает access::set_prefix_suffix(what, begin, end)
69   Возвращает true
73 Иначе
73   Если (state.found_partial_match_ && 0 != (flags & regex_constants::match_partial))
75     Вызывает state.set_partial_match()
76     Возвращает true
79 Вызывает access::reset(what)
80 Возвращает false
```

<a id="sym-1770543"></a>

## boost::xpressive::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 100 · function

```
bool boost::xpressive::regex_match(BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)begin,BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)end,match_results<BidiIter> & what,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 100–118

```
109 Операция — typedef detail::core_access<BidiIter> access;
111 Если (0 == re.regex_id())
113   Вызывает access::reset(what)
114   Возвращает false
117 Возвращает detail::regex_match_impl(begin, end, what, re, flags)
```

<a id="sym-1770544"></a>

## boost::xpressive::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 123 · function

```
bool boost::xpressive::regex_match(BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)begin,BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)end,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 123–139

```
131 Если (0 == re.regex_id())
133   Возвращает false
137 Объявляет — match_results<BidiIter> what;
138 Возвращает detail::regex_match_impl(begin, end, what, re, flags)
```

<a id="sym-1770545"></a>

## boost::xpressive::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 144 · function

```
bool boost::xpressive::regex_match(BOOST_XPR_NONDEDUCED_TYPE_ (Char)* begin,match_results<Char * > & what,basic_regex<Char * > const & re,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 144–164

```
152 Операция — typedef detail::core_access<Char *> access;
154 Если (0 == re.regex_id())
156   Вызывает access::reset(what)
157   Возвращает false
161 Операция — typedef typename remove_const<Char>::type char_type;
162 Объявляет — Char *end = begin + std::char_traits<char_type>::length(begin);
163 Возвращает detail::regex_match_impl(begin, end, what, re, flags)
```

<a id="sym-1770546"></a>

## boost::xpressive::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 169 · function

```
bool boost::xpressive::regex_match(BidiRange & rng,match_results<BidiIter> & what,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiRange>>::type * =0)
```

AST · строки 169–190

```
178 Операция — typedef detail::core_access<BidiIter> access;
180 Если (0 == re.regex_id())
182   Вызывает access::reset(what)
183   Возвращает false
188 Объявляет — BidiIter begin = boost::begin(rng), end = boost::end(rng);
189 Возвращает detail::regex_match_impl(begin, end, what, re, flags)
```

<a id="sym-1770547"></a>

## boost::xpressive::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 195 · function

```
bool boost::xpressive::regex_match(BidiRange const & rng,match_results<BidiIter> & what,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiRange>>::type * =0)
```

AST · строки 195–216

```
204 Операция — typedef detail::core_access<BidiIter> access;
206 Если (0 == re.regex_id())
208   Вызывает access::reset(what)
209   Возвращает false
214 Объявляет — BidiIter begin = boost::begin(rng), end = boost::end(rng);
215 Возвращает detail::regex_match_impl(begin, end, what, re, flags)
```

<a id="sym-1770548"></a>

## boost::xpressive::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 221 · function

```
bool boost::xpressive::regex_match(BOOST_XPR_NONDEDUCED_TYPE_ (Char)* begin,basic_regex<Char * > const & re,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 221–238

```
228 Если (0 == re.regex_id())
230   Возвращает false
234 Объявляет — match_results<Char *> what;
235 Операция — typedef typename remove_const<Char>::type char_type;
236 Объявляет — Char *end = begin + std::char_traits<char_type>::length(begin);
237 Возвращает detail::regex_match_impl(begin, end, what, re, flags)
```

<a id="sym-1770549"></a>

## boost::xpressive::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 243 · function

```
bool boost::xpressive::regex_match(BidiRange & rng,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiRange>>::type * =0)
```

AST · строки 243–262

```
251 Если (0 == re.regex_id())
253   Возвращает false
257 Объявляет — match_results<BidiIter> what;
260 Объявляет — BidiIter begin = boost::begin(rng), end = boost::end(rng);
261 Возвращает detail::regex_match_impl(begin, end, what, re, flags)
```

<a id="sym-1770550"></a>

## boost::xpressive::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 267 · function

```
bool boost::xpressive::regex_match(BidiRange const & rng,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiRange>>::type * =0)
```

AST · строки 267–286

```
275 Если (0 == re.regex_id())
277   Возвращает false
281 Объявляет — match_results<BidiIter> what;
284 Объявляет — BidiIter begin = boost::begin(rng), end = boost::end(rng);
285 Возвращает detail::regex_match_impl(begin, end, what, re, flags)
```

<a id="sym-1770551"></a>

## boost::xpressive::detail::regex_search_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 298 · function

```
bool boost::xpressive::detail::regex_search_impl(match_state<BidiIter> & state,basic_regex<BidiIter> const & re,bool not_initial_null=false)
```

AST · строки 298–400

```
305 Операция — typedef core_access<BidiIter> access;
306 Объявляет — match_results<BidiIter> &what = *state.context_.results_ptr_;
307 Вызывает BOOST_ASSERT(0 != re.regex_id())
309 Объявляет — bool const partial_ok = state.flags_.match_partial_;
310 Объявляет — save_restore<bool> not_null(state.flags_.match_not_null_, state.flags_.match_not_null_ || not_initial_null);
311 Записывает в state.flags_.match_prev_avail_ значение state.flags_.match_prev_avail_ || !state.bos()
313 Объявляет — regex_impl<BidiIter> const &impl = *access::get_regex_impl(re);
314 Объявляет — BidiIter const begin = state.cur_, end = state.end_;
315 Объявляет — BidiIter &sub0begin = state.sub_match(0).begin_;
316 Записывает в sub0begin значение state.cur_
319 Если (state.flags_.match_continuous_)
321   Если (access::match(re, state))
323     Вызывает access::set_prefix_suffix(what, begin, end)
324     Возвращает true
328   Иначе
328     Если (partial_ok && state.found_partial_match_)
330       Вызывает state.set_partial_match()
331       Возвращает true
336 Иначе
336   Если (impl.finder_ && (!partial_ok || impl.finder_->ok_for_partial_matches()))
338     Объявляет — finder<BidiIter> const &find = *impl.finder_;
339     Если (find(state))
341       Если (state.cur_ != begin)
343         Вызывает not_null.restore()
346       Тело цикла — do
348         Записывает в sub0begin значение state.cur_
349         Если (access::match(re, state))
351           Вызывает access::set_prefix_suffix(what, begin, end)
352           Возвращает true
356         Иначе
356           Если (partial_ok && state.found_partial_match_)
358             Вызывает state.set_partial_match()
359             Возвращает true
362         Вызывает BOOST_ASSERT(state.cur_ == sub0begin)
363         Вызывает not_null.restore()
346       Условие продолжения — (state.cur_ != state.end_ && (++state.cur_, find(state)))
370   Иначе
372     Цикл — for(;;)
374       Если (access::match(re, state))
376         Вызывает access::set_prefix_suffix(what, begin, end)
377         Возвращает true
381       Иначе
381         Если (partial_ok && state.found_partial_match_)
383           Вызывает state.set_partial_match()
384           Возвращает true
387         Иначе
387           Если (end == sub0begin)
389             Выходит из ближайшего цикла или switch — break;
392       Вызывает BOOST_ASSERT(state.cur_ == sub0begin)
393       Записывает в state.cur_ значение ++sub0begin
394       Вызывает not_null.restore()
398 Вызывает access::reset(what)
399 Возвращает false
```

<a id="sym-1770552"></a>

## boost::xpressive::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 421 · function

```
bool boost::xpressive::regex_search(BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)begin,BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)end,match_results<BidiIter> & what,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 421–443

```
430 Операция — typedef detail::core_access<BidiIter> access;
433 Если (0 == re.regex_id())
435   Вызывает access::reset(what)
436   Возвращает false
441 Объявляет — detail::match_state<BidiIter> state(begin, end, what, *access::get_regex_impl(re), flags);
442 Возвращает detail::regex_search_impl(state, re)
```

<a id="sym-1770553"></a>

## boost::xpressive::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 448 · function

```
bool boost::xpressive::regex_search(BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)begin,BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)end,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 448–470

```
456 Операция — typedef detail::core_access<BidiIter> access;
459 Если (0 == re.regex_id())
461   Возвращает false
465 Объявляет — match_results<BidiIter> what;
468 Объявляет — detail::match_state<BidiIter> state(begin, end, what, *access::get_regex_impl(re), flags);
469 Возвращает detail::regex_search_impl(state, re)
```

<a id="sym-1770554"></a>

## boost::xpressive::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 475 · function

```
bool boost::xpressive::regex_search(BOOST_XPR_NONDEDUCED_TYPE_ (Char)* begin,match_results<Char * > & what,basic_regex<Char * > const & re,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 475–499

```
483 Операция — typedef detail::core_access<Char *> access;
486 Если (0 == re.regex_id())
488   Вызывает access::reset(what)
489   Возвращает false
493 Операция — typedef typename remove_const<Char>::type char_type;
494 Объявляет — Char *end = begin + std::char_traits<char_type>::length(begin);
497 Объявляет — detail::match_state<Char *> state(begin, end, what, *access::get_regex_impl(re), flags);
498 Возвращает detail::regex_search_impl(state, re)
```

<a id="sym-1770555"></a>

## boost::xpressive::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 504 · function

```
bool boost::xpressive::regex_search(BidiRange & rng,match_results<BidiIter> & what,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiRange>>::type * =0)
```

AST · строки 504–529

```
513 Операция — typedef detail::core_access<BidiIter> access;
516 Если (0 == re.regex_id())
518   Вызывает access::reset(what)
519   Возвращает false
524 Объявляет — BidiIter begin = boost::begin(rng), end = boost::end(rng);
527 Объявляет — detail::match_state<BidiIter> state(begin, end, what, *access::get_regex_impl(re), flags);
528 Возвращает detail::regex_search_impl(state, re)
```

<a id="sym-1770556"></a>

## boost::xpressive::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 534 · function

```
bool boost::xpressive::regex_search(BidiRange const & rng,match_results<BidiIter> & what,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiRange>>::type * =0)
```

AST · строки 534–559

```
543 Операция — typedef detail::core_access<BidiIter> access;
546 Если (0 == re.regex_id())
548   Вызывает access::reset(what)
549   Возвращает false
554 Объявляет — BidiIter begin = boost::begin(rng), end = boost::end(rng);
557 Объявляет — detail::match_state<BidiIter> state(begin, end, what, *access::get_regex_impl(re), flags);
558 Возвращает detail::regex_search_impl(state, re)
```

<a id="sym-1770557"></a>

## boost::xpressive::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 564 · function

```
bool boost::xpressive::regex_search(BOOST_XPR_NONDEDUCED_TYPE_ (Char)* begin,basic_regex<Char * > const & re,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 564–588

```
571 Операция — typedef detail::core_access<Char *> access;
574 Если (0 == re.regex_id())
576   Возвращает false
580 Объявляет — match_results<Char *> what;
582 Операция — typedef typename remove_const<Char>::type char_type;
583 Объявляет — Char *end = begin + std::char_traits<char_type>::length(begin);
586 Объявляет — detail::match_state<Char *> state(begin, end, what, *access::get_regex_impl(re), flags);
587 Возвращает detail::regex_search_impl(state, re)
```

<a id="sym-1770558"></a>

## boost::xpressive::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 593 · function

```
bool boost::xpressive::regex_search(BidiRange & rng,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiRange>>::type * =0)
```

AST · строки 593–618

```
601 Операция — typedef detail::core_access<BidiIter> access;
604 Если (0 == re.regex_id())
606   Возвращает false
610 Объявляет — match_results<BidiIter> what;
613 Объявляет — BidiIter begin = boost::begin(rng), end = boost::end(rng);
616 Объявляет — detail::match_state<BidiIter> state(begin, end, what, *access::get_regex_impl(re), flags);
617 Возвращает detail::regex_search_impl(state, re)
```

<a id="sym-1770559"></a>

## boost::xpressive::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 623 · function

```
bool boost::xpressive::regex_search(BidiRange const & rng,basic_regex<BidiIter> const & re,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiRange>>::type * =0)
```

AST · строки 623–648

```
631 Операция — typedef detail::core_access<BidiIter> access;
634 Если (0 == re.regex_id())
636   Возвращает false
640 Объявляет — match_results<BidiIter> what;
643 Объявляет — BidiIter begin = boost::begin(rng), end = boost::end(rng);
646 Объявляет — detail::match_state<BidiIter> state(begin, end, what, *access::get_regex_impl(re), flags);
647 Возвращает detail::regex_search_impl(state, re)
```

<a id="sym-1770560"></a>

## boost::xpressive::detail::regex_replace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 660 · function

```
OutIter boost::xpressive::detail::regex_replace_impl(OutIter out,BidiIter begin,BidiIter end,basic_regex<BidiIter> const & re,Formatter const & format,regex_constants::match_flag_type flags=regex_constants::match_default)
```

AST · строки 660–715

```
670 Объявляет — using namespace regex_constants;
671 Операция — typedef detail::core_access<BidiIter> access;
672 Вызывает BOOST_ASSERT(0 != re.regex_id())
674 Объявляет — BidiIter cur = begin;
675 Объявляет — match_results<BidiIter> what;
676 Объявляет — detail::match_state<BidiIter> state(begin, end, what, *access::get_regex_impl(re), flags);
677 Объявляет — bool const yes_copy = (0 == (flags & format_no_copy));
679 Если (detail::regex_search_impl(state, re))
681   Если (yes_copy)
683     Записывает в out значение std::copy(cur, what[0].first, out)
686   Записывает в out значение what.format(out, format, flags)
687   Записывает в cur значение state.cur_ = state.next_search_ = what[0].second
689   Если (0 == (flags & format_first_only))
691     Объявляет — bool not_null = (0 == what.length());
692     Вызывает state.reset(what, *access::get_regex_impl(re))
693     Цикл с условием — while(detail::regex_search_impl(state, re, not_null))
695       Если (yes_copy)
697         Записывает в out значение std::copy(cur, what[0].first, out)
700       Вызывает access::set_prefix_suffix(what, begin, end)
701       Записывает в out значение what.format(out, format, flags)
702       Записывает в cur значение state.cur_ = state.next_search_ = what[0].second
703       Записывает в not_null значение (0 == what.length())
704       Вызывает state.reset(what, *access::get_regex_impl(re))
709 Если (yes_copy)
711   Записывает в out значение std::copy(cur, end, out)
714 Возвращает out
```

<a id="sym-1770561"></a>

## boost::xpressive::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 750 · function

```
OutIter boost::xpressive::regex_replace(OutIter out,BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)begin,BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)end,basic_regex<BidiIter> const & re,Formatter const & format,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<Formatter>>::type * =0)
```

AST · строки 750–773

```
762 Если (0 == re.regex_id())
764   Если ((0 == (flags & regex_constants::format_no_copy)))
766     Записывает в out значение std::copy(begin, end, out)
769   Возвращает out
772 Возвращает detail::regex_replace_impl(out, begin, end, re, format, flags)
```

<a id="sym-1770562"></a>

## boost::xpressive::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 778 · function

```
OutIter boost::xpressive::regex_replace(OutIter out,BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)begin,BOOST_XPR_NONDEDUCED_TYPE_ (BidiIter)end,basic_regex<BidiIter> const & re,typename iterator_value<BidiIter>::type const * format,regex_constants::match_flag_type flags=regex_constants::match_default)
```

AST · строки 778–800

```
789 Если (0 == re.regex_id())
791   Если ((0 == (flags & regex_constants::format_no_copy)))
793     Записывает в out значение std::copy(begin, end, out)
796   Возвращает out
799 Возвращает detail::regex_replace_impl(out, begin, end, re, format, flags)
```

<a id="sym-1770563"></a>

## boost::xpressive::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 805 · function

```
BidiContainer boost::xpressive::regex_replace(BidiContainer & str,basic_regex<BidiIter> const & re,Formatter const & format,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<mpl::or_<detail::is_char_ptr<BidiContainer>,detail::is_char_ptr<Formatter>>>::type * =0)
```

AST · строки 805–832

```
814 Объявляет — BidiContainer result;
817 Объявляет — BidiIter begin = boost::begin(str), end = boost::end(str);
820 Если (0 == re.regex_id())
822   Если ((0 == (flags & regex_constants::format_no_copy)))
824     Вызывает std::copy(begin, end, std::back_inserter(result))
827   Возвращает result
830 Вызывает detail::regex_replace_impl(std::back_inserter(result), begin, end, re, format, flags)
831 Возвращает result
```

<a id="sym-1770564"></a>

## boost::xpressive::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 837 · function

```
BidiContainer boost::xpressive::regex_replace(BidiContainer const & str,basic_regex<BidiIter> const & re,Formatter const & format,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<mpl::or_<detail::is_char_ptr<BidiContainer>,detail::is_char_ptr<Formatter>>>::type * =0)
```

AST · строки 837–864

```
846 Объявляет — BidiContainer result;
849 Объявляет — BidiIter begin = boost::begin(str), end = boost::end(str);
852 Если (0 == re.regex_id())
854   Если ((0 == (flags & regex_constants::format_no_copy)))
856     Вызывает std::copy(begin, end, std::back_inserter(result))
859   Возвращает result
862 Вызывает detail::regex_replace_impl(std::back_inserter(result), begin, end, re, format, flags)
863 Возвращает result
```

<a id="sym-1770565"></a>

## boost::xpressive::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 869 · function

```
std::basic_string<typename remove_const<Char>::type> boost::xpressive::regex_replace(BOOST_XPR_NONDEDUCED_TYPE_ (Char)* str,basic_regex<Char * > const & re,Formatter const & format,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<Formatter>>::type * =0)
```

Границы Ctags · строки 869–895

```
878 Операция — typedef typename remove_const<Char>::type char_type;
879 Объявляет — std::basic_string<char_type> result;
882 Если (0 == re.regex_id())
884   Если ((0 == (flags & regex_constants::format_no_copy)))
886     Записывает в result значение str
889   Возвращает result
892 Объявляет — Char *end = str + std::char_traits<char_type>::length(str);
893 Вызывает detail::regex_replace_impl(std::back_inserter(result), str, end, re, format, flags)
894 Возвращает result
```

<a id="sym-1770566"></a>

## boost::xpressive::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 900 · function

```
BidiContainer boost::xpressive::regex_replace(BidiContainer & str,basic_regex<BidiIter> const & re,typename iterator_value<BidiIter>::type const * format,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiContainer>>::type * =0)
```

AST · строки 900–927

```
909 Объявляет — BidiContainer result;
912 Объявляет — BidiIter begin = boost::begin(str), end = boost::end(str);
915 Если (0 == re.regex_id())
917   Если ((0 == (flags & regex_constants::format_no_copy)))
919     Вызывает std::copy(begin, end, std::back_inserter(result))
922   Возвращает result
925 Вызывает detail::regex_replace_impl(std::back_inserter(result), begin, end, re, format, flags)
926 Возвращает result
```

<a id="sym-1770567"></a>

## boost::xpressive::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 932 · function

```
BidiContainer boost::xpressive::regex_replace(BidiContainer const & str,basic_regex<BidiIter> const & re,typename iterator_value<BidiIter>::type const * format,regex_constants::match_flag_type flags=regex_constants::match_default,typename disable_if<detail::is_char_ptr<BidiContainer>>::type * =0)
```

AST · строки 932–959

```
941 Объявляет — BidiContainer result;
944 Объявляет — BidiIter begin = boost::begin(str), end = boost::end(str);
947 Если (0 == re.regex_id())
949   Если ((0 == (flags & regex_constants::format_no_copy)))
951     Вызывает std::copy(begin, end, std::back_inserter(result))
954   Возвращает result
957 Вызывает detail::regex_replace_impl(std::back_inserter(result), begin, end, re, format, flags)
958 Возвращает result
```

<a id="sym-1770568"></a>

## boost::xpressive::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_algorithms.hpp, строка 964 · function

```
std::basic_string<typename remove_const<Char>::type> boost::xpressive::regex_replace(BOOST_XPR_NONDEDUCED_TYPE_ (Char)* str,basic_regex<Char * > const & re,typename add_const<Char>::type * format,regex_constants::match_flag_type flags=regex_constants::match_default)
```

Границы Ctags · строки 964–989

```
972 Операция — typedef typename remove_const<Char>::type char_type;
973 Объявляет — std::basic_string<char_type> result;
976 Если (0 == re.regex_id())
978   Если ((0 == (flags & regex_constants::format_no_copy)))
980     Записывает в result значение str
983   Возвращает result
986 Объявляет — Char *end = str + std::char_traits<char_type>::length(str);
987 Вызывает detail::regex_replace_impl(std::back_inserter(result), str, end, re, format, flags)
988 Возвращает result
```

<a id="sym-1770569"></a>

## boost::xpressive::regex_compiler::regex_compiler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 64 · function

```
boost::xpressive::regex_compiler::regex_compiler(RegexTraits const & traits=RegexTraits ())
```

AST · строки 64–73

```
65 Инициализирует — : mark_count_(0) , hidden_mark_count_(0) , traits_(traits) , upper_(0) , self_() , rules_()
72 Записывает в this->upper_ значение lookup_classname(this->rxtraits(), "upper")
```

<a id="sym-1770570"></a>

## boost::xpressive::regex_compiler::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 81 · function

```
locale_type boost::xpressive::regex_compiler::imbue(locale_type loc)
```

AST · строки 81–86

```
83 Объявляет — locale_type oldloc = this->traits_.imbue(loc);
84 Записывает в this->upper_ значение lookup_classname(this->rxtraits(), "upper")
85 Возвращает oldloc
```

<a id="sym-1770571"></a>

## boost::xpressive::regex_compiler::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 93 · function

```
locale_type boost::xpressive::regex_compiler::getloc() const
```

Возвращает результат this->traits_.getloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает this->traits_.getloc()
```

<a id="sym-1770572"></a>

## boost::xpressive::regex_compiler::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 118 · function

```
basic_regex<BidiIter> boost::xpressive::regex_compiler::compile(InputIter begin,InputIter end,flag_type flags=regex_constants::ECMAScript)
```

AST · строки 118–122

```
120 Операция — typedef typename iterator_category<InputIter>::type category;
121 Возвращает this->compile_(begin, end, flags, category())
```

<a id="sym-1770573"></a>

## boost::xpressive::regex_compiler::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 128 · function

```
disable_if<is_pointer<InputRange>,basic_regex<BidiIter>>::type boost::xpressive::regex_compiler::compile(InputRange const & pat,flag_type flags=regex_constants::ECMAScript)
```

AST · строки 128–131

```
130 Возвращает this->compile(boost::begin(pat), boost::end(pat), flags)
```

<a id="sym-1770574"></a>

## boost::xpressive::regex_compiler::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 136 · function

```
basic_regex<BidiIter> boost::xpressive::regex_compiler::compile(char_type const * begin,flag_type flags=regex_constants::ECMAScript)
```

AST · строки 136–141

```
138 Вызывает BOOST_ASSERT(0 != begin)
139 Объявляет — char_type const *end = begin + std::char_traits<char_type>::length(begin);
140 Возвращает this->compile(begin, end, flags)
```

<a id="sym-1770575"></a>

## boost::xpressive::regex_compiler::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 145 · function

```
basic_regex<BidiIter> boost::xpressive::regex_compiler::compile(char_type const * begin,std::size_t size,flag_type flags)
```

AST · строки 145–150

```
147 Вызывает BOOST_ASSERT(0 != begin)
148 Объявляет — char_type const *end = begin + size;
149 Возвращает this->compile(begin, end, flags)
```

<a id="sym-1770576"></a>

## boost::xpressive::regex_compiler::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 161 · function

```
basic_regex<BidiIter> & boost::xpressive::regex_compiler::operator [](string_type const & name)
```

Границы Ctags · строки 161–165

```
163 Вызывает BOOST_ASSERT(!name.empty())
164 Возвращает this->rules_[name]
```

<a id="sym-1770577"></a>

## boost::xpressive::regex_compiler::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 169 · function

```
basic_regex<BidiIter> const & boost::xpressive::regex_compiler::operator [](string_type const & name) const
```

Границы Ctags · строки 169–173

```
171 Вызывает BOOST_ASSERT(!name.empty())
172 Возвращает this->rules_[name]
```

<a id="sym-1770578"></a>

## boost::xpressive::regex_compiler::compile_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 184 · function

```
basic_regex<BidiIter> boost::xpressive::regex_compiler::compile_(FwdIter begin,FwdIter end,flag_type flags,std::forward_iterator_tag)
```

AST · строки 184–230

```
186 Вызывает BOOST_MPL_ASSERT((is_same<char_type, typename iterator_value<FwdIter>::type>))
187 Объявляет — using namespace regex_constants;
188 Вызывает this->reset()
189 Вызывает this->traits_.flags(flags)
191 Объявляет — basic_regex<BidiIter> rextmp, *prex = &rextmp;
192 Объявляет — FwdIter tmp = begin;
195 Объявляет — string_type name;
196 Если (token_group_begin == this->traits_.get_token(tmp, end) && BOOST_XPR_ENSURE_(tmp != end, error_paren, "mismatched parenthesis") && token_rule_assign == this->traits_.get_group_type(tmp, end, name))
200   Записывает в begin значение tmp
201   Вызывает BOOST_XPR_ENSURE_ ( begin != end && token_group_end == this->traits_.get_token(begin, end) , error_paren , "mismatched parenthesis" )
207   Записывает в prex значение &this->rules_[name]
210 Записывает в this->self_ значение detail::core_access<BidiIter>::get_regex_impl(*prex)
213 Объявляет — detail::sequence<BidiIter> seq = this->parse_alternates(begin, end);
214 Вызывает BOOST_XPR_ENSURE_(begin == end, error_paren, "mismatched parenthesis")
217 Обновляет seq операцией += с detail::make_dynamic<BidiIter>(detail::end_matcher())
220 Вызывает detail::common_compile(seq.xpr().matchable(), *this->self_, this->rxtraits())
222 Записывает в this->self_->traits_ значение new detail::traits_holder<RegexTraits>(this->rxtraits())
223 Записывает в this->self_->mark_count_ значение this->mark_count_
224 Записывает в this->self_->hidden_mark_count_ значение this->hidden_mark_count_
227 Вызывает this->self_->tracking_update()
228 Вызывает this->self_.reset()
229 Возвращает *prex
```

<a id="sym-1770579"></a>

## boost::xpressive::regex_compiler::compile_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 236 · function

```
basic_regex<BidiIter> boost::xpressive::regex_compiler::compile_(InputIter begin,InputIter end,flag_type flags,std::input_iterator_tag)
```

AST · строки 236–240

```
238 Объявляет — string_type pat(begin, end);
239 Возвращает this->compile_(boost::begin(pat), boost::end(pat), flags, std::forward_iterator_tag())
```

<a id="sym-1770580"></a>

## boost::xpressive::regex_compiler::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 245 · function

```
void boost::xpressive::regex_compiler::reset()
```

AST · строки 245–250

```
247 Записывает в this->mark_count_ значение 0
248 Записывает в this->hidden_mark_count_ значение 0
249 Вызывает this->traits_.flags(regex_constants::ECMAScript)
```

<a id="sym-1770581"></a>

## boost::xpressive::regex_compiler::rxtraits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 255 · function

```
traits_type & boost::xpressive::regex_compiler::rxtraits()
```

Возвращает результат this->traits_.traits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–258

```
257 Возвращает this->traits_.traits()
```

<a id="sym-1770582"></a>

## boost::xpressive::regex_compiler::rxtraits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 263 · function

```
traits_type const & boost::xpressive::regex_compiler::rxtraits() const
```

Возвращает результат this->traits_.traits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 263–266

```
265 Возвращает this->traits_.traits()
```

<a id="sym-1770583"></a>

## boost::xpressive::regex_compiler::parse_alternates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 272 · function

```
detail::sequence<BidiIter> boost::xpressive::regex_compiler::parse_alternates(FwdIter & begin,FwdIter end)
```

AST · строки 272–293

```
274 Объявляет — using namespace regex_constants;
275 Объявляет — int count = 0;
276 Объявляет — FwdIter tmp = begin;
277 Объявляет — detail::sequence<BidiIter> seq;
279 Тело цикла — do
279   Выбор ветви — switch(++count)
281     Ветка 1
282       Записывает в seq значение this->parse_sequence(tmp, end)
283       Выходит из ближайшего цикла или switch — break;
284     Ветка 2
285       Записывает в seq значение detail::make_dynamic<BidiIter>(alternate_matcher()) | seq
286       Операция — BOOST_FALLTHROUGH
287     Ветка default
288       Обновляет seq операцией |= с this->parse_sequence(tmp, end)
279 Условие продолжения — ((begin = tmp) != end && token_alternate == this->traits_.get_token(tmp, end))
292 Возвращает seq
```

<a id="sym-1770584"></a>

## boost::xpressive::regex_compiler::parse_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 299 · function

```
detail::sequence<BidiIter> boost::xpressive::regex_compiler::parse_group(FwdIter & begin,FwdIter end)
```

AST · строки 299–464

```
301 Объявляет — using namespace regex_constants;
302 Объявляет — int mark_nbr = 0;
303 Объявляет — bool keeper = false;
304 Объявляет — bool lookahead = false;
305 Объявляет — bool lookbehind = false;
306 Объявляет — bool negative = false;
307 Объявляет — string_type name;
309 Объявляет — detail::sequence<BidiIter> seq, seq_end;
310 Объявляет — FwdIter tmp = FwdIter();
312 Объявляет — syntax_option_type old_flags = this->traits_.flags();
314 Выбор ветви — switch(this->traits_.get_group_type(begin, end, name))
316   Ветка token_no_mark
319     Если (token_group_end == this->traits_.get_token(tmp = begin, end))
321       Возвращает this->parse_atom(begin = tmp, end)
323     Выходит из ближайшего цикла или switch — break;
325   Ветка token_negative_lookahead
326     Записывает в negative значение true
327     Операция — BOOST_FALLTHROUGH
328   Ветка token_positive_lookahead
329     Записывает в lookahead значение true
330     Выходит из ближайшего цикла или switch — break;
332   Ветка token_negative_lookbehind
333     Записывает в negative значение true
334     Операция — BOOST_FALLTHROUGH
335   Ветка token_positive_lookbehind
336     Записывает в lookbehind значение true
337     Выходит из ближайшего цикла или switch — break;
339   Ветка token_independent_sub_expression
340     Записывает в keeper значение true
341     Выходит из ближайшего цикла или switch — break;
343   Ветка token_comment
344     Цикл с условием — while(BOOST_XPR_ENSURE_(begin != end, error_paren, "mismatched parenthesis"))
346       Выбор ветви — switch(this->traits_.get_token(begin, end))
348         Ветка token_group_end
349           Возвращает this->parse_atom(begin, end)
350         Ветка token_escape
351           Вызывает BOOST_XPR_ENSURE_(begin != end, error_escape, "incomplete escape sequence")
352           Операция — BOOST_FALLTHROUGH
353         Ветка token_literal
354           Операция — ++begin
355           Выходит из ближайшего цикла или switch — break;
356         Ветка default
357           Выходит из ближайшего цикла или switch — break;
360     Выходит из ближайшего цикла или switch — break;
362   Ветка token_recurse
363     Вызывает BOOST_XPR_ENSURE_ ( begin != end && token_group_end == this->traits_.get_token(begin, end) , error_paren , "mismatched parenthesis" )
369     Возвращает detail::make_dynamic<BidiIter>(detail::regex_byref_matcher<BidiIter>(this->self_))
371   Ветка token_rule_assign
372     Вызывает BOOST_THROW_EXCEPTION( regex_error(error_badrule, "rule assignments must be at the front of the regex") )
375     Выходит из ближайшего цикла или switch — break;
377   Ветка token_rule_ref
379     Операция — typedef detail::core_access<BidiIter> access;
380     Вызывает BOOST_XPR_ENSURE_ ( begin != end && token_group_end == this->traits_.get_token(begin, end) , error_paren , "mismatched parenthesis" )
386     Объявляет — basic_regex<BidiIter> &rex = this->rules_[name];
387     Объявляет — shared_ptr<detail::regex_impl<BidiIter> > impl = access::get_regex_impl(rex);
388     Вызывает this->self_->track_reference(*impl)
389     Возвращает detail::make_dynamic<BidiIter>(detail::regex_byref_matcher<BidiIter>(impl))
392   Ветка token_named_mark
393     Записывает в mark_nbr значение static_cast<int>(++this->mark_count_)
394     Цикл — for(std::size_t i = 0; i < this->self_->named_marks_.size(); ++i)
396       Вызывает BOOST_XPR_ENSURE_(this->self_->named_marks_[i].name_ != name, error_badmark, "named mark already exists")
398     Вызывает this->self_->named_marks_.push_back(detail::named_mark<char_type>(name, this->mark_count_))
399     Записывает в seq значение detail::make_dynamic<BidiIter>(detail::mark_begin_matcher(mark_nbr))
400     Записывает в seq_end значение detail::make_dynamic<BidiIter>(detail::mark_end_matcher(mark_nbr))
401     Выходит из ближайшего цикла или switch — break;
403   Ветка token_named_mark_ref
404     Вызывает BOOST_XPR_ENSURE_ ( begin != end && token_group_end == this->traits_.get_token(begin, end) , error_paren , "mismatched parenthesis" )
410     Цикл — for(std::size_t i = 0; i < this->self_->named_marks_.size(); ++i)
412       Если (this->self_->named_marks_[i].name_ == name)
414         Записывает в mark_nbr значение static_cast<int>(this->self_->named_marks_[i].mark_nbr_)
415         Возвращает detail::make_backref_xpression<BidiIter> ( mark_nbr, this->traits_.flags(), this->rxtraits() )
421     Вызывает BOOST_THROW_EXCEPTION(regex_error(error_badmark, "invalid named back-reference"))
422     Выходит из ближайшего цикла или switch — break;
424   Ветка default
425     Записывает в mark_nbr значение static_cast<int>(++this->mark_count_)
426     Записывает в seq значение detail::make_dynamic<BidiIter>(detail::mark_begin_matcher(mark_nbr))
427     Записывает в seq_end значение detail::make_dynamic<BidiIter>(detail::mark_end_matcher(mark_nbr))
428     Выходит из ближайшего цикла или switch — break;
432 Обновляет seq операцией += с this->parse_alternates(begin, end)
433 Обновляет seq операцией += с seq_end
434 Вызывает BOOST_XPR_ENSURE_ ( begin != end && token_group_end == this->traits_.get_token(begin, end) , error_paren , "mismatched parenthesis" )
441 Операция — typedef detail::shared_matchable<BidiIter> xpr_type;
442 Если (lookahead)
444   Обновляет seq операцией += с detail::make_independent_end_xpression<BidiIter>(seq.pure())
445   Объявляет — detail::lookahead_matcher<xpr_type> lam(seq.xpr(), negative, seq.pure());
446   Записывает в seq значение detail::make_dynamic<BidiIter>(lam)
448 Иначе
448   Если (lookbehind)
450     Обновляет seq операцией += с detail::make_independent_end_xpression<BidiIter>(seq.pure())
451     Объявляет — detail::lookbehind_matcher<xpr_type> lbm(seq.xpr(), seq.width().value(), negative, seq.pure());
452     Записывает в seq значение detail::make_dynamic<BidiIter>(lbm)
454   Иначе
454     Если (keeper)
456       Обновляет seq операцией += с detail::make_independent_end_xpression<BidiIter>(seq.pure())
457       Объявляет — detail::keeper_matcher<xpr_type> km(seq.xpr(), seq.pure());
458       Записывает в seq значение detail::make_dynamic<BidiIter>(km)
462 Вызывает this->traits_.flags(old_flags)
463 Возвращает seq
```

<a id="sym-1770585"></a>

## boost::xpressive::regex_compiler::parse_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 470 · function

```
detail::sequence<BidiIter> boost::xpressive::regex_compiler::parse_charset(FwdIter & begin,FwdIter end)
```

AST · строки 470–483

```
472 Объявляет — detail::compound_charset<traits_type> chset;
475 Вызывает detail::parse_charset(begin, end, chset, this->traits_)
477 Возвращает detail::make_charset_xpression<BidiIter> ( chset , this->rxtraits() , this->traits_.flags() )
```

<a id="sym-1770586"></a>

## boost::xpressive::regex_compiler::parse_atom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 489 · function

```
detail::sequence<BidiIter> boost::xpressive::regex_compiler::parse_atom(FwdIter & begin,FwdIter end)
```

AST · строки 489–588

```
491 Объявляет — using namespace regex_constants;
492 Объявляет — escape_value esc = { 0, 0, 0, detail::escape_char };
493 Объявляет — FwdIter old_begin = begin;
495 Выбор ветви — switch(this->traits_.get_token(begin, end))
497   Ветка token_literal
498     Возвращает detail::make_literal_xpression<BidiIter> ( this->parse_literal(begin, end), this->traits_.flags(), this->rxtraits() )
503   Ветка token_any
504     Возвращает detail::make_any_xpression<BidiIter>(this->traits_.flags(), this->rxtraits())
506   Ветка token_assert_begin_sequence
507     Возвращает detail::make_dynamic<BidiIter>(detail::assert_bos_matcher())
509   Ветка token_assert_end_sequence
510     Возвращает detail::make_dynamic<BidiIter>(detail::assert_eos_matcher())
512   Ветка token_assert_begin_line
513     Возвращает detail::make_assert_begin_line<BidiIter>(this->traits_.flags(), this->rxtraits())
515   Ветка token_assert_end_line
516     Возвращает detail::make_assert_end_line<BidiIter>(this->traits_.flags(), this->rxtraits())
518   Ветка token_assert_word_boundary
519     Возвращает detail::make_assert_word<BidiIter>(detail::word_boundary<mpl::true_>(), this->rxtraits())
521   Ветка token_assert_not_word_boundary
522     Возвращает detail::make_assert_word<BidiIter>(detail::word_boundary<mpl::false_>(), this->rxtraits())
524   Ветка token_assert_word_begin
525     Возвращает detail::make_assert_word<BidiIter>(detail::word_begin(), this->rxtraits())
527   Ветка token_assert_word_end
528     Возвращает detail::make_assert_word<BidiIter>(detail::word_end(), this->rxtraits())
530   Ветка token_escape
531     Записывает в esc значение this->parse_escape(begin, end)
532     Выбор ветви — switch(esc.type_)
534       Ветка detail::escape_mark
535         Возвращает detail::make_backref_xpression<BidiIter> ( esc.mark_nbr_, this->traits_.flags(), this->rxtraits() )
539       Ветка detail::escape_char
540         Возвращает detail::make_char_xpression<BidiIter> ( esc.ch_, this->traits_.flags(), this->rxtraits() )
544       Ветка detail::escape_class
545         Возвращает detail::make_posix_charset_xpression<BidiIter> ( esc.class_ , this->is_upper_(*begin++) , this->traits_.flags() , this->rxtraits() )
554   Ветка token_group_begin
555     Возвращает this->parse_group(begin, end)
557   Ветка token_charset_begin
558     Возвращает this->parse_charset(begin, end)
560   Ветка token_invalid_quantifier
561     Вызывает BOOST_THROW_EXCEPTION(regex_error(error_badrepeat, "quantifier not expected"))
562     Выходит из ближайшего цикла или switch — break;
564   Ветка token_quote_meta_begin
565     Возвращает detail::make_literal_xpression<BidiIter> ( this->parse_quote_meta(begin, end), this->traits_.flags(), this->rxtraits() )
570   Ветка token_quote_meta_end
571     Вызывает BOOST_THROW_EXCEPTION( regex_error( error_escape , "found quote-meta end without corresponding quote-meta begin" ) )
577     Выходит из ближайшего цикла или switch — break;
579   Ветка token_end_of_pattern
580     Выходит из ближайшего цикла или switch — break;
582   Ветка default
583     Записывает в begin значение old_begin
584     Выходит из ближайшего цикла или switch — break;
587 Возвращает detail::sequence<BidiIter>()
```

<a id="sym-1770587"></a>

## boost::xpressive::regex_compiler::parse_quant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 594 · function

```
detail::sequence<BidiIter> boost::xpressive::regex_compiler::parse_quant(FwdIter & begin,FwdIter end)
```

AST · строки 594–619

```
596 Вызывает BOOST_ASSERT(begin != end)
597 Объявляет — detail::quant_spec spec = { 0, 0, false, &this->hidden_mark_count_ };
598 Объявляет — detail::sequence<BidiIter> seq = this->parse_atom(begin, end);
601 Если (!seq.empty() && begin != end && detail::quant_none != seq.quant())
603   Если (this->traits_.get_quant_spec(begin, end, spec))
605     Вызывает BOOST_ASSERT(spec.min_ <= spec.max_)
607     Если (0 == spec.max_)
609       Записывает в seq значение this->parse_quant(begin, end)
611     Иначе
613       Вызывает seq.repeat(spec)
618 Возвращает seq
```

<a id="sym-1770588"></a>

## boost::xpressive::regex_compiler::parse_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 625 · function

```
detail::sequence<BidiIter> boost::xpressive::regex_compiler::parse_sequence(FwdIter & begin,FwdIter end)
```

AST · строки 625–642

```
627 Объявляет — detail::sequence<BidiIter> seq;
629 Цикл с условием — while(begin != end)
631   Объявляет — detail::sequence<BidiIter> seq_quant = this->parse_quant(begin, end);
634   Если (seq_quant.empty())
635     Выходит из ближайшего цикла или switch — break;
638   Обновляет seq операцией += с seq_quant
641 Возвращает seq
```

<a id="sym-1770589"></a>

## boost::xpressive::regex_compiler::parse_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 649 · function

```
string_type boost::xpressive::regex_compiler::parse_literal(FwdIter & begin,FwdIter end)
```

AST · строки 649–685

```
651 Объявляет — using namespace regex_constants;
652 Вызывает BOOST_ASSERT(begin != end)
653 Вызывает BOOST_ASSERT(token_literal == this->traits_.get_token(begin, end))
654 Объявляет — escape_value esc = { 0, 0, 0, detail::escape_char };
655 Объявляет — string_type literal(1, *begin);
657 Цикл — for(FwdIter prev = begin, tmp = ++begin; begin != end; prev = begin, begin = tmp)
659   Объявляет — detail::quant_spec spec = { 0, 0, false, &this->hidden_mark_count_ };
660   Если (this->traits_.get_quant_spec(tmp, end, spec))
662     Если (literal.size() != 1)
664       Записывает в begin значение prev
665       Вызывает literal.erase(boost::prior(literal.end()))
667     Возвращает literal
669   Иначе
669     Выбор ветви — switch(this->traits_.get_token(tmp, end))
671       Ветка token_escape
672         Записывает в esc значение this->parse_escape(tmp, end)
673         Если (detail::escape_char != esc.type_)
673           Возвращает literal
674         Вызывает literal.insert(literal.end(), esc.ch_)
675         Выходит из ближайшего цикла или switch — break;
676       Ветка token_literal
677         Вызывает literal.insert(literal.end(), *tmp++)
678         Выходит из ближайшего цикла или switch — break;
679       Ветка default
680         Возвращает literal
684 Возвращает literal
```

<a id="sym-1770590"></a>

## boost::xpressive::regex_compiler::parse_quote_meta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 692 · function

```
string_type boost::xpressive::regex_compiler::parse_quote_meta(FwdIter & begin,FwdIter end)
```

AST · строки 692–714

```
694 Объявляет — using namespace regex_constants;
695 Объявляет — FwdIter old_begin = begin, old_end;
696 Цикл с условием — while(end != (old_end = begin))
698   Выбор ветви — switch(this->traits_.get_token(begin, end))
700     Ветка token_quote_meta_end
701       Возвращает string_type(old_begin, old_end)
702     Ветка token_escape
703       Вызывает BOOST_XPR_ENSURE_(begin != end, error_escape, "incomplete escape sequence")
704       Операция — BOOST_FALLTHROUGH
705     Ветка token_invalid_quantifier
706     Ветка token_literal
707       Операция — ++begin
708       Выходит из ближайшего цикла или switch — break;
709     Ветка default
710       Выходит из ближайшего цикла или switch — break;
713 Возвращает string_type(old_begin, begin)
```

<a id="sym-1770591"></a>

## boost::xpressive::regex_compiler::parse_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 720 · function

```
escape_value boost::xpressive::regex_compiler::parse_escape(FwdIter & begin,FwdIter end)
```

AST · строки 720–742

```
722 Вызывает BOOST_XPR_ENSURE_(begin != end, regex_constants::error_escape, "incomplete escape sequence")
725 Если (0 < this->rxtraits().value(*begin, 10))
728   Объявляет — FwdIter tmp = begin;
729   Объявляет — int mark_nbr = detail::toi(tmp, end, this->rxtraits(), 10, 999);
732   Если (10 > mark_nbr || mark_nbr <= static_cast<int>(this->mark_count_))
734     Записывает в begin значение tmp
735     Объявляет — escape_value esc = {0, mark_nbr, 0, detail::escape_mark};
736     Возвращает esc
741 Возвращает detail::parse_escape(begin, end, this->traits_)
```

<a id="sym-1770592"></a>

## boost::xpressive::regex_compiler::is_upper_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_compiler.hpp, строка 744 · function

```
bool boost::xpressive::regex_compiler::is_upper_(char_type ch) const
```

AST · строки 744–747

```
746 Возвращает 0 != this->upper_ && this->rxtraits().isctype(ch, this->upper_)
```

<a id="sym-1770593"></a>

## boost::xpressive::regex_constants::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_constants.hpp, строка 240 · function

```
syntax_option_type boost::xpressive::regex_constants::operator &(syntax_option_type b1,syntax_option_type b2)
```

AST · строки 240–244

```
242 Возвращает static_cast<syntax_option_type>( static_cast<int>(b1) & static_cast<int>(b2))
```

<a id="sym-1770594"></a>

## boost::xpressive::regex_constants::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_constants.hpp, строка 247 · function

```
syntax_option_type boost::xpressive::regex_constants::operator |(syntax_option_type b1,syntax_option_type b2)
```

AST · строки 247–250

```
249 Возвращает static_cast<syntax_option_type>(static_cast<int>(b1) | static_cast<int>(b2))
```

<a id="sym-1770595"></a>

## boost::xpressive::regex_constants::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_constants.hpp, строка 253 · function

```
syntax_option_type boost::xpressive::regex_constants::operator ^(syntax_option_type b1,syntax_option_type b2)
```

AST · строки 253–256

```
255 Возвращает static_cast<syntax_option_type>(static_cast<int>(b1) ^ static_cast<int>(b2))
```

<a id="sym-1770596"></a>

## boost::xpressive::regex_constants::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_constants.hpp, строка 259 · function

```
syntax_option_type boost::xpressive::regex_constants::operator ~(syntax_option_type b)
```

AST · строки 259–262

```
261 Возвращает static_cast<syntax_option_type>(~static_cast<int>(b))
```

<a id="sym-1770597"></a>

## boost::xpressive::regex_constants::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_constants.hpp, строка 265 · function

```
match_flag_type boost::xpressive::regex_constants::operator &(match_flag_type b1,match_flag_type b2)
```

AST · строки 265–268

```
267 Возвращает static_cast<match_flag_type>(static_cast<int>(b1) & static_cast<int>(b2))
```

<a id="sym-1770598"></a>

## boost::xpressive::regex_constants::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_constants.hpp, строка 271 · function

```
match_flag_type boost::xpressive::regex_constants::operator |(match_flag_type b1,match_flag_type b2)
```

AST · строки 271–274

```
273 Возвращает static_cast<match_flag_type>(static_cast<int>(b1) | static_cast<int>(b2))
```

<a id="sym-1770599"></a>

## boost::xpressive::regex_constants::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_constants.hpp, строка 277 · function

```
match_flag_type boost::xpressive::regex_constants::operator ^(match_flag_type b1,match_flag_type b2)
```

AST · строки 277–280

```
279 Возвращает static_cast<match_flag_type>(static_cast<int>(b1) ^ static_cast<int>(b2))
```

<a id="sym-1770600"></a>

## boost::xpressive::regex_constants::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_constants.hpp, строка 283 · function

```
match_flag_type boost::xpressive::regex_constants::operator ~(match_flag_type b)
```

AST · строки 283–286

```
285 Возвращает static_cast<match_flag_type>(~static_cast<int>(b))
```

<a id="sym-1770601"></a>

## boost::xpressive::regex_error::regex_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_error.hpp, строка 56 · function

```
boost::xpressive::regex_error::regex_error(regex_constants::error_type code,char const * str="")
```

AST · строки 56–61

```
57 Инициализирует — : std::runtime_error(str) , boost::exception() , code_(code)
60 Пустое тело функции.
```

<a id="sym-1770602"></a>

## boost::xpressive::regex_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_error.hpp, строка 66 · function

```
regex_constants::error_type boost::xpressive::regex_error::code() const
```

AST · строки 66–69

```
68 Возвращает this->code_
```

<a id="sym-1770603"></a>

## boost::xpressive::regex_error::~regex_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_error.hpp, строка 73 · function

```
boost::xpressive::regex_error::~regex_error()
```

AST · строки 73–74

```
74 Пустое тело функции.
```

<a id="sym-1770604"></a>

## boost::xpressive::detail::ensure_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_error.hpp, строка 83 · function

```
bool boost::xpressive::detail::ensure_(bool cond,regex_constants::error_type code,char const * msg,char const * fun,char const * file,unsigned long line)
```

AST · строки 83–106

```
92 Если (!cond)
94   Ветка препроцессора — #ifndef BOOST_EXCEPTION_DISABLE
95     Вызывает boost::throw_exception( boost::xpressive::regex_error(code, msg) << boost::throw_function(fun) << boost::throw_file(file) << boost::throw_line((int)line) )
101     Ветка препроцессора — #else
102       Вызывает boost::throw_exception(boost::xpressive::regex_error(code, msg))
105 Возвращает true
```

<a id="sym-1770605"></a>

## boost::xpressive::detail::regex_iterator_impl::regex_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 37 · function

```
boost::xpressive::detail::regex_iterator_impl::regex_iterator_impl(BidiIter begin,BidiIter cur,BidiIter end,BidiIter next_search,basic_regex<BidiIter> const & rex,regex_constants::match_flag_type flags,bool not_null=false)
```

AST · строки 37–55

```
47 Инициализирует — : rex_(rex) , what_() , state_(begin, end, what_, *access::get_regex_impl(rex_), flags) , flags_(flags) , not_null_(not_null)
53 Записывает в this->state_.cur_ значение cur
54 Записывает в this->state_.next_search_ значение next_search
```

<a id="sym-1770606"></a>

## boost::xpressive::detail::regex_iterator_impl::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 57 · function

```
bool boost::xpressive::detail::regex_iterator_impl::next()
```

AST · строки 57–72

```
59 Вызывает this->state_.reset(this->what_, *access::get_regex_impl(this->rex_))
60 Если (!regex_search_impl(this->state_, this->rex_, this->not_null_))
62   Возвращает false
66 Вызывает access::set_base(this->what_, this->state_.begin_)
68 Записывает в this->state_.cur_ значение this->state_.next_search_ = this->what_[0].second
69 Записывает в this->not_null_ значение (0 == this->what_.length())
71 Возвращает true
```

<a id="sym-1770607"></a>

## boost::xpressive::detail::regex_iterator_impl::equal_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 74 · function

```
bool boost::xpressive::detail::regex_iterator_impl::equal_to(regex_iterator_impl<BidiIter> const & that) const
```

AST · строки 74–82

```
76 Возвращает this->rex_.regex_id() == that.rex_.regex_id() && this->state_.begin_ == that.state_.begin_ && this->state_.cur_ == that.state_.cur_ && this->state_.end_ == that.state_.end_ && this->flags_ == that.flags_
```

<a id="sym-1770608"></a>

## boost::xpressive::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 109 · function

```
boost::xpressive::regex_iterator::regex_iterator()
```

AST · строки 109–112

```
110 Инициализирует — : impl_()
111 Пустое тело функции.
```

<a id="sym-1770609"></a>

## boost::xpressive::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 114 · function

```
boost::xpressive::regex_iterator::regex_iterator(BidiIter begin,BidiIter end,basic_regex<BidiIter> const & rex,regex_constants::match_flag_type flags=regex_constants::match_default)
```

AST · строки 114–128

```
121 Инициализирует — : impl_()
123 Если (0 != rex.regex_id())
125   Записывает в this->impl_ значение new impl_type_(begin, begin, end, begin, rex, flags)
126   Вызывает this->next_()
```

<a id="sym-1770610"></a>

## boost::xpressive::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 131 · function

```
boost::xpressive::regex_iterator::regex_iterator(BidiIter begin,BidiIter end,basic_regex<BidiIter> const & rex,detail::let_<LetExpr> const & args,regex_constants::match_flag_type flags=regex_constants::match_default)
```

AST · строки 131–147

```
139 Инициализирует — : impl_()
141 Если (0 != rex.regex_id())
143   Записывает в this->impl_ значение new impl_type_(begin, begin, end, begin, rex, flags)
144   Вызывает detail::bind_args(args, this->impl_->what_)
145   Вызывает this->next_()
```

<a id="sym-1770611"></a>

## boost::xpressive::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 149 · function

```
boost::xpressive::regex_iterator::regex_iterator(regex_iterator<BidiIter> const & that)
```

AST · строки 149–152

```
150 Инициализирует — : impl_(that.impl_)
151 Пустое тело функции.
```

<a id="sym-1770612"></a>

## boost::xpressive::regex_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 154 · function

```
regex_iterator<BidiIter> & boost::xpressive::regex_iterator::operator =(regex_iterator<BidiIter> const & that)
```

Границы Ctags · строки 154–158

```
156 Записывает в this->impl_ значение that.impl_
157 Возвращает *this
```

<a id="sym-1770613"></a>

## boost::xpressive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 160 · function

```
bool boost::xpressive::operator ==(regex_iterator<BidiIter> const & left,regex_iterator<BidiIter> const & right)
```

AST · строки 160–168

```
162 Если (!left.impl_ || !right.impl_)
164   Возвращает !left.impl_ && !right.impl_
167 Возвращает left.impl_->equal_to(*right.impl_)
```

<a id="sym-1770614"></a>

## boost::xpressive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 170 · function

```
bool boost::xpressive::operator !=(regex_iterator<BidiIter> const & left,regex_iterator<BidiIter> const & right)
```

AST · строки 170–173

```
172 Возвращает !(left == right)
```

<a id="sym-1770615"></a>

## boost::xpressive::regex_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 175 · function

```
value_type const & boost::xpressive::regex_iterator::operator *() const
```

Границы Ctags · строки 175–178

```
177 Возвращает this->impl_->what_
```

<a id="sym-1770616"></a>

## boost::xpressive::regex_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 180 · function

```
value_type const * boost::xpressive::regex_iterator::operator ->() const
```

Применяет унарный оператор & к this->impl_->what_ и возвращает результат.

AST · строки 180–183

```
182 Возвращает &this->impl_->what_
```

<a id="sym-1770617"></a>

## boost::xpressive::regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 207 · function

```
regex_iterator<BidiIter> & boost::xpressive::regex_iterator::operator ++()
```

Границы Ctags · строки 207–212

```
209 Вызывает this->fork_()
210 Вызывает this->next_()
211 Возвращает *this
```

<a id="sym-1770618"></a>

## boost::xpressive::regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 214 · function

```
regex_iterator<BidiIter> boost::xpressive::regex_iterator::operator ++(int)
```

AST · строки 214–219

```
216 Объявляет — regex_iterator<BidiIter> tmp(*this);
217 Операция — ++*this
218 Возвращает tmp
```

<a id="sym-1770619"></a>

## boost::xpressive::regex_iterator::fork_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 224 · function

```
void boost::xpressive::regex_iterator::fork_()
```

AST · строки 224–243

```
226 Если (1 != this->impl_->use_count())
229   Объявляет — impl_type_ *that = this->impl_.get();
230   Записывает в this->impl_ значение new impl_type_ ( that->state_.begin_ , that->state_.cur_ , that->state_.end_ , that->state_.next_search_ , that->rex_ , that->flags_ , that->not_null_ )
240   Записывает в detail::core_access<BidiIter>::get_action_args(this->impl_->what_) значение detail::core_access<BidiIter>::get_action_args(that->what_)
```

<a id="sym-1770620"></a>

## boost::xpressive::regex_iterator::next_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_iterator.hpp, строка 246 · function

```
void boost::xpressive::regex_iterator::next_()
```

AST · строки 246–253

```
248 Вызывает BOOST_ASSERT(this->impl_ && 1 == this->impl_->use_count())
249 Если (!this->impl_->next())
251   Записывает в this->impl_ значение 0
```

<a id="sym-1770621"></a>

## boost::xpressive::detail::push_back::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 55 · function

```
int boost::xpressive::detail::push_back::operator ()(Subs & subs,int i) const
```

AST · строки 55–59

```
57 Вызывает subs.push_back(i)
58 Возвращает i
```

<a id="sym-1770622"></a>

## boost::xpressive::detail::mark_number::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 67 · function

```
int boost::xpressive::detail::mark_number::operator ()(Expr const & expr) const
```

AST · строки 67–70

```
69 Возвращает expr.mark_number_
```

<a id="sym-1770623"></a>

## boost::xpressive::detail::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 92 · function

```
boost::xpressive::detail::to_vector(Subs const & subs)
```

AST · строки 92–97

```
94 Объявляет — std::vector<int> subs_;
95 Вызывает SubMatchList()(subs, 0, subs_)
96 Возвращает subs_
```

<a id="sym-1770624"></a>

## boost::xpressive::detail::skip_primitives::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 120 · function

```
result_type boost::xpressive::detail::skip_primitives::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param) const
```

AST · строки 120–128

```
126 Объявляет — result_type that = {{{state}}, expr};
127 Возвращает that
```

<a id="sym-1770625"></a>

## boost::xpressive::detail::skip_directive::skip_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 159 · function

```
boost::xpressive::detail::skip_directive::skip_directive(Skip const & skip)
```

AST · строки 159–161

```
160 Инициализирует — : skip_(proto::as_expr(skip))
161 Пустое тело функции.
```

<a id="sym-1770626"></a>

## boost::xpressive::detail::skip_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 187 · function

```
result<skip_directive (Expr)>::type boost::xpressive::detail::skip_directive::operator ()(Expr const & expr) const
```

AST с фрагментами · строки 187–196

```
189 Объявляет — mpl::void_ ignore;
190 Операция — typedef result<skip_directive(Expr)> result_fun;
191 Объявляет — typename result_fun::type that = { typename result_fun::skip_transform()(proto::as_expr(expr), this->skip_, ignore) , {skip_} };
195 Возвращает that
```

<a id="sym-1770627"></a>

## boost::xpressive::mark_tag::make_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 545 · function

```
detail::basic_mark_tag boost::xpressive::mark_tag::make_tag(int mark_nbr)
```

AST · строки 545–549

```
547 Объявляет — detail::basic_mark_tag mark = {{mark_nbr}};
548 Возвращает mark
```

<a id="sym-1770628"></a>

## boost::xpressive::mark_tag::mark_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 556 · function

```
boost::xpressive::mark_tag::mark_tag(int mark_nbr)
```

AST · строки 556–561

```
557 Инициализирует — : base_type(mark_tag::make_tag(mark_nbr))
560 Вызывает BOOST_ASSERT(mark_nbr > 0)
```

<a id="sym-1770629"></a>

## boost::xpressive::mark_tag::operator detail::basic_mark_tag const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 564 · function

```
boost::xpressive::mark_tag::operator detail::basic_mark_tag const&() const
```

Возвращает результат this->proto_base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 564–567

```
566 Возвращает this->proto_base()
```

<a id="sym-1770630"></a>

## boost::xpressive::icase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 617 · function

```
detail::unspecified boost::xpressive::icase(Expr const & expr)
```

AST · строки 617–617

```
617 Возвращает 0
```

<a id="sym-1770631"></a>

## boost::xpressive::as_xpr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 633 · function

```
detail::unspecified boost::xpressive::as_xpr(Literal const & literal)
```

AST · строки 633–633

```
633 Возвращает 0
```

<a id="sym-1770632"></a>

## boost::xpressive::by_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 644 · function

```
proto::terminal<reference_wrapper<basic_regex<BidiIter> const>>::type const boost::xpressive::by_ref(basic_regex<BidiIter> const & rex)
```

AST · строки 644–648

```
646 Объявляет — reference_wrapper<basic_regex<BidiIter> const> ref(rex);
647 Возвращает proto::terminal<reference_wrapper<basic_regex<BidiIter> const> >::type::make(ref)
```

<a id="sym-1770633"></a>

## boost::xpressive::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 659 · function

```
proto::terminal<detail::range_placeholder<Char>>::type const boost::xpressive::range(Char ch_min,Char ch_max)
```

AST · строки 659–663

```
661 Объявляет — detail::range_placeholder<Char> that = {ch_min, ch_max, false};
662 Возвращает proto::terminal<detail::range_placeholder<Char> >::type::make(that)
```

<a id="sym-1770634"></a>

## boost::xpressive::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 675 · function

```
proto::result_of::make_expr<proto::tag::logical_not,proto::default_domain,Expr const &>::type const boost::xpressive::optional(Expr const & expr)
```

AST · строки 675–681

```
677 Возвращает proto::make_expr< proto::tag::logical_not , proto::default_domain >(boost::ref(expr))
```

<a id="sym-1770635"></a>

## boost::xpressive::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 700 · function

```
proto::result_of::make_expr<detail::generic_quant_tag<Min,Max>,proto::default_domain,Expr const &>::type const boost::xpressive::repeat(Expr const & expr)
```

AST · строки 700–706

```
702 Возвращает proto::make_expr< detail::generic_quant_tag<Min, Max> , proto::default_domain >(boost::ref(expr))
```

<a id="sym-1770636"></a>

## boost::xpressive::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 716 · function

```
proto::result_of::make_expr<detail::generic_quant_tag<Count,Count>,proto::default_domain,Expr2 const &>::type const boost::xpressive::repeat(Expr2 const & expr2)
```

AST · строки 716–722

```
718 Возвращает proto::make_expr< detail::generic_quant_tag<Count, Count> , proto::default_domain >(boost::ref(expr2))
```

<a id="sym-1770637"></a>

## boost::xpressive::keep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 740 · function

```
proto::result_of::make_expr<detail::keeper_tag,proto::default_domain,Expr const &>::type const boost::xpressive::keep(Expr const & expr)
```

AST · строки 740–746

```
742 Возвращает proto::make_expr< detail::keeper_tag , proto::default_domain >(boost::ref(expr))
```

<a id="sym-1770638"></a>

## boost::xpressive::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 767 · function

```
proto::result_of::make_expr<detail::lookahead_tag,proto::default_domain,Expr const &>::type const boost::xpressive::before(Expr const & expr)
```

AST · строки 767–773

```
769 Возвращает proto::make_expr< detail::lookahead_tag , proto::default_domain >(boost::ref(expr))
```

<a id="sym-1770639"></a>

## boost::xpressive::after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 796 · function

```
proto::result_of::make_expr<detail::lookbehind_tag,proto::default_domain,Expr const &>::type const boost::xpressive::after(Expr const & expr)
```

AST · строки 796–802

```
798 Возвращает proto::make_expr< detail::lookbehind_tag , proto::default_domain >(boost::ref(expr))
```

<a id="sym-1770640"></a>

## boost::xpressive::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 816 · function

```
detail::modifier_op<detail::locale_modifier<Locale>> const boost::xpressive::imbue(Locale const & loc)
```

AST · строки 816–824

```
818 Объявляет — detail::modifier_op<detail::locale_modifier<Locale> > mod = { detail::locale_modifier<Locale>(loc) , regex_constants::ECMAScript };
823 Возвращает mod
```

<a id="sym-1770641"></a>

## boost::xpressive::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 873 · function

```
detail::skip_directive<Skip> boost::xpressive::skip(Skip const & skip)
```

AST · строки 873–876

```
875 Возвращает detail::skip_directive<Skip>(skip)
```

<a id="sym-1770642"></a>

## boost::xpressive::detail::ignore_unused_regex_primitives

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_primitives.hpp, строка 880 · function

```
void boost::xpressive::detail::ignore_unused_regex_primitives()
```

AST · строки 880–922

```
882 Вызывает detail::ignore_unused(repeat_max)
883 Вызывает detail::ignore_unused(inf)
884 Вызывает detail::ignore_unused(epsilon)
885 Вызывает detail::ignore_unused(nil)
886 Вызывает detail::ignore_unused(alnum)
887 Вызывает detail::ignore_unused(bos)
888 Вызывает detail::ignore_unused(eos)
889 Вызывает detail::ignore_unused(bol)
890 Вызывает detail::ignore_unused(eol)
891 Вызывает detail::ignore_unused(bow)
892 Вызывает detail::ignore_unused(eow)
893 Вызывает detail::ignore_unused(_b)
894 Вызывает detail::ignore_unused(_w)
895 Вызывает detail::ignore_unused(_d)
896 Вызывает detail::ignore_unused(_s)
897 Вызывает detail::ignore_unused(_n)
898 Вызывает detail::ignore_unused(_ln)
899 Вызывает detail::ignore_unused(_)
900 Вызывает detail::ignore_unused(self)
901 Вызывает detail::ignore_unused(set)
902 Вызывает detail::ignore_unused(s0)
903 Вызывает detail::ignore_unused(s1)
904 Вызывает detail::ignore_unused(s2)
905 Вызывает detail::ignore_unused(s3)
906 Вызывает detail::ignore_unused(s4)
907 Вызывает detail::ignore_unused(s5)
908 Вызывает detail::ignore_unused(s6)
909 Вызывает detail::ignore_unused(s7)
910 Вызывает detail::ignore_unused(s8)
911 Вызывает detail::ignore_unused(s9)
912 Вызывает detail::ignore_unused(a1)
913 Вызывает detail::ignore_unused(a2)
914 Вызывает detail::ignore_unused(a3)
915 Вызывает detail::ignore_unused(a4)
916 Вызывает detail::ignore_unused(a5)
917 Вызывает detail::ignore_unused(a6)
918 Вызывает detail::ignore_unused(a7)
919 Вызывает detail::ignore_unused(a8)
920 Вызывает detail::ignore_unused(a9)
921 Вызывает detail::ignore_unused(as_xpr)
```

<a id="sym-1770643"></a>

## boost::xpressive::detail::regex_token_iterator_impl::regex_token_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 37 · function

```
boost::xpressive::detail::regex_token_iterator_impl::regex_token_iterator_impl(BidiIter begin,BidiIter cur,BidiIter end,BidiIter next_search,basic_regex<BidiIter> const & rex,regex_constants::match_flag_type flags=regex_constants::match_default,std::vector<int> subs=std::vector<int> (1,0),int n=-2,bool not_null=false)
```

AST · строки 37–56

```
49 Инициализирует — : iter_(begin, cur, end, next_search, rex, flags, not_null) , result_() , n_((-2 == n) ? (int)subs.size() - 1 : n) , subs_()
54 Вызывает BOOST_ASSERT(0 != subs.size())
55 Вызывает this->subs_.swap(subs)
```

<a id="sym-1770644"></a>

## boost::xpressive::detail::regex_token_iterator_impl::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 58 · function

```
bool boost::xpressive::detail::regex_token_iterator_impl::next()
```

AST · строки 58–78

```
60 Если (-1 != this->n_)
62   Объявляет — BidiIter cur = this->iter_.state_.cur_;
63   Если (0 != (++this->n_ %= (int)this->subs_.size()) || this->iter_.next())
65     Записывает в this->result_ значение (-1 == this->subs_[ this->n_ ]) ? this->iter_.what_.prefix() : this->iter_.what_[ this->subs_[ this->n_ ] ]
68     Возвращает true
70   Иначе
70     Если (-1 == this->subs_[ this->n_-- ] && cur != this->iter_.state_.end_)
72       Записывает в this->result_ значение value_type(cur, this->iter_.state_.end_, true)
73       Возвращает true
77 Возвращает false
```

<a id="sym-1770645"></a>

## boost::xpressive::detail::regex_token_iterator_impl::equal_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 80 · function

```
bool boost::xpressive::detail::regex_token_iterator_impl::equal_to(regex_token_iterator_impl<BidiIter> const & that) const
```

AST · строки 80–83

```
82 Возвращает this->iter_.equal_to(that.iter_) && this->n_ == that.n_
```

<a id="sym-1770646"></a>

## boost::xpressive::detail::get_mark_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 91 · function

```
int boost::xpressive::detail::get_mark_number(int i)
```

AST · строки 91–94

```
93 Возвращает i
```

<a id="sym-1770647"></a>

## boost::xpressive::detail::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 96 · function

```
std::vector<int> boost::xpressive::detail::to_vector(int subs)
```

AST · строки 96–99

```
98 Возвращает std::vector<int>(1, subs)
```

<a id="sym-1770648"></a>

## boost::xpressive::detail::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 101 · function

```
std::vector<int> const & boost::xpressive::detail::to_vector(std::vector<int> const & subs)
```

Границы Ctags · строки 101–104

```
103 Возвращает subs
```

<a id="sym-1770649"></a>

## boost::xpressive::detail::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 107 · function

```
std::vector<int> boost::xpressive::detail::to_vector(Int const (& sub_matches)[Size])
```

AST · строки 107–118

```
111 Объявляет — std::size_t const size = Size - is_same<Int, char>::value;
112 Объявляет — std::vector<int> vect(size);
113 Цикл — for(std::size_t i = 0; i < size; ++i)
115   Записывает в vect[i] значение get_mark_number(sub_matches[i])
117 Возвращает vect
```

<a id="sym-1770650"></a>

## boost::xpressive::detail::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 121 · function

```
std::vector<int> boost::xpressive::detail::to_vector(std::vector<Int> const & sub_matches)
```

AST · строки 121–125

```
123 Вызывает BOOST_MPL_ASSERT((is_convertible<Int, int>))
124 Возвращает std::vector<int>(sub_matches.begin(), sub_matches.end())
```

<a id="sym-1770651"></a>

## boost::xpressive::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 147 · function

```
boost::xpressive::regex_token_iterator::regex_token_iterator()
```

AST · строки 147–150

```
148 Инициализирует — : impl_()
149 Пустое тело функции.
```

<a id="sym-1770652"></a>

## boost::xpressive::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 156 · function

```
boost::xpressive::regex_token_iterator::regex_token_iterator(BidiIter begin,BidiIter end,basic_regex<BidiIter> const & rex)
```

AST · строки 156–169

```
162 Инициализирует — : impl_()
164 Если (0 != rex.regex_id())
166   Записывает в this->impl_ значение new impl_type_(begin, begin, end, begin, rex)
167   Вызывает this->next_()
```

<a id="sym-1770653"></a>

## boost::xpressive::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 177 · function

```
boost::xpressive::regex_token_iterator::regex_token_iterator(BidiIter begin,BidiIter end,basic_regex<BidiIter> const & rex,detail::let_<LetExpr> const & args)
```

AST · строки 177–192

```
184 Инициализирует — : impl_()
186 Если (0 != rex.regex_id())
188   Записывает в this->impl_ значение new impl_type_(begin, begin, end, begin, rex)
189   Вызывает detail::bind_args(args, this->impl_->iter_.what_)
190   Вызывает this->next_()
```

<a id="sym-1770654"></a>

## boost::xpressive::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 203 · function

```
boost::xpressive::regex_token_iterator::regex_token_iterator(BidiIter begin,BidiIter end,basic_regex<BidiIter> const & rex,Subs const & subs,regex_constants::match_flag_type flags=regex_constants::match_default)
```

AST · строки 203–218

```
211 Инициализирует — : impl_()
213 Если (0 != rex.regex_id())
215   Записывает в this->impl_ значение new impl_type_(begin, begin, end, begin, rex, flags, detail::to_vector(subs))
216   Вызывает this->next_()
```

<a id="sym-1770655"></a>

## boost::xpressive::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 230 · function

```
boost::xpressive::regex_token_iterator::regex_token_iterator(BidiIter begin,BidiIter end,basic_regex<BidiIter> const & rex,Subs const & subs,detail::let_<LetExpr> const & args,regex_constants::match_flag_type flags=regex_constants::match_default)
```

AST · строки 230–247

```
239 Инициализирует — : impl_()
241 Если (0 != rex.regex_id())
243   Записывает в this->impl_ значение new impl_type_(begin, begin, end, begin, rex, flags, detail::to_vector(subs))
244   Вызывает detail::bind_args(args, this->impl_->iter_.what_)
245   Вызывает this->next_()
```

<a id="sym-1770656"></a>

## boost::xpressive::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 250 · function

```
boost::xpressive::regex_token_iterator::regex_token_iterator(regex_token_iterator<BidiIter> const & that)
```

AST · строки 250–253

```
251 Инициализирует — : impl_(that.impl_)
252 Пустое тело функции.
```

<a id="sym-1770657"></a>

## boost::xpressive::regex_token_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 256 · function

```
regex_token_iterator<BidiIter> & boost::xpressive::regex_token_iterator::operator =(regex_token_iterator<BidiIter> const & that)
```

Границы Ctags · строки 256–260

```
258 Записывает в this->impl_ значение that.impl_
259 Возвращает *this
```

<a id="sym-1770658"></a>

## boost::xpressive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 262 · function

```
bool boost::xpressive::operator ==(regex_token_iterator<BidiIter> const & left,regex_token_iterator<BidiIter> const & right)
```

AST · строки 262–270

```
264 Если (!left.impl_ || !right.impl_)
266   Возвращает !left.impl_ && !right.impl_
269 Возвращает left.impl_->equal_to(*right.impl_)
```

<a id="sym-1770659"></a>

## boost::xpressive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 272 · function

```
bool boost::xpressive::operator !=(regex_token_iterator<BidiIter> const & left,regex_token_iterator<BidiIter> const & right)
```

AST · строки 272–275

```
274 Возвращает !(left == right)
```

<a id="sym-1770660"></a>

## boost::xpressive::regex_token_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 277 · function

```
value_type const & boost::xpressive::regex_token_iterator::operator *() const
```

Границы Ctags · строки 277–280

```
279 Возвращает this->impl_->result_
```

<a id="sym-1770661"></a>

## boost::xpressive::regex_token_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 282 · function

```
value_type const * boost::xpressive::regex_token_iterator::operator ->() const
```

Применяет унарный оператор & к this->impl_->result_ и возвращает результат.

AST · строки 282–285

```
284 Возвращает &this->impl_->result_
```

<a id="sym-1770662"></a>

## boost::xpressive::regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 303 · function

```
regex_token_iterator<BidiIter> & boost::xpressive::regex_token_iterator::operator ++()
```

Границы Ctags · строки 303–308

```
305 Вызывает this->fork_()
306 Вызывает this->next_()
307 Возвращает *this
```

<a id="sym-1770663"></a>

## boost::xpressive::regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 310 · function

```
regex_token_iterator<BidiIter> boost::xpressive::regex_token_iterator::operator ++(int)
```

AST · строки 310–315

```
312 Объявляет — regex_token_iterator<BidiIter> tmp(*this);
313 Операция — ++*this
314 Возвращает tmp
```

<a id="sym-1770664"></a>

## boost::xpressive::regex_token_iterator::fork_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 320 · function

```
void boost::xpressive::regex_token_iterator::fork_()
```

AST · строки 320–355

```
322 Если (1 != this->impl_->use_count())
324   Объявляет — intrusive_ptr<impl_type_> clone = new impl_type_ ( this->impl_->iter_.state_.begin_ , this->impl_->iter_.state_.cur_ , this->impl_->iter_.state_.end_ , this->impl_->iter_.state_.next_search_ , this->impl_->iter_.rex_ , this->impl_->iter_.flags_ , this->impl_->subs_ , this->impl_->n_ , this->impl_->iter_.not_null_ );
340   Если (-1 != this->impl_->n_ && this->impl_->n_ + 1 != static_cast<int>(this->impl_->subs_.size()))
344     Записывает в clone->iter_.what_ значение this->impl_->iter_.what_
346   Иначе
349     Записывает в detail::core_access<BidiIter>::get_action_args(clone->iter_.what_) значение detail::core_access<BidiIter>::get_action_args(this->impl_->iter_.what_)
353   Вызывает this->impl_.swap(clone)
```

<a id="sym-1770665"></a>

## boost::xpressive::regex_token_iterator::next_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_token_iterator.hpp, строка 358 · function

```
void boost::xpressive::regex_token_iterator::next_()
```

AST · строки 358–365

```
360 Вызывает BOOST_ASSERT(this->impl_ && 1 == this->impl_->use_count())
361 Если (!this->impl_->next())
363   Записывает в this->impl_ значение 0
```

<a id="sym-1770666"></a>

## boost::xpressive::regex_traits::regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_traits.hpp, строка 79 · function

```
boost::xpressive::regex_traits::regex_traits()
```

AST · строки 79–82

```
80 Инициализирует — : Impl()
81 Пустое тело функции.
```

<a id="sym-1770667"></a>

## boost::xpressive::regex_traits::regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_traits.hpp, строка 84 · function

```
boost::xpressive::regex_traits::regex_traits(locale_type const & loc)
```

AST · строки 84–87

```
85 Инициализирует — : Impl(loc)
86 Пустое тело функции.
```

<a id="sym-1770668"></a>

## boost::xpressive::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/regex_traits.hpp, строка 95 · function

```
Traits::char_class_type boost::xpressive::lookup_classname(Traits const & traits,char const (& cname)[N],bool icase)
```

AST · строки 95–103

```
97 Объявляет — typename Traits::char_type name[N] = {0};
98 Цикл — for(std::size_t j = 0; j < N-1; ++j)
100   Записывает в name[j] значение traits.widen(cname[j])
102 Возвращает traits.lookup_classname(name, name + N - 1, icase)
```

<a id="sym-1770669"></a>

## boost::xpressive::sub_match::sub_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 78 · function

```
boost::xpressive::sub_match::sub_match()
```

AST · строки 78–82

```
79 Инициализирует — : std::pair<BidiIter, BidiIter>() , matched(false)
81 Пустое тело функции.
```

<a id="sym-1770670"></a>

## boost::xpressive::sub_match::sub_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 84 · function

```
boost::xpressive::sub_match::sub_match(BidiIter first,BidiIter second,bool matched_=false)
```

AST · строки 84–88

```
85 Инициализирует — : std::pair<BidiIter, BidiIter>(first, second) , matched(matched_)
87 Пустое тело функции.
```

<a id="sym-1770671"></a>

## boost::xpressive::sub_match::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 90 · function

```
string_type boost::xpressive::sub_match::str() const
```

AST · строки 90–93

```
92 Возвращает this->matched ? string_type(this->first, this->second) : string_type()
```

<a id="sym-1770672"></a>

## boost::xpressive::sub_match::operator string_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 95 · function

```
boost::xpressive::sub_match::operator string_type() const
```

Границы Ctags · строки 95–98

```
97 Возвращает this->matched ? string_type(this->first, this->second) : string_type()
```

<a id="sym-1770673"></a>

## boost::xpressive::sub_match::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 100 · function

```
difference_type boost::xpressive::sub_match::length() const
```

AST · строки 100–103

```
102 Возвращает this->matched ? std::distance(this->first, this->second) : 0
```

<a id="sym-1770674"></a>

## boost::xpressive::sub_match::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 105 · function

```
boost::xpressive::sub_match::operator bool_type() const
```

Границы Ctags · строки 105–108

```
107 Возвращает this->matched ? &dummy::i_ : 0
```

<a id="sym-1770675"></a>

## boost::xpressive::sub_match::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 110 · function

```
bool boost::xpressive::sub_match::operator !() const
```

Возвращает результат применения оператора ! к this->matched.

AST · строки 110–113

```
112 Возвращает !this->matched
```

<a id="sym-1770676"></a>

## boost::xpressive::sub_match::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 118 · function

```
int boost::xpressive::sub_match::compare(string_type const & str) const
```

AST · строки 118–121

```
120 Возвращает this->str().compare(str)
```

<a id="sym-1770677"></a>

## boost::xpressive::sub_match::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 125 · function

```
int boost::xpressive::sub_match::compare(sub_match const & sub) const
```

AST · строки 125–128

```
127 Возвращает this->str().compare(sub.str())
```

<a id="sym-1770678"></a>

## boost::xpressive::sub_match::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 132 · function

```
int boost::xpressive::sub_match::compare(value_type const * ptr) const
```

AST · строки 132–135

```
134 Возвращает this->str().compare(ptr)
```

<a id="sym-1770679"></a>

## boost::xpressive::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 147 · function

```
BidiIter boost::xpressive::range_begin(sub_match<BidiIter> & sub)
```

AST · строки 147–150

```
149 Возвращает sub.first
```

<a id="sym-1770680"></a>

## boost::xpressive::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 155 · function

```
BidiIter boost::xpressive::range_begin(sub_match<BidiIter> const & sub)
```

AST · строки 155–158

```
157 Возвращает sub.first
```

<a id="sym-1770681"></a>

## boost::xpressive::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 166 · function

```
BidiIter boost::xpressive::range_end(sub_match<BidiIter> & sub)
```

AST · строки 166–169

```
168 Возвращает sub.second
```

<a id="sym-1770682"></a>

## boost::xpressive::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 174 · function

```
BidiIter boost::xpressive::range_end(sub_match<BidiIter> const & sub)
```

AST · строки 174–177

```
176 Возвращает sub.second
```

<a id="sym-1770683"></a>

## boost::xpressive::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 185 · function

```
std::basic_ostream<Char,Traits> & boost::xpressive::operator <<(std::basic_ostream<Char,Traits> & sout,sub_match<BidiIter> const & sub)
```

Границы Ctags · строки 185–203

```
191 Операция — typedef typename iterator_value<BidiIter>::type char_type;
192 Вызывает BOOST_MPL_ASSERT_MSG( (boost::is_same<Char, char_type>::value) , CHARACTER_TYPES_OF_STREAM_AND_SUB_MATCH_MUST_MATCH , (Char, char_type) )
197 Если (sub.matched)
199   Объявляет — std::ostream_iterator<char_type, Char, Traits> iout(sout);
200   Вызывает std::copy(sub.first, sub.second, iout)
202 Возвращает sout
```

<a id="sym-1770684"></a>

## boost::xpressive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 209 · function

```
bool boost::xpressive::operator ==(sub_match<BidiIter> const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 209–212

```
211 Возвращает lhs.compare(rhs) == 0
```

<a id="sym-1770685"></a>

## boost::xpressive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 215 · function

```
bool boost::xpressive::operator !=(sub_match<BidiIter> const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 215–218

```
217 Возвращает lhs.compare(rhs) != 0
```

<a id="sym-1770686"></a>

## boost::xpressive::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 221 · function

```
bool boost::xpressive::operator <(sub_match<BidiIter> const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 221–224

```
223 Возвращает lhs.compare(rhs) < 0
```

<a id="sym-1770687"></a>

## boost::xpressive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 227 · function

```
bool boost::xpressive::operator <=(sub_match<BidiIter> const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 227–230

```
229 Возвращает lhs.compare(rhs) <= 0
```

<a id="sym-1770688"></a>

## boost::xpressive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 233 · function

```
bool boost::xpressive::operator >=(sub_match<BidiIter> const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 233–236

```
235 Возвращает lhs.compare(rhs) >= 0
```

<a id="sym-1770689"></a>

## boost::xpressive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 239 · function

```
bool boost::xpressive::operator >(sub_match<BidiIter> const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 239–242

```
241 Возвращает lhs.compare(rhs) > 0
```

<a id="sym-1770690"></a>

## boost::xpressive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 245 · function

```
bool boost::xpressive::operator ==(typename iterator_value<BidiIter>::type const * lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 245–248

```
247 Возвращает lhs == rhs.str()
```

<a id="sym-1770691"></a>

## boost::xpressive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 251 · function

```
bool boost::xpressive::operator !=(typename iterator_value<BidiIter>::type const * lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 251–254

```
253 Возвращает lhs != rhs.str()
```

<a id="sym-1770692"></a>

## boost::xpressive::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 257 · function

```
bool boost::xpressive::operator <(typename iterator_value<BidiIter>::type const * lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 257–260

```
259 Возвращает lhs < rhs.str()
```

<a id="sym-1770693"></a>

## boost::xpressive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 263 · function

```
bool boost::xpressive::operator >(typename iterator_value<BidiIter>::type const * lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 263–266

```
265 Возвращает lhs> rhs.str()
```

<a id="sym-1770694"></a>

## boost::xpressive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 269 · function

```
bool boost::xpressive::operator >=(typename iterator_value<BidiIter>::type const * lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 269–272

```
271 Возвращает lhs >= rhs.str()
```

<a id="sym-1770695"></a>

## boost::xpressive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 275 · function

```
bool boost::xpressive::operator <=(typename iterator_value<BidiIter>::type const * lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 275–278

```
277 Возвращает lhs <= rhs.str()
```

<a id="sym-1770696"></a>

## boost::xpressive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 281 · function

```
bool boost::xpressive::operator ==(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const * rhs)
```

AST · строки 281–284

```
283 Возвращает lhs.str() == rhs
```

<a id="sym-1770697"></a>

## boost::xpressive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 287 · function

```
bool boost::xpressive::operator !=(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const * rhs)
```

AST · строки 287–290

```
289 Возвращает lhs.str() != rhs
```

<a id="sym-1770698"></a>

## boost::xpressive::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 293 · function

```
bool boost::xpressive::operator <(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const * rhs)
```

AST · строки 293–296

```
295 Возвращает lhs.str() < rhs
```

<a id="sym-1770699"></a>

## boost::xpressive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 299 · function

```
bool boost::xpressive::operator >(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const * rhs)
```

AST · строки 299–302

```
301 Возвращает lhs.str() > rhs
```

<a id="sym-1770700"></a>

## boost::xpressive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 305 · function

```
bool boost::xpressive::operator >=(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const * rhs)
```

AST · строки 305–308

```
307 Возвращает lhs.str() >= rhs
```

<a id="sym-1770701"></a>

## boost::xpressive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 311 · function

```
bool boost::xpressive::operator <=(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const * rhs)
```

AST · строки 311–314

```
313 Возвращает lhs.str() <= rhs
```

<a id="sym-1770702"></a>

## boost::xpressive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 317 · function

```
bool boost::xpressive::operator ==(typename iterator_value<BidiIter>::type const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 317–320

```
319 Возвращает lhs == rhs.str()
```

<a id="sym-1770703"></a>

## boost::xpressive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 323 · function

```
bool boost::xpressive::operator !=(typename iterator_value<BidiIter>::type const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 323–326

```
325 Возвращает lhs != rhs.str()
```

<a id="sym-1770704"></a>

## boost::xpressive::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 329 · function

```
bool boost::xpressive::operator <(typename iterator_value<BidiIter>::type const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 329–332

```
331 Возвращает lhs < rhs.str()
```

<a id="sym-1770705"></a>

## boost::xpressive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 335 · function

```
bool boost::xpressive::operator >(typename iterator_value<BidiIter>::type const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 335–338

```
337 Возвращает lhs> rhs.str()
```

<a id="sym-1770706"></a>

## boost::xpressive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 341 · function

```
bool boost::xpressive::operator >=(typename iterator_value<BidiIter>::type const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 341–344

```
343 Возвращает lhs >= rhs.str()
```

<a id="sym-1770707"></a>

## boost::xpressive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 347 · function

```
bool boost::xpressive::operator <=(typename iterator_value<BidiIter>::type const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 347–350

```
349 Возвращает lhs <= rhs.str()
```

<a id="sym-1770708"></a>

## boost::xpressive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 353 · function

```
bool boost::xpressive::operator ==(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const & rhs)
```

AST · строки 353–356

```
355 Возвращает lhs.str() == rhs
```

<a id="sym-1770709"></a>

## boost::xpressive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 359 · function

```
bool boost::xpressive::operator !=(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const & rhs)
```

AST · строки 359–362

```
361 Возвращает lhs.str() != rhs
```

<a id="sym-1770710"></a>

## boost::xpressive::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 365 · function

```
bool boost::xpressive::operator <(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const & rhs)
```

AST · строки 365–368

```
367 Возвращает lhs.str() < rhs
```

<a id="sym-1770711"></a>

## boost::xpressive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 371 · function

```
bool boost::xpressive::operator >(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const & rhs)
```

AST · строки 371–374

```
373 Возвращает lhs.str() > rhs
```

<a id="sym-1770712"></a>

## boost::xpressive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 377 · function

```
bool boost::xpressive::operator >=(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const & rhs)
```

AST · строки 377–380

```
379 Возвращает lhs.str() >= rhs
```

<a id="sym-1770713"></a>

## boost::xpressive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 383 · function

```
bool boost::xpressive::operator <=(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const & rhs)
```

AST · строки 383–386

```
385 Возвращает lhs.str() <= rhs
```

<a id="sym-1770714"></a>

## boost::xpressive::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 391 · function

```
sub_match<BidiIter>::string_type boost::xpressive::operator +(sub_match<BidiIter> const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 391–394

```
393 Возвращает lhs.str() + rhs.str()
```

<a id="sym-1770715"></a>

## boost::xpressive::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 398 · function

```
sub_match<BidiIter>::string_type boost::xpressive::operator +(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const & rhs)
```

AST · строки 398–401

```
400 Возвращает lhs.str() + rhs
```

<a id="sym-1770716"></a>

## boost::xpressive::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 405 · function

```
sub_match<BidiIter>::string_type boost::xpressive::operator +(typename iterator_value<BidiIter>::type const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 405–408

```
407 Возвращает lhs + rhs.str()
```

<a id="sym-1770717"></a>

## boost::xpressive::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 412 · function

```
sub_match<BidiIter>::string_type boost::xpressive::operator +(sub_match<BidiIter> const & lhs,typename iterator_value<BidiIter>::type const * rhs)
```

AST · строки 412–415

```
414 Возвращает lhs.str() + rhs
```

<a id="sym-1770718"></a>

## boost::xpressive::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 419 · function

```
sub_match<BidiIter>::string_type boost::xpressive::operator +(typename iterator_value<BidiIter>::type const * lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 419–422

```
421 Возвращает lhs + rhs.str()
```

<a id="sym-1770719"></a>

## boost::xpressive::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 426 · function

```
sub_match<BidiIter>::string_type boost::xpressive::operator +(sub_match<BidiIter> const & lhs,typename sub_match<BidiIter>::string_type const & rhs)
```

AST · строки 426–429

```
428 Возвращает lhs.str() + rhs
```

<a id="sym-1770720"></a>

## boost::xpressive::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/sub_match.hpp, строка 433 · function

```
sub_match<BidiIter>::string_type boost::xpressive::operator +(typename sub_match<BidiIter>::string_type const & lhs,sub_match<BidiIter> const & rhs)
```

AST · строки 433–436

```
435 Возвращает lhs + rhs.str()
```

<a id="sym-1770721"></a>

## boost::xpressive::detail::c_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 42 · function

```
void boost::xpressive::detail::c_regex_traits_base::imbue(Traits const & tr)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1770722"></a>

## boost::xpressive::detail::c_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 52 · function

```
void boost::xpressive::detail::c_regex_traits_base::imbue(Traits const &)
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1770723"></a>

## boost::xpressive::detail::c_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 63 · function

```
void boost::xpressive::detail::c_regex_traits_base::imbue(Traits const &)
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-1770724"></a>

## boost::xpressive::detail::c_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 70 · prototype

```
Char boost::xpressive::detail::c_tolower(Char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770725"></a>

## boost::xpressive::detail::c_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 73 · prototype

```
Char boost::xpressive::detail::c_toupper(Char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770726"></a>

## boost::xpressive::detail::c_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 76 · function

```
char boost::xpressive::detail::c_tolower(char ch)
```

AST · строки 76–80

```
78 Объявляет — using namespace std;
79 Возвращает static_cast<char>(tolower(static_cast<unsigned char>(ch)))
```

<a id="sym-1770727"></a>

## boost::xpressive::detail::c_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 83 · function

```
char boost::xpressive::detail::c_toupper(char ch)
```

AST · строки 83–87

```
85 Объявляет — using namespace std;
86 Возвращает static_cast<char>(toupper(static_cast<unsigned char>(ch)))
```

<a id="sym-1770728"></a>

## boost::xpressive::detail::c_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 91 · function

```
wchar_t boost::xpressive::detail::c_tolower(wchar_t ch)
```

AST · строки 91–95

```
93 Объявляет — using namespace std;
94 Возвращает towlower(ch)
```

<a id="sym-1770729"></a>

## boost::xpressive::detail::c_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 98 · function

```
wchar_t boost::xpressive::detail::c_toupper(wchar_t ch)
```

AST · строки 98–102

```
100 Объявляет — using namespace std;
101 Возвращает towupper(ch)
```

<a id="sym-1770730"></a>

## boost::xpressive::c_regex_traits::c_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 130 · function

```
boost::xpressive::c_regex_traits::c_regex_traits(locale_type const & loc=locale_type ())
```

AST · строки 130–134

```
131 Инициализирует — : base_type()
133 Вызывает this->imbue(loc)
```

<a id="sym-1770731"></a>

## boost::xpressive::c_regex_traits::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 139 · function

```
bool boost::xpressive::c_regex_traits::operator ==(c_regex_traits<char_type> const &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–142

```
141 Возвращает true
```

<a id="sym-1770732"></a>

## boost::xpressive::c_regex_traits::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 147 · function

```
bool boost::xpressive::c_regex_traits::operator !=(c_regex_traits<char_type> const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–150

```
149 Возвращает false
```

<a id="sym-1770733"></a>

## boost::xpressive::c_regex_traits::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 156 · prototype

```
char_type boost::xpressive::c_regex_traits::widen(char ch)
```

Комментарий исходника

```
Convert a char to a Char

\param ch The source character.
\return ch if Char is char, std::btowc(ch) if Char is wchar_t.
```

<a id="sym-1770734"></a>

## boost::xpressive::c_regex_traits::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 162 · function

```
unsigned char boost::xpressive::c_regex_traits::hash(char_type ch)
```

AST · строки 162–165

```
164 Возвращает static_cast<unsigned char>(std::char_traits<Char>::to_int_type(ch))
```

<a id="sym-1770735"></a>

## boost::xpressive::c_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 171 · function

```
char_type boost::xpressive::c_regex_traits::translate(char_type ch)
```

AST · строки 171–174

```
173 Возвращает ch
```

<a id="sym-1770736"></a>

## boost::xpressive::c_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 180 · function

```
char_type boost::xpressive::c_regex_traits::translate_nocase(char_type ch)
```

Возвращает результат detail::c_tolower с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает detail::c_tolower(ch)
```

<a id="sym-1770737"></a>

## boost::xpressive::c_regex_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 189 · function

```
char_type boost::xpressive::c_regex_traits::tolower(char_type ch)
```

Возвращает результат detail::c_tolower с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает detail::c_tolower(ch)
```

<a id="sym-1770738"></a>

## boost::xpressive::c_regex_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 198 · function

```
char_type boost::xpressive::c_regex_traits::toupper(char_type ch)
```

Возвращает результат detail::c_toupper с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает detail::c_toupper(ch)
```

<a id="sym-1770739"></a>

## boost::xpressive::c_regex_traits::fold_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 211 · function

```
string_type boost::xpressive::c_regex_traits::fold_case(char_type ch) const
```

AST · строки 211–222

```
213 Вызывает BOOST_MPL_ASSERT((is_same<char_type, char>))
214 Объявляет — char_type ntcs[] = { detail::c_tolower(ch) , detail::c_toupper(ch) , 0 };
219 Если (ntcs[1] == ntcs[0])
220   Записывает в ntcs[1] значение 0
221 Возвращает string_type(ntcs)
```

<a id="sym-1770740"></a>

## boost::xpressive::c_regex_traits::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 230 · function

```
bool boost::xpressive::c_regex_traits::in_range(char_type first,char_type last,char_type ch)
```

AST · строки 230–233

```
232 Возвращает first <= ch && ch <= last
```

<a id="sym-1770741"></a>

## boost::xpressive::c_regex_traits::in_range_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 245 · function

```
bool boost::xpressive::c_regex_traits::in_range_nocase(char_type first,char_type last,char_type ch)
```

AST · строки 245–250

```
247 Возвращает c_regex_traits::in_range(first, last, ch) || c_regex_traits::in_range(first, last, detail::c_tolower(ch)) || c_regex_traits::in_range(first, last, detail::c_toupper(ch))
```

<a id="sym-1770742"></a>

## boost::xpressive::c_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 258 · function

```
string_type boost::xpressive::c_regex_traits::transform(FwdIter begin,FwdIter end)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1770743"></a>

## boost::xpressive::c_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 270 · function

```
string_type boost::xpressive::c_regex_traits::transform_primary(FwdIter begin,FwdIter end)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1770744"></a>

## boost::xpressive::c_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 281 · function

```
string_type boost::xpressive::c_regex_traits::lookup_collatename(FwdIter begin,FwdIter end)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1770745"></a>

## boost::xpressive::c_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 296 · function

```
char_class_type boost::xpressive::c_regex_traits::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 296–299

```
298 Возвращает detail::char_class_impl<char_type>::lookup_classname(begin, end, icase)
```

<a id="sym-1770746"></a>

## boost::xpressive::c_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 309 · function

```
bool boost::xpressive::c_regex_traits::isctype(char_type ch,char_class_type mask)
```

AST · строки 309–312

```
311 Возвращает detail::char_class_impl<char_type>::isctype(ch, mask)
```

<a id="sym-1770747"></a>

## boost::xpressive::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 322 · prototype

```
int boost::xpressive::c_regex_traits::value(char_type ch,int radix)
```

Комментарий исходника

```
Convert a digit character into the integer it represents.

\param ch The digit character.
\param radix The radix to use for the conversion.
\pre radix is one of 8, 10, or 16.
\return -1 if ch is not a digit character, the integer value of the character otherwise. If
char_type is char, std::strtol is used for the conversion. If char_type is wchar_t,
std::wcstol is used.
```

<a id="sym-1770748"></a>

## boost::xpressive::c_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 326 · function

```
locale_type boost::xpressive::c_regex_traits::imbue(locale_type loc)
```

AST · строки 326–330

```
328 Вызывает this->base_type::imbue(*this)
329 Возвращает loc
```

<a id="sym-1770749"></a>

## boost::xpressive::c_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 334 · function

```
locale_type boost::xpressive::c_regex_traits::getloc()
```

AST · строки 334–338

```
336 Объявляет — locale_type loc;
337 Возвращает loc
```

<a id="sym-1770750"></a>

## boost::xpressive::c_regex_traits::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 345 · function

```
char boost::xpressive::c_regex_traits::widen(char ch)
```

AST · строки 345–348

```
347 Возвращает ch
```

<a id="sym-1770751"></a>

## boost::xpressive::c_regex_traits::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 353 · function

```
wchar_t boost::xpressive::c_regex_traits::widen(char ch)
```

AST · строки 353–357

```
355 Объявляет — using namespace std;
356 Возвращает btowc(ch)
```

<a id="sym-1770752"></a>

## boost::xpressive::c_regex_traits::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 364 · function

```
unsigned char boost::xpressive::c_regex_traits::hash(char ch)
```

AST · строки 364–367

```
366 Возвращает static_cast<unsigned char>(ch)
```

<a id="sym-1770753"></a>

## boost::xpressive::c_regex_traits::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 372 · function

```
unsigned char boost::xpressive::c_regex_traits::hash(wchar_t ch)
```

AST · строки 372–375

```
374 Возвращает static_cast<unsigned char>(ch)
```

<a id="sym-1770754"></a>

## boost::xpressive::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 382 · function

```
int boost::xpressive::c_regex_traits::value(char ch,int radix)
```

AST · строки 382–389

```
384 Объявляет — using namespace std;
385 Вызывает BOOST_ASSERT(8 == radix || 10 == radix || 16 == radix)
386 Объявляет — char begin[2] = { ch, '\0' }, *end = 0;
387 Объявляет — int val = strtol(begin, &end, radix);
388 Возвращает begin == end ? -1 : val
```

<a id="sym-1770755"></a>

## boost::xpressive::c_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/c_regex_traits.hpp, строка 394 · function

```
int boost::xpressive::c_regex_traits::value(wchar_t ch,int radix)
```

AST · строки 394–401

```
396 Объявляет — using namespace std;
397 Вызывает BOOST_ASSERT(8 == radix || 10 == radix || 16 == radix)
398 Объявляет — wchar_t begin[2] = { ch, L'\0' }, *end = 0;
399 Объявляет — int val = wcstol(begin, &end, radix);
400 Возвращает begin == end ? -1 : val
```

<a id="sym-1770756"></a>

## boost::xpressive::detail::mask_cast::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 66 · prototype

```
boost::xpressive::detail::mask_cast::BOOST_STATIC_CONSTANT(umaskex_t,value=static_cast<umask_t> (Mask))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770757"></a>

## boost::xpressive::detail::mask_cast::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 75 · prototype

```
boost::xpressive::detail::mask_cast::BOOST_STATIC_CONSTANT(umaskex_t,value=0227)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770758"></a>

## boost::xpressive::detail::unused_mask::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 95 · prototype

```
boost::xpressive::detail::unused_mask::BOOST_STATIC_CONSTANT(umaskex_t,value=(unused_mask<In,(Out>>1)>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770759"></a>

## boost::xpressive::detail::unused_mask::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 101 · prototype

```
boost::xpressive::detail::unused_mask::BOOST_STATIC_CONSTANT(umaskex_t,value=Out)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770760"></a>

## boost::xpressive::detail::mylog2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 180 · function

```
int boost::xpressive::detail::mylog2(umaskex_t i)
```

AST · строки 180–185

```
182 Возвращает "\0\0\1\0\2\0\0\0\3"[i & 0xf] + "\0\4\5\0\6\0\0\0\7"[(i & 0xf0) >> 04] + "\0\10\11\0\12\0\0\0\13"[(i & 0xf00) >> 010]
```

<a id="sym-1770761"></a>

## boost::xpressive::detail::cpp_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 199 · function

```
void boost::xpressive::detail::cpp_regex_traits_base::imbue(std::locale const &)
```

AST · строки 199–201

```
200 Пустое тело функции.
```

<a id="sym-1770762"></a>

## boost::xpressive::detail::cpp_regex_traits_base::is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 203 · function

```
bool boost::xpressive::detail::cpp_regex_traits_base::is(std::ctype<Char> const & ct,Char ch,umaskex_t mask)
```

AST · строки 203–239

```
205 Ветка препроцессора — #ifndef BOOST_XPRESSIVE_BUGGY_CTYPE_FACET
207   Если (ct.is((std::ctype_base::mask)(umask_t)mask, ch))
209     Возвращает true
213   Ветка препроцессора — #if defined(__CYGWIN__) || defined(__MINGW32_VERSION)
214     Если (std::ctype_base::xdigit == ((std::ctype_base::mask)(umask_t)mask & std::ctype_base::xdigit))
216       Объявляет — typename std::char_traits<Char>::int_type i = std::char_traits<Char>::to_int_type(ch);
217       Если (UCHAR_MAX >= i && std::isxdigit(static_cast<int>(i)))
218         Возвращает true
222   Ветка препроцессора — #else
224     Объявляет — umaskex_t tmp = mask & ~non_std_ctype_masks;
225     Цикл — for(umaskex_t i; 0 != (i = (tmp & (~tmp+1))); tmp &= ~i)
227       Объявляет — std::ctype_base::mask m = (std::ctype_base::mask)(umask_t)std_masks[mylog2(i)];
228       Если (ct.is(m, ch))
230         Возвращает true
236 Возвращает ((mask & non_std_ctype_blank) && cpp_regex_traits_base::is_blank(ch)) || ((mask & non_std_ctype_underscore) && cpp_regex_traits_base::is_underscore(ch)) || ((mask & non_std_ctype_newline) && cpp_regex_traits_base::is_newline(ch))
```

<a id="sym-1770763"></a>

## boost::xpressive::detail::cpp_regex_traits_base::is_blank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 242 · function

```
bool boost::xpressive::detail::cpp_regex_traits_base::is_blank(Char ch)
```

AST с фрагментами · строки 242–247

```
244 Вызывает BOOST_MPL_ASSERT_RELATION('\t', ==, L'\t')
245 Вызывает BOOST_MPL_ASSERT_RELATION(' ', ==, L' ')
246 Возвращает L' ' == ch || L'\t' == ch
```

<a id="sym-1770764"></a>

## boost::xpressive::detail::cpp_regex_traits_base::is_underscore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 249 · function

```
bool boost::xpressive::detail::cpp_regex_traits_base::is_underscore(Char ch)
```

AST с фрагментами · строки 249–253

```
251 Вызывает BOOST_MPL_ASSERT_RELATION('_', ==, L'_')
252 Возвращает L'_' == ch
```

<a id="sym-1770765"></a>

## boost::xpressive::detail::cpp_regex_traits_base::is_newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 255 · function

```
bool boost::xpressive::detail::cpp_regex_traits_base::is_newline(Char ch)
```

AST с фрагментами · строки 255–262

```
257 Вызывает BOOST_MPL_ASSERT_RELATION('\r', ==, L'\r')
258 Вызывает BOOST_MPL_ASSERT_RELATION('\n', ==, L'\n')
259 Вызывает BOOST_MPL_ASSERT_RELATION('\f', ==, L'\f')
260 Возвращает L'\r' == ch || L'\n' == ch || L'\f' == ch || (1 < SizeOfChar && (0x2028u == ch || 0x2029u == ch || 0x85u == ch))
```

<a id="sym-1770766"></a>

## boost::xpressive::detail::cpp_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 271 · function

```
void boost::xpressive::detail::cpp_regex_traits_base::imbue(std::locale const & loc)
```

AST · строки 271–295

```
273 Объявляет — int i = 0;
274 Объявляет — Char allchars[UCHAR_MAX + 1];
275 Цикл — for(i = 0; i <= static_cast<int>(UCHAR_MAX); ++i)
277   Записывает в allchars[i] значение static_cast<Char>(i)
280 Объявляет — std::ctype<Char> const &ct = BOOST_USE_FACET(std::ctype<Char>, loc);
281 Объявляет — std::ctype_base::mask tmp[UCHAR_MAX + 1];
282 Вызывает ct.is(allchars, allchars + UCHAR_MAX + 1, tmp)
283 Цикл — for(i = 0; i <= static_cast<int>(UCHAR_MAX); ++i)
285   Записывает в this->masks_[i] значение static_cast<umask_t>(tmp[i])
286   Вызывает BOOST_ASSERT(0 == (this->masks_[i] & non_std_ctype_masks))
289 Обновляет this->masks_[static_cast<unsigned char>('_')] операцией |= с non_std_ctype_underscore
290 Обновляет this->masks_[static_cast<unsigned char>(' ')] операцией |= с non_std_ctype_blank
291 Обновляет this->masks_[static_cast<unsigned char>('\t')] операцией |= с non_std_ctype_blank
292 Обновляет this->masks_[static_cast<unsigned char>('\n')] операцией |= с non_std_ctype_newline
293 Обновляет this->masks_[static_cast<unsigned char>('\r')] операцией |= с non_std_ctype_newline
294 Обновляет this->masks_[static_cast<unsigned char>('\f')] операцией |= с non_std_ctype_newline
```

<a id="sym-1770767"></a>

## boost::xpressive::detail::cpp_regex_traits_base::is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 297 · function

```
bool boost::xpressive::detail::cpp_regex_traits_base::is(std::ctype<Char> const &,Char ch,umaskex_t mask) const
```

AST · строки 297–300

```
299 Возвращает 0 != (this->masks_[static_cast<unsigned char>(ch)] & mask)
```

<a id="sym-1770768"></a>

## boost::xpressive::cpp_regex_traits::cpp_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 330 · function

```
boost::xpressive::cpp_regex_traits::cpp_regex_traits(locale_type const & loc=locale_type ())
```

AST · строки 330–335

```
331 Инициализирует — : base_type() , loc_()
334 Вызывает this->imbue(loc)
```

<a id="sym-1770769"></a>

## boost::xpressive::cpp_regex_traits::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 340 · function

```
bool boost::xpressive::cpp_regex_traits::operator ==(cpp_regex_traits<char_type> const & that) const
```

Результат определяет оператор == для левого операнда this->loc_ и правого операнда that.loc_.

AST · строки 340–343

```
342 Возвращает this->loc_ == that.loc_
```

<a id="sym-1770770"></a>

## boost::xpressive::cpp_regex_traits::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 348 · function

```
bool boost::xpressive::cpp_regex_traits::operator !=(cpp_regex_traits<char_type> const & that) const
```

Результат определяет оператор != для левого операнда this->loc_ и правого операнда that.loc_.

AST · строки 348–351

```
350 Возвращает this->loc_ != that.loc_
```

<a id="sym-1770771"></a>

## boost::xpressive::cpp_regex_traits::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 357 · function

```
char_type boost::xpressive::cpp_regex_traits::widen(char ch) const
```

Возвращает результат this->ctype_->widen с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает this->ctype_->widen(ch)
```

<a id="sym-1770772"></a>

## boost::xpressive::cpp_regex_traits::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 366 · function

```
unsigned char boost::xpressive::cpp_regex_traits::hash(char_type ch)
```

AST · строки 366–369

```
368 Возвращает static_cast<unsigned char>(std::char_traits<Char>::to_int_type(ch))
```

<a id="sym-1770773"></a>

## boost::xpressive::cpp_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 375 · function

```
char_type boost::xpressive::cpp_regex_traits::translate(char_type ch)
```

AST · строки 375–378

```
377 Возвращает ch
```

<a id="sym-1770774"></a>

## boost::xpressive::cpp_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 384 · function

```
char_type boost::xpressive::cpp_regex_traits::translate_nocase(char_type ch) const
```

Возвращает результат this->ctype_->tolower с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает this->ctype_->tolower(ch)
```

<a id="sym-1770775"></a>

## boost::xpressive::cpp_regex_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 393 · function

```
char_type boost::xpressive::cpp_regex_traits::tolower(char_type ch) const
```

Возвращает результат this->ctype_->tolower с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает this->ctype_->tolower(ch)
```

<a id="sym-1770776"></a>

## boost::xpressive::cpp_regex_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 402 · function

```
char_type boost::xpressive::cpp_regex_traits::toupper(char_type ch) const
```

Возвращает результат this->ctype_->toupper с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает this->ctype_->toupper(ch)
```

<a id="sym-1770777"></a>

## boost::xpressive::cpp_regex_traits::fold_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 414 · function

```
string_type boost::xpressive::cpp_regex_traits::fold_case(char_type ch) const
```

AST · строки 414–425

```
416 Вызывает BOOST_MPL_ASSERT((is_same<char_type, char>))
417 Объявляет — char_type ntcs[] = { this->ctype_->tolower(ch) , this->ctype_->toupper(ch) , 0 };
422 Если (ntcs[1] == ntcs[0])
423   Записывает в ntcs[1] значение 0
424 Возвращает string_type(ntcs)
```

<a id="sym-1770778"></a>

## boost::xpressive::cpp_regex_traits::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 433 · function

```
bool boost::xpressive::cpp_regex_traits::in_range(char_type first,char_type last,char_type ch)
```

AST · строки 433–436

```
435 Возвращает first <= ch && ch <= last
```

<a id="sym-1770779"></a>

## boost::xpressive::cpp_regex_traits::in_range_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 448 · function

```
bool boost::xpressive::cpp_regex_traits::in_range_nocase(char_type first,char_type last,char_type ch) const
```

AST · строки 448–456

```
453 Возвращает this->in_range(first, last, ch) || this->in_range(first, last, this->ctype_->toupper(ch)) || this->in_range(first, last, this->ctype_->tolower(ch))
```

<a id="sym-1770780"></a>

## boost::xpressive::cpp_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 470 · function

```
string_type boost::xpressive::cpp_regex_traits::transform(FwdIter,FwdIter) const
```

AST · строки 470–477

```
475 Вызывает BOOST_ASSERT(false)
476 Возвращает string_type()
```

<a id="sym-1770781"></a>

## boost::xpressive::cpp_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 486 · function

```
string_type boost::xpressive::cpp_regex_traits::transform_primary(FwdIter,FwdIter) const
```

AST · строки 486–490

```
488 Вызывает BOOST_ASSERT(false)
489 Возвращает string_type()
```

<a id="sym-1770782"></a>

## boost::xpressive::cpp_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 498 · function

```
string_type boost::xpressive::cpp_regex_traits::lookup_collatename(FwdIter,FwdIter) const
```

AST · строки 498–502

```
500 Вызывает BOOST_ASSERT(false)
501 Возвращает string_type()
```

<a id="sym-1770783"></a>

## boost::xpressive::cpp_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 514 · function

```
char_class_type boost::xpressive::cpp_regex_traits::lookup_classname(FwdIter begin,FwdIter end,bool icase) const
```

AST · строки 514–537

```
516 Объявляет — static detail::umaskex_t const icase_masks = detail::std_ctype_lower | detail::std_ctype_upper;
519 Вызывает BOOST_ASSERT(begin != end)
520 Объявляет — char_class_type char_class = this->lookup_classname_impl_(begin, end);
521 Если (0 == char_class)
524   Объявляет — string_type classname(begin, end);
525   Цикл — for(typename string_type::size_type i = 0, len = classname.size(); i < len; ++i)
527     Записывает в classname[i] значение this->translate_nocase(classname[i])
529   Записывает в char_class значение this->lookup_classname_impl_(classname.begin(), classname.end())
532 Если (icase && 0 != (char_class & icase_masks))
534   Обновляет char_class операцией |= с icase_masks
536 Возвращает char_class
```

<a id="sym-1770784"></a>

## boost::xpressive::cpp_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 547 · function

```
bool boost::xpressive::cpp_regex_traits::isctype(char_type ch,char_class_type mask) const
```

Возвращает результат this->base_type::is с аргументами *this->ctype_, ch, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает this->base_type::is(*this->ctype_, ch, mask)
```

<a id="sym-1770785"></a>

## boost::xpressive::cpp_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 561 · function

```
int boost::xpressive::cpp_regex_traits::value(char_type ch,int radix) const
```

AST · строки 561–571

```
563 Вызывает BOOST_ASSERT(8 == radix || 10 == radix || 16 == radix)
564 Объявляет — int val = -1;
565 Объявляет — std::basic_stringstream<char_type> str;
566 Вызывает str.imbue(this->getloc())
567 Операция — str << (8 == radix ? std::oct : (16 == radix ? std::hex : std::dec))
568 Вызывает str.put(ch)
569 Операция — str >> val
570 Возвращает str.fail() ? -1 : val
```

<a id="sym-1770786"></a>

## boost::xpressive::cpp_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 577 · function

```
locale_type boost::xpressive::cpp_regex_traits::imbue(locale_type loc)
```

AST · строки 577–585

```
579 Объявляет — locale_type old_loc = this->loc_;
580 Записывает в this->loc_ значение loc
581 Записывает в this->ctype_ значение &BOOST_USE_FACET(std::ctype<char_type>, this->loc_)
583 Вызывает this->base_type::imbue(this->loc_)
584 Возвращает old_loc
```

<a id="sym-1770787"></a>

## boost::xpressive::cpp_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 589 · function

```
locale_type boost::xpressive::cpp_regex_traits::getloc() const
```

AST · строки 589–592

```
591 Возвращает this->loc_
```

<a id="sym-1770788"></a>

## boost::xpressive::cpp_regex_traits::char_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 608 · function

```
char_class_pair const & boost::xpressive::cpp_regex_traits::char_class(std::size_t j)
```

Границы Ctags с фрагментами · строки 608–631

```
610 Объявляет — static BOOST_CONSTEXPR_OR_CONST char_class_pair s_char_class_map[] = { { BOOST_XPR_CSTR_(char_type, "alnum"), detail::std_ctype_alnum } , { BOOST_XPR_CSTR_(char_type, "alpha"), detail::std_ctype_alpha } , { BOOST_XPR_CSTR_(char_type, "blank"), detail::non_std_ctype_blank } , { BOOST_XPR_CSTR_(char_type, "cntrl"), detail::std_ctype_cntrl } , { BOOST_XPR_CSTR_(char_type, "d"), detail::std_ctype_digit } , { BOOST_XPR_CSTR_(char_type, "digit"), detail::std_ctype_digit } , { BOOST_XPR_CSTR_(char_type, "graph"), detail::std_ctype_graph } , { BOOST_XPR_CSTR_(char_type, "lower"), detail::std_ctype_lower } , { BOOST_XPR_CSTR_(char_type, "newline"),detail::non_std_ctype_newline } , { BOOST_XPR_CSTR_(char_type, "print"), detail::std_ctype_print } , { BOOST_XPR_CSTR_(char_type, "punct"), detail::std_ctype_punct } , { BOOST_XPR_CSTR_(char_type, "s"), detail::std_ctype_space } , { BOOST_XPR_CSTR_(char_type, "space"), detail::std_ctype_space } , { BOOST_XPR_CSTR_(char_type, "upper"), detail::std_ctype_upper } , { BOOST_XPR_CSTR_(char_type, "w"), detail::std_ctype_alnum | detail::non_std_ctype_underscore } , { BOOST_XPR_CSTR_(char_type, "xdigit"), detail::std_ctype_xdigit } , { 0, 0 } };
630 Возвращает s_char_class_map[j]
```

<a id="sym-1770789"></a>

## boost::xpressive::cpp_regex_traits::lookup_classname_impl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 637 · function

```
char_class_type boost::xpressive::cpp_regex_traits::lookup_classname_impl_(FwdIter begin,FwdIter end)
```

AST · строки 637–649

```
640 Операция — typedef cpp_regex_traits<Char> this_t;
641 Цикл — for(std::size_t j = 0; 0 != this_t::char_class(j).class_name_; ++j)
643   Если (this_t::compare_(this_t::char_class(j).class_name_, begin, end))
645     Возвращает this_t::char_class(j).class_type_
648 Возвращает 0
```

<a id="sym-1770790"></a>

## boost::xpressive::cpp_regex_traits::compare_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 653 · function

```
bool boost::xpressive::cpp_regex_traits::compare_(char_type const * name,FwdIter begin,FwdIter end)
```

AST · строки 653–663

```
655 Цикл — for(; *name && begin != end; ++name, ++begin)
657   Если (*name != *begin)
659     Возвращает false
662 Возвращает !*name && begin == end
```

<a id="sym-1770791"></a>

## boost::xpressive::cpp_regex_traits::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 673 · function

```
unsigned char boost::xpressive::cpp_regex_traits::hash(unsigned char ch)
```

AST · строки 673–676

```
675 Возвращает ch
```

<a id="sym-1770792"></a>

## boost::xpressive::cpp_regex_traits::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 679 · function

```
unsigned char boost::xpressive::cpp_regex_traits::hash(char ch)
```

AST · строки 679–682

```
681 Возвращает static_cast<unsigned char>(ch)
```

<a id="sym-1770793"></a>

## boost::xpressive::cpp_regex_traits::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 685 · function

```
unsigned char boost::xpressive::cpp_regex_traits::hash(signed char ch)
```

AST · строки 685–688

```
687 Возвращает static_cast<unsigned char>(ch)
```

<a id="sym-1770794"></a>

## boost::xpressive::cpp_regex_traits::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/cpp_regex_traits.hpp, строка 692 · function

```
unsigned char boost::xpressive::cpp_regex_traits::hash(wchar_t ch)
```

AST · строки 692–695

```
694 Возвращает static_cast<unsigned char>(ch)
```

<a id="sym-1770795"></a>

## boost::xpressive::detail::isnewline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 32 · function

```
bool boost::xpressive::detail::isnewline(char ch)
```

AST · строки 32–41

```
34 Выбор ветви — switch(ch)
36   Ветка L'\n'
36   Ветка L'\r'
36   Ветка L'\f'
37     Возвращает true
38   Ветка default
39     Возвращает false
```

<a id="sym-1770796"></a>

## boost::xpressive::detail::iswnewline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 46 · function

```
bool boost::xpressive::detail::iswnewline(wchar_t ch)
```

AST · строки 46–55

```
48 Выбор ветви — switch(ch)
50   Ветка L'\n'
50   Ветка L'\r'
50   Ветка L'\f'
50   Ветка 0x2028u
50   Ветка 0x2029u
50   Ветка 0x85u
51     Возвращает true
52   Ветка default
53     Возвращает false
```

<a id="sym-1770797"></a>

## boost::xpressive::detail::classname_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 61 · function

```
std::string boost::xpressive::detail::classname_a(FwdIter begin,FwdIter end)
```

AST · строки 61–70

```
63 Объявляет — std::string name(begin, end);
64 Цикл — for(std::size_t i = 0; i < name.size(); ++i)
66   Объявляет — using namespace std;
67   Записывает в name[i] значение static_cast<char>(tolower(static_cast<unsigned char>(name[i])))
69 Возвращает name
```

<a id="sym-1770798"></a>

## boost::xpressive::detail::classname_w

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 77 · function

```
std::wstring boost::xpressive::detail::classname_w(FwdIter begin,FwdIter end)
```

AST · строки 77–86

```
79 Объявляет — std::wstring name(begin, end);
80 Цикл — for(std::size_t i = 0; i < name.size(); ++i)
82   Объявляет — using namespace std;
83   Записывает в name[i] значение towlower(name[i])
85 Возвращает name
```

<a id="sym-1770799"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 107 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(short,char_class_underscore=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770800"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 108 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(short,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770801"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 111 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 111–132

```
113 Объявляет — using namespace std;
114 Объявляет — string const name = classname_a(begin, end);
115 Если (name == "alnum")
115   Возвращает _DI|_LO|_UP|_XA
116 Если (name == "alpha")
116   Возвращает _LO|_UP|_XA
117 Если (name == "blank")
117   Возвращает _SP|_XB
118 Если (name == "cntrl")
118   Возвращает _BB
119 Если (name == "d")
119   Возвращает _DI
120 Если (name == "digit")
120   Возвращает _DI
121 Если (name == "graph")
121   Возвращает _DI|_LO|_PU|_UP|_XA
122 Если (name == "lower")
122   Возвращает icase ? (_LO|_UP) : _LO
123 Если (name == "newline")
123   Возвращает char_class_newline
124 Если (name == "print")
124   Возвращает _DI|_LO|_PU|_SP|_UP|_XA
125 Если (name == "punct")
125   Возвращает _PU
126 Если (name == "s")
126   Возвращает _CN|_SP|_XS
127 Если (name == "space")
127   Возвращает _CN|_SP|_XS
128 Если (name == "upper")
128   Возвращает icase ? (_UP|_LO) : _UP
129 Если (name == "w")
129   Возвращает _DI|_LO|_UP|_XA|char_class_underscore
130 Если (name == "xdigit")
130   Возвращает _XD
131 Возвращает 0
```

<a id="sym-1770802"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 134 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(char ch,char_class_type mask)
```

AST · строки 134–150

```
136 Объявляет — using namespace std;
137 Если (0 != (_Getchrtype((unsigned char)ch) & mask))
139   Возвращает true
142 Выбор ветви — switch(ch)
144   Ветка '_'
144     Возвращает 0 != (mask & char_class_underscore)
145   Ветка '\n'
145   Ветка '\r'
145   Ветка '\f'
145     Возвращает 0 != (mask & char_class_newline)
146   Ветка default
146     Операция — ;
149 Возвращает false
```

<a id="sym-1770803"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 161 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_alpha=0x0002)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_alnum         = 0x0001);
```

<a id="sym-1770804"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 162 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_blank=0x0004)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770805"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 163 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_cntrl=0x0008)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770806"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 164 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_digit=0x0010)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770807"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 166 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_lower=0x0040)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_graph         = 0x0020);
```

<a id="sym-1770808"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 168 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_punct=0x0100)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_print         = 0x0080);
```

<a id="sym-1770809"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 169 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_space=0x0200)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770810"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 170 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_upper=0x0400)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770811"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 171 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x0800)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770812"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 172 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_xdigit=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770813"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 173 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770814"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 176 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 176–197

```
178 Объявляет — using namespace std;
179 Объявляет — wstring const name = classname_w(begin, end);
180 Если (name == L"alnum")
180   Возвращает char_class_alpha|char_class_digit
181 Если (name == L"alpha")
181   Возвращает char_class_alpha
182 Если (name == L"blank")
182   Возвращает char_class_blank
183 Если (name == L"cntrl")
183   Возвращает char_class_cntrl
184 Если (name == L"d")
184   Возвращает char_class_digit
185 Если (name == L"digit")
185   Возвращает char_class_digit
186 Если (name == L"graph")
186   Возвращает char_class_punct|char_class_alpha|char_class_digit
187 Если (name == L"lower")
187   Возвращает icase ? (char_class_lower|char_class_upper) : char_class_lower
188 Если (name == L"newline")
188   Возвращает char_class_newline
189 Если (name == L"print")
189   Возвращает char_class_blank|char_class_punct|char_class_alpha|char_class_digit
190 Если (name == L"punct")
190   Возвращает char_class_punct
191 Если (name == L"s")
191   Возвращает char_class_space
192 Если (name == L"space")
192   Возвращает char_class_space
193 Если (name == L"upper")
193   Возвращает icase ? (char_class_upper|char_class_lower) : char_class_upper
194 Если (name == L"w")
194   Возвращает char_class_alpha|char_class_digit|char_class_underscore
195 Если (name == L"xdigit")
195   Возвращает char_class_xdigit
196 Возвращает 0
```

<a id="sym-1770815"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 199 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(wchar_t ch,char_class_type mask)
```

AST · строки 199–214

```
201 Объявляет — using namespace std;
202 Возвращает ((char_class_alpha & mask) && iswalpha(ch)) || ((char_class_blank & mask) && (L' ' == ch || L'\t' == ch)) // BUGBUG || ((char_class_cntrl & mask) && iswcntrl(ch)) || ((char_class_digit & mask) && iswdigit(ch)) || ((char_class_lower & mask) && iswlower(ch)) || ((char_class_newline & mask) && detail::iswnewline(ch)) || ((char_class_punct & mask) && iswpunct(ch)) || ((char_class_space & mask) && iswspace(ch)) || ((char_class_upper & mask) && iswupper(ch)) || ((char_class_underscore & mask) && L'_' == ch) || ((char_class_xdigit & mask) && iswxdigit(ch))
```

<a id="sym-1770816"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 229 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770817"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 230 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770818"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 233 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 233–254

```
235 Объявляет — using namespace std;
236 Объявляет — string const name = classname_a(begin, end);
237 Если (name == "alnum")
237   Возвращает _ALPHA|_DIGIT
238 Если (name == "alpha")
238   Возвращает _ALPHA
239 Если (name == "blank")
239   Возвращает _BLANK
240 Если (name == "cntrl")
240   Возвращает _CONTROL
241 Если (name == "d")
241   Возвращает _DIGIT
242 Если (name == "digit")
242   Возвращает _DIGIT
243 Если (name == "graph")
243   Возвращает _PUNCT|_ALPHA|_DIGIT
244 Если (name == "lower")
244   Возвращает icase ? (_LOWER|_UPPER) : _LOWER
245 Если (name == "newline")
245   Возвращает char_class_newline
246 Если (name == "print")
246   Возвращает _BLANK|_PUNCT|_ALPHA|_DIGIT
247 Если (name == "punct")
247   Возвращает _PUNCT
248 Если (name == "s")
248   Возвращает _SPACE
249 Если (name == "space")
249   Возвращает _SPACE
250 Если (name == "upper")
250   Возвращает icase ? (_UPPER|_LOWER) : _UPPER
251 Если (name == "w")
251   Возвращает _ALPHA|_DIGIT|char_class_underscore
252 Если (name == "xdigit")
252   Возвращает _HEX
253 Возвращает 0
```

<a id="sym-1770819"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 256 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(char ch,char_class_type mask)
```

AST · строки 256–273

```
258 Объявляет — using namespace std;
259 Если (0 != _isctype(static_cast<unsigned char>(ch), mask))
261   Возвращает true
264 Выбор ветви — switch(ch)
266   Ветка '\t'
266     Возвращает 0 != (mask & _BLANK)
267   Ветка '_'
267     Возвращает 0 != (mask & char_class_underscore)
268   Ветка '\n'
268   Ветка '\r'
268   Ветка '\f'
268     Возвращает 0 != (mask & char_class_newline)
269   Ветка default
269     Операция — ;
272 Возвращает false
```

<a id="sym-1770820"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 284 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770821"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 285 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770822"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 288 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 288–309

```
290 Объявляет — using namespace std;
291 Объявляет — wstring const name = classname_w(begin, end);
292 Если (name == L"alnum")
292   Возвращает _ALPHA|_DIGIT
293 Если (name == L"alpha")
293   Возвращает _ALPHA
294 Если (name == L"blank")
294   Возвращает _BLANK
295 Если (name == L"cntrl")
295   Возвращает _CONTROL
296 Если (name == L"d")
296   Возвращает _DIGIT
297 Если (name == L"digit")
297   Возвращает _DIGIT
298 Если (name == L"graph")
298   Возвращает _PUNCT|_ALPHA|_DIGIT
299 Если (name == L"lower")
299   Возвращает icase ? (_LOWER|_UPPER) : _LOWER
300 Если (name == L"newline")
300   Возвращает char_class_newline
301 Если (name == L"print")
301   Возвращает _BLANK|_PUNCT|_ALPHA|_DIGIT
302 Если (name == L"punct")
302   Возвращает _PUNCT
303 Если (name == L"s")
303   Возвращает _SPACE
304 Если (name == L"space")
304   Возвращает _SPACE
305 Если (name == L"upper")
305   Возвращает icase ? (_UPPER|_LOWER) : _UPPER
306 Если (name == L"w")
306   Возвращает _ALPHA|_DIGIT|char_class_underscore
307 Если (name == L"xdigit")
307   Возвращает _HEX
308 Возвращает 0
```

<a id="sym-1770823"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 311 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(wchar_t ch,char_class_type mask)
```

AST · строки 311–329

```
313 Объявляет — using namespace std;
314 Если (0 != iswctype(ch, mask))
316   Возвращает true
319 Выбор ветви — switch(ch)
321   Ветка L'\t'
321     Возвращает 0 != (mask & _BLANK)
322   Ветка L'_'
322     Возвращает 0 != (mask & char_class_underscore)
323   Ветка L'\n'
323   Ветка L'\r'
323   Ветка L'\f'
323   Ветка 0x2028u
323   Ветка 0x2029u
323   Ветка 0x85u
324     Возвращает 0 != (mask & char_class_newline)
325   Ветка default
325     Операция — ;
328 Возвращает false
```

<a id="sym-1770824"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 345 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0400)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770825"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 346 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=01000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770826"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 349 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 349–370

```
351 Объявляет — using namespace std;
352 Объявляет — string const name = classname_a(begin, end);
353 Если (name == "alnum")
353   Возвращает _U|_L|_N
354 Если (name == "alpha")
354   Возвращает _U|_L
355 Если (name == "blank")
355   Возвращает _B
356 Если (name == "cntrl")
356   Возвращает _C
357 Если (name == "d")
357   Возвращает _N
358 Если (name == "digit")
358   Возвращает _N
359 Если (name == "graph")
359   Возвращает _P|_U|_L|_N
360 Если (name == "lower")
360   Возвращает icase ? (_L|_U) : _L
361 Если (name == "newline")
361   Возвращает char_class_newline
362 Если (name == "print")
362   Возвращает _B|_P|_U|_L|_N
363 Если (name == "punct")
363   Возвращает _P
364 Если (name == "s")
364   Возвращает _S
365 Если (name == "space")
365   Возвращает _S
366 Если (name == "upper")
366   Возвращает icase ? (_U|_L) : _U
367 Если (name == "w")
367   Возвращает _U|_L|_N|char_class_underscore
368 Если (name == "xdigit")
368   Возвращает _X
369 Возвращает 0
```

<a id="sym-1770827"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 372 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(char ch,char_class_type mask)
```

AST · строки 372–387

```
374 Если (0 != static_cast<unsigned char>(((_ctype_+1)[(unsigned)(ch)]) & mask))
376   Возвращает true
379 Выбор ветви — switch(ch)
381   Ветка '_'
381     Возвращает 0 != (mask & char_class_underscore)
382   Ветка '\n'
382   Ветка '\r'
382   Ветка '\f'
382     Возвращает 0 != (mask & char_class_newline)
383   Ветка default
383     Операция — ;
386 Возвращает false
```

<a id="sym-1770828"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 398 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_alpha=0x0002)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_alnum         = 0x0001);
```

<a id="sym-1770829"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 399 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_blank=0x0004)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770830"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 400 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_cntrl=0x0008)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770831"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 401 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_digit=0x0010)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770832"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 403 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_lower=0x0040)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_graph         = 0x0020);
```

<a id="sym-1770833"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 405 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_punct=0x0100)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_print         = 0x0080);
```

<a id="sym-1770834"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 406 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_space=0x0200)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770835"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 407 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_upper=0x0400)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770836"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 408 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x0800)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770837"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 409 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_xdigit=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770838"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 410 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770839"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 413 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 413–434

```
415 Объявляет — using namespace std;
416 Объявляет — wstring const name = classname_w(begin, end);
417 Если (name == L"alnum")
417   Возвращает char_class_alpha|char_class_digit
418 Если (name == L"alpha")
418   Возвращает char_class_alpha
419 Если (name == L"blank")
419   Возвращает char_class_blank
420 Если (name == L"cntrl")
420   Возвращает char_class_cntrl
421 Если (name == L"d")
421   Возвращает char_class_digit
422 Если (name == L"digit")
422   Возвращает char_class_digit
423 Если (name == L"graph")
423   Возвращает char_class_punct|char_class_alpha|char_class_digit
424 Если (name == L"lower")
424   Возвращает icase ? (char_class_lower|char_class_upper) : char_class_lower
425 Если (name == L"newline")
425   Возвращает char_class_newline
426 Если (name == L"print")
426   Возвращает char_class_blank|char_class_punct|char_class_alpha|char_class_digit
427 Если (name == L"punct")
427   Возвращает char_class_punct
428 Если (name == L"s")
428   Возвращает char_class_space
429 Если (name == L"space")
429   Возвращает char_class_space
430 Если (name == L"upper")
430   Возвращает icase ? (char_class_upper|char_class_lower) : char_class_upper
431 Если (name == L"w")
431   Возвращает char_class_alpha|char_class_digit|char_class_underscore
432 Если (name == L"xdigit")
432   Возвращает char_class_xdigit
433 Возвращает 0
```

<a id="sym-1770840"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 436 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(wchar_t ch,char_class_type mask)
```

AST · строки 436–451

```
438 Объявляет — using namespace std;
439 Возвращает ((char_class_alpha & mask) && iswalpha(ch)) || ((char_class_blank & mask) && (L' ' == ch || L'\t' == ch)) // BUGBUG || ((char_class_cntrl & mask) && iswcntrl(ch)) || ((char_class_digit & mask) && iswdigit(ch)) || ((char_class_lower & mask) && iswlower(ch)) || ((char_class_newline & mask) && detail::iswnewline(ch)) || ((char_class_punct & mask) && iswpunct(ch)) || ((char_class_space & mask) && iswspace(ch)) || ((char_class_upper & mask) && iswupper(ch)) || ((char_class_underscore & mask) && L'_' == ch) || ((char_class_xdigit & mask) && iswxdigit(ch))
```

<a id="sym-1770841"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 470 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x00010000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770842"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 471 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x00020000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770843"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 474 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 474–495

```
476 Объявляет — using namespace std;
477 Объявляет — string const name = classname_a(begin, end);
478 Если (name == "alnum")
478   Возвращает _ISalnum
479 Если (name == "alpha")
479   Возвращает _ISalpha
480 Если (name == "blank")
480   Возвращает _ISblank
481 Если (name == "cntrl")
481   Возвращает _IScntrl
482 Если (name == "d")
482   Возвращает _ISdigit
483 Если (name == "digit")
483   Возвращает _ISdigit
484 Если (name == "graph")
484   Возвращает _ISgraph
485 Если (name == "lower")
485   Возвращает icase ? (_ISlower|_ISupper) : _ISlower
486 Если (name == "print")
486   Возвращает _ISprint
487 Если (name == "newline")
487   Возвращает char_class_newline
488 Если (name == "punct")
488   Возвращает _ISpunct
489 Если (name == "s")
489   Возвращает _ISspace
490 Если (name == "space")
490   Возвращает _ISspace
491 Если (name == "upper")
491   Возвращает icase ? (_ISupper|_ISlower) : _ISupper
492 Если (name == "w")
492   Возвращает _ISalnum|char_class_underscore
493 Если (name == "xdigit")
493   Возвращает _ISxdigit
494 Возвращает 0
```

<a id="sym-1770844"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 497 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(char ch,char_class_type mask)
```

AST · строки 497–512

```
499 Если (glibc_isctype(ch, mask))
501   Возвращает true
504 Выбор ветви — switch(ch)
506   Ветка '_'
506     Возвращает 0 != (mask & char_class_underscore)
507   Ветка '\n'
507   Ветка '\r'
507   Ветка '\f'
507     Возвращает 0 != (mask & char_class_newline)
508   Ветка default
508     Операция — ;
511 Возвращает false
```

<a id="sym-1770845"></a>

## boost::xpressive::detail::char_class_impl::glibc_isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 514 · function

```
bool boost::xpressive::detail::char_class_impl::glibc_isctype(char ch,char_class_type mask)
```

AST · строки 514–521

```
516 Ветка препроцессора — #ifdef __isctype
517   Возвращает 0 != __isctype(ch, mask)
518   Ветка препроцессора — #else
519     Возвращает 0 != ((*__ctype_b_loc())[(int)(ch)] & (unsigned short int)mask)
```

<a id="sym-1770846"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 532 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_alpha=0x0002)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_alnum         = 0x0001);
```

<a id="sym-1770847"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 533 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_blank=0x0004)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770848"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 534 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_cntrl=0x0008)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770849"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 535 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_digit=0x0010)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770850"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 537 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_lower=0x0040)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_graph         = 0x0020);
```

<a id="sym-1770851"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 539 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_punct=0x0100)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_print         = 0x0080);
```

<a id="sym-1770852"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 540 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_space=0x0200)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770853"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 541 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_upper=0x0400)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770854"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 542 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x0800)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770855"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 543 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_xdigit=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770856"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 544 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770857"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 547 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 547–568

```
549 Объявляет — using namespace std;
550 Объявляет — wstring const name = classname_w(begin, end);
551 Если (name == L"alnum")
551   Возвращает char_class_alpha|char_class_digit
552 Если (name == L"alpha")
552   Возвращает char_class_alpha
553 Если (name == L"blank")
553   Возвращает char_class_blank
554 Если (name == L"cntrl")
554   Возвращает char_class_cntrl
555 Если (name == L"d")
555   Возвращает char_class_digit
556 Если (name == L"digit")
556   Возвращает char_class_digit
557 Если (name == L"graph")
557   Возвращает char_class_punct|char_class_alpha|char_class_digit
558 Если (name == L"lower")
558   Возвращает icase ? (char_class_lower|char_class_upper) : char_class_lower
559 Если (name == L"newline")
559   Возвращает char_class_newline
560 Если (name == L"print")
560   Возвращает char_class_blank|char_class_punct|char_class_alpha|char_class_digit
561 Если (name == L"punct")
561   Возвращает char_class_punct
562 Если (name == L"s")
562   Возвращает char_class_space
563 Если (name == L"space")
563   Возвращает char_class_space
564 Если (name == L"upper")
564   Возвращает icase ? (char_class_upper|char_class_lower) : char_class_upper
565 Если (name == L"w")
565   Возвращает char_class_alpha|char_class_digit|char_class_underscore
566 Если (name == L"xdigit")
566   Возвращает char_class_xdigit
567 Возвращает 0
```

<a id="sym-1770858"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 570 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(wchar_t ch,char_class_type mask)
```

AST · строки 570–585

```
572 Объявляет — using namespace std;
573 Возвращает ((char_class_alpha & mask) && iswalpha(ch)) || ((char_class_blank & mask) && (L' ' == ch || L'\t' == ch)) // BUGBUG || ((char_class_cntrl & mask) && iswcntrl(ch)) || ((char_class_digit & mask) && iswdigit(ch)) || ((char_class_lower & mask) && iswlower(ch)) || ((char_class_newline & mask) && detail::iswnewline(ch)) || ((char_class_punct & mask) && iswpunct(ch)) || ((char_class_space & mask) && iswspace(ch)) || ((char_class_upper & mask) && iswupper(ch)) || ((char_class_underscore & mask) && L'_' == ch) || ((char_class_xdigit & mask) && iswxdigit(ch))
```

<a id="sym-1770859"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 603 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770860"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 604 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770861"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 607 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 607–628

```
609 Объявляет — using namespace std;
610 Объявляет — string const name = classname_a(begin, end);
611 Если (name == "alnum")
611   Возвращает _ALPHA|_DIGIT
612 Если (name == "alpha")
612   Возвращает _ALPHA
613 Если (name == "blank")
613   Возвращает _BLANK
614 Если (name == "cntrl")
614   Возвращает _CONTROL
615 Если (name == "d")
615   Возвращает _DIGIT
616 Если (name == "digit")
616   Возвращает _DIGIT
617 Если (name == "graph")
617   Возвращает _PUNCT|_ALPHA|_DIGIT
618 Если (name == "lower")
618   Возвращает icase ? (_LOWER|_UPPER) : _LOWER
619 Если (name == "newline")
619   Возвращает char_class_newline
620 Если (name == "print")
620   Возвращает _BLANK|_PUNCT|_ALPHA|_DIGIT
621 Если (name == "punct")
621   Возвращает _PUNCT
622 Если (name == "s")
622   Возвращает _SPACE
623 Если (name == "space")
623   Возвращает _SPACE
624 Если (name == "upper")
624   Возвращает icase ? (_UPPER|_LOWER) : _UPPER
625 Если (name == "w")
625   Возвращает _ALPHA|_DIGIT|char_class_underscore
626 Если (name == "xdigit")
626   Возвращает _HEX
627 Возвращает 0
```

<a id="sym-1770862"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 630 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(char ch,char_class_type mask)
```

AST · строки 630–647

```
632 Объявляет — using namespace std;
633 Если (0 != _isctype(static_cast<unsigned char>(ch), mask))
635   Возвращает true
638 Выбор ветви — switch(ch)
640   Ветка '\t'
640     Возвращает 0 != (mask & _BLANK)
641   Ветка '_'
641     Возвращает 0 != (mask & char_class_underscore)
642   Ветка '\n'
642   Ветка '\r'
642   Ветка '\f'
642     Возвращает 0 != (mask & char_class_newline)
643   Ветка default
643     Операция — ;
646 Возвращает false
```

<a id="sym-1770863"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 658 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770864"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 659 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770865"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 662 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 662–683

```
664 Объявляет — using namespace std;
665 Объявляет — wstring const name = classname_w(begin, end);
666 Если (name == L"alnum")
666   Возвращает _ALPHA|_DIGIT
667 Если (name == L"alpha")
667   Возвращает _ALPHA
668 Если (name == L"blank")
668   Возвращает _BLANK
669 Если (name == L"cntrl")
669   Возвращает _CONTROL
670 Если (name == L"d")
670   Возвращает _DIGIT
671 Если (name == L"digit")
671   Возвращает _DIGIT
672 Если (name == L"graph")
672   Возвращает _PUNCT|_ALPHA|_DIGIT
673 Если (name == L"lower")
673   Возвращает icase ? _LOWER|_UPPER : _LOWER
674 Если (name == L"newline")
674   Возвращает char_class_newline
675 Если (name == L"print")
675   Возвращает _BLANK|_PUNCT|_ALPHA|_DIGIT
676 Если (name == L"punct")
676   Возвращает _PUNCT
677 Если (name == L"s")
677   Возвращает _SPACE
678 Если (name == L"space")
678   Возвращает _SPACE
679 Если (name == L"upper")
679   Возвращает icase ? _UPPER|_LOWER : _UPPER
680 Если (name == L"w")
680   Возвращает _ALPHA|_DIGIT|char_class_underscore
681 Если (name == L"xdigit")
681   Возвращает _HEX
682 Возвращает 0
```

<a id="sym-1770866"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 685 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(wchar_t ch,char_class_type mask)
```

AST · строки 685–703

```
687 Объявляет — using namespace std;
688 Если (0 != iswctype(ch, mask))
690   Возвращает true
693 Выбор ветви — switch(ch)
695   Ветка L'\t'
695     Возвращает 0 != (mask & _BLANK)
696   Ветка L'_'
696     Возвращает 0 != (mask & char_class_underscore)
697   Ветка L'\n'
697   Ветка L'\r'
697   Ветка L'\f'
697   Ветка 0x2028u
697   Ветка 0x2029u
697   Ветка 0x85u
698     Возвращает 0 != (mask & char_class_newline)
699   Ветка default
699     Операция — ;
702 Возвращает false
```

<a id="sym-1770867"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 721 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_alpha=0x0002)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_alnum         = 0x0001);
```

<a id="sym-1770868"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 722 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_blank=0x0004)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770869"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 723 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_cntrl=0x0008)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770870"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 724 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_digit=0x0010)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770871"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 726 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_lower=0x0040)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_graph         = 0x0020);
```

<a id="sym-1770872"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 728 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_punct=0x0100)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_print         = 0x0080);
```

<a id="sym-1770873"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 729 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_space=0x0200)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770874"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 730 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_upper=0x0400)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770875"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 731 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x0800)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770876"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 732 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_xdigit=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770877"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 733 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770878"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 736 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 736–757

```
738 Объявляет — using namespace std;
739 Объявляет — string const name = classname_a(begin, end);
740 Если (name == "alnum")
740   Возвращает char_class_alpha|char_class_digit
741 Если (name == "alpha")
741   Возвращает char_class_alpha
742 Если (name == "blank")
742   Возвращает char_class_blank
743 Если (name == "cntrl")
743   Возвращает char_class_cntrl
744 Если (name == "d")
744   Возвращает char_class_digit
745 Если (name == "digit")
745   Возвращает char_class_digit
746 Если (name == "graph")
746   Возвращает char_class_punct|char_class_alpha|char_class_digit
747 Если (name == "lower")
747   Возвращает icase ? (char_class_lower|char_class_upper) : char_class_lower
748 Если (name == "newline")
748   Возвращает char_class_newline
749 Если (name == "print")
749   Возвращает char_class_blank|char_class_punct|char_class_alpha|char_class_digit
750 Если (name == "punct")
750   Возвращает char_class_punct
751 Если (name == "s")
751   Возвращает char_class_space
752 Если (name == "space")
752   Возвращает char_class_space
753 Если (name == "upper")
753   Возвращает icase ? (char_class_upper|char_class_lower) : char_class_upper
754 Если (name == "w")
754   Возвращает char_class_alpha|char_class_digit|char_class_underscore
755 Если (name == "xdigit")
755   Возвращает char_class_xdigit
756 Возвращает 0
```

<a id="sym-1770879"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 759 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(char ch,char_class_type mask)
```

AST · строки 759–775

```
761 Объявляет — using namespace std;
762 Объявляет — unsigned char uch = static_cast<unsigned char>(ch);
763 Возвращает ((char_class_alpha & mask) && isalpha(uch)) || ((char_class_blank & mask) && (' ' == ch || '\t' == ch)) // BUGBUG || ((char_class_cntrl & mask) && iscntrl(uch)) || ((char_class_digit & mask) && isdigit(uch)) || ((char_class_lower & mask) && islower(uch)) || ((char_class_newline & mask) && detail::isnewline(ch)) || ((char_class_punct & mask) && ispunct(uch)) || ((char_class_space & mask) && isspace(uch)) || ((char_class_upper & mask) && isupper(uch)) || ((char_class_underscore & mask) && '_' == ch) || ((char_class_xdigit & mask) && isxdigit(uch))
```

<a id="sym-1770880"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 786 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_alpha=0x0002)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_alnum         = 0x0001);
```

<a id="sym-1770881"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 787 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_blank=0x0004)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770882"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 788 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_cntrl=0x0008)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770883"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 789 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_digit=0x0010)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770884"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 791 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_lower=0x0040)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_graph         = 0x0020);
```

<a id="sym-1770885"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 793 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_punct=0x0100)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BOOST_STATIC_CONSTANT(int, char_class_print         = 0x0080);
```

<a id="sym-1770886"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 794 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_space=0x0200)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770887"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 795 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_upper=0x0400)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770888"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 796 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_underscore=0x0800)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770889"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 797 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_xdigit=0x1000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770890"></a>

## boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 798 · prototype

```
boost::xpressive::detail::char_class_impl::BOOST_STATIC_CONSTANT(int,char_class_newline=0x2000)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1770891"></a>

## boost::xpressive::detail::char_class_impl::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 801 · function

```
char_class_type boost::xpressive::detail::char_class_impl::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 801–822

```
803 Объявляет — using namespace std;
804 Объявляет — wstring const name = classname_w(begin, end);
805 Если (name == L"alnum")
805   Возвращает char_class_alpha|char_class_digit
806 Если (name == L"alpha")
806   Возвращает char_class_alpha
807 Если (name == L"blank")
807   Возвращает char_class_blank
808 Если (name == L"cntrl")
808   Возвращает char_class_cntrl
809 Если (name == L"d")
809   Возвращает char_class_digit
810 Если (name == L"digit")
810   Возвращает char_class_digit
811 Если (name == L"graph")
811   Возвращает char_class_punct|char_class_alpha|char_class_digit
812 Если (name == L"newline")
812   Возвращает char_class_newline
813 Если (name == L"lower")
813   Возвращает icase ? (char_class_lower|char_class_upper) : char_class_lower
814 Если (name == L"print")
814   Возвращает char_class_blank|char_class_punct|char_class_alpha|char_class_digit
815 Если (name == L"punct")
815   Возвращает char_class_punct
816 Если (name == L"s")
816   Возвращает char_class_space
817 Если (name == L"space")
817   Возвращает char_class_space
818 Если (name == L"upper")
818   Возвращает icase ? (char_class_upper|char_class_lower) : char_class_upper
819 Если (name == L"w")
819   Возвращает char_class_alpha|char_class_digit|char_class_underscore
820 Если (name == L"xdigit")
820   Возвращает char_class_xdigit
821 Возвращает 0
```

<a id="sym-1770892"></a>

## boost::xpressive::detail::char_class_impl::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/detail/c_ctype.hpp, строка 824 · function

```
bool boost::xpressive::detail::char_class_impl::isctype(wchar_t ch,char_class_type mask)
```

AST · строки 824–839

```
826 Объявляет — using namespace std;
827 Возвращает ((char_class_alpha & mask) && iswalpha(ch)) || ((char_class_blank & mask) && (L' ' == ch || L'\t' == ch)) // BUGBUG || ((char_class_cntrl & mask) && iswcntrl(ch)) || ((char_class_digit & mask) && iswdigit(ch)) || ((char_class_lower & mask) && iswlower(ch)) || ((char_class_newline & mask) && detail::iswnewline(ch)) || ((char_class_punct & mask) && iswpunct(ch)) || ((char_class_space & mask) && iswspace(ch)) || ((char_class_upper & mask) && iswupper(ch)) || ((char_class_underscore & mask) && L'_' == ch) || ((char_class_xdigit & mask) && iswxdigit(ch))
```

<a id="sym-1770893"></a>

## boost::xpressive::null_regex_traits::null_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 52 · function

```
boost::xpressive::null_regex_traits::null_regex_traits(locale_type=locale_type ())
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1770894"></a>

## boost::xpressive::null_regex_traits::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 59 · function

```
bool boost::xpressive::null_regex_traits::operator ==(null_regex_traits<char_type> const & that) const
```

AST · строки 59–63

```
61 Вызывает detail::ignore_unused(that)
62 Возвращает true
```

<a id="sym-1770895"></a>

## boost::xpressive::null_regex_traits::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 68 · function

```
bool boost::xpressive::null_regex_traits::operator !=(null_regex_traits<char_type> const & that) const
```

AST · строки 68–72

```
70 Вызывает detail::ignore_unused(that)
71 Возвращает false
```

<a id="sym-1770896"></a>

## boost::xpressive::null_regex_traits::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 78 · function

```
char_type boost::xpressive::null_regex_traits::widen(char ch) const
```

Возвращает результат char_type с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает char_type(ch)
```

<a id="sym-1770897"></a>

## boost::xpressive::null_regex_traits::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 87 · function

```
unsigned char boost::xpressive::null_regex_traits::hash(char_type ch)
```

AST · строки 87–90

```
89 Возвращает static_cast<unsigned char>(ch)
```

<a id="sym-1770898"></a>

## boost::xpressive::null_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 96 · function

```
char_type boost::xpressive::null_regex_traits::translate(char_type ch)
```

AST · строки 96–99

```
98 Возвращает ch
```

<a id="sym-1770899"></a>

## boost::xpressive::null_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 105 · function

```
char_type boost::xpressive::null_regex_traits::translate_nocase(char_type ch)
```

AST · строки 105–108

```
107 Возвращает ch
```

<a id="sym-1770900"></a>

## boost::xpressive::null_regex_traits::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 116 · function

```
bool boost::xpressive::null_regex_traits::in_range(char_type first,char_type last,char_type ch)
```

AST · строки 116–119

```
118 Возвращает first <= ch && ch <= last
```

<a id="sym-1770901"></a>

## boost::xpressive::null_regex_traits::in_range_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 129 · function

```
bool boost::xpressive::null_regex_traits::in_range_nocase(char_type first,char_type last,char_type ch)
```

AST · строки 129–132

```
131 Возвращает first <= ch && ch <= last
```

<a id="sym-1770902"></a>

## boost::xpressive::null_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 140 · function

```
string_type boost::xpressive::null_regex_traits::transform(FwdIter begin,FwdIter end)
```

Возвращает результат string_type с аргументами begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает string_type(begin, end)
```

<a id="sym-1770903"></a>

## boost::xpressive::null_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 152 · function

```
string_type boost::xpressive::null_regex_traits::transform_primary(FwdIter begin,FwdIter end)
```

Возвращает результат string_type с аргументами begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает string_type(begin, end)
```

<a id="sym-1770904"></a>

## boost::xpressive::null_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 163 · function

```
string_type boost::xpressive::null_regex_traits::lookup_collatename(FwdIter begin,FwdIter end)
```

AST · строки 163–168

```
165 Вызывает detail::ignore_unused(begin)
166 Вызывает detail::ignore_unused(end)
167 Возвращает string_type()
```

<a id="sym-1770905"></a>

## boost::xpressive::null_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 178 · function

```
char_class_type boost::xpressive::null_regex_traits::lookup_classname(FwdIter begin,FwdIter end,bool icase)
```

AST · строки 178–184

```
180 Вызывает detail::ignore_unused(begin)
181 Вызывает detail::ignore_unused(end)
182 Вызывает detail::ignore_unused(icase)
183 Возвращает 0
```

<a id="sym-1770906"></a>

## boost::xpressive::null_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 192 · function

```
bool boost::xpressive::null_regex_traits::isctype(char_type ch,char_class_type mask)
```

AST · строки 192–197

```
194 Вызывает detail::ignore_unused(ch)
195 Вызывает detail::ignore_unused(mask)
196 Возвращает false
```

<a id="sym-1770907"></a>

## boost::xpressive::null_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 204 · function

```
int boost::xpressive::null_regex_traits::value(char_type ch,int radix)
```

AST · строки 204–209

```
206 Вызывает detail::ignore_unused(ch)
207 Вызывает detail::ignore_unused(radix)
208 Возвращает -1
```

<a id="sym-1770908"></a>

## boost::xpressive::null_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 215 · function

```
locale_type boost::xpressive::null_regex_traits::imbue(locale_type loc)
```

AST · строки 215–218

```
217 Возвращает loc
```

<a id="sym-1770909"></a>

## boost::xpressive::null_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/xpressive/traits/null_regex_traits.hpp, строка 223 · function

```
locale_type boost::xpressive::null_regex_traits::getloc()
```

Возвращает результат locale_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает locale_type()
```

<a id="sym-1770910"></a>

## boost::yap::detail::deref_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 26 · function

```
decltype(auto) boost::yap::detail::deref_impl::operator ()(Expr && expr)
```

Возвращает результат std::move с аргументами *expr.elements[hana::llong_c<0>]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает std::move(*expr.elements[hana::llong_c<0>])
```

<a id="sym-1770911"></a>

## boost::yap::detail::deref_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 35 · function

```
decltype(auto) boost::yap::detail::deref_impl::operator ()(Expr && expr)
```

AST · строки 35–38

```
37 Возвращает *expr.elements[hana::llong_c<0>]
```

<a id="sym-1770912"></a>

## boost::yap::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 47 · function

```
decltype(auto) boost::yap::deref(Expr && expr)
```

AST · строки 47–71

```
49 Операция — static_assert( is_expr<Expr>::value, "deref() is only defined for expressions.");
52 Операция — static_assert( detail::remove_cv_ref_t<Expr>::kind == expr_kind::expr_ref, "deref() is only defined for expr_ref-kind expressions.");
56 Ветка препроцессора — #ifdef BOOST_NO_CONSTEXPR_IF
57   Возвращает detail::deref_impl < Expr, std::is_rvalue_reference<Expr>::value && !std::is_const<std::remove_reference_t<Expr>>::value > {}(static_cast<Expr &&>(expr))
61   Ветка препроцессора — #else
62     Объявляет — using namespace hana::literals;
63     Если ( std::is_rvalue_reference<Expr>::value && !std::is_const<std::remove_reference_t<Expr>>::value)
66       Возвращает std::move(*expr.elements[0_c])
67     Иначе
68       Возвращает *expr.elements[0_c]
```

<a id="sym-1770913"></a>

## boost::yap::detail::value_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 85 · prototype

```
decltype(auto) boost::yap::detail::value_impl(T && x)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1771.md#sym-1770920) · [вариант 2](symbols-1771.md#sym-1770921)

<a id="sym-1770914"></a>

## boost::yap::detail::value_expr_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 107 · function

```
decltype(auto) boost::yap::detail::value_expr_impl::operator ()(T && x)
```

AST · строки 107–111

```
109 Возвращает ::boost::yap::detail::value_impl<ValueOfTerminalsOnly>( ::boost::yap::deref(static_cast<T &&>(x)))
```

<a id="sym-1770915"></a>

## boost::yap::detail::value_expr_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 117 · function

```
decltype(auto) boost::yap::detail::value_expr_impl::operator ()(T && x)
```

AST · строки 117–120

```
119 Возвращает x.elements[hana::llong_c<0>]
```

<a id="sym-1770916"></a>

## boost::yap::detail::value_expr_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 126 · function

```
decltype(auto) boost::yap::detail::value_expr_impl::operator ()(T && x)
```

Возвращает результат std::move с аргументами x.elements[hana::llong_c<0>]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает std::move(x.elements[hana::llong_c<0>])
```

<a id="sym-1770917"></a>

## boost::yap::detail::value_expr_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 140 · function

```
decltype(auto) boost::yap::detail::value_expr_impl::operator ()(T && x)
```

AST · строки 140–143

```
142 Возвращает static_cast<T &&>(x)
```

<a id="sym-1770918"></a>

## boost::yap::detail::value_impl_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 149 · function

```
decltype(auto) boost::yap::detail::value_impl_t::operator ()(T && x)
```

AST · строки 149–162

```
151 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<T>::kind;
152 Объявляет — constexpr detail::expr_arity arity = detail::arity_of<kind>();
153 Возвращает value_expr_impl < T, kind == expr_kind::expr_ref, ValueOfTerminalsOnly, (ValueOfTerminalsOnly && kind == expr_kind::terminal) || (!ValueOfTerminalsOnly && arity == detail::expr_arity::one), std::is_lvalue_reference<T>::value || detail::lvalue_ref_ith_element< decltype(x.elements), 0>::value > {}(static_cast<T &&>(x))
```

<a id="sym-1770919"></a>

## boost::yap::detail::value_impl_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 168 · function

```
decltype(auto) boost::yap::detail::value_impl_t::operator ()(T && x)
```

AST · строки 168–171

```
170 Возвращает static_cast<T &&>(x)
```

<a id="sym-1770920"></a>

## boost::yap::detail::value_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 175 · function

```
decltype(auto) boost::yap::detail::value_impl(T && x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_YAP_ALGORITHM_HPP_INCLUDED
#ifdef BOOST_NO_CONSTEXPR_IF
```

AST · строки 175–180

```
177 Возвращает detail:: value_impl_t<T, is_expr<T>::value, ValueOfTerminalsOnly>{}( static_cast<T &&>(x))
```

<a id="sym-1770921"></a>

## boost::yap::detail::value_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 185 · function

```
decltype(auto) boost::yap::detail::value_impl(T && x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_YAP_ALGORITHM_HPP_INCLUDED
#ifdef BOOST_NO_CONSTEXPR_IF → #else
```

AST · строки 185–211

```
187 Если (is_expr<T>::value)
188   Объявляет — using namespace hana::literals;
189   Объявляет — constexpr expr_kind kind = remove_cv_ref_t<T>::kind;
190   Объявляет — constexpr expr_arity arity = arity_of<kind>();
191   Если (kind == expr_kind::expr_ref)
192     Возвращает value_impl<ValueOfTerminalsOnly>( ::boost::yap::deref(static_cast<T &&>(x)))
194   Иначе
194     Если ( kind == expr_kind::terminal || (!ValueOfTerminalsOnly && arity == expr_arity::one))
197       Если ( std::is_lvalue_reference<T>::value || detail:: lvalue_ref_ith_element<decltype(x.elements), 0>{})
201         Возвращает x.elements[0_c]
202       Иначе
203         Возвращает std::move(x.elements[0_c])
205     Иначе
206       Возвращает static_cast<T &&>(x)
208 Иначе
209   Возвращает static_cast<T &&>(x)
```

<a id="sym-1770922"></a>

## boost::yap::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 233 · function

```
decltype(auto) boost::yap::value(T && x)
```

AST · строки 233–236

```
235 Возвращает detail::value_impl<false>(static_cast<T &&>(x))
```

<a id="sym-1770923"></a>

## boost::yap::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 241 · prototype

```
decltype(auto) boost::yap::get(Expr && expr,I const & i)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770927)

<a id="sym-1770924"></a>

## boost::yap::detail::get_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 251 · function

```
decltype(auto) boost::yap::detail::get_impl::operator ()(Expr && expr,hana::llong<I> i)
```

AST · строки 251–255

```
253 Возвращает ::boost::yap::get( ::boost::yap::deref(static_cast<Expr &&>(expr)), i)
```

<a id="sym-1770925"></a>

## boost::yap::detail::get_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 261 · function

```
decltype(auto) boost::yap::detail::get_impl::operator ()(Expr && expr,hana::llong<I> i)
```

Возвращает результат индексирования expr.elements значением i. Проверка допустимости индекса внутри оператора [] зависит от типа expr.elements.

AST · строки 261–264

```
263 Возвращает expr.elements[i]
```

<a id="sym-1770926"></a>

## boost::yap::detail::get_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 270 · function

```
decltype(auto) boost::yap::detail::get_impl::operator ()(Expr && expr,hana::llong<I> i)
```

Возвращает результат std::move с аргументами expr.elements[i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает std::move(expr.elements[i])
```

<a id="sym-1770927"></a>

## boost::yap::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 286 · function

```
decltype(auto) boost::yap::get(Expr && expr,I const & i)
```

AST · строки 286–322

```
288 Операция — static_assert( is_expr<Expr>::value, "get() is only defined for expressions.");
290 Операция — static_assert( hana::IntegralConstant<I>::value, "'i' must be an IntegralConstant");
294 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
296 Операция — static_assert( kind == expr_kind::expr_ref || (0 <= I::value && I::value < decltype(hana::size(expr.elements))::value), "In get(expr, I), I must be a valid index into expr's tuple " "elements.");
303 Ветка препроцессора — #ifdef BOOST_NO_CONSTEXPR_IF
304   Возвращает detail::get_impl< I::value, Expr, kind == expr_kind::expr_ref, std::is_lvalue_reference<Expr>::value>{}(static_cast<Expr &&>(expr), i)
309   Ветка препроцессора — #else
310     Объявляет — using namespace hana::literals;
311     Если (kind == expr_kind::expr_ref)
312       Возвращает ::boost::yap::get( ::boost::yap::deref(static_cast<Expr &&>(expr)), i)
314     Иначе
315       Если (std::is_lvalue_reference<Expr>::value)
316         Возвращает expr.elements[i]
317       Иначе
318         Возвращает std::move(expr.elements[i])
```

<a id="sym-1770928"></a>

## boost::yap::get_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 326 · function

```
decltype(auto) boost::yap::get_c(Expr && expr)
```

AST · строки 326–329

```
328 Возвращает ::boost::yap::get(static_cast<Expr &&>(expr), hana::llong_c<I>)
```

<a id="sym-1770929"></a>

## boost::yap::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 339 · function

```
decltype(auto) boost::yap::left(Expr && expr)
```

AST · строки 339–348

```
341 Объявляет — using namespace hana::literals;
342 Возвращает ::boost::yap::get(static_cast<Expr &&>(expr), 0_c)
343 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
344 Операция — static_assert( kind == expr_kind::expr_ref || detail::arity_of<kind>() == detail::expr_arity::two, "left() is only defined for binary expressions.");
```

<a id="sym-1770930"></a>

## boost::yap::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 358 · function

```
decltype(auto) boost::yap::right(Expr && expr)
```

AST · строки 358–367

```
360 Объявляет — using namespace hana::literals;
361 Возвращает ::boost::yap::get(static_cast<Expr &&>(expr), 1_c)
362 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
363 Операция — static_assert( kind == expr_kind::expr_ref || detail::arity_of<kind>() == detail::expr_arity::two, "right() is only defined for binary expressions.");
```

<a id="sym-1770931"></a>

## boost::yap::cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 377 · function

```
decltype(auto) boost::yap::cond(Expr && expr)
```

AST · строки 377–385

```
379 Объявляет — using namespace hana::literals;
380 Возвращает ::boost::yap::get(static_cast<Expr &&>(expr), 0_c)
381 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
382 Операция — static_assert( kind == expr_kind::expr_ref || kind == expr_kind::if_else, "cond() is only defined for if_else expressions.");
```

<a id="sym-1770932"></a>

## boost::yap::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 395 · function

```
decltype(auto) boost::yap::then(Expr && expr)
```

AST · строки 395–403

```
397 Объявляет — using namespace hana::literals;
398 Возвращает ::boost::yap::get(static_cast<Expr &&>(expr), 1_c)
399 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
400 Операция — static_assert( kind == expr_kind::expr_ref || kind == expr_kind::if_else, "then() is only defined for if_else expressions.");
```

<a id="sym-1770933"></a>

## boost::yap::else_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 413 · function

```
decltype(auto) boost::yap::else_(Expr && expr)
```

AST · строки 413–421

```
415 Объявляет — using namespace hana::literals;
416 Возвращает ::boost::yap::get(static_cast<Expr &&>(expr), 2_c)
417 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
418 Операция — static_assert( kind == expr_kind::expr_ref || kind == expr_kind::if_else, "else_() is only defined for if_else expressions.");
```

<a id="sym-1770934"></a>

## boost::yap::callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 431 · function

```
decltype(auto) boost::yap::callable(Expr && expr)
```

AST · строки 431–439

```
433 Возвращает ::boost::yap::get(static_cast<Expr &&>(expr), hana::llong_c<0>)
434 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
435 Операция — static_assert( kind == expr_kind::expr_ref || detail::arity_of<kind>() == detail::expr_arity::n, "callable() is only defined for call expressions.");
```

<a id="sym-1770935"></a>

## boost::yap::argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 449 · function

```
decltype(auto) boost::yap::argument(Expr && expr,hana::llong<I> i)
```

AST · строки 449–462

```
451 Возвращает ::boost::yap::get( static_cast<Expr &&>(expr), hana::llong_c<I + 1>)
453 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
454 Операция — static_assert( kind == expr_kind::expr_ref || detail::arity_of<kind>() == detail::expr_arity::n, "argument() is only defined for call expressions.");
458 Операция — static_assert( kind == expr_kind::expr_ref || (0 <= I && I < decltype(hana::size(expr.elements))::value - 1), "I must be a valid call-expression argument index.");
```

<a id="sym-1770936"></a>

## boost::yap::make_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 482 · function

```
auto boost::yap::make_expression(T &&...t)
```

AST · строки 482–498

```
484 Объявляет — constexpr detail::expr_arity arity = detail::arity_of<Kind>();
485 Операция — static_assert( (arity == detail::expr_arity::one && sizeof...(T) == 1) || (arity == detail::expr_arity::two && sizeof...(T) == 2) || (arity == detail::expr_arity::three && sizeof...(T) == 3) || arity == detail::expr_arity::n, "The number of parameters passed to make_expression() must " "match the arity " "implied by the expr_kind template parameter.");
493 Операция — using tuple_type = hana::tuple<detail::operand_type_t<ExprTemplate, T>...>;
495 Возвращает ExprTemplate<Kind, tuple_type>{tuple_type{ detail::make_operand<detail::operand_type_t<ExprTemplate, T>>{}( static_cast<T &&>(t))...}}
```

<a id="sym-1770937"></a>

## boost::yap::make_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 507 · function

```
auto boost::yap::make_terminal(T && t)
```

AST · строки 507–515

```
509 Операция — static_assert( !is_expr<T>::value, "make_terminal() is only defined for non expressions.");
512 Операция — using result_type = detail::operand_type_t<ExprTemplate, T>;
513 Операция — using tuple_type = decltype(std::declval<result_type>().elements);
514 Возвращает result_type{tuple_type{static_cast<T &&>(t)}}
```

<a id="sym-1770938"></a>

## boost::yap::detail::as_expr_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 527 · function

```
decltype(auto) boost::yap::detail::as_expr_impl::operator ()(T && t)
```

AST · строки 527–530

```
529 Возвращает static_cast<T &&>(t)
```

<a id="sym-1770939"></a>

## boost::yap::detail::as_expr_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 536 · function

```
decltype(auto) boost::yap::detail::as_expr_impl::operator ()(T && t)
```

AST · строки 536–539

```
538 Возвращает make_terminal<ExprTemplate>(static_cast<T &&>(t))
```

<a id="sym-1770940"></a>

## boost::yap::as_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 552 · function

```
decltype(auto) boost::yap::as_expr(T && t)
```

AST · строки 552–564

```
554 Ветка препроцессора — #ifdef BOOST_NO_CONSTEXPR_IF
555   Возвращает detail::as_expr_impl<ExprTemplate, T, is_expr<T>::value>{}( static_cast<T &&>(t))
557   Ветка препроцессора — #else
558     Если (is_expr<T>::value)
559       Возвращает static_cast<T &&>(t)
560     Иначе
561       Возвращает make_terminal<ExprTemplate>(static_cast<T &&>(t))
```

<a id="sym-1770941"></a>

## boost::yap::expression_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 574 · function

```
decltype(auto) boost::yap::expression_function::operator ()(U &&...u)
```

AST · строки 574–577

```
576 Возвращает ::boost::yap::evaluate(expr, static_cast<U &&>(u)...)
```

<a id="sym-1770942"></a>

## boost::yap::make_expression_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 602 · function

```
auto boost::yap::make_expression_function(Expr && expr)
```

AST · строки 602–611

```
604 Операция — static_assert( is_expr<Expr>::value, "make_expression_function() is only defined for expressions.");
607 Операция — using stored_type = detail::operand_type_t<detail::expression_function_expr, Expr &&>;
609 Возвращает expression_function<stored_type>{ detail::make_operand<stored_type>{}(static_cast<Expr &&>(expr))}
```

<a id="sym-1770943"></a>

## boost::yap::replacements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 622 · function

```
auto boost::yap::replacements(T &&...t)
```

AST · строки 622–625

```
624 Возвращает detail::placeholder_transform_t<T...>(static_cast<T &&>(t)...)
```

<a id="sym-1770944"></a>

## boost::yap::replace_placeholders

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 635 · function

```
decltype(auto) boost::yap::replace_placeholders(Expr && expr,T &&...t)
```

AST · строки 635–642

```
637 Операция — static_assert( is_expr<Expr>::value, "evaluate() is only defined for expressions.");
640 Возвращает transform( static_cast<Expr &&>(expr), replacements(static_cast<T &&>(t)...))
```

<a id="sym-1770945"></a>

## boost::yap::evaluation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 649 · function

```
auto boost::yap::evaluation(T &&...t)
```

AST · строки 649–652

```
651 Возвращает detail::evaluation_transform_t<T...>(static_cast<T &&>(t)...)
```

<a id="sym-1770946"></a>

## boost::yap::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 661 · function

```
decltype(auto) boost::yap::evaluate(Expr && expr,T &&...t)
```

AST · строки 661–668

```
663 Операция — static_assert( is_expr<Expr>::value, "evaluate() is only defined for expressions.");
666 Возвращает transform( static_cast<Expr &&>(expr), evaluation(static_cast<T &&>(t)...))
```

<a id="sym-1770947"></a>

## boost::yap::detail::make_transform_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 673 · function

```
auto boost::yap::detail::make_transform_tuple(Transforms &...transforms)
```

AST · строки 673–676

```
675 Возвращает hana::tuple<Transforms *...>{&transforms...}
```

<a id="sym-1770948"></a>

## boost::yap::detail::transform_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 682 · function

```
decltype(auto) boost::yap::detail::transform_::operator ()(Expr && expr,Transform & transform,Transforms &...transforms) const
```

AST · строки 682–691

```
685 Объявляет — auto transform_tuple = detail::make_transform_tuple(transform, transforms...);
687 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
688 Возвращает detail:: transform_impl<Strict, 0, kind == expr_kind::expr_ref>{}( static_cast<Expr &&>(expr), transform_tuple)
```

<a id="sym-1770949"></a>

## boost::yap::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 705 · function

```
decltype(auto) boost::yap::transform(Expr && expr,Transform && transform,Transforms &&...transforms)
```

AST · строки 705–712

```
707 Операция — static_assert( is_expr<Expr>::value, "transform() is only defined for expressions.");
710 Возвращает detail::transform_<false>{}( static_cast<Expr &&>(expr), transform, transforms...)
```

<a id="sym-1770950"></a>

## boost::yap::transform_strict

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm.hpp, строка 724 · function

```
decltype(auto) boost::yap::transform_strict(Expr && expr,Transform && transform,Transforms &&...transforms)
```

AST · строки 724–732

```
727 Операция — static_assert( is_expr<Expr>::value, "transform() is only defined for expressions.");
730 Возвращает detail::transform_<true>{}( static_cast<Expr &&>(expr), transform, transforms...)
```

<a id="sym-1770951"></a>

## boost::yap::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm_fwd.hpp, строка 158 · prototype

```
decltype(auto) boost::yap::evaluate(Expr && expr,T &&...t)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770946)

<a id="sym-1770952"></a>

## boost::yap::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm_fwd.hpp, строка 161 · prototype

```
decltype(auto) boost::yap::transform(Expr && expr,Transform && transform,Transforms &&...transforms)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770949)

<a id="sym-1770953"></a>

## boost::yap::transform_strict

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm_fwd.hpp, строка 165 · prototype

```
decltype(auto) boost::yap::transform_strict(Expr && expr,Transform && transform,Transforms &&...transforms)
```

[Разбор связанной реализации](symbols-1771.md#sym-1770950)

<a id="sym-1770954"></a>

## boost::yap::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm_fwd.hpp, строка 169 · prototype

```
decltype(auto) boost::yap::deref(T && x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770955"></a>

## boost::yap::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm_fwd.hpp, строка 172 · prototype

```
decltype(auto) boost::yap::value(Expr && expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1770956"></a>

## boost::yap::literals::operator ""_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/algorithm_fwd.hpp, строка 180 · function

```
auto boost::yap::literals::operator ""_p()
```

AST · строки 180–187

```
182 Операция — using i = hana::llong<hana::ic_detail::parse<sizeof...(c)>({c...})>;
183 Операция — static_assert(1 <= i::value, "Placeholders must be >= 1.");
184 Возвращает expression< expr_kind::terminal, hana::tuple<placeholder<i::value>>>{}
```

<a id="sym-1770957"></a>

## boost::yap::detail::make_operand::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/algorithm.hpp, строка 229 · function

```
auto boost::yap::detail::make_operand::operator ()(U && u)
```

AST · строки 229–232

```
231 Возвращает T{static_cast<U &&>(u)}
```

<a id="sym-1770958"></a>

## boost::yap::detail::make_operand::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/algorithm.hpp, строка 238 · function

```
auto boost::yap::detail::make_operand::operator ()(ExprTemplate<expr_kind::expr_ref,Tuple> expr)
```

AST · строки 238–241

```
240 Возвращает expr
```

<a id="sym-1770959"></a>

## boost::yap::detail::make_operand::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/algorithm.hpp, строка 244 · function

```
auto boost::yap::detail::make_operand::operator ()(U && u)
```

AST · строки 244–248

```
246 Возвращает ExprTemplate<expr_kind::expr_ref, Tuple>{ Tuple{std::addressof(u)}}
```

<a id="sym-1770960"></a>

## boost::yap::detail::arity_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/algorithm.hpp, строка 529 · function

```
expr_arity boost::yap::detail::arity_of()
```

AST · строки 529–594

```
531 Выбор ветви — switch (Kind)
532   Ветка expr_kind::expr_ref
534   Ветка expr_kind::terminal
537   Ветка expr_kind::unary_plus
538   Ветка expr_kind::negate
539   Ветка expr_kind::dereference
540   Ветка expr_kind::complement
541   Ветка expr_kind::address_of
542   Ветка expr_kind::logical_not
543   Ветка expr_kind::pre_inc
544   Ветка expr_kind::pre_dec
545   Ветка expr_kind::post_inc
546   Ветка expr_kind::post_dec
547     Возвращает expr_arity::one
550   Ветка expr_kind::shift_left
551   Ветка expr_kind::shift_right
552   Ветка expr_kind::multiplies
553   Ветка expr_kind::divides
554   Ветка expr_kind::modulus
555   Ветка expr_kind::plus
556   Ветка expr_kind::minus
557   Ветка expr_kind::less
558   Ветка expr_kind::greater
559   Ветка expr_kind::less_equal
560   Ветка expr_kind::greater_equal
561   Ветка expr_kind::equal_to
562   Ветка expr_kind::not_equal_to
563   Ветка expr_kind::logical_or
564   Ветка expr_kind::logical_and
565   Ветка expr_kind::bitwise_and
566   Ветка expr_kind::bitwise_or
567   Ветка expr_kind::bitwise_xor
568   Ветка expr_kind::comma
569   Ветка expr_kind::mem_ptr
570   Ветка expr_kind::assign
571   Ветка expr_kind::shift_left_assign
572   Ветка expr_kind::shift_right_assign
573   Ветка expr_kind::multiplies_assign
574   Ветка expr_kind::divides_assign
575   Ветка expr_kind::modulus_assign
576   Ветка expr_kind::plus_assign
577   Ветка expr_kind::minus_assign
578   Ветка expr_kind::bitwise_and_assign
579   Ветка expr_kind::bitwise_or_assign
580   Ветка expr_kind::bitwise_xor_assign
581   Ветка expr_kind::subscript
582     Возвращает expr_arity::two
585   Ветка expr_kind::if_else
586     Возвращает expr_arity::three
589   Ветка expr_kind::call
590     Возвращает expr_arity::n
592   Ветка default
592     Возвращает expr_arity::invalid
```

<a id="sym-1770961"></a>

## boost::yap::detail::rvalue_mover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 55 · function

```
decltype(auto) boost::yap::detail::rvalue_mover::operator ()(T && t) const
```

AST · строки 55–58

```
57 Возвращает static_cast<T &&>(t)
```

<a id="sym-1770962"></a>

## boost::yap::detail::rvalue_mover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 65 · function

```
std::remove_reference_t<T> boost::yap::detail::rvalue_mover::operator ()(T && t) const
```

Возвращает результат std::move с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает std::move(t)
```

<a id="sym-1770963"></a>

## boost::yap::detail::placeholder_transform_t::placeholder_transform_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 76 · function

```
boost::yap::detail::placeholder_transform_t::placeholder_transform_t(PlaceholderArgs &&...args)
```

AST · строки 76–78

```
76 Инициализирует — : placeholder_args_(static_cast<PlaceholderArgs &&>(args)...)
78 Пустое тело функции.
```

<a id="sym-1770964"></a>

## boost::yap::detail::placeholder_transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 82 · function

```
decltype(auto) boost::yap::detail::placeholder_transform_t::operator ()(expr_tag<expr_kind::terminal>,boost::yap::placeholder<I>) const
```

AST · строки 82–91

```
84 Операция — static_assert( I <= decltype(hana::size(std::declval<tuple_t>()))::value, "Out of range placeholder index,");
87 Операция — using nth_type = nth_element<I - 1, PlaceholderArgs...>;
88 Возвращает as_expr<minimal_expr>( rvalue_mover<!std::is_lvalue_reference<nth_type>::value>{}( placeholder_args_[hana::llong<I - 1>{}]))
```

<a id="sym-1770965"></a>

## boost::yap::detail::evaluation_transform_t::evaluation_transform_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 101 · function

```
boost::yap::detail::evaluation_transform_t::evaluation_transform_t(PlaceholderArgs &&...args)
```

AST · строки 101–103

```
101 Инициализирует — : placeholder_args_(static_cast<PlaceholderArgs &&>(args)...)
103 Пустое тело функции.
```

<a id="sym-1770966"></a>

## boost::yap::detail::evaluation_transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 107 · function

```
decltype(auto) boost::yap::detail::evaluation_transform_t::operator ()(expr_tag<expr_kind::terminal>,boost::yap::placeholder<I>) const
```

AST · строки 107–115

```
109 Операция — static_assert( I <= decltype(hana::size(std::declval<tuple_t>()))::value, "Out of range placeholder index,");
112 Операция — using nth_type = nth_element<I - 1, PlaceholderArgs...>;
113 Возвращает rvalue_mover<!std::is_lvalue_reference<nth_type>::value>{}( placeholder_args_[hana::llong<I - 1>{}])
```

<a id="sym-1770967"></a>

## boost::yap::detail::evaluation_transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 118 · function

```
decltype(auto) boost::yap::detail::evaluation_transform_t::operator ()(expr_tag<expr_kind::terminal>,T && t) const
```

AST · строки 118–121

```
120 Возвращает static_cast<T &&>(t)
```

<a id="sym-1770968"></a>

## boost::yap::detail::evaluation_transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 141 · function

```
boost::yap::detail::evaluation_transform_t::operator ()(expr_tag<expr_kind::post_inc>,T && t) const
```

AST · строки 141–145

```
143 Возвращает transform( as_expr<minimal_expr>(static_cast<T &&>(t)), *this)++
```

<a id="sym-1770969"></a>

## boost::yap::detail::evaluation_transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 147 · function

```
decltype(auto) boost::yap::detail::evaluation_transform_t::operator ()(expr_tag<expr_kind::post_dec>,T && t) const
```

AST · строки 147–151

```
149 Возвращает transform( as_expr<minimal_expr>(static_cast<T &&>(t)), *this)--
```

<a id="sym-1770970"></a>

## boost::yap::detail::evaluation_transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 185 · function

```
boost::yap::detail::evaluation_transform_t::operator ()(expr_tag<expr_kind::comma>,T && t,U && u) const
```

AST · строки 185–191

```
187 Возвращает transform( as_expr<minimal_expr>(static_cast<T &&>(t)), *this), transform( as_expr<minimal_expr>(static_cast<U &&>(u)), *this)
```

<a id="sym-1770971"></a>

## boost::yap::detail::evaluation_transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 210 · function

```
boost::yap::detail::evaluation_transform_t::operator ()(expr_tag<expr_kind::subscript>,T && t,U && u) const
```

AST · строки 210–215

```
212 Возвращает transform( as_expr<minimal_expr>(static_cast<T &&>(t)), *this)[transform( as_expr<minimal_expr>(static_cast<U &&>(u)), *this)]
```

<a id="sym-1770972"></a>

## boost::yap::detail::evaluation_transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 221 · function

```
decltype(auto) boost::yap::detail::evaluation_transform_t::operator ()(expr_tag<expr_kind::if_else>,T && t,U && u,V && v) const
```

AST · строки 221–229

```
223 Возвращает transform(as_expr<minimal_expr>(static_cast<T &&>(t)), *this) ? transform( as_expr<minimal_expr>(static_cast<U &&>(u)), *this) : transform( as_expr<minimal_expr>(static_cast<V &&>(v)), *this)
```

<a id="sym-1770973"></a>

## boost::yap::detail::evaluation_transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 234 · function

```
decltype(auto) boost::yap::detail::evaluation_transform_t::operator ()(expr_tag<expr_kind::call>,Callable && callable,Args &&...args) const
```

AST · строки 234–240

```
237 Возвращает transform(as_expr<minimal_expr>(static_cast<Callable &&>(callable)), *this)( transform(as_expr<minimal_expr>(static_cast<Args &&>(args)), *this)... )
```

<a id="sym-1770974"></a>

## boost::yap::detail::default_transform::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 267 · function

```
decltype(auto) boost::yap::detail::default_transform::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 267–270

```
269 Возвращает static_cast<Expr &&>(expr)
```

<a id="sym-1770975"></a>

## boost::yap::detail::default_transform::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 283 · prototype

```
incomplete boost::yap::detail::default_transform::operator ()(Expr && expr,TransformTuple transforms) const
```

Комментарий исходника

```
If you're getting an error because this function is uncallable,
that's by design.  You called yap::transform_strict(expr, xfrom)
and one or more subexpression of 'expr' are not callable with any
overload in 'xform'.
```

<a id="sym-1770976"></a>

## boost::yap::detail::make_expr_from_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 291 · function

```
auto boost::yap::detail::make_expr_from_tuple(ExprTemplate<Kind,OldTuple> const & expr,NewTuple && tuple)
```

AST · строки 291–295

```
294 Возвращает ExprTemplate<Kind, NewTuple>{std::move(tuple)}
```

<a id="sym-1770977"></a>

## boost::yap::detail::make_expr_from_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 298 · function

```
auto boost::yap::detail::make_expr_from_tuple(Expr const & expr,NewTuple && tuple)
```

AST · строки 298–301

```
300 Возвращает minimal_expr<Kind, NewTuple>{std::move(tuple)}
```

<a id="sym-1770978"></a>

## boost::yap::detail::transform_nonterminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 304 · function

```
decltype(auto) boost::yap::detail::transform_nonterminal(Expr const & expr,Tuple && tuple,TransformTuple transforms)
```

AST · строки 304–318

```
307 Объявляет — auto transformed_tuple = hana::transform(static_cast<Tuple &&>(tuple), [&](auto && element) { using element_t = decltype(element); auto const kind = remove_cv_ref_t<element_t>::kind; ::boost::yap::detail:: transform_impl<false, 0, kind == expr_kind::expr_ref> xform; return xform(static_cast<element_t &&>(element), transforms); });
316 Объявляет — auto const kind = remove_cv_ref_t<Expr>::kind;
317 Возвращает make_expr_from_tuple<kind>(expr, std::move(transformed_tuple))
```

<a id="sym-1770979"></a>

## boost::yap::detail::transform_nonterminal::__anon94efa2970102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 308 · function

```
boost::yap::detail::transform_nonterminal::__anon94efa2970102(auto && element)
```

Лямбда AST · строки 308–315

```
308 Захват лямбды — [&]
309 Операция — using element_t = decltype(element);
310 Объявляет — auto const kind = remove_cv_ref_t<element_t>::kind;
311 Объявляет — ::boost::yap::detail:: transform_impl<false, 0, kind == expr_kind::expr_ref> xform;
314 Возвращает xform(static_cast<element_t &&>(element), transforms)
```

<a id="sym-1770980"></a>

## boost::yap::detail::default_transform::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 324 · function

```
decltype(auto) boost::yap::detail::default_transform::operator ()(Expr && expr,TransformTuple transforms) const
```

Возвращает результат transform_nonterminal с аргументами expr, expr.elements, transforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает transform_nonterminal(expr, expr.elements, transforms)
```

<a id="sym-1770981"></a>

## boost::yap::detail::default_transform::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 335 · function

```
decltype(auto) boost::yap::detail::default_transform::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 335–339

```
337 Возвращает transform_nonterminal( expr, std::move(expr.elements), transforms)
```

<a id="sym-1770982"></a>

## boost::yap::detail::next_or_default_transform::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 353 · function

```
decltype(auto) boost::yap::detail::next_or_default_transform::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 353–360

```
356 Объявляет — constexpr expr_kind kind = remove_cv_ref_t<Expr>::kind;
357 Возвращает detail:: transform_impl<Strict, I + 1, kind == expr_kind::expr_ref>{}( static_cast<Expr &&>(expr), transforms)
```

<a id="sym-1770983"></a>

## boost::yap::detail::next_or_default_transform::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 366 · function

```
decltype(auto) boost::yap::detail::next_or_default_transform::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 366–374

```
369 Объявляет — constexpr expr_kind kind = remove_cv_ref_t<Expr>::kind;
370 Возвращает default_transform< std::is_lvalue_reference<Expr>::value, kind == expr_kind::terminal, Strict>{}(static_cast<Expr &&>(expr), transforms)
```

<a id="sym-1770984"></a>

## boost::yap::detail::transform_expression_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 387 · function

```
decltype(auto) boost::yap::detail::transform_expression_expr::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 387–398

```
390 Возвращает next_or_default_transform< Strict, Expr, TransformTuple, I, I + 1 < decltype(hana::size( std::declval<TransformTuple>()))::value>{}( static_cast<Expr &&>(expr), transforms)
```

<a id="sym-1770985"></a>

## boost::yap::detail::transform_expression_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 410 · function

```
decltype(auto) boost::yap::detail::transform_expression_expr::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 410–413

```
412 Возвращает (*transforms[hana::llong<I>{}])(static_cast<Expr &&>(expr))
```

<a id="sym-1770986"></a>

## boost::yap::detail::transform_expression_tag::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 428 · function

```
decltype(auto) boost::yap::detail::transform_expression_tag::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 428–433

```
431 Возвращает transform_expression_expr<Strict, Expr, TransformTuple, I>{}( static_cast<Expr &&>(expr), transforms)
```

<a id="sym-1770987"></a>

## boost::yap::detail::terminal_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 437 · function

```
decltype(auto) boost::yap::detail::terminal_value(T && x)
```

AST · строки 437–440

```
439 Возвращает value_impl<true>(static_cast<T &&>(x))
```

<a id="sym-1770988"></a>

## boost::yap::detail::transform_expression_tag::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 454 · function

```
decltype(auto) boost::yap::detail::transform_expression_tag::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 454–460

```
456 Возвращает (*transforms[hana::llong<I>{}])( expr_tag<remove_cv_ref_t<Expr>::kind>{}, terminal_value( ::boost::yap::value(static_cast<Expr &&>(expr))))
```

<a id="sym-1770989"></a>

## boost::yap::detail::transform_expression_tag::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 475 · function

```
decltype(auto) boost::yap::detail::transform_expression_tag::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 475–482

```
477 Возвращает (*transforms[hana::llong<I>{}])( expr_tag<remove_cv_ref_t<Expr>::kind>{}, terminal_value(::boost::yap::left(static_cast<Expr &&>(expr))), terminal_value( ::boost::yap::right(static_cast<Expr &&>(expr))))
```

<a id="sym-1770990"></a>

## boost::yap::detail::transform_expression_tag::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 498 · function

```
decltype(auto) boost::yap::detail::transform_expression_tag::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 498–506

```
500 Возвращает (*transforms[hana::llong<I>{}])( expr_tag<remove_cv_ref_t<Expr>::kind>{}, terminal_value(::boost::yap::cond(static_cast<Expr &&>(expr))), terminal_value(::boost::yap::then(static_cast<Expr &&>(expr))), terminal_value( ::boost::yap::else_(static_cast<Expr &&>(expr))))
```

<a id="sym-1770991"></a>

## boost::yap::detail::transform_call_unpacker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 513 · function

```
decltype(transform (expr_tag<expr_kind::call>{},terminal_value (::boost::yap::get (static_cast<Expr &&> (expr),hana::llong_c<I>))...)) boost::yap::detail::transform_call_unpacker::operator ()(Expr && expr,Transform & transform,std::integer_sequence<long long,I...>) const
```

AST · строки 513–526

```
522 Возвращает transform( expr_tag<expr_kind::call>{}, terminal_value(::boost::yap::get( static_cast<Expr &&>(expr), hana::llong_c<I>))...)
```

<a id="sym-1770992"></a>

## boost::yap::detail::indices_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 530 · function

```
auto boost::yap::detail::indices_for(Expr const & expr)
```

AST · строки 530–534

```
532 Объявляет — constexpr long long size = decltype(hana::size(expr.elements))::value;
533 Возвращает std::make_integer_sequence<long long, size>()
```

<a id="sym-1770993"></a>

## boost::yap::detail::transform_expression_tag::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 551 · function

```
decltype(auto) boost::yap::detail::transform_expression_tag::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 551–558

```
553 Операция — using transform_t = decltype(*transforms[hana::llong<I>{}]);
554 Возвращает transform_call_unpacker<Expr, transform_t>{}( static_cast<Expr &&>(expr), *transforms[hana::llong<I>{}], indices_for(expr))
```

<a id="sym-1770994"></a>

## boost::yap::detail::transform_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 565 · function

```
decltype(auto) boost::yap::detail::transform_impl::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 565–575

```
567 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<Expr>::kind;
568 Возвращает detail::transform_expression_tag< Strict, Expr, TransformTuple, I, detail::arity_of<kind>()>{}( static_cast<Expr &&>(expr), transforms)
```

<a id="sym-1770995"></a>

## boost::yap::detail::transform_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/detail/transform.hpp, строка 582 · function

```
decltype(auto) boost::yap::detail::transform_impl::operator ()(Expr && expr,TransformTuple transforms) const
```

AST · строки 582–586

```
584 Возвращает detail::transform_impl<Strict, I, false>{}( ::boost::yap::deref(static_cast<Expr &&>(expr)), transforms)
```

<a id="sym-1770996"></a>

## boost::yap::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 36 · function

```
boost::yap::expression::expression()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1770997"></a>

## boost::yap::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 39 · function

```
boost::yap::expression::expression(tuple_type && rhs)
```

AST · строки 39–41

```
39 Инициализирует — : elements(static_cast<tuple_type &&>(rhs))
41 Пустое тело функции.
```

<a id="sym-1770998"></a>

## boost::yap::expression::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 47 · function

```
decltype(auto) boost::yap::expression::value()
```

AST · строки 47–50

```
49 Возвращает ::boost::yap::value(*this)
```

<a id="sym-1770999"></a>

## boost::yap::expression::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 54 · function

```
decltype(auto) boost::yap::expression::value() const
```

AST · строки 54–57

```
56 Возвращает ::boost::yap::value(*this)
```

<a id="sym-1771000"></a>

## boost::yap::expression::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 59 · function

```
decltype(auto) boost::yap::expression::value()
```

AST · строки 59–62

```
61 Возвращает ::boost::yap::value(std::move(*this))
```

